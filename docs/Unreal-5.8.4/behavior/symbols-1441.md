# Записи 1440001–1441000

[По модулям](README.md) · [Предыдущий том](symbols-1440.md) · [Следующий том](symbols-1442.md)

<a id="sym-1440001"></a>

## FDynamicMeshSceneProxy::InitializeByMaterial::__anon2c26e3b80802

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 323 · function

```
FDynamicMeshSceneProxy::InitializeByMaterial::__anon2c26e3b80802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [RenderBuffers]
324 Вызывает RenderBuffers->Upload()
```

<a id="sym-1440002"></a>

## FDynamicMeshSceneProxy::RenderMeshLayoutMatchesRenderBuffers

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 331 · function

```
bool FDynamicMeshSceneProxy::RenderMeshLayoutMatchesRenderBuffers() const
```

AST · строки 331–396

```
333 Объявляет — const FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
335 Объявляет — auto CheckBufferSet = [](const FDynamicMesh3* Mesh, const FMeshRenderBufferSet* BufferSet, int NumTriangles) -> bool { if (BufferSet->Triangles) { for (int TriangleID : BufferSet->Triangles.GetValue()) { if (!Mesh->IsTriangle(TriangleID)) { return false; } } } int NumVertices = NumTriangles * 3; if (BufferSet->PositionVertexBuffer.GetNumVertices() != NumVertices || BufferSet->StaticMeshVertexBuffer.GetNumVertices() != NumVertices || BufferSet->ColorVertexBuffer.GetNumVertices() != NumVertices) { return false; } return true; };
359 Если (bIsSingleBuffer)
361   Если (ensure(RenderBufferSets.Num() == 1))
363     Объявляет — FMeshRenderBufferSet* BufferSet = RenderBufferSets[0];
364     Объявляет — FScopeLock BuffersLock(&BufferSet->BuffersLock);
365     Если (BufferSet->TriangleCount != Mesh->TriangleCount())
367       Возвращает false
370     Объявляет — int NumTriangles = Mesh->TriangleCount();
372     Если (!CheckBufferSet(Mesh, BufferSet, NumTriangles))
374       Возвращает false
378 Иначе
380   Перебор — for (FMeshRenderBufferSet* BufferSet : RenderBufferSets)
382     Объявляет — FScopeLock BuffersLock(&BufferSet->BuffersLock);
383     Если (ensure(BufferSet->Triangles))
385       Объявляет — int NumTriangles = BufferSet->Triangles->Num();
387       Если (!CheckBufferSet(Mesh, BufferSet, NumTriangles))
389         Возвращает false
395 Возвращает true
```

<a id="sym-1440003"></a>

## FDynamicMeshSceneProxy::RenderMeshLayoutMatchesRenderBuffers::__anon2c26e3b80902

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 336 · function

```
bool FDynamicMeshSceneProxy::RenderMeshLayoutMatchesRenderBuffers::__anon2c26e3b80902(const FDynamicMesh3* Mesh, const FMeshRenderBufferSet* BufferSet, int NumTriangles)
```

Лямбда AST · строки 336–357

```
335 Захват лямбды — []
337 Если (BufferSet->Triangles)
339   Перебор — for (int TriangleID : BufferSet->Triangles.GetValue())
341     Если (!Mesh->IsTriangle(TriangleID))
343       Возвращает false
348 Объявляет — int NumVertices = NumTriangles * 3;
349 Если (BufferSet->PositionVertexBuffer.GetNumVertices() != NumVertices || BufferSet->StaticMeshVertexBuffer.GetNumVertices() != NumVertices || BufferSet->ColorVertexBuffer.GetNumVertices() != NumVertices)
353   Возвращает false
356 Возвращает true
```

<a id="sym-1440004"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 403 · function

```
void FDynamicMeshSceneProxy::FastUpdateVertices(bool bPositions,bool bNormals,bool bColors,bool bUVs)
```

AST · строки 403–495

```
408 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
411 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
412 Если (bNormals && ensure(Mesh->HasAttributes()) )
414   Записывает в NormalOverlay значение Mesh->Attributes()->PrimaryNormals()
416 Объявляет — TArray<const FDynamicMeshUVOverlay*, TInlineAllocator<8>> UVOverlays;
417 Если (bUVs && ensure(Mesh->HasAttributes()) )
419   Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
420   Вызывает UVOverlays.SetNum(Attributes->NumUVLayers())
421   Цикл — for (int32 i = 0; i < UVOverlays.Num(); ++i)
423     Записывает в UVOverlays[i] значение Attributes->GetUVLayer(i)
426 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = nullptr;
427 Если (bColors && ensure(Mesh->HasAttributes()) )
429   Записывает в ColorOverlay значение Mesh->Attributes()->PrimaryColors()
433 Объявляет — TUniqueFunction<void(int, int, int, const FVector3f&, FVector3f&, FVector3f&)> TangentsFunc = MakeTangentsFunc(true);
435 Если (bIsSingleBuffer)
437   Если (ensure(RenderBufferSets.Num() == 1))
439     Объявляет — FMeshRenderBufferSet* Buffers = RenderBufferSets[0];
440     Объявляет — FScopeLock BuffersLock(&Buffers->BuffersLock);
441     Если (bPositions || bNormals || bColors)
443       Вызывает UpdateVertexBuffersFromOverlays(Buffers, Mesh, Mesh->TriangleCount(), Mesh->TriangleIndicesItr(), NormalOverlay, ColorOverlay, TangentsFunc, bPositions, bNormals, bColors)
448     Если (bUVs)
450       Вызывает UpdateVertexUVBufferFromOverlays(Buffers, Mesh, Mesh->TriangleCount(), Mesh->TriangleIndicesItr(), UVOverlays)
455     Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateVertices)( [Buffers, bPositions, bNormals, bColors, bUVs](FRHICommandListImmediate& RHICmdList) { Buffers->UploadVertexUpdate(bPositions, bNormals || bUVs, bColors); })
462 Иначе
464   Вызывает ParallelFor(RenderBufferSets.Num(), [&](int i) { FMeshRenderBufferSet* Buffers = RenderBufferSets[i]; FScopeLock BuffersLock(&Buffers->BuffersLock); if (Buffers->TriangleCount == 0) { return; } if (ensure(Buffers->Triangles.IsSet())) { if (bPositions || bNormals || bColors) { UpdateVertexBuffersFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), NormalOverlay, ColorOverlay, TangentsFunc, bPositions, bNormals, bColors); } if (bUVs) { UpdateVertexUVBufferFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), UVOverlays); } ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateVertices)( [Buffers, bPositions, bNormals, bColors, bUVs](FRHICommandListImmediate& RHICmdList) { Buffers->UploadVertexUpdate(bPositions, bNormals || bUVs, bColors); }); } })
```

<a id="sym-1440005"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80a02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 457 · function

```
FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [Buffers, bPositions, bNormals, bColors, bUVs]
458 Вызывает Buffers->UploadVertexUpdate(bPositions, bNormals || bUVs, bColors)
```

<a id="sym-1440006"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80b02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 465 · function

```
FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80b02(int i)
```

Лямбда AST · строки 465–493

```
464 Захват лямбды — [&]
466 Объявляет — FMeshRenderBufferSet* Buffers = RenderBufferSets[i];
467 Объявляет — FScopeLock BuffersLock(&Buffers->BuffersLock);
468 Если (Buffers->TriangleCount == 0)
470   Завершает вызов без значения
472 Если (ensure(Buffers->Triangles.IsSet()))
474   Если (bPositions || bNormals || bColors)
476     Вызывает UpdateVertexBuffersFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), NormalOverlay, ColorOverlay, TangentsFunc, bPositions, bNormals, bColors)
481   Если (bUVs)
483     Вызывает UpdateVertexUVBufferFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), UVOverlays)
487   Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateVertices)( [Buffers, bPositions, bNormals, bColors, bUVs](FRHICommandListImmediate& RHICmdList) { Buffers->UploadVertexUpdate(bPositions, bNormals || bUVs, bColors); })
```

<a id="sym-1440007"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80b02::__anon2c26e3b80c02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 489 · function

```
FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80b02::__anon2c26e3b80c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [Buffers, bPositions, bNormals, bColors, bUVs]
490 Вызывает Buffers->UploadVertexUpdate(bPositions, bNormals || bUVs, bColors)
```

<a id="sym-1440008"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 502 · function

```
void FDynamicMeshSceneProxy::FastUpdateVertices(const TArray<int32> & WhichBuffers,bool bPositions,bool bNormals,bool bColors,bool bUVs)
```

AST · строки 502–577

```
504 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshProxy_FastUpdateVertices)
507 Если (bPositions == false && bNormals == false && bColors == false && bUVs == false)
509   Завершает вызов без значения
515 Объявляет — const FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
518 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
519 Если (bNormals && ensure(Mesh->HasAttributes()))
521   Записывает в NormalOverlay значение Mesh->Attributes()->PrimaryNormals()
523 Объявляет — TArray<const FDynamicMeshUVOverlay*> UVOverlays;
524 Если (bUVs && ensure(Mesh->HasAttributes()))
526   Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
527   Вызывает UVOverlays.SetNum(Attributes->NumUVLayers())
528   Цикл — for (int32 i = 0; i < UVOverlays.Num(); ++i)
530     Записывает в UVOverlays[i] значение Attributes->GetUVLayer(i)
533 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = nullptr;
534 Если (bColors && ensure(Mesh->HasAttributes()))
536   Записывает в ColorOverlay значение Mesh->Attributes()->PrimaryColors()
540 Объявляет — TUniqueFunction<void(int, int, int, const FVector3f&, FVector3f&, FVector3f&)> TangentsFunc = MakeTangentsFunc(true);
542 Вызывает ParallelFor(WhichBuffers.Num(), [&](int idx) { int32 BufferIndex = WhichBuffers[idx]; if ( RenderBufferSets.IsValidIndex(BufferIndex) == false) { return; } FMeshRenderBufferSet* Buffers = RenderBufferSets[BufferIndex]; FScopeLock BuffersLock(&Buffers->BuffersLock); if (Buffers->TriangleCount == 0) { return; } if (ensure(Buffers->Triangles.IsSet())) { if (bPositions || bNormals || bColors) { UpdateVertexBuffersFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), NormalOverlay, ColorOverlay, TangentsFunc, bPositions, bNormals, bColors); } if (bUVs) { UpdateVertexUVBufferFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), UVOverlays); } ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateVerticesBufferList)( [Buffers, bPositions, bNormals, bColors, bUVs](FRHICommandListImmediate& RHICmdList) { Buffers->TransferVertexUpdateToGPU(RHICmdList, bPositions, bNormals, bUVs, bColors); }); } })
```

<a id="sym-1440009"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80d02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 543 · function

```
FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80d02(int idx)
```

Лямбда AST · строки 543–576

```
542 Захват лямбды — [&]
544 Объявляет — int32 BufferIndex = WhichBuffers[idx];
545 Если ( RenderBufferSets.IsValidIndex(BufferIndex) == false)
547   Завершает вызов без значения
549 Объявляет — FMeshRenderBufferSet* Buffers = RenderBufferSets[BufferIndex];
550 Объявляет — FScopeLock BuffersLock(&Buffers->BuffersLock);
551 Если (Buffers->TriangleCount == 0)
553   Завершает вызов без значения
555 Если (ensure(Buffers->Triangles.IsSet()))
557   Если (bPositions || bNormals || bColors)
559     Вызывает UpdateVertexBuffersFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), NormalOverlay, ColorOverlay, TangentsFunc, bPositions, bNormals, bColors)
564   Если (bUVs)
566     Вызывает UpdateVertexUVBufferFromOverlays(Buffers, Mesh, Buffers->Triangles->Num(), Buffers->Triangles.GetValue(), UVOverlays)
570   Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateVerticesBufferList)( [Buffers, bPositions, bNormals, bColors, bUVs](FRHICommandListImmediate& RHICmdList) { Buffers->TransferVertexUpdateToGPU(RHICmdList, bPositions, bNormals, bUVs, bColors); })
```

<a id="sym-1440010"></a>

## FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80d02::__anon2c26e3b80e02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 572 · function

```
FDynamicMeshSceneProxy::FastUpdateVertices::__anon2c26e3b80d02::__anon2c26e3b80e02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [Buffers, bPositions, bNormals, bColors, bUVs]
573 Вызывает Buffers->TransferVertexUpdateToGPU(RHICmdList, bPositions, bNormals, bUVs, bColors)
```

<a id="sym-1440011"></a>

## FDynamicMeshSceneProxy::FastUpdateAllIndexBuffers

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 585 · function

```
void FDynamicMeshSceneProxy::FastUpdateAllIndexBuffers()
```

AST · строки 585–610

```
587 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
590 Вызывает FlushRenderingCommands()
592 Вызывает ParallelFor(RenderBufferSets.Num(), [this, &Mesh](int i) { FMeshRenderBufferSet* Buffers = RenderBufferSets[i]; FScopeLock BuffersLock(&Buffers->BuffersLock); if (Buffers->TriangleCount > 0) { RecomputeRenderBufferTriangleIndexSets(Buffers, Mesh); } ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateAllIndexBuffers)( [Buffers](FRHICommandListImmediate& RHICmdList) { Buffers->UploadIndexBufferUpdate(); }); })
```

<a id="sym-1440012"></a>

## FDynamicMeshSceneProxy::FastUpdateAllIndexBuffers::__anon2c26e3b80f02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 593 · function

```
FDynamicMeshSceneProxy::FastUpdateAllIndexBuffers::__anon2c26e3b80f02(int i)
```

Лямбда AST · строки 593–609

```
592 Захват лямбды — [this, &Mesh]
594 Объявляет — FMeshRenderBufferSet* Buffers = RenderBufferSets[i];
596 Объявляет — FScopeLock BuffersLock(&Buffers->BuffersLock);
598 Если (Buffers->TriangleCount > 0)
600   Вызывает RecomputeRenderBufferTriangleIndexSets(Buffers, Mesh)
603 Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateAllIndexBuffers)( [Buffers](FRHICommandListImmediate& RHICmdList) { Buffers->UploadIndexBufferUpdate(); })
```

<a id="sym-1440013"></a>

## FDynamicMeshSceneProxy::FastUpdateAllIndexBuffers::__anon2c26e3b80f02::__anon2c26e3b81002

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 605 · function

```
FDynamicMeshSceneProxy::FastUpdateAllIndexBuffers::__anon2c26e3b80f02::__anon2c26e3b81002(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — [Buffers]
606 Вызывает Buffers->UploadIndexBufferUpdate()
```

<a id="sym-1440014"></a>

## FDynamicMeshSceneProxy::FastUpdateIndexBuffers

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 617 · function

```
void FDynamicMeshSceneProxy::FastUpdateIndexBuffers(const TArray<int32> & WhichBuffers)
```

AST · строки 617–645

```
619 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
622 Вызывает FlushRenderingCommands()
624 Вызывает ParallelFor(WhichBuffers.Num(), [this, &WhichBuffers, &Mesh](int i) { int32 BufferIndex = WhichBuffers[i]; if (RenderBufferSets.IsValidIndex(BufferIndex) == false) { return; } FMeshRenderBufferSet* Buffers = RenderBufferSets[BufferIndex]; FScopeLock BuffersLock(&Buffers->BuffersLock); if (Buffers->TriangleCount > 0) { RecomputeRenderBufferTriangleIndexSets(Buffers, Mesh); } ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateSomeIndexBuffers)( [Buffers](FRHICommandListImmediate& RHICmdList) { Buffers->UploadIndexBufferUpdate(); }); })
```

<a id="sym-1440015"></a>

## FDynamicMeshSceneProxy::FastUpdateIndexBuffers::__anon2c26e3b81102

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 625 · function

```
FDynamicMeshSceneProxy::FastUpdateIndexBuffers::__anon2c26e3b81102(int i)
```

Лямбда AST · строки 625–644

```
624 Захват лямбды — [this, &WhichBuffers, &Mesh]
626 Объявляет — int32 BufferIndex = WhichBuffers[i];
627 Если (RenderBufferSets.IsValidIndex(BufferIndex) == false)
629   Завершает вызов без значения
632 Объявляет — FMeshRenderBufferSet* Buffers = RenderBufferSets[BufferIndex];
633 Объявляет — FScopeLock BuffersLock(&Buffers->BuffersLock);
634 Если (Buffers->TriangleCount > 0)
636   Вызывает RecomputeRenderBufferTriangleIndexSets(Buffers, Mesh)
639 Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyFastUpdateSomeIndexBuffers)( [Buffers](FRHICommandListImmediate& RHICmdList) { Buffers->UploadIndexBufferUpdate(); })
```

<a id="sym-1440016"></a>

## FDynamicMeshSceneProxy::FastUpdateIndexBuffers::__anon2c26e3b81102::__anon2c26e3b81202

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 641 · function

```
FDynamicMeshSceneProxy::FastUpdateIndexBuffers::__anon2c26e3b81102::__anon2c26e3b81202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [Buffers]
642 Вызывает Buffers->UploadIndexBufferUpdate()
```

<a id="sym-1440017"></a>

## FDynamicMeshSceneProxy::GetViewRelevance

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 653 · function

```
FPrimitiveViewRelevance FDynamicMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 653–679

```
655 Объявляет — FPrimitiveViewRelevance Result;
657 Записывает в Result.bDrawRelevance значение IsShown(View)
658 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
660 Объявляет — bool bUseStaticDrawPath = bPreferStaticDrawPath && AllowStaticDrawPath(View);
661 Записывает в Result.bDynamicRelevance значение !bUseStaticDrawPath
662 Записывает в Result.bStaticRelevance значение bUseStaticDrawPath
663 Ветка препроцессора — #if WITH_EDITOR
665   Записывает в Result.bEditorVisualizeLevelInstanceRelevance значение IsEditingLevelInstanceChild()
666   Записывает в Result.bEditorStaticSelectionRelevance значение (IsSelected() || IsHovered())
670 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
671 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
672 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
673 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
675 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
676 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
678 Возвращает Result
```

<a id="sym-1440018"></a>

## FDynamicMeshSceneProxy::UpdatedReferencedMaterials

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 681 · function

```
void FDynamicMeshSceneProxy::UpdatedReferencedMaterials()
```

AST · строки 681–687

```
683 Вызывает FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials()
686 Записывает в MaterialRelevance значение ParentComponent->GetMaterialRelevance(GetScene().GetShaderPlatform())
```

<a id="sym-1440019"></a>

## FDynamicMeshSceneProxy::GetLightRelevance

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 690 · function

```
void FDynamicMeshSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

Передаёт управление FPrimitiveSceneProxy::GetLightRelevance с аргументами LightSceneProxy, bDynamic, bRelevant, bLightMapped, bShadowMapped. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает FPrimitiveSceneProxy::GetLightRelevance(LightSceneProxy, bDynamic, bRelevant, bLightMapped, bShadowMapped)
```

<a id="sym-1440020"></a>

## FDynamicMeshSceneProxy::CanBeOccluded

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 695 · function

```
bool FDynamicMeshSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 695–698

```
697 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-1440021"></a>

## FDynamicMeshSceneProxy::GetMemoryFootprint

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 700 · function

```
uint32 FDynamicMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 700–700

```
700 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1440022"></a>

## FDynamicMeshSceneProxy::GetAllocatedSize

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 702 · function

```
uint32 FDynamicMeshSceneProxy::GetAllocatedSize(void) const
```

AST · строки 702–702

```
702 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-1440023"></a>

## FDynamicMeshSceneProxy::GetTypeHash

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 704 · function

```
SIZE_T FDynamicMeshSceneProxy::GetTypeHash() const
```

AST · строки 704–708

```
706 Объявляет — static size_t UniquePointer;
707 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1440024"></a>

## FMeshRenderBufferSet::Upload

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 8 · function

```
void FMeshRenderBufferSet::Upload()
```

AST · строки 8–47

```
10 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
12 Если (TriangleCount == 0)
14   Завершает вызов без значения
17 Вызывает InitOrUpdateResource(RHICmdList, &this->PositionVertexBuffer)
18 Вызывает InitOrUpdateResource(RHICmdList, &this->StaticMeshVertexBuffer)
19 Вызывает InitOrUpdateResource(RHICmdList, &this->ColorVertexBuffer)
21 Объявляет — FLocalVertexFactory::FDataType Data;
22 Вызывает this->PositionVertexBuffer.BindPositionVertexBuffer(&this->VertexFactory, Data)
23 Вызывает this->StaticMeshVertexBuffer.BindTangentVertexBuffer(&this->VertexFactory, Data)
24 Вызывает this->StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&this->VertexFactory, Data)
27 Вызывает this->ColorVertexBuffer.BindColorVertexBuffer(&this->VertexFactory, Data)
28 Вызывает this->VertexFactory.SetData(RHICmdList, Data)
30 Вызывает InitOrUpdateResource(RHICmdList, &this->VertexFactory)
31 Вызывает PositionVertexBuffer.InitResource(RHICmdList)
32 Вызывает StaticMeshVertexBuffer.InitResource(RHICmdList)
33 Вызывает ColorVertexBuffer.InitResource(RHICmdList)
34 Вызывает VertexFactory.InitResource(RHICmdList)
36 Если (IndexBuffer.Indices.Num() > 0)
38   Вызывает IndexBuffer.InitResource(RHICmdList)
40 Если (bEnableSecondaryIndexBuffer && SecondaryIndexBuffer.Indices.Num() > 0)
42   Вызывает SecondaryIndexBuffer.InitResource(RHICmdList)
45 Вызывает InvalidateRayTracingData()
46 Вызывает ValidateRayTracingData()
```

<a id="sym-1440025"></a>

## FMeshRenderBufferSet::UploadVertexUpdate

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 50 · function

```
void FMeshRenderBufferSet::UploadVertexUpdate(bool bPositions,bool bMeshAttribs,bool bColors)
```

AST · строки 50–88

```
57 Если (TriangleCount == 0)
59   Завершает вызов без значения
62 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
64 Если (bPositions)
66   Вызывает InitOrUpdateResource(RHICmdList, &this->PositionVertexBuffer)
68 Если (bMeshAttribs)
70   Вызывает InitOrUpdateResource(RHICmdList, &this->StaticMeshVertexBuffer)
72 Если (bColors)
74   Вызывает InitOrUpdateResource(RHICmdList, &this->ColorVertexBuffer)
77 Объявляет — FLocalVertexFactory::FDataType Data;
78 Вызывает this->PositionVertexBuffer.BindPositionVertexBuffer(&this->VertexFactory, Data)
79 Вызывает this->StaticMeshVertexBuffer.BindTangentVertexBuffer(&this->VertexFactory, Data)
80 Вызывает this->StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&this->VertexFactory, Data)
81 Вызывает this->ColorVertexBuffer.BindColorVertexBuffer(&this->VertexFactory, Data)
82 Вызывает this->VertexFactory.SetData(RHICmdList, Data)
84 Вызывает InitOrUpdateResource(RHICmdList, &this->VertexFactory)
86 Вызывает InvalidateRayTracingData()
87 Вызывает ValidateRayTracingData()
```

<a id="sym-1440026"></a>

## FMeshRenderBufferSet::TransferVertexUpdateToGPU

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 91 · function

```
void FMeshRenderBufferSet::TransferVertexUpdateToGPU(FRHICommandListBase & RHICmdList,bool bPositions,bool bNormals,bool bTexCoords,bool bColors)
```

AST · строки 91–129

```
93 Если (TriangleCount == 0)
95   Завершает вызов без значения
98 Если (bPositions)
100   Объявляет — FPositionVertexBuffer& VertexBuffer = this->PositionVertexBuffer;
101   Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetNumVertices() * VertexBuffer.GetStride(), RLM_WriteOnly);
102   Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetVertexData(), VertexBuffer.GetNumVertices() * VertexBuffer.GetStride())
103   Вызывает RHICmdList.UnlockBuffer(VertexBuffer.VertexBufferRHI)
105 Если (bNormals)
107   Объявляет — FStaticMeshVertexBuffer& VertexBuffer = this->StaticMeshVertexBuffer;
108   Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.TangentsVertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetTangentSize(), RLM_WriteOnly);
109   Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetTangentData(), VertexBuffer.GetTangentSize())
110   Вызывает RHICmdList.UnlockBuffer(VertexBuffer.TangentsVertexBuffer.VertexBufferRHI)
112 Если (bColors)
114   Объявляет — FColorVertexBuffer& VertexBuffer = this->ColorVertexBuffer;
115   Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetNumVertices() * VertexBuffer.GetStride(), RLM_WriteOnly);
116   Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetVertexData(), VertexBuffer.GetNumVertices() * VertexBuffer.GetStride())
117   Вызывает RHICmdList.UnlockBuffer(VertexBuffer.VertexBufferRHI)
119 Если (bTexCoords)
121   Объявляет — FStaticMeshVertexBuffer& VertexBuffer = this->StaticMeshVertexBuffer;
122   Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.TexCoordVertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetTexCoordSize(), RLM_WriteOnly);
123   Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetTexCoordData(), VertexBuffer.GetTexCoordSize())
124   Вызывает RHICmdList.UnlockBuffer(VertexBuffer.TexCoordVertexBuffer.VertexBufferRHI)
127 Вызывает InvalidateRayTracingData()
128 Вызывает ValidateRayTracingData()
```

<a id="sym-1440027"></a>

## FMeshRenderBufferSetConversionUtil::UpdateSecondaryTriangleBuffer

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 136 · function

```
void FMeshRenderBufferSetConversionUtil::UpdateSecondaryTriangleBuffer(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,bool bDuplicate)
```

AST · строки 136–172

```
140 Если (ensure(bUseSecondaryTriBuffers == true && RenderBuffers->Triangles.IsSet()) == false)
142   Завершает вызов без значения
145 Объявляет — const TArray<int32>& TriangleIDs = RenderBuffers->Triangles.GetValue();
146 Объявляет — int NumTris = TriangleIDs.Num();
147 Объявляет — TArray<uint32>& Indices = RenderBuffers->IndexBuffer.Indices;
148 Объявляет — TArray<uint32>& SecondaryIndices = RenderBuffers->SecondaryIndexBuffer.Indices;
150 Вызывает RenderBuffers->SecondaryIndexBuffer.Indices.Reset()
151 Если (bDuplicate == false)
153   Вызывает RenderBuffers->IndexBuffer.Indices.Reset()
155 Цикл — for (int k = 0; k < NumTris; ++k)
157   Объявляет — int TriangleID = TriangleIDs[k];
158   Объявляет — bool bInclude = SecondaryTriFilterFunc(Mesh, TriangleID);
159   Если (bInclude)
161     Вызывает SecondaryIndices.Add(3 * k)
162     Вызывает SecondaryIndices.Add(3 * k + 1)
163     Вызывает SecondaryIndices.Add(3 * k + 2)
165   Иначе
165     Если (bDuplicate == false)
167       Вызывает Indices.Add(3 * k)
168       Вызывает Indices.Add(3 * k + 1)
169       Вызывает Indices.Add(3 * k + 2)
```

<a id="sym-1440028"></a>

## FMeshRenderBufferSetConversionUtil::RecomputeRenderBufferTriangleIndexSets

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 174 · function

```
void FMeshRenderBufferSetConversionUtil::RecomputeRenderBufferTriangleIndexSets(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh)
```

AST · строки 174–212

```
177 Если (RenderBuffers->TriangleCount == 0)
179   Завершает вызов без значения
181 Если (ensure(RenderBuffers->Triangles.IsSet() && RenderBuffers->Triangles->Num() > 0) == false)
183   Завершает вызов без значения
187 Вызывает RenderBuffers->IndexBuffer.Indices.Reset()
188 Вызывает RenderBuffers->SecondaryIndexBuffer.Indices.Reset()
190 Объявляет — TArray<uint32>& Indices = RenderBuffers->IndexBuffer.Indices;
191 Объявляет — TArray<uint32>& SecondaryIndices = RenderBuffers->SecondaryIndexBuffer.Indices;
192 Объявляет — const TArray<int32>& TriangleIDs = RenderBuffers->Triangles.GetValue();
194 Объявляет — int NumTris = TriangleIDs.Num();
195 Цикл — for (int k = 0; k < NumTris; ++k)
197   Объявляет — int TriangleID = TriangleIDs[k];
198   Объявляет — bool bInclude = SecondaryTriFilterFunc(Mesh, TriangleID);
199   Если (bInclude)
201     Вызывает SecondaryIndices.Add(3 * k)
202     Вызывает SecondaryIndices.Add(3 * k + 1)
203     Вызывает SecondaryIndices.Add(3 * k + 2)
205   Иначе
207     Вызывает Indices.Add(3 * k)
208     Вызывает Indices.Add(3 * k + 1)
209     Вызывает Indices.Add(3 * k + 2)
```

<a id="sym-1440029"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::Convert

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 217 · function

```
void FDynamicMeshComponentToMeshRenderBufferSet::Convert(UDynamicMeshComponent & DynamicMeshCompnent,FMeshRenderBufferSet & MeshRenderBufferSet,bool bUseComponentSettings)
```

AST · строки 217–254

```
219 Если (bUseComponentSettings)
221   Записывает в MeshRenderBufferSetConverter.ColorSpaceTransformMode значение DynamicMeshCompnent.GetVertexColorSpaceTransformMode()
222   Если (DynamicMeshCompnent.GetColorOverrideMode() == EDynamicMeshComponentColorOverrideMode::Constant)
224     Записывает в MeshRenderBufferSetConverter.ConstantVertexColor значение DynamicMeshCompnent.GetConstantOverrideColor()
225     Записывает в MeshRenderBufferSetConverter.bIgnoreVertexColors значение true
228   Записывает в MeshRenderBufferSetConverter.bUsePerTriangleNormals значение DynamicMeshCompnent.GetFlatShadingEnabled()
232 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshCompnent.GetRenderMesh();
235 Объявляет — TArray<const FDynamicMeshUVOverlay*, TInlineAllocator<8>> UVOverlays;
236 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
237 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = nullptr;
238 Если (Mesh->HasAttributes())
240   Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
241   Записывает в NormalOverlay значение Attributes->PrimaryNormals()
242   Вызывает UVOverlays.SetNum(Attributes->NumUVLayers())
243   Цикл — for (int32 k = 0; k < UVOverlays.Num(); ++k)
245     Записывает в UVOverlays[k] значение Attributes->GetUVLayer(k)
247   Записывает в ColorOverlay значение Attributes->PrimaryColors()
249 Объявляет — TUniqueFunction<void(int, int, int, const FVector3f&, FVector3f&, FVector3f&)> TangentsFunc = MakeTangentsFunc(DynamicMeshCompnent);
251 Вызывает MeshRenderBufferSetConverter.InitializeBuffersFromOverlays(&MeshRenderBufferSet, Mesh, Mesh->TriangleCount(), Mesh->TriangleIndicesItr(), UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc)
```

<a id="sym-1440030"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 257 · function

```
TUniqueFunction<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc(UDynamicMeshComponent & DynamicMeshComponent,bool bSkipAutoCompute)
```

AST · строки 257–290

```
259 Объявляет — EDynamicMeshComponentTangentsMode TangentsType = DynamicMeshComponent.GetTangentsType();
260 Если (TangentsType == EDynamicMeshComponentTangentsMode::ExternallyProvided)
262   Объявляет — UE::Geometry::FDynamicMesh3* RenderMesh = DynamicMeshComponent.GetRenderMesh();
264   Если (RenderMesh && RenderMesh->HasAttributes() && RenderMesh->Attributes()->HasTangentSpace())
266     Объявляет — UE::Geometry::FDynamicMeshTangents Tangents(RenderMesh);
267     Возвращает [Tangents](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { Tangents.GetTangentVectors(TriangleID, TriVtxIdx, Normal, TangentX, TangentY); }
273 Иначе
273   Если (TangentsType == EDynamicMeshComponentTangentsMode::AutoCalculated && bSkipAutoCompute == false)
275     Объявляет — const UE::Geometry::FMeshTangentsf* Tangents = DynamicMeshComponent.GetAutoCalculatedTangents();
276     Если (Tangents != nullptr)
278       Возвращает [Tangents](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { Tangents->GetTriangleVertexTangentVectors(TriangleID, TriVtxIdx, TangentX, TangentY); }
286 Возвращает [](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { UE::Geometry::VectorUtil::MakePerpVectors(Normal, TangentX, TangentY); }
```

<a id="sym-1440031"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc::__anon34851be40102

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 268 · function

```
void FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc::__anon34851be40102(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [Tangents]
269 Вызывает Tangents.GetTangentVectors(TriangleID, TriVtxIdx, Normal, TangentX, TangentY)
```

<a id="sym-1440032"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc::__anon34851be40202

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 279 · function

```
void FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc::__anon34851be40202(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [Tangents]
280 Вызывает Tangents->GetTriangleVertexTangentVectors(TriangleID, TriVtxIdx, TangentX, TangentY)
```

<a id="sym-1440033"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc::__anon34851be40302

Source/Runtime/GeometryFramework/Private/Components/MeshRenderBufferSet.cpp, строка 287 · function

```
void FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc::__anon34851be40302(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — []
288 Вызывает UE::Geometry::VectorUtil::MakePerpVectors(Normal, TangentX, TangentY)
```

<a id="sym-1440034"></a>

## FMeshRenderDecomposition::BuildAssociations

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 13 · function

```
void FMeshRenderDecomposition::BuildAssociations(const FDynamicMesh3 * Mesh)
```

AST · строки 13–28

```
15 Вызывает TriangleToGroupMap.SetNum(Mesh->MaxTriangleID())
17 Вызывает ParallelFor(Groups.Num(), [&](int32 GroupIndex) { if (IsGroup(GroupIndex)) { const FGroup& Group = GetGroup(GroupIndex); for (int32 tid : Group.Triangles) { TriangleToGroupMap[tid] = GroupIndex; } } })
```

<a id="sym-1440035"></a>

## FMeshRenderDecomposition::BuildAssociations::__anonc175403b0102

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 18 · function

```
FMeshRenderDecomposition::BuildAssociations::__anonc175403b0102(int32 GroupIndex)
```

Лямбда AST · строки 18–27

```
17 Захват лямбды — [&]
19 Если (IsGroup(GroupIndex))
21   Объявляет — const FGroup& Group = GetGroup(GroupIndex);
22   Перебор — for (int32 tid : Group.Triangles)
24     Записывает в TriangleToGroupMap[tid] значение GroupIndex
```

<a id="sym-1440036"></a>

## FMeshRenderDecomposition::BuildMaterialDecomposition

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 33 · function

```
void FMeshRenderDecomposition::BuildMaterialDecomposition(const FDynamicMesh3 * Mesh,const FComponentMaterialSet * MaterialSet,FMeshRenderDecomposition & Decomp)
```

AST · строки 33–81

```
36 Объявляет — FComponentMaterialSet LocalMaterials;
37 Вызывает LocalMaterials.Materials.Add(nullptr)
38 Объявляет — const FComponentMaterialSet* UseMaterials = (ensure(MaterialSet != nullptr)) ? MaterialSet : &LocalMaterials;
41 Объявляет — const FDynamicMeshMaterialAttribute* MaterialID = Mesh->HasAttributes() ? Mesh->Attributes()->GetMaterialID() : nullptr;
43 Объявляет — int32 NumMaterials = UseMaterials->Materials.Num();
44 Вызывает Decomp.Initialize(NumMaterials)
45 Цикл — for (int32 k = 0; k < NumMaterials; ++k)
47   Объявляет — FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(k);
48   Записывает в Group.Material значение UseMaterials->Materials[k]
51 Объявляет — TArray<int32> InvalidTris;
53 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
55   Объявляет — int32 MatIdx = 0;
56   Если (MaterialID)
58     Вызывает MaterialID->GetValue(tid, &MatIdx)
60   Если (MatIdx < NumMaterials)
62     Объявляет — FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(MatIdx);
63     Вызывает Group.Triangles.Add(tid)
65   Иначе
67     Вызывает InvalidTris.Add(tid)
74 Если (InvalidTris.Num() > 0)
76   Объявляет — int32 NewGroup = Decomp.AppendGroup();
77   Объявляет — FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(NewGroup);
78   Записывает в Group.Triangles значение MoveTemp(InvalidTris)
79   Записывает в Group.Material значение nullptr
```

<a id="sym-1440037"></a>

## CollectSubDecomposition

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 88 · function

```
void CollectSubDecomposition(const FDynamicMesh3 * Mesh,const TArray<int32> & Triangles,UMaterialInterface * Material,FMeshRenderDecomposition & Decomp,int32 MaxChunkSize,FCriticalSection & DecompLock)
```

AST · строки 88–157

```
96 Объявляет — int32 MaxTrisPerGroup = MaxChunkSize;
97 Если (Triangles.Num() < MaxTrisPerGroup)
99   Вызывает DecompLock.Lock()
100   Объявляет — int32 i = Decomp.AppendGroup();
101   Объявляет — FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(i);
102   Вызывает DecompLock.Unlock()
103   Записывает в Group.Triangles значение Triangles
104   Записывает в Group.Material значение Material
105   Завершает вызов без значения
108 Объявляет — FDynamicMeshAABBTree3 Spatial(Mesh, false);
109 Вызывает Spatial.SetBuildOptions(MaxTrisPerGroup)
110 Вызывает Spatial.Build(Triangles)
112 Объявляет — TArray<int32> ActiveSet;
113 Объявляет — TArray<int32> SpillSet;
115 Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Collector;
116 Записывает в Collector.BeginBoxTrianglesF значение [&](int, int) { ActiveSet.Reset(); ActiveSet.Reserve(MaxTrisPerGroup); }
121 Записывает в Collector.NextTriangleF значение [&](int32 TriangleID) { ActiveSet.Add(TriangleID); }
125 Записывает в Collector.EndBoxTrianglesF значение [&](int) { if (ActiveSet.Num() > 0) { if (ActiveSet.Num() < 100) { SpillSet.Append(ActiveSet); } else { DecompLock.Lock(); int32 i = Decomp.AppendGroup(); FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(i); DecompLock.Unlock(); Group.Triangles = MoveTemp(ActiveSet); Group.Material = Material; } } }
144 Вызывает Spatial.DoTraversal(Collector)
146 Если (SpillSet.Num() > 0)
150   Вызывает DecompLock.Lock()
151   Объявляет — int32 i = Decomp.AppendGroup();
152   Объявляет — FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(i);
153   Вызывает DecompLock.Unlock()
154   Записывает в Group.Triangles значение MoveTemp(SpillSet)
155   Записывает в Group.Material значение Material
```

<a id="sym-1440038"></a>

## CollectSubDecomposition::__anonc175403b0202

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 117 · function

```
CollectSubDecomposition::__anonc175403b0202(int, int)
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [&]
118 Вызывает ActiveSet.Reset()
119 Вызывает ActiveSet.Reserve(MaxTrisPerGroup)
```

<a id="sym-1440039"></a>

## CollectSubDecomposition::__anonc175403b0302

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 122 · function

```
CollectSubDecomposition::__anonc175403b0302(int32 TriangleID)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&]
123 Вызывает ActiveSet.Add(TriangleID)
```

<a id="sym-1440040"></a>

## CollectSubDecomposition::__anonc175403b0402

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 126 · function

```
CollectSubDecomposition::__anonc175403b0402(int)
```

Лямбда AST · строки 126–143

```
125 Захват лямбды — [&]
127 Если (ActiveSet.Num() > 0)
129   Если (ActiveSet.Num() < 100)
131     Вызывает SpillSet.Append(ActiveSet)
133   Иначе
135     Вызывает DecompLock.Lock()
136     Объявляет — int32 i = Decomp.AppendGroup();
137     Объявляет — FMeshRenderDecomposition::FGroup& Group = Decomp.GetGroup(i);
138     Вызывает DecompLock.Unlock()
139     Записывает в Group.Triangles значение MoveTemp(ActiveSet)
140     Записывает в Group.Material значение Material
```

<a id="sym-1440041"></a>

## FMeshRenderDecomposition::BuildChunkedDecomposition

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 165 · function

```
void FMeshRenderDecomposition::BuildChunkedDecomposition(const FDynamicMesh3 * Mesh,const FComponentMaterialSet * MaterialSet,FMeshRenderDecomposition & Decomp,int32 MaxChunkSize)
```

AST · строки 165–177

```
167 Объявляет — TUniquePtr<FMeshRenderDecomposition> MaterialDecomp = MakeUnique<FMeshRenderDecomposition>();
168 Вызывает BuildMaterialDecomposition(Mesh, MaterialSet, *MaterialDecomp)
169 Объявляет — int32 NumMatGroups = MaterialDecomp->Num();
171 Объявляет — FCriticalSection Lock;
172 Вызывает ParallelFor(NumMatGroups, [&](int32 k) { const FMeshRenderDecomposition::FGroup& Group = MaterialDecomp->GetGroup(k); CollectSubDecomposition(Mesh, Group.Triangles, Group.Material, Decomp, MaxChunkSize, Lock); })
```

<a id="sym-1440042"></a>

## FMeshRenderDecomposition::BuildChunkedDecomposition::__anonc175403b0502

Source/Runtime/GeometryFramework/Private/Components/MeshRenderDecomposition.cpp, строка 173 · function

```
FMeshRenderDecomposition::BuildChunkedDecomposition::__anonc175403b0502(int32 k)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [&]
174 Объявляет — const FMeshRenderDecomposition::FGroup& Group = MaterialDecomp->GetGroup(k);
175 Вызывает CollectSubDecomposition(Mesh, Group.Triangles, Group.Material, Decomp, MaxChunkSize, Lock)
```

<a id="sym-1440043"></a>

## ADynamicMeshActor::ADynamicMeshActor

Source/Runtime/GeometryFramework/Private/DynamicMeshActor.cpp, строка 13 · function

```
ADynamicMeshActor::ADynamicMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–26

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в DynamicMeshComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("DynamicMeshComponent"))
17 Вызывает DynamicMeshComponent->SetMobility(EComponentMobility::Movable)
18 Вызывает DynamicMeshComponent->SetGenerateOverlapEvents(false)
19 Вызывает DynamicMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
21 Записывает в DynamicMeshComponent->CollisionType значение ECollisionTraceFlag::CTF_UseDefault
23 Вызывает DynamicMeshComponent->SetMaterial(0, UMaterial::GetDefaultMaterial(MD_Surface))
25 Вызывает SetRootComponent(DynamicMeshComponent)
```

<a id="sym-1440044"></a>

## ADynamicMeshActor::GetComputeMeshPool

Source/Runtime/GeometryFramework/Private/DynamicMeshActor.cpp, строка 29 · function

```
UDynamicMeshPool * ADynamicMeshActor::GetComputeMeshPool()
```

AST · строки 29–36

```
31 Если (DynamicMeshPool == nullptr && bEnableComputeMeshPool)
33   Записывает в DynamicMeshPool значение NewObject<UDynamicMeshPool>()
35 Возвращает DynamicMeshPool
```

<a id="sym-1440045"></a>

## ADynamicMeshActor::AllocateComputeMesh

Source/Runtime/GeometryFramework/Private/DynamicMeshActor.cpp, строка 39 · function

```
UDynamicMesh * ADynamicMeshActor::AllocateComputeMesh()
```

AST · строки 39–52

```
41 Если (bEnableComputeMeshPool)
43   Объявляет — UDynamicMeshPool* UsePool = GetComputeMeshPool();
44   Если (UsePool)
46     Возвращает UsePool->RequestMesh()
51 Возвращает NewObject<UDynamicMesh>(this)
```

<a id="sym-1440046"></a>

## ADynamicMeshActor::ReleaseComputeMesh

Source/Runtime/GeometryFramework/Private/DynamicMeshActor.cpp, строка 55 · function

```
bool ADynamicMeshActor::ReleaseComputeMesh(UDynamicMesh * Mesh)
```

AST · строки 55–67

```
57 Если (bEnableComputeMeshPool && Mesh)
59   Объявляет — UDynamicMeshPool* UsePool = GetComputeMeshPool();
60   Если (UsePool != nullptr)
62     Вызывает UsePool->ReturnMesh(Mesh)
63     Возвращает true
66 Возвращает false
```

<a id="sym-1440047"></a>

## ADynamicMeshActor::ReleaseAllComputeMeshes

Source/Runtime/GeometryFramework/Private/DynamicMeshActor.cpp, строка 70 · function

```
void ADynamicMeshActor::ReleaseAllComputeMeshes()
```

AST · строки 70–77

```
72 Объявляет — UDynamicMeshPool* UsePool = GetComputeMeshPool();
73 Если (UsePool)
75   Вызывает UsePool->ReturnAllMeshes()
```

<a id="sym-1440048"></a>

## ADynamicMeshActor::FreeAllComputeMeshes

Source/Runtime/GeometryFramework/Private/DynamicMeshActor.cpp, строка 79 · function

```
void ADynamicMeshActor::FreeAllComputeMeshes()
```

AST · строки 79–86

```
81 Объявляет — UDynamicMeshPool* UsePool = GetComputeMeshPool();
82 Если (UsePool)
84   Вызывает UsePool->FreeAllMeshes()
```

<a id="sym-1440049"></a>

## FGeometryFrameworkModule::StartupModule

Source/Runtime/GeometryFramework/Private/GeometryFrameworkModule.cpp, строка 17 · function

```
void FGeometryFrameworkModule::StartupModule()
```

AST · строки 17–34

```
19 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FGeometryFrameworkModule::OnPostEngineInit)
21 Ветка препроцессора — #if WITH_EDITOR
22   Если (!IsRunningGame() && !IsRunningDedicatedServer())
24     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
27     Если (TSharedPtr<FFilterCategory> GeometryFilterCategory = LevelEditorModule.GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::Geometry()))
29       Объявляет — TSharedRef<FCustomClassFilterData> DynamicMeshActorClassData = MakeShared<FCustomClassFilterData>(ADynamicMeshActor::StaticClass(), GeometryFilterCategory, FLinearColor::White);
30       Вызывает LevelEditorModule.AddCustomClassFilterToOutliner(DynamicMeshActorClassData)
```

<a id="sym-1440050"></a>

## FGeometryFrameworkModule::OnPostEngineInit

Source/Runtime/GeometryFramework/Private/GeometryFrameworkModule.cpp, строка 36 · function

```
void FGeometryFrameworkModule::OnPostEngineInit()
```

Передаёт управление UBaseDynamicMeshComponent::InitializeDefaultMaterials без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–41

```
40 Вызывает UBaseDynamicMeshComponent::InitializeDefaultMaterials()
```

<a id="sym-1440051"></a>

## FGeometryFrameworkModule::ShutdownModule

Source/Runtime/GeometryFramework/Private/GeometryFrameworkModule.cpp, строка 43 · function

```
void FGeometryFrameworkModule::ShutdownModule()
```

AST · строки 43–46

```
45 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-1440052"></a>

## UE::Private::UDynamicMeshLocal::DisplayCriticalWarningMessage

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 45 · function

```
void UE::Private::UDynamicMeshLocal::DisplayCriticalWarningMessage(const FText & InMessage,float ExpireDuration=5.0f)
```

AST · строки 45–54

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Объявляет — FNotificationInfo Info(InMessage);
49   Записывает в Info.ExpireDuration значение ExpireDuration
50   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
53 Вызывает UE_LOGF(LogGeometry, Warning, "%ls", *InMessage.ToString())
```

<a id="sym-1440053"></a>

## UDynamicMesh::UDynamicMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 58 · function

```
UDynamicMesh::UDynamicMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–62

```
59 Инициализирует — : Super(ObjectInitializer)
61 Вызывает InitializeNewMesh()
```

<a id="sym-1440054"></a>

## UDynamicMesh::InitializeNewMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 65 · function

```
void UDynamicMesh::InitializeNewMesh()
```

AST · строки 65–69

```
67 Записывает в Mesh значение MakeUnique<FDynamicMesh3>(EMeshComponents::FaceGroups)
68 Вызывает InitializeMesh()
```

<a id="sym-1440055"></a>

## UDynamicMesh::Reset

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 71 · function

```
UDynamicMesh * UDynamicMesh::Reset()
```

AST · строки 71–81

```
73 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
74 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::GeneralEdit
75 Вызывает EditMeshInternal([this](FDynamicMesh3& EditMesh) { check(&EditMesh == Mesh.Get()); // assuming that EditMesh is internal mesh here... InitializeMesh(); }, ChangeInfo)
80 Возвращает this
```

<a id="sym-1440056"></a>

## UDynamicMesh::Reset::__anonf2a1d4630102

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 76 · function

```
UDynamicMesh::Reset::__anonf2a1d4630102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this]
77 Вызывает check(&EditMesh == Mesh.Get())
78 Вызывает InitializeMesh()
```

<a id="sym-1440057"></a>

## UDynamicMesh::ResetToCube

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 83 · function

```
UDynamicMesh * UDynamicMesh::ResetToCube()
```

AST · строки 83–97

```
85 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
86 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::GeneralEdit
87 Вызывает EditMeshInternal([this](FDynamicMesh3& EditMesh) { EditMesh.Clear(); FMinimalBoxMeshGenerator BoxGen; BoxGen.Box = UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 50.0 * FVector3d::One()); EditMesh = FDynamicMesh3(&BoxGen.Generate()); EditMesh.EnableTriangleGroups(); EditMesh.Attributes()->EnableMaterialID(); }, ChangeInfo)
96 Возвращает this
```

<a id="sym-1440058"></a>

## UDynamicMesh::ResetToCube::__anonf2a1d4630202

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 88 · function

```
UDynamicMesh::ResetToCube::__anonf2a1d4630202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 88–95

```
87 Захват лямбды — [this]
89 Вызывает EditMesh.Clear()
90 Объявляет — FMinimalBoxMeshGenerator BoxGen;
91 Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 50.0 * FVector3d::One())
92 Записывает в EditMesh значение FDynamicMesh3(&BoxGen.Generate())
93 Вызывает EditMesh.EnableTriangleGroups()
94 Вызывает EditMesh.Attributes()->EnableMaterialID()
```

<a id="sym-1440059"></a>

## UDynamicMesh::InitializeMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 100 · function

```
void UDynamicMesh::InitializeMesh()
```

AST · строки 100–111

```
102 Вызывает Mesh->Clear()
103 Вызывает Mesh->EnableTriangleGroups()
104 Вызывает Mesh->EnableAttributes()
105 Вызывает Mesh->Attributes()->EnableMaterialID()
107 Если (MeshGenerator != nullptr && bEnableMeshGenerator)
109   Вызывает MeshGenerator->Generate(*Mesh)
```

<a id="sym-1440060"></a>

## UDynamicMesh::IsEmpty

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 114 · function

```
bool UDynamicMesh::IsEmpty() const
```

AST · строки 114–117

```
116 Возвращает Mesh->TriangleCount() == 0
```

<a id="sym-1440061"></a>

## UDynamicMesh::GetTriangleCount

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 119 · function

```
int32 UDynamicMesh::GetTriangleCount() const
```

Возвращает результат Mesh->TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает Mesh->TriangleCount()
```

<a id="sym-1440062"></a>

## UDynamicMesh::SetMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 125 · function

```
void UDynamicMesh::SetMesh(const UE::Geometry::FDynamicMesh3 & MoveMesh)
```

AST · строки 125–132

```
127 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
128 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::GeneralEdit
129 Вызывает EditMeshInternal([&](FDynamicMesh3& EditMesh) { EditMesh = MoveMesh; }, ChangeInfo)
```

<a id="sym-1440063"></a>

## UDynamicMesh::SetMesh::__anonf2a1d4630302

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 129 · function

```
UDynamicMesh::SetMesh::__anonf2a1d4630302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 129–131

```
129 Захват лямбды — [&]
130 Записывает в EditMesh значение MoveMesh
```

<a id="sym-1440064"></a>

## UDynamicMesh::SetMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 134 · function

```
void UDynamicMesh::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

AST · строки 134–141

```
136 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
137 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::GeneralEdit
138 Вызывает EditMeshInternal([&](FDynamicMesh3& EditMesh) { EditMesh = MoveTemp(MoveMesh); }, ChangeInfo)
```

<a id="sym-1440065"></a>

## UDynamicMesh::SetMesh::__anonf2a1d4630402

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 138 · function

```
UDynamicMesh::SetMesh::__anonf2a1d4630402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 138–140

```
138 Захват лямбды — [&]
139 Записывает в EditMesh значение MoveTemp(MoveMesh)
```

<a id="sym-1440066"></a>

## UDynamicMesh::ProcessMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 143 · function

```
void UDynamicMesh::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

AST · строки 143–146

```
145 Вызывает ProcessFunc(GetMeshRef())
```

<a id="sym-1440067"></a>

## UDynamicMesh::EditMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 148 · function

```
void UDynamicMesh::EditMesh(TFunctionRef<void (FDynamicMesh3 &)> EditFunc,EDynamicMeshChangeType ChangeType,EDynamicMeshAttributeChangeFlags ChangeFlags,bool bDeferChangeEvents)
```

AST · строки 148–157

```
153 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
154 Записывает в ChangeInfo.Type значение ChangeType
155 Записывает в ChangeInfo.Flags значение ChangeFlags
156 Вызывает EditMeshInternal(EditFunc, ChangeInfo, bDeferChangeEvents)
```

<a id="sym-1440068"></a>

## UDynamicMesh::EditMeshInternal

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 159 · function

```
void UDynamicMesh::EditMeshInternal(TFunctionRef<void (FDynamicMesh3 &)> EditFunc,const FDynamicMeshChangeInfo & ChangeInfo,bool bDeferChangeEvents)
```

AST · строки 159–186

```
161 Если (!bDeferChangeEvents)
163   Вызывает PreMeshChangedEvent.Broadcast(this, ChangeInfo)
165 Вызывает EditFunc(GetMeshRef())
168 Если (Mesh->HasTriangleGroups() == false)
170   Вызывает Mesh->EnableTriangleGroups()
172 Если (Mesh->HasAttributes() == false)
174   Вызывает Mesh->EnableAttributes()
176 Если (Mesh->Attributes()->HasMaterialID() == false)
178   Вызывает Mesh->Attributes()->EnableMaterialID()
181 Если (!bDeferChangeEvents)
183   Вызывает MeshChangedEvent.Broadcast(this, ChangeInfo)
184   Вызывает MeshModifiedBPEvent.Broadcast(this)
```

<a id="sym-1440069"></a>

## UDynamicMesh::ExtractMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 189 · function

```
TUniquePtr<FDynamicMesh3> UDynamicMesh::ExtractMesh()
```

AST · строки 189–194

```
191 Объявляет — TUniquePtr<FDynamicMesh3> ReturnMesh = MoveTemp(Mesh);
192 Вызывает InitializeNewMesh()
193 Возвращает ReturnMesh
```

<a id="sym-1440070"></a>

## UDynamicMesh::SetMeshGenerator

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 198 · function

```
void UDynamicMesh::SetMeshGenerator(TObjectPtr<UDynamicMeshGenerator> NewGenerator)
```

Выполняет присваивание MeshGenerator из NewGenerator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в MeshGenerator значение NewGenerator
```

<a id="sym-1440071"></a>

## UDynamicMesh::ClearMeshGenerator

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 203 · function

```
void UDynamicMesh::ClearMeshGenerator()
```

Выполняет присваивание MeshGenerator из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в MeshGenerator значение nullptr
```

<a id="sym-1440072"></a>

## UDynamicMesh::Regenerate

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 208 · function

```
void UDynamicMesh::Regenerate()
```

AST · строки 208–214

```
210 Если (MeshGenerator != nullptr && bEnableMeshGenerator)
212   Вызывает Reset()
```

<a id="sym-1440073"></a>

## UDynamicMesh::PostRealtimeUpdate

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 217 · function

```
void UDynamicMesh::PostRealtimeUpdate()
```

Передаёт управление MeshRealtimeUpdateEvent.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает MeshRealtimeUpdateEvent.Broadcast(this)
```

<a id="sym-1440074"></a>

## UDynamicMesh::ApplyChange

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 223 · function

```
void UDynamicMesh::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

AST · строки 223–284

```
225 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
226 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::MeshVertexChange
227 Записывает в ChangeInfo.VertexChange значение Change
228 Записывает в ChangeInfo.bIsRevertChange значение bRevert
230 Вызывает EditMeshInternal([&](FDynamicMesh3& EditMesh) { bool bHavePositions = Change->bHaveVertexPositions; bool bHaveColors = Change->bHaveVertexColors && EditMesh.HasVertexColors(); int32 NV = Change->Vertices.Num(); const TArray<FVector3d>& Positions = (bRevert) ? Change->OldPositions : Change->NewPositions; const TArray<FVector3f>& Colors = (bRevert) ? Change->OldColors : Change->NewColors; for (int32 k = 0; k < NV; ++k) { int32 vid = Change->Vertices[k]; if (EditMesh.IsVertex(vid)) { if (bHavePositions) { EditMesh.SetVertex(vid, Positions[k]); } if (bHaveColors) { EditMesh.SetVertexColor(vid, Colors[k]); } } } if (Change->bHaveOverlayNormals && EditMesh.HasAttributes() && EditMesh.Attributes()->PrimaryNormals()) { FDynamicMeshNormalOverlay* Overlay = EditMesh.Attributes()->PrimaryNormals(); int32 NumNormals = Change->Normals.Num(); const TArray<FVector3f>& UseNormals = (bRevert) ? Change->OldNormals : Change->NewNormals; for (int32 k = 0; k < NumNormals; ++k) { int32 elemid = Change->Normals[k]; if (Overlay->IsElement(elemid)) { Overlay->SetElement(elemid, UseNormals[k]); } } } if (Change->bHaveOverlayUVs && EditMesh.HasAttributes() && EditMesh.Attributes()->PrimaryUV()) { FDynamicMeshUVOverlay* Overlay = EditMesh.Attributes()->PrimaryUV(); int32 NumUVs = Change->UVs.Num(); const TArray<FVector2f>& UseUVs = (bRevert) ? Change->OldUVs : Change->NewUVs; for (int32 k = 0; k < NumUVs; ++k) { int32 elemid = Change->UVs[k]; if (Overlay->IsElement(elemid)) { Overlay->SetElement(elemid, UseUVs[k]); } } } }, ChangeInfo)
```

<a id="sym-1440075"></a>

## UDynamicMesh::ApplyChange::__anonf2a1d4630502

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 231 · function

```
UDynamicMesh::ApplyChange::__anonf2a1d4630502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 231–283

```
230 Захват лямбды — [&]
232 Объявляет — bool bHavePositions = Change->bHaveVertexPositions;
233 Объявляет — bool bHaveColors = Change->bHaveVertexColors && EditMesh.HasVertexColors();
235 Объявляет — int32 NV = Change->Vertices.Num();
236 Объявляет — const TArray<FVector3d>& Positions = (bRevert) ? Change->OldPositions : Change->NewPositions;
237 Объявляет — const TArray<FVector3f>& Colors = (bRevert) ? Change->OldColors : Change->NewColors;
238 Цикл — for (int32 k = 0; k < NV; ++k)
240   Объявляет — int32 vid = Change->Vertices[k];
241   Если (EditMesh.IsVertex(vid))
243     Если (bHavePositions)
245       Вызывает EditMesh.SetVertex(vid, Positions[k])
247     Если (bHaveColors)
249       Вызывает EditMesh.SetVertexColor(vid, Colors[k])
254 Если (Change->bHaveOverlayNormals && EditMesh.HasAttributes() && EditMesh.Attributes()->PrimaryNormals())
256   Объявляет — FDynamicMeshNormalOverlay* Overlay = EditMesh.Attributes()->PrimaryNormals();
257   Объявляет — int32 NumNormals = Change->Normals.Num();
258   Объявляет — const TArray<FVector3f>& UseNormals = (bRevert) ? Change->OldNormals : Change->NewNormals;
259   Цикл — for (int32 k = 0; k < NumNormals; ++k)
261     Объявляет — int32 elemid = Change->Normals[k];
262     Если (Overlay->IsElement(elemid))
264       Вызывает Overlay->SetElement(elemid, UseNormals[k])
269 Если (Change->bHaveOverlayUVs && EditMesh.HasAttributes() && EditMesh.Attributes()->PrimaryUV())
271   Объявляет — FDynamicMeshUVOverlay* Overlay = EditMesh.Attributes()->PrimaryUV();
272   Объявляет — int32 NumUVs = Change->UVs.Num();
273   Объявляет — const TArray<FVector2f>& UseUVs = (bRevert) ? Change->OldUVs : Change->NewUVs;
274   Цикл — for (int32 k = 0; k < NumUVs; ++k)
276     Объявляет — int32 elemid = Change->UVs[k];
277     Если (Overlay->IsElement(elemid))
279       Вызывает Overlay->SetElement(elemid, UseUVs[k])
```

<a id="sym-1440076"></a>

## UDynamicMesh::ApplyChange

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 286 · function

```
void UDynamicMesh::ApplyChange(const FMeshChange * Change,bool bRevert)
```

AST · строки 286–297

```
288 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
289 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::MeshChange
290 Записывает в ChangeInfo.MeshChange значение Change
291 Записывает в ChangeInfo.bIsRevertChange значение bRevert
293 Вызывает EditMeshInternal([&](FDynamicMesh3& EditMesh) { Change->ApplyChangeToMesh(&EditMesh, bRevert); }, ChangeInfo)
```

<a id="sym-1440077"></a>

## UDynamicMesh::ApplyChange::__anonf2a1d4630602

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 294 · function

```
UDynamicMesh::ApplyChange::__anonf2a1d4630602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [&]
295 Вызывает Change->ApplyChangeToMesh(&EditMesh, bRevert)
```

<a id="sym-1440078"></a>

## UDynamicMesh::ApplyChange

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 299 · function

```
void UDynamicMesh::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

AST · строки 299–310

```
301 Объявляет — FDynamicMeshChangeInfo ChangeInfo;
302 Записывает в ChangeInfo.Type значение EDynamicMeshChangeType::MeshReplacementChange
303 Записывает в ChangeInfo.ReplaceChange значение Change
304 Записывает в ChangeInfo.bIsRevertChange значение bRevert
306 Вызывает EditMeshInternal([&](FDynamicMesh3& EditMesh) { EditMesh.Copy(*Change->GetMesh(bRevert)); }, ChangeInfo)
```

<a id="sym-1440079"></a>

## UDynamicMesh::ApplyChange::__anonf2a1d4630702

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 307 · function

```
UDynamicMesh::ApplyChange::__anonf2a1d4630702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [&]
308 Вызывает EditMesh.Copy(*Change->GetMesh(bRevert))
```

<a id="sym-1440080"></a>

## UDynamicMesh::Serialize

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 313 · function

```
void UDynamicMesh::Serialize(FArchive & Ar)
```

AST · строки 313–332

```
315 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDynamicMesh::Serialize)
317 Вызывает Super::Serialize(Ar)
320 Если (Ar.IsTransacting() || UE::Transaction::DiffUtil::IsGeneratingDiffableObject(Ar))
322   Завершает вызов без значения
325 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
327 Если (Ar.IsLoading())
329   Вызывает InitializeNewMesh()
331 Операция — Ar << *Mesh
```

<a id="sym-1440081"></a>

## UE::Local::FDynamicMeshCopyHelper::Initialize

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 361 · function

```
void UE::Local::FDynamicMeshCopyHelper::Initialize()
```

AST · строки 361–369

```
363 Объявляет — static bool bInitialized = false;
364 Если (!bInitialized)
366   Записывает в KeyGenerator значение FRandomStream( (int32)FDateTime::UtcNow().ToUnixTimestamp() )
367   Записывает в bInitialized значение true
```

<a id="sym-1440082"></a>

## UE::Local::FDynamicMeshCopyHelper::DiscardExpiredMeshes

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 371 · function

```
void UE::Local::FDynamicMeshCopyHelper::DiscardExpiredMeshes()
```

AST · строки 371–387

```
373 Объявляет — const int32 ExpiryTimeoutInSeconds = CVarDynamicMeshDupeHelperTimeout.GetValueOnGameThread();
375 Объявляет — TArray<int32> ToRemove;
376 Перебор — for (TPair<int32, FStashedMesh>& Pair : StashedMeshes)
378   Если ((FDateTime::Now() - Pair.Value.Timestamp).GetTotalSeconds() > (double)ExpiryTimeoutInSeconds)
380     Вызывает ToRemove.Add(Pair.Key)
383 Перебор — for (int32 id : ToRemove)
385   Вызывает StashedMeshes.Remove(id)
```

<a id="sym-1440083"></a>

## UE::Local::FDynamicMeshCopyHelper::StashMeshReference

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 389 · function

```
int32 UE::Local::FDynamicMeshCopyHelper::StashMeshReference(UDynamicMesh * SourceMesh)
```

AST · строки 389–401

```
391 Вызывает Initialize()
392 Объявляет — int32 MeshKey = FMath::Abs((int32)KeyGenerator.GetUnsignedInt());
394 Объявляет — FStashedMesh NewMesh;
395 Записывает в NewMesh.Timestamp значение FDateTime::Now()
396 Записывает в NewMesh.SourceMesh значение SourceMesh
397 Вызывает StashedMeshes.Add(MeshKey, MoveTemp(NewMesh))
399 Вызывает DiscardExpiredMeshes()
400 Возвращает MeshKey
```

<a id="sym-1440084"></a>

## UE::Local::FDynamicMeshCopyHelper::ExtractStashedMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 403 · function

```
TUniquePtr<FDynamicMesh3> UE::Local::FDynamicMeshCopyHelper::ExtractStashedMesh(int32 MeshKey)
```

AST · строки 403–423

```
405 Объявляет — TUniquePtr<FDynamicMesh3> ReturnMesh;
406 Объявляет — FStashedMesh* Found = StashedMeshes.Find(MeshKey);
407 Если (Found != nullptr && Found->SourceMesh.IsValid())
409   Записывает в ReturnMesh значение MakeUnique<FDynamicMesh3>()
410   Объявляет — UDynamicMesh* SourceMesh = Found->SourceMesh.Get();
411   Если (SourceMesh)
414     Вызывает SourceMesh->ProcessMesh([&](const FDynamicMesh3& EditMesh) { *ReturnMesh = EditMesh; })
421 Вызывает DiscardExpiredMeshes()
422 Возвращает ReturnMesh
```

<a id="sym-1440085"></a>

## UE::Local::FDynamicMeshCopyHelper::ExtractStashedMesh::__anonf2a1d4630802

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 415 · function

```
UE::Local::FDynamicMeshCopyHelper::ExtractStashedMesh::__anonf2a1d4630802(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [&]
416 Записывает в *ReturnMesh значение EditMesh
```

<a id="sym-1440086"></a>

## UDynamicMesh::ExportCustomProperties

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 432 · function

```
void UDynamicMesh::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 432–506

```
435 Если (Mesh->TriangleCount() == 0 && Mesh->VertexCount() == 0)
437   Завершает вызов без значения
472 Вызывает Super::ExportCustomProperties(Out, Indent)
473 Вызывает Out.Logf(TEXT("%sCustomProperties "), FCString::Spc(Indent))
474 Вызывает Out.Logf(TEXT("MeshData "))
477 Объявляет — int32 StashedKey = UE::Local::FDynamicMeshCopyHelper::StashMeshReference(this);
478 Вызывает Out.Logf(TEXT("MESHKEY=%d "), StashedKey)
480 Если (Mesh->TriangleCount() < CVarDynamicMeshTextBasedDupeTriangleCountThreshold.GetValueOnGameThread())
483   Объявляет — TArray<uint8> MeshWriteBuffer;
484   Объявляет — FMemoryWriter MemWriter(MeshWriteBuffer);
485   Вызывает Mesh->Serialize(MemWriter)
487   Объявляет — FString Base64String = FBase64::Encode(MeshWriteBuffer);
494   Цикл — for (int32 k = 0; k < Base64String.Len(); ++k)
496     Если (Base64String[k] == '/')
498       Записывает в Base64String[k] значение '-'
502   Вызывает Out.Logf(TEXT("MESHDATALEN=%d MESHDATA=%s"), Base64String.Len(), *Base64String)
505 Вызывает Out.Logf(TEXT("\r\n"))
```

<a id="sym-1440087"></a>

## UDynamicMesh::ImportCustomProperties

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 509 · function

```
void UDynamicMesh::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST с фрагментами · строки 509–577

```
511 Вызывает Super::ImportCustomProperties(SourceText, Warn)
513 Если (FParse::Command(&SourceText, TEXT("MeshData")))
515   Объявляет — static const TCHAR MeshKeyToken[] = TEXT("MESHKEY=");
516   Объявляет — const TCHAR* FoundMeshKeyStart = FCString::Strifind(SourceText, MeshKeyToken);
517   Если (FoundMeshKeyStart)
519     Записывает в SourceText значение FoundMeshKeyStart + FCString::Strlen(MeshKeyToken)
520     Объявляет — int32 MeshKey = FCString::Atoi(SourceText);
521     Объявляет — TUniquePtr<FDynamicMesh3> FoundMesh = UE::Local::FDynamicMeshCopyHelper::ExtractStashedMesh(MeshKey);
522     Если (FoundMesh.IsValid() && FoundMesh->TriangleCount() > 0)
524       Вызывает InitializeNewMesh()
525       Вызывает SetMesh(MoveTemp(*FoundMesh))
526       Завершает вызов без значения
530   Объявляет — static const TCHAR MeshDataLenToken[] = TEXT("MESHDATALEN=");
531   Объявляет — const TCHAR* FoundMeshDataLenStart = FCString::Strifind(SourceText, MeshDataLenToken);
532   Если (FoundMeshDataLenStart)
534     Записывает в SourceText значение FoundMeshDataLenStart + FCString::Strlen(MeshDataLenToken)
535     Объявляет — int32 MeshDataLen = FCString::Atoi(SourceText);
537     Объявляет — static const TCHAR MeshDataToken[] = TEXT("MESHDATA=");
538     Объявляет — const TCHAR* FoundMeshDataStart = FCString::Strifind(SourceText, MeshDataToken);
539     Если (FoundMeshDataStart)
541       Записывает в SourceText значение FoundMeshDataStart + FCString::Strlen(MeshDataToken)
542       Объявляет — FString MeshData = FString::ConstructFromPtrSize(SourceText, MeshDataLen);
545       Цикл — for (int32 k = 0; k < MeshData.Len(); ++k)
547         Если (MeshData[k] == '-')
549           Записывает в MeshData[k] значение '/'
553       Объявляет — TArray<uint8> MeshReadBuffer;
554       Объявляет — bool bDecoded = FBase64::Decode(MeshData, MeshReadBuffer);
555       Если (bDecoded)
557         Объявляет — FMemoryReader MemReader(MeshReadBuffer);
558         Объявляет — FDynamicMesh3 NewMesh;
559         Вызывает NewMesh.Serialize(MemReader)
561         Вызывает InitializeNewMesh()
562         Вызывает SetMesh(MoveTemp(NewMesh))
563         Завершает вызов без значения
569   Вызывает UE::Private::UDynamicMeshLocal::DisplayCriticalWarningMessage(LOCTEXT("DynamicMeshPasteFailed", "Dynamic Mesh paste failed! See log for details."))
570   Вызывает UE_LOGF(LogGeometry, Warning, "UDynamicMesh text-based property serialization incomplete, generating box as placeholder. Try increasing geometry.DynamicMesh.TextBasedDupeTriThreshold, or geometry.DynamicMesh.DupeStashTimeout.")
571   Объявляет — FMinimalBoxMeshGenerator BoxGen;
572   Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 50.0 * FVector3d::One())
573   Объявляет — FDynamicMesh3 GenMesh(&BoxGen.Generate());
574   Вызывает GenMesh.Attributes()->EnableMaterialID()
575   Вызывает SetMesh(MoveTemp(GenMesh))
```

<a id="sym-1440088"></a>

## UDynamicMeshPool::RequestMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 594 · function

```
UDynamicMesh * UDynamicMeshPool::RequestMesh()
```

AST · строки 594–625

```
596 Объявляет — FScopeLock PoolScopeLock(&PoolAccessCs);
597 Если (CachedMeshes.Num() > 0)
599   Возвращает CachedMeshes.Pop(EAllowShrinking::No)
601 Объявляет — UDynamicMesh* NewMesh = NewObject<UDynamicMesh>();
605 Если (!ensure(AllCreatedMeshes.Num() < CVarDynamicMeshPoolMaxPoolSizeThreshold.GetValueOnAnyThread()))
607   Вызывает UE_LOGF(LogGeometry, Warning, "UDynamicMeshPool Threshold of %d Allocated Meshes exceeded! Releasing references to all current meshes and forcing a garbage collection.", CVarDynamicMeshPoolMaxPoolSizeThreshold.GetValueOnAnyThread())
608   Вызывает AllCreatedMeshes.Reset()
610   Если (IsInGameThread())
612     Вызывает GEngine->ForceGarbageCollection(true)
614   Иначе
616     Вызывает AsyncTask(ENamedThreads::GameThread, []() { GEngine->ForceGarbageCollection(true); })
623 Вызывает AllCreatedMeshes.Add(NewMesh)
624 Возвращает NewMesh
```

<a id="sym-1440089"></a>

## UDynamicMeshPool::RequestMesh::__anonf2a1d4630902

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 617 · function

```
UDynamicMeshPool::RequestMesh::__anonf2a1d4630902()
```

Лямбда AST · строки 617–619

```
616 Захват лямбды — []
618 Вызывает GEngine->ForceGarbageCollection(true)
```

<a id="sym-1440090"></a>

## UDynamicMeshPool::ReturnMesh

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 629 · function

```
void UDynamicMeshPool::ReturnMesh(UDynamicMesh * Mesh)
```

AST · строки 629–640

```
631 Объявляет — FScopeLock PoolScopeLock(&PoolAccessCs);
632 Если ( ensure(Mesh) && ensure(AllCreatedMeshes.Contains(Mesh)) )
634   Вызывает Mesh->Reset()
635   Если (ensure(CachedMeshes.Contains(Mesh) == false))
637     Вызывает CachedMeshes.Add(Mesh)
```

<a id="sym-1440091"></a>

## UDynamicMeshPool::ReturnAllMeshes

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 643 · function

```
void UDynamicMeshPool::ReturnAllMeshes()
```

AST · строки 643–658

```
645 Объявляет — FScopeLock PoolScopeLock(&PoolAccessCs);
646 Записывает в CachedMeshes значение AllCreatedMeshes
647 Перебор — for (UDynamicMesh* Mesh : CachedMeshes)
649   Если (Mesh)
651     Вызывает Mesh->Reset()
656 Объявляет — int32 Removed = CachedMeshes.RemoveAll([](UDynamicMesh* Mesh) { return Mesh == nullptr; });
657 Вызывает ensure(Removed == 0)
```

<a id="sym-1440092"></a>

## UDynamicMeshPool::ReturnAllMeshes::__anonf2a1d4630a02

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 656 · function

```
UDynamicMeshPool::ReturnAllMeshes::__anonf2a1d4630a02(UDynamicMesh* Mesh)
```

Лямбда AST · строки 656–656

```
656 Захват лямбды — []
656 Возвращает Mesh == nullptr
```

<a id="sym-1440093"></a>

## UDynamicMeshPool::FreeAllMeshes

Source/Runtime/GeometryFramework/Private/UDynamicMesh.cpp, строка 660 · function

```
void UDynamicMeshPool::FreeAllMeshes()
```

AST · строки 660–665

```
662 Объявляет — FScopeLock PoolScopeLock(&PoolAccessCs);
663 Вызывает CachedMeshes.Reset()
664 Вызывает AllCreatedMeshes.Reset()
```

<a id="sym-1440094"></a>

## FMeshChange::FMeshChange

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 34 · prototype

```
FMeshChange::FMeshChange()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439777)

<a id="sym-1440095"></a>

## FMeshChange::FMeshChange

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 35 · prototype

```
FMeshChange::FMeshChange(TUniquePtr<UE::Geometry::FDynamicMeshChange> DynamicMeshChangeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440096"></a>

## FMeshChange::~FMeshChange

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 36 · prototype

```
FMeshChange::~FMeshChange()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439779)

<a id="sym-1440097"></a>

## FMeshChange::Apply

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 44 · prototype

```
void FMeshChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439780)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-1440098"></a>

## FMeshChange::Revert

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 47 · prototype

```
void FMeshChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439781)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-1440099"></a>

## FMeshChange::ProcessChangeVertices

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 50 · prototype

```
void FMeshChange::ProcessChangeVertices(const UE::Geometry::FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

Комментарий исходника

```
FRegionMeshChangeBase API -- builds an array of all vertices changed and passes to the ProcessFn lambda
```

<a id="sym-1440100"></a>

## FMeshChange::ToString

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 53 · prototype

```
FString FMeshChange::ToString() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439783)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-1440101"></a>

## FMeshChange::ApplyChangeToMesh

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 62 · prototype

```
void FMeshChange::ApplyChangeToMesh(UE::Geometry::FDynamicMesh3 * Mesh,bool bRevert) const
```

Комментарий исходника

```
Apply embedded DynamicMeshChange to given Mesh. This function is for 
change-targets to call, when passed a FMeshChange to apply to a Mesh they own. 
This allows FMeshChange subclasses to customize the change behavior if necessary.
The default behavior just forwards the call to DynamicMeshChange->Apply(Mesh, bRevert).
```

<a id="sym-1440102"></a>

## IMeshCommandChangeTarget::ApplyChange

Source/Runtime/GeometryFramework/Public/Changes/MeshChange.h, строка 81 · prototype

```
void IMeshCommandChangeTarget::ApplyChange(const FMeshChange * Change,bool bRevert)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440103"></a>

## FMeshRegionChangeBase::ProcessChangeVertices

Source/Runtime/GeometryFramework/Public/Changes/MeshRegionChange.h, строка 16 · prototype

```
void FMeshRegionChangeBase::ProcessChangeVertices(const UE::Geometry::FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440104"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 18 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-1440105"></a>

## FMeshReplacementChange::FMeshReplacementChange

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 31 · prototype

```
FMeshReplacementChange::FMeshReplacementChange()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439785)

<a id="sym-1440106"></a>

## FMeshReplacementChange::FMeshReplacementChange

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 32 · prototype

```
FMeshReplacementChange::FMeshReplacementChange(TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> Before,TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> After)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439786)

<a id="sym-1440107"></a>

## FMeshReplacementChange::GetMesh

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 34 · function

```
const TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> & FMeshReplacementChange::GetMesh(bool bRevert) const
```

Выбирает возвращаемое выражение по условию bRevert. При истинном условии вычисляется Before, при ложном — After.

Границы Ctags · строки 34–37

```
36 Возвращает bRevert ? Before : After
```

<a id="sym-1440108"></a>

## FMeshReplacementChange::Apply

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 43 · prototype

```
void FMeshReplacementChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439787)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-1440109"></a>

## FMeshReplacementChange::Revert

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 46 · prototype

```
void FMeshReplacementChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439788)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-1440110"></a>

## FMeshReplacementChange::ProcessChangeVertices

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 49 · prototype

```
void FMeshReplacementChange::ProcessChangeVertices(const UE::Geometry::FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

Комментарий исходника

```
FRegionMeshChangeBase API -- passes all mesh vertex IDs as an array to the ProcessFn lambda
```

<a id="sym-1440111"></a>

## FMeshReplacementChange::ToString

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 52 · prototype

```
FString FMeshReplacementChange::ToString() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439790)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-1440112"></a>

## IMeshReplacementCommandChangeTarget::ApplyChange

Source/Runtime/GeometryFramework/Public/Changes/MeshReplacementChange.h, строка 71 · prototype

```
void IMeshReplacementCommandChangeTarget::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440113"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 12 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-1440114"></a>

## FMeshVertexChange::Apply

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 43 · prototype

```
void FMeshVertexChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439791)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-1440115"></a>

## FMeshVertexChange::Revert

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 46 · prototype

```
void FMeshVertexChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439792)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-1440116"></a>

## FMeshVertexChange::ProcessChangeVertices

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 49 · prototype

```
void FMeshVertexChange::ProcessChangeVertices(const UE::Geometry::FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

Комментарий исходника

```
FRegionMeshChangeBase API -- passes the Vertices array to the ProcessFn lambda
```

<a id="sym-1440117"></a>

## FMeshVertexChange::ToString

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 52 · prototype

```
FString FMeshVertexChange::ToString() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439794)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-1440118"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 64 · prototype

```
ENUM_CLASS_FLAGS(EMeshVertexChangeComponents)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1440119"></a>

## FMeshVertexChangeBuilder::FMeshVertexChangeBuilder

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 87 · prototype

```
FMeshVertexChangeBuilder::FMeshVertexChangeBuilder()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439795)

<a id="sym-1440120"></a>

## FMeshVertexChangeBuilder::FMeshVertexChangeBuilder

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 88 · prototype

```
FMeshVertexChangeBuilder::FMeshVertexChangeBuilder(EMeshVertexChangeComponents Components)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439796)

<a id="sym-1440121"></a>

## FMeshVertexChangeBuilder::SaveVertexInitial

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 90 · prototype

```
void FMeshVertexChangeBuilder::SaveVertexInitial(const FDynamicMesh3 * Mesh,int32 VertexID)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439800)

<a id="sym-1440122"></a>

## FMeshVertexChangeBuilder::SaveVertexFinal

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 91 · prototype

```
void FMeshVertexChangeBuilder::SaveVertexFinal(const FDynamicMesh3 * Mesh,int32 VertexID)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439801)

<a id="sym-1440123"></a>

## FMeshVertexChangeBuilder::SaveVertices

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 94 · prototype

```
void FMeshVertexChangeBuilder::SaveVertices(const FDynamicMesh3 * Mesh,Enumerable Enum,bool bInitial)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440136)

<a id="sym-1440124"></a>

## FMeshVertexChangeBuilder::SaveOverlayNormals

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 96 · prototype

```
void FMeshVertexChangeBuilder::SaveOverlayNormals(const FDynamicMesh3 * Mesh,const TArray<int32> & ElementIDs,bool bInitial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440125"></a>

## FMeshVertexChangeBuilder::SaveOverlayNormals

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 97 · prototype

```
void FMeshVertexChangeBuilder::SaveOverlayNormals(const FDynamicMesh3 * Mesh,const TSet<int32> & ElementIDs,bool bInitial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440126"></a>

## FMeshVertexChangeBuilder::SaveOverlayUVs

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 99 · prototype

```
void FMeshVertexChangeBuilder::SaveOverlayUVs(const FDynamicMesh3 * Mesh,const TArray<int32> & ElementIDs,bool bInitial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440127"></a>

## FMeshVertexChangeBuilder::SaveOverlayUVs

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 100 · prototype

```
void FMeshVertexChangeBuilder::SaveOverlayUVs(const FDynamicMesh3 * Mesh,const TSet<int32> & ElementIDs,bool bInitial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440128"></a>

## FMeshVertexChangeBuilder::UpdateVertex

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 104 · prototype

```
void FMeshVertexChangeBuilder::UpdateVertex(int32 VertexID,const FVector3d & OldPosition,const FVector3d & NewPosition)
```

Комментарий исходника

```
currently only used in vertex sculpt tool. cannot be used if bSaveColors = true
```

<a id="sym-1440129"></a>

## FMeshVertexChangeBuilder::UpdateVertexColor

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 107 · prototype

```
void FMeshVertexChangeBuilder::UpdateVertexColor(int32 VertexID,const FVector3f & OldColor,const FVector3f & NewColor)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439798)

Комментарий исходника

```
currently only used in element paint tool. Can only be used if bSaveColors=true and bSavePositions=false
```

<a id="sym-1440130"></a>

## FMeshVertexChangeBuilder::UpdateVertexFinal

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 110 · prototype

```
void FMeshVertexChangeBuilder::UpdateVertexFinal(int32 VertexID,const FVector3d & NewPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440131"></a>

## FMeshVertexChangeBuilder::UpdateOverlayNormal

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 112 · prototype

```
void FMeshVertexChangeBuilder::UpdateOverlayNormal(int32 ElementID,const FVector3f & OldNormal,const FVector3f & NewNormal)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 221](symbols-1440.md#sym-1439804) · [строка 248](symbols-1440.md#sym-1439805)

<a id="sym-1440132"></a>

## FMeshVertexChangeBuilder::UpdateOverlayNormalFinal

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 113 · prototype

```
void FMeshVertexChangeBuilder::UpdateOverlayNormalFinal(int32 ElementID,const FVector3f & NewNormal)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 229](symbols-1440.md#sym-1439804) · [строка 256](symbols-1440.md#sym-1439805)

<a id="sym-1440133"></a>

## FMeshVertexChangeBuilder::UpdateOverlayUV

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 115 · prototype

```
void FMeshVertexChangeBuilder::UpdateOverlayUV(int32 ElementID,const FVector2f & OldUV,const FVector2f & NewUV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 302](symbols-1440.md#sym-1439808) · [строка 328](symbols-1440.md#sym-1439809)

<a id="sym-1440134"></a>

## FMeshVertexChangeBuilder::UpdateOverlayUVFinal

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 116 · prototype

```
void FMeshVertexChangeBuilder::UpdateOverlayUVFinal(int32 ElementID,const FVector2f & NewUV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 310](symbols-1440.md#sym-1439808) · [строка 336](symbols-1440.md#sym-1439809)

<a id="sym-1440135"></a>

## IMeshVertexCommandChangeTarget::ApplyChange

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 133 · prototype

```
void IMeshVertexCommandChangeTarget::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440136"></a>

## FMeshVertexChangeBuilder::SaveVertices

Source/Runtime/GeometryFramework/Public/Changes/MeshVertexChange.h, строка 141 · function

```
void FMeshVertexChangeBuilder::SaveVertices(const FDynamicMesh3 * Mesh,Enumerable Enum,bool bInitial)
```

AST · строки 141–157

```
143 Если (bInitial)
145   Перебор — for (int32 k : Enum)
147     Вызывает SaveVertexInitial(Mesh, k)
150 Иначе
152   Перебор — for (int32 k : Enum)
154     Вызывает SaveVertexFinal(Mesh, k)
```

<a id="sym-1440137"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 39 · prototype

```
ENUM_CLASS_FLAGS(EMeshRenderAttributeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1440138"></a>

## UBaseDynamicMeshComponent::SetMesh

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 141 · function

```
void UBaseDynamicMeshComponent::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает unimplemented()
```

<a id="sym-1440139"></a>

## UBaseDynamicMeshComponent::GetMesh

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 150 · function

```
FDynamicMesh3 * UBaseDynamicMeshComponent::GetMesh()
```

AST · строки 150–154

```
152 Вызывает unimplemented()
153 Возвращает nullptr
```

<a id="sym-1440140"></a>

## UBaseDynamicMeshComponent::GetMesh

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 159 · function

```
const FDynamicMesh3 * UBaseDynamicMeshComponent::GetMesh() const
```

AST · строки 159–163

```
161 Вызывает unimplemented()
162 Возвращает nullptr
```

<a id="sym-1440141"></a>

## UBaseDynamicMeshComponent::ProcessMesh

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 168 · function

```
void UBaseDynamicMeshComponent::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает unimplemented()
```

<a id="sym-1440142"></a>

## UBaseDynamicMeshComponent::GetDynamicMesh

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 177 · function

```
UDynamicMesh * UBaseDynamicMeshComponent::GetDynamicMesh()
```

AST · строки 177–181

```
179 Вызывает unimplemented()
180 Возвращает nullptr
```

<a id="sym-1440143"></a>

## UBaseDynamicMeshComponent::NotifyMeshUpdated

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 187 · function

```
void UBaseDynamicMeshComponent::NotifyMeshUpdated()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает unimplemented()
```

<a id="sym-1440144"></a>

## UBaseDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 195 · function

```
void UBaseDynamicMeshComponent::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает unimplemented()
```

<a id="sym-1440145"></a>

## UBaseDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 203 · function

```
void UBaseDynamicMeshComponent::ApplyChange(const FMeshChange * Change,bool bRevert)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает unimplemented()
```

<a id="sym-1440146"></a>

## UBaseDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 211 · function

```
void UBaseDynamicMeshComponent::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает unimplemented()
```

<a id="sym-1440147"></a>

## UBaseDynamicMeshComponent::ApplyTransform

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 219 · function

```
void UBaseDynamicMeshComponent::ApplyTransform(const FTransform3d & Transform,bool bInvert)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает unimplemented()
```

<a id="sym-1440148"></a>

## UBaseDynamicMeshComponent::GetBaseSceneProxy

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 230 · function

```
FBaseDynamicMeshSceneProxy * UBaseDynamicMeshComponent::GetBaseSceneProxy()
```

AST · строки 230–234

```
232 Вызывает unimplemented()
233 Возвращает nullptr
```

<a id="sym-1440149"></a>

## UBaseDynamicMeshComponent::NotifyMaterialSetUpdated

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 239 · function

```
void UBaseDynamicMeshComponent::NotifyMaterialSetUpdated()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает unimplemented()
```

<a id="sym-1440150"></a>

## UBaseDynamicMeshComponent::SetEnableWireframeRenderPass

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 261 · function

```
void UBaseDynamicMeshComponent::SetEnableWireframeRenderPass(bool bEnable)
```

Выполняет присваивание bExplicitShowWireframe из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–261

```
261 Записывает в bExplicitShowWireframe значение bEnable
```

<a id="sym-1440151"></a>

## UBaseDynamicMeshComponent::GetEnableWireframeRenderPass

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 267 · function

```
bool UBaseDynamicMeshComponent::GetEnableWireframeRenderPass() const
```

AST · строки 267–267

```
267 Возвращает bExplicitShowWireframe
```

<a id="sym-1440152"></a>

## UBaseDynamicMeshComponent::SetColorOverrideMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 290 · prototype

```
void UBaseDynamicMeshComponent::SetColorOverrideMode(EDynamicMeshComponentColorOverrideMode NewMode)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439828)

Комментарий исходника

```
Configure the active Color Override
```

<a id="sym-1440153"></a>

## UBaseDynamicMeshComponent::GetColorOverrideMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 296 · function

```
EDynamicMeshComponentColorOverrideMode UBaseDynamicMeshComponent::GetColorOverrideMode() const
```

AST · строки 296–296

```
296 Возвращает ColorMode
```

<a id="sym-1440154"></a>

## UBaseDynamicMeshComponent::SetConstantOverrideColor

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 308 · prototype

```
void UBaseDynamicMeshComponent::SetConstantOverrideColor(FColor NewColor)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439829)

Комментарий исходника

```
Configure the Color used with Constant Color Override Mode
```

<a id="sym-1440155"></a>

## UBaseDynamicMeshComponent::GetConstantOverrideColor

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 314 · function

```
FColor UBaseDynamicMeshComponent::GetConstantOverrideColor() const
```

AST · строки 314–314

```
314 Возвращает ConstantColor
```

<a id="sym-1440156"></a>

## UBaseDynamicMeshComponent::SetVertexColorSpaceTransformMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 330 · prototype

```
void UBaseDynamicMeshComponent::SetVertexColorSpaceTransformMode(EDynamicMeshVertexColorTransformMode NewMode)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439830)

Комментарий исходника

```
Configure the active Color Space Transform Mode
```

<a id="sym-1440157"></a>

## UBaseDynamicMeshComponent::GetVertexColorSpaceTransformMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 336 · function

```
EDynamicMeshVertexColorTransformMode UBaseDynamicMeshComponent::GetVertexColorSpaceTransformMode() const
```

AST · строки 336–336

```
336 Возвращает ColorSpaceMode
```

<a id="sym-1440158"></a>

## UBaseDynamicMeshComponent::SetTwoSided

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 342 · prototype

```
void UBaseDynamicMeshComponent::SetTwoSided(bool bEnable)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439831)

<a id="sym-1440159"></a>

## UBaseDynamicMeshComponent::GetTwoSided

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 343 · function

```
bool UBaseDynamicMeshComponent::GetTwoSided() const
```

AST · строки 343–343

```
343 Возвращает bTwoSided
```

<a id="sym-1440160"></a>

## UBaseDynamicMeshComponent::SetEnableFlatShading

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 363 · prototype

```
void UBaseDynamicMeshComponent::SetEnableFlatShading(bool bEnable)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439832)

Комментарий исходника

```
Configure the Color used with Constant Color Override Mode
```

<a id="sym-1440161"></a>

## UBaseDynamicMeshComponent::GetFlatShadingEnabled

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 369 · function

```
bool UBaseDynamicMeshComponent::GetFlatShadingEnabled() const
```

AST · строки 369–369

```
369 Возвращает bEnableFlatShading
```

<a id="sym-1440162"></a>

## UBaseDynamicMeshComponent::SetShadowsEnabled

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 381 · prototype

```
void UBaseDynamicMeshComponent::SetShadowsEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439812)

<a id="sym-1440163"></a>

## UBaseDynamicMeshComponent::GetShadowsEnabled

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 384 · function

```
bool UBaseDynamicMeshComponent::GetShadowsEnabled() const
```

AST · строки 384–384

```
384 Возвращает CastShadow
```

<a id="sym-1440164"></a>

## UBaseDynamicMeshComponent::SetViewModeOverridesEnabled

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 387 · prototype

```
void UBaseDynamicMeshComponent::SetViewModeOverridesEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439813)

<a id="sym-1440165"></a>

## UBaseDynamicMeshComponent::GetViewModeOverridesEnabled

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 390 · function

```
bool UBaseDynamicMeshComponent::GetViewModeOverridesEnabled() const
```

AST · строки 390–390

```
390 Возвращает bEnableViewModeOverrides
```

<a id="sym-1440166"></a>

## UBaseDynamicMeshComponent::SetOverrideRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 411 · prototype

```
void UBaseDynamicMeshComponent::SetOverrideRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439814)

Комментарий исходника

```
Set an active override render material. This should replace all materials during rendering.
```

<a id="sym-1440167"></a>

## UBaseDynamicMeshComponent::ClearOverrideRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 417 · prototype

```
void UBaseDynamicMeshComponent::ClearOverrideRenderMaterial()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439815)

Комментарий исходника

```
Clear any active override render material
```

<a id="sym-1440168"></a>

## UBaseDynamicMeshComponent::HasOverrideRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 423 · function

```
bool UBaseDynamicMeshComponent::HasOverrideRenderMaterial(int k) const
```

Результат определяет оператор != для левого операнда OverrideRenderMaterial и правого операнда nullptr.

AST · строки 423–426

```
425 Возвращает OverrideRenderMaterial != nullptr
```

<a id="sym-1440169"></a>

## UBaseDynamicMeshComponent::GetOverrideRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 432 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetOverrideRenderMaterial(int MaterialIndex) const
```

AST · строки 432–435

```
434 Возвращает OverrideRenderMaterial
```

<a id="sym-1440170"></a>

## UBaseDynamicMeshComponent::SetSecondaryRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 455 · prototype

```
void UBaseDynamicMeshComponent::SetSecondaryRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439816)

Комментарий исходника

```
Set an active secondary render material.
```

<a id="sym-1440171"></a>

## UBaseDynamicMeshComponent::ClearSecondaryRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 461 · prototype

```
void UBaseDynamicMeshComponent::ClearSecondaryRenderMaterial()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439817)

Комментарий исходника

```
Clear any active secondary render material
```

<a id="sym-1440172"></a>

## UBaseDynamicMeshComponent::HasSecondaryRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 466 · function

```
bool UBaseDynamicMeshComponent::HasSecondaryRenderMaterial() const
```

Результат определяет оператор != для левого операнда SecondaryRenderMaterial и правого операнда nullptr.

AST · строки 466–469

```
468 Возвращает SecondaryRenderMaterial != nullptr
```

<a id="sym-1440173"></a>

## UBaseDynamicMeshComponent::GetSecondaryRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 475 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetSecondaryRenderMaterial() const
```

AST · строки 475–478

```
477 Возвращает SecondaryRenderMaterial
```

<a id="sym-1440174"></a>

## UBaseDynamicMeshComponent::SetSecondaryBuffersVisibility

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 484 · prototype

```
void UBaseDynamicMeshComponent::SetSecondaryBuffersVisibility(bool bSetVisible)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439822)

Комментарий исходника

```
Show/Hide the secondary triangle buffers. Does not invalidate SceneProxy.
```

<a id="sym-1440175"></a>

## UBaseDynamicMeshComponent::GetSecondaryBuffersVisibility

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 490 · prototype

```
bool UBaseDynamicMeshComponent::GetSecondaryBuffersVisibility() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439823)

Комментарий исходника

```
@return true if secondary buffers are currently set to be visible
```

<a id="sym-1440176"></a>

## UBaseDynamicMeshComponent::SetOverrideWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 507 · prototype

```
void UBaseDynamicMeshComponent::SetOverrideWireframeRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439818)

Комментарий исходника

```
Set an active wireframe override render Material
```

<a id="sym-1440177"></a>

## UBaseDynamicMeshComponent::ClearOverrideWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 513 · prototype

```
void UBaseDynamicMeshComponent::ClearOverrideWireframeRenderMaterial()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439819)

Комментарий исходника

```
Clear any active wireframe override render material
```

<a id="sym-1440178"></a>

## UBaseDynamicMeshComponent::HasOverrideWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 518 · function

```
bool UBaseDynamicMeshComponent::HasOverrideWireframeRenderMaterial() const
```

Результат определяет оператор != для левого операнда WireframeMaterialOverride и правого операнда nullptr.

AST · строки 518–521

```
520 Возвращает WireframeMaterialOverride != nullptr
```

<a id="sym-1440179"></a>

## UBaseDynamicMeshComponent::GetOverrideWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 527 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetOverrideWireframeRenderMaterial() const
```

AST · строки 527–530

```
529 Возвращает WireframeMaterialOverride
```

<a id="sym-1440180"></a>

## UBaseDynamicMeshComponent::SetOverrideSecondaryWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 545 · prototype

```
void UBaseDynamicMeshComponent::SetOverrideSecondaryWireframeRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439820)

Комментарий исходника

```
Set an active secondary wireframe override render material
```

<a id="sym-1440181"></a>

## UBaseDynamicMeshComponent::ClearOverrideSecondaryWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 551 · prototype

```
void UBaseDynamicMeshComponent::ClearOverrideSecondaryWireframeRenderMaterial()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439821)

Комментарий исходника

```
Clear any active secondary wireframe override render material
```

<a id="sym-1440182"></a>

## UBaseDynamicMeshComponent::HasOverrideSecondaryWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 556 · function

```
bool UBaseDynamicMeshComponent::HasOverrideSecondaryWireframeRenderMaterial() const
```

Результат определяет оператор != для левого операнда SecondaryWireframeMaterialOverride и правого операнда nullptr.

AST · строки 556–559

```
558 Возвращает SecondaryWireframeMaterialOverride != nullptr
```

<a id="sym-1440183"></a>

## UBaseDynamicMeshComponent::GetOverrideSecondaryWireframeRenderMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 565 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetOverrideSecondaryWireframeRenderMaterial() const
```

AST · строки 565–568

```
567 Возвращает SecondaryWireframeMaterialOverride
```

<a id="sym-1440184"></a>

## UBaseDynamicMeshComponent::SetEnableRaytracing

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 594 · prototype

```
void UBaseDynamicMeshComponent::SetEnableRaytracing(bool bSetEnabled)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439824)

Комментарий исходника

```
Enable/Disable raytracing support. This is an expensive call as it flushes
the rendering queue and forces an immediate rebuild of the SceneProxy.
```

<a id="sym-1440185"></a>

## UBaseDynamicMeshComponent::GetEnableRaytracing

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 600 · prototype

```
bool UBaseDynamicMeshComponent::GetEnableRaytracing() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439825)

Комментарий исходника

```
@return true if raytracing support is currently enabled
```

<a id="sym-1440186"></a>

## UBaseDynamicMeshComponent::OnRenderingStateChanged

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 603 · prototype

```
void UBaseDynamicMeshComponent::OnRenderingStateChanged(bool bForceImmedateRebuild)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439833)

<a id="sym-1440187"></a>

## UBaseDynamicMeshComponent::AllowFastUpdate

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 619 · function

```
bool UBaseDynamicMeshComponent::AllowFastUpdate()
```

Результат определяет оператор == для левого операнда DrawPath и правого операнда EDynamicMeshDrawPath::DynamicDraw.

AST · строки 619–623

```
622 Возвращает DrawPath == EDynamicMeshDrawPath::DynamicDraw
```

<a id="sym-1440188"></a>

## UBaseDynamicMeshComponent::SetMeshDrawPath

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 631 · prototype

```
void UBaseDynamicMeshComponent::SetMeshDrawPath(EDynamicMeshDrawPath NewDrawPath)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439826)

Комментарий исходника

```
Set the mesh rendering to use the static or dynamic draw path
```

<a id="sym-1440189"></a>

## UBaseDynamicMeshComponent::GetMeshDrawPath

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 637 · prototype

```
EDynamicMeshDrawPath UBaseDynamicMeshComponent::GetMeshDrawPath() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439827)

Комментарий исходника

```
@return Whether the mesh renders using the static or dynamic draw path
```

<a id="sym-1440190"></a>

## UBaseDynamicMeshComponent::SetDistanceFieldMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 652 · function

```
void UBaseDynamicMeshComponent::SetDistanceFieldMode(EDynamicMeshComponentDistanceFieldMode NewDistFieldMode)
```

AST · строки 652–652

```
652 Пустое тело функции.
```

<a id="sym-1440191"></a>

## UBaseDynamicMeshComponent::GetDistanceFieldMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 659 · function

```
EDynamicMeshComponentDistanceFieldMode UBaseDynamicMeshComponent::GetDistanceFieldMode() const
```

AST · строки 659–659

```
659 Возвращает EDynamicMeshComponentDistanceFieldMode::NoDistanceField
```

<a id="sym-1440192"></a>

## UBaseDynamicMeshComponent::OnNewDistanceFieldMode

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 665 · function

```
void UBaseDynamicMeshComponent::OnNewDistanceFieldMode()
```

AST · строки 665–665

```
665 Пустое тело функции.
```

<a id="sym-1440193"></a>

## UBaseDynamicMeshComponent::GetNumMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 675 · prototype

```
int32 UBaseDynamicMeshComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439834)

Комментарий исходника

```
UMeshComponent Interface.
```

<a id="sym-1440194"></a>

## UBaseDynamicMeshComponent::GetMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 676 · prototype

```
UMaterialInterface * UBaseDynamicMeshComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439835)

<a id="sym-1440195"></a>

## UBaseDynamicMeshComponent::GetMaterialRelevance

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 678 · prototype

```
FMaterialRelevance UBaseDynamicMeshComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439836)

<a id="sym-1440196"></a>

## UBaseDynamicMeshComponent::GetMaterialRelevance

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 679 · prototype

```
FMaterialRelevance UBaseDynamicMeshComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439837)

<a id="sym-1440197"></a>

## UBaseDynamicMeshComponent::SetMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 680 · prototype

```
void UBaseDynamicMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439842)

<a id="sym-1440198"></a>

## UBaseDynamicMeshComponent::GetUsedMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 681 · prototype

```
void UBaseDynamicMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439844)

<a id="sym-1440199"></a>

## UBaseDynamicMeshComponent::SetNumMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 683 · prototype

```
void UBaseDynamicMeshComponent::SetNumMaterials(int32 NumMaterials)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439843)

<a id="sym-1440200"></a>

## UBaseDynamicMeshComponent::GetMaterialSlotNames

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 688 · prototype

```
TArray<FName> UBaseDynamicMeshComponent::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439839)

Комментарий исходника

```
~ Dynamic Mesh component just has an array of materials without managing slot names, but some methods expect
~ to access materials via slot name, so we still implement the UPrimitiveComponent interface to do so
@return an array of slot names generated from the current materials
```

<a id="sym-1440201"></a>

## UBaseDynamicMeshComponent::IsMaterialSlotNameValid

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 690 · prototype

```
bool UBaseDynamicMeshComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439840)

Комментарий исходника

```
@return true if the dynamic mesh has a material with this slot name
```

<a id="sym-1440202"></a>

## UBaseDynamicMeshComponent::GetMaterialByName

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 692 · prototype

```
UMaterialInterface * UBaseDynamicMeshComponent::GetMaterialByName(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439841)

Комментарий исходника

```
@return a material on this component with this slot name, or null not found
```

<a id="sym-1440203"></a>

## UBaseDynamicMeshComponent::PostEditChangeProperty

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 696 · prototype

```
void UBaseDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439811)

<a id="sym-1440204"></a>

## UBaseDynamicMeshComponent::SetDefaultWireframeMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 717 · prototype

```
void UBaseDynamicMeshComponent::SetDefaultWireframeMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439847)

Комментарий исходника

```
Set the wireframe material used for all BaseDynamicMeshComponent-derived Components
```

<a id="sym-1440205"></a>

## UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 722 · prototype

```
void UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439850)

Комментарий исходника

```
Set the vertex color material used for all BaseDynamicMeshComponent-derived Components
```

<a id="sym-1440206"></a>

## UBaseDynamicMeshComponent::InitializeDefaultMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 725 · prototype

```
void UBaseDynamicMeshComponent::InitializeDefaultMaterials()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439845)

<a id="sym-1440207"></a>

## UBaseDynamicMeshComponent::GetDefaultWireframeMaterial_RenderThread

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 728 · prototype

```
UMaterialInterface * UBaseDynamicMeshComponent::GetDefaultWireframeMaterial_RenderThread()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439846)

<a id="sym-1440208"></a>

## UBaseDynamicMeshComponent::GetDefaultVertexColorMaterial_RenderThread

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshComponent.h, строка 729 · prototype

```
UMaterialInterface * UBaseDynamicMeshComponent::GetDefaultVertexColorMaterial_RenderThread()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439849)

<a id="sym-1440209"></a>

## FBaseDynamicMeshSceneProxy::FBaseDynamicMeshSceneProxy

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 73 · prototype

```
FBaseDynamicMeshSceneProxy::FBaseDynamicMeshSceneProxy(UBaseDynamicMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439853)

<a id="sym-1440210"></a>

## FBaseDynamicMeshSceneProxy::~FBaseDynamicMeshSceneProxy

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 75 · prototype

```
FBaseDynamicMeshSceneProxy::~FBaseDynamicMeshSceneProxy()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439854)

<a id="sym-1440211"></a>

## FBaseDynamicMeshSceneProxy::GetActiveRenderBufferSets

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 87 · prototype

```
void FBaseDynamicMeshSceneProxy::GetActiveRenderBufferSets(TArray<FMeshRenderBufferSet * > & Buffers) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440212"></a>

## FBaseDynamicMeshSceneProxy::AllocateNewRenderBufferSet

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 100 · prototype

```
FMeshRenderBufferSet * FBaseDynamicMeshSceneProxy::AllocateNewRenderBufferSet()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439855)

Комментарий исходника

```
Allocates a set of render buffers. FPrimitiveSceneProxy will keep track of these
buffers and destroy them on destruction.
```

<a id="sym-1440213"></a>

## FBaseDynamicMeshSceneProxy::ReleaseRenderBufferSet

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 105 · prototype

```
void FBaseDynamicMeshSceneProxy::ReleaseRenderBufferSet(FMeshRenderBufferSet * BufferSet)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439856)

Комментарий исходника

```
Explicitly release a set of RenderBuffers
```

<a id="sym-1440214"></a>

## FBaseDynamicMeshSceneProxy::InitializeBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 113 · function

```
void FBaseDynamicMeshSceneProxy::InitializeBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const FDynamicMeshUVOverlay * UVOverlay,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bTrackTriangles=false,bool bParallel=false)
```

Передаёт управление MeshRenderBufferSetConverter.InitializeBuffersFromOverlays с аргументами RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlay, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel. Сам вызов записан как отдельная инструкция.

AST · строки 113–125

```
124 Вызывает MeshRenderBufferSetConverter.InitializeBuffersFromOverlays(RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlay, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel)
```

<a id="sym-1440215"></a>

## FBaseDynamicMeshSceneProxy::InitializeBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 134 · function

```
void FBaseDynamicMeshSceneProxy::InitializeBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const TArray<const FDynamicMeshUVOverlay *,UVOverlayListAllocator> & UVOverlays,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bTrackTriangles=false,bool bParallel=false)
```

Передаёт управление MeshRenderBufferSetConverter.InitializeBuffersFromOverlays с аргументами RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel. Сам вызов записан как отдельная инструкция.

AST · строки 134–146

```
145 Вызывает MeshRenderBufferSetConverter.InitializeBuffersFromOverlays(RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel)
```

<a id="sym-1440216"></a>

## FBaseDynamicMeshSceneProxy::UpdateSecondaryTriangleBuffer

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 156 · function

```
void FBaseDynamicMeshSceneProxy::UpdateSecondaryTriangleBuffer(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,bool bDuplicate)
```

Передаёт управление MeshRenderBufferSetConverter.UpdateSecondaryTriangleBuffer с аргументами RenderBuffers, Mesh, bDuplicate. Сам вызов записан как отдельная инструкция.

AST · строки 156–162

```
161 Вызывает MeshRenderBufferSetConverter.UpdateSecondaryTriangleBuffer(RenderBuffers, Mesh, bDuplicate)
```

<a id="sym-1440217"></a>

## FBaseDynamicMeshSceneProxy::RecomputeRenderBufferTriangleIndexSets

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 170 · function

```
void FBaseDynamicMeshSceneProxy::RecomputeRenderBufferTriangleIndexSets(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh)
```

Передаёт управление MeshRenderBufferSetConverter.RecomputeRenderBufferTriangleIndexSets с аргументами RenderBuffers, Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 170–175

```
174 Вызывает MeshRenderBufferSetConverter.RecomputeRenderBufferTriangleIndexSets(RenderBuffers, Mesh)
```

<a id="sym-1440218"></a>

## FBaseDynamicMeshSceneProxy::UpdateVertexBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 184 · function

```
void FBaseDynamicMeshSceneProxy::UpdateVertexBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bUpdatePositions=true,bool bUpdateNormals=false,bool bUpdateColors=false)
```

Передаёт управление MeshRenderBufferSetConverter.UpdateVertexBuffersFromOverlays с аргументами RenderBuffers, Mesh, NumTriangles, Enumerable, NormalOverlay, ColorOverlay, TangentsFunc, bUpdatePositions, bUpdateNormals, bUpdateColors. Сам вызов записан как отдельная инструкция.

AST · строки 184–196

```
195 Вызывает MeshRenderBufferSetConverter.UpdateVertexBuffersFromOverlays(RenderBuffers, Mesh, NumTriangles, Enumerable, NormalOverlay, ColorOverlay, TangentsFunc, bUpdatePositions, bUpdateNormals, bUpdateColors)
```

<a id="sym-1440219"></a>

## FBaseDynamicMeshSceneProxy::UpdateVertexUVBufferFromOverlays

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 203 · function

```
void FBaseDynamicMeshSceneProxy::UpdateVertexUVBufferFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int32 NumTriangles,const TriangleEnumerable & Enumerable,const TArray<const FDynamicMeshUVOverlay *,UVOverlayListAllocator> & UVOverlays)
```

Передаёт управление MeshRenderBufferSetConverter.UpdateVertexUVBufferFromOverlays с аргументами RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlays. Сам вызов записан как отдельная инструкция.

AST · строки 203–210

```
209 Вызывает MeshRenderBufferSetConverter.UpdateVertexUVBufferFromOverlays(RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlays)
```

<a id="sym-1440220"></a>

## FBaseDynamicMeshSceneProxy::GetNumMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 216 · prototype

```
int32 FBaseDynamicMeshSceneProxy::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439857)

Комментарий исходника

```
@return number of active materials
```

<a id="sym-1440221"></a>

## FBaseDynamicMeshSceneProxy::GetMaterial

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 221 · prototype

```
UMaterialInterface * FBaseDynamicMeshSceneProxy::GetMaterial(int32 k) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439858)

Комментарий исходника

```
Safe GetMaterial function that will never return nullptr
```

<a id="sym-1440222"></a>

## FBaseDynamicMeshSceneProxy::SetVerifyUsedMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 226 · function

```
void FBaseDynamicMeshSceneProxy::SetVerifyUsedMaterials(const bool bState)
```

Выполняет присваивание bVerifyUsedMaterials из bState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в bVerifyUsedMaterials значение bState
```

<a id="sym-1440223"></a>

## FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 237 · prototype

```
void FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439859)

Комментарий исходника

```
This needs to be called if the set of active materials changes, otherwise
the check in FPrimitiveSceneProxy::VerifyUsedMaterial() will fail if an override
material is set, if materials change, etc, etc
```

<a id="sym-1440224"></a>

## FBaseDynamicMeshSceneProxy::GetEngineVertexColorMaterialProxy

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 247 · prototype

```
FMaterialRenderProxy * FBaseDynamicMeshSceneProxy::GetEngineVertexColorMaterialProxy(FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags,bool bProxyIsSelected,bool bIsHovered)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439861)

Комментарий исходника

```
If EngineShowFlags request vertex color rendering, returns the appropriate vertex color override material's render proxy.  Otherwise returns nullptr.
```

<a id="sym-1440225"></a>

## FBaseDynamicMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 252 · prototype

```
void FBaseDynamicMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439863)

Комментарий исходника

```
Render set of active RenderBuffers returned by GetActiveRenderBufferSets
```

<a id="sym-1440226"></a>

## FBaseDynamicMeshSceneProxy::GetCollisionDynamicMeshElements

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 262 · prototype

```
void FBaseDynamicMeshSceneProxy::GetCollisionDynamicMeshElements(TArray<FMeshRenderBufferSet * > & Buffers,const FEngineShowFlags & EngineShowFlags,bool bDrawCollisionView,bool bDrawSimpleCollision,bool bDrawComplexCollision,bool bProxyIsSelected,const TArray<const FSceneView * > & Views,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439864)

Комментарий исходника

```
Helper called by GetDynamicMeshElements to process collision debug drawing
```

<a id="sym-1440227"></a>

## FBaseDynamicMeshSceneProxy::DrawStaticElements

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 269 · prototype

```
void FBaseDynamicMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439869)

<a id="sym-1440228"></a>

## FBaseDynamicMeshSceneProxy::AllowStaticDrawPath

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 272 · prototype

```
bool FBaseDynamicMeshSceneProxy::AllowStaticDrawPath(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439868)

Комментарий исходника

```
Whether to allow use of the static draw path. If false, the dynamic draw path will be used instead.
```

<a id="sym-1440229"></a>

## FBaseDynamicMeshSceneProxy::DrawBatch

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 277 · prototype

```
void FBaseDynamicMeshSceneProxy::DrawBatch(FMeshElementCollector & Collector,const FMeshRenderBufferSet & RenderBuffers,const FDynamicMeshIndexBuffer32 & IndexBuffer,FMaterialRenderProxy * UseMaterial,bool bWireframe,ESceneDepthPriorityGroup DepthPriority,int ViewIndex,FDynamicPrimitiveUniformBuffer & DynamicPrimitiveUniformBuffer) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439865)

Комментарий исходника

```
Draw a single-frame FMeshBatch for a FMeshRenderBufferSet
```

<a id="sym-1440230"></a>

## FBaseDynamicMeshSceneProxy::CreateHitProxies

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 288 · prototype

```
HHitProxy * FBaseDynamicMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439866)

<a id="sym-1440231"></a>

## FBaseDynamicMeshSceneProxy::CreateHitProxies

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 289 · prototype

```
HHitProxy * FBaseDynamicMeshSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439867)

<a id="sym-1440232"></a>

## FBaseDynamicMeshSceneProxy::IsRayTracingRelevant

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 298 · prototype

```
bool FBaseDynamicMeshSceneProxy::IsRayTracingRelevant() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439871)

<a id="sym-1440233"></a>

## FBaseDynamicMeshSceneProxy::HasRayTracingRepresentation

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 299 · prototype

```
bool FBaseDynamicMeshSceneProxy::HasRayTracingRepresentation() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439872)

<a id="sym-1440234"></a>

## FBaseDynamicMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 301 · prototype

```
void FBaseDynamicMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439873)

<a id="sym-1440235"></a>

## FBaseDynamicMeshSceneProxy::DrawRayTracingBatch

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 307 · prototype

```
void FBaseDynamicMeshSceneProxy::DrawRayTracingBatch(FRayTracingInstanceCollector & Collector,const FMeshRenderBufferSet & RenderBuffers,const FDynamicMeshIndexBuffer32 & IndexBuffer,FRayTracingGeometry & RayTracingGeometry,FMaterialRenderProxy * UseMaterialProxy,ESceneDepthPriorityGroup DepthPriority,FDynamicPrimitiveUniformBuffer & DynamicPrimitiveUniformBuffer) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439874)

Комментарий исходника

```
Draw a single-frame raytracing FMeshBatch for a FMeshRenderBufferSet
```

<a id="sym-1440236"></a>

## FBaseDynamicMeshSceneProxy::GetMeshCardRepresentation

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 326 · prototype

```
const FCardRepresentationData * FBaseDynamicMeshSceneProxy::GetMeshCardRepresentation() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439875)

<a id="sym-1440237"></a>

## FBaseDynamicMeshSceneProxy::UpdateLumenCardsFromBounds

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 335 · prototype

```
void FBaseDynamicMeshSceneProxy::UpdateLumenCardsFromBounds()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439876)

Комментарий исходника

```
Helper to set lumen cards
```

<a id="sym-1440238"></a>

## FBaseDynamicMeshSceneProxy::ComputeDistanceFieldForMesh

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 345 · prototype

```
TUniquePtr<FDistanceFieldVolumeData> FBaseDynamicMeshSceneProxy::ComputeDistanceFieldForMesh(const FDynamicMesh3 & Mesh,FProgressCancel & Progress,float DistanceFieldResolutionScale=1.0,bool bGenerateAsIfTwoSided=false)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439877)

<a id="sym-1440239"></a>

## FBaseDynamicMeshSceneProxy::SetNewDistanceField

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 352 · prototype

```
void FBaseDynamicMeshSceneProxy::SetNewDistanceField(TSharedPtr<FDistanceFieldVolumeData> NewDistanceField,bool bInInitialize)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439878)

<a id="sym-1440240"></a>

## FBaseDynamicMeshSceneProxy::SetCollisionData

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 356 · prototype

```
void FBaseDynamicMeshSceneProxy::SetCollisionData()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439870)

Комментарий исходника

```
Set the collision data to use for debug drawing, or do nothing if debug drawing is not enabled
```

<a id="sym-1440241"></a>

## FBaseDynamicMeshSceneProxy::IsCollisionView

Source/Runtime/GeometryFramework/Public/Components/BaseDynamicMeshSceneProxy.h, строка 379 · prototype

```
bool FBaseDynamicMeshSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439862)

<a id="sym-1440242"></a>

## IRenderMeshPostProcessor::~IRenderMeshPostProcessor

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 38 · prototype

```
IRenderMeshPostProcessor::~IRenderMeshPostProcessor()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440243"></a>

## IRenderMeshPostProcessor::ProcessMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 40 · prototype

```
void IRenderMeshPostProcessor::ProcessMesh(const FDynamicMesh3 & Mesh,FDynamicMesh3 & OutRenderMesh)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440244"></a>

## TAsyncComponentDataComputeQueue::~TAsyncComponentDataComputeQueue

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 63 · function

```
TAsyncComponentDataComputeQueue::~TAsyncComponentDataComputeQueue()
```

Передаёт управление WaitForAllJobsDuringShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает WaitForAllJobsDuringShutdown()
```

<a id="sym-1440245"></a>

## TAsyncComponentDataComputeQueue::LaunchJob

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 85 · function

```
void TAsyncComponentDataComputeQueue::LaunchJob(const TCHAR * DebugName,TFunction<TUniquePtr<DataType> (FProgressCancel & Progress)> JobWork)
```

AST · строки 85–142

```
88 Вызывает check(OnComputeCompleted)
90 Если (!ensure(bIsShuttingDown == false))
92   Завершает вызов без значения
95 Операция — JobCounter++
96 Объявляет — int CurrentTimestamp = JobCounter;
100 Объявляет — FScopeLock RemovePending(&PendingJobsLock);
101 Цикл — for (int32 k = 0; k < PendingJobs.Num(); ++k)
103   Записывает в PendingJobs[k]->bCancelled значение true
104   Если (PendingJobs[k]->bHasCompleted)
106     Вызывает PendingJobs.RemoveAtSwap(k, 1, EAllowShrinking::No)
107     Операция — k--
113 Объявляет — TUniquePtr<FComputeJob> NewJob = MakeUnique<FComputeJob>();
114 Объявляет — FComputeJob* JobPtr = NewJob.Get();
115 Записывает в NewJob->Progress значение MakeUnique<FProgressCancel>()
116 Объявляет — FProgressCancel* ProgressPtr = NewJob->Progress.Get();
117 Записывает в NewJob->Progress->CancelF значение [this, JobPtr]() { return bIsShuttingDown || JobPtr->bCancelled; }
118 Записывает в NewJob->JobTimestamp значение CurrentTimestamp
121 Записывает в NewJob->Task значение UE::Tasks::Launch(DebugName, [this, JobWork, JobPtr]() { // TODO: limit the number of in-progress active jobs TUniquePtr<DataType> Result = JobWork( *JobPtr->Progress ); if (JobPtr->JobTimestamp == this->JobCounter && JobPtr->bCancelled == false) { if (!bIsShuttingDown && this->OnComputeCompleted) { this->OnComputeCompleted(MoveTemp(Result)); } } JobPtr->bHasCompleted = true; }, LowLevelTasks::ETaskPriority::BackgroundNormal, UE::Tasks::EExtendedTaskPriority::None )
139 Объявляет — FScopeLock AddJob(&PendingJobsLock);
140 Вызывает PendingJobs.Add(MoveTemp(NewJob))
```

<a id="sym-1440246"></a>

## TAsyncComponentDataComputeQueue::LaunchJob::__anon2dff989f0102

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 117 · function

```
TAsyncComponentDataComputeQueue::LaunchJob::__anon2dff989f0102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this, JobPtr]
117 Возвращает bIsShuttingDown || JobPtr->bCancelled
```

<a id="sym-1440247"></a>

## TAsyncComponentDataComputeQueue::LaunchJob::__anon2dff989f0202

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 122 · function

```
TAsyncComponentDataComputeQueue::LaunchJob::__anon2dff989f0202()
```

Лямбда AST · строки 122–133

```
122 Захват лямбды — [this, JobWork, JobPtr]
124 Объявляет — TUniquePtr<DataType> Result = JobWork( *JobPtr->Progress );
125 Если (JobPtr->JobTimestamp == this->JobCounter && JobPtr->bCancelled == false)
127   Если (!bIsShuttingDown && this->OnComputeCompleted)
129     Вызывает this->OnComputeCompleted(MoveTemp(Result))
132 Записывает в JobPtr->bHasCompleted значение true
```

<a id="sym-1440248"></a>

## TAsyncComponentDataComputeQueue::WaitForAllJobsDuringShutdown

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 145 · function

```
void TAsyncComponentDataComputeQueue::WaitForAllJobsDuringShutdown()
```

AST · строки 145–153

```
147 Записывает в bIsShuttingDown значение true
148 Объявляет — FScopeLock PendingLock(&PendingJobsLock);
149 Цикл — for (int32 k = 0; k < PendingJobs.Num(); ++k)
151   Вызывает UE::Tasks::Wait({PendingJobs[k]->Task})
```

<a id="sym-1440249"></a>

## UDynamicMeshComponent::GetMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 185 · function

```
FDynamicMesh3 * UDynamicMeshComponent::GetMesh()
```

AST · строки 185–185

```
185 Возвращает MeshObject ? MeshObject->GetMeshPtr() : nullptr
```

<a id="sym-1440250"></a>

## UDynamicMeshComponent::GetMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 191 · function

```
const FDynamicMesh3 * UDynamicMeshComponent::GetMesh() const
```

AST · строки 191–191

```
191 Возвращает MeshObject ? MeshObject->GetMeshPtr() : nullptr
```

<a id="sym-1440251"></a>

## UDynamicMeshComponent::GetDynamicMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 197 · function

```
UDynamicMesh * UDynamicMeshComponent::GetDynamicMesh()
```

AST · строки 197–197

```
197 Возвращает MeshObject
```

<a id="sym-1440252"></a>

## UDynamicMeshComponent::SetDynamicMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 205 · prototype

```
void UDynamicMeshComponent::SetDynamicMesh(UDynamicMesh * NewMesh)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439961)

Комментарий исходника

```
Replace the current UDynamicMesh with a new one, and transfer ownership of NewMesh to this Component.
This can be used to (eg) assign a UDynamicMesh created with NewObject in the Transient Package to this Component.
@warning If NewMesh is owned/Outer'd to another DynamicMeshComponent, a GLEO error may occur if that Component is serialized.
```

<a id="sym-1440253"></a>

## UDynamicMeshComponent::SetMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 210 · prototype

```
void UDynamicMeshComponent::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439885)

Комментарий исходника

```
initialize the internal mesh from a DynamicMesh
```

<a id="sym-1440254"></a>

## UDynamicMeshComponent::ProcessMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 215 · prototype

```
void UDynamicMeshComponent::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439886)

Комментарий исходника

```
Allow external code to read the internal mesh.
```

<a id="sym-1440255"></a>

## UDynamicMeshComponent::EditMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 220 · prototype

```
void UDynamicMeshComponent::EditMesh(TFunctionRef<void (UE::Geometry::FDynamicMesh3 &)> EditFunc,EDynamicMeshComponentRenderUpdateMode UpdateMode=EDynamicMeshComponentRenderUpdateMode::FullUpdate,EDynamicMeshChangeType ChangeType=EDynamicMeshChangeType::GeneralEdit,EDynamicMeshAttributeChangeFlags ChangeFlags=EDynamicMeshAttributeChangeFlags::Unknown)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439887)

Комментарий исходника

```
Allow external code to to edit the internal mesh.
```

<a id="sym-1440256"></a>

## UDynamicMeshComponent::ApplyTransform

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 229 · prototype

```
void UDynamicMeshComponent::ApplyTransform(const FTransform3d & Transform,bool bInvert)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439891)

Комментарий исходника

```
Apply transform to internal mesh. In some cases this can be more efficient than a general edit.
@param bInvert if true, inverse tranform is applied instead of forward transform
```

<a id="sym-1440257"></a>

## UDynamicMeshComponent::IsEditable

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 236 · function

```
bool UDynamicMeshComponent::IsEditable() const
```

AST · строки 236–236

```
236 Возвращает bIsEditable
```

<a id="sym-1440258"></a>

## UDynamicMeshComponent::SetIsEditable

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 237 · function

```
void UDynamicMeshComponent::SetIsEditable(bool bInIsEditable)
```

Выполняет присваивание bIsEditable из bInIsEditable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–237

```
237 Записывает в bIsEditable значение bInIsEditable
```

<a id="sym-1440259"></a>

## UDynamicMeshComponent::AllowsGeometrySelection

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 244 · function

```
bool UDynamicMeshComponent::AllowsGeometrySelection() const
```

AST · строки 244–244

```
244 Возвращает bAllowsGeometrySelection
```

<a id="sym-1440260"></a>

## UDynamicMeshComponent::SetAllowsGeometrySelection

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 251 · function

```
void UDynamicMeshComponent::SetAllowsGeometrySelection(bool bInAllowsGeometrySelection)
```

Выполняет присваивание bAllowsGeometrySelection из bInAllowsGeometrySelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–251

```
251 Записывает в bAllowsGeometrySelection значение bInAllowsGeometrySelection
```

<a id="sym-1440261"></a>

## UDynamicMeshComponent::NotifyMeshUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 275 · prototype

```
void UDynamicMeshComponent::NotifyMeshUpdated()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439904)

Комментарий исходника

```
Call this if you update the mesh via GetMesh(). This will destroy the existing RenderProxy and create a new one.
@todo should provide a function that calls a lambda to modify the mesh, and only return const mesh pointer
```

<a id="sym-1440262"></a>

## UDynamicMeshComponent::FastNotifyColorsUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 281 · prototype

```
void UDynamicMeshComponent::FastNotifyColorsUpdated()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439906)

Комментарий исходника

```
Call this instead of NotifyMeshUpdated() if you have only updated the vertex colors (or triangle color function).
This function will update the existing RenderProxy buffers if possible
```

<a id="sym-1440263"></a>

## UDynamicMeshComponent::FastNotifyPositionsUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 287 · prototype

```
void UDynamicMeshComponent::FastNotifyPositionsUpdated(bool bNormals=false,bool bColors=false,bool bUVs=false)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439909)

Комментарий исходника

```
Call this instead of NotifyMeshUpdated() if you have only updated the vertex positions (and possibly some attributes).
This function will update the existing RenderProxy buffers if possible
```

<a id="sym-1440264"></a>

## UDynamicMeshComponent::FastNotifyVertexAttributesUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 293 · prototype

```
void UDynamicMeshComponent::FastNotifyVertexAttributesUpdated(bool bNormals,bool bColors,bool bUVs)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439911)

Комментарий исходника

```
Call this instead of NotifyMeshUpdated() if you have only updated the vertex attributes (but not positions).
This function will update the existing RenderProxy buffers if possible, rather than create new ones.
```

<a id="sym-1440265"></a>

## UDynamicMeshComponent::FastNotifyVertexAttributesUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 299 · prototype

```
void UDynamicMeshComponent::FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags UpdatedAttributes)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439912)

Комментарий исходника

```
Call this instead of NotifyMeshUpdated() if you have only updated the vertex positions/attributes
This function will update the existing RenderProxy buffers if possible, rather than create new ones.
```

<a id="sym-1440266"></a>

## UDynamicMeshComponent::FastNotifyUVsUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 305 · prototype

```
void UDynamicMeshComponent::FastNotifyUVsUpdated()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439914)

Комментарий исходника

```
Call this instead of NotifyMeshUpdated() if you have only updated the vertex uvs.
This function will update the existing RenderProxy buffers if possible
```

<a id="sym-1440267"></a>

## UDynamicMeshComponent::FastNotifySecondaryTrianglesChanged

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 311 · prototype

```
void UDynamicMeshComponent::FastNotifySecondaryTrianglesChanged()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439916)

Комментарий исходника

```
Call this instead of NotifyMeshUpdated() if you have only updated secondary triangle sorting.
This function will update the existing buffers if possible, without rebuilding entire RenderProxy.
```

<a id="sym-1440268"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 317 · prototype

```
void UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated(const TArray<int32> & Triangles,EMeshRenderAttributeFlags UpdatedAttributes)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439917)

Комментарий исходника

```
This function updates vertex positions/attributes of existing SceneProxy render buffers if possible, for the given triangles.
If a FMeshRenderDecomposition has not been explicitly set, call is forwarded to FastNotifyVertexAttributesUpdated()
```

<a id="sym-1440269"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 323 · prototype

```
void UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated(const TSet<int32> & Triangles,EMeshRenderAttributeFlags UpdatedAttributes)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439919)

Комментарий исходника

```
This function updates vertex positions/attributes of existing SceneProxy render buffers if possible, for the given triangles.
If a FMeshRenderDecomposition has not been explicitly set, call is forwarded to FastNotifyVertexAttributesUpdated()
```

<a id="sym-1440270"></a>

## UDynamicMeshComponent::FastNotifyVerticesUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 329 · prototype

```
void UDynamicMeshComponent::FastNotifyVerticesUpdated(const TArray<int32> & Vertices,EMeshRenderAttributeFlags UpdatedAttributes)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439921)

Комментарий исходника

```
This function updates vertex positions/attributes of existing SceneProxy render buffers if possible, for the given vertices.
If a FMeshRenderDecomposition has not been explicitly set, call is forwarded to FastNotifyVertexAttributesUpdated()
```

<a id="sym-1440271"></a>

## UDynamicMeshComponent::FastNotifyDecompositionSetsUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 333 · prototype

```
void UDynamicMeshComponent::FastNotifyDecompositionSetsUpdated(TFunctionRef<TArray<int32> (void)> GetUpdatedDecompositionIndices,EMeshRenderAttributeFlags UpdatedAttributes)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439925)

Комментарий исходника

```
Helper to implement common functionality of above FastNotify-region-Updated methods
```

<a id="sym-1440272"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 342 · prototype

```
TFuture<bool> UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute(const TArray<int32> & Triangles,TArray<int32> & UpdateSetsOut,UE::Geometry::FAxisAlignedBox3d & BoundsOut)
```

Комментарий исходника

```
If a Decomposition is set on this Component, and everything is currently valid (proxy/etc), precompute the set of
buffers that will be modified, as well as the bounds of the modified region. These are both computed in parallel.
Use FastNotifyTriangleVerticesUpdated_ApplyPrecompute() with the returned future to apply this precomputation.
@return a future that will (eventually) return true if the precompute is OK, and (immediately) false if it is not
```

<a id="sym-1440273"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_ApplyPrecompute

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 351 · prototype

```
void UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_ApplyPrecompute(const TArray<int32> & Triangles,EMeshRenderAttributeFlags UpdatedAttributes,TFuture<bool> & Precompute,const TArray<int32> & UpdateSets,const UE::Geometry::FAxisAlignedBox3d & UpdateSetBounds)
```

Комментарий исходника

```
This function updates vertex positions/attributes of existing SceneProxy render buffers if possible, for the given triangles.
The assumption is that FastNotifyTriangleVerticesUpdated_TryPrecompute() was used to get the Precompute future, this function
will Wait() until it is done and then use the UpdateSets and UpdateSetBounds that were computed (must be the same variables
passed to FastNotifyTriangleVerticesUpdated_TryPrecompute). 
If the Precompute future returns false, then we forward the call to FastNotifyTriangleVerticesUpdated(), which will do more work.
```

<a id="sym-1440274"></a>

## UDynamicMeshComponent::NotifyMeshModified

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 369 · prototype

```
void UDynamicMeshComponent::NotifyMeshModified()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439905)

Комментарий исходника

```
Notify the Component that it's DynamicMesh has been modified externally. This will result in all Rendering Data
for the Component being rebuilt on the next frame (internally the Scene Proxy is fully destroyed and rebuilt).

You must use this function if the mesh triangulation has been modified, or if polygroups or material assignments
have been changed, or if Normal/UV/Color topology has changed (ie new split-vertices have been introduced).
If only vertex attribute values (position, normals, UVs, colors) have been modified, then 
Notify Vertex Attributes Updated can be used to do a faster update.
```

<a id="sym-1440275"></a>

## UDynamicMeshComponent::NotifyMeshVertexAttributesModified

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 380 · prototype

```
void UDynamicMeshComponent::NotifyMeshVertexAttributesModified(bool bPositions=true,bool bNormals=true,bool bUVs=true,bool bColors=true)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439915)

Комментарий исходника

```
Notify the Component that vertex attribute values of it's DynamicMesh have been modified externally. This will result in
Rendering vertex buffers being updated. This update path is more efficient than doing a full Notify Mesh Updated.

@warning it is invalid to call this function if (1) the mesh triangulation has also been changed, (2) triangle MaterialIDs have been changed,
or (3) any attribute overlay (normal, color, UV) topology has been modified, ie split-vertices have been added/removed.
Behavior of this function is undefined in these cases and may crash. If you are unsure, use Notify Mesh Updated.
```

<a id="sym-1440276"></a>

## UDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 396 · prototype

```
void UDynamicMeshComponent::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439956)

Комментарий исходника

```
Apply a vertex deformation change to the mesh
```

<a id="sym-1440277"></a>

## UDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 401 · prototype

```
void UDynamicMeshComponent::ApplyChange(const FMeshChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439957)

Комментарий исходника

```
Apply a general mesh change to the mesh
```

<a id="sym-1440278"></a>

## UDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 406 · prototype

```
void UDynamicMeshComponent::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439958)

Комментарий исходника

```
Apply a mesh replacement change to mesh
```

<a id="sym-1440279"></a>

## UDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 416 · prototype

```
UDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FMeshVerticesModified,UDynamicMeshComponent *,const FMeshVertexChange *,bool)
```

Явное объявление · строки 416–416

```
Объявляет многоадресный делегат. Аргументы объявления — (FMeshVerticesModified,UDynamicMeshComponent *,const FMeshVertexChange *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1440280"></a>

## UDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 423 · prototype

```
UDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FMeshRegionModified,UDynamicMeshComponent *,const FMeshRegionChangeBase *,bool)
```

Явное объявление · строки 423–423

```
Объявляет многоадресный делегат. Аргументы объявления — (FMeshRegionModified,UDynamicMeshComponent *,const FMeshRegionChangeBase *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1440281"></a>

## UDynamicMeshComponent::SetInvalidateProxyOnChangeEnabled

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 432 · prototype

```
void UDynamicMeshComponent::SetInvalidateProxyOnChangeEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439955)

Комментарий исходника

```
When a FMeshChange or FMeshVertexChange is applied, by default we currently fully invalidate the render proxy. However in certain
realtime situations (eg like Sculpting tools) it can be critical to undo/redo performance to do more optimized render data updates
(eg using one of the FastXYZ functions above). To allow for that, the full proxy invalidation on change can be (temporarily!) disabled 
using this function.
```

<a id="sym-1440282"></a>

## UDynamicMeshComponent::GetInvalidateProxyOnChangeEnabled

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 435 · function

```
bool UDynamicMeshComponent::GetInvalidateProxyOnChangeEnabled() const
```

AST · строки 435–435

```
435 Возвращает bInvalidateProxyOnChange
```

<a id="sym-1440283"></a>

## UDynamicMeshComponent::OnMeshObjectChanged

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 445 · prototype

```
void UDynamicMeshComponent::OnMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439959)

Комментарий исходника

```
Called whenever internal MeshObject is modified, fires OnMeshChanged and OnMeshVerticesChanged above
```

<a id="sym-1440284"></a>

## UDynamicMeshComponent::SetTriangleColorFunction

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 471 · prototype

```
void UDynamicMeshComponent::SetTriangleColorFunction(TUniqueFunction<FColor (const FDynamicMesh3 *,int)> TriangleColorFuncIn,EDynamicMeshComponentRenderUpdateMode UpdateMode=EDynamicMeshComponentRenderUpdateMode::FastUpdate)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439942)

Комментарий исходника

```
Set an active triangle color function if one exists, and update the mesh
```

<a id="sym-1440285"></a>

## UDynamicMeshComponent::ClearTriangleColorFunction

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 475 · prototype

```
void UDynamicMeshComponent::ClearTriangleColorFunction(EDynamicMeshComponentRenderUpdateMode UpdateMode=EDynamicMeshComponentRenderUpdateMode::FastUpdate)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439943)

Комментарий исходника

```
Clear an active triangle color function if one exists, and update the mesh
```

<a id="sym-1440286"></a>

## UDynamicMeshComponent::HasTriangleColorFunction

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 478 · prototype

```
bool UDynamicMeshComponent::HasTriangleColorFunction()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439944)

Комментарий исходника

```
@return true if a triangle color function is configured
```

<a id="sym-1440287"></a>

## UDynamicMeshComponent::GetTriangleColor

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 485 · prototype

```
FColor UDynamicMeshComponent::GetTriangleColor(const FDynamicMesh3 * Mesh,int TriangleID)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439952)

Комментарий исходника

```
This function is passed via lambda to the RenderProxy to be able to access TriangleColorFunc
```

<a id="sym-1440288"></a>

## UDynamicMeshComponent::GetGroupColor

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 488 · prototype

```
FColor UDynamicMeshComponent::GetGroupColor(const FDynamicMesh3 * Mesh,int TriangleID) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439953)

Комментарий исходника

```
This function is passed via lambda to the RenderProxy when BaseDynamicMeshComponent::ColorMode == Polygroups
```

<a id="sym-1440289"></a>

## UDynamicMeshComponent::SetVertexColorRemappingFunction

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 499 · prototype

```
void UDynamicMeshComponent::SetVertexColorRemappingFunction(TUniqueFunction<void (FVector4f &)> ColorMapFuncIn,EDynamicMeshComponentRenderUpdateMode UpdateMode=EDynamicMeshComponentRenderUpdateMode::FastUpdate)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439945)

Комментарий исходника

```
Set an active VertexColor Remapping function if one exists, and update the mesh
```

<a id="sym-1440290"></a>

## UDynamicMeshComponent::ClearVertexColorRemappingFunction

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 503 · prototype

```
void UDynamicMeshComponent::ClearVertexColorRemappingFunction(EDynamicMeshComponentRenderUpdateMode UpdateMode=EDynamicMeshComponentRenderUpdateMode::FastUpdate)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439946)

Комментарий исходника

```
Clear an active VertexColor Remapping function if one exists, and update the mesh
```

<a id="sym-1440291"></a>

## UDynamicMeshComponent::HasVertexColorRemappingFunction

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 506 · prototype

```
bool UDynamicMeshComponent::HasVertexColorRemappingFunction()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439947)

Комментарий исходника

```
@return true if a VertexColor Remapping function is configured
```

<a id="sym-1440292"></a>

## UDynamicMeshComponent::RemapVertexColor

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 513 · prototype

```
void UDynamicMeshComponent::RemapVertexColor(FVector4f & VertexColorInOut)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439948)

Комментарий исходника

```
This function is passed via lambda to the RenderProxy to be able to access VertexColorMappingFunc
```

<a id="sym-1440293"></a>

## UDynamicMeshComponent::EnableSecondaryTriangleBuffers

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 530 · prototype

```
void UDynamicMeshComponent::EnableSecondaryTriangleBuffers(TUniqueFunction<bool (const FDynamicMesh3 *,int32)> SecondaryTriFilterFunc)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439949)

Комментарий исходника

```
If Secondary triangle buffers are enabled, then we will filter triangles that pass the given predicate
function into a second index buffer. These triangles will be drawn with the Secondary render material
that is set in the BaseDynamicMeshComponent. Calling this function invalidates the SceneProxy.
```

<a id="sym-1440294"></a>

## UDynamicMeshComponent::DisableSecondaryTriangleBuffers

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 535 · prototype

```
void UDynamicMeshComponent::DisableSecondaryTriangleBuffers()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439950)

Комментарий исходника

```
Disable secondary triangle buffers. This invalidates the SceneProxy.
```

<a id="sym-1440295"></a>

## UDynamicMeshComponent::SetExternalDecomposition

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 555 · prototype

```
void UDynamicMeshComponent::SetExternalDecomposition(TUniquePtr<FMeshRenderDecomposition> Decomposition)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439951)

Комментарий исходника

```
Configure a decomposition of the mesh, which will result in separate render buffers for each 
decomposition triangle group. Invalidates existing SceneProxy.
```

<a id="sym-1440296"></a>

## UDynamicMeshComponent::SetRenderMeshPostProcessor

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 573 · prototype

```
void UDynamicMeshComponent::SetRenderMeshPostProcessor(TUniquePtr<IRenderMeshPostProcessor> Processor)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439888)

Комментарий исходника

```
Add a render mesh processor, to be called before the mesh is sent for rendering.
```

<a id="sym-1440297"></a>

## UDynamicMeshComponent::GetRenderMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 578 · prototype

```
FDynamicMesh3 * UDynamicMeshComponent::GetRenderMesh()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439889)

Комментарий исходника

```
The SceneProxy should call these functions to get the post-processed RenderMesh. (See IRenderMeshPostProcessor.)
```

<a id="sym-1440298"></a>

## UDynamicMeshComponent::GetRenderMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 583 · prototype

```
const FDynamicMesh3 * UDynamicMeshComponent::GetRenderMesh() const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439890)

Комментарий исходника

```
The SceneProxy should call these functions to get the post-processed RenderMesh. (See IRenderMeshPostProcessor.)
```

<a id="sym-1440299"></a>

## UDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 598 · prototype

```
UDynamicMeshComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FComponentChildrenChangedDelegate,USceneComponent *,bool)
```

Явное объявление · строки 598–598

```
Объявляет многоадресный делегат. Аргументы объявления — (FComponentChildrenChangedDelegate,USceneComponent *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1440300"></a>

## UDynamicMeshComponent::ConfigureMaterialSet

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 619 · prototype

```
void UDynamicMeshComponent::ConfigureMaterialSet(const TArray<UMaterialInterface * > & NewMaterialSet,bool bDeleteExtraSlots=true)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439895)

Комментарий исходника

```
Set new list of Materials for the Mesh. Dynamic Mesh Component does not have 
Slot Names, so the size of the Material Set should be the same as the number of
different Material IDs on the mesh MaterialID attribute
@param bDeleteExtraSlots if true, extra Material Slots beyond max NewMaterialSet.Num() are removed
```

<a id="sym-1440301"></a>

## UDynamicMeshComponent::ValidateMaterialSlots

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 629 · prototype

```
bool UDynamicMeshComponent::ValidateMaterialSlots(bool bCreateIfMissing=true,bool bDeleteExtraSlots=true)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439893)

Комментарий исходника

```
Compute the maximum MaterialID on the DynamicMesh, and ensure that Material Slots match.
Pass both arguments as false to just do a check.
@param bCreateIfMissing if true, add extra (empty) Material Slots to match max MaterialID
@param bDeleteExtraSlots if true, extra Material Slots beyond max MaterialID are removed
@return true if at the end of this function, Material Slot Count == Max MaterialID
```

<a id="sym-1440302"></a>

## UDynamicMeshComponent::SetTangentsType

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 649 · prototype

```
void UDynamicMeshComponent::SetTangentsType(EDynamicMeshComponentTangentsMode NewTangentsType)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439896)

<a id="sym-1440303"></a>

## UDynamicMeshComponent::GetTangentsType

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 652 · function

```
EDynamicMeshComponentTangentsMode UDynamicMeshComponent::GetTangentsType() const
```

AST · строки 652–655

```
654 Возвращает TangentsType == EDynamicMeshComponentTangentsMode::Default ? UseDefaultTangentsType : TangentsType
```

<a id="sym-1440304"></a>

## UDynamicMeshComponent::GetTangentsTypePure

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 660 · function

```
EDynamicMeshComponentTangentsMode UDynamicMeshComponent::GetTangentsTypePure() const
```

Возвращает результат GetTangentsType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает GetTangentsType()
```

<a id="sym-1440305"></a>

## UDynamicMeshComponent::InvalidateAutoCalculatedTangents

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 668 · prototype

```
void UDynamicMeshComponent::InvalidateAutoCalculatedTangents()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439897)

Комментарий исходника

```
This function marks the auto tangents as dirty, they will be recomputed before they are used again
```

<a id="sym-1440306"></a>

## UDynamicMeshComponent::GetAutoCalculatedTangents

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 671 · prototype

```
const UE::Geometry::FMeshTangentsf * UDynamicMeshComponent::GetAutoCalculatedTangents()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439898)

Комментарий исходника

```
@return AutoCalculated Tangent Set, which may require that they be recomputed, or nullptr if not enabled/available
```

<a id="sym-1440307"></a>

## UDynamicMeshComponent::UpdateAutoCalculatedTangents

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 684 · prototype

```
void UDynamicMeshComponent::UpdateAutoCalculatedTangents()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439899)

<a id="sym-1440308"></a>

## UDynamicMeshComponent::UpdateDistanceField

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 697 · function

```
void UDynamicMeshComponent::UpdateDistanceField()
```

AST · строки 697–697

```
697 Пустое тело функции.
```

<a id="sym-1440309"></a>

## UDynamicMeshComponent::OnNewDistanceFieldData_Async

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 701 · function

```
void UDynamicMeshComponent::OnNewDistanceFieldData_Async(TUniquePtr<FDistanceFieldVolumeData> NewData)
```

AST · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-1440310"></a>

## UDynamicMeshComponent::EnableComplexAsSimpleCollision

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 714 · prototype

```
void UDynamicMeshComponent::EnableComplexAsSimpleCollision()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439982)

Комментарий исходника

```
calls SetComplexAsSimpleCollisionEnabled(true, true)
```

<a id="sym-1440311"></a>

## UDynamicMeshComponent::SetComplexAsSimpleCollisionEnabled

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 722 · prototype

```
void UDynamicMeshComponent::SetComplexAsSimpleCollisionEnabled(bool bEnabled,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439983)

Комментарий исходника

```
If bEnabled=true, sets bEnableComplexCollision=true and CollisionType=CTF_UseComplexAsSimple
If bEnabled=true, sets bEnableComplexCollision=false and CollisionType=CTF_UseDefault
@param bImmediateUpdate if true, UpdateCollision(true) is called
```

<a id="sym-1440312"></a>

## UDynamicMeshComponent::SetDeferredCollisionUpdatesEnabled

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 729 · prototype

```
void UDynamicMeshComponent::SetDeferredCollisionUpdatesEnabled(bool bEnabled,bool bImmediateUpdate=true)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439984)

Комментарий исходника

```
Set value of bDeferCollisionUpdates, when enabled, collision is not automatically recomputed each time the mesh changes.
@param bImmediateUpdate if true, UpdateCollision(true) is called if bEnabled=false, ie to force a collision rebuild
```

<a id="sym-1440313"></a>

## UDynamicMeshComponent::GetPhysicsTriMeshData

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 732 · prototype

```
bool UDynamicMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439967)

<a id="sym-1440314"></a>

## UDynamicMeshComponent::GetTriMeshSizeEstimates

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 733 · prototype

```
bool UDynamicMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439965)

<a id="sym-1440315"></a>

## UDynamicMeshComponent::ContainsPhysicsTriMeshData

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 734 · prototype

```
bool UDynamicMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439970)

<a id="sym-1440316"></a>

## UDynamicMeshComponent::WantsNegXTriMesh

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 735 · prototype

```
bool UDynamicMeshComponent::WantsNegXTriMesh()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439971)

<a id="sym-1440317"></a>

## UDynamicMeshComponent::GetBodySetup

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 738 · function

```
const UBodySetup * UDynamicMeshComponent::GetBodySetup() const
```

AST · строки 738–738

```
738 Возвращает MeshBodySetup
```

<a id="sym-1440318"></a>

## UDynamicMeshComponent::GetBodySetup

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 740 · prototype

```
UBodySetup * UDynamicMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439973)

Комментарий исходника

```
@return BodySetup for this Component. A new BodySetup will be created if one does not exist.
```

<a id="sym-1440319"></a>

## UDynamicMeshComponent::UpdateCollision

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 747 · prototype

```
void UDynamicMeshComponent::UpdateCollision(bool bOnlyIfPending=true)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439980)

Комментарий исходника

```
Force an update of the Collision/Physics data for this Component.
@param bOnlyIfPending only update if a collision update is pending, ie the underlying DynamicMesh changed and bDeferCollisionUpdates is enabled
```

<a id="sym-1440320"></a>

## UDynamicMeshComponent::SetSimpleCollisionShapes

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 759 · prototype

```
void UDynamicMeshComponent::SetSimpleCollisionShapes(const struct FKAggregateGeom & AggGeom,bool bUpdateCollision)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439975)

Комментарий исходника

```
Update the simple collision shapes associated with this mesh component

@param AggGeom				New simple collision shapes to be used
@param bUpdateCollision		Whether to automatically call UpdateCollision() -- if false, manually call it to register the change with the physics system
```

<a id="sym-1440321"></a>

## UDynamicMeshComponent::GetSimpleCollisionShapes

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 761 · function

```
const FKAggregateGeom & UDynamicMeshComponent::GetSimpleCollisionShapes() const
```

Границы Ctags · строки 761–764

```
763 Возвращает AggGeom
```

<a id="sym-1440322"></a>

## UDynamicMeshComponent::ClearSimpleCollisionShapes

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 770 · prototype

```
void UDynamicMeshComponent::ClearSimpleCollisionShapes(bool bUpdateCollision)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439976)

Комментарий исходника

```
Clear the simple collision shapes associated with this mesh component
@param bUpdateCollision		Whether to automatically call UpdateCollision() -- if false, manually call it to register the change with the physics system
```

<a id="sym-1440323"></a>

## UDynamicMeshComponent::SetTransientDeferCollisionUpdates

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 800 · prototype

```
void UDynamicMeshComponent::SetTransientDeferCollisionUpdates(bool bEnabled)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439985)

Комментарий исходника

```
The bDeferCollisionUpdates property is a serialized Component setting that controls when collision is regenerated.
However, in some cases where a UDynamicMesh is being programmatically edited (eg like a live deformation/etc), we
want to defer collision updates during the user interaction, but not change the serialized property. 
In this case a non-serialized version of the flag can be *temporarily* set via this function in C++.
```

<a id="sym-1440324"></a>

## UDynamicMeshComponent::InvalidatePhysicsData

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 806 · prototype

```
void UDynamicMeshComponent::InvalidatePhysicsData()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439977)

<a id="sym-1440325"></a>

## UDynamicMeshComponent::RebuildPhysicsData

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 807 · prototype

```
void UDynamicMeshComponent::RebuildPhysicsData()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439978)

<a id="sym-1440326"></a>

## UDynamicMeshComponent::UpdateLocalBounds

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 822 · prototype

```
void UDynamicMeshComponent::UpdateLocalBounds()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439901)

Комментарий исходника

```
Recompute LocalBounds from the current Mesh
```

<a id="sym-1440327"></a>

## UDynamicMeshComponent::FinishPhysicsAsyncCook

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 837 · prototype

```
void UDynamicMeshComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439979)

Комментарий исходника

```
Once async physics cook is done, create needed state
```

<a id="sym-1440328"></a>

## UDynamicMeshComponent::CreateBodySetupHelper

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 839 · prototype

```
UBodySetup * UDynamicMeshComponent::CreateBodySetupHelper()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439972)

<a id="sym-1440329"></a>

## UDynamicMeshComponent::SetBodySetup

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 842 · prototype

```
void UDynamicMeshComponent::SetBodySetup(UBodySetup * NewSetup)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439974)

Комментарий исходника

```
@return Set new BodySetup for this Component.
```

<a id="sym-1440330"></a>

## UDynamicMeshComponent::NotifyMaterialSetUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 848 · prototype

```
void UDynamicMeshComponent::NotifyMaterialSetUpdated()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439941)

Комментарий исходника

```
This is called to tell our RenderProxy about modifications to the material set.
We need to pass this on for things like material validation in the Editor.
```

<a id="sym-1440331"></a>

## UDynamicMeshComponent::GetBaseSceneProxy

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 867 · function

```
FBaseDynamicMeshSceneProxy * UDynamicMeshComponent::GetBaseSceneProxy()
```

AST · строки 867–867

```
867 Возвращает (FBaseDynamicMeshSceneProxy*)GetCurrentSceneProxy()
```

<a id="sym-1440332"></a>

## UDynamicMeshComponent::GetCurrentSceneProxy

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 872 · prototype

```
FDynamicMeshSceneProxy * UDynamicMeshComponent::GetCurrentSceneProxy()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439902)

Комментарий исходника

```
@return current render proxy, if valid, otherwise nullptr
```

<a id="sym-1440333"></a>

## UDynamicMeshComponent::ResetProxy

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 878 · prototype

```
void UDynamicMeshComponent::ResetProxy()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439903)

Комментарий исходника

```
Fully invalidate all rendering data for this Component. Current Proxy will be discarded, Bounds and possibly Tangents recomputed, etc
```

<a id="sym-1440334"></a>

## UDynamicMeshComponent::CreateSceneProxy

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 881 · prototype

```
FPrimitiveSceneProxy * UDynamicMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439936)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-1440335"></a>

## UDynamicMeshComponent::CalcBounds

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 884 · prototype

```
FBoxSphereBounds UDynamicMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439954)

Комментарий исходника

```
~ USceneComponent Interface.
```

<a id="sym-1440336"></a>

## UDynamicMeshComponent::OnChildAttached

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 885 · prototype

```
void UDynamicMeshComponent::OnChildAttached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439962)

<a id="sym-1440337"></a>

## UDynamicMeshComponent::OnChildDetached

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 886 · prototype

```
void UDynamicMeshComponent::OnChildDetached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439963)

<a id="sym-1440338"></a>

## UDynamicMeshComponent::Serialize

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 889 · prototype

```
void UDynamicMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439881)

Комментарий исходника

```
~ UObject Interface.
```

<a id="sym-1440339"></a>

## UDynamicMeshComponent::PostLoad

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 890 · prototype

```
void UDynamicMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439882)

<a id="sym-1440340"></a>

## UDynamicMeshComponent::PostEditImport

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 891 · prototype

```
void UDynamicMeshComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439883)

<a id="sym-1440341"></a>

## UDynamicMeshComponent::BeginDestroy

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 892 · prototype

```
void UDynamicMeshComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439981)

<a id="sym-1440342"></a>

## UDynamicMeshComponent::PostEditChangeProperty

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 894 · prototype

```
void UDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439884)

<a id="sym-1440343"></a>

## UDynamicMeshComponent::SetSceneProxyVerifyUsedMaterials

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 899 · prototype

```
void UDynamicMeshComponent::SetSceneProxyVerifyUsedMaterials(bool bState)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439986)

Комментарий исходника

```
Set whether or not to validate mesh batch materials against the component materials.
```

<a id="sym-1440344"></a>

## UDynamicMeshComponent::InternalOnMeshUpdated

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 904 · prototype

```
void UDynamicMeshComponent::InternalOnMeshUpdated()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439964)

Комментарий исходника

```
Internal helper to be called when mesh data is updated
```

<a id="sym-1440345"></a>

## UDynamicMeshComponent::BroadcastMeshPropertyChangeEvent

Source/Runtime/GeometryFramework/Public/Components/DynamicMeshComponent.h, строка 906 · prototype

```
void UDynamicMeshComponent::BroadcastMeshPropertyChangeEvent()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439960)

<a id="sym-1440346"></a>

## FMeshRenderBufferSet::FMeshRenderBufferSet

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 97 · function

```
FMeshRenderBufferSet::FMeshRenderBufferSet(ERHIFeatureLevel::Type FeatureLevelType)
```

AST · строки 97–107

```
98 Инициализирует — : VertexFactory(FeatureLevelType, "FMeshRenderBufferSet")
100 Вызывает StaticMeshVertexBuffer.SetUseFullPrecisionUVs(true)
101 Вызывает StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(true)
103 Ветка препроцессора — #if RHI_RAYTRACING
104   Вызывает EnumAddFlags(IndexBuffer.UsageFlags, EBufferUsageFlags::ShaderResource)
105   Вызывает EnumAddFlags(SecondaryIndexBuffer.UsageFlags, EBufferUsageFlags::ShaderResource)
```

<a id="sym-1440347"></a>

## FMeshRenderBufferSet::~FMeshRenderBufferSet

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 109 · function

```
FMeshRenderBufferSet::~FMeshRenderBufferSet()
```

AST · строки 109–134

```
111 Если (TriangleCount > 0)
113   Вызывает PositionVertexBuffer.ReleaseResource()
114   Вызывает StaticMeshVertexBuffer.ReleaseResource()
115   Вызывает ColorVertexBuffer.ReleaseResource()
116   Вызывает VertexFactory.ReleaseResource()
117   Если (IndexBuffer.IsInitialized())
119     Вызывает IndexBuffer.ReleaseResource()
121   Если (SecondaryIndexBuffer.IsInitialized())
123     Вызывает SecondaryIndexBuffer.ReleaseResource()
126   Ветка препроцессора — #if RHI_RAYTRACING
127     Если (bEnableRaytracing)
129       Вызывает PrimaryRayTracingGeometry.ReleaseResource()
130       Вызывает SecondaryRayTracingGeometry.ReleaseResource()
```

<a id="sym-1440348"></a>

## FMeshRenderBufferSet::Upload

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 141 · prototype

```
void FMeshRenderBufferSet::Upload()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440024)

Комментарий исходника

```
Upload initialized mesh buffers.
@warning This can only be called on the Rendering Thread.
```

<a id="sym-1440349"></a>

## FMeshRenderBufferSet::UploadIndexBufferUpdate

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 150 · function

```
void FMeshRenderBufferSet::UploadIndexBufferUpdate()
```

AST · строки 150–166

```
153 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
155 Если (IndexBuffer.Indices.Num() > 0)
157   Вызывает InitOrUpdateResource(RHICmdList, &IndexBuffer)
159 Если (bEnableSecondaryIndexBuffer && SecondaryIndexBuffer.Indices.Num() > 0)
161   Вызывает InitOrUpdateResource(RHICmdList, &SecondaryIndexBuffer)
164 Вызывает InvalidateRayTracingData()
165 Вызывает ValidateRayTracingData()
```

<a id="sym-1440350"></a>

## FMeshRenderBufferSet::UploadVertexUpdate

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 174 · prototype

```
void FMeshRenderBufferSet::UploadVertexUpdate(bool bPositions,bool bMeshAttribs,bool bColors)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440025)

Комментарий исходника

```
Fast path to only update vertex buffers. This path rebuilds all the
resources and reconfigures the vertex factory, so the counts/etc could be modified.
@warning This can only be called on the Rendering Thread.
```

<a id="sym-1440351"></a>

## FMeshRenderBufferSet::TransferVertexUpdateToGPU

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 183 · prototype

```
void FMeshRenderBufferSet::TransferVertexUpdateToGPU(FRHICommandListBase & RHICmdList,bool bPositions,bool bNormals,bool bTexCoords,bool bColors)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440026)

Комментарий исходника

```
Fast path to update various vertex buffers. This path does not support changing the
size/counts of any of the sub-buffers, a direct memcopy from the CPU-side buffer to the RHI buffer is used.
@warning This can only be called on the Rendering Thread.
```

<a id="sym-1440352"></a>

## FMeshRenderBufferSet::InvalidateRayTracingData

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 186 · function

```
void FMeshRenderBufferSet::InvalidateRayTracingData()
```

AST · строки 186–191

```
188 Ветка препроцессора — #if RHI_RAYTRACING
189   Записывает в bIsRayTracingDataValid значение false
```

<a id="sym-1440353"></a>

## FMeshRenderBufferSet::ValidateRayTracingData

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 196 · function

```
void FMeshRenderBufferSet::ValidateRayTracingData()
```

AST · строки 196–206

```
198 Ветка препроцессора — #if RHI_RAYTRACING
199   Если (bIsRayTracingDataValid == false && IsRayTracingEnabled() && bEnableRaytracing)
201     Вызывает UpdateRaytracingGeometryIfEnabled()
203     Записывает в bIsRayTracingDataValid значение true
```

<a id="sym-1440354"></a>

## FMeshRenderBufferSet::UpdateRaytracingGeometryIfEnabled

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 212 · function

```
void FMeshRenderBufferSet::UpdateRaytracingGeometryIfEnabled()
```

AST · строки 212–248

```
214 Ветка препроцессора — #if RHI_RAYTRACING
216   Вызывает PrimaryRayTracingGeometry.ReleaseResource()
217   Вызывает SecondaryRayTracingGeometry.ReleaseResource()
218   Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
220   Цикл — for (int32 k = 0; k < 2; ++k)
222     Объявляет — FDynamicMeshIndexBuffer32& UseIndexBuffer = (k == 0) ? IndexBuffer : SecondaryIndexBuffer;
223     Если (UseIndexBuffer.Indices.Num() == 0)
225       Переходит к следующей итерации — continue;
228     Объявляет — FRayTracingGeometry& RayTracingGeometry = (k == 0) ? PrimaryRayTracingGeometry : SecondaryRayTracingGeometry;
230     Объявляет — FRayTracingGeometryInitializer Initializer;
231     Записывает в Initializer.IndexBuffer значение UseIndexBuffer.IndexBufferRHI
232     Записывает в Initializer.TotalPrimitiveCount значение UseIndexBuffer.Indices.Num() / 3
233     Записывает в Initializer.GeometryType значение RTGT_Triangles
234     Записывает в Initializer.bFastBuild значение true
235     Записывает в Initializer.bAllowUpdate значение false
237     Объявляет — FRayTracingGeometrySegment Segment;
238     Записывает в Segment.VertexBuffer значение PositionVertexBuffer.VertexBufferRHI
239     Записывает в Segment.NumPrimitives значение Initializer.TotalPrimitiveCount
240     Записывает в Segment.MaxVertices значение PositionVertexBuffer.GetNumVertices()
242     Вызывает Initializer.Segments.Add(Segment)
244     Вызывает RayTracingGeometry.SetInitializer(MoveTemp(Initializer))
245     Вызывает RayTracingGeometry.InitResource(RHICmdList)
```

<a id="sym-1440355"></a>

## FMeshRenderBufferSet::InitOrUpdateResource

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 256 · function

```
void FMeshRenderBufferSet::InitOrUpdateResource(FRHICommandListBase & RHICmdList,FRenderResource * Resource)
```

AST · строки 256–266

```
258 Если (!Resource->IsInitialized())
260   Вызывает Resource->InitResource(RHICmdList)
262 Иначе
264   Вызывает Resource->UpdateRHI(RHICmdList)
```

<a id="sym-1440356"></a>

## FMeshRenderBufferSet::DestroyRenderBufferSet

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 275 · function

```
void FMeshRenderBufferSet::DestroyRenderBufferSet(FMeshRenderBufferSet * BufferSet)
```

AST · строки 275–284

```
278 Если (BufferSet->TriangleCount == 0)
280   Завершает вызов без значения
283 Операция — delete BufferSet
```

<a id="sym-1440357"></a>

## FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 357 · function

```
void FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const FDynamicMeshUVOverlay * UVOverlay,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bTrackTriangles=false,bool bParallel=false)
```

AST · строки 357–372

```
368 Объявляет — TArray<const FDynamicMeshUVOverlay*> UVOverlays;
369 Вызывает UVOverlays.Add(UVOverlay)
370 Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, NumTriangles, Enumerable, UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel)
```

<a id="sym-1440358"></a>

## FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 380 · prototype

```
void FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const TArray<const FDynamicMeshUVOverlay *,UVOverlayListAllocator> & UVOverlays,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bTrackTriangles=false,bool bParallel=false)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440366)

Комментарий исходника

```
Initialize rendering buffers from given attribute overlays.
Creates three vertices per triangle, IE no shared vertices in buffers.
```

<a id="sym-1440359"></a>

## FMeshRenderBufferSetConversionUtil::UpdateSecondaryTriangleBuffer

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 398 · prototype

```
void FMeshRenderBufferSetConversionUtil::UpdateSecondaryTriangleBuffer(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,bool bDuplicate)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440027)

Комментарий исходника

```
Filter the triangles in a FMeshRenderBufferSet into the SecondaryIndexBuffer.
Requires that RenderBuffers->Triangles has been initialized.
@param bDuplicate if set, then primary IndexBuffer is unmodified and SecondaryIndexBuffer contains duplicates. Otherwise triangles are sorted via predicate into either primary or secondary.
```

<a id="sym-1440360"></a>

## FMeshRenderBufferSetConversionUtil::RecomputeRenderBufferTriangleIndexSets

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 408 · prototype

```
void FMeshRenderBufferSetConversionUtil::RecomputeRenderBufferTriangleIndexSets(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440028)

Комментарий исходника

```
RecomputeRenderBufferTriangleIndexSets re-sorts the existing set of triangles in a FMeshRenderBufferSet
into primary and secondary index buffers. Note that UploadIndexBufferUpdate() must be called
after this function!
```

<a id="sym-1440361"></a>

## FMeshRenderBufferSetConversionUtil::UpdateVertexBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 417 · prototype

```
void FMeshRenderBufferSetConversionUtil::UpdateVertexBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bUpdatePositions=true,bool bUpdateNormals=false,bool bUpdateColors=false)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440368)

Комментарий исходника

```
Update vertex positions/normals/colors of an existing set of render buffers.
Assumes that buffers were created with unshared vertices, ie three vertices per triangle, eg by InitializeBuffersFromOverlays()
```

<a id="sym-1440362"></a>

## FMeshRenderBufferSetConversionUtil::UpdateVertexUVBufferFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 433 · prototype

```
void FMeshRenderBufferSetConversionUtil::UpdateVertexUVBufferFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int32 NumTriangles,const TriangleEnumerable & Enumerable,const TArray<const FDynamicMeshUVOverlay *,UVOverlayListAllocator> & UVOverlays)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440369)

Комментарий исходника

```
Update vertex uvs of an existing set of render buffers.
Assumes that buffers were created with unshared vertices, ie three vertices per triangle, eg by InitializeBuffersFromOverlays()
```

<a id="sym-1440363"></a>

## FMeshRenderBufferSetConversionUtil::GetOverlayColorAsFColor

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 442 · function

```
FColor FMeshRenderBufferSetConversionUtil::GetOverlayColorAsFColor(const FDynamicMeshColorOverlay * ColorOverlay,int32 ElementID)
```

AST · строки 442–464

```
445 Вызывает checkSlow(ColorOverlay)
446 Объявляет — FVector4f UseColor = ColorOverlay->GetElement(ElementID);
448 Если (bApplyVertexColorRemapping)
450   Вызывает VertexColorRemappingFunc(UseColor)
453 Если (ColorSpaceTransformMode == EDynamicMeshVertexColorTransformMode::SRGBToLinear)
456   Объявляет — FColor QuantizedSRGBColor = ((FLinearColor)UseColor).ToFColor(false);
457   Возвращает FLinearColor(QuantizedSRGBColor).ToFColor(false)
459 Иначе
461   Объявляет — bool bConvertToSRGB = (ColorSpaceTransformMode == EDynamicMeshVertexColorTransformMode::LinearToSRGB);
462   Возвращает ((FLinearColor)UseColor).ToFColor(bConvertToSRGB)
```

<a id="sym-1440364"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::Convert

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 487 · prototype

```
void FDynamicMeshComponentToMeshRenderBufferSet::Convert(class UDynamicMeshComponent & DynamicMeshComponent,FMeshRenderBufferSet & MeshRenderBufferSet,bool bUseComponentSettings=true)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440029)

Комментарий исходника

```
note, this conversion may recompute the tangents on the DynamicMeshComponent
since a dynamic mesh component with "autocalculated" tangents will compute them on first request
@param DynamicMeshComponent - the mesh to be converted
@param MeshRenderBufferSet  - the buffer set to be initialized
@param bUseComponentSettings - if true, the Component settings will override (and update)  MeshRederBufferSetBuilder.{ColorspaceTransformMode, bUsePerTriangleNormals}.
```

<a id="sym-1440365"></a>

## FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 490 · prototype

```
TUniqueFunction<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> FDynamicMeshComponentToMeshRenderBufferSet::MakeTangentsFunc(class UDynamicMeshComponent & DynamicMeshCompnent,bool bSkipAutoCompute=false)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440030)

<a id="sym-1440366"></a>

## FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 504 · function

```
void FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const TArray<const FDynamicMeshUVOverlay *,UVOverlayListAllocator> & UVOverlays,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bTrackTriangles,bool bParallel)
```

AST · строки 504–629

```
516 Записывает в RenderBuffers->TriangleCount значение NumTriangles
517 Если (NumTriangles == 0)
519   Завершает вызов без значения
522 Объявляет — bool bHaveColors = (ColorOverlay != nullptr) && (bIgnoreVertexColors == false);
524 Объявляет — const int NumVertices = NumTriangles * 3;
525 Объявляет — const int NumUVOverlays = UVOverlays.Num();
526 Объявляет — const int NumTexCoords = FMath::Max(1, NumUVOverlays);
529 Вызывает RenderBuffers->PositionVertexBuffer.Init(NumVertices)
530 Вызывает RenderBuffers->StaticMeshVertexBuffer.Init(NumVertices, NumTexCoords)
531 Вызывает RenderBuffers->ColorVertexBuffer.Init(NumVertices)
532 Вызывает RenderBuffers->IndexBuffer.Indices.AddUninitialized(NumTriangles * 3)
536 Объявляет — const bool bBuildTriangleList = bTrackTriangles || bUseSecondaryTriBuffers;
539 Объявляет — TArray<int32> TriangleArray;
541 Вызывает TriangleArray.Reserve(NumTriangles)
542 Перебор — for (int TriangleID : Enumerable)
544   Вызывает TriangleArray.Add(TriangleID)
548 Объявляет — TArray<uint32>& IndexBuffer = RenderBuffers->IndexBuffer.Indices;
551 Цикл — for (int idx = 0, IdxMax = 3 * NumTriangles; idx < IdxMax; ++idx)
553   Записывает в IndexBuffer[idx] значение idx
558 Вызывает ParallelFor(TriangleArray.Num(), [&](int idx) { int32 TriangleID = TriangleArray[idx]; FIndex3i Tri = Mesh->GetTriangle(TriangleID); FIndex3i TriNormal = (NormalOverlay != nullptr) ? NormalOverlay->GetTriangle(TriangleID) : FIndex3i::Zero(); FIndex3i TriColor = (ColorOverlay != nullptr) ? ColorOverlay->GetTriangle(TriangleID) : FIndex3i::Zero(); FColor UniformTriColor = ConstantVertexColor; if (bUsePerTriangleColor && PerTriangleColorFunc != nullptr) { UniformTriColor = PerTriangleColorFunc(Mesh, TriangleID); bHaveColors = false; } int32 VertIdx = idx * 3; for (int j = 0; j < 3; ++j) { RenderBuffers->PositionVertexBuffer.VertexPosition(VertIdx) = (FVector3f)Mesh->GetVertex(Tri[j]); FVector3f Normal; if (bUsePerTriangleNormals) { Normal = (FVector3f)Mesh->GetTriNormal(TriangleID); } else { Normal = (NormalOverlay != nullptr && TriNormal[j] != FDynamicMesh3::InvalidID) ? NormalOverlay->GetElement(TriNormal[j]) : Mesh->GetVertexNormal(Tri[j]); } // get tangents FVector3f TangentX, TangentY; TangentsFunc(Tri[j], TriangleID, j, Normal, TangentX, TangentY); RenderBuffers->StaticMeshVertexBuffer.SetVertexTangents(VertIdx, TangentX, TangentY, Normal); FColor VertexFColor = (bHaveColors && TriColor[j] != FDynamicMesh3::InvalidID) ? GetOverlayColorAsFColor(ColorOverlay, TriColor[j]) : UniformTriColor; RenderBuffers->ColorVertexBuffer.VertexColor(VertIdx) = VertexFColor; VertIdx++; } for (int32 k = 0; k < NumTexCoords; ++k) { VertIdx = idx * 3; FIndex3i UVTriangle = (k < NumUVOverlays && UVOverlays[k] != nullptr) ? UVOverlays[k]->GetTriangle(TriangleID) : FIndex3i::Invalid(); for (int j = 0; j < 3; ++j) { FVector2f UV = (UVTriangle[j] != FDynamicMesh3::InvalidID) ? UVOverlays[k]->GetElement(UVTriangle[j]) : FVector2f::Zero(); RenderBuffers->StaticMeshVertexBuffer.SetVertexUV(VertIdx, k, UV); VertIdx++; } } }, !bParallel)
618 Если (bBuildTriangleList)
620   Записывает в RenderBuffers->Triangles значение MoveTemp(TriangleArray)
624 Если (bUseSecondaryTriBuffers)
626   Записывает в RenderBuffers->bEnableSecondaryIndexBuffer значение true
627   Вызывает UpdateSecondaryTriangleBuffer(RenderBuffers, Mesh, false)
```

<a id="sym-1440367"></a>

## FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays::__anonf191228d0102

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 559 · function

```
FMeshRenderBufferSetConversionUtil::InitializeBuffersFromOverlays::__anonf191228d0102(int idx)
```

Лямбда AST · строки 559–616

```
558 Захват лямбды — [&]
560 Объявляет — int32 TriangleID = TriangleArray[idx];
561 Объявляет — FIndex3i Tri = Mesh->GetTriangle(TriangleID);
564 Объявляет — FIndex3i TriNormal = (NormalOverlay != nullptr) ? NormalOverlay->GetTriangle(TriangleID) : FIndex3i::Zero();
565 Объявляет — FIndex3i TriColor = (ColorOverlay != nullptr) ? ColorOverlay->GetTriangle(TriangleID) : FIndex3i::Zero();
567 Объявляет — FColor UniformTriColor = ConstantVertexColor;
568 Если (bUsePerTriangleColor && PerTriangleColorFunc != nullptr)
570   Записывает в UniformTriColor значение PerTriangleColorFunc(Mesh, TriangleID)
571   Записывает в bHaveColors значение false
574 Объявляет — int32 VertIdx = idx * 3;
575 Цикл — for (int j = 0; j < 3; ++j)
577   Записывает в RenderBuffers->PositionVertexBuffer.VertexPosition(VertIdx) значение (FVector3f)Mesh->GetVertex(Tri[j])
579   Объявляет — FVector3f Normal;
580   Если (bUsePerTriangleNormals)
582     Записывает в Normal значение (FVector3f)Mesh->GetTriNormal(TriangleID)
584   Иначе
586     Записывает в Normal значение (NormalOverlay != nullptr && TriNormal[j] != FDynamicMesh3::InvalidID) ? NormalOverlay->GetElement(TriNormal[j]) : Mesh->GetVertexNormal(Tri[j])
591   Объявляет — FVector3f TangentX, TangentY;
592   Вызывает TangentsFunc(Tri[j], TriangleID, j, Normal, TangentX, TangentY)
594   Вызывает RenderBuffers->StaticMeshVertexBuffer.SetVertexTangents(VertIdx, TangentX, TangentY, Normal)
596   Объявляет — FColor VertexFColor = (bHaveColors && TriColor[j] != FDynamicMesh3::InvalidID) ? GetOverlayColorAsFColor(ColorOverlay, TriColor[j]) : UniformTriColor;
599   Записывает в RenderBuffers->ColorVertexBuffer.VertexColor(VertIdx) значение VertexFColor
601   Операция — VertIdx++
604 Цикл — for (int32 k = 0; k < NumTexCoords; ++k)
606   Записывает в VertIdx значение idx * 3
607   Объявляет — FIndex3i UVTriangle = (k < NumUVOverlays && UVOverlays[k] != nullptr) ? UVOverlays[k]->GetTriangle(TriangleID) : FIndex3i::Invalid();
608   Цикл — for (int j = 0; j < 3; ++j)
610     Объявляет — FVector2f UV = (UVTriangle[j] != FDynamicMesh3::InvalidID) ? UVOverlays[k]->GetElement(UVTriangle[j]) : FVector2f::Zero();
612     Вызывает RenderBuffers->StaticMeshVertexBuffer.SetVertexUV(VertIdx, k, UV)
613     Операция — VertIdx++
```

<a id="sym-1440368"></a>

## FMeshRenderBufferSetConversionUtil::UpdateVertexBuffersFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 637 · function

```
void FMeshRenderBufferSetConversionUtil::UpdateVertexBuffersFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int NumTriangles,const TriangleEnumerable & Enumerable,const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshColorOverlay * ColorOverlay,TFunctionRef<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> TangentsFunc,bool bUpdatePositions,bool bUpdateNormals,bool bUpdateColors)
```

AST · строки 637–714

```
647 Если (RenderBuffers->TriangleCount == 0)
649   Завершает вызов без значения
652 Объявляет — bool bHaveColors = (ColorOverlay != nullptr) && (bIgnoreVertexColors == false);
654 Объявляет — int NumVertices = NumTriangles * 3;
655 Если ((bUpdatePositions && ensure(RenderBuffers->PositionVertexBuffer.GetNumVertices() == NumVertices) == false) || (bUpdateNormals && ensure(RenderBuffers->StaticMeshVertexBuffer.GetNumVertices() == NumVertices) == false) || (bUpdateColors && ensure(RenderBuffers->ColorVertexBuffer.GetNumVertices() == NumVertices) == false))
659   Завершает вызов без значения
662 Объявляет — int VertIdx = 0;
663 Объявляет — FVector3f TangentX, TangentY;
664 Перебор — for (int TriangleID : Enumerable)
666   Объявляет — FIndex3i Tri = Mesh->GetTriangle(TriangleID);
668   Объявляет — FIndex3i TriNormal = (bUpdateNormals && NormalOverlay != nullptr) ? NormalOverlay->GetTriangle(TriangleID) : FIndex3i::Zero();
669   Объявляет — FIndex3i TriColor = (bUpdateColors && ColorOverlay != nullptr) ? ColorOverlay->GetTriangle(TriangleID) : FIndex3i::Zero();
671   Объявляет — FColor UniformTriColor = ConstantVertexColor;
672   Если (bUpdateColors && bUsePerTriangleColor && PerTriangleColorFunc != nullptr)
674     Записывает в UniformTriColor значение PerTriangleColorFunc(Mesh, TriangleID)
675     Записывает в bHaveColors значение false
678   Цикл — for (int j = 0; j < 3; ++j)
680     Если (bUpdatePositions)
682       Записывает в RenderBuffers->PositionVertexBuffer.VertexPosition(VertIdx) значение (FVector3f)Mesh->GetVertex(Tri[j])
685     Если (bUpdateNormals)
688       Объявляет — FVector3f Normal;
689       Если (bUsePerTriangleNormals)
691         Записывает в Normal значение (FVector3f)Mesh->GetTriNormal(TriangleID)
693       Иначе
695         Записывает в Normal значение (NormalOverlay != nullptr && TriNormal[j] != FDynamicMesh3::InvalidID) ? NormalOverlay->GetElement(TriNormal[j]) : Mesh->GetVertexNormal(Tri[j])
699       Вызывает TangentsFunc(Tri[j], TriangleID, j, Normal, TangentX, TangentY)
701       Вызывает RenderBuffers->StaticMeshVertexBuffer.SetVertexTangents(VertIdx, (FVector3f)TangentX, (FVector3f)TangentY, (FVector3f)Normal)
704     Если (bUpdateColors)
706       Объявляет — FColor VertexFColor = (bHaveColors && TriColor[j] != FDynamicMesh3::InvalidID) ? GetOverlayColorAsFColor(ColorOverlay, TriColor[j]) : UniformTriColor;
708       Записывает в RenderBuffers->ColorVertexBuffer.VertexColor(VertIdx) значение VertexFColor
711     Операция — VertIdx++
```

<a id="sym-1440369"></a>

## FMeshRenderBufferSetConversionUtil::UpdateVertexUVBufferFromOverlays

Source/Runtime/GeometryFramework/Public/Components/MeshRenderBufferSet.h, строка 717 · function

```
void FMeshRenderBufferSetConversionUtil::UpdateVertexUVBufferFromOverlays(FMeshRenderBufferSet * RenderBuffers,const FDynamicMesh3 * Mesh,int32 NumTriangles,const TriangleEnumerable & Enumerable,const TArray<const FDynamicMeshUVOverlay *,UVOverlayListAllocator> & UVOverlays)
```

AST · строки 717–765

```
724 Если (RenderBuffers->TriangleCount == 0)
726   Завершает вызов без значения
728 Объявляет — int NumVertices = NumTriangles * 3;
729 Если (ensure(RenderBuffers->StaticMeshVertexBuffer.GetNumVertices() == NumVertices) == false)
731   Завершает вызов без значения
734 Объявляет — int NumUVOverlays = UVOverlays.Num();
735 Объявляет — int NumTexCoords = RenderBuffers->StaticMeshVertexBuffer.GetNumTexCoords();
736 Если (!ensure(NumUVOverlays <= NumTexCoords))
738   Завершает вызов без значения
742 Объявляет — TArray<FIndex3i, TFixedAllocator<MAX_STATIC_TEXCOORDS>> UVTriangles;
743 Вызывает UVTriangles.SetNum(NumTexCoords)
745 Объявляет — int VertIdx = 0;
746 Перебор — for (int TriangleID : Enumerable)
748   Цикл — for (int32 k = 0; k < NumTexCoords; ++k)
750     Записывает в UVTriangles[k] значение (k < NumUVOverlays && UVOverlays[k] != nullptr) ? UVOverlays[k]->GetTriangle(TriangleID) : FIndex3i::Invalid()
753   Цикл — for (int j = 0; j < 3; ++j)
755     Цикл — for (int32 k = 0; k < NumTexCoords; ++k)
757       Объявляет — FVector2f UV = (UVTriangles[k][j] != FDynamicMesh3::InvalidID) ? UVOverlays[k]->GetElement(UVTriangles[k][j]) : FVector2f::Zero();
759       Вызывает RenderBuffers->StaticMeshVertexBuffer.SetVertexUV(VertIdx, k, UV)
762     Операция — ++VertIdx
```

<a id="sym-1440370"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 11 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-1440371"></a>

## FMeshRenderDecomposition::FMeshRenderDecomposition

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 24 · prototype

```
FMeshRenderDecomposition::FMeshRenderDecomposition(FMeshRenderDecomposition &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440372"></a>

## FMeshRenderDecomposition::operator =

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 25 · prototype

```
FMeshRenderDecomposition & FMeshRenderDecomposition::operator =(FMeshRenderDecomposition &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1440373"></a>

## FMeshRenderDecomposition::FMeshRenderDecomposition

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 27 · prototype

```
FMeshRenderDecomposition::FMeshRenderDecomposition()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440374"></a>

## FMeshRenderDecomposition::FMeshRenderDecomposition

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 28 · prototype

```
FMeshRenderDecomposition::FMeshRenderDecomposition(const FMeshRenderDecomposition &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1440375"></a>

## FMeshRenderDecomposition::operator =

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 29 · prototype

```
FMeshRenderDecomposition & FMeshRenderDecomposition::operator =(const FMeshRenderDecomposition &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1440376"></a>

## FMeshRenderDecomposition::Initialize

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 42 · function

```
void FMeshRenderDecomposition::Initialize(int32 Count)
```

AST · строки 42–49

```
44 Вызывает Groups.SetNum(Count)
45 Цикл — for (int32 k = 0; k < Count; ++k)
47   Записывает в Groups[k] значение MakeUnique<FGroup>()
```

<a id="sym-1440377"></a>

## FMeshRenderDecomposition::AppendGroup

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 51 · function

```
int32 FMeshRenderDecomposition::AppendGroup()
```

AST · строки 51–57

```
53 Объявляет — int32 N = Groups.Num();
54 Вызывает Groups.SetNum(N + 1)
55 Записывает в Groups[N] значение MakeUnique<FGroup>()
56 Возвращает N
```

<a id="sym-1440378"></a>

## FMeshRenderDecomposition::Num

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 59 · function

```
int32 FMeshRenderDecomposition::Num() const
```

Возвращает результат Groups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Groups.Num()
```

<a id="sym-1440379"></a>

## FMeshRenderDecomposition::IsGroup

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 64 · function

```
bool FMeshRenderDecomposition::IsGroup(int32 Index) const
```

AST · строки 64–67

```
66 Возвращает Groups[Index] != nullptr
```

<a id="sym-1440380"></a>

## FMeshRenderDecomposition::GetGroup

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 69 · function

```
FGroup & FMeshRenderDecomposition::GetGroup(int32 Index)
```

Границы Ctags · строки 69–72

```
71 Возвращает *Groups[Index]
```

<a id="sym-1440381"></a>

## FMeshRenderDecomposition::GetGroup

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 74 · function

```
const FGroup & FMeshRenderDecomposition::GetGroup(int32 Index) const
```

Границы Ctags · строки 74–77

```
76 Возвращает *Groups[Index]
```

<a id="sym-1440382"></a>

## FMeshRenderDecomposition::GetGroupForTriangle

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 79 · function

```
int32 FMeshRenderDecomposition::GetGroupForTriangle(int32 TriangleID) const
```

Возвращает результат индексирования TriangleToGroupMap значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TriangleToGroupMap.

AST · строки 79–82

```
81 Возвращает TriangleToGroupMap[TriangleID]
```

<a id="sym-1440383"></a>

## FMeshRenderDecomposition::BuildAssociations

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 87 · prototype

```
void FMeshRenderDecomposition::BuildAssociations(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440034)

Комментарий исходника

```
Construct mappings between mesh and groups (eg TriangleToGroupMap)
```

<a id="sym-1440384"></a>

## FMeshRenderDecomposition::BuildMaterialDecomposition

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 93 · prototype

```
void FMeshRenderDecomposition::BuildMaterialDecomposition(const FDynamicMesh3 * Mesh,const FComponentMaterialSet * MaterialSet,FMeshRenderDecomposition & Decomp)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440036)

Комментарий исходника

```
Build decomposition with one group for each MaterialID of mesh
```

<a id="sym-1440385"></a>

## FMeshRenderDecomposition::BuildChunkedDecomposition

Source/Runtime/GeometryFramework/Public/Components/MeshRenderDecomposition.h, строка 99 · prototype

```
void FMeshRenderDecomposition::BuildChunkedDecomposition(const FDynamicMesh3 * Mesh,const FComponentMaterialSet * MaterialSet,FMeshRenderDecomposition & Decomp,int32 MaxChunkSize=1<<14)
```

Комментарий исходника

```
Build per-material decomposition, and then split each of those into chunks of at most MaxChunkSize
(actual chunk sizes will be highly variable and some may be very small...)
```

<a id="sym-1440386"></a>

## ADynamicMeshActor::GetDynamicMeshComponent

Source/Runtime/GeometryFramework/Public/DynamicMeshActor.h, строка 26 · function

```
UDynamicMeshComponent * ADynamicMeshActor::GetDynamicMeshComponent() const
```

AST · строки 26–26

```
26 Возвращает DynamicMeshComponent
```

<a id="sym-1440387"></a>

## ADynamicMeshActor::GetComputeMeshPool

Source/Runtime/GeometryFramework/Public/DynamicMeshActor.h, строка 49 · prototype

```
UDynamicMeshPool * ADynamicMeshActor::GetComputeMeshPool()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440044)

Комментарий исходника

```
Access the compute mesh pool
```

<a id="sym-1440388"></a>

## ADynamicMeshActor::AllocateComputeMesh

Source/Runtime/GeometryFramework/Public/DynamicMeshActor.h, строка 53 · prototype

```
UDynamicMesh * ADynamicMeshActor::AllocateComputeMesh()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440045)

Комментарий исходника

```
Request a compute mesh from the Pool, which will return a previously-allocated mesh or add and return a new one. If the Pool is disabled, a new UDynamicMesh will be allocated and returned.
```

<a id="sym-1440389"></a>

## ADynamicMeshActor::ReleaseComputeMesh

Source/Runtime/GeometryFramework/Public/DynamicMeshActor.h, строка 57 · prototype

```
bool ADynamicMeshActor::ReleaseComputeMesh(UDynamicMesh * Mesh)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440046)

Комментарий исходника

```
Release a compute mesh back to the Pool
```

<a id="sym-1440390"></a>

## ADynamicMeshActor::ReleaseAllComputeMeshes

Source/Runtime/GeometryFramework/Public/DynamicMeshActor.h, строка 61 · prototype

```
void ADynamicMeshActor::ReleaseAllComputeMeshes()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440047)

Комментарий исходника

```
Release all compute meshes that the Pool has allocated
```

<a id="sym-1440391"></a>

## ADynamicMeshActor::FreeAllComputeMeshes

Source/Runtime/GeometryFramework/Public/DynamicMeshActor.h, строка 65 · prototype

```
void ADynamicMeshActor::FreeAllComputeMeshes()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440048)

Комментарий исходника

```
Release all compute meshes that the Pool has allocated, and then release them from the Pool, so that they will be garbage-collected
```

<a id="sym-1440392"></a>

## UDynamicMeshProcessorBlueprint::ProcessDynamicMesh

Source/Runtime/GeometryFramework/Public/DynamicMeshProcessor.h, строка 25 · prototype

```
UE_API void UDynamicMeshProcessorBlueprint::ProcessDynamicMesh(UDynamicMesh * TargetMesh,bool & bFailed)
```

Явное объявление · строки 25–25

```
25 Объявляет событие UDynamicMeshProcessorBlueprint::ProcessDynamicMesh для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1440393"></a>

## FGeometryFrameworkModule::StartupModule

Source/Runtime/GeometryFramework/Public/GeometryFrameworkModule.h, строка 13 · prototype

```
void FGeometryFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440049)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1440394"></a>

## FGeometryFrameworkModule::ShutdownModule

Source/Runtime/GeometryFramework/Public/GeometryFrameworkModule.h, строка 14 · prototype

```
void FGeometryFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440051)

<a id="sym-1440395"></a>

## FGeometryFrameworkModule::OnPostEngineInit

Source/Runtime/GeometryFramework/Public/GeometryFrameworkModule.h, строка 18 · prototype

```
void FGeometryFrameworkModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440050)

Комментарий исходника

```
registered in StartupModule() with FCoreDelegates::OnPostEngineInit and called once
```

<a id="sym-1440396"></a>

## UDynamicMeshGenerator::Generate

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 27 · function

```
void UDynamicMeshGenerator::Generate(FDynamicMesh3 & MeshInOut)
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1440397"></a>

## FDynamicMeshChangeInfo::GetChange

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 83 · function

```
const FMeshRegionChangeBase * FDynamicMeshChangeInfo::GetChange() const
```

AST · строки 83–99

```
85 Если (MeshChange)
87   Вызывает ensure(!ReplaceChange && !VertexChange)
88   Возвращает MeshChange
90 Иначе
90   Если (ReplaceChange)
92     Вызывает ensure(!VertexChange)
93     Возвращает ReplaceChange
95   Иначе
97     Возвращает VertexChange
```

<a id="sym-1440398"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 110 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDynamicMeshChanged,UDynamicMesh *,FDynamicMeshChangeInfo)
```

Явное объявление · строки 110–110

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDynamicMeshChanged,UDynamicMesh *,FDynamicMeshChangeInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1440399"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 111 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnDynamicMeshModifiedBP,UDynamicMesh *,Mesh)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDynamicMeshModifiedBP,UDynamicMesh *,Mesh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1440400"></a>

## UDynamicMesh::Reset

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 132 · prototype

```
UDynamicMesh * UDynamicMesh::Reset()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440055)

Комментарий исходника

```
Clear the internal mesh to an empty mesh.
This *does not* allocate a new mesh, so any existing mesh pointers/refs are still valid
```

<a id="sym-1440401"></a>

## UDynamicMesh::ResetToCube

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 139 · prototype

```
UDynamicMesh * UDynamicMesh::ResetToCube()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440057)

Комментарий исходника

```
Clear the internal mesh to a 100x100x100 cube with base at the origin.
This this instead of Reset() if an initially-empty mesh is undesirable (eg for a Component)
```

<a id="sym-1440402"></a>

## UDynamicMesh::InitializeMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 148 · prototype

```
void UDynamicMesh::InitializeMesh()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440059)

Комментарий исходника

```
Reset the internal mesh data and then optionally run the MeshGenerator
```

<a id="sym-1440403"></a>

## UDynamicMesh::IsEmpty

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 154 · prototype

```
bool UDynamicMesh::IsEmpty() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440060)

Комментарий исходника

```
@return true if the mesh has no triangles
```

<a id="sym-1440404"></a>

## UDynamicMesh::GetTriangleCount

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 160 · prototype

```
int32 UDynamicMesh::GetTriangleCount() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440061)

Комментарий исходника

```
@return number of triangles in the mesh
```

<a id="sym-1440405"></a>

## UDynamicMesh::GetMeshRef

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 167 · function

```
const UE::Geometry::FDynamicMesh3 & UDynamicMesh::GetMeshRef() const
```

Границы Ctags · строки 167–167

```
167 Возвращает *Mesh
```

<a id="sym-1440406"></a>

## UDynamicMesh::GetMeshPtr

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 172 · function

```
const UE::Geometry::FDynamicMesh3 * UDynamicMesh::GetMeshPtr() const
```

Возвращает результат Mesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает Mesh.Get()
```

<a id="sym-1440407"></a>

## UDynamicMesh::GetMeshRef

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 178 · function

```
UE::Geometry::FDynamicMesh3 & UDynamicMesh::GetMeshRef()
```

Границы Ctags · строки 178–178

```
178 Возвращает *Mesh
```

<a id="sym-1440408"></a>

## UDynamicMesh::GetMeshPtr

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 183 · function

```
UE::Geometry::FDynamicMesh3 * UDynamicMesh::GetMeshPtr()
```

Возвращает результат Mesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает Mesh.Get()
```

<a id="sym-1440409"></a>

## UDynamicMesh::SetMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 187 · prototype

```
void UDynamicMesh::SetMesh(const UE::Geometry::FDynamicMesh3 & MoveMesh)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440062)

Комментарий исходника

```
Replace the internal mesh with a copy of MoveMesh
```

<a id="sym-1440410"></a>

## UDynamicMesh::SetMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 190 · prototype

```
void UDynamicMesh::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440064)

Комментарий исходника

```
Replace the internal mesh with the data in MoveMesh
```

<a id="sym-1440411"></a>

## UDynamicMesh::ProcessMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 195 · prototype

```
void UDynamicMesh::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440066)

Комментарий исходника

```
Apply ProcessFunc to the internal Mesh
```

<a id="sym-1440412"></a>

## UDynamicMesh::EditMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 201 · prototype

```
void UDynamicMesh::EditMesh(TFunctionRef<void (UE::Geometry::FDynamicMesh3 &)> EditFunc,EDynamicMeshChangeType ChangeType=EDynamicMeshChangeType::GeneralEdit,EDynamicMeshAttributeChangeFlags ChangeFlags=EDynamicMeshAttributeChangeFlags::Unknown,bool bDeferChangeEvents=false)
```

Комментарий исходника

```
Apply EditFunc to the internal mesh.
This will broadcast PreMeshChangedEvent, then call EditFunc(), then broadcast MeshChangedEvent and MeshModifiedBPEvent
```

<a id="sym-1440413"></a>

## UDynamicMesh::ExtractMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 209 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMesh3> UDynamicMesh::ExtractMesh()
```

Комментарий исходника

```
Take ownership of the internal Mesh, and have it replaced with a new mesh
```

<a id="sym-1440414"></a>

## UDynamicMesh::ApplyChange

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 218 · prototype

```
void UDynamicMesh::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440074)

Комментарий исходника

```
IMeshVertexCommandChangeTarget implementation, allows a FVertexChange to be applied to the mesh
```

<a id="sym-1440415"></a>

## UDynamicMesh::ApplyChange

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 221 · prototype

```
void UDynamicMesh::ApplyChange(const FMeshChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440076)

Комментарий исходника

```
IMeshCommandChangeTarget implementation, allows a FMeshChange to be applied to the mesh
```

<a id="sym-1440416"></a>

## UDynamicMesh::ApplyChange

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 224 · prototype

```
void UDynamicMesh::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440078)

Комментарий исходника

```
IMeshReplacementCommandChangeTarget implementation, allows a FMeshReplacementChange to be applied to the mesh
```

<a id="sym-1440417"></a>

## UDynamicMesh::OnPreMeshChanged

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 238 · function

```
FOnDynamicMeshChanged & UDynamicMesh::OnPreMeshChanged()
```

Границы Ctags · строки 238–238

```
238 Возвращает PreMeshChangedEvent
```

<a id="sym-1440418"></a>

## UDynamicMesh::OnMeshChanged

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 240 · function

```
FOnDynamicMeshChanged & UDynamicMesh::OnMeshChanged()
```

Границы Ctags · строки 240–240

```
240 Возвращает MeshChangedEvent
```

<a id="sym-1440419"></a>

## UDynamicMesh::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 259 · prototype

```
UDynamicMesh::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMeshRealtimeUpdate,UDynamicMesh *)
```

Явное объявление · строки 259–259

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMeshRealtimeUpdate,UDynamicMesh *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1440420"></a>

## UDynamicMesh::OnMeshRealtimeUpdate

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 264 · function

```
FOnMeshRealtimeUpdate & UDynamicMesh::OnMeshRealtimeUpdate()
```

Границы Ctags · строки 264–264

```
264 Возвращает MeshRealtimeUpdateEvent
```

<a id="sym-1440421"></a>

## UDynamicMesh::PostRealtimeUpdate

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 269 · prototype

```
void UDynamicMesh::PostRealtimeUpdate()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440073)

Комментарий исходника

```
Broadcasts FOnMeshRealtimeUpdate
```

<a id="sym-1440422"></a>

## UDynamicMesh::InitializeNewMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 286 · prototype

```
void UDynamicMesh::InitializeNewMesh()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440054)

Комментарий исходника

```
Allocate a new Mesh (ie pointer will change) and then call InitializeMesh()
```

<a id="sym-1440423"></a>

## UDynamicMesh::EditMeshInternal

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 291 · prototype

```
void UDynamicMesh::EditMeshInternal(TFunctionRef<void (UE::Geometry::FDynamicMesh3 &)> EditFunc,const FDynamicMeshChangeInfo & ChangeInfo,bool bDeferChangeEvents=false)
```

Комментарий исходника

```
Internal function that edits the Mesh, but broadcasts PreMeshChangedEvent and MeshChangedEvent, and then MeshModifiedBPEvent
```

<a id="sym-1440424"></a>

## UDynamicMesh::Serialize

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 296 · prototype

```
void UDynamicMesh::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440080)

Комментарий исходника

```
serialize Mesh to an Archive
```

<a id="sym-1440425"></a>

## UDynamicMesh::ExportCustomProperties

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 299 · prototype

```
void UDynamicMesh::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440086)

Комментарий исходника

```
serialize Mesh to/from T3D
```

<a id="sym-1440426"></a>

## UDynamicMesh::ImportCustomProperties

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 300 · prototype

```
void UDynamicMesh::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440087)

<a id="sym-1440427"></a>

## UDynamicMesh::SetMeshGenerator

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 332 · prototype

```
void UDynamicMesh::SetMeshGenerator(TObjectPtr<UDynamicMeshGenerator> NewGenerator)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440070)

Комментарий исходника

```
Set the active mesh generator. Clears if nullptr
```

<a id="sym-1440428"></a>

## UDynamicMesh::ClearMeshGenerator

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 337 · prototype

```
void UDynamicMesh::ClearMeshGenerator()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440071)

Комментарий исходника

```
Set the active mesh generator. Clears if nullptr
```

<a id="sym-1440429"></a>

## UDynamicMesh::Regenerate

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 342 · prototype

```
void UDynamicMesh::Regenerate()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440072)

Комментарий исходника

```
Reset() the mesh, which will re-run the active MeshGenerator, if bEnableMeshGenerator
```

<a id="sym-1440430"></a>

## UDynamicMeshPool::RequestMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 393 · prototype

```
UDynamicMesh * UDynamicMeshPool::RequestMesh()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440088)

Комментарий исходника

```
@return an available UDynamicMesh from the pool (possibly allocating a new mesh)
```

<a id="sym-1440431"></a>

## UDynamicMeshPool::ReturnMesh

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 397 · prototype

```
void UDynamicMeshPool::ReturnMesh(UDynamicMesh * Mesh)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440090)

Комментарий исходника

```
Release a UDynamicMesh returned by RequestMesh() back to the pool
```

<a id="sym-1440432"></a>

## UDynamicMeshPool::ReturnAllMeshes

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 401 · prototype

```
void UDynamicMeshPool::ReturnAllMeshes()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440091)

Комментарий исходника

```
Release all GeneratedMeshes back to the pool
```

<a id="sym-1440433"></a>

## UDynamicMeshPool::FreeAllMeshes

Source/Runtime/GeometryFramework/Public/UDynamicMesh.h, строка 405 · prototype

```
void UDynamicMeshPool::FreeAllMeshes()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440093)

Комментарий исходника

```
Release all GeneratedMeshes back to the pool and allow them to be garbage collected
```

<a id="sym-1440434"></a>

## FHardwareSurveyModule::StartupModule

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 24 · function

```
void FHardwareSurveyModule::StartupModule()
```

AST · строки 24–28

```
26 Записывает в Analytics значение nullptr
27 Записывает в bPendingHardwareSurveyResults значение false
```

<a id="sym-1440435"></a>

## FHardwareSurveyModule::ShutdownModule

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 30 · function

```
void FHardwareSurveyModule::ShutdownModule()
```

AST · строки 30–37

```
32 Если (bPendingHardwareSurveyResults)
34   Вызывает FTSTicker::RemoveTicker(TickerHandle)
35   Записывает в bPendingHardwareSurveyResults значение false
```

<a id="sym-1440436"></a>

## FHardwareSurveyModule::StartHardwareSurvey

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 43 · function

```
void FHardwareSurveyModule::StartHardwareSurvey(IAnalyticsProvider & AnalyticsProvider)
```

AST · строки 43–58

```
46 Если (bPendingHardwareSurveyResults)
48   Завершает вызов без значения
51 Записывает в Analytics значение &AnalyticsProvider
53 Если (IsHardwareSurveyRequired())
55   Записывает в bPendingHardwareSurveyResults значение true
56   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FHardwareSurveyModule::TickHardwareSurvey))
```

<a id="sym-1440437"></a>

## FHardwareSurveyModule::TickHardwareSurvey

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 63 · function

```
bool FHardwareSurveyModule::TickHardwareSurvey(float Delta)
```

AST · строки 63–83

```
65 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HardwareSurveyModule_TickHardwareSurvey)
67 Объявляет — bool bContinueTick = true;
68 Если (bPendingHardwareSurveyResults)
70   Объявляет — FHardwareSurveyResults HardwareSurveyResults;
71   Если (FPlatformSurvey::GetSurveyResults(HardwareSurveyResults))
73     Вызывает OnHardwareSurveyComplete(HardwareSurveyResults)
74     Записывает в bPendingHardwareSurveyResults значение false
75     Записывает в bContinueTick значение false
78 Иначе
80   Записывает в bContinueTick значение false
82 Возвращает bContinueTick
```

<a id="sym-1440438"></a>

## FHardwareSurveyModule::IsHardwareSurveyRequired

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 85 · function

```
bool FHardwareSurveyModule::IsHardwareSurveyRequired()
```

AST · строки 85–121

```
88 Если (Analytics == nullptr || IsRunningDedicatedServer() || GIsBuildMachine)
90   Возвращает false
93 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_ANDROID || PLATFORM_DESKTOP
94   Объявляет — bool bSurveyDone = false;
95   Объявляет — bool bSurveyExpired = false;
98   Объявляет — FString LastRecordedTimeString;
99   Если (FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("Unreal Engine/Hardware Survey"), TEXT("HardwareSurveyDateTime"), LastRecordedTimeString))
102     Объявляет — FDateTime LastRecordedTime;
103     Если (FDateTime::Parse(LastRecordedTimeString, LastRecordedTime))
105       Записывает в bSurveyDone значение true
108       Объявляет — FTimespan Diff = FDateTime::UtcNow() - LastRecordedTime;
110       Если (Diff.GetTotalDays() > 30)
112         Записывает в bSurveyExpired значение true
117   Возвращает !bSurveyDone || bSurveyExpired
118   Ветка препроцессора — #else
119     Возвращает false
```

<a id="sym-1440439"></a>

## FHardwareSurveyModule::HardwareSurveyBucketRAM

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 123 · function

```
FString FHardwareSurveyModule::HardwareSurveyBucketRAM(uint32 MemoryMB)
```

AST · строки 123–142

```
125 Объявляет — const float GBToMB = 1024.0f;
126 Объявляет — FString BucketedRAM;
128 Если (MemoryMB < 2.0f * GBToMB)
128   Записывает в BucketedRAM значение TEXT("<2GB")
129 Иначе
129   Если (MemoryMB < 4.0f * GBToMB)
129     Записывает в BucketedRAM значение TEXT("2GB-4GB")
130   Иначе
130     Если (MemoryMB < 6.0f * GBToMB)
130       Записывает в BucketedRAM значение TEXT("4GB-6GB")
131     Иначе
131       Если (MemoryMB < 8.0f * GBToMB)
131         Записывает в BucketedRAM значение TEXT("6GB-8GB")
132       Иначе
132         Если (MemoryMB < 12.0f * GBToMB)
132           Записывает в BucketedRAM значение TEXT("8GB-12GB")
133         Иначе
133           Если (MemoryMB < 16.0f * GBToMB)
133             Записывает в BucketedRAM значение TEXT("12GB-16GB")
134           Иначе
134             Если (MemoryMB < 20.0f * GBToMB)
134               Записывает в BucketedRAM значение TEXT("16GB-20GB")
135             Иначе
135               Если (MemoryMB < 24.0f * GBToMB)
135                 Записывает в BucketedRAM значение TEXT("20GB-24GB")
136               Иначе
136                 Если (MemoryMB < 28.0f * GBToMB)
136                   Записывает в BucketedRAM значение TEXT("24GB-28GB")
137                 Иначе
137                   Если (MemoryMB < 32.0f * GBToMB)
137                     Записывает в BucketedRAM значение TEXT("28GB-32GB")
138                   Иначе
138                     Если (MemoryMB < 36.0f * GBToMB)
138                       Записывает в BucketedRAM значение TEXT("32GB-36GB")
139                     Иначе
139                       Записывает в BucketedRAM значение TEXT(">36GB")
141 Возвращает MoveTemp(BucketedRAM)
```

<a id="sym-1440440"></a>

## FHardwareSurveyModule::HardwareSurveyBucketVRAM

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 144 · function

```
FString FHardwareSurveyModule::HardwareSurveyBucketVRAM(uint32 VidMemoryMB)
```

AST · строки 144–162

```
146 Объявляет — const float GBToMB = 1024.0f;
147 Объявляет — FString BucketedVRAM;
149 Если (VidMemoryMB < 0.25f * GBToMB)
149   Записывает в BucketedVRAM значение TEXT("<256MB")
150 Иначе
150   Если (VidMemoryMB < 0.5f * GBToMB)
150     Записывает в BucketedVRAM значение TEXT("256MB-512MB")
151   Иначе
151     Если (VidMemoryMB < 1.0f * GBToMB)
151       Записывает в BucketedVRAM значение TEXT("512MB-1GB")
152     Иначе
152       Если (VidMemoryMB < 1.5f * GBToMB)
152         Записывает в BucketedVRAM значение TEXT("1GB-1.5GB")
153       Иначе
153         Если (VidMemoryMB < 2.0f * GBToMB)
153           Записывает в BucketedVRAM значение TEXT("1.5GB-2GB")
154         Иначе
154           Если (VidMemoryMB < 2.5f * GBToMB)
154             Записывает в BucketedVRAM значение TEXT("2GB-2.5GB")
155           Иначе
155             Если (VidMemoryMB < 3.0f * GBToMB)
155               Записывает в BucketedVRAM значение TEXT("2.5GB-3GB")
156             Иначе
156               Если (VidMemoryMB < 4.0f * GBToMB)
156                 Записывает в BucketedVRAM значение TEXT("3GB-4GB")
157               Иначе
157                 Если (VidMemoryMB < 6.0f * GBToMB)
157                   Записывает в BucketedVRAM значение TEXT("4GB-6GB")
158                 Иначе
158                   Если (VidMemoryMB < 8.0f * GBToMB)
158                     Записывает в BucketedVRAM значение TEXT("6GB-8GB")
159                   Иначе
159                     Записывает в BucketedVRAM значение TEXT(">8GB")
161 Возвращает MoveTemp(BucketedVRAM)
```

<a id="sym-1440441"></a>

## FHardwareSurveyModule::HardwareSurveyBucketResolution

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 164 · function

```
FString FHardwareSurveyModule::HardwareSurveyBucketResolution(uint32 DisplayWidth,uint32 DisplayHeight)
```

AST · строки 164–215

```
166 Объявляет — FString BucketedRes;
167 Объявляет — float AspectRatio = (float)DisplayWidth / DisplayHeight;
169 Если (AspectRatio < 1.5f)
172   Если (DisplayWidth < 1150)
174     Записывает в BucketedRes значение TEXT("1024x768")
176   Иначе
176     Если (DisplayHeight < 912)
178       Записывает в BucketedRes значение TEXT("1280x800")
180     Иначе
182       Записывает в BucketedRes значение TEXT("1280x1024")
185 Иначе
188   Если (DisplayWidth < 1400)
190     Записывает в BucketedRes значение TEXT("1366x768")
192   Иначе
192     Если (DisplayWidth < 1520)
194       Записывает в BucketedRes значение TEXT("1440x900")
196     Иначе
196       Если (DisplayWidth < 1640)
198         Записывает в BucketedRes значение TEXT("1600x900")
200       Иначе
200         Если (DisplayWidth < 1800)
202           Записывает в BucketedRes значение TEXT("1680x1050")
204         Иначе
204           Если (DisplayHeight < 1140)
206             Записывает в BucketedRes значение TEXT("1920x1080")
208           Иначе
210             Записывает в BucketedRes значение TEXT("1920x1200")
214 Возвращает MoveTemp(BucketedRes)
```

<a id="sym-1440442"></a>

## FHardwareSurveyModule::HardwareSurveyGetResolutionClass

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 217 · function

```
FString FHardwareSurveyModule::HardwareSurveyGetResolutionClass(uint32 LargestDisplayHeight)
```

AST · строки 217–231

```
219 Объявляет — FString ResolutionClass = "720";
221 Если (LargestDisplayHeight < 700)
223   Записывает в ResolutionClass значение TEXT("<720")
225 Иначе
225   Если (LargestDisplayHeight > 1024)
227     Записывает в ResolutionClass значение TEXT("1080+")
230 Возвращает MoveTemp(ResolutionClass)
```

<a id="sym-1440443"></a>

## FHardwareSurveyModule::OnHardwareSurveyComplete

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 233 · function

```
void FHardwareSurveyModule::OnHardwareSurveyComplete(const FHardwareSurveyResults & SurveyResults)
```

AST · строки 233–371

```
235 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_ANDROID || PLATFORM_DESKTOP
236   Если (Analytics != nullptr)
239     Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("Unreal Engine/Hardware Survey"), TEXT("HardwareSurveyDateTime"), FDateTime::UtcNow().ToString())
241     Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_ANDROID
243       Объявляет — TArray<FAnalyticsEventAttribute> HardwareStatsAttribs;
245       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("Model"), SurveyResults.Platform))
246       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.Version"), SurveyResults.OSVersion))
247       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.Bits"), FString::Printf(TEXT("%d-bit"), SurveyResults.OSBits)))
248       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.Language"), SurveyResults.OSLanguage))
249       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("RenderingAPI"), SurveyResults.RenderingAPI))
250       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.Count"), FString::Printf(TEXT("%d"), SurveyResults.CPUCount)))
251       Объявляет — FString DisplayResolution = FString::Printf(TEXT("%dx%d"), SurveyResults.Displays[0].CurrentModeWidth, SurveyResults.Displays[0].CurrentModeHeight);
252       Объявляет — FString ViewResolution = FString::Printf(TEXT("%dx%d"), SurveyResults.Displays[0].CurrentModeWidth, SurveyResults.Displays[0].CurrentModeHeight);
253       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("DisplayResolution"), DisplayResolution))
254       Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("ViewResolution"), ViewResolution))
256       Ветка препроцессора — #if PLATFORM_ANDROID
257         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPUModel"), SurveyResults.RHIAdapter.AdapterName))
260       Вызывает Analytics->RecordEvent(*FString::Printf(TEXT("%hsHardwareStats"), FPlatformProperties::IniPlatformName()), HardwareStatsAttribs)
262       Ветка препроцессора — #elif PLATFORM_DESKTOP
264         Объявляет — TArray<FAnalyticsEventAttribute> HardwareWEIAttribs;
265         Вызывает HardwareWEIAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.WEI"), FString::Printf(TEXT("%.1f"), SurveyResults.CPUPerformanceIndex)))
266         Вызывает HardwareWEIAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.WEI"), FString::Printf(TEXT("%.1f"), SurveyResults.GPUPerformanceIndex)))
267         Вызывает HardwareWEIAttribs.Add(FAnalyticsEventAttribute(TEXT("Memory.WEI"), FString::Printf(TEXT("%.1f"), SurveyResults.RAMPerformanceIndex)))
269         Вызывает Analytics->RecordEvent(TEXT("Hardware.WEI.1"), HardwareWEIAttribs)
271         Объявляет — FString MainGPUName("Unknown");
272         Объявляет — float MainGPUVRAMMB = 0.0f;
273         Объявляет — FString MainGPUDriverVer("UnknownVersion");
274         Если (SurveyResults.DisplayCount > 0)
276           Записывает в MainGPUName значение SurveyResults.RHIAdapter.AdapterName
277           Объявляет — FString strAdapterDedicatedMemoryMB(SurveyResults.RHIAdapter.AdapterDedicatedMemoryMB);
278           Записывает в MainGPUVRAMMB значение FCString::Atof(*strAdapterDedicatedMemoryMB)
279           Записывает в MainGPUDriverVer значение SurveyResults.RHIAdapter.AdapterUserDriverVersion
282         Объявляет — uint32 LargestDisplayHeight = 0;
283         Объявляет — FString DisplaySize[3];
284         Если (SurveyResults.DisplayCount > 0)
286           Записывает в DisplaySize[0] значение HardwareSurveyBucketResolution(SurveyResults.Displays[0].CurrentModeWidth, SurveyResults.Displays[0].CurrentModeHeight)
287           Записывает в LargestDisplayHeight значение FMath::Max(LargestDisplayHeight, SurveyResults.Displays[0].CurrentModeHeight)
289         Если (SurveyResults.DisplayCount > 1)
291           Записывает в DisplaySize[1] значение HardwareSurveyBucketResolution(SurveyResults.Displays[1].CurrentModeWidth, SurveyResults.Displays[1].CurrentModeHeight)
292           Записывает в LargestDisplayHeight значение FMath::Max(LargestDisplayHeight, SurveyResults.Displays[1].CurrentModeHeight)
294         Если (SurveyResults.DisplayCount > 2)
296           Записывает в DisplaySize[2] значение HardwareSurveyBucketResolution(SurveyResults.Displays[2].CurrentModeWidth, SurveyResults.Displays[2].CurrentModeHeight)
297           Записывает в LargestDisplayHeight значение FMath::Max(LargestDisplayHeight, SurveyResults.Displays[2].CurrentModeHeight)
301         Объявляет — FString ResolutionClass;
302         Если (LargestDisplayHeight < 700)
304           Записывает в ResolutionClass значение TEXT("<720")
306         Иначе
306           Если (LargestDisplayHeight < 1024)
308             Записывает в ResolutionClass значение TEXT("720")
310           Иначе
312             Записывает в ResolutionClass значение TEXT("1080+")
316         Объявляет — FString BucketedRAM = HardwareSurveyBucketRAM(SurveyResults.MemoryMB);
319         Объявляет — FString BucketedVRAM = HardwareSurveyBucketVRAM(MainGPUVRAMMB);
321         Объявляет — TArray<FAnalyticsEventAttribute> HardwareStatsAttribs;
322         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("Platform"), SurveyResults.Platform))
323         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.WEI"), FString::Printf(TEXT("%.1f"), SurveyResults.CPUPerformanceIndex)))
324         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.Brand"), SurveyResults.CPUBrand))
325         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.Speed"), FString::Printf(TEXT("%.1fGHz"), SurveyResults.CPUClockGHz)))
326         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.Count"), FString::Printf(TEXT("%d"), SurveyResults.CPUCount)))
327         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.Name"), SurveyResults.CPUNameString))
328         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("CPU.Info"), FString::Printf(TEXT("0x%08x"), SurveyResults.CPUInfo)))
329         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.WEI"), FString::Printf(TEXT("%.1f"), SurveyResults.GPUPerformanceIndex)))
330         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.Name"), MainGPUName))
331         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.VRAM"), BucketedVRAM))
332         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.DriverVersion"), MainGPUDriverVer))
333         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.RHIAdapterName"), SurveyResults.RHIAdapter.AdapterName))
334         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.RHIAdapterInternalDriverVersion"), SurveyResults.RHIAdapter.AdapterInternalDriverVersion))
335         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.RHIAdapterUserDriverVersion"), SurveyResults.RHIAdapter.AdapterUserDriverVersion))
336         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("GPU.RHIAdapterDriverDate"), SurveyResults.RHIAdapter.AdapterDriverDate))
337         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("RAM"), BucketedRAM))
338         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("RAM.WEI"), FString::Printf(TEXT("%.1f"), SurveyResults.RAMPerformanceIndex)))
339         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("NumberOfMonitors"), FString::Printf(TEXT("%d"), SurveyResults.DisplayCount)))
340         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("MonitorResolution.0"), DisplaySize[0]))
341         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("MonitorResolution.1"), DisplaySize[1]))
342         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("MonitorResolution.2"), DisplaySize[2]))
343         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("ResolutionClass"), ResolutionClass))
344         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.Version"), SurveyResults.OSVersion))
345         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.SubVersion"), SurveyResults.OSSubVersion))
346         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.Bits"), FString::Printf(TEXT("%d-bit"), SurveyResults.OSBits)))
347         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("OS.Language"), SurveyResults.OSLanguage))
348         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("IsLaptop"), SurveyResults.bIsLaptopComputer ? TEXT("true") : TEXT("false")))
349         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("IsRemoteSession"), SurveyResults.bIsRemoteSession ? TEXT("true") : TEXT("false")))
350         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.CPU0"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.CPUStats[0].ComputePerfIndex())))
351         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.CPU1"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.CPUStats[1].ComputePerfIndex())))
352         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.GPU0"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.GPUStats[0].ComputePerfIndex())))
353         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.GPU1"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.GPUStats[1].ComputePerfIndex())))
354         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.GPU2"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.GPUStats[2].ComputePerfIndex())))
355         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.GPU3"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.GPUStats[3].ComputePerfIndex())))
356         Вызывает HardwareStatsAttribs.Add(FAnalyticsEventAttribute(TEXT("SynthIdx.GPU4"), FString::Printf(TEXT("%.1f"), SurveyResults.SynthBenchmark.GPUStats[4].ComputePerfIndex())))
358         Вызывает Analytics->RecordEvent(TEXT("HardwareStats.1"), HardwareStatsAttribs)
360         Объявляет — TArray<FAnalyticsEventAttribute> HardwareStatErrorsAttribs;
361         Вызывает HardwareStatErrorsAttribs.Add(FAnalyticsEventAttribute(TEXT("ErrorCount"), FString::Printf(TEXT("%d"), SurveyResults.ErrorCount)))
362         Вызывает HardwareStatErrorsAttribs.Add(FAnalyticsEventAttribute(TEXT("LastError"), SurveyResults.LastSurveyError))
363         Вызывает HardwareStatErrorsAttribs.Add(FAnalyticsEventAttribute(TEXT("LastError.Detail"), SurveyResults.LastSurveyErrorDetail))
364         Вызывает HardwareStatErrorsAttribs.Add(FAnalyticsEventAttribute(TEXT("LastError.WEI"), SurveyResults.LastPerformanceIndexError))
365         Вызывает HardwareStatErrorsAttribs.Add(FAnalyticsEventAttribute(TEXT("LastError.WEI.Detail"), SurveyResults.LastPerformanceIndexErrorDetail))
367         Вызывает Analytics->RecordEvent(TEXT("HardwareStatErrors.1"), HardwareStatErrorsAttribs)
```

<a id="sym-1440444"></a>

## IMPLEMENT_MODULE

Source/Runtime/HardwareSurvey/Private/HardwareSurveyModule.cpp, строка 385 · prototype

```
IMPLEMENT_MODULE(FHardwareSurveyModule,HardwareSurvey)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1440445"></a>

## IHardwareSurveyModule::Get

Source/Runtime/HardwareSurvey/Public/IHardwareSurveyModule.h, строка 24 · function

```
IHardwareSurveyModule & IHardwareSurveyModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IHardwareSurveyModule>("HardwareSurvey")
```

<a id="sym-1440446"></a>

## IHardwareSurveyModule::IsAvailable

Source/Runtime/HardwareSurvey/Public/IHardwareSurveyModule.h, строка 34 · function

```
bool IHardwareSurveyModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("HardwareSurvey")
```

<a id="sym-1440447"></a>

## IHardwareSurveyModule::StartHardwareSurvey

Source/Runtime/HardwareSurvey/Public/IHardwareSurveyModule.h, строка 44 · prototype

```
void IHardwareSurveyModule::StartHardwareSurvey(IAnalyticsProvider & AnalyticsProvider)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440448"></a>

## IHardwareSurveyModule::~IHardwareSurveyModule

Source/Runtime/HardwareSurvey/Public/IHardwareSurveyModule.h, строка 50 · function

```
IHardwareSurveyModule::~IHardwareSurveyModule()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1440449"></a>

## FHeadMountedDisplayModule::CreateTrackingSystem

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayModule.cpp, строка 20 · function

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FHeadMountedDisplayModule::CreateTrackingSystem()
```

AST · строки 20–24

```
22 Объявляет — TSharedPtr<IXRTrackingSystem, ESPMode::ThreadSafe> DummyVal = nullptr;
23 Возвращает DummyVal
```

<a id="sym-1440450"></a>

## FHeadMountedDisplayModule::GetModuleKeyName

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayModule.cpp, строка 26 · function

```
FString FHeadMountedDisplayModule::GetModuleKeyName() const
```

Возвращает результат FString с аргументами "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FString("Default")
```

<a id="sym-1440451"></a>

## IMPLEMENT_MODULE

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FHeadMountedDisplayModule,HeadMountedDisplay)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1440452"></a>

## IHeadMountedDisplay::IHeadMountedDisplay

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayModule.cpp, строка 34 · function

```
IHeadMountedDisplay::IHeadMountedDisplay()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1440453"></a>

## IHeadMountedDisplay::DoesAppUseVRFocus

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayModule.cpp, строка 38 · function

```
bool IHeadMountedDisplay::DoesAppUseVRFocus() const
```

Возвращает результат FApp::UseVRFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FApp::UseVRFocus()
```

<a id="sym-1440454"></a>

## IHeadMountedDisplay::DoesAppHaveVRFocus

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayModule.cpp, строка 43 · function

```
bool IHeadMountedDisplay::DoesAppHaveVRFocus() const
```

Возвращает результат FApp::HasVRFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FApp::HasVRFocus()
```

<a id="sym-1440455"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayTypes.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogHMD)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1440456"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayTypes.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogLoadingSplash)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1440457"></a>

## FHMDViewMesh::FHMDViewMesh

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayTypes.cpp, строка 12 · function

```
FHMDViewMesh::FHMDViewMesh()
```

AST · строки 12–16

```
12 Инициализирует — : NumVertices(0), NumIndices(0), NumTriangles(0)
16 Пустое тело функции.
```

<a id="sym-1440458"></a>

## FHMDViewMesh::~FHMDViewMesh

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayTypes.cpp, строка 18 · function

```
FHMDViewMesh::~FHMDViewMesh()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1440459"></a>

## FHMDViewMesh::BuildMesh

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayTypes.cpp, строка 22 · function

```
void FHMDViewMesh::BuildMesh(const FVector2D Positions[],uint32 VertexCount,EHMDMeshType MeshType)
```

AST · строки 22–80

```
24 Вызывает check(VertexCount > 2 && VertexCount % 3 == 0)
25 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
27 Записывает в NumVertices значение VertexCount
28 Записывает в NumTriangles значение NumVertices / 3
29 Записывает в NumIndices значение NumVertices
31 Объявляет — const FRHIBufferCreateDesc VertexCreateDesc = FRHIBufferCreateDesc::CreateVertex<FFilterVertex>(TEXT("FHMDViewMesh"), NumVertices) .AddUsage(EBufferUsageFlags::Static) .SetInitActionInitializer() .DetermineInitialState();
37 Объявляет — const FRHIBufferCreateDesc IndexCreateDesc = FRHIBufferCreateDesc::CreateIndex<uint16>(TEXT("FHMDViewMesh"), NumIndices) .AddUsage(EBufferUsageFlags::Static) .SetInitActionInitializer() .DetermineInitialState();
43 Объявляет — TRHIBufferInitializer<FFilterVertex> pVertices = RHICmdList.CreateBufferInitializer(VertexCreateDesc);
44 Объявляет — TRHIBufferInitializer<uint16> pIndices = RHICmdList.CreateBufferInitializer(IndexCreateDesc);
46 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
48   Объявляет — const FVector2D& Position = Positions[VertexIndex];
49   Объявляет — FFilterVertex& Vertex = pVertices[VertexIndex];
51   Если (MeshType == MT_HiddenArea)
54     Записывает в Vertex.Position.X значение ((float)Position.X * 2.0f) - 1.0f
55     Записывает в Vertex.Position.Y значение ((float)Position.Y * 2.0f) - 1.0f
56     Записывает в Vertex.Position.Z значение 1.0f
57     Записывает в Vertex.Position.W значение 1.0f
60     Записывает в Vertex.UV.X значение 0.0f
61     Записывает в Vertex.UV.Y значение 0.0f
63   Иначе
66     Записывает в Vertex.Position.X значение (float)Position.X
67     Записывает в Vertex.Position.Y значение 1.0f - (float)Position.Y
68     Записывает в Vertex.Position.Z значение 0.0f
69     Записывает в Vertex.Position.W значение 1.0f
71     Записывает в Vertex.UV.X значение (float)Position.X
72     Записывает в Vertex.UV.Y значение 1.0f - (float)Position.Y
75   Записывает в pIndices[VertexIndex] значение static_cast<uint16>(VertexIndex)
78 Записывает в VertexBufferRHI значение pVertices.Finalize()
79 Записывает в IndexBufferRHI значение pIndices.Finalize()
```

<a id="sym-1440460"></a>

## IHeadMountedDisplayVulkanExtensions::ShouldDisableVulkanVSync

Source/Runtime/HeadMountedDisplay/Private/HeadMountedDisplayVulkanExtensions.cpp, строка 8 · function

```
bool IHeadMountedDisplayVulkanExtensions::ShouldDisableVulkanVSync() const
```

Возвращает результат IStereoRendering::IsStartInVR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает IStereoRendering::IsStartInVR()
```

<a id="sym-1440461"></a>

## FXRDeviceId::FXRDeviceId

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 10 · function

```
FXRDeviceId::FXRDeviceId()
```

AST · строки 10–13

```
11 Инициализирует — : SystemName(NAME_None) , DeviceId(INDEX_NONE)
13 Пустое тело функции.
```

<a id="sym-1440462"></a>

## FXRDeviceId::FXRDeviceId

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 15 · function

```
FXRDeviceId::FXRDeviceId(IIdentifiableXRDevice * InDeviceId)
```

AST · строки 15–18

```
16 Инициализирует — : SystemName(InDeviceId->GetSystemName()) , DeviceId(InDeviceId->GetSystemDeviceId())
18 Пустое тело функции.
```

<a id="sym-1440463"></a>

## FXRDeviceId::FXRDeviceId

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 20 · function

```
FXRDeviceId::FXRDeviceId(IXRSystemIdentifier * OwningSystem,const int32 InDeviceId)
```

AST · строки 20–23

```
21 Инициализирует — : SystemName(OwningSystem->GetSystemName()) , DeviceId(InDeviceId)
23 Пустое тело функции.
```

<a id="sym-1440464"></a>

## FXRDeviceId::IsOwnedBy

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 25 · function

```
bool FXRDeviceId::IsOwnedBy(IXRSystemIdentifier * XRSystem) const
```

AST · строки 25–28

```
27 Возвращает XRSystem && XRSystem->GetSystemName() == SystemName
```

<a id="sym-1440465"></a>

## FXRDeviceId::Clear

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 30 · function

```
void FXRDeviceId::Clear()
```

AST · строки 30–34

```
32 Записывает в SystemName значение NAME_None
33 Записывает в DeviceId значение INDEX_NONE
```

<a id="sym-1440466"></a>

## FXRDeviceId::operator ==

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 36 · function

```
bool FXRDeviceId::operator ==(const FXRDeviceId & Rhs) const
```

AST · строки 36–39

```
38 Возвращает SystemName == Rhs.SystemName && DeviceId == Rhs.DeviceId
```

<a id="sym-1440467"></a>

## FXRDeviceId::operator ==

Source/Runtime/HeadMountedDisplay/Private/IIdentifiableXRDevice.cpp, строка 41 · function

```
bool FXRDeviceId::operator ==(const IIdentifiableXRDevice * Rhs) const
```

AST · строки 41–44

```
43 Возвращает Rhs && SystemName == Rhs->GetSystemName() && DeviceId == Rhs->GetSystemDeviceId()
```

<a id="sym-1440468"></a>

## IMotionController::GetHandEnumForSourceName

Source/Runtime/HeadMountedDisplay/Private/IMotionController.cpp, строка 13 · function

```
bool IMotionController::GetHandEnumForSourceName(const FName Source,EControllerHand & OutHand)
```

AST · строки 13–76

```
15 Объявляет — static TMap<FName, EControllerHand> MotionSourceToEControllerHandMap;
16 Если (MotionSourceToEControllerHandMap.Num() == 0)
18   Вызывает MotionSourceToEControllerHandMap.Reserve(40)
21   Вызывает MotionSourceToEControllerHandMap.Add(IMotionController::LeftHandSourceId, EControllerHand::Left)
22   Вызывает MotionSourceToEControllerHandMap.Add(IMotionController::RightHandSourceId, EControllerHand::Right)
23   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("AnyHand"), EControllerHand::AnyHand)
24   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Pad"), EControllerHand::Pad)
25   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("ExternalCamera"), EControllerHand::ExternalCamera)
26   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Gun"), EControllerHand::Gun)
27   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("HMD"), EControllerHand::HMD)
28   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Chest"), EControllerHand::Chest)
29   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftShoulder"), EControllerHand::LeftShoulder)
30   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightShoulder"), EControllerHand::RightShoulder)
31   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftElbow"), EControllerHand::LeftElbow)
32   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightElbow"), EControllerHand::RightElbow)
33   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Waist"), EControllerHand::Waist)
34   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftKnee"), EControllerHand::LeftKnee)
35   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightKnee"), EControllerHand::RightKnee)
36   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftFoot"), EControllerHand::LeftFoot)
37   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightFoot"), EControllerHand::RightFoot)
38   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Special"), EControllerHand::Special)
40   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Left"), EControllerHand::Left)
41   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Right"), EControllerHand::Right)
42   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::AnyHand"), EControllerHand::AnyHand)
43   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Pad"), EControllerHand::Pad)
44   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::ExternalCamera"), EControllerHand::ExternalCamera)
45   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Gun"), EControllerHand::Gun)
46   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::HMD"), EControllerHand::HMD)
47   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Chest"), EControllerHand::Chest)
48   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::LeftShoulder"), EControllerHand::LeftShoulder)
49   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::RightShoulder"), EControllerHand::RightShoulder)
50   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::LeftElbow"), EControllerHand::LeftElbow)
51   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::RightElbow"), EControllerHand::RightElbow)
52   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Waist"), EControllerHand::Waist)
53   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::LeftKnee"), EControllerHand::LeftKnee)
54   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::RightKnee"), EControllerHand::RightKnee)
55   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::LeftFoot"), EControllerHand::LeftFoot)
56   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::RightFoot"), EControllerHand::RightFoot)
57   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("EControllerHand::Special"), EControllerHand::Special)
59   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftGrip"), EControllerHand::Left)
60   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightGrip"), EControllerHand::Right)
61   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftAim"), EControllerHand::Left)
62   Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightAim"), EControllerHand::Right)
63   Вызывает MotionSourceToEControllerHandMap.Add(IMotionController::HeadSourceId, EControllerHand::HMD)
66 Объявляет — EControllerHand* FoundEnum = MotionSourceToEControllerHandMap.Find(Source);
67 Если (FoundEnum != nullptr)
69   Записывает в OutHand значение *FoundEnum
70   Возвращает true
72 Иначе
74   Возвращает false
```

<a id="sym-1440469"></a>

## IXRTrackingSystem::OnBeginRendering_RenderThread

Source/Runtime/HeadMountedDisplay/Private/IXRTrackingSystem.cpp, строка 13 · function

```
void IXRTrackingSystem::OnBeginRendering_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & ViewFamily)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1440470"></a>

## IXRTrackingSystem::OnLateUpdateApplied_RenderThread

Source/Runtime/HeadMountedDisplay/Private/IXRTrackingSystem.cpp, строка 17 · function

```
void IXRTrackingSystem::OnLateUpdateApplied_RenderThread(FRDGBuilder & GraphBuilder,const FTransform & NewRelativeTransform)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1440471"></a>

## IXRTrackingSystem::GetHMDData

Source/Runtime/HeadMountedDisplay/Private/IXRTrackingSystem.cpp, строка 21 · function

```
void IXRTrackingSystem::GetHMDData(UObject * WorldContext,FXRHMDData & HMDData)
```

AST · строки 21–30

```
23 Записывает в HMDData.DeviceName значение GetHMDDevice() ? GetHMDDevice()->GetHMDName() : GetSystemName()
24 Записывает в HMDData.ApplicationInstanceID значение FApp::GetInstanceId()
26 Объявляет — bool bIsTracking = IsTracking(IXRTrackingSystem::HMDDeviceId);
27 Записывает в HMDData.TrackingStatus значение bIsTracking ? ETrackingStatus::Tracked : ETrackingStatus::NotTracked
29 Записывает в HMDData.bValid значение GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HMDData.Rotation, HMDData.Position)
```

<a id="sym-1440472"></a>

## IXRTrackingSystem::IsHeadTrackingAllowedForWorld

Source/Runtime/HeadMountedDisplay/Private/IXRTrackingSystem.cpp, строка 32 · function

```
bool IXRTrackingSystem::IsHeadTrackingAllowedForWorld(UWorld & World) const
```

AST · строки 32–52

```
34 Ветка препроцессора — #if WITH_EDITOR
37   Если (!IsHeadTrackingAllowed())
39     Возвращает false
42   Если (World.WorldType != EWorldType::PIE)
44     Возвращает true
47   Объявляет — FWorldContext* const WorldContext = GEngine->GetWorldContextFromWorld(&World);
48   Возвращает WorldContext && WorldContext->bIsPrimaryPIEInstance
49   Ветка препроцессора — #else
50     Возвращает IsHeadTrackingAllowed()
```

<a id="sym-1440473"></a>

## FLateUpdateManager::Setup

Source/Runtime/HeadMountedDisplay/Private/LateUpdateManager.cpp, строка 16 · function

```
void FLateUpdateManager::Setup(const FTransform & ParentToWorld,USceneComponent * Component,bool bSkipLateUpdate)
```

AST · строки 16–31

```
18 Вызывает check(IsInGameThread())
19 Записывает в bSkipLateUpdate значение bSkipLateUpdate || CVarXRLateUpdateMangerDisable.GetValueOnGameThread()
21 Вызывает PipelinedUpdateStatesGame.Primitives.Reset()
22 Записывает в PipelinedUpdateStatesGame.ParentToWorld значение ParentToWorld
23 Вызывает GatherLateUpdatePrimitives(Component)
24 Записывает в PipelinedUpdateStatesGame.bSkip значение bSkipLateUpdate
26 Вызывает ENQUEUE_RENDER_COMMAND(UpdateLateUpdateStatesRendering)( [UpdateStatesGame = PipelinedUpdateStatesGame, this](FRHICommandListImmediate& RHICmdList) mutable { PipelinedUpdateStatesRendering = MoveTemp(UpdateStatesGame); })
```

<a id="sym-1440474"></a>

## FLateUpdateManager::Setup::__anon2ea7f74a0102

Source/Runtime/HeadMountedDisplay/Private/LateUpdateManager.cpp, строка 28 · function

```
FLateUpdateManager::Setup::__anon2ea7f74a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [UpdateStatesGame = PipelinedUpdateStatesGame, this]
29 Записывает в PipelinedUpdateStatesRendering значение MoveTemp(UpdateStatesGame)
```

<a id="sym-1440475"></a>

## FLateUpdateManager::Apply_RenderThread

Source/Runtime/HeadMountedDisplay/Private/LateUpdateManager.cpp, строка 33 · function

```
void FLateUpdateManager::Apply_RenderThread(FSceneInterface * Scene,const FTransform & OldRelativeTransform,const FTransform & NewRelativeTransform)
```

AST · строки 33–84

```
35 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
37 Если (!PipelinedUpdateStatesRendering.Primitives.Num() || PipelinedUpdateStatesRendering.bSkip)
39   Завершает вызов без значения
42 Объявляет — const FTransform OldCameraTransform = OldRelativeTransform * PipelinedUpdateStatesRendering.ParentToWorld;
43 Объявляет — const FTransform NewCameraTransform = NewRelativeTransform * PipelinedUpdateStatesRendering.ParentToWorld;
44 Объявляет — const FMatrix LateUpdateTransform = (OldCameraTransform.Inverse() * NewCameraTransform).ToMatrixWithScale();
46 Объявляет — bool bIndicesHaveChanged = false;
50 Перебор — for (auto& PrimitivePair : PipelinedUpdateStatesRendering.Primitives)
52   Объявляет — FPrimitiveSceneInfo* RetrievedSceneInfo = Scene->GetPrimitiveSceneInfo(PrimitivePair.Value);
53   Объявляет — FPrimitiveSceneInfo* CachedSceneInfo = PrimitivePair.Key;
57   Если (CachedSceneInfo != RetrievedSceneInfo)
59     Записывает в bIndicesHaveChanged значение true
60     Выходит из ближайшего цикла или switch — break;
62   Иначе
62     Если (CachedSceneInfo->Proxy)
64       Вызывает CachedSceneInfo->Proxy->ApplyLateUpdateTransform(RHICmdList, LateUpdateTransform)
65       Записывает в PrimitivePair.Value значение -1
70 Если (bIndicesHaveChanged)
72   Объявляет — int32 Index = 0;
73   Объявляет — FPrimitiveSceneInfo* RetrievedSceneInfo;
74   Записывает в RetrievedSceneInfo значение Scene->GetPrimitiveSceneInfo(Index++)
75   Цикл с условием — while(RetrievedSceneInfo)
77     Если (RetrievedSceneInfo->Proxy && PipelinedUpdateStatesRendering.Primitives.Contains(RetrievedSceneInfo) && PipelinedUpdateStatesRendering.Primitives[RetrievedSceneInfo] >= 0)
79       Вызывает RetrievedSceneInfo->Proxy->ApplyLateUpdateTransform(RHICmdList, LateUpdateTransform)
81     Записывает в RetrievedSceneInfo значение Scene->GetPrimitiveSceneInfo(Index++)
```

<a id="sym-1440476"></a>

## FLateUpdateManager::CacheSceneInfo

Source/Runtime/HeadMountedDisplay/Private/LateUpdateManager.cpp, строка 86 · function

```
void FLateUpdateManager::CacheSceneInfo(USceneComponent * Component)
```

AST · строки 86–99

```
88 Вызывает ensureMsgf(!Component->IsUsingAbsoluteLocation() && !Component->IsUsingAbsoluteRotation(), TEXT("SceneComponents that use absolute location or rotation are not supported by the LateUpdateManager"))
90 Объявляет — UPrimitiveComponent* PrimitiveComponent = dynamic_cast<UPrimitiveComponent*>(Component);
91 Если (PrimitiveComponent && PrimitiveComponent->SceneProxy)
93   Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveComponent->SceneProxy->GetPrimitiveSceneInfo();
94   Если (PrimitiveSceneInfo && PrimitiveSceneInfo->IsIndexValid())
96     Вызывает PipelinedUpdateStatesGame.Primitives.Emplace(PrimitiveSceneInfo, PrimitiveSceneInfo->GetIndex())
```

<a id="sym-1440477"></a>

## FLateUpdateManager::GatherLateUpdatePrimitives

Source/Runtime/HeadMountedDisplay/Private/LateUpdateManager.cpp, строка 101 · function

```
void FLateUpdateManager::GatherLateUpdatePrimitives(USceneComponent * ParentComponent)
```

AST · строки 101–114

```
103 Вызывает CacheSceneInfo(ParentComponent)
105 Объявляет — TArray<USceneComponent*> Components;
106 Вызывает ParentComponent->GetChildrenComponents(true, Components)
107 Перебор — for(USceneComponent* Component : Components)
109   Если (Component != nullptr)
111     Вызывает CacheSceneInfo(Component)
```

<a id="sym-1440478"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMotionControllerComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1440479"></a>

## LegacyMotionSources::GetSourceNameForHand

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 37 · function

```
bool LegacyMotionSources::GetSourceNameForHand(EControllerHand InHand,FName & OutSourceName)
```

AST · строки 37–50

```
39 Объявляет — UEnum* HandEnum = StaticEnum<EControllerHand>();
40 Если (HandEnum)
42   Объявляет — FString ValueName = HandEnum->GetNameStringByValue((int64)InHand);
43   Если (!ValueName.IsEmpty())
45     Записывает в OutSourceName значение *ValueName
46     Возвращает true
49 Возвращает false
```

<a id="sym-1440480"></a>

## UMotionControllerComponent::UMotionControllerComponent

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 54 · function

```
UMotionControllerComponent::UMotionControllerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–71

```
55 Инициализирует — : Super(ObjectInitializer) , RenderThreadComponentScale(1.0f,1.0f,1.0f)
58 Записывает в PrimaryComponentTick.bCanEverTick значение true
59 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
60 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
61 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
63 Записывает в PlayerIndex значение 0
64 Записывает в MotionSource значение IMotionController::LeftHandSourceId
65 Записывает в bDisableLowLatencyUpdate значение false
66 Записывает в bHasAuthority значение false
67 Записывает в bAutoActivate значение true
70 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-1440481"></a>

## UMotionControllerComponent::BeginDestroy

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 74 · function

```
void UMotionControllerComponent::BeginDestroy()
```

AST · строки 74–88

```
76 Вызывает Super::BeginDestroy()
77 Если (ViewExtension.IsValid())
82   Объявляет — FScopeLock ScopeLock(&CritSect);
83   Записывает в ViewExtension->MotionControllerComponent значение NULL
86   Вызывает ViewExtension.Reset()
```

<a id="sym-1440482"></a>

## UMotionControllerComponent::GetTrackingMotionSource

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 91 · function

```
FName UMotionControllerComponent::GetTrackingMotionSource()
```

AST · строки 91–94

```
93 Возвращает MotionSource
```

<a id="sym-1440483"></a>

## UMotionControllerComponent::TickComponent

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 97 · function

```
void UMotionControllerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 97–129

```
99 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
101 Если (IsActive())
103   Объявляет — FVector Position = GetRelativeTransform().GetTranslation();
104   Объявляет — FRotator Orientation = GetRelativeTransform().GetRotation().Rotator();
105   Объявляет — float WorldToMeters = GetWorld() ? GetWorld()->GetWorldSettings()->WorldToMeters : 100.0f;
106   Объявляет — const bool bNewTrackedState = PollControllerState_GameThread(Position, Orientation, bProvidedLinearVelocity, LinearVelocity, bProvidedAngularVelocity, AngularVelocityAsAxisAndLength, bProvidedLinearAcceleration, LinearAcceleration, WorldToMeters);
107   Если (bNewTrackedState)
112     Вызывает SetRelativeLocationAndRotation(Position, Orientation)
117   Если (!bTracked && bNewTrackedState)
119     Вызывает OnActivateVisualizationComponent.Broadcast(true)
122   Записывает в bTracked значение bNewTrackedState
124   Если (!ViewExtension.IsValid() && GEngine)
126     Записывает в ViewExtension значение FSceneViewExtensions::NewExtension<FViewExtension>(this)
```

<a id="sym-1440484"></a>

## UMotionControllerComponent::CreateRenderState_Concurrent

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 132 · function

```
void UMotionControllerComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 132–137

```
134 Вызывает Super::CreateRenderState_Concurrent(Context)
135 Записывает в RenderThreadRelativeTransform значение GetRelativeTransform()
136 Записывает в RenderThreadComponentScale значение GetComponentScale()
```

<a id="sym-1440485"></a>

## UMotionControllerComponent::SendRenderTransform_Concurrent

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 140 · function

```
void UMotionControllerComponent::SendRenderTransform_Concurrent()
```

AST · строки 140–160

```
142 Операция — struct FPrimitiveUpdateRenderThreadRelativeTransformParams { FTransform RenderThreadRelativeTransform; FVector RenderThreadComponentScale; }
148 Объявляет — FPrimitiveUpdateRenderThreadRelativeTransformParams UpdateParams;
149 Записывает в UpdateParams.RenderThreadRelativeTransform значение GetRelativeTransform()
150 Записывает в UpdateParams.RenderThreadComponentScale значение GetComponentScale()
152 Вызывает ENQUEUE_RENDER_COMMAND(UpdateRTRelativeTransformCommand)( [UpdateParams, this](FRHICommandListImmediate& RHICmdList) { RenderThreadRelativeTransform = UpdateParams.RenderThreadRelativeTransform; RenderThreadComponentScale = UpdateParams.RenderThreadComponentScale; })
159 Вызывает Super::SendRenderTransform_Concurrent()
```

<a id="sym-1440486"></a>

## UMotionControllerComponent::SendRenderTransform_Concurrent::__anonf66f63730202

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 154 · function

```
UMotionControllerComponent::SendRenderTransform_Concurrent::__anonf66f63730202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [UpdateParams, this]
155 Записывает в RenderThreadRelativeTransform значение UpdateParams.RenderThreadRelativeTransform
156 Записывает в RenderThreadComponentScale значение UpdateParams.RenderThreadComponentScale
```

<a id="sym-1440487"></a>

## UMotionControllerComponent::SetTrackingSource

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 163 · function

```
void UMotionControllerComponent::SetTrackingSource(const EControllerHand NewSource)
```

AST · строки 163–173

```
165 Если (LegacyMotionSources::GetSourceNameForHand(NewSource, MotionSource))
167   Объявляет — UWorld* MyWorld = GetWorld();
168   Если (MyWorld && MyWorld->IsGameWorld() && HasBeenInitialized())
170     Вызывает FMotionDelayService::RegisterDelayTarget(this, PlayerIndex, MotionSource)
```

<a id="sym-1440488"></a>

## UMotionControllerComponent::GetTrackingSource

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 176 · function

```
EControllerHand UMotionControllerComponent::GetTrackingSource() const
```

AST · строки 176–181

```
178 Объявляет — EControllerHand Hand = EControllerHand::Left;
179 Вызывает IMotionController::GetHandEnumForSourceName(MotionSource, Hand)
180 Возвращает Hand
```

<a id="sym-1440489"></a>

## UMotionControllerComponent::SetTrackingMotionSource

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 184 · function

```
void UMotionControllerComponent::SetTrackingMotionSource(const FName NewSource)
```

AST · строки 184–193

```
186 Записывает в MotionSource значение NewSource
188 Объявляет — UWorld* MyWorld = GetWorld();
189 Если (MyWorld && MyWorld->IsGameWorld() && HasBeenInitialized())
191   Вызывает FMotionDelayService::RegisterDelayTarget(this, PlayerIndex, NewSource)
```

<a id="sym-1440490"></a>

## UMotionControllerComponent::SetAssociatedPlayerIndex

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 196 · function

```
void UMotionControllerComponent::SetAssociatedPlayerIndex(const int32 NewPlayer)
```

AST · строки 196–205

```
198 Записывает в PlayerIndex значение NewPlayer
200 Объявляет — UWorld* MyWorld = GetWorld();
201 Если (MyWorld && MyWorld->IsGameWorld() && HasBeenInitialized())
203   Вызывает FMotionDelayService::RegisterDelayTarget(this, NewPlayer, MotionSource)
```

<a id="sym-1440491"></a>

## UMotionControllerComponent::Serialize

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 207 · function

```
void UMotionControllerComponent::Serialize(FArchive & Ar)
```

AST · строки 207–212

```
209 Вызывает Ar.UsingCustomVersion(FVRObjectVersion::GUID)
211 Вызывает Super::Serialize(Ar)
```

<a id="sym-1440492"></a>

## UMotionControllerComponent::InitializeComponent

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 215 · function

```
void UMotionControllerComponent::InitializeComponent()
```

AST · строки 215–224

```
217 Вызывает Super::InitializeComponent()
219 Объявляет — UWorld* MyWorld = GetWorld();
220 Если (MyWorld && MyWorld->IsGameWorld())
222   Вызывает FMotionDelayService::RegisterDelayTarget(this, PlayerIndex, MotionSource)
```

<a id="sym-1440493"></a>

## UEMotionController::FScopeLockOptional::FScopeLockOptional

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 232 · function

```
UEMotionController::FScopeLockOptional::FScopeLockOptional()
```

AST · строки 232–234

```
233 Пустое тело функции.
```

<a id="sym-1440494"></a>

## UEMotionController::FScopeLockOptional::Lock

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 236 · function

```
void UEMotionController::FScopeLockOptional::Lock(FCriticalSection * InSynchObject)
```

AST · строки 236–240

```
238 Записывает в SynchObject значение InSynchObject
239 Вызывает SynchObject->Lock()
```

<a id="sym-1440495"></a>

## UEMotionController::FScopeLockOptional::~FScopeLockOptional

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 243 · function

```
UEMotionController::FScopeLockOptional::~FScopeLockOptional()
```

Передаёт управление Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Unlock()
```

<a id="sym-1440496"></a>

## UEMotionController::FScopeLockOptional::Unlock

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 248 · function

```
void UEMotionController::FScopeLockOptional::Unlock()
```

AST · строки 248–255

```
250 Если (SynchObject)
252   Вызывает SynchObject->Unlock()
253   Записывает в SynchObject значение nullptr
```

<a id="sym-1440497"></a>

## UEMotionController::FScopeLockOptional::FScopeLockOptional

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 259 · prototype

```
UEMotionController::FScopeLockOptional::FScopeLockOptional(const FScopeLockOptional & InScopeLock)
```

Комментарий исходника

```
Copy constructor( hidden on purpose).
```

<a id="sym-1440498"></a>

## UEMotionController::FScopeLockOptional::operator =

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 262 · function

```
FScopeLockOptional & UEMotionController::FScopeLockOptional::operator =(FScopeLockOptional & InScopeLock)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 262–265

```
264 Возвращает *this
```

<a id="sym-1440499"></a>

## UMotionControllerComponent::PollControllerState_GameThread

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 275 · function

```
bool UMotionControllerComponent::PollControllerState_GameThread(FVector & Position,FRotator & Orientation,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale)
```

AST · строки 275–336

```
277 Вызывает check(IsInGameThread())
280 Объявляет — const AActor* MyOwner = GetOwner();
281 Записывает в bHasAuthority значение MyOwner->HasLocalNetOwner()
283 Если (bHasAuthority)
286   Объявляет — FScopeLock Lock(&PolledMotionControllerMutex);
287   Записывает в PolledMotionController_GameThread значение nullptr
288   Записывает в bPolledHMD_GameThread значение false
291   Если (MotionSource == IMotionController::HMDSourceId || MotionSource == IMotionController::HeadSourceId)
293     Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
294     Если (TrackingSys)
296       Объявляет — FQuat OrientationQuat;
297       Если (TrackingSys->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, OrientationQuat, Position))
299         Записывает в Orientation значение OrientationQuat.Rotator()
301         Объявляет — FScopeLock Lock(&PolledMotionControllerMutex);
302         Записывает в bPolledHMD_GameThread значение true
304         Возвращает true
308   Иначе
310     Объявляет — TArray<IMotionController*> MotionControllers;
311     Записывает в MotionControllers значение IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName())
312     Перебор — for (auto MotionController : MotionControllers)
314       Если (MotionController == nullptr)
316         Переходит к следующей итерации — continue;
319       Записывает в CurrentTrackingStatus значение MotionController->GetControllerTrackingStatus(PlayerIndex, MotionSource)
320       Если (MotionController->GetControllerOrientationAndPosition(PlayerIndex, MotionSource, Orientation, Position, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale))
322         Записывает в InUseMotionController значение MotionController
323         Вызывает OnMotionControllerUpdated()
324         Записывает в InUseMotionController значение nullptr
327         Объявляет — FScopeLock Lock(&PolledMotionControllerMutex);
328         Записывает в PolledMotionController_GameThread значение MotionController
330         Возвращает true
335 Возвращает false
```

<a id="sym-1440500"></a>

## UMotionControllerComponent::PollControllerState_RenderThread

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 338 · function

```
bool UMotionControllerComponent::PollControllerState_RenderThread(FVector & Position,FRotator & Orientation,float WorldToMetersScale)
```

AST · строки 338–366

```
340 Вызывает check(IsInRenderingThread())
342 Если (PolledMotionController_RenderThread)
344   Записывает в CurrentTrackingStatus значение PolledMotionController_RenderThread->GetControllerTrackingStatus(PlayerIndex, MotionSource)
345   Если (PolledMotionController_RenderThread->GetControllerOrientationAndPosition(PlayerIndex, MotionSource, Orientation, Position, WorldToMetersScale))
347     Возвращает true
351 Если (bPolledHMD_RenderThread)
353   Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
354   Если (TrackingSys)
356     Объявляет — FQuat OrientationQuat;
357     Если (TrackingSys->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, OrientationQuat, Position))
359       Записывает в Orientation значение OrientationQuat.Rotator()
360       Возвращает true
365 Возвращает false
```

<a id="sym-1440501"></a>

## UMotionControllerComponent::OnModularFeatureUnregistered

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 369 · function

```
void UMotionControllerComponent::OnModularFeatureUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 369–381

```
371 Объявляет — FScopeLock Lock(&PolledMotionControllerMutex);
373 Если (ModularFeature == PolledMotionController_GameThread)
375   Записывает в PolledMotionController_GameThread значение nullptr
377 Если (ModularFeature == PolledMotionController_RenderThread)
379   Записывает в PolledMotionController_RenderThread значение nullptr
```

<a id="sym-1440502"></a>

## UMotionControllerComponent::FViewExtension::FViewExtension

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 384 · function

```
UMotionControllerComponent::FViewExtension::FViewExtension(const FAutoRegister & AutoRegister,UMotionControllerComponent * InMotionControllerComponent)
```

Границы Ctags · строки 384–387

```
387 Пустое тело функции.
```

<a id="sym-1440503"></a>

## UMotionControllerComponent::FViewExtension::BeginRenderViewFamily

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 390 · function

```
void UMotionControllerComponent::FViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

Границы Ctags · строки 390–399

```
392 Если (!MotionControllerComponent)
394   Завершает вызов без значения
398 Вызывает LateUpdate.Setup(MotionControllerComponent->CalcNewComponentToWorld(FTransform()), MotionControllerComponent, false)
```

<a id="sym-1440504"></a>

## UMotionControllerComponent::FViewExtension::PreRenderViewFamily_RenderThread

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 402 · function

```
void UMotionControllerComponent::FViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

Границы Ctags · строки 402–455

```
404 Если (!MotionControllerComponent)
406   Завершает вызов без значения
409 Объявляет — FTransform OldTransform;
410 Объявляет — FTransform NewTransform;
412 Объявляет — FScopeLock ScopeLock(&CritSect);
413 Если (!MotionControllerComponent)
415   Завершает вызов без значения
419 Объявляет — FScopeLock Lock(&MotionControllerComponent->PolledMotionControllerMutex);
420 Записывает в MotionControllerComponent->PolledMotionController_RenderThread значение MotionControllerComponent->PolledMotionController_GameThread
421 Записывает в MotionControllerComponent->bPolledHMD_RenderThread значение MotionControllerComponent->bPolledHMD_GameThread
425 Объявляет — float WorldToMetersScale = -1.0f;
426 Перебор — for (const FSceneView* SceneView : InViewFamily.Views)
428   Если (SceneView && SceneView->PlayerIndex == MotionControllerComponent->PlayerIndex)
430     Записывает в WorldToMetersScale значение SceneView->WorldToMetersScale
431     Выходит из ближайшего цикла или switch — break;
435 Если (WorldToMetersScale < 0.0f)
437   Вызывает check(InViewFamily.Views.Num() > 0)
438   Записывает в WorldToMetersScale значение InViewFamily.Views[0]->WorldToMetersScale
442 Объявляет — FVector Position = MotionControllerComponent->RenderThreadRelativeTransform.GetTranslation();
443 Объявляет — FRotator Orientation = MotionControllerComponent->RenderThreadRelativeTransform.GetRotation().Rotator();
444 Если (!MotionControllerComponent->PollControllerState_RenderThread(Position, Orientation, WorldToMetersScale))
446   Завершает вызов без значения
449 Записывает в OldTransform значение MotionControllerComponent->RenderThreadRelativeTransform
450 Записывает в NewTransform значение FTransform(Orientation, Position, MotionControllerComponent->RenderThreadComponentScale)
454 Вызывает LateUpdate.Apply_RenderThread(InViewFamily.Scene, OldTransform, NewTransform)
```

<a id="sym-1440505"></a>

## UMotionControllerComponent::FViewExtension::IsActiveThisFrame_Internal

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 458 · function

```
bool UMotionControllerComponent::FViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

Границы Ctags · строки 458–462

```
460 Вызывает check(IsInGameThread())
461 Возвращает MotionControllerComponent && !MotionControllerComponent->bDisableLowLatencyUpdate && CVarEnableMotionControllerLateUpdate.GetValueOnGameThread()
```

<a id="sym-1440506"></a>

## UMotionControllerComponent::GetParameterValue

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 465 · function

```
float UMotionControllerComponent::GetParameterValue(FName InName,bool & bValueFound)
```

AST · строки 465–473

```
467 Если (InUseMotionController)
469   Возвращает InUseMotionController->GetCustomParameterValue(MotionSource, InName, bValueFound)
471 Записывает в bValueFound значение false
472 Возвращает 0.f
```

<a id="sym-1440507"></a>

## UMotionControllerComponent::GetHandJointPosition

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 476 · function

```
FVector UMotionControllerComponent::GetHandJointPosition(int jointIndex,bool & bValueFound)
```

AST · строки 476–489

```
478 Объявляет — FVector outPosition;
479 Если (InUseMotionController && InUseMotionController->GetHandJointPosition(MotionSource, jointIndex, outPosition))
481   Записывает в bValueFound значение true
482   Возвращает outPosition
484 Иначе
486   Записывает в bValueFound значение false
487   Возвращает FVector::ZeroVector
```

<a id="sym-1440508"></a>

## UMotionControllerComponent::GetLinearVelocity

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 492 · function

```
bool UMotionControllerComponent::GetLinearVelocity(FVector & OutLinearVelocity) const
```

AST · строки 492–499

```
494 Объявляет — const IXRTrackingSystem* const TrackingSys = GEngine->XRSystem.Get();
495 Объявляет — const FTransform TrackingToWorldTransform = TrackingSys ? TrackingSys->GetTrackingToWorldTransform() : FTransform::Identity;
496 Записывает в OutLinearVelocity значение TrackingToWorldTransform.TransformVector(LinearVelocity)
498 Возвращает bProvidedLinearVelocity
```

<a id="sym-1440509"></a>

## UMotionControllerComponent::GetAngularVelocity

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 502 · function

```
bool UMotionControllerComponent::GetAngularVelocity(FRotator & OutAngularVelocity) const
```

AST · строки 502–510

```
504 Объявляет — const IXRTrackingSystem* const TrackingSys = GEngine->XRSystem.Get();
505 Объявляет — const FTransform TrackingToWorldTransform = TrackingSys ? TrackingSys->GetTrackingToWorldTransform() : FTransform::Identity;
506 Объявляет — FVector WorldVector = TrackingToWorldTransform.TransformVector(AngularVelocityAsAxisAndLength);
508 Записывает в OutAngularVelocity значение IMotionController::AngularVelocityAsAxisAndLengthToRotator(WorldVector)
509 Возвращает bProvidedAngularVelocity
```

<a id="sym-1440510"></a>

## UMotionControllerComponent::GetLinearAcceleration

Source/Runtime/HeadMountedDisplay/Private/MotionControllerComponent.cpp, строка 513 · function

```
bool UMotionControllerComponent::GetLinearAcceleration(FVector & OutLinearAcceleration) const
```

AST · строки 513–520

```
515 Объявляет — const IXRTrackingSystem* const TrackingSys = GEngine->XRSystem.Get();
516 Объявляет — const FTransform TrackingToWorldTransform = TrackingSys ? TrackingSys->GetTrackingToWorldTransform() : FTransform::Identity;
517 Записывает в OutLinearAcceleration значение TrackingToWorldTransform.TransformVector(LinearAcceleration)
519 Возвращает bProvidedLinearAcceleration
```

<a id="sym-1440511"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMotionDelayBuffer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1440512"></a>

## FMotionDelayTarget::FMotionSource::operator ==

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 29 · prototype

```
bool FMotionDelayTarget::FMotionSource::operator ==(const FMotionSource & Rhs) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440517)

<a id="sym-1440513"></a>

## FMotionDelayTarget::FMotionSource::operator !=

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 30 · prototype

```
bool FMotionDelayTarget::FMotionSource::operator !=(const FMotionSource & Rhs) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440518)

<a id="sym-1440514"></a>

## FMotionDelayTarget::FMotionDelayTarget

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 32 · prototype

```
FMotionDelayTarget::FMotionDelayTarget(FMotionSource MotionSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440515"></a>

## FMotionDelayTarget::FMotionDelayTarget

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 40 · function

```
FMotionDelayTarget::FMotionDelayTarget(FMotionDelayTarget::FMotionSource InMotionSource)
```

AST · строки 40–42

```
41 Инициализирует — : MotionSource(InMotionSource)
42 Пустое тело функции.
```

<a id="sym-1440516"></a>

## GetTypeHash

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 44 · function

```
uint32 GetTypeHash(const FMotionDelayTarget::FMotionSource & Lhs)
```

AST · строки 44–47

```
46 Возвращает HashCombine( GetTypeHash(Lhs.PlayerIndex), GetTypeHash(Lhs.SourceId) )
```

<a id="sym-1440517"></a>

## FMotionDelayTarget::FMotionSource::operator ==

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 49 · function

```
bool FMotionDelayTarget::FMotionSource::operator ==(const FMotionSource & Rhs) const
```

Границы Ctags · строки 49–52

```
51 Возвращает (PlayerIndex == Rhs.PlayerIndex) && (SourceId == Rhs.SourceId)
```

<a id="sym-1440518"></a>

## FMotionDelayTarget::FMotionSource::operator !=

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 54 · function

```
bool FMotionDelayTarget::FMotionSource::operator !=(const FMotionSource & Rhs) const
```

Границы Ctags · строки 54–57

```
56 Возвращает !operator==(Rhs)
```

<a id="sym-1440519"></a>

## MotionDelayService_Impl::FPoseSample::FPoseSample

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 66 · function

```
MotionDelayService_Impl::FPoseSample::FPoseSample()
```

AST · строки 66–66

```
66 Инициализирует — : Position(FVector::ZeroVector), Orientation(FRotator::ZeroRotator), TimeStamp(0.0)
66 Пустое тело функции.
```

<a id="sym-1440520"></a>

## MotionDelayService_Impl::ForEachClient

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 91 · prototype

```
void MotionDelayService_Impl::ForEachClient(F Action)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440529)

<a id="sym-1440521"></a>

## MotionDelayService_Impl::ForEachTarget

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 93 · prototype

```
void MotionDelayService_Impl::ForEachTarget(F Action)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440530)

<a id="sym-1440522"></a>

## MotionDelayService_Impl::EstimateDelayIndex

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 95 · prototype

```
int32 MotionDelayService_Impl::EstimateDelayIndex(uint32 MillisecDelay)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440531)

<a id="sym-1440523"></a>

## MotionDelayService_Impl::FindNeededBufferSize

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 96 · prototype

```
uint32 MotionDelayService_Impl::FindNeededBufferSize()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440532)

<a id="sym-1440524"></a>

## MotionDelayService_Impl::RefreshDelayBufferSizes

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 97 · prototype

```
void MotionDelayService_Impl::RefreshDelayBufferSizes()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440534)

<a id="sym-1440525"></a>

## MotionDelayService_Impl::RefreshMotionSources

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 98 · prototype

```
void MotionDelayService_Impl::RefreshMotionSources()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440536)

<a id="sym-1440526"></a>

## MotionDelayService_Impl::SyncDelayBuffers

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 100 · prototype

```
void MotionDelayService_Impl::SyncDelayBuffers(uint32 FrameId)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440538)

<a id="sym-1440527"></a>

## MotionDelayService_Impl::SampleDevicePose

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 101 · prototype

```
bool MotionDelayService_Impl::SampleDevicePose(const FMotionDelayTarget::FMotionSource & TargetSource,FPoseSample & PoseOut)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440540)

<a id="sym-1440528"></a>

## MotionDelayService_Impl::PostRender_RenderThread

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 102 · prototype

```
void MotionDelayService_Impl::PostRender_RenderThread(uint32 FrameId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1440529"></a>

## MotionDelayService_Impl::ForEachClient

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 107 · function

```
void MotionDelayService_Impl::ForEachClient(F Action)
```

AST · строки 107–122

```
109 Вызывает checkSlow(IsInGameThread())
111 Цикл — for (int32 ClientIndex = DelayClients.Num() - 1; ClientIndex >= 0; --ClientIndex)
113   Если (DelayClients[ClientIndex].IsValid())
115     Вызывает Action(DelayClients[ClientIndex].Pin().Get())
117   Иначе
119     Вызывает DelayClients.RemoveAtSwap(ClientIndex)
```

<a id="sym-1440530"></a>

## MotionDelayService_Impl::ForEachTarget

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 126 · function

```
void MotionDelayService_Impl::ForEachTarget(F Action)
```

AST · строки 126–147

```
128 Вызывает checkSlow(IsInGameThread())
130 Объявляет — TArray<TWeakObjectPtr<USceneComponent>> StaleTargets;
131 Перебор — for (auto& Target : DelayTargets)
133   Если (Target.Key.IsValid())
135     Вызывает Action(Target.Key.Get(), Target.Value.Get())
137   Иначе
139     Вызывает StaleTargets.Add(Target.Key)
143 Перебор — for (TWeakObjectPtr<USceneComponent>& StalePtr : StaleTargets)
145   Вызывает DelayTargets.Remove(StalePtr)
```

<a id="sym-1440531"></a>

## MotionDelayService_Impl::EstimateDelayIndex

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 150 · function

```
int32 MotionDelayService_Impl::EstimateDelayIndex(uint32 MillisecDelay)
```

AST · строки 150–154

```
152 Объявляет — const float FixedFrameRateMs = 1000.f * 1.f / 90.f;
153 Возвращает FMath::CeilToInt(MillisecDelay / FixedFrameRateMs)
```

<a id="sym-1440532"></a>

## MotionDelayService_Impl::FindNeededBufferSize

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 157 · function

```
uint32 MotionDelayService_Impl::FindNeededBufferSize()
```

AST · строки 157–168

```
159 Объявляет — uint32 SharedSize = 0;
160 Объявляет — auto FindMaxSize = [&SharedSize](FMotionDelayClient* Client) { const uint32 NeededSize = EstimateDelayIndex(Client->GetDesiredDelay()) + 1; SharedSize = FMath::Max(SharedSize, NeededSize); };
165 Вызывает ForEachClient(FindMaxSize)
167 Возвращает SharedSize
```

<a id="sym-1440533"></a>

## MotionDelayService_Impl::FindNeededBufferSize::__anon6793afa50102

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 161 · function

```
MotionDelayService_Impl::FindNeededBufferSize::__anon6793afa50102(FMotionDelayClient* Client)
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — [&SharedSize]
162 Объявляет — const uint32 NeededSize = EstimateDelayIndex(Client->GetDesiredDelay()) + 1;
163 Записывает в SharedSize значение FMath::Max(SharedSize, NeededSize)
```

<a id="sym-1440534"></a>

## MotionDelayService_Impl::RefreshDelayBufferSizes

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 171 · function

```
void MotionDelayService_Impl::RefreshDelayBufferSizes()
```

AST · строки 171–189

```
173 Объявляет — const uint32 RequiredBufferSize = FindNeededBufferSize();
174 Если (SharedBufferSizes != RequiredBufferSize)
176   Перебор — for (auto& Sampler : SourceSamples)
178     Вызывает Sampler.Value.Resize(RequiredBufferSize)
181   Объявляет — auto ResizeTarget = [RequiredBufferSize](USceneComponent* /*Component*/, FMotionDelayTarget& Target) { Target.ScaleHistoryBuffer.Resize(RequiredBufferSize); };
185   Вызывает ForEachTarget(ResizeTarget)
187   Записывает в SharedBufferSizes значение RequiredBufferSize
```

<a id="sym-1440535"></a>

## MotionDelayService_Impl::RefreshDelayBufferSizes::__anon6793afa50202

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 182 · function

```
MotionDelayService_Impl::RefreshDelayBufferSizes::__anon6793afa50202(USceneComponent* , FMotionDelayTarget& Target)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [RequiredBufferSize]
183 Вызывает Target.ScaleHistoryBuffer.Resize(RequiredBufferSize)
```

<a id="sym-1440536"></a>

## MotionDelayService_Impl::RefreshMotionSources

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 192 · function

```
void MotionDelayService_Impl::RefreshMotionSources()
```

AST · строки 192–212

```
194 Объявляет — TArray<FMotionDelayTarget::FMotionSource> UneededSources;
195 Вызывает UneededSources.Reserve(SourceSamples.Num())
197 Перебор — for (auto& Sampler : SourceSamples)
199   Вызывает UneededSources.Add(Sampler.Key)
202 Объявляет — auto RemovedUsedSource = [&UneededSources](USceneComponent* /*Component*/, FMotionDelayTarget& Target) { UneededSources.Remove(Target.MotionSource); };
206 Вызывает ForEachTarget(RemovedUsedSource)
208 Перебор — for (const FMotionDelayTarget::FMotionSource& Source : UneededSources)
210   Вызывает SourceSamples.Remove(Source)
```

<a id="sym-1440537"></a>

## MotionDelayService_Impl::RefreshMotionSources::__anon6793afa50302

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 203 · function

```
MotionDelayService_Impl::RefreshMotionSources::__anon6793afa50302(USceneComponent* , FMotionDelayTarget& Target)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [&UneededSources]
204 Вызывает UneededSources.Remove(Target.MotionSource)
```

<a id="sym-1440538"></a>

## MotionDelayService_Impl::SyncDelayBuffers

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 215 · function

```
void MotionDelayService_Impl::SyncDelayBuffers(uint32 FrameId)
```

AST · строки 215–258

```
217 Вызывает checkSlow(IsInGameThread())
219 Если (FrameId != LastSyncFrameId)
221   Вызывает RefreshDelayBufferSizes()
223   Перебор — for (auto& Sampler : SourceSamples)
225     Объявляет — FPoseSample NewSample;
226     Если (!SampleDevicePose(Sampler.Key, NewSample))
228       Если (Sampler.Value.Num() > 0)
230         Объявляет — const FPoseSample& LastSample = Sampler.Value[0];
231         Записывает в NewSample.Position значение LastSample.Position
232         Записывает в NewSample.Orientation значение LastSample.Orientation
236     Вызывает Sampler.Value.Add(NewSample)
239   Объявляет — auto RemovedUsedSource = [](USceneComponent* Component, FMotionDelayTarget& Target) { UWorld* World = Component->GetWorld(); const float WorldToMeteresScale = World ? World->GetWorldSettings()->WorldToMeters : DefaultWorldToMetersScale; FVector FrameScale(WorldToMeteresScale / DefaultWorldToMetersScale); FrameScale *= Component->GetComponentScale(); Target.ScaleHistoryBuffer.Add(FrameScale); const USceneComponent* AttachParent = Component->GetAttachParent(); FTransform ParentTransform = AttachParent ? AttachParent->GetComponentTransform() : FTransform::Identity; Target.LateUpdate.Setup(ParentTransform, Component, false); };
253   Вызывает ForEachTarget(RemovedUsedSource)
255   Записывает в LastSyncFrameId значение FrameId
256   Записывает в FrameSyncTime значение FPlatformTime::Seconds()
```

<a id="sym-1440539"></a>

## MotionDelayService_Impl::SyncDelayBuffers::__anon6793afa50402

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 240 · function

```
MotionDelayService_Impl::SyncDelayBuffers::__anon6793afa50402(USceneComponent* Component, FMotionDelayTarget& Target)
```

Лямбда AST · строки 240–252

```
239 Захват лямбды — []
241 Объявляет — UWorld* World = Component->GetWorld();
242 Объявляет — const float WorldToMeteresScale = World ? World->GetWorldSettings()->WorldToMeters : DefaultWorldToMetersScale;
244 Объявляет — FVector FrameScale(WorldToMeteresScale / DefaultWorldToMetersScale);
245 Обновляет FrameScale операцией *= с Component->GetComponentScale()
247 Вызывает Target.ScaleHistoryBuffer.Add(FrameScale)
249 Объявляет — const USceneComponent* AttachParent = Component->GetAttachParent();
250 Объявляет — FTransform ParentTransform = AttachParent ? AttachParent->GetComponentTransform() : FTransform::Identity;
251 Вызывает Target.LateUpdate.Setup(ParentTransform, Component, false)
```

<a id="sym-1440540"></a>

## MotionDelayService_Impl::SampleDevicePose

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 261 · function

```
bool MotionDelayService_Impl::SampleDevicePose(const FMotionDelayTarget::FMotionSource & TargetSource,FPoseSample & PoseOut)
```

AST · строки 261–296

```
263 Записывает в PoseOut значение FPoseSample()
264 Записывает в PoseOut.TimeStamp значение FPlatformTime::Seconds()
266 Объявляет — bool bSuccess = false;
268 Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
269 Перебор — for (IMotionController* MotionController : MotionControllers)
271   Если (MotionController != nullptr)
273     Если (MotionController->GetControllerOrientationAndPosition(TargetSource.PlayerIndex, TargetSource.SourceId, PoseOut.Orientation, PoseOut.Position, DefaultWorldToMetersScale))
275       Записывает в bSuccess значение true
276       Выходит из ближайшего цикла или switch — break;
281 Если (TargetSource.SourceId == IMotionController::HMDSourceId)
283   Объявляет — IXRTrackingSystem* TrackingSys = GEngine->XRSystem.Get();
284   Если (TrackingSys)
286     Объявляет — FQuat OrientationQuat;
287     Если (TrackingSys->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, OrientationQuat, PoseOut.Position))
289       Записывает в PoseOut.Orientation значение OrientationQuat.Rotator()
290       Записывает в bSuccess значение true
295 Возвращает bSuccess
```

<a id="sym-1440541"></a>

## FMotionDelayService::SetEnabled

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 302 · function

```
void FMotionDelayService::SetEnabled(bool bEnable)
```

Выполняет присваивание MotionDelayService_Impl::bIsEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–305

```
304 Записывает в MotionDelayService_Impl::bIsEnabled значение bEnable
```

<a id="sym-1440542"></a>

## FMotionDelayService::RegisterDelayTarget

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 308 · function

```
bool FMotionDelayService::RegisterDelayTarget(USceneComponent * MotionControlledComponent,const int32 PlayerIndex,const FName SourceId)
```

AST · строки 308–345

```
310 Объявляет — using namespace MotionDelayService_Impl;
312 Если (bIsEnabled)
314   Объявляет — FMotionDelayTarget::FMotionSource TargetSource;
315   Записывает в TargetSource.PlayerIndex значение PlayerIndex
316   Записывает в TargetSource.SourceId значение SourceId
318   Если (FSharedDelayTarget* DelayTarget = DelayTargets.Find(MotionControlledComponent))
320     Если (DelayTarget->Get().MotionSource != TargetSource)
322       Записывает в DelayTarget->Get().MotionSource значение TargetSource
323       Вызывает RefreshMotionSources()
326   Иначе
328     Объявляет — FSharedDelayTarget NewDelayTarget = DelayTargets.Add(MotionControlledComponent, MakeShareable(new FMotionDelayTarget(TargetSource)));
329     Если (SharedBufferSizes > 0)
331       Вызывает NewDelayTarget->ScaleHistoryBuffer.Resize(SharedBufferSizes)
335   Если (!SourceSamples.Contains(TargetSource))
337     Объявляет — TCircularHistoryBuffer<FPoseSample>& SampleBuffer = SourceSamples.Add(TargetSource);
338     Если (SharedBufferSizes > 0)
340       Вызывает SampleBuffer.Resize(SharedBufferSizes)
344 Возвращает bIsEnabled
```

<a id="sym-1440543"></a>

## FMotionDelayService::RegisterDelayClient

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 348 · function

```
void FMotionDelayService::RegisterDelayClient(TSharedRef<FMotionDelayClient,ESPMode::ThreadSafe> DelayClient)
```

AST · строки 348–354

```
350 Объявляет — using namespace MotionDelayService_Impl;
352 Вызывает DelayClients.Add(DelayClient)
353 Вызывает RefreshDelayBufferSizes()
```

<a id="sym-1440544"></a>

## MotionDelayClient_Impl::CalulateDelayTransform

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 362 · prototype

```
void MotionDelayClient_Impl::CalulateDelayTransform(uint32 DesiredDelay,const TCircularHistoryBuffer<FPoseSample> & SampleBuffer,const TCircularHistoryBuffer<FVector> ScaleBuffer,FTransform & TransformOut)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 475](symbols-1441.md#sym-1440548) · [строка 546](symbols-1441.md#sym-1440556)

<a id="sym-1440545"></a>

## MotionDelayClient_Impl::CalulateDelayTransform

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 366 · function

```
void MotionDelayClient_Impl::CalulateDelayTransform(uint32 DesiredDelay,const TCircularHistoryBuffer<MotionDelayService_Impl::FPoseSample> & SampleBuffer,const TCircularHistoryBuffer<FVector> ScaleBuffer,FTransform & TransformOut)
```

AST · строки 366–428

```
368 Вызывает checkSlow(IsInGameThread())
370 Объявляет — int32 SampleAIndex = SampleBuffer.Num() - 1, SampleBIndex = INDEX_NONE;
371 Объявляет — const int32 EstimatedIndex = FMath::Min(SampleAIndex, EstimateDelayIndex(DesiredDelay));
373 Объявляет — const double DelaySeconds = DesiredDelay / 1000.f;
377 Объявляет — const double CurrentTime = MotionDelayService_Impl::FrameSyncTime;
379 Объявляет — int8 IncrementDir = 0;
380 Цикл — for (int32 SampleIndex = EstimatedIndex; SampleIndex < SampleBuffer.Num() && SampleIndex >= 0; SampleIndex += IncrementDir)
382   Объявляет — const FPoseSample& Sample = SampleBuffer[SampleIndex];
384   Объявляет — const double TimeSince = CurrentTime - Sample.TimeStamp;
385   Если (IncrementDir == 0)
387     Записывает в IncrementDir значение (TimeSince >= DelaySeconds) ? -1 : +1
389   Иначе
389     Если ((-IncrementDir + 1) / 2 != (TimeSince >= DelaySeconds))
391       Записывает в SampleAIndex значение SampleIndex
392       Записывает в SampleBIndex значение SampleIndex - IncrementDir
393       Выходит из ближайшего цикла или switch — break;
397 Объявляет — auto MakeTransform = [&SampleBuffer, &ScaleBuffer](int32 Index)->FTransform { const FPoseSample& Sample = SampleBuffer[Index]; const FVector& ComponentScale = ScaleBuffer[Index]; return FTransform(Sample.Orientation, Sample.Position, ComponentScale); };
405 Если (SampleBIndex == INDEX_NONE)
407   Вызывает UE_CLOGF(SampleBuffer.IsFull(), LogMotionDelayBuffer, Warning, "Not enough space in this motion delay buffer to accomedate the desired delay.")
408   Если (IncrementDir > 0)
410     Записывает в TransformOut значение MakeTransform(SampleAIndex)
412   Иначе
412     Если (IncrementDir < 0)
414       Записывает в TransformOut значение MakeTransform(0)
417 Иначе
419   Объявляет — const FPoseSample& SampleA = SampleBuffer[SampleAIndex];
420   Объявляет — const FPoseSample& SampleB = SampleBuffer[SampleBIndex];
422   Объявляет — FTransform TransformA = MakeTransform(SampleAIndex);
423   Объявляет — FTransform TransformB = MakeTransform(SampleBIndex);
425   Объявляет — const float BlendAlpha = (float)((CurrentTime - SampleA.TimeStamp - DelaySeconds) / (SampleB.TimeStamp - SampleA.TimeStamp));
426   Вызывает TransformOut.Blend(TransformA, TransformB, BlendAlpha)
```

<a id="sym-1440546"></a>

## MotionDelayClient_Impl::CalulateDelayTransform::__anon6793afa50502

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 398 · function

```
FTransform MotionDelayClient_Impl::CalulateDelayTransform::__anon6793afa50502(int32 Index)
```

Лямбда AST · строки 398–403

```
397 Захват лямбды — [&SampleBuffer, &ScaleBuffer]
399 Объявляет — const FPoseSample& Sample = SampleBuffer[Index];
400 Объявляет — const FVector& ComponentScale = ScaleBuffer[Index];
402 Возвращает FTransform(Sample.Orientation, Sample.Position, ComponentScale)
```

<a id="sym-1440547"></a>

## FMotionDelayClient::FMotionDelayClient

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 431 · function

```
FMotionDelayClient::FMotionDelayClient(const FAutoRegister & AutoRegister)
```

AST · строки 431–433

```
432 Инициализирует — : FSceneViewExtensionBase(AutoRegister)
433 Пустое тело функции.
```

<a id="sym-1440548"></a>

## FMotionDelayClient::BeginRenderViewFamily

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 436 · function

```
void FMotionDelayClient::BeginRenderViewFamily(FSceneViewFamily & ViewFamily)
```

AST · строки 436–491

```
438 Объявляет — using namespace MotionDelayService_Impl;
441 Вызывает SyncDelayBuffers(ViewFamily.FrameNumber)
443 Объявляет — TArray<FTargetTransform> RenderTransforms;
444 Вызывает RenderTransforms.Reserve(DelayTargets.Num())
446 Объявляет — TArray<USceneComponent*> ExemptTargets;
447 Вызывает GetExemptTargets(ExemptTargets)
449 Объявляет — auto IsTargetExempt = [&ExemptTargets](const TWeakObjectPtr<USceneComponent>& DelayTarget)->bool { bool bExempt = !DelayTarget.IsValid(); if (!bExempt) { USceneComponent* Target = DelayTarget.Get(); bExempt = ExemptTargets.Contains(Target); } return bExempt; };
460 Объявляет — const uint32 DesiredLatency = GetDesiredDelay();
461 Перебор — for (auto& Target : DelayTargets)
463   Если (IsTargetExempt(Target.Key))
465     Переходит к следующей итерации — continue;
468   Объявляет — TCircularHistoryBuffer<FPoseSample>* SampleBuffer = SourceSamples.Find(Target.Value->MotionSource);
469   Если (ensure(SampleBuffer))
471     Объявляет — FTargetTransform RenderTransform;
472     Записывает в RenderTransform.DelayTarget значение Target.Value
473     Записывает в RenderTransform.DelayTransform значение RenderTransform.RestoreTransform = Target.Key->GetRelativeTransform()
475     Вызывает MotionDelayClient_Impl::CalulateDelayTransform(DesiredLatency, *SampleBuffer, Target.Value->ScaleHistoryBuffer, RenderTransform.DelayTransform)
477     Вызывает RenderTransforms.Add(RenderTransform)
481 Объявляет — TWeakPtr<FMotionDelayClient, ESPMode::ThreadSafe> ThisPtr = SharedThis(this);
482 Вызывает ENQUEUE_RENDER_COMMAND(MotionDelayClientSetup)( [ThisPtr, RenderTransforms](FRHICommandListImmediate& /*RHICmdList*/) { if (ThisPtr.IsValid()) { ThisPtr.Pin()->TargetTransforms_RenderThread = RenderTransforms; } } )
```

<a id="sym-1440549"></a>

## FMotionDelayClient::BeginRenderViewFamily::__anon6793afa50602

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 450 · function

```
bool FMotionDelayClient::BeginRenderViewFamily::__anon6793afa50602(const TWeakObjectPtr<USceneComponent>& DelayTarget)
```

Лямбда AST · строки 450–458

```
449 Захват лямбды — [&ExemptTargets]
451 Объявляет — bool bExempt = !DelayTarget.IsValid();
452 Если (!bExempt)
454   Объявляет — USceneComponent* Target = DelayTarget.Get();
455   Записывает в bExempt значение ExemptTargets.Contains(Target)
457 Возвращает bExempt
```

<a id="sym-1440550"></a>

## FMotionDelayClient::BeginRenderViewFamily::__anon6793afa50702

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 484 · function

```
FMotionDelayClient::BeginRenderViewFamily::__anon6793afa50702(FRHICommandListImmediate& )
```

Лямбда AST · строки 484–489

```
483 Захват лямбды — [ThisPtr, RenderTransforms]
485 Если (ThisPtr.IsValid())
487   Записывает в ThisPtr.Pin()->TargetTransforms_RenderThread значение RenderTransforms
```

<a id="sym-1440551"></a>

## FMotionDelayClient::PostRenderViewFamily_RenderThread

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 494 · function

```
void FMotionDelayClient::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & ViewFamily)
```

AST · строки 494–500

```
496 Если (MotionDelayService_Impl::PostRenderCleanupId_RenderThread != ViewFamily.FrameNumber)
498   Записывает в MotionDelayService_Impl::PostRenderCleanupId_RenderThread значение ViewFamily.FrameNumber
```

<a id="sym-1440552"></a>

## FMotionDelayClient::GetPriority

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 503 · function

```
int32 FMotionDelayClient::GetPriority() const
```

AST · строки 503–506

```
505 Возвращает -5
```

<a id="sym-1440553"></a>

## FMotionDelayClient::IsActiveThisFrame_Internal

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 509 · function

```
bool FMotionDelayClient::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

AST · строки 509–515

```
511 Объявляет — using namespace MotionDelayService_Impl;
513 Объявляет — const uint32 DesiredLatency = GetDesiredDelay();
514 Возвращает DesiredLatency > 0 && DelayTargets.Num() > 0
```

<a id="sym-1440554"></a>

## FMotionDelayClient::Apply_RenderThread

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 518 · function

```
void FMotionDelayClient::Apply_RenderThread(FSceneInterface * Scene)
```

AST · строки 518–524

```
520 Перебор — for (const FTargetTransform& Transform : TargetTransforms_RenderThread)
522   Вызывает Transform.DelayTarget->LateUpdate.Apply_RenderThread(Scene, Transform.RestoreTransform, Transform.DelayTransform)
```

<a id="sym-1440555"></a>

## FMotionDelayClient::Restore_RenderThread

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 527 · function

```
void FMotionDelayClient::Restore_RenderThread(FSceneInterface * Scene)
```

AST · строки 527–533

```
529 Перебор — for (const FTargetTransform& Transform : TargetTransforms_RenderThread)
531   Вызывает Transform.DelayTarget->LateUpdate.Apply_RenderThread(Scene, Transform.DelayTransform, Transform.RestoreTransform)
```

<a id="sym-1440556"></a>

## FMotionDelayClient::FindDelayTransform

Source/Runtime/HeadMountedDisplay/Private/MotionDelayBuffer.cpp, строка 536 · function

```
bool FMotionDelayClient::FindDelayTransform(USceneComponent * Target,uint32 Delay,FTransform & TransformOut)
```

AST · строки 536–552

```
538 Объявляет — using namespace MotionDelayService_Impl;
540 Объявляет — bool bFoundTransform = false;
541 Если (FSharedDelayTarget* TargetData = DelayTargets.Find(Target))
543   Объявляет — TCircularHistoryBuffer<FPoseSample>* SampleBuffer = SourceSamples.Find((*TargetData)->MotionSource);
544   Если (ensure(SampleBuffer))
546     Вызывает MotionDelayClient_Impl::CalulateDelayTransform(Delay, *SampleBuffer, (*TargetData)->ScaleHistoryBuffer, TransformOut)
547     Записывает в bFoundTransform значение true
551 Возвращает bFoundTransform
```

<a id="sym-1440557"></a>

## FHMDViewMesh::FHMDViewMesh

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 43 · prototype

```
FHMDViewMesh::FHMDViewMesh()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440457)

<a id="sym-1440558"></a>

## FHMDViewMesh::~FHMDViewMesh

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 44 · prototype

```
FHMDViewMesh::~FHMDViewMesh()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440458)

<a id="sym-1440559"></a>

## FHMDViewMesh::IsValid

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 46 · function

```
bool FHMDViewMesh::IsValid() const
```

Результат определяет оператор > для левого операнда NumTriangles и правого операнда 0.

AST · строки 46–49

```
48 Возвращает NumTriangles > 0
```

<a id="sym-1440560"></a>

## FHMDViewMesh::BuildMesh

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 51 · prototype

```
void FHMDViewMesh::BuildMesh(const FVector2D Positions[],uint32 VertexCount,EHMDMeshType MeshType)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440459)

<a id="sym-1440561"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 61 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHMD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1440562"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 62 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLoadingSplash,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1440563"></a>

## FSpectatorScreenModeTexturePlusEyeLayout::FSpectatorScreenModeTexturePlusEyeLayout

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 159 · function

```
FSpectatorScreenModeTexturePlusEyeLayout::FSpectatorScreenModeTexturePlusEyeLayout()
```

AST · строки 159–167

```
160 Инициализирует — : EyeRectMin(0.0f, 0.0f) , EyeRectMax(1.0f, 1.0f) , TextureRectMin(0.125f, 0.125f) , TextureRectMax(0.25f, 0.25f) , bDrawEyeFirst(true) , bUseAlpha(false) , bClearBlack(false)
167 Пустое тело функции.
```

<a id="sym-1440564"></a>

## FSpectatorScreenModeTexturePlusEyeLayout::FSpectatorScreenModeTexturePlusEyeLayout

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 169 · function

```
FSpectatorScreenModeTexturePlusEyeLayout::FSpectatorScreenModeTexturePlusEyeLayout(FVector2D InEyeRectMin,FVector2D InEyeRectMax,FVector2D InTextureRectMin,FVector2D InTextureRectMax,bool InbDrawEyeFirst,bool InbClearBlack,bool InbUseAlpha)
```

AST · строки 169–177

```
170 Инициализирует — : EyeRectMin(InEyeRectMin) , EyeRectMax(InEyeRectMax) , TextureRectMin(InTextureRectMin) , TextureRectMax(InTextureRectMax) , bDrawEyeFirst(InbDrawEyeFirst) , bUseAlpha(InbUseAlpha) , bClearBlack(InbClearBlack)
177 Пустое тело функции.
```

<a id="sym-1440565"></a>

## FSpectatorScreenModeTexturePlusEyeLayout::IsValid

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 179 · function

```
bool FSpectatorScreenModeTexturePlusEyeLayout::IsValid() const
```

AST · строки 179–212

```
181 Объявляет — bool bValid = true;
182 Если ((EyeRectMax.X <= EyeRectMin.X) || (EyeRectMax.Y <= EyeRectMin.Y))
184   Вызывает UE_LOGF(LogHMD, Warning, "SpectatorScreenModeTexturePlusEyeLayout EyeRect is invalid!  Max is not greater than Min in some dimension.")
185   Записывает в bValid значение false
187 Если ((TextureRectMax.X <= TextureRectMin.X) || (TextureRectMax.Y <= TextureRectMin.Y))
189   Вызывает UE_LOGF(LogHMD, Warning, "SpectatorScreenModeTexturePlusEyeLayout TextureRect is invalid!  Max is not greater than Min in some dimension.")
190   Записывает в bValid значение false
192 Если (EyeRectMin.X > 1.0f || EyeRectMin.X < 0.0f || EyeRectMin.Y > 1.0f || EyeRectMin.Y < 0.0f || EyeRectMax.X > 1.0f || EyeRectMax.X < 0.0f || EyeRectMax.Y > 1.0f || EyeRectMax.Y < 0.0f )
198   Вызывает UE_LOGF(LogHMD, Warning, "SpectatorScreenModeTexturePlusEyeLayout EyeRect is invalid!  All dimensions must be in 0-1 range.")
199   Записывает в bValid значение false
202 Если (TextureRectMin.X > 1.0f || TextureRectMin.X < 0.0f || TextureRectMin.Y > 1.0f || TextureRectMin.Y < 0.0f || TextureRectMax.X > 1.0f || TextureRectMax.X < 0.0f || TextureRectMax.Y > 1.0f || TextureRectMax.Y < 0.0f )
208   Вызывает UE_LOGF(LogHMD, Warning, "SpectatorScreenModeTexturePlusEyeLayout TextureRect is invalid!  All dimensions must be in 0-1 range.")
209   Записывает в bValid значение false
211 Возвращает bValid
```

<a id="sym-1440566"></a>

## FSpectatorScreenModeTexturePlusEyeLayout::GetScaledEyeRect

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 214 · function

```
FIntRect FSpectatorScreenModeTexturePlusEyeLayout::GetScaledEyeRect(int SizeX,int SizeY) const
```

AST · строки 214–217

```
216 Возвращает FIntRect(FIntRect::IntType(EyeRectMin.X * SizeX), FIntRect::IntType(EyeRectMin.Y * SizeY), FIntRect::IntType(EyeRectMax.X * SizeX), FIntRect::IntType(EyeRectMax.Y * SizeY))
```

<a id="sym-1440567"></a>

## FSpectatorScreenModeTexturePlusEyeLayout::GetScaledTextureRect

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 219 · function

```
FIntRect FSpectatorScreenModeTexturePlusEyeLayout::GetScaledTextureRect(int SizeX,int SizeY) const
```

AST · строки 219–222

```
221 Возвращает FIntRect(FIntRect::IntType(TextureRectMin.X * SizeX), FIntRect::IntType(TextureRectMin.Y * SizeY), FIntRect::IntType(TextureRectMax.X * SizeX), FIntRect::IntType(TextureRectMax.Y * SizeY))
```

<a id="sym-1440568"></a>

## UHandKeypointConversion::Conv_HandKeypointToInt32

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 299 · function

```
int32 UHandKeypointConversion::Conv_HandKeypointToInt32(EHandKeypoint input)
```

AST · строки 299–302

```
301 Возвращает static_cast<int32>(input)
```

<a id="sym-1440569"></a>

## FXRHMDData::GENERATED_USTRUCT_BODY

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 343 · prototype

```
FXRHMDData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1440570"></a>

## FXRMotionControllerState::GENERATED_USTRUCT_BODY

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 364 · prototype

```
FXRMotionControllerState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1440571"></a>

## FXRHandTrackingState::GENERATED_USTRUCT_BODY

Source/Runtime/HeadMountedDisplay/Public/HeadMountedDisplayTypes.h, строка 403 · prototype

```
FXRHandTrackingState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1440572"></a>

## IHandTracker::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 22 · function

```
FName IHandTracker::GetModularFeatureName()
```

AST · строки 22–26

```
24 Объявляет — static FName FeatureName = FName("HandTracker");
25 Возвращает FeatureName
```

<a id="sym-1440573"></a>

## IHandTracker::GetHandTrackerDeviceTypeName

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 33 · prototype

```
FName IHandTracker::GetHandTrackerDeviceTypeName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440574"></a>

## IHandTracker::IsHandTrackingStateValid

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 41 · prototype

```
bool IHandTracker::IsHandTrackingStateValid() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440575"></a>

## IHandTracker::GetKeypointState

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 48 · prototype

```
bool IHandTracker::GetKeypointState(EControllerHand Hand,EHandKeypoint Keypoint,FTransform & OutTransform,float & OutRadius) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440576"></a>

## IHandTracker::GetAllKeypointStates

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 50 · prototype

```
bool IHandTracker::GetAllKeypointStates(EControllerHand Hand,TArray<FVector> & OutPositions,TArray<FQuat> & OutRotations,TArray<float> & OutRadii,bool & OutIsTracked) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440577"></a>

## IHandTracker::HasHandMeshData

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 52 · function

```
bool IHandTracker::HasHandMeshData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1440578"></a>

## IHandTracker::GetHandMeshData

Source/Runtime/HeadMountedDisplay/Public/IHandTracker.h, строка 57 · function

```
bool IHandTracker::GetHandMeshData(EControllerHand Hand,TArray<FVector> & OutVertices,TArray<FVector> & OutNormals,TArray<int32> & OutIndices,FTransform & OutHandMeshTransform) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-1440579"></a>

## FHeadMountedDisplayPassContext::FHeadMountedDisplayPassContext

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 24 · function

```
FHeadMountedDisplayPassContext::FHeadMountedDisplayPassContext(FRHICommandListImmediate & InRHICmdList,const FSceneView & InView)
```

AST · строки 24–27

```
25 Инициализирует — : RHICmdList(InRHICmdList) , View(InView)
27 Пустое тело функции.
```

<a id="sym-1440580"></a>

## IHeadMountedDisplay::IHeadMountedDisplay

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 41 · prototype

```
IHeadMountedDisplay::IHeadMountedDisplay()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440452)

<a id="sym-1440581"></a>

## IHeadMountedDisplay::IsHMDConnected

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 46 · prototype

```
bool IHeadMountedDisplay::IsHMDConnected()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440582"></a>

## IHeadMountedDisplay::IsHMDEnabled

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 51 · prototype

```
bool IHeadMountedDisplay::IsHMDEnabled() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440583"></a>

## IHeadMountedDisplay::GetHMDWornState

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 56 · function

```
EHMDWornState::Type IHeadMountedDisplay::GetHMDWornState()
```

AST · строки 56–56

```
56 Возвращает EHMDWornState::Unknown
```

<a id="sym-1440584"></a>

## IHeadMountedDisplay::EnableHMD

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 61 · prototype

```
void IHeadMountedDisplay::EnableHMD(bool bEnable=true)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440585"></a>

## IHeadMountedDisplay::GetHMDName

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 66 · prototype

```
FName IHeadMountedDisplay::GetHMDName() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440586"></a>

## IHeadMountedDisplay::MonitorInfo::MonitorInfo

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 77 · function

```
IHeadMountedDisplay::MonitorInfo::MonitorInfo()
```

AST · строки 77–86

```
77 Инициализирует — : MonitorId(0) , DesktopX(0) , DesktopY(0) , ResolutionX(0) , ResolutionY(0) , WindowSizeX(0) , WindowSizeY(0) , bShouldTestResolution(false)
85 Пустое тело функции.
```

<a id="sym-1440587"></a>

## IHeadMountedDisplay::GetHMDMonitorInfo

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 93 · prototype

```
bool IHeadMountedDisplay::GetHMDMonitorInfo(MonitorInfo &)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440588"></a>

## IHeadMountedDisplay::GetFieldOfView

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 98 · prototype

```
void IHeadMountedDisplay::GetFieldOfView(float & InOutHFOVInDegrees,float & InOutVFOVInDegrees) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440589"></a>

## IHeadMountedDisplay::SetClippingPlanes

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 106 · function

```
void IHeadMountedDisplay::SetClippingPlanes(float NCP,float FCP)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1440590"></a>

## IHeadMountedDisplay::GetEyeRenderParams_RenderThread

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 111 · function

```
void IHeadMountedDisplay::GetEyeRenderParams_RenderThread(const struct FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1440591"></a>

## IHeadMountedDisplay::SetInterpupillaryDistance

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 116 · prototype

```
void IHeadMountedDisplay::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440592"></a>

## IHeadMountedDisplay::GetInterpupillaryDistance

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 117 · prototype

```
float IHeadMountedDisplay::GetInterpupillaryDistance() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440593"></a>

## IHeadMountedDisplay::GetHMDDistortionEnabled

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 122 · prototype

```
bool IHeadMountedDisplay::GetHMDDistortionEnabled(EShadingPath ShadingPath) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440594"></a>

## IHeadMountedDisplay::IsSpectatorScreenActive

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 125 · function

```
bool IHeadMountedDisplay::IsSpectatorScreenActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-1440595"></a>

## IHeadMountedDisplay::GetSpectatorScreenController

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 131 · function

```
class:ISpectatorScreenController * IHeadMountedDisplay::GetSpectatorScreenController()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 131–131

```
131 Возвращает nullptr
```

<a id="sym-1440596"></a>

## IHeadMountedDisplay::GetSpectatorScreenController

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 132 · function

```
class:ISpectatorScreenController const * IHeadMountedDisplay::GetSpectatorScreenController() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–132

```
132 Возвращает nullptr
```

<a id="sym-1440597"></a>

## IHeadMountedDisplay::CreateHMDPostProcessPass_RenderThread

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 137 · function

```
void IHeadMountedDisplay::CreateHMDPostProcessPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const struct FHMDDistortionInputs & Inputs,struct FScreenPassTexture & OutPass) const
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1440598"></a>

## IHeadMountedDisplay::GetPixelDenity

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 144 · function

```
float IHeadMountedDisplay::GetPixelDenity() const
```

AST · строки 144–144

```
144 Вызывает check(IsInGameThread() || IsInRenderingThread())
144 Возвращает 1.0f
```

<a id="sym-1440599"></a>

## IHeadMountedDisplay::SetPixelDensity

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 149 · function

```
void IHeadMountedDisplay::SetPixelDensity(const float NewDensity)
```

Границы Ctags · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1440600"></a>

## IHeadMountedDisplay::GetIdealRenderTargetSize

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 154 · function

```
FIntPoint IHeadMountedDisplay::GetIdealRenderTargetSize() const
```

AST · строки 154–154

```
154 Вызывает check(IsInGameThread() || IsInRenderingThread())
154 Возвращает FIntPoint()
```

<a id="sym-1440601"></a>

## IHeadMountedDisplay::GetIdealDebugCanvasRenderTargetSize

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 159 · function

```
FIntPoint IHeadMountedDisplay::GetIdealDebugCanvasRenderTargetSize() const
```

Возвращает результат FIntPoint с аргументами 1024, 1024. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает FIntPoint(1024, 1024)
```

<a id="sym-1440602"></a>

## IHeadMountedDisplay::GetDistortionScalingFactor

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 164 · function

```
float IHeadMountedDisplay::GetDistortionScalingFactor() const
```

AST · строки 164–164

```
164 Возвращает 0
```

<a id="sym-1440603"></a>

## IHeadMountedDisplay::GetLensCenterOffset

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 169 · function

```
float IHeadMountedDisplay::GetLensCenterOffset() const
```

AST · строки 169–169

```
169 Возвращает 0
```

<a id="sym-1440604"></a>

## IHeadMountedDisplay::GetDistortionWarpValues

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 174 · function

```
void IHeadMountedDisplay::GetDistortionWarpValues(FVector4 & K) const
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1440605"></a>

## IHeadMountedDisplay::IsChromaAbCorrectionEnabled

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 179 · prototype

```
bool IHeadMountedDisplay::IsChromaAbCorrectionEnabled() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440606"></a>

## IHeadMountedDisplay::GetChromaAbCorrectionValues

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 185 · function

```
bool IHeadMountedDisplay::GetChromaAbCorrectionValues(FVector4 & K) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–185

```
185 Возвращает false
```

<a id="sym-1440607"></a>

## IHeadMountedDisplay::HasHiddenAreaMesh

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 190 · function

```
bool IHeadMountedDisplay::HasHiddenAreaMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-1440608"></a>

## IHeadMountedDisplay::HasVisibleAreaMesh

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 195 · function

```
bool IHeadMountedDisplay::HasVisibleAreaMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-1440609"></a>

## IHeadMountedDisplay::DrawHiddenAreaMesh

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 201 · function

```
void IHeadMountedDisplay::DrawHiddenAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex) const
```

Границы Ctags · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1440610"></a>

## IHeadMountedDisplay::DrawHiddenAreaMesh

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 208 · function

```
void IHeadMountedDisplay::DrawHiddenAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex,int32 InstanceCount) const
```

Границы Ctags · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1440611"></a>

## IHeadMountedDisplay::DrawVisibleAreaMesh

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 214 · function

```
void IHeadMountedDisplay::DrawVisibleAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex) const
```

Границы Ctags · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1440612"></a>

## IHeadMountedDisplay::DrawVisibleAreaMesh

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 221 · function

```
void IHeadMountedDisplay::DrawVisibleAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex,int32 InstanceCount) const
```

Границы Ctags · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1440613"></a>

## IHeadMountedDisplay::DrawDistortionMesh_RenderThread

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 223 · function

```
void IHeadMountedDisplay::DrawDistortionMesh_RenderThread(struct FHeadMountedDisplayPassContext & Context,const FIntPoint & TextureSize)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1440614"></a>

## IHeadMountedDisplay::UpdateScreenSettings

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 230 · function

```
void IHeadMountedDisplay::UpdateScreenSettings(const class FViewport * InViewport)
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-1440615"></a>

## IHeadMountedDisplay::GetDistortionTextureLeft

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 236 · function

```
FTexture * IHeadMountedDisplay::GetDistortionTextureLeft() const
```

AST · строки 236–236

```
236 Возвращает NULL
```

<a id="sym-1440616"></a>

## IHeadMountedDisplay::GetDistortionTextureRight

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 237 · function

```
FTexture * IHeadMountedDisplay::GetDistortionTextureRight() const
```

AST · строки 237–237

```
237 Возвращает NULL
```

<a id="sym-1440617"></a>

## IHeadMountedDisplay::GetTextureOffsetLeft

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 238 · function

```
FVector2D IHeadMountedDisplay::GetTextureOffsetLeft() const
```

AST · строки 238–238

```
238 Возвращает FVector2D::ZeroVector
```

<a id="sym-1440618"></a>

## IHeadMountedDisplay::GetTextureOffsetRight

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 239 · function

```
FVector2D IHeadMountedDisplay::GetTextureOffsetRight() const
```

AST · строки 239–239

```
239 Возвращает FVector2D::ZeroVector
```

<a id="sym-1440619"></a>

## IHeadMountedDisplay::GetTextureScaleLeft

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 240 · function

```
FVector2D IHeadMountedDisplay::GetTextureScaleLeft() const
```

AST · строки 240–240

```
240 Возвращает FVector2D::ZeroVector
```

<a id="sym-1440620"></a>

## IHeadMountedDisplay::GetTextureScaleRight

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 241 · function

```
FVector2D IHeadMountedDisplay::GetTextureScaleRight() const
```

AST · строки 241–241

```
241 Возвращает FVector2D::ZeroVector
```

<a id="sym-1440621"></a>

## IHeadMountedDisplay::GetRedDistortionParameters

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 242 · function

```
const float * IHeadMountedDisplay::GetRedDistortionParameters() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-1440622"></a>

## IHeadMountedDisplay::GetGreenDistortionParameters

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 243 · function

```
const float * IHeadMountedDisplay::GetGreenDistortionParameters() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 243–243

```
243 Возвращает nullptr
```

<a id="sym-1440623"></a>

## IHeadMountedDisplay::GetBlueDistortionParameters

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 244 · function

```
const float * IHeadMountedDisplay::GetBlueDistortionParameters() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 244–244

```
244 Возвращает nullptr
```

<a id="sym-1440624"></a>

## IHeadMountedDisplay::NeedsUpscalePostProcessPass

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 246 · function

```
bool IHeadMountedDisplay::NeedsUpscalePostProcessPass()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–246

```
246 Возвращает false
```

<a id="sym-1440625"></a>

## IHeadMountedDisplay::RecordAnalytics

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 251 · function

```
void IHeadMountedDisplay::RecordAnalytics()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-1440626"></a>

## IHeadMountedDisplay::DoesAppUseVRFocus

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 258 · prototype

```
bool IHeadMountedDisplay::DoesAppUseVRFocus() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440453)

Комментарий исходника

```
Returns true, if the App is using VR focus. This means that the app may handle lifecycle events differently from
the regular desktop apps. In this case, FCoreDelegates::ApplicationWillEnterBackgroundDelegate and FCoreDelegates::ApplicationHasEnteredForegroundDelegate
reflect the state of VR focus (either the app should be rendered in HMD or not).
```

<a id="sym-1440627"></a>

## IHeadMountedDisplay::DoesAppHaveVRFocus

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 263 · prototype

```
bool IHeadMountedDisplay::DoesAppHaveVRFocus() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440454)

Комментарий исходника

```
Returns true, if the app has VR focus, meaning if it is rendered in the HMD.
```

<a id="sym-1440628"></a>

## IHeadMountedDisplay::IsRenderingPaused

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 268 · function

```
bool IHeadMountedDisplay::IsRenderingPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-1440629"></a>

## IHeadMountedDisplay::SetColorScaleAndBias

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplay.h, строка 273 · function

```
bool IHeadMountedDisplay::SetColorScaleAndBias(FLinearColor ColorScale,FLinearColor ColorBias)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–273

```
273 Возвращает false
```

<a id="sym-1440630"></a>

## IHeadMountedDisplayModule::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 21 · function

```
FName IHeadMountedDisplayModule::GetModularFeatureName()
```

AST · строки 21–25

```
23 Объявляет — static FName HMDFeatureName = FName("HMD");
24 Возвращает HMDFeatureName
```

<a id="sym-1440631"></a>

## IHeadMountedDisplayModule::GetModuleKeyName

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 28 · prototype

```
FString IHeadMountedDisplayModule::GetModuleKeyName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440632"></a>

## IHeadMountedDisplayModule::GetModuleAliases

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 30 · function

```
void IHeadMountedDisplayModule::GetModuleAliases(TArray<FString> & AliasesOut) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1440633"></a>

## IHeadMountedDisplayModule::GetModulePriority

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 33 · function

```
float IHeadMountedDisplayModule::GetModulePriority() const
```

AST · строки 33–59

```
35 Объявляет — TArray<FString> ModuleAliases;
36 Вызывает GetModuleAliases(ModuleAliases)
38 Объявляет — FString DefaultName = GetModuleKeyName();
39 Если (DefaultName.IsEmpty())
41   Вызывает ModuleAliases.Add(TEXT("Default"))
43 Иначе
47   Вызывает ModuleAliases.Add(DefaultName)
50 Объявляет — float ModulePriority = 0.f;
51 Перебор — for (const FString& KeyName : ModuleAliases)
53   Если (GConfig->GetFloat(TEXT("HMDPluginPriority"), *KeyName, ModulePriority, GEngineIni))
55     Выходит из ближайшего цикла или switch — break;
58 Возвращает ModulePriority
```

<a id="sym-1440634"></a>

## IHeadMountedDisplayModule::FCompareModulePriority::operator ()

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 64 · function

```
bool IHeadMountedDisplayModule::FCompareModulePriority::operator ()(IHeadMountedDisplayModule & A,IHeadMountedDisplayModule & B) const
```

AST · строки 64–67

```
66 Возвращает A.GetModulePriority() > B.GetModulePriority()
```

<a id="sym-1440635"></a>

## IHeadMountedDisplayModule::Get

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 75 · function

```
IHeadMountedDisplayModule & IHeadMountedDisplayModule::Get()
```

Границы Ctags · строки 75–81

```
77 Вызывает check(IsInGameThread())
78 Объявляет — TArray<IHeadMountedDisplayModule*> HMDModules = IModularFeatures::Get().GetModularFeatureImplementations<IHeadMountedDisplayModule>(GetModularFeatureName());
79 Вызывает HMDModules.Sort(FCompareModulePriority())
80 Возвращает *HMDModules[0]
```

<a id="sym-1440636"></a>

## IHeadMountedDisplayModule::IsAvailable

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 88 · function

```
bool IHeadMountedDisplayModule::IsAvailable()
```

AST · строки 88–92

```
90 Вызывает check(IsInGameThread())
91 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName())
```

<a id="sym-1440637"></a>

## IHeadMountedDisplayModule::StartupModule

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 97 · function

```
void IHeadMountedDisplayModule::StartupModule()
```

AST · строки 97–100

```
99 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-1440638"></a>

## IHeadMountedDisplayModule::PreInit

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 105 · function

```
bool IHeadMountedDisplayModule::PreInit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-1440639"></a>

## IHeadMountedDisplayModule::IsHMDConnected

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 110 · function

```
bool IHeadMountedDisplayModule::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1440640"></a>

## IHeadMountedDisplayModule::GetGraphicsAdapterLuid

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 120 · function

```
uint64 IHeadMountedDisplayModule::GetGraphicsAdapterLuid()
```

AST · строки 120–127

```
122 Ветка препроцессора — #if PLATFORM_MAC
123   Возвращает (uint64)-1
124   Ветка препроцессора — #else
125     Возвращает 0
```

<a id="sym-1440641"></a>

## IHeadMountedDisplayModule::GetAudioInputDevice

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 132 · function

```
FString IHeadMountedDisplayModule::GetAudioInputDevice()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает FString()
```

<a id="sym-1440642"></a>

## IHeadMountedDisplayModule::GetAudioOutputDevice

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 137 · function

```
FString IHeadMountedDisplayModule::GetAudioOutputDevice()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает FString()
```

<a id="sym-1440643"></a>

## IHeadMountedDisplayModule::GetDeviceSystemName

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 142 · function

```
FString IHeadMountedDisplayModule::GetDeviceSystemName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает FString()
```

<a id="sym-1440644"></a>

## IHeadMountedDisplayModule::CreateTrackingSystem

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 149 · prototype

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> IHeadMountedDisplayModule::CreateTrackingSystem()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440645"></a>

## IHeadMountedDisplayModule::GetVulkanExtensions

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 155 · function

```
TSharedPtr<IHeadMountedDisplayVulkanExtensions,ESPMode::ThreadSafe> IHeadMountedDisplayModule::GetVulkanExtensions()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–155

```
155 Возвращает nullptr
```

<a id="sym-1440646"></a>

## IHeadMountedDisplayModule::IsStandaloneStereoOnlyDevice

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayModule.h, строка 161 · function

```
bool IHeadMountedDisplayModule::IsStandaloneStereoOnlyDevice()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-1440647"></a>

## IHeadMountedDisplayVulkanExtensions::GetVulkanInstanceExtensionsRequired

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayVulkanExtensions.h, строка 15 · prototype

```
bool IHeadMountedDisplayVulkanExtensions::GetVulkanInstanceExtensionsRequired(TArray<const ANSICHAR * > & Out)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440648"></a>

## IHeadMountedDisplayVulkanExtensions::GetVulkanDeviceExtensionsRequired

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayVulkanExtensions.h, строка 16 · prototype

```
bool IHeadMountedDisplayVulkanExtensions::GetVulkanDeviceExtensionsRequired(struct VkPhysicalDevice_T * pPhysicalDevice,TArray<const ANSICHAR * > & Out)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440649"></a>

## IHeadMountedDisplayVulkanExtensions::ShouldDisableVulkanVSync

Source/Runtime/HeadMountedDisplay/Public/IHeadMountedDisplayVulkanExtensions.h, строка 22 · prototype

```
bool IHeadMountedDisplayVulkanExtensions::ShouldDisableVulkanVSync() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440460)

Комментарий исходника

```
If true and VK_PRESENT_MODE_MAILBOX_KHR is not available, VK_PRESENT_MODE_IMMEDIATE_KHR will be preferred over VK_PRESENT_MODE_FIFO_KHR
when creating the swap chain for the spectator window.
```

<a id="sym-1440650"></a>

## IXRSystemIdentifier::GetSystemName

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 22 · prototype

```
FName IXRSystemIdentifier::GetSystemName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440651"></a>

## IIdentifiableXRDevice::GetSystemDeviceId

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 45 · prototype

```
int32 IIdentifiableXRDevice::GetSystemDeviceId() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440652"></a>

## GetTypeHash

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 48 · function

```
uint32 GetTypeHash(const IIdentifiableXRDevice & XRDevice)
```

AST · строки 48–53

```
50 Объявляет — const uint32 DomainHash = GetTypeHash(XRDevice.GetSystemName());
51 Объявляет — const uint32 DeviceHash = GetTypeHash(XRDevice.GetSystemDeviceId());
52 Возвращает HashCombine(DomainHash, DeviceHash)
```

<a id="sym-1440653"></a>

## FXRDeviceId::FXRDeviceId

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 62 · prototype

```
FXRDeviceId::FXRDeviceId()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440461)

<a id="sym-1440654"></a>

## FXRDeviceId::FXRDeviceId

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 63 · prototype

```
FXRDeviceId::FXRDeviceId(IIdentifiableXRDevice * DeviceId)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440462)

<a id="sym-1440655"></a>

## FXRDeviceId::FXRDeviceId

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 64 · prototype

```
FXRDeviceId::FXRDeviceId(IXRSystemIdentifier * OwningSystem,const int32 DeviceId)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440463)

<a id="sym-1440656"></a>

## FXRDeviceId::IsOwnedBy

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 66 · prototype

```
bool FXRDeviceId::IsOwnedBy(IXRSystemIdentifier * XRSystem) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440464)

<a id="sym-1440657"></a>

## FXRDeviceId::Clear

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 67 · prototype

```
void FXRDeviceId::Clear()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440465)

<a id="sym-1440658"></a>

## FXRDeviceId::IsSet

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 69 · function

```
bool FXRDeviceId::IsSet() const
```

AST · строки 69–74

```
73 Возвращает !SystemName.IsNone()
```

<a id="sym-1440659"></a>

## FXRDeviceId::operator ==

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 76 · prototype

```
bool FXRDeviceId::operator ==(const FXRDeviceId & Rhs) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440466)

<a id="sym-1440660"></a>

## FXRDeviceId::operator ==

Source/Runtime/HeadMountedDisplay/Public/IIdentifiableXRDevice.h, строка 77 · prototype

```
bool FXRDeviceId::operator ==(const IIdentifiableXRDevice * Rhs) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440467)

<a id="sym-1440661"></a>

## FMotionControllerSource::FMotionControllerSource

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 34 · function

```
FMotionControllerSource::FMotionControllerSource(FName InSourceName=NAME_None)
```

AST · строки 34–36

```
35 Инициализирует — : SourceName(InSourceName)
36 Пустое тело функции.
```

<a id="sym-1440662"></a>

## IMotionController::~IMotionController

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 50 · prototype

```
IMotionController::~IMotionController()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440663"></a>

## IMotionController::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 53 · function

```
FName IMotionController::GetModularFeatureName()
```

AST · строки 53–56

```
55 Возвращает FeatureName
```

<a id="sym-1440664"></a>

## IMotionController::GetMotionControllerDeviceTypeName

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 63 · prototype

```
FName IMotionController::GetMotionControllerDeviceTypeName() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440665"></a>

## IMotionController::GetControllerOrientationAndPosition

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 76 · prototype

```
bool IMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440666"></a>

## IMotionController::GetControllerOrientationAndPosition

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 95 · prototype

```
bool IMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440667"></a>

## IMotionController::GetControllerOrientationAndPositionForTime

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 117 · prototype

```
bool IMotionController::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440668"></a>

## IMotionController::AngularVelocityAsAxisAndLengthToRotator

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 119 · function

```
FRotator IMotionController::AngularVelocityAsAxisAndLengthToRotator(const FVector AngularVelocityAsAxisAndLength)
```

AST · строки 119–125

```
121 Объявляет — FVector Direction;
122 Объявляет — double Angle;
123 Вызывает AngularVelocityAsAxisAndLength.ToDirectionAndLength(Direction, Angle)
124 Возвращает FQuat(Direction, 1.0).Rotator() * Angle
```

<a id="sym-1440669"></a>

## IMotionController::GetControllerTrackingStatus

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 132 · prototype

```
ETrackingStatus IMotionController::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440670"></a>

## IMotionController::EnumerateSources

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 139 · prototype

```
void IMotionController::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440671"></a>

## IMotionController::GetCustomParameterValue

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 150 · prototype

```
float IMotionController::GetCustomParameterValue(const FName MotionSource,FName ParameterName,bool & bOutValueFound) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440672"></a>

## IMotionController::GetHandJointPosition

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 152 · prototype

```
bool IMotionController::GetHandJointPosition(const FName MotionSource,int jointIndex,FVector & OutPosition) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440673"></a>

## IMotionController::SetEnhancedInputUserSettings

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 162 · function

```
bool IMotionController::SetEnhancedInputUserSettings(TObjectPtr<class UEnhancedInputUserSettings> InputSettings=nullptr)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–162

```
162 Возвращает true
```

<a id="sym-1440674"></a>

## IMotionController::AttachInputMappingContexts

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 172 · function

```
bool IMotionController::AttachInputMappingContexts(const TSet<TObjectPtr<class UInputMappingContext>> & InputMappingContexts)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-1440675"></a>

## IMotionController::GetHandEnumForSourceName

Source/Runtime/HeadMountedDisplay/Public/IMotionController.h, строка 180 · prototype

```
bool IMotionController::GetHandEnumForSourceName(const FName Source,EControllerHand & OutHand)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440468)

<a id="sym-1440676"></a>

## IMotionTrackingSystemManagement::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 20 · function

```
FName IMotionTrackingSystemManagement::GetModularFeatureName()
```

AST · строки 20–24

```
22 Объявляет — static FName FeatureName = FName("MotionTrackingSystemManagement");
23 Возвращает FeatureName
```

<a id="sym-1440677"></a>

## IMotionTrackingSystemManagement::SetIsControllerMotionTrackingEnabledByDefault

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 31 · prototype

```
void IMotionTrackingSystemManagement::SetIsControllerMotionTrackingEnabledByDefault(bool Enable)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440678"></a>

## IMotionTrackingSystemManagement::GetMaximumMotionTrackedControllerCount

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 38 · prototype

```
int32 IMotionTrackingSystemManagement::GetMaximumMotionTrackedControllerCount() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440679"></a>

## IMotionTrackingSystemManagement::GetMotionTrackingEnabledControllerCount

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 45 · prototype

```
int32 IMotionTrackingSystemManagement::GetMotionTrackingEnabledControllerCount() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440680"></a>

## IMotionTrackingSystemManagement::IsMotionTrackingEnabledForDevice

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 55 · prototype

```
bool IMotionTrackingSystemManagement::IsMotionTrackingEnabledForDevice(const int32 ControllerIndex,const EControllerHand DeviceHand) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440681"></a>

## IMotionTrackingSystemManagement::EnableMotionTrackingOfDevice

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 65 · prototype

```
bool IMotionTrackingSystemManagement::EnableMotionTrackingOfDevice(const int32 ControllerIndex,const EControllerHand DeviceHand)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440682"></a>

## IMotionTrackingSystemManagement::DisableMotionTrackingOfDevice

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 73 · prototype

```
void IMotionTrackingSystemManagement::DisableMotionTrackingOfDevice(const int32 ControllerIndex,const EControllerHand DeviceHand)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440683"></a>

## IMotionTrackingSystemManagement::DisableMotionTrackingOfAllControllers

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 78 · prototype

```
void IMotionTrackingSystemManagement::DisableMotionTrackingOfAllControllers()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440684"></a>

## IMotionTrackingSystemManagement::DisableMotionTrackingOfControllersForPlayer

Source/Runtime/HeadMountedDisplay/Public/IMotionTrackingSystemManagement.h, строка 85 · prototype

```
void IMotionTrackingSystemManagement::DisableMotionTrackingOfControllersForPlayer(int32 PlayerIndex)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440685"></a>

## ISpectatorScreenController::~ISpectatorScreenController

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 22 · prototype

```
ISpectatorScreenController::~ISpectatorScreenController()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440686"></a>

## ISpectatorScreenController::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 24 · function

```
FName ISpectatorScreenController::GetModularFeatureName()
```

AST · строки 24–28

```
26 Объявляет — static FName FeatureName = FName("SpectatorScreenController");
27 Возвращает FeatureName
```

<a id="sym-1440687"></a>

## ISpectatorScreenController::SetSpectatorScreenMode

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 34 · prototype

```
void ISpectatorScreenController::SetSpectatorScreenMode(ESpectatorScreenMode Mode)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440688"></a>

## ISpectatorScreenController::GetSpectatorScreenMode

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 36 · prototype

```
ESpectatorScreenMode ISpectatorScreenController::GetSpectatorScreenMode() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440689"></a>

## ISpectatorScreenController::SetSpectatorScreenTexture

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 42 · prototype

```
void ISpectatorScreenController::SetSpectatorScreenTexture(UTexture * InTexture)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440690"></a>

## ISpectatorScreenController::GetSpectatorScreenTexture

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 47 · function

```
UTexture * ISpectatorScreenController::GetSpectatorScreenTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-1440691"></a>

## ISpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout

Source/Runtime/HeadMountedDisplay/Public/ISpectatorScreenController.h, строка 58 · prototype

```
void ISpectatorScreenController::SetSpectatorScreenModeTexturePlusEyeLayout(const FSpectatorScreenModeTexturePlusEyeLayout & Layout)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440692"></a>

## IXRCamera::IXRCamera

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 24 · function

```
IXRCamera::IXRCamera()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1440693"></a>

## IXRCamera::UseImplicitHMDPosition

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 29 · prototype

```
void IXRCamera::UseImplicitHMDPosition(bool bInImplicitHMDPosition)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440694"></a>

## IXRCamera::GetUseImplicitHMDPosition

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 34 · prototype

```
bool IXRCamera::GetUseImplicitHMDPosition() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440695"></a>

## IXRCamera::ApplyHMDRotation

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 41 · prototype

```
void IXRCamera::ApplyHMDRotation(APlayerController * PC,FRotator & ViewRotation)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440696"></a>

## IXRCamera::UpdatePlayerCamera

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 46 · prototype

```
bool IXRCamera::UpdatePlayerCamera(FQuat & CurrentOrientation,FVector & CurrentPosition,float DeltaTime)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440697"></a>

## IXRCamera::OverrideFOV

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 51 · prototype

```
void IXRCamera::OverrideFOV(float & InOutFOV)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440698"></a>

## IXRCamera::SetupLateUpdate

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 54 · prototype

```
void IXRCamera::SetupLateUpdate(const FTransform & ParentToWorld,USceneComponent * Component,bool bSkipLateUpdate)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440699"></a>

## IXRCamera::CalculateStereoCameraOffset

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 60 · prototype

```
void IXRCamera::CalculateStereoCameraOffset(const int32 ViewIndex,FRotator & ViewRotation,FVector & ViewLocation)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440700"></a>

## IXRCamera::GetPassthroughCameraUVs_RenderThread

Source/Runtime/HeadMountedDisplay/Public/IXRCamera.h, строка 69 · function

```
bool IXRCamera::GetPassthroughCameraUVs_RenderThread(TArray<FVector2D> & OutUVs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1440701"></a>

## IXRLoadingScreen::~IXRLoadingScreen

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 21 · prototype

```
IXRLoadingScreen::~IXRLoadingScreen()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440702"></a>

## IXRLoadingScreen::FSplashDesc::FSplashDesc

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 31 · prototype

```
IXRLoadingScreen::FSplashDesc::FSplashDesc()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440703"></a>

## IXRLoadingScreen::FSplashDesc::FSplashDesc

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 32 · prototype

```
IXRLoadingScreen::FSplashDesc::FSplashDesc(const FSplashDesc &)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440704"></a>

## IXRLoadingScreen::FSplashDesc::FSplashDesc

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 33 · prototype

```
IXRLoadingScreen::FSplashDesc::FSplashDesc(FSplashDesc &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440705"></a>

## IXRLoadingScreen::FSplashDesc::operator =

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 34 · prototype

```
FSplashDesc & IXRLoadingScreen::FSplashDesc::operator =(const FSplashDesc &)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1440706"></a>

## IXRLoadingScreen::FSplashDesc::operator =

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 35 · prototype

```
FSplashDesc & IXRLoadingScreen::FSplashDesc::operator =(FSplashDesc &&)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1440707"></a>

## IXRLoadingScreen::ClearSplashes

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 69 · prototype

```
void IXRLoadingScreen::ClearSplashes()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440708"></a>

## IXRLoadingScreen::AddSplash

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 76 · prototype

```
void IXRLoadingScreen::AddSplash(const FSplashDesc & Splash)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440709"></a>

## IXRLoadingScreen::ShowLoadingScreen

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 82 · prototype

```
void IXRLoadingScreen::ShowLoadingScreen()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440710"></a>

## IXRLoadingScreen::HideLoadingScreen

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 87 · prototype

```
void IXRLoadingScreen::HideLoadingScreen()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440711"></a>

## IXRLoadingScreen::IsShown

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 92 · prototype

```
bool IXRLoadingScreen::IsShown() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440712"></a>

## IXRLoadingScreen::IsPlayingLoadingMovie

Source/Runtime/HeadMountedDisplay/Public/IXRLoadingScreen.h, строка 97 · prototype

```
bool IXRLoadingScreen::IsPlayingLoadingMovie() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440713"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/HeadMountedDisplay/Public/IXRSystemAssets.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FXRComponentLoadComplete,UPrimitiveComponent *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FXRComponentLoadComplete,UPrimitiveComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1440714"></a>

## IXRSystemAssets::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/IXRSystemAssets.h, строка 19 · function

```
FName IXRSystemAssets::GetModularFeatureName()
```

AST · строки 19–23

```
21 Объявляет — static FName FeatureName = FName("XRSystemAssets");
22 Возвращает FeatureName
```

<a id="sym-1440715"></a>

## IXRSystemAssets::EnumerateRenderableDevices

Source/Runtime/HeadMountedDisplay/Public/IXRSystemAssets.h, строка 38 · prototype

```
bool IXRSystemAssets::EnumerateRenderableDevices(TArray<int32> & DeviceListOut)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440716"></a>

## IXRSystemAssets::GetDeviceId

Source/Runtime/HeadMountedDisplay/Public/IXRSystemAssets.h, строка 58 · prototype

```
int32 IXRSystemAssets::GetDeviceId(EControllerHand ControllerHand)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440717"></a>

## IXRSystemAssets::CreateRenderComponent

Source/Runtime/HeadMountedDisplay/Public/IXRSystemAssets.h, строка 77 · prototype

```
UPrimitiveComponent * IXRSystemAssets::CreateRenderComponent(const int32 DeviceId,AActor * Owner,EObjectFlags Flags,const bool bForceSynchronous=false,const FXRComponentLoadComplete & OnLoadComplete=FXRComponentLoadComplete ())
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440718"></a>

## IXRTrackingSystem::GetModularFeatureName

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 49 · function

```
FName IXRTrackingSystem::GetModularFeatureName()
```

AST · строки 49–53

```
51 Объявляет — static const FName FeatureName = FName("XRTrackingSystem");
52 Возвращает FeatureName
```

<a id="sym-1440719"></a>

## IXRTrackingSystem::GetVersionString

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 58 · prototype

```
FString IXRTrackingSystem::GetVersionString() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440720"></a>

## IXRTrackingSystem::GetXRSystemFlags

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 63 · prototype

```
int32 IXRTrackingSystem::GetXRSystemFlags() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440721"></a>

## IXRTrackingSystem::DoesSupportPositionalTracking

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 75 · prototype

```
bool IXRTrackingSystem::DoesSupportPositionalTracking() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440722"></a>

## IXRTrackingSystem::DoesSupportLateUpdate

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 84 · function

```
bool IXRTrackingSystem::DoesSupportLateUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1440723"></a>

## IXRTrackingSystem::DoesSupportLateProjectionUpdate

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 93 · function

```
bool IXRTrackingSystem::DoesSupportLateProjectionUpdate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-1440724"></a>

## IXRTrackingSystem::HasValidTrackingPosition

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 98 · prototype

```
bool IXRTrackingSystem::HasValidTrackingPosition()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440725"></a>

## IXRTrackingSystem::EnumerateTrackedDevices

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 106 · prototype

```
bool IXRTrackingSystem::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440726"></a>

## IXRTrackingSystem::CountTrackedDevices

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 113 · prototype

```
uint32 IXRTrackingSystem::CountTrackedDevices(EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440727"></a>

## IXRTrackingSystem::IsTracking

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 120 · prototype

```
bool IXRTrackingSystem::IsTracking(int32 DeviceId)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440728"></a>

## IXRTrackingSystem::GetCurrentPose

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 132 · prototype

```
bool IXRTrackingSystem::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440729"></a>

## IXRTrackingSystem::GetRelativeEyePose

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 144 · prototype

```
bool IXRTrackingSystem::GetRelativeEyePose(int32 DeviceId,int32 ViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440730"></a>

## IXRTrackingSystem::GetTrackingSensorProperties

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 154 · prototype

```
bool IXRTrackingSystem::GetTrackingSensorProperties(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition,FXRSensorProperties & OutSensorProperties)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440731"></a>

## IXRTrackingSystem::GetTrackedDeviceType

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 161 · prototype

```
EXRTrackedDeviceType IXRTrackingSystem::GetTrackedDeviceType(int32 DeviceId) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440732"></a>

## IXRTrackingSystem::GetTrackedDevicePropertySerialNumber

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 168 · prototype

```
FString IXRTrackingSystem::GetTrackedDevicePropertySerialNumber(int32 DeviceId)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440733"></a>

## IXRTrackingSystem::SetTrackingOrigin

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 173 · prototype

```
void IXRTrackingSystem::SetTrackingOrigin(EHMDTrackingOrigin::Type NewOrigin)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440734"></a>

## IXRTrackingSystem::GetTrackingOrigin

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 178 · prototype

```
EHMDTrackingOrigin::Type IXRTrackingSystem::GetTrackingOrigin() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440735"></a>

## IXRTrackingSystem::GetTrackingToWorldTransform

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 184 · prototype

```
FTransform IXRTrackingSystem::GetTrackingToWorldTransform() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440736"></a>

## IXRTrackingSystem::GetWorldToMetersScale

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 191 · prototype

```
float IXRTrackingSystem::GetWorldToMetersScale() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440737"></a>

## IXRTrackingSystem::GetFloorToEyeTrackingTransform

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 201 · prototype

```
bool IXRTrackingSystem::GetFloorToEyeTrackingTransform(FTransform & OutFloorToEye) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440738"></a>

## IXRTrackingSystem::UpdateTrackingToWorldTransform

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 208 · prototype

```
void IXRTrackingSystem::UpdateTrackingToWorldTransform(const FTransform & TrackingToWorldOverride)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440739"></a>

## IXRTrackingSystem::GetAudioListenerOffset

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 215 · function

```
FVector IXRTrackingSystem::GetAudioListenerOffset(int32 DeviceId=HMDDeviceId) const
```

AST · строки 215–215

```
215 Возвращает FVector::ZeroVector
```

<a id="sym-1440740"></a>

## IXRTrackingSystem::ResetOrientationAndPosition

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 223 · prototype

```
void IXRTrackingSystem::ResetOrientationAndPosition(float Yaw=0.f)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440741"></a>

## IXRTrackingSystem::ResetOrientation

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 230 · function

```
void IXRTrackingSystem::ResetOrientation(float Yaw=0.f)
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-1440742"></a>

## IXRTrackingSystem::ResetPosition

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 235 · function

```
void IXRTrackingSystem::ResetPosition()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1440743"></a>

## IXRTrackingSystem::SetBaseRotation

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 243 · function

```
void IXRTrackingSystem::SetBaseRotation(const FRotator & BaseRot)
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1440744"></a>

## IXRTrackingSystem::GetBaseRotation

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 248 · function

```
FRotator IXRTrackingSystem::GetBaseRotation() const
```

AST · строки 248–248

```
248 Возвращает FRotator::ZeroRotator
```

<a id="sym-1440745"></a>

## IXRTrackingSystem::SetBaseOrientation

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 256 · function

```
void IXRTrackingSystem::SetBaseOrientation(const FQuat & BaseOrient)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1440746"></a>

## IXRTrackingSystem::GetBaseOrientation

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 261 · function

```
FQuat IXRTrackingSystem::GetBaseOrientation() const
```

AST · строки 261–261

```
261 Возвращает FQuat::Identity
```

<a id="sym-1440747"></a>

## IXRTrackingSystem::SetBasePosition

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 268 · function

```
void IXRTrackingSystem::SetBasePosition(const FVector & BasePosition)
```

Границы Ctags · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1440748"></a>

## IXRTrackingSystem::GetBasePosition

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 273 · function

```
FVector IXRTrackingSystem::GetBasePosition() const
```

AST · строки 273–273

```
273 Возвращает FVector::ZeroVector
```

<a id="sym-1440749"></a>

## IXRTrackingSystem::CalibrateExternalTrackingSource

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 284 · function

```
void IXRTrackingSystem::CalibrateExternalTrackingSource(const FTransform & ExternalTrackingTransform)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1440750"></a>

## IXRTrackingSystem::UpdateExternalTrackingPosition

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 294 · function

```
void IXRTrackingSystem::UpdateExternalTrackingPosition(const FTransform & ExternalTrackingTransform)
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1440751"></a>

## IXRTrackingSystem::GetXRCamera

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 302 · prototype

```
class:TSharedPtr IXRTrackingSystem::GetXRCamera(int32 DeviceId=HMDDeviceId)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440752"></a>

## IXRTrackingSystem::GetHMDDevice

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 309 · function

```
class:IHeadMountedDisplay * IXRTrackingSystem::GetHMDDevice()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 309–309

```
309 Возвращает nullptr
```

<a id="sym-1440753"></a>

## IXRTrackingSystem::GetStereoRenderingDevice

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 317 · function

```
class:TSharedPtr IXRTrackingSystem::GetStereoRenderingDevice()
```

AST · строки 317–321

```
319 Вызывает check(GetHMDDevice() == nullptr)
320 Возвращает nullptr
```

<a id="sym-1440754"></a>

## IXRTrackingSystem::GetARCompositionComponent

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 327 · function

```
TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> IXRTrackingSystem::GetARCompositionComponent()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 327–327

```
327 Возвращает nullptr
```

<a id="sym-1440755"></a>

## IXRTrackingSystem::GetARCompositionComponent

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 328 · function

```
const TSharedPtr<const FARSupportInterface,ESPMode::ThreadSafe> IXRTrackingSystem::GetARCompositionComponent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 328–328

```
328 Возвращает nullptr
```

<a id="sym-1440756"></a>

## IXRTrackingSystem::GetLoadingScreen

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 336 · function

```
class:IXRLoadingScreen * IXRTrackingSystem::GetLoadingScreen()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 336–336

```
336 Возвращает nullptr
```

<a id="sym-1440757"></a>

## IXRTrackingSystem::IsHeadTrackingAllowed

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 344 · prototype

```
bool IXRTrackingSystem::IsHeadTrackingAllowed() const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440758"></a>

## IXRTrackingSystem::IsHeadTrackingAllowedForWorld

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 349 · prototype

```
bool IXRTrackingSystem::IsHeadTrackingAllowedForWorld(UWorld & World) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440472)

Комментарий исходника

```
Same as IsHeadTrackingAllowed, but returns false if the World is not using VR (such as with the non-VR PIE instances when using VR Preview)
```

<a id="sym-1440759"></a>

## IXRTrackingSystem::IsHeadTrackingEnforced

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 356 · function

```
bool IXRTrackingSystem::IsHeadTrackingEnforced() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 356–356

```
356 Возвращает false
```

<a id="sym-1440760"></a>

## IXRTrackingSystem::SetHeadTrackingEnforced

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 362 · function

```
void IXRTrackingSystem::SetHeadTrackingEnforced(bool bEnabled)
```

Границы Ctags · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-1440761"></a>

## IXRTrackingSystem::OnBeginPlay

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 368 · function

```
void IXRTrackingSystem::OnBeginPlay(FWorldContext & InWorldContext)
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1440762"></a>

## IXRTrackingSystem::OnEndPlay

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 373 · function

```
void IXRTrackingSystem::OnEndPlay(FWorldContext & InWorldContext)
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-1440763"></a>

## IXRTrackingSystem::OnStartGameFrame

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 378 · function

```
bool IXRTrackingSystem::OnStartGameFrame(FWorldContext & WorldContext)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 378–378

```
378 Возвращает false
```

<a id="sym-1440764"></a>

## IXRTrackingSystem::OnEndGameFrame

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 383 · function

```
bool IXRTrackingSystem::OnEndGameFrame(FWorldContext & WorldContext)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 383–383

```
383 Возвращает false
```

<a id="sym-1440765"></a>

## IXRTrackingSystem::OnBeginRendering_RenderThread

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 392 · prototype

```
void IXRTrackingSystem::OnBeginRendering_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440469)

Комментарий исходника

```
Called just before rendering the current frame on the render thread. Invoked before applying late update, so plugins that want to refresh poses on the
render thread prior to late update. Use this to perform any initializations prior to rendering.
```

<a id="sym-1440766"></a>

## IXRTrackingSystem::OnBeginRendering_GameThread

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 397 · function

```
void IXRTrackingSystem::OnBeginRendering_GameThread(FSceneViewFamily & InViewFamily)
```

AST · строки 397–397

```
397 Пустое тело функции.
```

<a id="sym-1440767"></a>

## IXRTrackingSystem::OnLateUpdateApplied_RenderThread

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 402 · prototype

```
void IXRTrackingSystem::OnLateUpdateApplied_RenderThread(FRDGBuilder & GraphBuilder,const FTransform & NewRelativeTransform)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440470)

Комментарий исходника

```
Called just after the late update on the render thread passing back the current relative transform.
```

<a id="sym-1440768"></a>

## IXRTrackingSystem::GetHMDData

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 407 · prototype

```
void IXRTrackingSystem::GetHMDData(UObject * WorldContext,FXRHMDData & HMDData)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440471)

Комментарий исходника

```
Platform Agnostic Query about HMD details
```

<a id="sym-1440769"></a>

## IXRTrackingSystem::GetMotionControllerState

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 412 · prototype

```
void IXRTrackingSystem::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType XRControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440770"></a>

## IXRTrackingSystem::GetHandTrackingState

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 413 · prototype

```
void IXRTrackingSystem::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440771"></a>

## IXRTrackingSystem::GetCurrentInteractionProfile

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 414 · prototype

```
bool IXRTrackingSystem::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440772"></a>

## IXRTrackingSystem::ConnectRemoteXRDevice

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 416 · function

```
EXRDeviceConnectionResult::Type IXRTrackingSystem::ConnectRemoteXRDevice(const FString & IpAddress,const int32 BitRate)
```

AST · строки 416–419

```
418 Возвращает EXRDeviceConnectionResult::FeatureNotSupported
```

<a id="sym-1440773"></a>

## IXRTrackingSystem::DisconnectRemoteXRDevice

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 420 · function

```
void IXRTrackingSystem::DisconnectRemoteXRDevice()
```

AST · строки 420–420

```
420 Пустое тело функции.
```

<a id="sym-1440774"></a>

## IXRTrackingSystem::GetPlayAreaBounds

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 425 · function

```
FVector2D IXRTrackingSystem::GetPlayAreaBounds(EHMDTrackingOrigin::Type Origin) const
```

AST · строки 425–425

```
425 Возвращает FVector2D::ZeroVector
```

<a id="sym-1440775"></a>

## IXRTrackingSystem::GetTrackingOriginTransform

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 430 · function

```
bool IXRTrackingSystem::GetTrackingOriginTransform(TEnumAsByte<EHMDTrackingOrigin::Type> Origin,FTransform & OutTransform) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 430–430

```
430 Возвращает false
```

<a id="sym-1440776"></a>

## IXRTrackingSystem::GetPlayAreaRect

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 435 · function

```
bool IXRTrackingSystem::GetPlayAreaRect(FTransform & OutTransform,FVector2D & OutRect) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 435–435

```
435 Возвращает false
```

<a id="sym-1440777"></a>

## IXRTrackingSystem::GetIOpenXRHMD

Source/Runtime/HeadMountedDisplay/Public/IXRTrackingSystem.h, строка 440 · function

```
IOpenXRHMD * IXRTrackingSystem::GetIOpenXRHMD()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 440–440

```
440 Возвращает nullptr
```

<a id="sym-1440778"></a>

## FLateUpdateManager::FLateUpdateManager

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 16 · function

```
FLateUpdateManager::FLateUpdateManager()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1440779"></a>

## FLateUpdateManager::~FLateUpdateManager

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 17 · prototype

```
FLateUpdateManager::~FLateUpdateManager()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440780"></a>

## FLateUpdateManager::Setup

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 20 · prototype

```
void FLateUpdateManager::Setup(const FTransform & ParentToWorld,USceneComponent * Component,bool bSkipLateUpdate)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440473)

Комментарий исходника

```
Setup state for applying the render thread late update
```

<a id="sym-1440781"></a>

## FLateUpdateManager::GetSkipLateUpdate_RenderThread

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 23 · function

```
bool FLateUpdateManager::GetSkipLateUpdate_RenderThread() const
```

AST · строки 23–23

```
23 Возвращает PipelinedUpdateStatesRendering.bSkip
```

<a id="sym-1440782"></a>

## FLateUpdateManager::Apply_RenderThread

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 26 · prototype

```
void FLateUpdateManager::Apply_RenderThread(FSceneInterface * Scene,const FTransform & OldRelativeTransform,const FTransform & NewRelativeTransform)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440475)

Комментарий исходника

```
Apply the late update delta to the cached components
```

<a id="sym-1440783"></a>

## FLateUpdateManager::GatherLateUpdatePrimitives

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 31 · prototype

```
void FLateUpdateManager::GatherLateUpdatePrimitives(USceneComponent * ParentComponent)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440477)

Комментарий исходника

```
A utility method that calls CacheSceneInfo on ParentComponent and all of its descendants
```

<a id="sym-1440784"></a>

## FLateUpdateManager::CacheSceneInfo

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 33 · prototype

```
void FLateUpdateManager::CacheSceneInfo(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440476)

Комментарий исходника

```
Generates a LateUpdatePrimitiveInfo for the given component if it has a SceneProxy and appends it to the current LateUpdatePrimitives array
```

<a id="sym-1440785"></a>

## FLateUpdateManager::FLateUpdateState::FLateUpdateState

Source/Runtime/HeadMountedDisplay/Public/LateUpdateManager.h, строка 37 · function

```
FLateUpdateManager::FLateUpdateState::FLateUpdateState()
```

AST · строки 37–40

```
38 Инициализирует — : ParentToWorld(FTransform::Identity) , bSkip(false)
40 Пустое тело функции.
```

<a id="sym-1440786"></a>

## UMotionControllerComponent::IsTracked

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 40 · function

```
bool UMotionControllerComponent::IsTracked() const
```

AST · строки 40–43

```
42 Возвращает bTracked
```

<a id="sym-1440787"></a>

## UMotionControllerComponent::SetTrackingSource

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 46 · prototype

```
void UMotionControllerComponent::SetTrackingSource(const EControllerHand NewSource)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440487)

<a id="sym-1440788"></a>

## UMotionControllerComponent::GetTrackingSource

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 49 · prototype

```
EControllerHand UMotionControllerComponent::GetTrackingSource() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440488)

<a id="sym-1440789"></a>

## UMotionControllerComponent::SetTrackingMotionSource

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 52 · prototype

```
void UMotionControllerComponent::SetTrackingMotionSource(const FName NewSource)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440489)

<a id="sym-1440790"></a>

## UMotionControllerComponent::GetTrackingMotionSource

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 54 · prototype

```
FName UMotionControllerComponent::GetTrackingMotionSource()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440482)

<a id="sym-1440791"></a>

## UMotionControllerComponent::SetAssociatedPlayerIndex

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 57 · prototype

```
void UMotionControllerComponent::SetAssociatedPlayerIndex(const int32 NewPlayer)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440490)

<a id="sym-1440792"></a>

## UMotionControllerComponent::TickComponent

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 59 · prototype

```
void UMotionControllerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440483)

<a id="sym-1440793"></a>

## UMotionControllerComponent::BeginDestroy

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 60 · prototype

```
void UMotionControllerComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440481)

<a id="sym-1440794"></a>

## UMotionControllerComponent::Serialize

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 64 · prototype

```
void UMotionControllerComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440491)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1440795"></a>

## UMotionControllerComponent::InitializeComponent

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 67 · prototype

```
void UMotionControllerComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440492)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-1440796"></a>

## UMotionControllerComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 70 · prototype

```
UMotionControllerComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FActivateVisualizationComponent,bool)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FActivateVisualizationComponent,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1440797"></a>

## UMotionControllerComponent::CreateRenderState_Concurrent

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 75 · prototype

```
void UMotionControllerComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440484)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1440798"></a>

## UMotionControllerComponent::SendRenderTransform_Concurrent

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 76 · prototype

```
void UMotionControllerComponent::SendRenderTransform_Concurrent()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440485)

<a id="sym-1440799"></a>

## UMotionControllerComponent::OnMotionControllerUpdated

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 84 · prototype

```
void UMotionControllerComponent::OnMotionControllerUpdated()
```

Явное объявление · строки 84–84

```
84 Объявляет событие UMotionControllerComponent::OnMotionControllerUpdated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1440800"></a>

## UMotionControllerComponent::GetParameterValue

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 88 · prototype

```
float UMotionControllerComponent::GetParameterValue(FName InName,bool & bValueFound)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440506)

Комментарий исходника

```
Returns the value of a custom parameter on the current in use Motion Controller (see member InUseMotionController). Only valid for the duration of OnMotionControllerUpdated
```

<a id="sym-1440801"></a>

## UMotionControllerComponent::GetHandJointPosition

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 91 · prototype

```
FVector UMotionControllerComponent::GetHandJointPosition(int jointIndex,bool & bValueFound)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440507)

<a id="sym-1440802"></a>

## UMotionControllerComponent::GetLinearVelocity

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 95 · prototype

```
bool UMotionControllerComponent::GetLinearVelocity(FVector & OutLinearVelocity) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440508)

Комментарий исходника

```
If the motion tracking system provides linear velocity at this time the vector will be that velocity in cm/s in unreal world space and the function will return true.  If velocity is unavailable it will return false.
```

<a id="sym-1440803"></a>

## UMotionControllerComponent::GetAngularVelocity

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 99 · prototype

```
bool UMotionControllerComponent::GetAngularVelocity(FRotator & OutAngularVelocity) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440509)

Комментарий исходника

```
If the motion tracking system provides angular velocity at this time OutAngularVelocity will be that velocity in deg/s in unreal world space and the function will return true. Note that it is not difficult to rotate a controller at more than 0.5 or 1 rotation per second briefly and some mathmatical operations(such as conversion to quaternion) lose rotations beyond 180 degrees or 360 degrees..  In some cases that is OK becuase the resulting final rotation is the same, but in some cases it would generate incorrect results.   If angular velocity is unavailable it will return false.
```

<a id="sym-1440804"></a>

## UMotionControllerComponent::GetLinearAcceleration

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 103 · prototype

```
bool UMotionControllerComponent::GetLinearAcceleration(FVector & OutLinearAcceleration) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440510)

Комментарий исходника

```
If the motion tracking system provides linear acceleration at this time the vector will be that acceleration in cm/(s^2) in unreal world space and the function will return true.  If acceleration is unavailable it will return false.
```

<a id="sym-1440805"></a>

## UMotionControllerComponent::PollControllerState_GameThread

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 126 · prototype

```
bool UMotionControllerComponent::PollControllerState_GameThread(FVector & Position,FRotator & Orientation,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440499)

Комментарий исходника

```
If true, the Position and Orientation args will contain the most recent controller state
```

<a id="sym-1440806"></a>

## UMotionControllerComponent::PollControllerState_RenderThread

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 127 · prototype

```
bool UMotionControllerComponent::PollControllerState_RenderThread(FVector & Position,FRotator & Orientation,float WorldToMetersScale)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440500)

<a id="sym-1440807"></a>

## UMotionControllerComponent::OnModularFeatureUnregistered

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 129 · prototype

```
void UMotionControllerComponent::OnModularFeatureUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440501)

<a id="sym-1440808"></a>

## UMotionControllerComponent::FViewExtension::FViewExtension

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 144 · prototype

```
UMotionControllerComponent::FViewExtension::FViewExtension(const FAutoRegister & AutoRegister,UMotionControllerComponent * InMotionControllerComponent)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440502)

<a id="sym-1440809"></a>

## UMotionControllerComponent::FViewExtension::~FViewExtension

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 145 · prototype

```
UMotionControllerComponent::FViewExtension::~FViewExtension()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1440810"></a>

## UMotionControllerComponent::FViewExtension::BeginRenderViewFamily

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 148 · prototype

```
void UMotionControllerComponent::FViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440503)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-1440811"></a>

## UMotionControllerComponent::FViewExtension::PreRenderViewFamily_RenderThread

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 149 · prototype

```
void UMotionControllerComponent::FViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440504)

<a id="sym-1440812"></a>

## UMotionControllerComponent::FViewExtension::GetPriority

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 150 · function

```
int32 UMotionControllerComponent::FViewExtension::GetPriority() const
```

AST · строки 150–150

```
150 Возвращает -10
```

<a id="sym-1440813"></a>

## UMotionControllerComponent::FViewExtension::IsActiveThisFrame_Internal

Source/Runtime/HeadMountedDisplay/Public/MotionControllerComponent.h, строка 151 · prototype

```
bool UMotionControllerComponent::FViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440505)

<a id="sym-1440814"></a>

## FMotionDelayService::SetEnabled

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 25 · prototype

```
void FMotionDelayService::SetEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440541)

<a id="sym-1440815"></a>

## FMotionDelayService::RegisterDelayTarget

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 26 · prototype

```
bool FMotionDelayService::RegisterDelayTarget(USceneComponent * MotionControlledComponent,const int32 PlayerIndex,const FName SourceId)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440542)

<a id="sym-1440816"></a>

## FMotionDelayService::RegisterDelayClient

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 27 · prototype

```
void FMotionDelayService::RegisterDelayClient(TSharedRef<FMotionDelayClient,ESPMode::ThreadSafe> DelayClient)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440543)

<a id="sym-1440817"></a>

## FMotionDelayClient::FMotionDelayClient

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 36 · prototype

```
FMotionDelayClient::FMotionDelayClient(const FAutoRegister & AutoRegister)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440547)

<a id="sym-1440818"></a>

## FMotionDelayClient::GetDesiredDelay

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 38 · prototype

```
uint32 FMotionDelayClient::GetDesiredDelay() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1440819"></a>

## FMotionDelayClient::GetExemptTargets

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 39 · function

```
void FMotionDelayClient::GetExemptTargets(TArray<USceneComponent * > & ExemptTargets) const
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1440820"></a>

## FMotionDelayClient::Apply_RenderThread

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 41 · prototype

```
void FMotionDelayClient::Apply_RenderThread(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440554)

<a id="sym-1440821"></a>

## FMotionDelayClient::Restore_RenderThread

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 42 · prototype

```
void FMotionDelayClient::Restore_RenderThread(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440555)

<a id="sym-1440822"></a>

## FMotionDelayClient::BeginRenderViewFamily

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 46 · prototype

```
void FMotionDelayClient::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440548)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-1440823"></a>

## FMotionDelayClient::PostRenderViewFamily_RenderThread

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 47 · prototype

```
void FMotionDelayClient::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440551)

<a id="sym-1440824"></a>

## FMotionDelayClient::GetPriority

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 48 · prototype

```
int32 FMotionDelayClient::GetPriority() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440552)

<a id="sym-1440825"></a>

## FMotionDelayClient::IsActiveThisFrame_Internal

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 49 · prototype

```
bool FMotionDelayClient::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440553)

<a id="sym-1440826"></a>

## FMotionDelayClient::FindDelayTransform

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 52 · prototype

```
bool FMotionDelayClient::FindDelayTransform(USceneComponent * Target,uint32 Delay,FTransform & TransformOut)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440556)

<a id="sym-1440827"></a>

## TCircularHistoryBuffer::TCircularHistoryBuffer

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 75 · prototype

```
TCircularHistoryBuffer::TCircularHistoryBuffer(uint32 InitialCapacity=0)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440844)

<a id="sym-1440828"></a>

## TCircularHistoryBuffer::Add

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 77 · prototype

```
ElementType & TCircularHistoryBuffer::Add(const ElementType & Element)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440845)

<a id="sym-1440829"></a>

## TCircularHistoryBuffer::Resize

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 78 · prototype

```
void TCircularHistoryBuffer::Resize(uint32 NewCapacity)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440846)

<a id="sym-1440830"></a>

## TCircularHistoryBuffer::operator []

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 86 · prototype

```
ElementType & TCircularHistoryBuffer::operator [](uint32 Index)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440847)

Комментарий исходника

```
NOTE: Will clamp to the oldest value available if the buffer isn't full
      and the index is larger than the number of values buffered.

@param  Index	Stack-esque indexing: 0 => the most recent value added, 1+n => Older entries, 1+n back from the newest.
```

<a id="sym-1440831"></a>

## TCircularHistoryBuffer::operator []

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 87 · prototype

```
const ElementType & TCircularHistoryBuffer::operator [](uint32 Index) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440848)

<a id="sym-1440832"></a>

## TCircularHistoryBuffer::InsertAt

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 89 · prototype

```
void TCircularHistoryBuffer::InsertAt(uint32 Index,const ElementType & Element)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440849)

<a id="sym-1440833"></a>

## TCircularHistoryBuffer::Capacity

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 91 · prototype

```
uint32 TCircularHistoryBuffer::Capacity() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440850)

<a id="sym-1440834"></a>

## TCircularHistoryBuffer::Num

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 92 · prototype

```
int32 TCircularHistoryBuffer::Num() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440851)

<a id="sym-1440835"></a>

## TCircularHistoryBuffer::Empty

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 94 · prototype

```
void TCircularHistoryBuffer::Empty()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440852)

<a id="sym-1440836"></a>

## TCircularHistoryBuffer::IsEmpty

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 96 · prototype

```
bool TCircularHistoryBuffer::IsEmpty() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440853)

<a id="sym-1440837"></a>

## TCircularHistoryBuffer::IsFull

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 97 · prototype

```
bool TCircularHistoryBuffer::IsFull() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440854)

<a id="sym-1440838"></a>

## TCircularHistoryBuffer::RangeCheck

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 100 · prototype

```
void TCircularHistoryBuffer::RangeCheck(const uint32 Index,bool bCheckIfUnderfilled=false) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440855)

<a id="sym-1440839"></a>

## TCircularHistoryBuffer::AsInternalIndex

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 101 · prototype

```
uint32 TCircularHistoryBuffer::AsInternalIndex(uint32 Index) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440856)

<a id="sym-1440840"></a>

## TCircularHistoryBuffer::GetNextIndex

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 102 · prototype

```
uint32 TCircularHistoryBuffer::GetNextIndex(uint32 CurrentIndex) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440857)

<a id="sym-1440841"></a>

## TCircularHistoryBuffer::ResizeGrow

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 104 · prototype

```
void TCircularHistoryBuffer::ResizeGrow(uint32 AddedSlack)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440858)

<a id="sym-1440842"></a>

## TCircularHistoryBuffer::Realign

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 105 · prototype

```
void TCircularHistoryBuffer::Realign()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440859)

<a id="sym-1440843"></a>

## TCircularHistoryBuffer::ResizeShrink

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.h, строка 106 · prototype

```
void TCircularHistoryBuffer::ResizeShrink(uint32 ShrinkAmount)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440860)

<a id="sym-1440844"></a>

## TCircularHistoryBuffer::TCircularHistoryBuffer

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 5 · function

```
TCircularHistoryBuffer::TCircularHistoryBuffer(uint32 InitialCapacity)
```

AST · строки 5–13

```
6 Инициализирует — : Head(0) , bIsFull(false)
9 Если (InitialCapacity > 0)
11   Вызывает Resize(InitialCapacity)
```

<a id="sym-1440845"></a>

## TCircularHistoryBuffer::Add

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 16 · function

```
ElementType & TCircularHistoryBuffer::Add(const ElementType & Element)
```

Границы Ctags · строки 16–25

```
18 Записывает в Elements[Head] значение Element
19 Объявляет — ElementType& EntryRef = Elements[Head];
21 Записывает в Head значение GetNextIndex(Head)
22 Обновляет bIsFull операцией |= с (Head == 0)
24 Возвращает EntryRef
```

<a id="sym-1440846"></a>

## TCircularHistoryBuffer::Resize

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 28 · function

```
void TCircularHistoryBuffer::Resize(uint32 NewCapacity)
```

AST · строки 28–41

```
30 Вызывает checkSlow(NewCapacity > 0)
32 Объявляет — const uint32 CurrentSize = Elements.Num();
33 Если (NewCapacity > CurrentSize)
35   Вызывает ResizeGrow(NewCapacity - CurrentSize)
37 Иначе
37   Если (NewCapacity < CurrentSize)
39     Вызывает ResizeShrink(CurrentSize - NewCapacity)
```

<a id="sym-1440847"></a>

## TCircularHistoryBuffer::operator []

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 44 · function

```
ElementType & TCircularHistoryBuffer::operator [](uint32 Index)
```

Границы Ctags · строки 44–48

```
46 Вызывает RangeCheck(Index)
47 Возвращает Elements[AsInternalIndex(Index)]
```

<a id="sym-1440848"></a>

## TCircularHistoryBuffer::operator []

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 51 · function

```
const ElementType & TCircularHistoryBuffer::operator [](uint32 Index) const
```

Границы Ctags · строки 51–55

```
53 Вызывает RangeCheck(Index)
54 Возвращает Elements[AsInternalIndex(Index)]
```

<a id="sym-1440849"></a>

## TCircularHistoryBuffer::InsertAt

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 58 · function

```
void TCircularHistoryBuffer::InsertAt(uint32 Index,const ElementType & Element)
```

AST · строки 58–93

```
60 Вызывает RangeCheck(Index)
62 Записывает в Index значение FMath::Min(Index, (uint32)Num())
63 Если (!IsFull() || Index < Capacity() - 1)
65   Объявляет — uint32 NumToShift = FMath::Min(Head, Index + 1);
66   Объявляет — uint32 StartIndex = Head - NumToShift;
67   Объявляет — uint32 TargetIndex = AsInternalIndex(Index);
69   Вызывает Add(Element)
71   Объявляет — uint32 ShiftCount = 0;
72   Если (NumToShift > 0)
74     Вызывает FMemory::Memmove(&Elements[StartIndex + 1], &Elements[StartIndex], sizeof(ElementType) * NumToShift)
75     Обновляет ShiftCount операцией += с NumToShift
78   Если (ShiftCount < Index + 1)
80     Записывает в Elements[0] значение Elements.Last()
81     Обновляет ShiftCount операцией += с 1
84   Если (ShiftCount < Index + 1)
86     Записывает в NumToShift значение Elements.Num() - TargetIndex - 1
88     Вызывает FMemory::Memmove(&Elements[TargetIndex + 1], &Elements[TargetIndex], sizeof(ElementType) * NumToShift)
89     Обновляет ShiftCount операцией += с NumToShift
91   Записывает в Elements[TargetIndex] значение Element
```

<a id="sym-1440850"></a>

## TCircularHistoryBuffer::Capacity

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 96 · function

```
uint32 TCircularHistoryBuffer::Capacity() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Elements.Num()
```

<a id="sym-1440851"></a>

## TCircularHistoryBuffer::Num

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 102 · function

```
int32 TCircularHistoryBuffer::Num() const
```

AST · строки 102–112

```
104 Если (IsFull())
106   Возвращает Capacity()
108 Иначе
110   Возвращает Head
```

<a id="sym-1440852"></a>

## TCircularHistoryBuffer::Empty

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 115 · function

```
void TCircularHistoryBuffer::Empty()
```

AST · строки 115–119

```
117 Записывает в Head значение 0
118 Записывает в bIsFull значение false
```

<a id="sym-1440853"></a>

## TCircularHistoryBuffer::IsEmpty

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 122 · function

```
bool TCircularHistoryBuffer::IsEmpty() const
```

AST · строки 122–125

```
124 Возвращает (Head == 0) && !bIsFull
```

<a id="sym-1440854"></a>

## TCircularHistoryBuffer::IsFull

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 128 · function

```
bool TCircularHistoryBuffer::IsFull() const
```

AST · строки 128–131

```
130 Возвращает bIsFull
```

<a id="sym-1440855"></a>

## TCircularHistoryBuffer::RangeCheck

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 134 · function

```
void TCircularHistoryBuffer::RangeCheck(const uint32 Index,bool bCheckIfUnderfilled) const
```

AST · строки 134–139

```
136 Вызывает checkSlow(!IsEmpty())
137 Вызывает checkSlow(Index < (uint32)Elements.Num())
138 Вызывает checkSlow(!bCheckIfUnderfilled || (!bIsFull && Index >= Head))
```

<a id="sym-1440856"></a>

## TCircularHistoryBuffer::AsInternalIndex

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 142 · function

```
uint32 TCircularHistoryBuffer::AsInternalIndex(uint32 Index) const
```

AST · строки 142–148

```
147 Возвращает (Index < Head) ? (Head - Index - 1) : bIsFull ? (Elements.Num() - 1 - Index + Head) : 0
```

<a id="sym-1440857"></a>

## TCircularHistoryBuffer::GetNextIndex

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 151 · function

```
uint32 TCircularHistoryBuffer::GetNextIndex(uint32 CurrentIndex) const
```

AST · строки 151–154

```
153 Возвращает ((CurrentIndex + 1) % Elements.Num())
```

<a id="sym-1440858"></a>

## TCircularHistoryBuffer::ResizeGrow

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 157 · function

```
void TCircularHistoryBuffer::ResizeGrow(uint32 AddedSlack)
```

AST · строки 157–170

```
159 Если (bIsFull)
161   Если (Head > 0)
163     Вызывает Realign()
165   Записывает в Head значение Elements.Num()
168 Вызывает Elements.AddUninitialized(AddedSlack)
169 Записывает в bIsFull значение false
```

<a id="sym-1440859"></a>

## TCircularHistoryBuffer::Realign

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 173 · function

```
void TCircularHistoryBuffer::Realign()
```

AST · строки 173–197

```
175 Если (bIsFull)
177   Объявляет — const uint32 Capacity = Elements.Num();
179   Объявляет — TArray<ElementType> TempBuffer;
180   Вызывает TempBuffer.AddUninitialized(Head)
182   Объявляет — ElementType* BufferPtr = Elements.GetData();
186   Вызывает FMemory::Memcpy(TempBuffer.GetData(), BufferPtr, sizeof(ElementType) * Head)
189   Объявляет — const uint32 MoveCount = Capacity - Head;
190   Вызывает FMemory::Memcpy(BufferPtr, BufferPtr + Head, sizeof(ElementType) * Head)
193   Вызывает FMemory::Memcpy(BufferPtr + MoveCount, TempBuffer.GetData(), sizeof(ElementType) * TempBuffer.Num())
195   Записывает в Head значение 0
```

<a id="sym-1440860"></a>

## TCircularHistoryBuffer::ResizeShrink

Source/Runtime/HeadMountedDisplay/Public/MotionDelayBuffer.inl, строка 200 · function

```
void TCircularHistoryBuffer::ResizeShrink(uint32 ShrinkAmount)
```

AST · строки 200–226

```
202 Объявляет — const uint32 NewCapacity = Elements.Num() - ShrinkAmount;
209 Если (Head < NewCapacity)
211   Вызывает Elements.RemoveAtSwap(Head, ShrinkAmount)
216 Иначе
219   Вызывает Elements.RemoveAt(Head, Elements.Num() - Head)
221   Вызывает Elements.RemoveAtSwap(0, Head - NewCapacity)
223   Записывает в Head значение 0
224   Записывает в bIsFull значение true
```

<a id="sym-1440861"></a>

## IMPLEMENT_MODULE

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,IESFile)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1440862"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIESLoader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1440863"></a>

## JumpOverWhiteSpace

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 31 · function

```
void JumpOverWhiteSpace(const uint8 * & BufferPos)
```

AST · строки 31–49

```
33 Цикл с условием — while(*BufferPos)
35   Если (*BufferPos == 13 && *(BufferPos + 1) == 10)
37     Обновляет BufferPos операцией += с 2
38     Переходит к следующей итерации — continue;
40   Иначе
40     Если (*BufferPos <= ' ')
43       Операция — ++BufferPos
44       Переходит к следующей итерации — continue;
47   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1440864"></a>

## GetLineContent

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 51 · function

```
void GetLineContent(const uint8 * & BufferPos,char Line[256],bool bStopOnWhitespace)
```

AST · строки 51–86

```
53 Вызывает JumpOverWhiteSpace(BufferPos)
55 Объявляет — char* LinePtr = Line;
57 Объявляет — uint32 i;
59 Цикл — for(i = 0; i < 255; ++i)
61   Если (*BufferPos == 0)
63     Выходит из ближайшего цикла или switch — break;
65   Иначе
65     Если (*BufferPos == '\r' && *(BufferPos + 1) == '\n')
67       Обновляет BufferPos операцией += с 2
68       Выходит из ближайшего цикла или switch — break;
70     Иначе
70       Если (*BufferPos == '\n')
72         Операция — ++BufferPos
73         Выходит из ближайшего цикла или switch — break;
75       Иначе
75         Если (bStopOnWhitespace && (*BufferPos <= ' '))
78           Операция — ++BufferPos
79           Выходит из ближайшего цикла или switch — break;
82   Записывает в *LinePtr++ значение *BufferPos++
85 Записывает в Line[i] значение 0
```

<a id="sym-1440865"></a>

## GetFloat

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 90 · function

```
bool GetFloat(const uint8 * & BufferPos,float & ret)
```

AST · строки 90–98

```
92 Объявляет — char Line[256];
94 Вызывает GetLineContent(BufferPos, Line, true)
96 Записывает в ret значение FCStringAnsi::Atof(Line)
97 Возвращает true
```

<a id="sym-1440866"></a>

## GetInt

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 101 · function

```
bool GetInt(const uint8 * & BufferPos,int32 & ret)
```

AST · строки 101–109

```
103 Объявляет — char Line[256];
105 Вызывает GetLineContent(BufferPos, Line, true)
107 Записывает в ret значение FCStringAnsi::Atoi(Line)
108 Возвращает true
```

<a id="sym-1440867"></a>

## FIESLoader::FIESLoader

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 113 · function

```
FIESLoader::FIESLoader(const uint8 * Buffer,uint32 BufferLength)
```

AST · строки 113–134

```
114 Инициализирует — : Brightness(0) , CachedIntegral(MAX_FLT) , PhotometricType(EIESPhotometricType::TypeC) , Error(TEXT("No data loaded"))
119 Вызывает check(!IsValid())
122 Записывает в BufferLength значение FMath::Min<uint32>(BufferLength, MAX_int32 - 1)
124 Объявляет — TArray<uint8> ASCIIFile;
128 Вызывает ASCIIFile.AddUninitialized(BufferLength + 1)
129 Вызывает FMemory::Memcpy(ASCIIFile.GetData(), Buffer, BufferLength)
130 Записывает в ASCIIFile[BufferLength] значение 0
133 Вызывает Load(ASCIIFile.GetData())
```

<a id="sym-1440868"></a>

## FIESLoader::Load

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 140 · function

```
void FIESLoader::Load(const uint8 * Buffer)
```

AST · строки 140–343

```
144 Объявляет — const uint8* BufferPos = Buffer;
146 Объявляет — EIESVersion Version = EIESV_1986;
148 Записывает в Error значение TEXT("VersionError")
150 Объявляет — char Line1[256];
152 Вызывает GetLineContent(BufferPos, Line1, false)
154 Если (FCStringAnsi::Stricmp(Line1, "IESNA:LM-63-1995") == 0)
156   Записывает в Version значение EIESV_1995
158 Иначе
158   Если (FCStringAnsi::Stricmp(Line1, "IESNA91") == 0)
160     Записывает в Version значение EIESV_1991
162   Иначе
162     Если (FCStringAnsi::Stricmp(Line1, "IESNA:LM-63-2002") == 0)
164       Записывает в Version значение EIESV_2002
166     Иначе
168       Записывает в Version значение EIESV_1986
171       Записывает в BufferPos значение Buffer
175 Записывает в Error значение TEXT("HeaderError")
177 Цикл с условием — while(*BufferPos)
179   Объявляет — char Line[256];
181   Вызывает GetLineContent(BufferPos, Line, false)
183   Если (FCStringAnsi::Strcmp(Line, "TILT=NONE") == 0)
186     Выходит из ближайшего цикла или switch — break;
188   Иначе
188     Если (FCStringAnsi::Strncmp(Line, "TILT=", 5) == 0)
192       Завершает вызов без значения
196 Записывает в Error значение TEXT("HeaderParameterError")
198 Вызывает PARSE_INT(LightCreationCount)
200 Если (LightCreationCount < 1)
202   Записывает в Error значение TEXT("Light count needs to be positive.")
203   Завершает вызов без значения
207 Вызывает check(LightCreationCount >= 1)
209 Вызывает PARSE_FLOAT(LumensPerLamp)
211 Вызывает PARSE_FLOAT(CandelaMult)
213 Если (CandelaMult < 0)
215   Записывает в Error значение TEXT("CandelaMult is negative")
216   Завершает вызов без значения
219 Вызывает PARSE_INT(VAnglesNum)
220 Вызывает PARSE_INT(HAnglesNum)
222 Если (VAnglesNum < 0)
224   Записывает в Error значение TEXT("VAnglesNum is not valid")
225   Завершает вызов без значения
228 Если (HAnglesNum < 0)
230   Записывает в Error значение TEXT("HAnglesNum is not valid")
231   Завершает вызов без значения
234 Вызывает PARSE_INT(PhotometricTypeTemp)
236 Если ( PhotometricTypeTemp >= (int32)EIESPhotometricType::TypeC && PhotometricTypeTemp <= (int32)EIESPhotometricType::TypeA )
238   Записывает в PhotometricType значение EIESPhotometricType(PhotometricTypeTemp)
242 Вызывает PARSE_INT(UnitType)
244 Вызывает PARSE_FLOAT(Width)
245 Вызывает PARSE_FLOAT(Length)
246 Вызывает PARSE_FLOAT(Height)
248 Вызывает PARSE_FLOAT(BallastFactor)
249 Вызывает PARSE_FLOAT(FutureUse)
253 Вызывает PARSE_FLOAT(InputWatts)
255 Записывает в Error значение TEXT("ContentError")
258 Объявляет — float MinSoFar = -FLT_MAX;
260 Вызывает VAngles.Empty(VAnglesNum)
261 Цикл — for(uint32 y = 0; y < (uint32)VAnglesNum; ++y)
263   Вызывает PARSE_FLOAT(Value)
265   Если (Value < MinSoFar)
268     Записывает в Error значение TEXT("V Values are not in increasing order")
269     Завершает вызов без значения
272   Записывает в MinSoFar значение Value
273   Вызывает VAngles.Add(Value)
278 Объявляет — float MinSoFar = -FLT_MAX;
280 Вызывает HAngles.Empty(HAnglesNum)
281 Цикл — for(uint32 x = 0; x < (uint32)HAnglesNum; ++x)
283   Вызывает PARSE_FLOAT(Value)
285   Если (Value < MinSoFar)
288     Записывает в Error значение TEXT("H Values are not in increasing order")
289     Завершает вызов без значения
292   Записывает в MinSoFar значение Value
293   Вызывает HAngles.Add(Value)
297 Вызывает CandelaValues.Empty(HAnglesNum * VAnglesNum)
298 Цикл — for(uint32 y = 0; y < (uint32)HAnglesNum; ++y)
300   Цикл — for(uint32 x = 0; x < (uint32)VAnglesNum; ++x)
302     Вызывает PARSE_FLOAT(Value)
304     Вызывает CandelaValues.Add(Value * CandelaMult)
308 Записывает в Error значение TEXT("Unexpected content after candela values.")
310 Вызывает JumpOverWhiteSpace(BufferPos)
312 Если (*BufferPos)
315   Объявляет — char Line[256];
317   Вызывает GetLineContent(BufferPos, Line, true)
319   Если (FCStringAnsi::Strcmp(Line, "END") == 0)
321     Вызывает JumpOverWhiteSpace(BufferPos)
325 Если (*BufferPos)
327   Записывает в Error значение TEXT("Unexpected content after END.")
328   Завершает вызов без значения
331 Записывает в Error значение nullptr
333 Записывает в Brightness значение ComputeMax()
335 Если (Brightness <= 0)
341   Записывает в Brightness значение 1000
```

<a id="sym-1440869"></a>

## FIESLoader::GetWidth

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 347 · function

```
uint32 FIESLoader::GetWidth() const
```

AST · строки 347–350

```
349 Возвращает 256
```

<a id="sym-1440870"></a>

## FIESLoader::GetHeight

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 352 · function

```
uint32 FIESLoader::GetHeight() const
```

AST · строки 352–355

```
354 Возвращает 256
```

<a id="sym-1440871"></a>

## FIESLoader::IsValid

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 357 · function

```
bool FIESLoader::IsValid() const
```

Возвращает результат Error.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает Error.IsEmpty()
```

<a id="sym-1440872"></a>

## FIESLoader::GetBrightness

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 362 · function

```
float FIESLoader::GetBrightness() const
```

AST · строки 362–365

```
364 Возвращает Brightness
```

<a id="sym-1440873"></a>

## FIESLoader::ExtractInRGBA16F

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 367 · function

```
float FIESLoader::ExtractInRGBA16F(TArray<uint8> & OutData)
```

AST · строки 367–413

```
369 Вызывает check(IsValid())
371 Объявляет — uint32 Width = GetWidth();
372 Объявляет — uint32 Height = GetHeight();
374 Вызывает check(!OutData.Num())
375 Вызывает OutData.AddZeroed(Width * Height * sizeof(FFloat16Color))
377 Объявляет — FFloat16Color* Out = (FFloat16Color*)OutData.GetData();
379 Объявляет — float InvWidth = 1.0f / Width;
380 Объявляет — float InvHeight = 1.0f / Height;
381 Объявляет — float MaxValue = ComputeMax();
382 Объявляет — float InvMaxValue= 1.0f / MaxValue;
384 Цикл — for(uint32 y = 0; y < Height; ++y)
386   Объявляет — float HFraction = y * InvHeight;
388   Цикл — for(uint32 x = 0; x < Width; ++x)
391     Объявляет — float VFraction = x * InvWidth;
396     Объявляет — float FloatValue = InvMaxValue * Interpolate2D(HFraction * 360.0f, VFraction * 180.0f);
398     Объявляет — FFloat16 HalfValue(FloatValue);
400     Объявляет — FFloat16Color HalfColor;
402     Записывает в HalfColor.R значение HalfValue
403     Записывает в HalfColor.G значение HalfValue
404     Записывает в HalfColor.B значение HalfValue
405     Записывает в HalfColor.A значение HalfValue
407     Записывает в *Out++ значение HalfColor
412 Возвращает 1.f
```

<a id="sym-1440874"></a>

## FIESLoader::ComputeFullIntegral

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 415 · function

```
float FIESLoader::ComputeFullIntegral()
```

AST · строки 415–450

```
418 Если (CachedIntegral == MAX_FLT)
424   Объявляет — uint32 SampleCount = 1000000;
426   Объявляет — FRandomStream RandomStream(0x1234);
428   Объявляет — double Sum = 0;
429   Цикл — for(uint32 i = 0; i < SampleCount; ++i)
431     Объявляет — FVector Dir = RandomStream.GetUnitVector();
436     Объявляет — float VAngle = FMath::Acos(Dir.Z) / PI * 180;
438     Объявляет — float HAngle = FMath::Atan2(Dir.Y, Dir.X) / PI * 180 + 180;
440     Вызывает check(VAngle >= 0 && VAngle <= 180)
441     Вызывает check(HAngle >= 0 && HAngle <= 360)
443     Обновляет Sum операцией += с Interpolate2D(HAngle, VAngle)
446   Записывает в CachedIntegral значение Sum / SampleCount
449 Возвращает CachedIntegral
```

<a id="sym-1440875"></a>

## FIESLoader::ComputeMax

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 454 · function

```
float FIESLoader::ComputeMax() const
```

AST · строки 454–466

```
456 Объявляет — float ret = 0.0f;
458 Цикл — for(uint32 i = 0; i < (uint32)CandelaValues.Num(); ++i)
460   Объявляет — float Value = CandelaValues[i];
462   Записывает в ret значение FMath::Max(ret, Value)
465 Возвращает ret
```

<a id="sym-1440876"></a>

## FIESLoader::ComputeFilterPos

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 469 · function

```
float FIESLoader::ComputeFilterPos(float Value,const TArray<float> & SortedValues)
```

AST · строки 469–526

```
471 Вызывает check(SortedValues.Num())
473 Объявляет — uint32 StartPos = 0;
474 Объявляет — uint32 EndPos = SortedValues.Num() - 1;
476 Если (Value < SortedValues[StartPos])
478   Возвращает 0.0f
481 Если (Value > SortedValues[EndPos])
483   Возвращает (float)EndPos
487 Цикл с условием — while(StartPos < EndPos)
489   Объявляет — uint32 TestPos = (StartPos + EndPos + 1) / 2;
491   Объявляет — float TestValue = SortedValues[TestPos];
493   Если (Value >= TestValue)
496     Вызывает check(StartPos != TestPos)
498     Записывает в StartPos значение TestPos
500   Иначе
503     Вызывает check(EndPos != TestPos - 1)
505     Записывает в EndPos значение TestPos - 1
509 Объявляет — float LeftValue = SortedValues[StartPos];
511 Объявляет — float Fraction = 0.0f;
513 Если (StartPos + 1 < (uint32)SortedValues.Num())
516   Объявляет — float RightValue = SortedValues[StartPos + 1];
517   Объявляет — float DeltaValue = RightValue - LeftValue;
519   Если (DeltaValue > 0.0001f)
521     Записывает в Fraction значение (Value - LeftValue) / DeltaValue
525 Возвращает StartPos + Fraction
```

<a id="sym-1440877"></a>

## FIESLoader::InterpolatePoint

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 529 · function

```
float FIESLoader::InterpolatePoint(int X,int Y) const
```

AST · строки 529–544

```
531 Объявляет — uint32 HAnglesNum = HAngles.Num();
532 Объявляет — uint32 VAnglesNum = VAngles.Num();
534 Вызывает check(X >= 0)
535 Вызывает check(Y >= 0)
537 Обновляет X операцией %= с HAnglesNum
538 Обновляет Y операцией %= с VAnglesNum
540 Вызывает check(X < (int)HAnglesNum)
541 Вызывает check(Y < (int)VAnglesNum)
543 Возвращает CandelaValues[Y + VAnglesNum * X]
```

<a id="sym-1440878"></a>

## FIESLoader::InterpolateBilinear

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 547 · function

```
float FIESLoader::InterpolateBilinear(float fX,float fY) const
```

AST · строки 547–564

```
549 Объявляет — int X = (int)fX;
550 Объявляет — int Y = (int)fY;
552 Объявляет — float fracX = fX - X;
553 Объявляет — float fracY = fY - Y;
555 Объявляет — float p00 = InterpolatePoint(X + 0, Y + 0);
556 Объявляет — float p10 = InterpolatePoint(X + 1, Y + 0);
557 Объявляет — float p01 = InterpolatePoint(X + 0, Y + 1);
558 Объявляет — float p11 = InterpolatePoint(X + 1, Y + 1);
560 Объявляет — float p0 = FMath::Lerp(p00, p01, fracY);
561 Объявляет — float p1 = FMath::Lerp(p10, p11, fracY);
563 Возвращает FMath::Lerp(p0, p1, fracX)
```

<a id="sym-1440879"></a>

## FIESLoader::Interpolate2D

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 566 · function

```
float FIESLoader::Interpolate2D(float HAngle,float VAngle) const
```

AST · строки 566–629

```
568 Объявляет — float u = 0.0f;
569 Объявляет — float v = 0.0f;
571 Если (PhotometricType == EIESPhotometricType::TypeA)
573   Объявляет — float X = FMath::Cos(FMath::DegreesToRadians(VAngle));
574   Объявляет — float Y = FMath::Sin(FMath::DegreesToRadians(VAngle)) * FMath::Sin(FMath::DegreesToRadians(HAngle));
575   Объявляет — float Z = FMath::Sin(FMath::DegreesToRadians(VAngle)) * FMath::Cos(FMath::DegreesToRadians(HAngle));
578   Объявляет — float NewVAngle = FMath::RadiansToDegrees(FMath::Asin(Z));
579   Объявляет — float NewHAngle = -FMath::RadiansToDegrees(FMath::Atan2(Y, X));
581   Записывает в u значение ComputeFilterPos(NewHAngle, HAngles)
582   Записывает в v значение ComputeFilterPos(NewVAngle, VAngles)
584 Иначе
595   Если (HAngles.Num() > 0)
597     Если (HAngles.Last() > 0.f && HAngle > HAngles.Last())
599       Объявляет — bool bFlipHAngle = false;
601       Объявляет — int32 HQuadrant = (int32)HAngle / HAngles.Last();
603       Если ( HQuadrant == 1 || HQuadrant == 3 )
605         Записывает в bFlipHAngle значение true
608       Если ( bFlipHAngle )
610         Записывает в HAngle значение HAngles.Last() - FMath::Fmod(HAngle, HAngles.Last())
612       Иначе
614         Записывает в HAngle значение FMath::Fmod(HAngle, HAngles.Last())
617     Иначе
617       Если (HAngles[0] > 0.f && HAngle < HAngles[0])
619         Записывает в HAngle значение HAngles.Last() - HAngles[0] - HAngle
623   Записывает в u значение ComputeFilterPos(HAngle, HAngles)
624   Записывает в v значение ComputeFilterPos(VAngle, VAngles)
628 Возвращает InterpolateBilinear(u, v)
```

<a id="sym-1440880"></a>

## FIESLoader::Interpolate1D

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 631 · function

```
float FIESLoader::Interpolate1D(float VAngle) const
```

AST · строки 631–645

```
633 Объявляет — float v = ComputeFilterPos(VAngle, VAngles);
635 Объявляет — float ret = 0.0f;
637 Объявляет — uint32 HAnglesNum = (uint32)HAngles.Num();
639 Цикл — for(uint32 i = 0; i < HAnglesNum; ++i)
641   Обновляет ret операцией += с InterpolateBilinear((float)i, v)
644 Возвращает ret / HAnglesNum
```

<a id="sym-1440881"></a>

## FIESConverter::FIESConverter

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 647 · function

```
FIESConverter::FIESConverter(const uint8 * Buffer,uint32 BufferLength)
```

AST · строки 647–654

```
649 Записывает в Impl значение MakeShared<FIESLoader>(Buffer, BufferLength)
650 Если (Impl->IsValid())
652   Записывает в Multiplier значение Impl->ExtractInRGBA16F(RawData)
```

<a id="sym-1440882"></a>

## FIESConverter::IsValid

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 656 · function

```
bool FIESConverter::IsValid() const
```

Возвращает результат Impl->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает Impl->IsValid()
```

<a id="sym-1440883"></a>

## FIESConverter::GetError

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 661 · function

```
const TCHAR * FIESConverter::GetError() const
```

Возвращает результат Impl->GetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает Impl->GetError()
```

<a id="sym-1440884"></a>

## FIESConverter::GetWidth

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 666 · function

```
uint32 FIESConverter::GetWidth() const
```

Возвращает результат Impl->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает Impl->GetWidth()
```

<a id="sym-1440885"></a>

## FIESConverter::GetHeight

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 671 · function

```
uint32 FIESConverter::GetHeight() const
```

Возвращает результат Impl->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает Impl->GetHeight()
```

<a id="sym-1440886"></a>

## FIESConverter::GetBrightness

Source/Runtime/IESFile/Private/IESLoader.cpp, строка 676 · function

```
float FIESConverter::GetBrightness() const
```

Возвращает результат Impl->GetBrightness без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает Impl->GetBrightness()
```

<a id="sym-1440887"></a>

## FIESLoader::FIESLoader

Source/Runtime/IESFile/Private/IESLoader.h, строка 20 · prototype

```
FIESLoader::FIESLoader(const uint8 * Buffer,uint32 BufferLength)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440867)

Комментарий исходника

```
is loading the file, can take some time, success can be checked with IsValid()
```

<a id="sym-1440888"></a>

## FIESLoader::ExtractInRGBA16F

Source/Runtime/IESFile/Private/IESLoader.h, строка 23 · prototype

```
float FIESLoader::ExtractInRGBA16F(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440873)

Комментарий исходника

```
@return Multiplier as the texture is normalized
```

<a id="sym-1440889"></a>

## FIESLoader::IsValid

Source/Runtime/IESFile/Private/IESLoader.h, строка 25 · prototype

```
bool FIESLoader::IsValid() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440871)

<a id="sym-1440890"></a>

## FIESLoader::GetWidth

Source/Runtime/IESFile/Private/IESLoader.h, строка 27 · prototype

```
uint32 FIESLoader::GetWidth() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440869)

<a id="sym-1440891"></a>

## FIESLoader::GetHeight

Source/Runtime/IESFile/Private/IESLoader.h, строка 28 · prototype

```
uint32 FIESLoader::GetHeight() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440870)

<a id="sym-1440892"></a>

## FIESLoader::GetBrightness

Source/Runtime/IESFile/Private/IESLoader.h, строка 31 · prototype

```
float FIESLoader::GetBrightness() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440872)

Комментарий исходника

```
@return in Lumens
```

<a id="sym-1440893"></a>

## FIESLoader::GetError

Source/Runtime/IESFile/Private/IESLoader.h, строка 33 · function

```
const TCHAR * FIESLoader::GetError() const
```

AST · строки 33–36

```
35 Возвращает Error.IsEmpty() ? nullptr : *Error
```

<a id="sym-1440894"></a>

## FIESLoader::Load

Source/Runtime/IESFile/Private/IESLoader.h, строка 54 · prototype

```
void FIESLoader::Load(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440868)

Комментарий исходника

```
will set Error to 0 on success
```

<a id="sym-1440895"></a>

## FIESLoader::ComputeMax

Source/Runtime/IESFile/Private/IESLoader.h, строка 59 · prototype

```
float FIESLoader::ComputeMax() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440875)

<a id="sym-1440896"></a>

## FIESLoader::ComputeFullIntegral

Source/Runtime/IESFile/Private/IESLoader.h, строка 63 · prototype

```
float FIESLoader::ComputeFullIntegral()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440874)

Комментарий исходника

```
integrate over the unit sphere
@return in Candela
```

<a id="sym-1440897"></a>

## FIESLoader::ComputeFilterPos

Source/Runtime/IESFile/Private/IESLoader.h, строка 65 · prototype

```
float FIESLoader::ComputeFilterPos(float Value,const TArray<float> & SortedValues)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440876)

<a id="sym-1440898"></a>

## FIESLoader::InterpolatePoint

Source/Runtime/IESFile/Private/IESLoader.h, строка 70 · prototype

```
float FIESLoader::InterpolatePoint(int X,int Y) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440877)

Комментарий исходника

```
low level code, only used by InterpolateBilinear
@param X 0..HAngles.size()-1
@param Y 0..VAngles.size()-1
```

<a id="sym-1440899"></a>

## FIESLoader::InterpolateBilinear

Source/Runtime/IESFile/Private/IESLoader.h, строка 75 · prototype

```
float FIESLoader::InterpolateBilinear(float fX,float fY) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440878)

Комментарий исходника

```
low level code, used by Interpolate2D() and Interpolate1D()
@param fX 0..HAngles.size()-1
@param fY 0..VAngles.size()-1
```

<a id="sym-1440900"></a>

## FIESLoader::Interpolate2D

Source/Runtime/IESFile/Private/IESLoader.h, строка 80 · prototype

```
float FIESLoader::Interpolate2D(float HAngle,float VAngle) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440879)

Комментарий исходника

```
high level code to compute the Candela value for a given direction
@param HAngle n degrees e.g. 0..360
@param VAngle n degrees e.g. 0..180
```

<a id="sym-1440901"></a>

## FIESLoader::Interpolate1D

Source/Runtime/IESFile/Private/IESLoader.h, строка 84 · prototype

```
float FIESLoader::Interpolate1D(float VAngle) const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440880)

Комментарий исходника

```
like Interpolate2D but also integrates over HAngle
@param VAngle n degrees e.g. 0..180
```

<a id="sym-1440902"></a>

## FIESConverter::FIESConverter

Source/Runtime/IESFile/Public/IESConverter.h, строка 15 · prototype

```
FIESConverter::FIESConverter(const uint8 * Buffer,uint32 BufferLength)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440881)

Комментарий исходника

```
is loading the file, can take some time, success can be checked with IsValid()
```

<a id="sym-1440903"></a>

## FIESConverter::IsValid

Source/Runtime/IESFile/Public/IESConverter.h, строка 21 · prototype

```
bool FIESConverter::IsValid() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440882)

Комментарий исходника

```
@return true if the photometric data are valid
@note Call GetError to get a description of the error
```

<a id="sym-1440904"></a>

## FIESConverter::GetError

Source/Runtime/IESFile/Public/IESConverter.h, строка 26 · prototype

```
const TCHAR * FIESConverter::GetError() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440883)

Комментарий исходника

```
@return a brief description of the reason why the IES data is invalid
```

<a id="sym-1440905"></a>

## FIESConverter::GetMultiplier

Source/Runtime/IESFile/Public/IESConverter.h, строка 31 · function

```
float FIESConverter::GetMultiplier() const
```

AST · строки 31–34

```
33 Возвращает Multiplier
```

<a id="sym-1440906"></a>

## FIESConverter::GetRawData

Source/Runtime/IESFile/Public/IESConverter.h, строка 39 · function

```
const TArray<uint8> & FIESConverter::GetRawData() const
```

Границы Ctags · строки 39–42

```
41 Возвращает RawData
```

<a id="sym-1440907"></a>

## FIESConverter::GetWidth

Source/Runtime/IESFile/Public/IESConverter.h, строка 44 · prototype

```
uint32 FIESConverter::GetWidth() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440884)

<a id="sym-1440908"></a>

## FIESConverter::GetHeight

Source/Runtime/IESFile/Public/IESConverter.h, строка 45 · prototype

```
uint32 FIESConverter::GetHeight() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440885)

<a id="sym-1440909"></a>

## FIESConverter::GetBrightness

Source/Runtime/IESFile/Public/IESConverter.h, строка 50 · prototype

```
float FIESConverter::GetBrightness() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440886)

Комментарий исходника

```
@return brightness in Lumens
```

<a id="sym-1440910"></a>

## FIOSAudioSoundBuffer::FIOSAudioSoundBuffer

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 23 · function

```
FIOSAudioSoundBuffer::FIOSAudioSoundBuffer(FIOSAudioDevice * InAudioDevice,USoundWave * InWave,bool InStreaming,bool InProcedural)
```

AST · строки 23–59

```
23 Инициализирует — : FSoundBuffer(InAudioDevice), SampleData(nullptr), BufferSize(0), DecompressionState(nullptr), bStreaming(InStreaming), bIsProcedural(InProcedural)
31 Если (!bIsProcedural)
33   Если (!ReadCompressedInfo(InWave))
35     Завершает вызов без значения
38   Записывает в SoundFormat значение SoundFormat_LPCM
40 Иначе
42   Записывает в SoundFormat значение SoundFormat_LPCM
46 Записывает в SampleRate значение InWave->GetSampleRateForCurrentPlatform()
47 Записывает в NumChannels значение InWave->NumChannels
48 Записывает в BufferSize значение AudioCallbackFrameSize * sizeof(uint16) * NumChannels
49 Записывает в SampleData значение static_cast<int16*>(FMemory::Malloc(BufferSize))
50 Вызывает check(SampleData != nullptr)
51 Вызывает FMemory::Memzero(SampleData, BufferSize)
54 Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
55 Вызывает check(AudioDeviceManager != nullptr)
```

<a id="sym-1440911"></a>

## FIOSAudioSoundBuffer::~FIOSAudioSoundBuffer

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 61 · function

```
FIOSAudioSoundBuffer::~FIOSAudioSoundBuffer(void)
```

AST · строки 61–79

```
63 Если (bAllocationInPermanentPool)
65   Вызывает UE_LOGF(LogIOSAudio, Fatal, "Can't free resource '%ls' as it was allocated in permanent pool.", *ResourceName)
68 Если (SampleData != nullptr)
70   Вызывает FMemory::Free(SampleData)
71   Записывает в SampleData значение nullptr
74 Если (DecompressionState != nullptr)
76   Операция — delete DecompressionState
77   Записывает в DecompressionState значение nullptr
```

<a id="sym-1440912"></a>

## FIOSAudioSoundBuffer::GetSize

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 81 · function

```
int32 FIOSAudioSoundBuffer::GetSize(void)
```

AST · строки 81–94

```
83 Объявляет — int32 TotalSize = 0;
85 Выбор ветви — switch (SoundFormat)
87   Ветка SoundFormat_LPCM
88   Ветка SoundFormat_ADPCM
89     Записывает в TotalSize значение BufferSize
90     Выходит из ближайшего цикла или switch — break;
93 Возвращает TotalSize
```

<a id="sym-1440913"></a>

## FIOSAudioSoundBuffer::GetCurrentChunkIndex

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 96 · function

```
int32 FIOSAudioSoundBuffer::GetCurrentChunkIndex() const
```

AST · строки 96–104

```
98 Если (DecompressionState == nullptr)
100   Возвращает -1
103 Возвращает DecompressionState->GetCurrentChunkIndex()
```

<a id="sym-1440914"></a>

## FIOSAudioSoundBuffer::GetCurrentChunkOffset

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 106 · function

```
int32 FIOSAudioSoundBuffer::GetCurrentChunkOffset() const
```

AST · строки 106–114

```
108 Если (DecompressionState == nullptr)
110   Возвращает -1
113 Возвращает DecompressionState->GetCurrentChunkOffset()
```

<a id="sym-1440915"></a>

## FIOSAudioSoundBuffer::ReadCompressedInfo

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 116 · function

```
bool FIOSAudioSoundBuffer::ReadCompressedInfo(USoundWave * InWave)
```

AST · строки 116–134

```
118 Вызывает check(DecompressionState != nullptr)
120 Объявляет — FSoundQualityInfo QualityInfo = { 0 };
121 Если (bStreaming)
123   Возвращает DecompressionState->StreamCompressedInfo(InWave, &QualityInfo)
126 Вызывает InWave->InitAudioResource(FName("ADPCM"))
127 Если (InWave->GetResourceSize() <= 0)
129   Вызывает InWave->RemoveAudioResource()
130   Возвращает false
133 Возвращает DecompressionState->ReadCompressedInfo(InWave->GetResourceData(), InWave->GetResourceSize(), &QualityInfo)
```

<a id="sym-1440916"></a>

## FIOSAudioSoundBuffer::ReadCompressedData

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 136 · function

```
bool FIOSAudioSoundBuffer::ReadCompressedData(uint8 * Destination,int32 NumFramesToDecode,bool bLooping)
```

AST · строки 136–147

```
138 Объявляет — int32 NumFramesDecoded = NumFramesToDecode;
139 Если (bStreaming)
141   Возвращает DecompressionState->StreamCompressedData(Destination, bLooping, RenderCallbackBufferSize, NumFramesDecoded)
143 Иначе
145   Возвращает DecompressionState->ReadCompressedData(Destination, bLooping, RenderCallbackBufferSize)
```

<a id="sym-1440917"></a>

## FIOSAudioSoundBuffer::Init

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 149 · function

```
FIOSAudioSoundBuffer * FIOSAudioSoundBuffer::Init(FIOSAudioDevice * IOSAudioDevice,USoundWave * InWave)
```

AST · строки 149–192

```
152 Если (InWave == NULL || InWave->NumChannels == 0)
154   Возвращает NULL
157 Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
159 Объявляет — FIOSAudioSoundBuffer *Buffer = NULL;
160 Объявляет — bool bIsStreaming = false;
162 Выбор ветви — switch (static_cast<EDecompressionType>(InWave->DecompressionType))
164   Ветка DTYPE_Setup
166     Вызывает IOSAudioDevice->Precache(InWave, true, false)
169     Возвращает Init(IOSAudioDevice, InWave)
171   Ветка DTYPE_Streaming
172     Записывает в bIsStreaming значение true
175   Ветка DTYPE_RealTime
177     Записывает в Buffer значение new FIOSAudioSoundBuffer(IOSAudioDevice, InWave, bIsStreaming, false)
178     Выходит из ближайшего цикла или switch — break;
180   Ветка DTYPE_Procedural
181     Записывает в Buffer значение new FIOSAudioSoundBuffer(IOSAudioDevice, InWave, bIsStreaming, true)
182     Выходит из ближайшего цикла или switch — break;
184   Ветка DTYPE_Invalid
185   Ветка default
187     Вызывает UE_LOGF( LogIOSAudio, Warning, "Init Buffer on unsupported sound type name = %ls type = %d", *InWave->GetName(), int32(InWave->DecompressionType))
188     Выходит из ближайшего цикла или switch — break;
191 Возвращает Buffer
```

<a id="sym-1440918"></a>

## FIOSAudioSoundBuffer::ReleaseCurrentChunk

Source/Runtime/IOS/IOSAudio/Private/IOSAudioBuffer.cpp, строка 194 · function

```
bool FIOSAudioSoundBuffer::ReleaseCurrentChunk()
```

AST · строки 194–204

```
196 Если (DecompressionState && bStreaming)
198   Возвращает DecompressionState->ReleaseStreamChunk(true)
200 Иначе
202   Возвращает true
```

<a id="sym-1440919"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogIOSAudio)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1440920"></a>

## FIOSAudioDeviceModule::CreateAudioDevice

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 23 · function

```
FAudioDevice * FIOSAudioDeviceModule::CreateAudioDevice()
```

AST · строки 23–26

```
25 Возвращает new FIOSAudioDevice
```

<a id="sym-1440921"></a>

## IMPLEMENT_MODULE

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FIOSAudioDeviceModule,IOSAudio)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1440922"></a>

## FIOSAudioDevice::ResumeContext

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 37 · function

```
void FIOSAudioDevice::ResumeContext()
```

AST · строки 37–55

```
39 Если (SuspendCounter > 0)
41   Вызывает FPlatformAtomics::InterlockedDecrement(&SuspendCounter)
43   Если (AudioUnitGraph != NULL)
45     Вызывает AUGraphStart(AudioUnitGraph)
48   Если (OutputUnit != NULL)
50     Вызывает AudioOutputUnitStart(OutputUnit)
53   Вызывает UE_LOGF(LogIOSAudio, Display, "Resuming Audio")
```

<a id="sym-1440923"></a>

## FIOSAudioDevice::SuspendContext

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 57 · function

```
void FIOSAudioDevice::SuspendContext()
```

AST · строки 57–75

```
59 Если (SuspendCounter == 0)
61   Вызывает FPlatformAtomics::InterlockedIncrement(&SuspendCounter)
63   Если (OutputUnit != NULL)
65     Вызывает AudioOutputUnitStop(OutputUnit)
68   Если (AudioUnitGraph != NULL)
70     Вызывает AUGraphStop(AudioUnitGraph)
73   Вызывает UE_LOGF(LogIOSAudio, Display, "Suspending Audio")
```

<a id="sym-1440924"></a>

## FIOSAudioDevice::IncrementSuspendCounter

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 77 · function

```
void FIOSAudioDevice::IncrementSuspendCounter()
```

AST · строки 77–83

```
79 Если (SuspendCounter == 0)
81   Вызывает FPlatformAtomics::InterlockedIncrement(&SuspendCounter)
```

<a id="sym-1440925"></a>

## FIOSAudioDevice::DecrementSuspendCounter

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 85 · function

```
void FIOSAudioDevice::DecrementSuspendCounter()
```

AST · строки 85–91

```
87 Если (SuspendCounter > 0)
89   Вызывает FPlatformAtomics::InterlockedDecrement(&SuspendCounter)
```

<a id="sym-1440926"></a>

## FIOSAudioDevice::UpdateDeviceDeltaTime

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 93 · function

```
void FIOSAudioDevice::UpdateDeviceDeltaTime()
```

AST · строки 93–96

```
95 Записывает в DeviceDeltaTime значение GetGameDeltaTime()
```

<a id="sym-1440927"></a>

## FIOSAudioDevice::FIOSAudioDevice

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 98 · function

```
FIOSAudioDevice::FIOSAudioDevice()
```

AST · строки 98–107

```
98 Инициализирует — : FAudioDevice(), AudioUnitGraph(NULL), OutputNode(0), OutputUnit(NULL), MixerNode(0), MixerUnit(NULL), NextBusNumber(0)
106 Пустое тело функции.
```

<a id="sym-1440928"></a>

## FIOSAudioDevice::Exec

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 109 · function

```
bool FIOSAudioDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 109–118

```
111 Если (FParse::Command(&Cmd, TEXT("DumpAUGraph")) && AudioUnitGraph)
113   Вызывает CAShow(AudioUnitGraph)
114   Возвращает true
117 Возвращает FAudioDevice::Exec(InWorld, Cmd, Ar)
```

<a id="sym-1440929"></a>

## FIOSAudioDevice::GetPlatformSettings

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 120 · function

```
FAudioPlatformSettings FIOSAudioDevice::GetPlatformSettings() const
```

AST · строки 120–123

```
122 Возвращает FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName())
```

<a id="sym-1440930"></a>

## FIOSAudioDevice::InitializeHardware

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 125 · function

```
bool FIOSAudioDevice::InitializeHardware()
```

AST · строки 125–259

```
127 Вызывает UE_LOGF(LogIOSAudio, Warning, "Initializing legacy audio backend for iOS")
128 Объявляет — SIZE_T SampleSize = sizeof(AudioSampleType);
129 Объявляет — double GraphSampleRate = 44100.0;
131 Если (!SetHardwareSampleRate(GraphSampleRate) || !SetAudioSessionActive(true))
133   Вызывает HandleError(TEXT("Failed to establish the audio session!"))
134   Возвращает false
138 Вызывает GetHardwareSampleRate(GraphSampleRate)
141 Записывает в MixerFormat.mFormatID значение kAudioFormatLinearPCM
142 Записывает в MixerFormat.mFormatFlags значение kAudioFormatFlagIsSignedInteger | kAudioFormatFlagsNativeEndian | kAudioFormatFlagIsPacked
143 Записывает в MixerFormat.mBytesPerPacket значение SampleSize
144 Записывает в MixerFormat.mFramesPerPacket значение 1
145 Записывает в MixerFormat.mBytesPerFrame значение SampleSize
146 Записывает в MixerFormat.mChannelsPerFrame значение 1
147 Записывает в MixerFormat.mBitsPerChannel значение 8 * SampleSize
148 Записывает в MixerFormat.mSampleRate значение GraphSampleRate
150 Объявляет — OSStatus Status = NewAUGraph(&AudioUnitGraph);
151 Если (Status != noErr)
153   Вызывает HandleError(TEXT("Failed to create audio unit graph!"))
154   Возвращает false
157 Объявляет — AudioComponentDescription UnitDescription;
160 Записывает в UnitDescription.componentType значение kAudioUnitType_Output
161 Записывает в UnitDescription.componentSubType значение kAudioUnitSubType_RemoteIO
162 Записывает в UnitDescription.componentManufacturer значение kAudioUnitManufacturer_Apple
163 Записывает в UnitDescription.componentFlags значение 0
164 Записывает в UnitDescription.componentFlagsMask значение 0
165 Записывает в Status значение AUGraphAddNode(AudioUnitGraph, &UnitDescription, &OutputNode)
166 Если (Status != noErr)
168   Вызывает HandleError(TEXT("Failed to initialize audio output node!"), true)
169   Возвращает false
173 Записывает в UnitDescription.componentType значение kAudioUnitType_Mixer
174 Записывает в UnitDescription.componentSubType значение kAudioUnitSubType_SpatialMixer
175 Записывает в UnitDescription.componentManufacturer значение kAudioUnitManufacturer_Apple
176 Записывает в UnitDescription.componentFlags значение 0
177 Записывает в UnitDescription.componentFlagsMask значение 0
178 Записывает в Status значение AUGraphAddNode(AudioUnitGraph, &UnitDescription, &MixerNode)
179 Если (Status != noErr)
181   Вызывает HandleError(TEXT("Failed to initialize audio mixer node!"), true)
182   Возвращает false
185 Записывает в Status значение AUGraphOpen(AudioUnitGraph)
186 Если (Status != noErr)
188   Вызывает HandleError(TEXT("Failed to open audio unit graph"), true)
189   Возвращает false
192 Записывает в Status значение AUGraphNodeInfo(AudioUnitGraph, OutputNode, NULL, &OutputUnit)
193 Если (Status != noErr)
195   Вызывает HandleError(TEXT("Failed to retrieve output unit reference!"), true)
196   Записывает в OutputUnit значение NULL
197   Возвращает false
200 Записывает в Status значение AUGraphNodeInfo(AudioUnitGraph, MixerNode, NULL, &MixerUnit)
201 Если (Status != noErr)
203   Вызывает HandleError(TEXT("Failed to retrieve mixer unit reference!"), true)
204   Записывает в MixerUnit значение NULL
205   Возвращает false
208 Объявляет — uint32 BusCount = GetMaxSources() * CHANNELS_PER_BUS;
209 Записывает в Status значение AudioUnitSetProperty(MixerUnit, kAudioUnitProperty_ElementCount, kAudioUnitScope_Input, 0, &BusCount, sizeof(BusCount))
215 Если (Status != noErr)
217   Вызывает HandleError(TEXT("Failed to set kAudioUnitProperty_ElementCount for audio mixer unit!"), true)
218   Возвращает false
222 Вызывает InitSoundSources()
225 Записывает в Status значение AudioUnitSetProperty(MixerUnit, kAudioUnitProperty_SampleRate, kAudioUnitScope_Output, 0, &GraphSampleRate, sizeof(GraphSampleRate))
231 Если (Status != noErr)
233   Вызывает HandleError(TEXT("Failed to set kAudioUnitProperty_SampleRate for audio mixer unit!"), true)
234   Возвращает false
238 Записывает в Status значение AUGraphConnectNodeInput(AudioUnitGraph, MixerNode, 0, OutputNode, 0)
239 Если (Status != noErr)
241   Вызывает HandleError(TEXT("Failed to connect mixer node to output node!"), true)
242   Возвращает false
246 Записывает в Status значение AUGraphInitialize(AudioUnitGraph)
247 Если (Status == noErr && SuspendCounter == 0)
249   Записывает в Status значение AUGraphStart(AudioUnitGraph)
252 Если (Status != noErr)
254   Вызывает HandleError(TEXT("Failed to start audio graph!"), true)
255   Возвращает false
258 Возвращает true
```

<a id="sym-1440931"></a>

## FIOSAudioDevice::TeardownHardware

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 261 · function

```
void FIOSAudioDevice::TeardownHardware()
```

AST · строки 261–274

```
263 Если (AudioUnitGraph)
265   Вызывает AUGraphStop(AudioUnitGraph)
266   Вызывает DisposeAUGraph(AudioUnitGraph)
268   Записывает в AudioUnitGraph значение NULL
269   Записывает в OutputNode значение -1
270   Записывает в OutputUnit значение NULL
271   Записывает в MixerNode значение -1
272   Записывает в MixerUnit значение NULL
```

<a id="sym-1440932"></a>

## FIOSAudioDevice::UpdateHardware

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 276 · function

```
void FIOSAudioDevice::UpdateHardware()
```

AST · строки 276–283

```
278 Объявляет — const FListener& Listener = GetListeners()[0];
279 Записывает в PlayerLocation значение Listener.Transform.GetLocation()
280 Записывает в PlayerFacing значение Listener.GetFront()
281 Записывает в PlayerUp значение Listener.GetUp()
282 Записывает в PlayerRight значение Listener.GetRight()
```

<a id="sym-1440933"></a>

## FIOSAudioDevice::HandleError

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 285 · function

```
void FIOSAudioDevice::HandleError(const TCHAR * InLogOutput,bool bTeardown)
```

AST · строки 285–292

```
287 Вызывает UE_LOGF(LogIOSAudio, Log, "%ls", InLogOutput)
288 Если (bTeardown)
290   Вызывает Teardown()
```

<a id="sym-1440934"></a>

## FIOSAudioDevice::CreateEffectsManager

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 294 · function

```
FAudioEffectsManager * FIOSAudioDevice::CreateEffectsManager()
```

Возвращает результат FAudioDevice::CreateEffectsManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–298

```
297 Возвращает FAudioDevice::CreateEffectsManager()
```

<a id="sym-1440935"></a>

## FIOSAudioDevice::CreateSoundSource

Source/Runtime/IOS/IOSAudio/Private/IOSAudioDevice.cpp, строка 300 · function

```
FSoundSource * FIOSAudioDevice::CreateSoundSource()
```

AST · строки 300–303

```
302 Возвращает new FIOSAudioSoundSource(this, NextBusNumber++)
```

<a id="sym-1440936"></a>

## FIOSAudioDevice::GetHardwareSampleRate

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSession.cpp, строка 18 · function

```
void FIOSAudioDevice::GetHardwareSampleRate(double & OutSampleRate)
```

AST с фрагментами · строки 18–22

```
20 Объявляет — AVAudioSession* AudioSession = [AVAudioSession sharedInstance]; OutSampleRate = [AudioSession preferredSampleRate];
```

<a id="sym-1440937"></a>

## FIOSAudioDevice::SetHardwareSampleRate

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSession.cpp, строка 24 · function

```
bool FIOSAudioDevice::SetHardwareSampleRate(const double & InSampleRate)
```

AST с фрагментами · строки 24–28

```
26 Объявляет — AVAudioSession* AudioSession = [AVAudioSession sharedInstance];
27 Возвращает [AudioSession setPreferredSampleRate:InSampleRate error:nil] == YES
```

<a id="sym-1440938"></a>

## FIOSAudioDevice::SetAudioSessionActive

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSession.cpp, строка 30 · function

```
bool FIOSAudioDevice::SetAudioSessionActive(bool bActive)
```

AST с фрагментами · строки 30–34

```
32 Объявляет — AVAudioSession* AudioSession = [AVAudioSession sharedInstance];
33 Возвращает [AudioSession setActive:bActive error:nil] == YES
```

<a id="sym-1440939"></a>

## FIOSAudioDevice::IsExernalBackgroundSoundActive

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSession.cpp, строка 36 · function

```
bool FIOSAudioDevice::IsExernalBackgroundSoundActive()
```

AST с фрагментами · строки 36–39

```
38 Возвращает [[AVAudioSession sharedInstance] isOtherAudioPlaying]
```

<a id="sym-1440940"></a>

## __anon50531d270111::LockCallback

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 23 · function

```
bool __anon50531d270111::LockCallback(int32 * InCallbackLock)
```

AST · строки 23–27

```
25 Вызывает check(InCallbackLock != NULL)
26 Возвращает FPlatformAtomics::InterlockedCompareExchange(InCallbackLock, Callback_Locked, Callback_Free) == Callback_Free
```

<a id="sym-1440941"></a>

## __anon50531d270111::UnlockCallback

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 29 · function

```
void __anon50531d270111::UnlockCallback(int32 * InCallbackLock)
```

AST · строки 29–35

```
31 Вызывает check(InCallbackLock != NULL)
32 Объявляет — int32 Result = FPlatformAtomics::InterlockedCompareExchange(InCallbackLock, Callback_Free, Callback_Locked);
34 Вызывает check(Result == Callback_Locked)
```

<a id="sym-1440942"></a>

## FIOSAudioSoundSource::FIOSAudioSoundSource

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 43 · function

```
FIOSAudioSoundSource::FIOSAudioSoundSource(FIOSAudioDevice * InAudioDevice,uint32 InBusNumber)
```

AST · строки 43–90

```
43 Инициализирует — : FSoundSource(InAudioDevice), SampleRate(0), SourceLPFFrequency(MAX_FILTER_FREQUENCY), IOSAudioDevice(InAudioDevice), IOSBuffer(NULL), BusNumber(InBusNumber)
51 Вызывает check(IOSAudioDevice)
53 Записывает в WaveInstance значение NULL
56 Вызывает DetachFromAUGraph()
57 Записывает в SampleRate значение static_cast<int32>(IOSAudioDevice->MixerFormat.mSampleRate)
59 Объявляет — AURenderCallbackStruct Input;
60 Записывает в Input.inputProc значение &IOSAudioRenderCallback
61 Записывает в Input.inputProcRefCon значение this
63 Записывает в CallbackLock значение Callback_Free
65 Объявляет — OSStatus Status = noErr;
66 Цикл — for (int32 Channel = 0; Channel < CHANNELS_PER_BUS; Channel++)
68   Записывает в Status значение AudioUnitSetProperty(IOSAudioDevice->GetMixerUnit(), kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, GetAudioUnitElement(Channel), &IOSAudioDevice->MixerFormat, sizeof(AudioStreamBasicDescription))
74   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set kAudioUnitProperty_StreamFormat for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
76   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Distance, kAudioUnitScope_Input, GetAudioUnitElement(Channel), 1.0f, 0)
82   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Distance for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
84   Записывает в Status значение AUGraphSetNodeInputCallback(IOSAudioDevice->GetAudioUnitGraph(), IOSAudioDevice->GetMixerNode(), GetAudioUnitElement(Channel), &Input)
88   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set input callback for audio mixer node: BusNumber=%d, Channel=%d", BusNumber, Channel)
```

<a id="sym-1440943"></a>

## FIOSAudioSoundSource::~FIOSAudioSoundSource

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 92 · function

```
FIOSAudioSoundSource::~FIOSAudioSoundSource(void)
```

AST · строки 92–103

```
95 Вызывает Stop()
97 Записывает в WaveInstance значение NULL
98 Если (IOSBuffer != NULL)
100   Операция — delete IOSBuffer
101   Записывает в IOSBuffer значение NULL
```

<a id="sym-1440944"></a>

## FIOSAudioSoundSource::CleanupAudioBuffer

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 105 · function

```
void FIOSAudioSoundSource::CleanupAudioBuffer()
```

AST · строки 105–113

```
108 Если (IOSBuffer != NULL)
110   Операция — delete IOSBuffer
111   Записывает в IOSBuffer значение NULL
```

<a id="sym-1440945"></a>

## FIOSAudioSoundSource::Init

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 116 · function

```
bool FIOSAudioSoundSource::Init(FWaveInstance * InWaveInstance)
```

AST · строки 116–205

```
119 Цикл с условием — while (!LockCallback(&CallbackLock))
121   Вызывает UE_LOGF(LogIOSAudio, Log, "Waiting for source to unlock")
124   Вызывает FPlatformProcess::Sleep(0.0f)
127 Вызывает FSoundSource::InitCommon()
129 Если (InWaveInstance->OutputTarget == EAudioOutputTarget::Controller)
131   Вызывает UnlockCallback(&CallbackLock)
132   Возвращает false
135 Вызывает CleanupAudioBuffer()
137 Записывает в IOSBuffer значение FIOSAudioSoundBuffer::Init(IOSAudioDevice, InWaveInstance->WaveData)
139 Если (IOSBuffer == NULL || IOSBuffer->NumChannels <= 0 || (IOSBuffer->SoundFormat != SoundFormat_LPCM && IOSBuffer->SoundFormat != SoundFormat_ADPCM))
141   Вызывает UnlockCallback(&CallbackLock)
142   Возвращает false
145 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioSourceInitTime)
147 Записывает в WaveInstance значение InWaveInstance
149 Записывает в bAllChannelsFinished значение false
151 Объявляет — AudioStreamBasicDescription StreamFormat;
153 Записывает в SampleRate значение IOSBuffer->SampleRate
155 Записывает в StreamFormat значение IOSAudioDevice->MixerFormat
156 Записывает в StreamFormat.mSampleRate значение static_cast<Float64>(SampleRate)
158 Объявляет — OSStatus Status = noErr;
159 Цикл — for (int32 Channel = 0; Channel < IOSBuffer->NumChannels; ++Channel)
161   Записывает в Status значение AudioUnitSetProperty(IOSAudioDevice->GetMixerUnit(), kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, GetAudioUnitElement(Channel), &StreamFormat, sizeof(AudioStreamBasicDescription))
167   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set kAudioUnitProperty_StreamFormat for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
169   Объявляет — AudioUnitParameterValue Pan = 0.0f;
170   Если (IOSBuffer->NumChannels == 2)
172     Объявляет — const AudioUnitParameterValue AzimuthRangeScale = 90.f;
173     Записывает в Pan значение (-1.0f + (Channel * 2.0f)) * AzimuthRangeScale
175   Иначе
175     Если (!WaveInstance->GetUseSpatialization())
177       Записывает в Pan значение 0.0f
180   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Azimuth, kAudioUnitScope_Input, GetAudioUnitElement(Channel), Pan, 0)
186   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Azimuth for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
190 Если (WaveInstance->IsSeekable() && WaveInstance->StartTime > 0.0f)
192   Вызывает IOSBuffer->DecompressionState->SeekToTime(WaveInstance->StartTime)
196 Вызывает DetachFromAUGraph()
197 Вызывает Update()
199 Вызывает UnlockCallback(&CallbackLock)
201 Вызывает LowpassFilterBank.SetNum(CHANNELS_PER_BUS)
202 Вызывает LPFParamBank.SetNum(CHANNELS_PER_BUS)
204 Возвращает true
```

<a id="sym-1440946"></a>

## FIOSAudioSoundSource::Update

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 207 · function

```
void FIOSAudioSoundSource::Update(void)
```

AST · строки 207–280

```
209 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioUpdateSources)
211 Если (!WaveInstance || Paused)
213   Завершает вызов без значения
216 Вызывает FSoundSource::UpdateCommon()
218 Объявляет — AudioUnitParameterValue Volume = 0.0f;
220 Если (!AudioDevice->IsAudioDeviceMuted())
222   Записывает в Volume значение WaveInstance->GetActualVolume()
225 Вызывает SetFilterFrequency()
227 Записывает в SourceLPFFrequency значение LPFFrequency / (((float) SampleRate) * 0.5f)
230 Если (WaveInstance->WaveData->NumChannels == 2 && WaveInstance->GetUseSpatialization())
232   Обновляет Volume операцией *= с 0.5f
236 Обновляет Volume операцией *= с AudioDevice->GetPlatformAudioHeadroom()
237 Записывает в Volume значение FMath::Clamp(Volume, 0.0f, 1.0f)
240 Объявляет — const AudioUnitParameterValue Gain = FMath::Clamp<float>(20.0f * log10(Volume), -100, 0.0f);
241 Объявляет — const AudioUnitParameterValue PitchParam = Pitch;
243 Объявляет — OSStatus Status = noErr;
246 Если (IOSBuffer->NumChannels == 1 && WaveInstance->GetUseSpatialization())
249   Объявляет — FVector Offset = GetSpatializationParams().EmitterPosition;
250   Объявляет — const AudioUnitParameterValue AzimuthRangeScale = 90.0f;
251   Объявляет — const AudioUnitParameterValue Pan = Offset.Y * AzimuthRangeScale;
253   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Azimuth, kAudioUnitScope_Input, GetAudioUnitElement(0), Pan, 0)
259   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Azimuth for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, 0)
262 Цикл — for (int32 Channel = 0; Channel < IOSBuffer->NumChannels; Channel++)
264   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Gain, kAudioUnitScope_Input, GetAudioUnitElement(Channel), Gain, 0)
270   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Gain for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
272   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_PlaybackRate, kAudioUnitScope_Input, GetAudioUnitElement(Channel), PitchParam, 0)
278   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_PlaybackRate for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
```

<a id="sym-1440947"></a>

## FIOSAudioSoundSource::Play

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 282 · function

```
void FIOSAudioSoundSource::Play(void)
```

AST · строки 282–306

```
284 Если (WaveInstance && AttachToAUGraph())
287   Записывает в Paused значение false
288   Записывает в Playing значение true
291   Вызывает Update()
293   Перебор — for (Audio::FOnePoleLPF& Filter : LowpassFilterBank)
295     Вызывает Filter.Reset()
298   Перебор — for (Audio::FParam& Param : LPFParamBank)
300     Вызывает Param.Init()
301     Вызывает Param.SetValue(LPFFrequency)
302     Вызывает Param.Reset()
```

<a id="sym-1440948"></a>

## FIOSAudioSoundSource::Stop

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 308 · function

```
void FIOSAudioSoundSource::Stop(void)
```

AST · строки 308–339

```
311 Цикл с условием — while (!LockCallback(&CallbackLock))
313   Вызывает UE_LOGF(LogIOSAudio, Log, "Waiting for source to unlock")
316   Вызывает FPlatformProcess::Sleep(0.0f)
319 Если (WaveInstance)
321   Вызывает Pause()
323   Записывает в Paused значение false
324   Записывает в Playing значение false
328 Вызывает FSoundSource::Stop()
330 Если (IOSBuffer != NULL)
333   Объявляет — bool bChunkReleased = IOSBuffer->ReleaseCurrentChunk();
334   Вызывает check(bChunkReleased)
338 Вызывает UnlockCallback(&CallbackLock)
```

<a id="sym-1440949"></a>

## FIOSAudioSoundSource::Pause

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 341 · function

```
void FIOSAudioSoundSource::Pause(void)
```

AST · строки 341–352

```
343 Если (WaveInstance)
345   Если (Playing)
347     Вызывает DetachFromAUGraph()
350   Записывает в Paused значение true
```

<a id="sym-1440950"></a>

## FIOSAudioSoundSource::IsFinished

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 354 · function

```
bool FIOSAudioSoundSource::IsFinished(void)
```

AST · строки 354–385

```
357 Если (Paused)
359   Возвращает false
363 Если (WaveInstance && Playing)
365   Если (WaveInstance->LoopingMode == LOOP_Never)
367     Возвращает bAllChannelsFinished
370   Если (WaveInstance->LoopingMode == LOOP_WithNotification)
373     Если (bAllChannelsFinished)
375       Вызывает WaveInstance->NotifyFinished()
379   Записывает в bAllChannelsFinished значение false
381   Возвращает false
384 Возвращает true
```

<a id="sym-1440951"></a>

## FIOSAudioSoundSource::GetAudioUnitElement

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 387 · function

```
AudioUnitElement FIOSAudioSoundSource::GetAudioUnitElement(int32 Channel)
```

AST · строки 387–391

```
389 Вызывает check(Channel < CHANNELS_PER_BUS)
390 Возвращает BusNumber * CHANNELS_PER_BUS + static_cast<uint32>(Channel)
```

<a id="sym-1440952"></a>

## FIOSAudioSoundSource::AttachToAUGraph

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 393 · function

```
bool FIOSAudioSoundSource::AttachToAUGraph()
```

AST · строки 393–410

```
395 Объявляет — OSStatus Status = noErr;
398 Цикл — for (int32 Channel = 0; Channel < IOSBuffer->NumChannels; Channel++)
400   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Enable, kAudioUnitScope_Input, GetAudioUnitElement(Channel), 1, 0)
406   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Enable for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
409 Возвращает Status == noErr
```

<a id="sym-1440953"></a>

## FIOSAudioSoundSource::DetachFromAUGraph

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 412 · function

```
bool FIOSAudioSoundSource::DetachFromAUGraph()
```

AST · строки 412–437

```
414 Объявляет — OSStatus Status = noErr;
417 Цикл — for (int32 Channel = 0; Channel < CHANNELS_PER_BUS; Channel++)
419   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Gain, kAudioUnitScope_Input, GetAudioUnitElement(Channel), -120.0, 0)
425   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Gain for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
427   Записывает в Status значение AudioUnitSetParameter(IOSAudioDevice->GetMixerUnit(), k3DMixerParam_Enable, kAudioUnitScope_Input, GetAudioUnitElement(Channel), 0, 0)
433   Вызывает UE_CLOGF(Status != noErr, LogIOSAudio, Error, "Failed to set k3DMixerParam_Enable for audio mixer unit: BusNumber=%d, Channel=%d", BusNumber, Channel)
436 Возвращает Status == noErr
```

<a id="sym-1440954"></a>

## FIOSAudioSoundSource::IOSAudioRenderCallback

Source/Runtime/IOS/IOSAudio/Private/IOSAudioSource.cpp, строка 439 · function

```
OSStatus FIOSAudioSoundSource::IOSAudioRenderCallback(void * RefCon,AudioUnitRenderActionFlags * ActionFlags,const AudioTimeStamp * TimeStamp,UInt32 BusNumber,UInt32 NumFrames,AudioBufferList * IOData)
```

AST · строки 439–550

```
443 Объявляет — FIOSAudioSoundSource* Source = static_cast<FIOSAudioSoundSource*>(RefCon);
444 Объявляет — UInt32 Channel = BusNumber % CHANNELS_PER_BUS;
446 Объявляет — AudioSampleType* OutData = reinterpret_cast<AudioSampleType*>(IOData->mBuffers[0].mData);
449 Если (!LockCallback(&Source->CallbackLock))
451   Вызывает FMemory::Memzero(OutData, NumFrames * sizeof(AudioSampleType))
452   Возвращает -1
455 Если (!Source->IOSBuffer || Channel > Source->IOSBuffer->NumChannels || !Source->IsPlaying() || Source->IsPaused() || (Source->WaveInstance->LoopingMode == LOOP_Never && Source->bAllChannelsFinished))
457   Вызывает UnlockCallback(&Source->CallbackLock)
458   Вызывает FMemory::Memzero(OutData, NumFrames * sizeof(AudioSampleType))
459   Возвращает -1
464 Если (Channel == 0)
467   Если (Source->IOSBuffer->bIsProcedural)
469     Записывает в Source->IOSBuffer->RenderCallbackBufferSize значение NumFrames * sizeof(uint16) * Source->IOSBuffer->NumChannels
470     Вызывает check(Source->IOSBuffer->RenderCallbackBufferSize <= Source->IOSBuffer->BufferSize)
472     Вызывает FMemory::Memzero(Source->IOSBuffer->SampleData, Source->IOSBuffer->RenderCallbackBufferSize)
474     Объявляет — int32 DataSize = Source->WaveInstance->WaveData->GeneratePCMData( (uint8*) Source->IOSBuffer->SampleData, Source->IOSBuffer->RenderCallbackBufferSize / sizeof(int16));
477     Записывает в Source->bChannel0Finished значение DataSize <= 0
479   Иначе
481     Записывает в Source->IOSBuffer->RenderCallbackBufferSize значение NumFrames * sizeof(uint16) * Source->IOSBuffer->NumChannels
485     Вызывает check(Source->IOSBuffer->RenderCallbackBufferSize <= Source->IOSBuffer->BufferSize)
487     Записывает в Source->bChannel0Finished значение Source->IOSBuffer->ReadCompressedData( (uint8*)Source->IOSBuffer->SampleData, MONO_PCM_BUFFER_SAMPLES, Source->WaveInstance->LoopingMode == LOOP_WithNotification || Source->WaveInstance->LoopingMode == LOOP_Forever)
497 Если (Source->LPFParamBank.Num() <= Channel)
499   Объявляет — int32 ChannelIndex = Source->LPFParamBank.AddDefaulted(1);
500   Вызывает Source->LPFParamBank[ChannelIndex].Init()
501   Вызывает Source->LPFParamBank[ChannelIndex].SetValue(Source->SourceLPFFrequency)
502   Вызывает Source->LPFParamBank[ChannelIndex].Reset()
504   Записывает в ChannelIndex значение Source->LowpassFilterBank.AddDefaulted(1)
505   Вызывает Source->LowpassFilterBank[ChannelIndex].Reset()
509 Объявляет — Audio::FParam& LPFParam = Source->LPFParamBank[Channel];
510 Объявляет — Audio::FOnePoleLPF& LowpassFilter = Source->LowpassFilterBank[Channel];
512 Вызывает LPFParam.Reset()
513 Объявляет — const bool bShouldUpdateCutoffFrequency = !FMath::IsNearlyEqual(Source->SourceLPFFrequency, LPFParam.GetValue());
515 Если (bShouldUpdateCutoffFrequency)
517   Вызывает LPFParam.SetValue(Source->SourceLPFFrequency, NumFrames)
519 Иначе
521   Вызывает LowpassFilter.SetFrequency(Source->SourceLPFFrequency)
524 Цикл — for(int32 sampleItr = 0; sampleItr < NumFrames; ++sampleItr)
526   Объявляет — AudioSampleType IntSample = *(Source->IOSBuffer->SampleData + sampleItr * Source->IOSBuffer->NumChannels + Channel);
529   Если (bShouldUpdateCutoffFrequency)
531     Вызывает LowpassFilter.SetFrequency(LPFParam.Update())
534   Объявляет — float FloatSample = ((float) IntSample) / 32767.0f;
535   Если (LPFParam.GetValue() != MAX_FILTER_FREQUENCY)
537     Записывает в FloatSample значение LowpassFilter.ProcessAudioSample(FloatSample)
539   Записывает в *OutData++ значение (SInt16) (FloatSample * 32767.0f)
542 Если (Source->bChannel0Finished && Channel == Source->IOSBuffer->NumChannels - 1)
544   Записывает в Source->bAllChannelsFinished значение true
547 Вызывает UnlockCallback(&Source->CallbackLock)
549 Возвращает noErr
```

<a id="sym-1440955"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIOSAudio,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1440956"></a>

## FIOSAudioSoundBuffer::FIOSAudioSoundBuffer

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 52 · prototype

```
FIOSAudioSoundBuffer::FIOSAudioSoundBuffer(FIOSAudioDevice * InAudioDevice,USoundWave * InWave,bool InStreaming,bool InProcedural)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440910)

<a id="sym-1440957"></a>

## FIOSAudioSoundBuffer::~FIOSAudioSoundBuffer

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 53 · prototype

```
FIOSAudioSoundBuffer::~FIOSAudioSoundBuffer(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440911)

<a id="sym-1440958"></a>

## FIOSAudioSoundBuffer::Init

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 62 · prototype

```
FIOSAudioSoundBuffer * FIOSAudioSoundBuffer::Init(FIOSAudioDevice * IOSAudioDevice,USoundWave * InWave)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440917)

Комментарий исходника

```
Static function used to create a buffer.

@param InWave USoundWave to use as template and wave source
@param AudioDevice audio device to attach created buffer to
@return FIOSAudioSoundBuffer pointer if buffer creation succeeded, NULL otherwise
```

<a id="sym-1440959"></a>

## FIOSAudioSoundBuffer::GetSize

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 69 · prototype

```
int32 FIOSAudioSoundBuffer::GetSize(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440912)

Комментарий исходника

```
Returns the size of this buffer in bytes.

@return Size in bytes
```

<a id="sym-1440960"></a>

## FIOSAudioSoundBuffer::GetCurrentChunkIndex

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 72 · prototype

```
int32 FIOSAudioSoundBuffer::GetCurrentChunkIndex() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440913)

Комментарий исходника

```
These are used by the streaming engine to manage loading/unloading of chunks
```

<a id="sym-1440961"></a>

## FIOSAudioSoundBuffer::GetCurrentChunkOffset

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 73 · prototype

```
int32 FIOSAudioSoundBuffer::GetCurrentChunkOffset() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440914)

<a id="sym-1440962"></a>

## FIOSAudioSoundBuffer::ReadCompressedInfo

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 78 · prototype

```
bool FIOSAudioSoundBuffer::ReadCompressedInfo(USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440915)

Комментарий исходника

```
Read the compressed info (i.e. parse header and open up a file handle) from the given sound wave.
```

<a id="sym-1440963"></a>

## FIOSAudioSoundBuffer::ReadCompressedData

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 87 · prototype

```
bool FIOSAudioSoundBuffer::ReadCompressedData(uint8 * Destination,int32 NumFramesToDecode,bool bLooping)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440916)

Комментарий исходника

```
Decompresses a chunk of compressed audio to the destination memory

@param Destination		Memory to decompress to
@param bLooping			Whether to loop the sound seamlessly, or pad with zeroes
@return					Whether the sound looped or not
```

<a id="sym-1440964"></a>

## FIOSAudioSoundBuffer::ReleaseCurrentChunk

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 89 · prototype

```
bool FIOSAudioSoundBuffer::ReleaseCurrentChunk()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440918)

<a id="sym-1440965"></a>

## FIOSAudioSoundSource::FIOSAudioSoundSource

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 114 · prototype

```
FIOSAudioSoundSource::FIOSAudioSoundSource(FIOSAudioDevice * InAudioDevice,uint32 InBusNumber)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440942)

Комментарий исходника

```
Constructor

@param	InAudioDevice	audio device this source is attached to
```

<a id="sym-1440966"></a>

## FIOSAudioSoundSource::~FIOSAudioSoundSource

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 119 · prototype

```
FIOSAudioSoundSource::~FIOSAudioSoundSource(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440943)

Комментарий исходника

```
Destructor
```

<a id="sym-1440967"></a>

## FIOSAudioSoundSource::Init

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 127 · prototype

```
bool FIOSAudioSoundSource::Init(FWaveInstance * WaveInstance)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440945)

Комментарий исходника

```
Initializes a source with a given wave instance and prepares it for playback.

@param	WaveInstance	wave instance being primed for playback
@return	true			if initialization was successful, false otherwise
```

<a id="sym-1440968"></a>

## FIOSAudioSoundSource::Update

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 133 · prototype

```
void FIOSAudioSoundSource::Update(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440946)

Комментарий исходника

```
Updates the source specific parameter like e.g. volume and pitch based on the associated
wave instance.
```

<a id="sym-1440969"></a>

## FIOSAudioSoundSource::Play

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 136 · prototype

```
void FIOSAudioSoundSource::Play(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440947)

Комментарий исходника

```
Plays the current wave instance.
```

<a id="sym-1440970"></a>

## FIOSAudioSoundSource::Stop

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 139 · prototype

```
void FIOSAudioSoundSource::Stop(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440948)

Комментарий исходника

```
Stops the current wave instance and detaches it from the source.
```

<a id="sym-1440971"></a>

## FIOSAudioSoundSource::Pause

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 142 · prototype

```
void FIOSAudioSoundSource::Pause(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440949)

Комментарий исходника

```
Pauses playback of current wave instance.
```

<a id="sym-1440972"></a>

## FIOSAudioSoundSource::IsFinished

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 150 · prototype

```
bool FIOSAudioSoundSource::IsFinished(void)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440950)

Комментарий исходника

```
Queries the status of the currently associated wave instance.

@return	true if the wave instance/ source has finished playback and false if it is 
		currently playing or paused.
```

<a id="sym-1440973"></a>

## FIOSAudioSoundSource::GetAudioUnitElement

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 153 · prototype

```
AudioUnitElement FIOSAudioSoundSource::GetAudioUnitElement(int32 Channel)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440951)

Комментарий исходника

```
Calculates the audio unit element of the input channel relative to the base bus number
```

<a id="sym-1440974"></a>

## FIOSAudioSoundSource::AttachToAUGraph

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 164 · prototype

```
bool FIOSAudioSoundSource::AttachToAUGraph()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440952)

<a id="sym-1440975"></a>

## FIOSAudioSoundSource::DetachFromAUGraph

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 165 · prototype

```
bool FIOSAudioSoundSource::DetachFromAUGraph()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440953)

<a id="sym-1440976"></a>

## FIOSAudioSoundSource::IOSAudioRenderCallback

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 181 · prototype

```
OSStatus FIOSAudioSoundSource::IOSAudioRenderCallback(void * InRefCon,AudioUnitRenderActionFlags * IOActionFlags,const AudioTimeStamp * InTimeStamp,UInt32 InBusNumber,UInt32 InNumberFrames,AudioBufferList * IOData)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440954)

<a id="sym-1440977"></a>

## FIOSAudioSoundSource::CleanupAudioBuffer

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 185 · prototype

```
void FIOSAudioSoundSource::CleanupAudioBuffer()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440944)

<a id="sym-1440978"></a>

## FIOSAudioDevice::FIOSAudioDevice

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 196 · prototype

```
FIOSAudioDevice::FIOSAudioDevice()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440927)

<a id="sym-1440979"></a>

## FIOSAudioDevice::~FIOSAudioDevice

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 197 · function

```
FIOSAudioDevice::~FIOSAudioDevice()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1440980"></a>

## FIOSAudioDevice::GetAudioUnitGraph

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 199 · function

```
AUGraph FIOSAudioDevice::GetAudioUnitGraph() const
```

AST · строки 199–199

```
199 Возвращает AudioUnitGraph
```

<a id="sym-1440981"></a>

## FIOSAudioDevice::GetMixerNode

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 200 · function

```
AUNode FIOSAudioDevice::GetMixerNode() const
```

AST · строки 200–200

```
200 Возвращает MixerNode
```

<a id="sym-1440982"></a>

## FIOSAudioDevice::GetMixerUnit

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 201 · function

```
AudioUnit FIOSAudioDevice::GetMixerUnit() const
```

AST · строки 201–201

```
201 Возвращает MixerUnit
```

<a id="sym-1440983"></a>

## FIOSAudioDevice::GetOutputUnit

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 202 · function

```
AudioUnit FIOSAudioDevice::GetOutputUnit() const
```

AST · строки 202–202

```
202 Возвращает OutputUnit
```

<a id="sym-1440984"></a>

## FIOSAudioDevice::ResumeContext

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 205 · prototype

```
void FIOSAudioDevice::ResumeContext()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440922)

Комментарий исходника

```
Thread context management
```

<a id="sym-1440985"></a>

## FIOSAudioDevice::SuspendContext

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 206 · prototype

```
void FIOSAudioDevice::SuspendContext()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440923)

<a id="sym-1440986"></a>

## FIOSAudioDevice::Exec

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 208 · prototype

```
bool FIOSAudioDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440928)

<a id="sym-1440987"></a>

## FIOSAudioDevice::UpdateDeviceDeltaTime

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 210 · prototype

```
void FIOSAudioDevice::UpdateDeviceDeltaTime()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440926)

<a id="sym-1440988"></a>

## FIOSAudioDevice::IncrementSuspendCounter

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 212 · prototype

```
void FIOSAudioDevice::IncrementSuspendCounter()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440924)

<a id="sym-1440989"></a>

## FIOSAudioDevice::DecrementSuspendCounter

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 213 · prototype

```
void FIOSAudioDevice::DecrementSuspendCounter()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440925)

<a id="sym-1440990"></a>

## FIOSAudioDevice::InitializeHardware

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 217 · prototype

```
bool FIOSAudioDevice::InitializeHardware()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440930)

Комментарий исходника

```
Starts up any platform specific hardware/APIs
```

<a id="sym-1440991"></a>

## FIOSAudioDevice::TeardownHardware

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 220 · prototype

```
void FIOSAudioDevice::TeardownHardware()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440931)

Комментарий исходника

```
Shuts down any platform specific hardware/APIs
```

<a id="sym-1440992"></a>

## FIOSAudioDevice::UpdateHardware

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 223 · prototype

```
void FIOSAudioDevice::UpdateHardware()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440932)

Комментарий исходника

```
Lets the platform any tick actions
```

<a id="sym-1440993"></a>

## FIOSAudioDevice::CreateEffectsManager

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 226 · prototype

```
FAudioEffectsManager * FIOSAudioDevice::CreateEffectsManager()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440934)

Комментарий исходника

```
Creates a new platform specific sound source
```

<a id="sym-1440994"></a>

## FIOSAudioDevice::CreateSoundSource

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 229 · prototype

```
FSoundSource * FIOSAudioDevice::CreateSoundSource()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440935)

Комментарий исходника

```
Creates a new platform specific sound source
```

<a id="sym-1440995"></a>

## FIOSAudioDevice::GetHardwareSampleRate

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 232 · prototype

```
void FIOSAudioDevice::GetHardwareSampleRate(double & OutSampleRate)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440936)

Комментарий исходника

```
Audio Session management
```

<a id="sym-1440996"></a>

## FIOSAudioDevice::SetHardwareSampleRate

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 233 · prototype

```
bool FIOSAudioDevice::SetHardwareSampleRate(const double & InSampleRate)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440937)

<a id="sym-1440997"></a>

## FIOSAudioDevice::SetAudioSessionActive

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 234 · prototype

```
bool FIOSAudioDevice::SetAudioSessionActive(bool bActive)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440938)

<a id="sym-1440998"></a>

## FIOSAudioDevice::IsExernalBackgroundSoundActive

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 237 · prototype

```
bool FIOSAudioDevice::IsExernalBackgroundSoundActive()
```

[Разбор связанной реализации](symbols-1441.md#sym-1440939)

Комментарий исходника

```
Check if any background music or sound is playing through the audio device
```

<a id="sym-1440999"></a>

## FIOSAudioDevice::GetPlatformSettings

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 240 · prototype

```
FAudioPlatformSettings FIOSAudioDevice::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1441.md#sym-1440929)

Комментарий исходника

```
Retrieves the platform settings
```

<a id="sym-1441000"></a>

## FIOSAudioDevice::HasCompressedAudioInfoClass

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 245 · function

```
bool FIOSAudioDevice::HasCompressedAudioInfoClass(USoundWave * SoundWave)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 245–245

```
245 Возвращает true
```

