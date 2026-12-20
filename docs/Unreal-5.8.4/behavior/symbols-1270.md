# Записи 1269001–1270000

[По модулям](README.md) · [Предыдущий том](symbols-1269.md) · [Следующий том](symbols-1271.md)

<a id="sym-1269001"></a>

## FD3D12StateCache::SetScissorRect

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 325 · function

```
void FD3D12StateCache::SetScissorRect(const D3D12_RECT & ScissorRect)
```

AST · строки 325–335

```
327 Вызывает ValidateScissorRect(PipelineState.Graphics.CurrentViewport[0], ScissorRect)
329 Если ((PipelineState.Graphics.CurrentNumberOfScissorRects != 1 || FMemory::Memcmp(&PipelineState.Graphics.CurrentScissorRects[0], &ScissorRect, sizeof(D3D12_RECT))) || GD3D12SkipStateCaching)
331   Вызывает FMemory::Memcpy(&PipelineState.Graphics.CurrentScissorRects[0], &ScissorRect, sizeof(D3D12_RECT))
332   Записывает в PipelineState.Graphics.CurrentNumberOfScissorRects значение 1
333   Записывает в bNeedSetScissorRects значение true
```

<a id="sym-1269002"></a>

## FD3D12StateCache::SetScissorRects

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 337 · function

```
void FD3D12StateCache::SetScissorRects(uint32 Count,const D3D12_RECT * const ScissorRects)
```

AST · строки 337–352

```
339 Вызывает check(Count < UE_ARRAY_COUNT(PipelineState.Graphics.CurrentScissorRects))
341 Цикл — for (uint32 Rect = 0; Rect < Count; ++Rect)
343   Вызывает ValidateScissorRect(PipelineState.Graphics.CurrentViewport[Rect], ScissorRects[Rect])
346 Если ((PipelineState.Graphics.CurrentNumberOfScissorRects != Count || FMemory::Memcmp(&PipelineState.Graphics.CurrentScissorRects[0], ScissorRects, sizeof(D3D12_RECT) * Count)) || GD3D12SkipStateCaching)
348   Вызывает FMemory::Memcpy(&PipelineState.Graphics.CurrentScissorRects[0], ScissorRects, sizeof(D3D12_RECT) * Count)
349   Записывает в PipelineState.Graphics.CurrentNumberOfScissorRects значение Count
350   Записывает в bNeedSetScissorRects значение true
```

<a id="sym-1269003"></a>

## FD3D12StateCache::InternalSetDescriptorHeaps

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 354 · function

```
bool FD3D12StateCache::InternalSetDescriptorHeaps(bool bBindless)
```

AST · строки 354–363

```
356 Объявляет — ED3D12SetDescriptorHeapsFlags Flags = ED3D12SetDescriptorHeapsFlags::None;
357 Если (bBindless)
359   Вызывает EnumAddFlags(Flags, ED3D12SetDescriptorHeapsFlags::Bindless)
362 Возвращает DescriptorCache.SetDescriptorHeaps(Flags)
```

<a id="sym-1269004"></a>

## ShouldSkipStage

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 365 · function

```
bool ShouldSkipStage(uint32 Stage)
```

AST · строки 365–368

```
367 Возвращает ((Stage == SF_Mesh || Stage == SF_Amplification) && !GRHISupportsMeshShadersTier0)
```

<a id="sym-1269005"></a>

## FD3D12StateCache::InternalSetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 370 · function

```
bool FD3D12StateCache::InternalSetRootSignature(ED3D12PipelineType InPipelineType,const FD3D12RootSignature * InRootSignature,bool bForce)
```

AST · строки 370–411

```
372 Объявляет — bool bWasRootSignatureChanged = false;
374 Если (InPipelineType == ED3D12PipelineType::Compute)
376   Если (PipelineState.Compute.bNeedSetRootSignature || bForce)
378     Вызывает CmdContext.GraphicsCommandList()->SetComputeRootSignature(InRootSignature->GetRootSignature())
379     Записывает в PipelineState.Compute.bNeedSetRootSignature значение false
382     Вызывает PipelineState.Common.SRVCache.DirtyCompute()
383     Вызывает PipelineState.Common.UAVCache.DirtyCompute()
384     Вызывает PipelineState.Common.SamplerCache.DirtyCompute()
385     Вызывает PipelineState.Common.CBVCache.DirtyCompute()
386     Записывает в PipelineState.Common.bNeedSetRootConstants значение true
388     Записывает в bWasRootSignatureChanged значение true
391 Иначе
391   Если (InPipelineType == ED3D12PipelineType::Graphics)
394     Если (PipelineState.Graphics.bNeedSetRootSignature || bForce)
396       Вызывает CmdContext.GraphicsCommandList()->SetGraphicsRootSignature(InRootSignature->GetRootSignature())
397       Записывает в PipelineState.Graphics.bNeedSetRootSignature значение false
400       Вызывает PipelineState.Common.SRVCache.DirtyGraphics()
401       Вызывает PipelineState.Common.UAVCache.DirtyGraphics()
402       Вызывает PipelineState.Common.SamplerCache.DirtyGraphics()
403       Вызывает PipelineState.Common.CBVCache.DirtyGraphics()
404       Записывает в PipelineState.Common.bNeedSetRootConstants значение true
406       Записывает в bWasRootSignatureChanged значение true
410 Возвращает bWasRootSignatureChanged
```

<a id="sym-1269006"></a>

## FD3D12StateCache::InternalSetPipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 413 · function

```
void FD3D12StateCache::InternalSetPipelineState(FD3D12PipelineState * InPipelineState)
```

AST · строки 413–430

```
419 Объявляет — ID3D12PipelineState* const CurrentD3DPipelineState = PipelineState.Common.CurrentPipelineStateObject;
420 Объявляет — ID3D12PipelineState* const PendingD3DPipelineState = InPipelineState->GetPipelineState();
422 Если (PipelineState.Common.bNeedSetPSO || CurrentD3DPipelineState == nullptr || CurrentD3DPipelineState != PendingD3DPipelineState)
424   Записывает в PipelineState.Common.CurrentPipelineStateObject значение PendingD3DPipelineState
426   Вызывает CmdContext.GraphicsCommandList()->SetPipelineState(PendingD3DPipelineState)
428   Записывает в PipelineState.Common.bNeedSetPSO значение false
```

<a id="sym-1269007"></a>

## FD3D12StateCache::ApplyState

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 432 · function

```
void FD3D12StateCache::ApplyState(ERHIPipeline HardwarePipe,ED3D12PipelineType PipelineType)
```

AST · строки 432–652

```
436 Вызывает CmdContext.OpenIfNotAlready()
439 Объявляет — const bool bForceState = false;
440 Если (bForceState)
443   Вызывает DirtyState()
446 Ветка препроцессора — #if PLATFORM_SUPPORTS_VIRTUAL_TEXTURES
447   Вызывает CmdContext.FlushTextureCacheIfNeeded()
450 Объявляет — FD3D12PipelineStateCommonData* PSOCommonData = nullptr;
453 Если (PipelineType == ED3D12PipelineType::Compute)
455   Записывает в PSOCommonData значение GetComputePipelineState()
457 Иначе
457   Если (PipelineType == ED3D12PipelineType::Graphics)
459     Записывает в PSOCommonData значение GetGraphicsPipelineState()
461   Иначе
463     Вызывает checkf(false, TEXT("Unexpected pipeline type: %d"), (uint32)PipelineType)
464     Завершает вызов без значения
467 Объявляет — const bool bShaderUsesBindlessResources = PSOCommonData->RootSignature->UsesDynamicResources();
468 Объявляет — const bool bShaderUsesBindlessSamplers = PSOCommonData->RootSignature->UsesDynamicSamplers();
470 Объявляет — const bool bShaderUsesBindfulResources = PSOCommonData->RootSignature->HasTableResources();
471 Объявляет — const bool bShaderUsesBindfulSamplers = PSOCommonData->RootSignature->HasSamplers();
473 Объявляет — const bool bApplyResourceTables = !bShaderUsesBindlessResources && bShaderUsesBindfulResources;
474 Объявляет — const bool bApplySamplerTables = !bShaderUsesBindlessSamplers && bShaderUsesBindfulSamplers;
476 Объявляет — bool bBindlessDescriptorHeaps = false;
477 Объявляет — bool bSetExplicitDescriptorCache = false;
479 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
481   Объявляет — FD3D12BindlessDescriptorManager& BindlessManager = GetParentDevice()->GetBindlessDescriptorManager();
484   Если (bShaderUsesBindlessResources && BindlessManager.GetConfiguration() == ERHIBindlessConfiguration::RayTracing)
487     Вызывает check(bShaderUsesBindlessSamplers)
490     Вызывает check(!bShaderUsesBindfulResources)
493     Объявляет — FD3D12ExplicitDescriptorCache TransientDescriptorCache(GetParentDevice(), 1);
494     Вызывает TransientDescriptorCache.Init(0, 0, 0, ERHIBindlessConfiguration::RayTracing)
496     Вызывает GetDescriptorCache()->SetExplicitDescriptorCache(TransientDescriptorCache)
498     Записывает в bSetExplicitDescriptorCache значение true
500   Иначе
500     Если (IsBindlessFullyEnabled(BindlessManager.GetConfiguration()))
502       Вызывает check(bShaderUsesBindlessResources || !bShaderUsesBindfulResources)
503       Вызывает check(bShaderUsesBindlessSamplers || !bShaderUsesBindfulSamplers)
505       Записывает в bBindlessDescriptorHeaps значение true
507     Иначе
507       Если (IsBindlessEnabledForAnyGraphics(BindlessManager.GetConfiguration()))
509         Объявляет — const bool bAnyBindless = (bShaderUsesBindlessResources || bShaderUsesBindlessSamplers);
510         Объявляет — const bool bAnyBindful = (bShaderUsesBindfulResources || bShaderUsesBindfulSamplers);
512         Вызывает check(bAnyBindless != bAnyBindful || !bAnyBindful)
514         Записывает в bBindlessDescriptorHeaps значение bAnyBindless
516       Иначе
518         Вызывает check(!bShaderUsesBindlessResources && !bShaderUsesBindlessSamplers)
523 Объявляет — const bool bDescriptorHeapsChanged = bSetExplicitDescriptorCache || InternalSetDescriptorHeaps(bBindlessDescriptorHeaps);
524 Объявляет — const bool bRootSignatureChanged = InternalSetRootSignature(PipelineType, PSOCommonData->RootSignature, bDescriptorHeapsChanged);
527 Вызывает InternalSetPipelineState(PSOCommonData->PipelineState)
529 Если (bRootSignatureChanged)
531   Вызывает CmdContext.BindDiagnosticBuffer(PSOCommonData->RootSignature, PipelineType)
535 Если (PipelineType == ED3D12PipelineType::Compute && CmdContext.IsAsyncComputeContext())
537   Вызывает CmdContext.SetAsyncComputeBudgetInternal(PipelineState.Compute.ComputeBudget)
540 Если (PipelineType == ED3D12PipelineType::Graphics)
543   Если (bNeedSetVB)
545     Записывает в bNeedSetVB значение false
547     Вызывает DescriptorCache.SetVertexBuffers(PipelineState.Graphics.VBCache)
549   Если (bNeedSetViewports)
551     Записывает в bNeedSetViewports значение false
552     Вызывает CmdContext.GraphicsCommandList()->RSSetViewports(PipelineState.Graphics.CurrentNumberOfViewports, PipelineState.Graphics.CurrentViewport)
554   Если (bNeedSetScissorRects)
556     Записывает в bNeedSetScissorRects значение false
557     Вызывает CmdContext.GraphicsCommandList()->RSSetScissorRects(PipelineState.Graphics.CurrentNumberOfScissorRects, PipelineState.Graphics.CurrentScissorRects)
559   Если (bNeedSetPrimitiveTopology)
561     Записывает в bNeedSetPrimitiveTopology значение false
562     Вызывает CmdContext.GraphicsCommandList()->IASetPrimitiveTopology(PipelineState.Graphics.CurrentPrimitiveTopology)
564   Если (bNeedSetBlendFactor)
566     Записывает в bNeedSetBlendFactor значение false
567     Вызывает CmdContext.GraphicsCommandList()->OMSetBlendFactor(PipelineState.Graphics.CurrentBlendFactor)
569   Если (bNeedSetStencilRef)
571     Записывает в bNeedSetStencilRef значение false
572     Вызывает CmdContext.GraphicsCommandList()->OMSetStencilRef(PipelineState.Graphics.CurrentReferenceStencil)
574   Если (bNeedSetRTs)
576     Записывает в bNeedSetRTs значение false
577     Вызывает DescriptorCache.SetRenderTargets(PipelineState.Graphics.RenderTargetArray, PipelineState.Graphics.CurrentNumberOfRenderTargets, PipelineState.Graphics.CurrentDepthStencilTarget)
579   Если (bNeedSetDepthBounds)
581     Записывает в bNeedSetDepthBounds значение false
582     Вызывает CmdContext.SetDepthBounds(PipelineState.Graphics.MinDepth, PipelineState.Graphics.MaxDepth)
586   Если (bNeedSetShadingRate || bNeedSetShadingRateImage)
588     Записывает в bNeedSetShadingRate значение false
589     Записывает в bNeedSetShadingRateImage значение false
590     Вызывает CmdContext.SetShadingRate(PipelineState.Graphics.DrawShadingRate, PipelineState.Graphics.ShadingRateImage, PipelineState.Graphics.Combiners)
595 Объявляет — const uint32 StartStage = PipelineType == ED3D12PipelineType::Graphics ? 0 : SF_Compute;
596 Объявляет — const uint32 EndStage = PipelineType == ED3D12PipelineType::Graphics ? SF_Compute : SF_NumStandardFrequencies;
604 Если (bApplySamplerTables)
606   Вызывает ApplySamplerTables(PSOCommonData->RootSignature, StartStage, EndStage)
609 Если (bApplyResourceTables)
611   Вызывает ApplyResourceTables(PSOCommonData->RootSignature, StartStage, EndStage)
613 Иначе
613   Если (bShaderUsesBindlessResources)
615     Вызывает ApplyBindlessResources(PSOCommonData->RootSignature, StartStage, EndStage)
618 Вызывает ApplyConstants(PSOCommonData->RootSignature, StartStage, EndStage)
620 Объявляет — int8 RootConstantsSlot = PSOCommonData->RootSignature->GetRootConstantsSlot();
621 Если (PipelineState.Common.bNeedSetRootConstants && RootConstantsSlot >= 0)
623   Записывает в PipelineState.Common.bNeedSetRootConstants значение false
625   Объявляет — uint32 UERootConstants[4];
626   Записывает в UERootConstants[0] значение PipelineState.Common.ShaderRootConstants.X
627   Записывает в UERootConstants[1] значение PipelineState.Common.ShaderRootConstants.Y
628   Записывает в UERootConstants[2] значение PipelineState.Common.ShaderRootConstants.Z
629   Записывает в UERootConstants[3] значение PipelineState.Common.ShaderRootConstants.W
631   Если (PipelineType == ED3D12PipelineType::Compute)
633     Вызывает CmdContext.GraphicsCommandList()->SetComputeRoot32BitConstants(RootConstantsSlot, 4, &UERootConstants[0], 0)
635   Иначе
635     Если (PipelineType == ED3D12PipelineType::Graphics)
637       Вызывает CmdContext.GraphicsCommandList()->SetGraphicsRoot32BitConstants(RootConstantsSlot, 4, &UERootConstants[0], 0)
639     Иначе
641       Вызывает checkNoEntry()
646 Вызывает CmdContext.FlushResourceBarriers()
648 Ветка препроцессора — #if ASSERT_RESOURCE_STATES
649   Объявляет — bool bSucceeded = AssertResourceStates(PipelineType);
650   Вызывает check(bSucceeded)
```

<a id="sym-1269008"></a>

## FD3D12StateCache::ApplyResourceTables

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 654 · function

```
void FD3D12StateCache::ApplyResourceTables(const FD3D12RootSignature * const pRootSignature,uint32 StartStage,uint32 EndStage)
```

AST · строки 654–821

```
656 Объявляет — const bool bUAVs = pRootSignature->HasUAVs();
657 Объявляет — const bool bSRVs = pRootSignature->HasSRVs();
658 Объявляет — const bool bCBVs = pRootSignature->HasCBVs();
662 Объявляет — SRVSlotMask CurrentShaderDirtySRVSlots[SF_NumStandardFrequencies] = {};
663 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
664   Объявляет — CBVSlotMask CurrentShaderDirtyCBVSlots[SF_NumStandardFrequencies] = {};
666 Объявляет — UAVSlotMask CurrentShaderDirtyUAVSlots[SF_NumStandardFrequencies] = {};
667 Объявляет — uint32 NumUAVs[SF_NumStandardFrequencies] = {};
668 Объявляет — uint32 NumSRVs[SF_NumStandardFrequencies] = {};
669 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
670   Объявляет — uint32 NumCBVs[SF_NumStandardFrequencies] = {};
672 Объявляет — uint32 NumViews = 0;
674 Цикл — for (uint32 iTries = 0; iTries < 2; ++iTries)
676   Цикл — for (uint32 Stage = StartStage; Stage < EndStage; ++Stage)
678     Если (ShouldSkipStage(Stage))
680       Переходит к следующей итерации — continue;
683     Если (bUAVs)
685       Объявляет — const UAVSlotMask CurrentShaderUAVRegisterMask = BitMask<UAVSlotMask>(PipelineState.Common.CurrentShaderUAVCounts[Stage]);
686       Записывает в CurrentShaderDirtyUAVSlots[Stage] значение CurrentShaderUAVRegisterMask & PipelineState.Common.UAVCache.DirtySlotMask[Stage]
687       Если (CurrentShaderDirtyUAVSlots[Stage])
689         Вызывает check(D3D12DoesShaderFrequencySupportUAV(static_cast<EShaderFrequency>(Stage)))
691         Если (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_2)
694           Записывает в NumUAVs[Stage] значение pRootSignature->MaxUAVCount(Stage)
696         Иначе
698           Записывает в NumUAVs[Stage] значение PipelineState.Common.CurrentShaderUAVCounts[Stage]
701         Вызывает check(NumUAVs[Stage] > 0 && NumUAVs[Stage] <= MAX_UAVS)
702         Обновляет NumViews операцией += с NumUAVs[Stage]
706     Если (bSRVs)
709       Объявляет — const SRVSlotMask CurrentShaderSRVRegisterMask = BitMask<SRVSlotMask>(PipelineState.Common.CurrentShaderSRVCounts[Stage]);
710       Записывает в CurrentShaderDirtySRVSlots[Stage] значение CurrentShaderSRVRegisterMask & PipelineState.Common.SRVCache.DirtySlotMask[Stage]
711       Если (CurrentShaderDirtySRVSlots[Stage])
713         Если (ResourceBindingTier == D3D12_RESOURCE_BINDING_TIER_1)
716           Записывает в NumSRVs[Stage] значение pRootSignature->MaxSRVCount(Stage)
718         Иначе
720           Записывает в NumSRVs[Stage] значение PipelineState.Common.CurrentShaderSRVCounts[Stage]
723         Вызывает check(NumSRVs[Stage] > 0 && NumSRVs[Stage] <= MAX_SRVS)
724         Обновляет NumViews операцией += с NumSRVs[Stage]
728     Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
729       Если (bCBVs)
731         Объявляет — const CBVSlotMask CurrentShaderCBVRegisterMask = BitMask<CBVSlotMask>(PipelineState.Common.CurrentShaderCBCounts[Stage]);
732         Записывает в CurrentShaderDirtyCBVSlots[Stage] значение CurrentShaderCBVRegisterMask & PipelineState.Common.CBVCache.DirtySlotMask[Stage]
733         Если (CurrentShaderDirtyCBVSlots[Stage])
735           Если (ResourceBindingTier == D3D12_RESOURCE_BINDING_TIER_1)
738             Записывает в NumCBVs[Stage] значение pRootSignature->MaxCBVCount(Stage)
740           Иначе
742             Записывает в NumCBVs[Stage] значение PipelineState.Common.CurrentShaderCBCounts[Stage]
745           Вызывает check(NumCBVs[Stage] > 0 && NumCBVs[Stage] <= MAX_CBS)
746           Обновляет NumViews операцией += с NumCBVs[Stage]
754   Если (!DescriptorCache.GetCurrentViewHeap()->CanReserveSlots(NumViews))
756     Объявляет — const bool bDescriptorHeapsChanged = DescriptorCache.GetCurrentViewHeap()->RollOver();
757     Если (bDescriptorHeapsChanged)
760       Записывает в NumViews значение 0
761       Переходит к следующей итерации — continue;
766   Выходит из ближайшего цикла или switch — break;
769 Объявляет — uint32 ViewHeapSlot = DescriptorCache.GetCurrentViewHeap()->ReserveSlots(NumViews);
772 Если (bUAVs)
775   Объявляет — FD3D12UnorderedAccessViewCache& UAVCache = PipelineState.Common.UAVCache;
777   Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
779     Если (CurrentShaderDirtyUAVSlots[Index])
781       Объявляет — const EShaderFrequency ShaderFrequency = static_cast<EShaderFrequency>(Index);
783       Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor = DescriptorCache.BuildUAVTable(ShaderFrequency, pRootSignature, UAVCache, CurrentShaderDirtyUAVSlots[Index], NumUAVs[Index], ViewHeapSlot);
784       Вызывает DescriptorCache.SetUAVTable(ShaderFrequency, pRootSignature, UAVCache, NumUAVs[Index], BindDescriptor)
790 Если (bSRVs)
793   Объявляет — FD3D12ShaderResourceViewCache& SRVCache = PipelineState.Common.SRVCache;
795   Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
797     Если (CurrentShaderDirtySRVSlots[Index])
799       Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor = DescriptorCache.BuildSRVTable(static_cast<EShaderFrequency>(Index), pRootSignature, SRVCache, CurrentShaderDirtySRVSlots[Index], NumSRVs[Index], ViewHeapSlot);
800       Вызывает DescriptorCache.SetSRVTable(static_cast<EShaderFrequency>(Index), pRootSignature, SRVCache, NumSRVs[Index], BindDescriptor)
805 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
807   Если (bCBVs)
810     Объявляет — FD3D12ConstantBufferCache& CBVCache = PipelineState.Common.CBVCache;
812     Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
814       Если (CurrentShaderDirtyCBVSlots[Index])
816         Вызывает DescriptorCache.SetConstantBufferViews(static_cast<EShaderFrequency>(Index), pRootSignature, CBVCache, CurrentShaderDirtyCBVSlots[Index], NumCBVs[Index], ViewHeapSlot)
```

<a id="sym-1269009"></a>

## FD3D12StateCache::ApplyBindlessResources

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 823 · function

```
void FD3D12StateCache::ApplyBindlessResources(const FD3D12RootSignature * const pRootSignature,uint32 StartStage,uint32 EndStage)
```

AST · строки 823–895

```
825 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
826   Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
828     Вызывает DescriptorCache.PrepareBindlessViews( static_cast<EShaderFrequency>(Index) , PipelineState.Common.QueuedBindlessSRVs[Index] , PipelineState.Common.QueuedBindlessUAVs[Index])
833     Вызывает PipelineState.Common.QueuedBindlessSRVs[Index].Reset()
834     Вызывает PipelineState.Common.QueuedBindlessUAVs[Index].Reset()
837   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
838     Если (pRootSignature && pRootSignature->HasCBVs())
840       Объявляет — FD3D12ConstantBufferCache& CBVCache = PipelineState.Common.CBVCache;
842       Объявляет — CBVSlotMask CurrentShaderDirtyCBVSlots[SF_NumStandardFrequencies] = {};
843       Объявляет — uint32 NumCBVs[SF_NumStandardFrequencies] = {};
845       Объявляет — uint32 NumViews = 0;
847       Цикл — for (uint32 iTries = 0; iTries < 2; ++iTries)
849         Цикл — for (uint32 Stage = StartStage; Stage < EndStage; ++Stage)
851           Если (ShouldSkipStage(Stage))
853             Переходит к следующей итерации — continue;
856           Объявляет — const uint32 ConstantBufferCount = PipelineState.Common.CurrentShaderCBCounts[Stage];
858           Объявляет — const CBVSlotMask CurrentShaderCBVRegisterMask = BitMask<CBVSlotMask>(ConstantBufferCount);
859           Записывает в CurrentShaderDirtyCBVSlots[Stage] значение CurrentShaderCBVRegisterMask & CBVCache.DirtySlotMask[Stage]
860           Если (CurrentShaderDirtyCBVSlots[Stage])
862             Вызывает check(ConstantBufferCount > 0 && ConstantBufferCount <= MAX_CBS)
864             Записывает в NumCBVs[Stage] значение ConstantBufferCount
865             Обновляет NumViews операцией += с ConstantBufferCount
871         Если (!DescriptorCache.GetCurrentViewHeap()->CanReserveSlots(NumViews))
873           Если (DescriptorCache.GetCurrentViewHeap()->RollOver())
876             Записывает в NumViews значение 0
877             Переходит к следующей итерации — continue;
882       Объявляет — uint32 ViewHeapSlot = DescriptorCache.GetCurrentViewHeap()->ReserveSlots(NumViews);
884       Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
886         Если (CurrentShaderDirtyCBVSlots[Index])
888           Вызывает DescriptorCache.SetConstantBufferViews(static_cast<EShaderFrequency>(Index), pRootSignature, CBVCache, CurrentShaderDirtyCBVSlots[Index], NumCBVs[Index], ViewHeapSlot)
```

<a id="sym-1269010"></a>

## FD3D12StateCache::ApplyConstants

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 897 · function

```
void FD3D12StateCache::ApplyConstants(const FD3D12RootSignature * const pRootSignature,uint32 StartStage,uint32 EndStage)
```

AST · строки 897–930

```
899 Ветка препроцессора — #if !D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
902   Объявляет — CBVSlotMask CurrentShaderDirtyCBVSlots[SF_NumStandardFrequencies] = {};
904   Цикл — for (uint32 Stage = StartStage; Stage < EndStage; ++Stage)
906     Если (ShouldSkipStage(Stage))
908       Переходит к следующей итерации — continue;
911     Объявляет — const CBVSlotMask CurrentShaderCBVRegisterMask = BitMask<CBVSlotMask>(PipelineState.Common.CurrentShaderCBCounts[Stage]);
912     Записывает в CurrentShaderDirtyCBVSlots[Stage] значение CurrentShaderCBVRegisterMask & PipelineState.Common.CBVCache.DirtySlotMask[Stage]
919   Объявляет — FD3D12ConstantBufferCache& CBVCache = PipelineState.Common.CBVCache;
921   Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
923     Если (CurrentShaderDirtyCBVSlots[Index])
925       Вызывает DescriptorCache.SetRootConstantBuffers(static_cast<EShaderFrequency>(Index), pRootSignature, CBVCache, CurrentShaderDirtyCBVSlots[Index], this)
```

<a id="sym-1269011"></a>

## FD3D12StateCache::ApplySamplerTables

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 933 · function

```
void FD3D12StateCache::ApplySamplerTables(const FD3D12RootSignature * const pRootSignature,uint32 StartStage,uint32 EndStage)
```

AST · строки 933–1077

```
935 Объявляет — bool HighLevelCacheMiss = false;
937 Объявляет — FD3D12SamplerStateCache& Cache = PipelineState.Common.SamplerCache;
938 Объявляет — SamplerSlotMask CurrentShaderDirtySamplerSlots[SF_NumStandardFrequencies] = {};
939 Объявляет — uint32 NumSamplers[SF_NumStandardFrequencies + 1] = {};
941 Объявляет — const auto& pfnCalcSamplersNeeded = [&]() { NumSamplers[SF_NumStandardFrequencies] = 0; for (uint32 Stage = StartStage; Stage < EndStage; ++Stage) { if (ShouldSkipStage(Stage)) { continue; } // Note this code assumes the starting register is index 0. const SamplerSlotMask CurrentShaderSamplerRegisterMask = BitMask<SamplerSlotMask>(PipelineState.Common.CurrentShaderSamplerCounts[Stage]); CurrentShaderDirtySamplerSlots[Stage] = CurrentShaderSamplerRegisterMask & Cache.DirtySlotMask[Stage]; if (CurrentShaderDirtySamplerSlots[Stage]) { if (ResourceBindingTier == D3D12_RESOURCE_BINDING_TIER_1) { // Tier 1 HW requires the full number of sampler descriptors defined in the root signature. NumSamplers[Stage] = pRootSignature->MaxSamplerCount(Stage); } else { NumSamplers[Stage] = PipelineState.Common.CurrentShaderSamplerCounts[Stage]; } check(NumSamplers[Stage] > 0 && NumSamplers[Stage] <= MAX_SAMPLERS); NumSamplers[SF_NumStandardFrequencies] += NumSamplers[Stage]; } } };
973 Вызывает pfnCalcSamplersNeeded()
975 Если (DescriptorCache.UsingGlobalSamplerHeap())
977   Объявляет — auto& GlobalSamplerSet = DescriptorCache.GetLocalSamplerSet();
979   Цикл — for (uint32 Stage = StartStage; Stage < EndStage; Stage++)
981     Если (ShouldSkipStage(Stage))
983       Переходит к следующей итерации — continue;
986     Если (CurrentShaderDirtySamplerSlots[Stage] && NumSamplers[Stage])
988       Объявляет — SamplerSlotMask& CurrentDirtySlotMask = Cache.DirtySlotMask[Stage];
989       Объявляет — FD3D12SamplerState** Samplers = Cache.States[Stage];
991       Объявляет — FD3D12UniqueSamplerTable Table;
992       Записывает в Table.Key.Count значение NumSamplers[Stage]
994       Цикл — for (uint32 i = 0; i < NumSamplers[Stage]; i++)
996         Записывает в Table.Key.SamplerID[i] значение Samplers[i] ? Samplers[i]->ID : 0
997         Вызывает FD3D12SamplerStateCache::CleanSlot(CurrentDirtySlotMask, i)
1000       Объявляет — FD3D12UniqueSamplerTable* CachedTable = GlobalSamplerSet.Find(Table);
1001       Если (CachedTable)
1004         Вызывает check(DescriptorCache.IsHeapSet(GetParentDevice()->GetGlobalSamplerHeap().GetHeap()))
1005         Вызывает check(CachedTable->GPUHandle.ptr)
1006         Если (Stage == SF_Compute)
1008           Объявляет — const uint32 RDTIndex = pRootSignature->SamplerRDTBindSlot(EShaderFrequency(Stage));
1009           Вызывает CmdContext.GraphicsCommandList()->SetComputeRootDescriptorTable(RDTIndex, CachedTable->GPUHandle)
1011         Иначе
1013           Объявляет — const uint32 RDTIndex = pRootSignature->SamplerRDTBindSlot(EShaderFrequency(Stage));
1014           Вызывает CmdContext.GraphicsCommandList()->SetGraphicsRootDescriptorTable(RDTIndex, CachedTable->GPUHandle)
1020         Объявляет — const SamplerSlotMask OutsideCurrentTableRegisterMask = ~BitMask<SamplerSlotMask>(Table.Key.Count);
1021         Вызывает Cache.Dirty(static_cast<EShaderFrequency>(Stage), OutsideCurrentTableRegisterMask)
1023       Иначе
1025         Записывает в HighLevelCacheMiss значение true
1026         Выходит из ближайшего цикла или switch — break;
1031   Если (!HighLevelCacheMiss)
1034     Вызывает INC_DWORD_STAT_BY(STAT_NumReusedSamplerOnlineDescriptors, NumSamplers[SF_NumStandardFrequencies])
1035     Завершает вызов без значения
1039 Если (HighLevelCacheMiss)
1042   Объявляет — const bool bDescriptorHeapsChanged = DescriptorCache.SwitchToContextLocalSamplerHeap();
1043   Если (bDescriptorHeapsChanged)
1046     Вызывает pfnCalcSamplersNeeded()
1050 Объявляет — FD3D12OnlineHeap* const SamplerHeap = DescriptorCache.GetCurrentSamplerHeap();
1051 Вызывает check(DescriptorCache.UsingGlobalSamplerHeap() == false)
1052 Вызывает check(SamplerHeap != &GetParentDevice()->GetGlobalSamplerHeap())
1053 Вызывает check(DescriptorCache.IsHeapSet(SamplerHeap->GetHeap()))
1054 Вызывает check(!DescriptorCache.IsHeapSet(GetParentDevice()->GetGlobalSamplerHeap().GetHeap()))
1056 Если (!SamplerHeap->CanReserveSlots(NumSamplers[SF_NumStandardFrequencies]))
1058   Объявляет — const bool bDescriptorHeapsChanged = SamplerHeap->RollOver();
1059   Если (bDescriptorHeapsChanged)
1062     Вызывает pfnCalcSamplersNeeded()
1065 Объявляет — uint32 SamplerHeapSlot = SamplerHeap->ReserveSlots(NumSamplers[SF_NumStandardFrequencies]);
1067 Цикл — for (uint32 Index = StartStage; Index < EndStage; Index++)
1069   Если (CurrentShaderDirtySamplerSlots[Index])
1071     Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor = DescriptorCache.BuildSamplerTable(static_cast<EShaderFrequency>(Index), pRootSignature, Cache, CurrentShaderDirtySamplerSlots[Index], NumSamplers[Index], SamplerHeapSlot);
1072     Вызывает DescriptorCache.SetSamplerTable(static_cast<EShaderFrequency>(Index), pRootSignature, Cache, NumSamplers[Index], BindDescriptor)
1076 Вызывает SamplerHeap->SetNextSlot(SamplerHeapSlot)
```

<a id="sym-1269012"></a>

## FD3D12StateCache::ApplySamplerTables::__anon248e03b60102

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 942 · function

```
FD3D12StateCache::ApplySamplerTables::__anon248e03b60102()
```

Лямбда AST · строки 942–971

```
941 Захват лямбды — [&]
943 Записывает в NumSamplers[SF_NumStandardFrequencies] значение 0
945 Цикл — for (uint32 Stage = StartStage; Stage < EndStage; ++Stage)
947   Если (ShouldSkipStage(Stage))
949     Переходит к следующей итерации — continue;
953   Объявляет — const SamplerSlotMask CurrentShaderSamplerRegisterMask = BitMask<SamplerSlotMask>(PipelineState.Common.CurrentShaderSamplerCounts[Stage]);
954   Записывает в CurrentShaderDirtySamplerSlots[Stage] значение CurrentShaderSamplerRegisterMask & Cache.DirtySlotMask[Stage]
955   Если (CurrentShaderDirtySamplerSlots[Stage])
957     Если (ResourceBindingTier == D3D12_RESOURCE_BINDING_TIER_1)
960       Записывает в NumSamplers[Stage] значение pRootSignature->MaxSamplerCount(Stage)
962     Иначе
964       Записывает в NumSamplers[Stage] значение PipelineState.Common.CurrentShaderSamplerCounts[Stage]
967     Вызывает check(NumSamplers[Stage] > 0 && NumSamplers[Stage] <= MAX_SAMPLERS)
968     Обновляет NumSamplers[SF_NumStandardFrequencies] операцией += с NumSamplers[Stage]
```

<a id="sym-1269013"></a>

## FD3D12StateCache::SetRootConstants

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1296 · function

```
void FD3D12StateCache::SetRootConstants(const FUint32Vector4 & Constants)
```

AST · строки 1296–1303

```
1298 Если (Constants != PipelineState.Common.ShaderRootConstants)
1300   Записывает в PipelineState.Common.ShaderRootConstants значение Constants
1301   Записывает в PipelineState.Common.bNeedSetRootConstants значение true
```

<a id="sym-1269014"></a>

## FD3D12StateCache::ClearUAVs

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1305 · function

```
void FD3D12StateCache::ClearUAVs(EShaderFrequency ShaderStage)
```

AST · строки 1305–1317

```
1307 Объявляет — FD3D12UnorderedAccessViewCache& Cache = PipelineState.Common.UAVCache;
1309 Цикл — for (uint32 i = 0; i < MAX_UAVS; ++i)
1311   Если (Cache.Views[ShaderStage][i] != nullptr)
1313     Вызывает FD3D12UnorderedAccessViewCache::DirtySlot(Cache.DirtySlotMask[ShaderStage], i)
1315   Записывает в Cache.Views[ShaderStage][i] значение nullptr
```

<a id="sym-1269015"></a>

## FD3D12StateCache::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1319 · function

```
void FD3D12StateCache::SetUAV(EShaderFrequency ShaderStage,uint32 SlotIndex,FD3D12UnorderedAccessView * UAV)
```

AST · строки 1319–1378

```
1321 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12SetUnorderedAccessViewTime)
1323 Объявляет — FD3D12UnorderedAccessViewCache& Cache = PipelineState.Common.UAVCache;
1324 Если (Cache.Views[ShaderStage][SlotIndex] == UAV)
1326   Завершает вызов без значения
1330 Объявляет — const bool bIsCompute = ShaderStage == SF_Compute;
1331 Записывает в Cache.StartSlot[ShaderStage] значение bIsCompute ? FMath::Min(SlotIndex, Cache.StartSlot[ShaderStage]) : 0
1333 Записывает в Cache.Views[ShaderStage][SlotIndex] значение UAV
1334 Вызывает FD3D12UnorderedAccessViewCache::DirtySlot(Cache.DirtySlotMask[ShaderStage], SlotIndex)
1336 Если (UAV)
1338   Записывает в Cache.Resources[ShaderStage][SlotIndex] значение UAV->GetResource()
1340   Объявляет — FD3D12Resource* CounterResource = UAV->GetCounterResource();
1341   Если (CounterResource)
1343     Вызывает checkNoEntry()
1374 Иначе
1376   Записывает в Cache.Resources[ShaderStage][SlotIndex] значение nullptr
```

<a id="sym-1269016"></a>

## FD3D12StateCache::SetBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1380 · function

```
void FD3D12StateCache::SetBlendFactor(const float BlendFactor[4])
```

AST · строки 1380–1387

```
1382 Если (FMemory::Memcmp(PipelineState.Graphics.CurrentBlendFactor, BlendFactor, sizeof(PipelineState.Graphics.CurrentBlendFactor)))
1384   Вызывает FMemory::Memcpy(PipelineState.Graphics.CurrentBlendFactor, BlendFactor, sizeof(PipelineState.Graphics.CurrentBlendFactor))
1385   Записывает в bNeedSetBlendFactor значение true
```

<a id="sym-1269017"></a>

## FD3D12StateCache::SetStencilRef

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1389 · function

```
void FD3D12StateCache::SetStencilRef(uint32 StencilRef)
```

AST · строки 1389–1396

```
1391 Если (PipelineState.Graphics.CurrentReferenceStencil != StencilRef)
1393   Записывает в PipelineState.Graphics.CurrentReferenceStencil значение StencilRef
1394   Записывает в bNeedSetStencilRef значение true
```

<a id="sym-1269018"></a>

## FD3D12StateCache::SetNewShaderData

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1398 · function

```
void FD3D12StateCache::SetNewShaderData(EShaderFrequency InFrequency,const FD3D12ShaderData * InShaderData)
```

AST · строки 1398–1407

```
1400 Записывает в PipelineState.Common.CurrentShaderSamplerCounts[InFrequency] значение InShaderData ? InShaderData->ResourceCounts.NumSamplers : 0
1401 Записывает в PipelineState.Common.CurrentShaderSRVCounts[InFrequency] значение InShaderData ? InShaderData->ResourceCounts.NumSRVs : 0
1402 Записывает в PipelineState.Common.CurrentShaderCBCounts[InFrequency] значение InShaderData ? InShaderData->ResourceCounts.NumCBs : 0
1403 Записывает в PipelineState.Common.CurrentShaderUAVCounts[InFrequency] значение InShaderData ? InShaderData->ResourceCounts.NumUAVs : 0
1406 Вызывает SetDirtyUniformBuffers(CmdContext, InFrequency)
```

<a id="sym-1269019"></a>

## FD3D12StateCache::SetComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1409 · function

```
void FD3D12StateCache::SetComputePipelineState(FD3D12ComputePipelineState * ComputePipelineState)
```

AST · строки 1409–1435

```
1411 Вызывает check(ComputePipelineState)
1413 Объявляет — FD3D12ComputePipelineState* CurrentComputePipelineState = PipelineState.Compute.CurrentPipelineStateObject;
1414 Объявляет — const bool bForceSet = CurrentComputePipelineState == nullptr;
1416 Если (bForceSet || CurrentComputePipelineState != ComputePipelineState)
1418   Если (bForceSet || CurrentComputePipelineState->RootSignature != ComputePipelineState->RootSignature)
1420     Записывает в PipelineState.Compute.bNeedSetRootSignature значение true
1423   Если (bForceSet || CurrentComputePipelineState->GetComputeShader() != ComputePipelineState->GetComputeShader())
1425     Вызывает SetNewShaderData(SF_Compute, FD3D12DynamicRHI::ResourceCast(ComputePipelineState->GetComputeShader()))
1429   Записывает в PipelineState.Common.bNeedSetPSO значение true
1430   Записывает в PipelineState.Compute.CurrentPipelineStateObject значение ComputePipelineState
1433   Вызывает InternalSetPipelineState(ComputePipelineState->PipelineState)
```

<a id="sym-1269020"></a>

## FD3D12StateCache::SetGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1437 · function

```
void FD3D12StateCache::SetGraphicsPipelineState(FD3D12GraphicsPipelineState * GraphicsPipelineState)
```

AST · строки 1437–1502

```
1439 Вызывает check(GraphicsPipelineState)
1441 Объявляет — FD3D12GraphicsPipelineState* CurrentGraphicsPipelineState = PipelineState.Graphics.CurrentPipelineStateObject;
1442 Объявляет — const bool bForceSet = CurrentGraphicsPipelineState == nullptr;
1444 Если (bForceSet || CurrentGraphicsPipelineState != GraphicsPipelineState)
1446   Если (bForceSet || CurrentGraphicsPipelineState->GetVertexShader() != GraphicsPipelineState->GetVertexShader())
1448     Вызывает SetNewShaderData(SF_Vertex, GraphicsPipelineState->GetVertexShader())
1451   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1452     Если (bForceSet || CurrentGraphicsPipelineState->GetMeshShader() != GraphicsPipelineState->GetMeshShader())
1454       Вызывает SetNewShaderData(SF_Mesh, GraphicsPipelineState->GetMeshShader())
1457     Если (bForceSet || CurrentGraphicsPipelineState->GetAmplificationShader() != GraphicsPipelineState->GetAmplificationShader())
1459       Вызывает SetNewShaderData(SF_Amplification, GraphicsPipelineState->GetAmplificationShader())
1463   Если (bForceSet || CurrentGraphicsPipelineState->GetPixelShader() != GraphicsPipelineState->GetPixelShader())
1465     Вызывает SetNewShaderData(SF_Pixel, GraphicsPipelineState->GetPixelShader())
1468   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1469     Если (bForceSet || CurrentGraphicsPipelineState->GetGeometryShader() != GraphicsPipelineState->GetGeometryShader())
1471       Вызывает SetNewShaderData(SF_Geometry, GraphicsPipelineState->GetGeometryShader())
1476   Если (bForceSet || CurrentGraphicsPipelineState->RootSignature != GraphicsPipelineState->RootSignature)
1478     Записывает в PipelineState.Graphics.bNeedSetRootSignature значение true
1481   Записывает в PipelineState.Graphics.StreamStrides значение GraphicsPipelineState->StreamStrides
1484   Записывает в PipelineState.Common.bNeedSetPSO значение true
1485   Записывает в PipelineState.Graphics.CurrentPipelineStateObject значение GraphicsPipelineState
1487   Объявляет — EPrimitiveType PrimitiveType = GraphicsPipelineState->PipelineStateInitializer.PrimitiveType;
1488   Если (PipelineState.Graphics.CurrentPrimitiveType != PrimitiveType)
1490     Записывает в PipelineState.Graphics.CurrentPrimitiveType значение PrimitiveType
1491     Записывает в PipelineState.Graphics.CurrentPrimitiveTopology значение GetD3D12PrimitiveType(PrimitiveType)
1492     Записывает в bNeedSetPrimitiveTopology значение true
1494     Операция — static_assert(PT_Num == 6, "This computation needs to be updated, matching that of GetVertexCountForPrimitiveCount()");
1495     Записывает в PipelineState.Graphics.PrimitiveTypeFactor значение (PrimitiveType == PT_TriangleList) ? 3 : (PrimitiveType == PT_LineList) ? 2 : (PrimitiveType == PT_RectList) ? 3 : 1
1496     Записывает в PipelineState.Graphics.PrimitiveTypeOffset значение (PrimitiveType == PT_TriangleStrip) ? 2 : 0
1500   Вызывает InternalSetPipelineState(GraphicsPipelineState->PipelineState)
```

<a id="sym-1269021"></a>

## FD3D12StateCache::InternalSetIndexBuffer

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1504 · function

```
void FD3D12StateCache::InternalSetIndexBuffer(FD3D12Resource * Resource)
```

AST · строки 1504–1513

```
1506 Вызывает CmdContext.UpdateResidency(Resource)
1507 Вызывает CmdContext.GraphicsCommandList()->IASetIndexBuffer(&PipelineState.Graphics.IBCache.CurrentIndexBufferView)
1509 Если (Resource->RequiresResourceStateTracking())
1511   Вызывает check(Resource->GetSubresourceCount() == 1)
```

<a id="sym-1269022"></a>

## FD3D12StateCache::InternalSetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1515 · function

```
void FD3D12StateCache::InternalSetStreamSource(FD3D12ResourceLocation * VertexBufferLocation,uint32 StreamIndex,uint32 Stride,uint32 Offset)
```

AST с фрагментами · строки 1515–1561

```
1518 Вызывает check(VertexBufferLocation == nullptr || VertexBufferLocation->GetResource())
1520 Вызывает check(StreamIndex < ARRAYSIZE(PipelineState.Graphics.VBCache.CurrentVertexBufferResources))
1522 Вложенное определение — __declspec(align(16)) D3D12_VERTEX_BUFFER_VIEW NewView;
```

<a id="sym-1269023"></a>

## FD3D12StateCache::SetShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1563 · function

```
void FD3D12StateCache::SetShaderResourceView(EShaderFrequency ShaderFrequency,FD3D12ShaderResourceView * SRV,uint32 ResourceIndex)
```

AST с фрагментами · строки 1563–1606

```
1567 Вызывает check(ResourceIndex < MAX_SRVS)
1568 Объявляет — FD3D12ShaderResourceViewCache& Cache = PipelineState.Common.SRVCache;
1569 Объявляет — auto& CurrentShaderResourceViews = Cache.Views[ShaderFrequency];
1573 Если (SRV && SRV->GetResource() == nullptr)
1575   Записывает в SRV значение nullptr
1578 Если ((CurrentShaderResourceViews[ResourceIndex] != SRV) || GD3D12SkipStateCaching)
1580   Если (SRV != nullptr)
1583     Записывает в bSRVSCleared значение false
1585     Обновляет Cache.BoundMask[ShaderFrequency] операцией |= с ((SRVSlotMask)1 << ResourceIndex)
1586     Записывает в Cache.Resources[ShaderFrequency][ResourceIndex] значение SRV->GetResource()
1588   Иначе
1590     Обновляет Cache.BoundMask[ShaderFrequency] операцией &= с ~((SRVSlotMask)1 << ResourceIndex)
1591     Записывает в Cache.Resources[ShaderFrequency][ResourceIndex] значение nullptr
1595   Записывает в Cache.MaxBoundIndex[ShaderFrequency] значение (Cache.BoundMask[ShaderFrequency] == 0)? INDEX_NONE : #if MAX_SRVS > 32 FMath::FloorLog2_64(Cache.BoundMask[ShaderFrequency])
1599   Операция — #else
1600   Вызывает FMath::FloorLog2(Cache.BoundMask[ShaderFrequency])
1601   Операция — #endif
1603   Записывает в CurrentShaderResourceViews[ResourceIndex] значение SRV
1604   Вызывает FD3D12ShaderResourceViewCache::DirtySlot(Cache.DirtySlotMask[ShaderFrequency], ResourceIndex)
```

<a id="sym-1269024"></a>

## FD3D12StateCache::SetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1608 · function

```
void FD3D12StateCache::SetRenderTargets(uint32 NumSimultaneousRenderTargets,FD3D12RenderTargetView ** RTArray,FD3D12DepthStencilView * DSTarget)
```

AST · строки 1608–1635

```
1610 Если (PipelineState.Graphics.CurrentDepthStencilTarget != DSTarget)
1612   Записывает в PipelineState.Graphics.CurrentDepthStencilTarget значение DSTarget
1613   Записывает в bNeedSetRTs значение true
1617 Записывает в PipelineState.Graphics.CurrentNumberOfRenderTargets значение 0
1618 Цикл — for (uint32 Index = 0; Index < UE_ARRAY_COUNT(PipelineState.Graphics.RenderTargetArray); ++Index)
1620   Объявляет — FD3D12RenderTargetView* RTV = Index < NumSimultaneousRenderTargets ? RTArray[Index] : nullptr;
1624   Если (RTV)
1626     Операция — PipelineState.Graphics.CurrentNumberOfRenderTargets++
1629   Если (PipelineState.Graphics.RenderTargetArray[Index] != RTV)
1631     Записывает в PipelineState.Graphics.RenderTargetArray[Index] значение RTV
1632     Записывает в bNeedSetRTs значение true
```

<a id="sym-1269025"></a>

## FD3D12StateCache::SetNewBindlessResourcesHeap

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1638 · function

```
void FD3D12StateCache::SetNewBindlessResourcesHeap(FD3D12DescriptorHeap * InHeap)
```

AST · строки 1638–1642

```
1640 Вызывает DescriptorCache.SetBindlessResourcesHeap(InHeap)
1641 Вызывает BindlessHeapsInvalidated()
```

<a id="sym-1269026"></a>

## FD3D12StateCache::SetNewBindlessSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 1644 · function

```
void FD3D12StateCache::SetNewBindlessSamplerHeap(FD3D12DescriptorHeap * InHeap)
```

AST · строки 1644–1648

```
1646 Вызывает DescriptorCache.SetBindlessSamplersHeap(InHeap)
1647 Вызывает BindlessHeapsInvalidated()
```

<a id="sym-1269027"></a>

## FD3D12VertexBufferCache::FD3D12VertexBufferCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 79 · function

```
FD3D12VertexBufferCache::FD3D12VertexBufferCache()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Clear()
```

<a id="sym-1269028"></a>

## FD3D12VertexBufferCache::Clear

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 84 · function

```
void FD3D12VertexBufferCache::Clear()
```

AST · строки 84–91

```
86 Вызывает FMemory::Memzero(CurrentVertexBufferViews, sizeof(CurrentVertexBufferViews))
87 Вызывает FMemory::Memzero(CurrentVertexBufferResources, sizeof(CurrentVertexBufferResources))
88 Вызывает FMemory::Memzero(Resources, sizeof(Resources))
89 Записывает в MaxBoundVertexBufferIndex значение INDEX_NONE
90 Записывает в BoundVBMask значение 0
```

<a id="sym-1269029"></a>

## FD3D12IndexBufferCache::FD3D12IndexBufferCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 102 · function

```
FD3D12IndexBufferCache::FD3D12IndexBufferCache()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Clear()
```

<a id="sym-1269030"></a>

## FD3D12IndexBufferCache::Clear

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 107 · function

```
void FD3D12IndexBufferCache::Clear()
```

AST · строки 107–110

```
109 Вызывает FMemory::Memzero(&CurrentIndexBufferView, sizeof(CurrentIndexBufferView))
```

<a id="sym-1269031"></a>

## FD3D12ResourceCache::CleanSlot

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 118 · function

```
void FD3D12ResourceCache::CleanSlot(ResourceSlotMask & SlotMask,uint32 SlotIndex)
```

AST · строки 118–121

```
120 Обновляет SlotMask операцией &= с ~((ResourceSlotMask)1 << SlotIndex)
```

<a id="sym-1269032"></a>

## FD3D12ResourceCache::CleanSlots

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 123 · function

```
void FD3D12ResourceCache::CleanSlots(ResourceSlotMask & SlotMask,uint32 NumSlots)
```

AST · строки 123–126

```
125 Обновляет SlotMask операцией &= с (NumSlots >= std::numeric_limits<ResourceSlotMask>::digits) ? 0 : ~(((ResourceSlotMask)1 << NumSlots) - 1)
```

<a id="sym-1269033"></a>

## FD3D12ResourceCache::DirtySlot

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 128 · function

```
void FD3D12ResourceCache::DirtySlot(ResourceSlotMask & SlotMask,uint32 SlotIndex)
```

AST · строки 128–131

```
130 Обновляет SlotMask операцией |= с ((ResourceSlotMask)1 << SlotIndex)
```

<a id="sym-1269034"></a>

## FD3D12ResourceCache::IsSlotDirty

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 133 · function

```
bool FD3D12ResourceCache::IsSlotDirty(const ResourceSlotMask & SlotMask,uint32 SlotIndex)
```

AST · строки 133–136

```
135 Возвращает (SlotMask & ((ResourceSlotMask)1 << SlotIndex)) != 0
```

<a id="sym-1269035"></a>

## FD3D12ResourceCache::Dirty

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 139 · function

```
void FD3D12ResourceCache::Dirty(EShaderFrequency ShaderFrequency,const ResourceSlotMask & SlotMask=-1)
```

AST · строки 139–143

```
141 Вызывает checkSlow(ShaderFrequency < UE_ARRAY_COUNT(DirtySlotMask))
142 Обновляет DirtySlotMask[ShaderFrequency] операцией |= с SlotMask
```

<a id="sym-1269036"></a>

## FD3D12ResourceCache::DirtyGraphics

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 146 · function

```
void FD3D12ResourceCache::DirtyGraphics(const ResourceSlotMask & SlotMask=-1)
```

AST · строки 146–153

```
148 Вызывает Dirty(SF_Vertex, SlotMask)
149 Вызывает Dirty(SF_Mesh, SlotMask)
150 Вызывает Dirty(SF_Amplification, SlotMask)
151 Вызывает Dirty(SF_Pixel, SlotMask)
152 Вызывает Dirty(SF_Geometry, SlotMask)
```

<a id="sym-1269037"></a>

## FD3D12ResourceCache::DirtyCompute

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 156 · function

```
void FD3D12ResourceCache::DirtyCompute(const ResourceSlotMask & SlotMask=-1)
```

Передаёт управление Dirty с аргументами SF_Compute, SlotMask. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Dirty(SF_Compute, SlotMask)
```

<a id="sym-1269038"></a>

## FD3D12ResourceCache::DirtyAll

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 162 · function

```
void FD3D12ResourceCache::DirtyAll(const ResourceSlotMask & SlotMask=-1)
```

AST · строки 162–166

```
164 Вызывает DirtyGraphics(SlotMask)
165 Вызывает DirtyCompute(SlotMask)
```

<a id="sym-1269039"></a>

## FD3D12ConstantBufferCache::FD3D12ConstantBufferCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 173 · function

```
FD3D12ConstantBufferCache::FD3D12ConstantBufferCache()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Clear()
```

<a id="sym-1269040"></a>

## FD3D12ConstantBufferCache::Clear

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 178 · function

```
void FD3D12ConstantBufferCache::Clear()
```

AST · строки 178–187

```
180 Вызывает DirtyAll()
182 Вызывает FMemory::Memzero(CurrentGPUVirtualAddress, sizeof(CurrentGPUVirtualAddress))
183 Вызывает FMemory::Memzero(Resources, sizeof(Resources))
184 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
185   Вызывает FMemory::Memzero(CBHandles, sizeof(CBHandles))
```

<a id="sym-1269041"></a>

## FD3D12ShaderResourceViewCache::FD3D12ShaderResourceViewCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 198 · function

```
FD3D12ShaderResourceViewCache::FD3D12ShaderResourceViewCache()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Clear()
```

<a id="sym-1269042"></a>

## FD3D12ShaderResourceViewCache::Clear

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 203 · function

```
void FD3D12ShaderResourceViewCache::Clear()
```

AST · строки 203–222

```
205 Вызывает DirtyAll()
207 Вызывает FMemory::Memzero(Resources)
208 Вызывает FMemory::Memzero(BoundMask)
210 Перебор — for (int32& Index : MaxBoundIndex)
212   Записывает в Index значение INDEX_NONE
215 Цикл — for (int32 FrequencyIdx = 0; FrequencyIdx < SF_NumStandardFrequencies; ++FrequencyIdx)
217   Цикл — for (int32 SRVIdx = 0; SRVIdx < MAX_SRVS; ++SRVIdx)
219     Записывает в Views[FrequencyIdx][SRVIdx] значение nullptr
```

<a id="sym-1269043"></a>

## FD3D12UnorderedAccessViewCache::FD3D12UnorderedAccessViewCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 233 · function

```
FD3D12UnorderedAccessViewCache::FD3D12UnorderedAccessViewCache()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает Clear()
```

<a id="sym-1269044"></a>

## FD3D12UnorderedAccessViewCache::Clear

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 238 · function

```
void FD3D12UnorderedAccessViewCache::Clear()
```

AST · строки 238–249

```
240 Вызывает DirtyAll()
242 Вызывает FMemory::Memzero(Views)
243 Вызывает FMemory::Memzero(Resources)
245 Перебор — for (uint32& Index : StartSlot)
247   Записывает в Index значение INDEX_NONE
```

<a id="sym-1269045"></a>

## FD3D12SamplerStateCache::FD3D12SamplerStateCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 258 · function

```
FD3D12SamplerStateCache::FD3D12SamplerStateCache()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Clear()
```

<a id="sym-1269046"></a>

## FD3D12SamplerStateCache::Clear

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 263 · function

```
void FD3D12SamplerStateCache::Clear()
```

AST · строки 263–268

```
265 Вызывает DirtyAll()
267 Вызывает FMemory::Memzero(States)
```

<a id="sym-1269047"></a>

## GetD3D12PrimitiveType

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 274 · function

```
D3D_PRIMITIVE_TOPOLOGY GetD3D12PrimitiveType(uint32 PrimitiveType)
```

AST с фрагментами · строки 274–294

```
276 Объявляет — static const uint8 D3D12PrimitiveType[] = { D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, // PT_TriangleList D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP, // PT_TriangleStrip D3D_PRIMITIVE_TOPOLOGY_LINELIST, // PT_LineList 0, // PT_QuadList D3D_PRIMITIVE_TOPOLOGY_POINTLIST, // PT_PointList #if defined(D3D12RHI_PRIMITIVE_TOPOLOGY_RECTLIST) // PT_RectList D3D_PRIMITIVE_TOPOLOGY_RECTLIST, #else 0, #endif };
289 Операция — static_assert(UE_ARRAY_COUNT(D3D12PrimitiveType) == PT_Num, "Primitive lookup table is wrong size");
291 Объявляет — D3D_PRIMITIVE_TOPOLOGY D3DType = (D3D_PRIMITIVE_TOPOLOGY) D3D12PrimitiveType[PrimitiveType];
292 Вызывает checkf(D3DType, TEXT("Unknown primitive type: %u"), PrimitiveType)
293 Возвращает D3DType
```

<a id="sym-1269048"></a>

## FD3D12StateCache::__anon1ff924160108::FGraphicsState::FGraphicsState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 379 · function

```
FD3D12StateCache::__anon1ff924160108::FGraphicsState::FGraphicsState()
```

AST · строки 379–385

```
381 Перебор — for (auto& Combiner : Combiners)
383   Записывает в Combiner значение EVRSRateCombiner::VRSRB_Passthrough
```

<a id="sym-1269049"></a>

## FD3D12StateCache::InternalSetIndexBuffer

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 429 · prototype

```
void FD3D12StateCache::InternalSetIndexBuffer(FD3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269021)

<a id="sym-1269050"></a>

## FD3D12StateCache::InternalSetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 430 · prototype

```
void FD3D12StateCache::InternalSetStreamSource(FD3D12ResourceLocation * VertexBufferLocation,uint32 StreamIndex,uint32 Stride,uint32 Offset)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269022)

<a id="sym-1269051"></a>

## FD3D12StateCache::InternalSetDescriptorHeaps

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 432 · prototype

```
bool FD3D12StateCache::InternalSetDescriptorHeaps(bool bBindless)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269003)

<a id="sym-1269052"></a>

## FD3D12StateCache::InternalSetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 433 · prototype

```
bool FD3D12StateCache::InternalSetRootSignature(ED3D12PipelineType InPipelineType,const FD3D12RootSignature * InRootSignature,bool bForce)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269005)

<a id="sym-1269053"></a>

## FD3D12StateCache::InternalSetPipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 434 · prototype

```
void FD3D12StateCache::InternalSetPipelineState(FD3D12PipelineState * InPipelineState)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269006)

<a id="sym-1269054"></a>

## FD3D12StateCache::SetDirtyUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 443 · function

```
void FD3D12StateCache::SetDirtyUniformBuffers(ContextType & Context,EShaderFrequency Frequency)
```

AST · строки 443–446

```
445 Записывает в Context.DirtyUniformBuffers[Frequency] значение 0xffff
```

<a id="sym-1269055"></a>

## FD3D12StateCache::GetDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 450 · function

```
FD3D12DescriptorCache * FD3D12StateCache::GetDescriptorCache()
```

Применяет унарный оператор & к DescriptorCache и возвращает результат.

AST · строки 450–453

```
452 Возвращает &DescriptorCache
```

<a id="sym-1269056"></a>

## FD3D12StateCache::GetGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 455 · function

```
FD3D12GraphicsPipelineState * FD3D12StateCache::GetGraphicsPipelineState() const
```

AST · строки 455–458

```
457 Возвращает PipelineState.Graphics.CurrentPipelineStateObject
```

<a id="sym-1269057"></a>

## FD3D12StateCache::GetComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 460 · function

```
FD3D12ComputePipelineState * FD3D12StateCache::GetComputePipelineState() const
```

AST · строки 460–463

```
462 Возвращает PipelineState.Compute.CurrentPipelineStateObject
```

<a id="sym-1269058"></a>

## FD3D12StateCache::GetGraphicsPipelinePrimitiveType

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 465 · function

```
EPrimitiveType FD3D12StateCache::GetGraphicsPipelinePrimitiveType() const
```

AST · строки 465–468

```
467 Возвращает PipelineState.Graphics.CurrentPrimitiveType
```

<a id="sym-1269059"></a>

## FD3D12StateCache::GetVertexCount

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 470 · function

```
uint32 FD3D12StateCache::GetVertexCount(uint32 NumPrimitives)
```

AST · строки 470–473

```
472 Возвращает PipelineState.Graphics.PrimitiveTypeFactor * NumPrimitives + PipelineState.Graphics.PrimitiveTypeOffset
```

<a id="sym-1269060"></a>

## FD3D12StateCache::ClearSRVs

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 475 · prototype

```
void FD3D12StateCache::ClearSRVs()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268991)

<a id="sym-1269061"></a>

## FD3D12StateCache::ClearResourceViewCaches

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 477 · prototype

```
void FD3D12StateCache::ClearResourceViewCaches(EShaderFrequency ShaderFrequency,FD3D12ResourceLocation * & ResourceLocation,EShaderParameterTypeMask ShaderParameterTypeMask)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268992)

<a id="sym-1269062"></a>

## FD3D12StateCache::SetShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 479 · prototype

```
void FD3D12StateCache::SetShaderResourceView(EShaderFrequency ShaderFrequency,FD3D12ShaderResourceView * SRV,uint32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269023)

<a id="sym-1269063"></a>

## FD3D12StateCache::SetScissorRects

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 481 · prototype

```
void FD3D12StateCache::SetScissorRects(uint32 Count,const D3D12_RECT * const ScissorRects)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269002)

<a id="sym-1269064"></a>

## FD3D12StateCache::SetScissorRect

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 482 · prototype

```
void FD3D12StateCache::SetScissorRect(const D3D12_RECT & ScissorRect)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269001)

<a id="sym-1269065"></a>

## FD3D12StateCache::GetScissorRect

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 484 · function

```
D3D12_STATE_CACHE_INLINE const D3D12_RECT & FD3D12StateCache::GetScissorRect(int32 Index=0) const
```

Возвращает результат индексирования PipelineState.Graphics.CurrentScissorRects значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа PipelineState.Graphics.CurrentScissorRects.

Границы Ctags · строки 484–487

```
486 Возвращает PipelineState.Graphics.CurrentScissorRects[Index]
```

<a id="sym-1269066"></a>

## FD3D12StateCache::SetViewport

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 489 · prototype

```
void FD3D12StateCache::SetViewport(const D3D12_VIEWPORT & Viewport)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268998)

<a id="sym-1269067"></a>

## FD3D12StateCache::SetViewports

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 490 · prototype

```
void FD3D12StateCache::SetViewports(uint32 Count,const D3D12_VIEWPORT * const Viewports)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268999)

<a id="sym-1269068"></a>

## FD3D12StateCache::GetNumViewports

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 492 · function

```
D3D12_STATE_CACHE_INLINE uint32 FD3D12StateCache::GetNumViewports() const
```

AST · строки 492–495

```
494 Возвращает PipelineState.Graphics.CurrentNumberOfViewports
```

<a id="sym-1269069"></a>

## FD3D12StateCache::GetViewport

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 497 · function

```
D3D12_STATE_CACHE_INLINE const D3D12_VIEWPORT & FD3D12StateCache::GetViewport(int32 Index=0) const
```

Возвращает результат индексирования PipelineState.Graphics.CurrentViewport значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа PipelineState.Graphics.CurrentViewport.

Границы Ctags · строки 497–500

```
499 Возвращает PipelineState.Graphics.CurrentViewport[Index]
```

<a id="sym-1269070"></a>

## FD3D12StateCache::GetViewports

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 502 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::GetViewports(uint32 * Count,D3D12_VIEWPORT * Viewports) const
```

AST · строки 502–521

```
504 Вызывает check(*Count)
505 Если (Viewports)
508   Объявляет — const int32 StorageSizeCount = (int32)(*Count);
509   Объявляет — const int32 CopyCount = FMath::Min(FMath::Min(StorageSizeCount, (int32)PipelineState.Graphics.CurrentNumberOfViewports), D3D12_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE);
510   Если (CopyCount > 0)
512     Вызывает FMemory::Memcpy(Viewports, &PipelineState.Graphics.CurrentViewport[0], sizeof(D3D12_VIEWPORT) * CopyCount)
515   Если (StorageSizeCount > CopyCount)
517     Вызывает FMemory::Memset(&Viewports[CopyCount], 0, sizeof(D3D12_VIEWPORT) * (StorageSizeCount - CopyCount))
520 Записывает в *Count значение PipelineState.Graphics.CurrentNumberOfViewports
```

<a id="sym-1269071"></a>

## FD3D12StateCache::SetSamplerState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 523 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::SetSamplerState(EShaderFrequency ShaderFrequency,FD3D12SamplerState * SamplerState,uint32 SamplerIndex)
```

AST · строки 523–532

```
525 Вызывает check(SamplerIndex < MAX_SAMPLERS)
526 Объявляет — auto& Samplers = PipelineState.Common.SamplerCache.States[ShaderFrequency];
527 Если ((Samplers[SamplerIndex] != SamplerState) || GD3D12SkipStateCaching)
529   Записывает в Samplers[SamplerIndex] значение SamplerState
530   Вызывает FD3D12SamplerStateCache::DirtySlot(PipelineState.Common.SamplerCache.DirtySlotMask[ShaderFrequency], SamplerIndex)
```

<a id="sym-1269072"></a>

## FD3D12StateCache::SetConstantsFromUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 534 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::SetConstantsFromUniformBuffer(EShaderFrequency ShaderFrequency,uint32 SlotIndex,FD3D12UniformBuffer * UniformBuffer)
```

AST · строки 534–570

```
536 Вызывает check(SlotIndex < MAX_CBS)
537 Объявляет — FD3D12ConstantBufferCache& CBVCache = PipelineState.Common.CBVCache;
538 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS& CurrentGPUVirtualAddress = CBVCache.CurrentGPUVirtualAddress[ShaderFrequency][SlotIndex];
540 Если (UniformBuffer && UniformBuffer->ResourceLocation.GetGPUVirtualAddress())
542   Объявляет — const FD3D12ResourceLocation& ResourceLocation = UniformBuffer->ResourceLocation;
544   Если (ResourceLocation.GetGPUVirtualAddress() != CurrentGPUVirtualAddress)
546     Записывает в CurrentGPUVirtualAddress значение ResourceLocation.GetGPUVirtualAddress()
547     Записывает в CBVCache.Resources[ShaderFrequency][SlotIndex] значение ResourceLocation.GetResource()
548     Вызывает FD3D12ConstantBufferCache::DirtySlot(CBVCache.DirtySlotMask[ShaderFrequency], SlotIndex)
551   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
552     Записывает в CBVCache.CBHandles[ShaderFrequency][SlotIndex] значение UniformBuffer->View->GetOfflineCpuHandle()
555 Иначе
555   Если (CurrentGPUVirtualAddress != 0)
557     Записывает в CurrentGPUVirtualAddress значение 0
558     Записывает в CBVCache.Resources[ShaderFrequency][SlotIndex] значение {}
559     Вызывает FD3D12ConstantBufferCache::DirtySlot(CBVCache.DirtySlotMask[ShaderFrequency], SlotIndex)
560     Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
561       Записывает в CBVCache.CBHandles[ShaderFrequency][SlotIndex].ptr значение 0
564   Иначе
566     Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
567       Записывает в CBVCache.CBHandles[ShaderFrequency][SlotIndex].ptr значение 0
```

<a id="sym-1269073"></a>

## FD3D12StateCache::SetConstantBuffer

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 572 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::SetConstantBuffer(EShaderFrequency ShaderFrequency,FD3D12ConstantBuffer & Buffer,bool bDiscardSharedConstants)
```

AST · строки 572–592

```
574 Объявляет — FD3D12ResourceLocation Location(GetParentDevice());
576 Если (Buffer.Version(Location, bDiscardSharedConstants))
579   Объявляет — const uint32 SlotIndex = 0;
581   Объявляет — FD3D12ConstantBufferCache& CBVCache = PipelineState.Common.CBVCache;
582   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS& CurrentGPUVirtualAddress = CBVCache.CurrentGPUVirtualAddress[ShaderFrequency][SlotIndex];
583   Вызывает check(Location.GetGPUVirtualAddress() != CurrentGPUVirtualAddress)
584   Записывает в CurrentGPUVirtualAddress значение Location.GetGPUVirtualAddress()
585   Записывает в CBVCache.Resources[ShaderFrequency][SlotIndex] значение Location.GetResource()
586   Вызывает FD3D12ConstantBufferCache::DirtySlot(CBVCache.DirtySlotMask[ShaderFrequency], SlotIndex)
588   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
589     Записывает в CBVCache.CBHandles[ShaderFrequency][SlotIndex] значение Buffer.GetOfflineCpuHandle()
```

<a id="sym-1269074"></a>

## FD3D12StateCache::SetBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 594 · prototype

```
void FD3D12StateCache::SetBlendFactor(const float BlendFactor[4])
```

[Разбор связанной реализации](symbols-1270.md#sym-1269016)

<a id="sym-1269075"></a>

## FD3D12StateCache::SetStencilRef

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 595 · prototype

```
void FD3D12StateCache::SetStencilRef(uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269017)

<a id="sym-1269076"></a>

## FD3D12StateCache::GetShader

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 597 · function

```
FRHIShader * FD3D12StateCache::GetShader(EShaderFrequency InFrequency)
```

AST · строки 597–609

```
599 Выбор ветви — switch (InFrequency)
601   Ветка SF_Vertex
601     Возвращает GetGraphicsPipelineState()->GetVertexShader()
602   Ветка SF_Mesh
602     Возвращает GetGraphicsPipelineState()->GetMeshShader()
603   Ветка SF_Amplification
603     Возвращает GetGraphicsPipelineState()->GetAmplificationShader()
604   Ветка SF_Pixel
604     Возвращает GetGraphicsPipelineState()->GetPixelShader()
605   Ветка SF_Geometry
605     Возвращает GetGraphicsPipelineState()->GetGeometryShader()
606   Ветка SF_Compute
606     Возвращает GetComputePipelineState()->GetComputeShader()
607   Ветка default
607     Возвращает nullptr
```

<a id="sym-1269077"></a>

## FD3D12StateCache::SetNewShaderData

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 611 · prototype

```
void FD3D12StateCache::SetNewShaderData(EShaderFrequency InFrequency,const FD3D12ShaderData * InShaderData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269018)

<a id="sym-1269078"></a>

## FD3D12StateCache::SetGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 612 · prototype

```
void FD3D12StateCache::SetGraphicsPipelineState(FD3D12GraphicsPipelineState * GraphicsPipelineState)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269020)

<a id="sym-1269079"></a>

## FD3D12StateCache::SetComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 613 · prototype

```
void FD3D12StateCache::SetComputePipelineState(FD3D12ComputePipelineState * ComputePipelineState)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269019)

<a id="sym-1269080"></a>

## FD3D12StateCache::SetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 615 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::SetStreamSource(FD3D12ResourceLocation * VertexBufferLocation,uint32 StreamIndex,uint32 Stride,uint32 Offset)
```

AST · строки 615–619

```
617 Вызывает ensure(Stride == PipelineState.Graphics.StreamStrides[StreamIndex])
618 Вызывает InternalSetStreamSource(VertexBufferLocation, StreamIndex, Stride, Offset)
```

<a id="sym-1269081"></a>

## FD3D12StateCache::SetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 621 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::SetStreamSource(FD3D12ResourceLocation * VertexBufferLocation,uint32 StreamIndex,uint32 Offset)
```

Передаёт управление InternalSetStreamSource с аргументами VertexBufferLocation, StreamIndex, PipelineState.Graphics.StreamStrides[StreamIndex], Offset. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает InternalSetStreamSource(VertexBufferLocation, StreamIndex, PipelineState.Graphics.StreamStrides[StreamIndex], Offset)
```

<a id="sym-1269082"></a>

## FD3D12StateCache::ClearVertexBuffer

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 626 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::ClearVertexBuffer(const FD3D12ResourceLocation * VertexBufferLocation)
```

AST · строки 626–635

```
628 Цикл — for (int32 index = 0; index <= PipelineState.Graphics.VBCache.MaxBoundVertexBufferIndex; ++index)
630   Если (PipelineState.Graphics.VBCache.CurrentVertexBufferResources[index] == VertexBufferLocation)
632     Записывает в PipelineState.Graphics.VBCache.CurrentVertexBufferResources[index] значение nullptr
```

<a id="sym-1269083"></a>

## FD3D12StateCache::ClearVertexBuffers

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 637 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::ClearVertexBuffers()
```

AST · строки 637–641

```
639 Вызывает PipelineState.Graphics.VBCache.Clear()
640 Записывает в bNeedSetVB значение true
```

<a id="sym-1269084"></a>

## FD3D12StateCache::SetIndexBuffer

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 645 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::SetIndexBuffer(const FD3D12ResourceLocation & IndexBufferLocation,DXGI_FORMAT Format,uint32 Offset)
```

AST · строки 645–663

```
647 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS BufferLocation = IndexBufferLocation.GetGPUVirtualAddress() + Offset;
648 Объявляет — UINT SizeInBytes = IndexBufferLocation.GetSize() - Offset;
650 Объявляет — D3D12_INDEX_BUFFER_VIEW& CurrentView = PipelineState.Graphics.IBCache.CurrentIndexBufferView;
652 Если (BufferLocation != CurrentView.BufferLocation || SizeInBytes != CurrentView.SizeInBytes || Format != CurrentView.Format || GD3D12SkipStateCaching)
657   Записывает в CurrentView.BufferLocation значение BufferLocation
658   Записывает в CurrentView.SizeInBytes значение SizeInBytes
659   Записывает в CurrentView.Format значение Format
661   Вызывает InternalSetIndexBuffer(IndexBufferLocation.GetResource())
```

<a id="sym-1269085"></a>

## FD3D12StateCache::FD3D12StateCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 665 · prototype

```
FD3D12StateCache::FD3D12StateCache(FD3D12CommandContext & CmdContext,FRHIGPUMask Node)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268989)

<a id="sym-1269086"></a>

## FD3D12StateCache::~FD3D12StateCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 666 · prototype

```
FD3D12StateCache::~FD3D12StateCache()
```

Явное объявление · строки 666–666

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269087"></a>

## FD3D12StateCache::TransitionComputeState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 670 · function

```
void FD3D12StateCache::TransitionComputeState(ED3D12PipelineType PipelineType)
```

AST · строки 670–680

```
672 Если (LastComputePipelineType != PipelineType)
674   Записывает в PipelineState.Common.bNeedSetPSO значение true
675   Записывает в PipelineState.Common.bNeedSetRootConstants значение true
676   Записывает в PipelineState.Compute.bNeedSetRootSignature значение true
678   Записывает в LastComputePipelineType значение PipelineType
```

<a id="sym-1269088"></a>

## FD3D12StateCache::ApplyState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 685 · prototype

```
void FD3D12StateCache::ApplyState(ERHIPipeline HardwarePipe,ED3D12PipelineType PipelineType)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269007)

<a id="sym-1269089"></a>

## FD3D12StateCache::ApplySamplerTables

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 686 · prototype

```
void FD3D12StateCache::ApplySamplerTables(const FD3D12RootSignature * pRootSignature,uint32 StartStage,uint32 EndStage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 606](symbols-1270.md#sym-1269007)

<a id="sym-1269090"></a>

## FD3D12StateCache::ApplyResourceTables

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 687 · prototype

```
void FD3D12StateCache::ApplyResourceTables(const FD3D12RootSignature * pRootSignature,uint32 StartStage,uint32 EndStage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 611](symbols-1270.md#sym-1269007)

<a id="sym-1269091"></a>

## FD3D12StateCache::ApplyBindlessResources

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 688 · prototype

```
void FD3D12StateCache::ApplyBindlessResources(const FD3D12RootSignature * pRootSignature,uint32 StartStage,uint32 EndStage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 615](symbols-1270.md#sym-1269007)

<a id="sym-1269092"></a>

## FD3D12StateCache::ApplyConstants

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 689 · prototype

```
void FD3D12StateCache::ApplyConstants(const FD3D12RootSignature * pRootSignature,uint32 StartStage,uint32 EndStage)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 618](symbols-1270.md#sym-1269007)

<a id="sym-1269093"></a>

## FD3D12StateCache::DirtyStateForNewCommandList

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 690 · prototype

```
void FD3D12StateCache::DirtyStateForNewCommandList()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268994)

<a id="sym-1269094"></a>

## FD3D12StateCache::DirtyState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 691 · prototype

```
void FD3D12StateCache::DirtyState()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268995)

<a id="sym-1269095"></a>

## FD3D12StateCache::DirtyViewDescriptorTables

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 692 · prototype

```
void FD3D12StateCache::DirtyViewDescriptorTables()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268996)

<a id="sym-1269096"></a>

## FD3D12StateCache::DirtySamplerDescriptorTables

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 693 · prototype

```
void FD3D12StateCache::DirtySamplerDescriptorTables()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268997)

<a id="sym-1269097"></a>

## FD3D12StateCache::AssertResourceStates

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 694 · prototype

```
bool FD3D12StateCache::AssertResourceStates(ED3D12PipelineType PipelineType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269098"></a>

## FD3D12StateCache::SetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 696 · prototype

```
void FD3D12StateCache::SetRenderTargets(uint32 NumSimultaneousRenderTargets,FD3D12RenderTargetView ** RTArray,FD3D12DepthStencilView * DSTarget)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269024)

<a id="sym-1269099"></a>

## FD3D12StateCache::GetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 697 · function

```
D3D12_STATE_CACHE_INLINE void FD3D12StateCache::GetRenderTargets(FD3D12RenderTargetView ** RTArray,uint32 * NumSimultaneousRTs,FD3D12DepthStencilView ** DepthStencilTarget)
```

AST · строки 697–710

```
699 Если (RTArray)
701   Вызывает check(NumSimultaneousRTs)
702   Вызывает FMemory::Memcpy(RTArray, PipelineState.Graphics.RenderTargetArray, sizeof(FD3D12RenderTargetView*)* D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT)
703   Записывает в *NumSimultaneousRTs значение PipelineState.Graphics.CurrentNumberOfRenderTargets
706 Если (DepthStencilTarget)
708   Записывает в *DepthStencilTarget значение PipelineState.Graphics.CurrentDepthStencilTarget
```

<a id="sym-1269100"></a>

## FD3D12StateCache::SetRootConstants

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 712 · prototype

```
void FD3D12StateCache::SetRootConstants(const FUint32Vector4 & Constants)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269013)

<a id="sym-1269101"></a>

## FD3D12StateCache::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 714 · prototype

```
void FD3D12StateCache::SetUAV(EShaderFrequency ShaderStage,uint32 SlotIndex,FD3D12UnorderedAccessView * UAV)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269015)

<a id="sym-1269102"></a>

## FD3D12StateCache::ClearUAVs

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 716 · prototype

```
void FD3D12StateCache::ClearUAVs(EShaderFrequency ShaderStage)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269014)

<a id="sym-1269103"></a>

## FD3D12StateCache::SetDepthBounds

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 718 · function

```
void FD3D12StateCache::SetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 718–727

```
720 Если (PipelineState.Graphics.MinDepth != MinDepth || PipelineState.Graphics.MaxDepth != MaxDepth)
722   Записывает в PipelineState.Graphics.MinDepth значение MinDepth
723   Записывает в PipelineState.Graphics.MaxDepth значение MaxDepth
725   Записывает в bNeedSetDepthBounds значение GSupportsDepthBoundsTest
```

<a id="sym-1269104"></a>

## FD3D12StateCache::SetShadingRate

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 729 · function

```
void FD3D12StateCache::SetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner PerPrimitiveCombiner,EVRSRateCombiner ScreenSpaceCombiner)
```

AST · строки 729–740

```
731 Если (PipelineState.Graphics.DrawShadingRate != ShadingRate || PipelineState.Graphics.Combiners[ED3D12VRSCombinerStages::PerPrimitive] != PerPrimitiveCombiner || PipelineState.Graphics.Combiners[ED3D12VRSCombinerStages::ScreenSpace] != ScreenSpaceCombiner)
735   Записывает в PipelineState.Graphics.DrawShadingRate значение ShadingRate
736   Записывает в PipelineState.Graphics.Combiners[ED3D12VRSCombinerStages::PerPrimitive] значение PerPrimitiveCombiner
737   Записывает в PipelineState.Graphics.Combiners[ED3D12VRSCombinerStages::ScreenSpace] значение ScreenSpaceCombiner
738   Записывает в bNeedSetShadingRate значение GRHISupportsPipelineVariableRateShading
```

<a id="sym-1269105"></a>

## FD3D12StateCache::SetShadingRateImage

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 742 · function

```
void FD3D12StateCache::SetShadingRateImage(FD3D12Resource * ShadingRateImage)
```

AST · строки 742–749

```
744 Если (PipelineState.Graphics.ShadingRateImage != ShadingRateImage)
746   Записывает в PipelineState.Graphics.ShadingRateImage значение ShadingRateImage
747   Записывает в bNeedSetShadingRateImage значение GRHISupportsAttachmentVariableRateShading
```

<a id="sym-1269106"></a>

## FD3D12StateCache::SetComputeBudget

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 751 · function

```
void FD3D12StateCache::SetComputeBudget(EAsyncComputeBudget ComputeBudget)
```

Выполняет присваивание PipelineState.Compute.ComputeBudget из ComputeBudget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 751–754

```
753 Записывает в PipelineState.Compute.ComputeBudget значение ComputeBudget
```

<a id="sym-1269107"></a>

## FD3D12StateCache::FlushComputeShaderCache

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 756 · prototype

```
void FD3D12StateCache::FlushComputeShaderCache(bool bForce=false)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268993)

<a id="sym-1269108"></a>

## FD3D12StateCache::ClearState

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 763 · prototype

```
void FD3D12StateCache::ClearState()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268990)

Комментарий исходника

```
Clears all D3D12 State, setting all input/output resource slots, shaders, input layouts,
predications, scissor rectangles, depth-stencil state, rasterizer state, blend state,
sampler state, and viewports to NULL
```

<a id="sym-1269109"></a>

## FD3D12StateCache::ForceSetComputeRootSignature

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 765 · function

```
void FD3D12StateCache::ForceSetComputeRootSignature()
```

Выполняет присваивание PipelineState.Compute.bNeedSetRootSignature из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–765

```
765 Записывает в PipelineState.Compute.bNeedSetRootSignature значение true
```

<a id="sym-1269110"></a>

## FD3D12StateCache::ForceSetGraphicsRootSignature

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 766 · function

```
void FD3D12StateCache::ForceSetGraphicsRootSignature()
```

Выполняет присваивание PipelineState.Graphics.bNeedSetRootSignature из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 766–766

```
766 Записывает в PipelineState.Graphics.bNeedSetRootSignature значение true
```

<a id="sym-1269111"></a>

## FD3D12StateCache::SetNewBindlessResourcesHeap

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 769 · prototype

```
void FD3D12StateCache::SetNewBindlessResourcesHeap(FD3D12DescriptorHeap * InHeap)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269025)

<a id="sym-1269112"></a>

## FD3D12StateCache::SetNewBindlessSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 770 · prototype

```
void FD3D12StateCache::SetNewBindlessSamplerHeap(FD3D12DescriptorHeap * InHeap)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269026)

<a id="sym-1269113"></a>

## FD3D12StateCache::BindlessHeapsInvalidated

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 772 · function

```
void FD3D12StateCache::BindlessHeapsInvalidated()
```

AST · строки 772–777

```
775 Записывает в PipelineState.Compute.bNeedSetRootSignature значение true
776 Записывает в PipelineState.Graphics.bNeedSetRootSignature значение true
```

<a id="sym-1269114"></a>

## FD3D12StateCache::QueueBindlessSRV

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 779 · function

```
void FD3D12StateCache::QueueBindlessSRV(EShaderFrequency ShaderFrequency,FD3D12ShaderResourceView * SRV)
```

AST · строки 779–782

```
781 Вызывает PipelineState.Common.QueuedBindlessSRVs[ShaderFrequency].Emplace(SRV)
```

<a id="sym-1269115"></a>

## FD3D12StateCache::QueueBindlessSRVs

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 783 · function

```
void FD3D12StateCache::QueueBindlessSRVs(EShaderFrequency ShaderFrequency,TConstArrayView<FD3D12ShaderResourceView * > SRVs)
```

AST · строки 783–786

```
785 Вызывает PipelineState.Common.QueuedBindlessSRVs[ShaderFrequency].Append(SRVs)
```

<a id="sym-1269116"></a>

## FD3D12StateCache::QueueBindlessUAV

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 787 · function

```
void FD3D12StateCache::QueueBindlessUAV(EShaderFrequency ShaderFrequency,FD3D12UnorderedAccessView * UAV)
```

AST · строки 787–790

```
789 Вызывает PipelineState.Common.QueuedBindlessUAVs[ShaderFrequency].Emplace(UAV)
```

<a id="sym-1269117"></a>

## FD3D12StateCache::QueueBindlessUAVs

Source/Runtime/D3D12RHI/Private/D3D12StateCachePrivate.h, строка 791 · function

```
void FD3D12StateCache::QueueBindlessUAVs(EShaderFrequency ShaderFrequency,TConstArrayView<FD3D12UnorderedAccessView * > UAVs)
```

AST · строки 791–794

```
793 Вызывает PipelineState.Common.QueuedBindlessUAVs[ShaderFrequency].Append(UAVs)
```

<a id="sym-1269118"></a>

## GetD3D12BufferStat

Source/Runtime/D3D12RHI/Private/D3D12Stats.cpp, строка 12 · function

```
TStatId GetD3D12BufferStat(const FRHIBufferDesc & BufferDesc)
```

AST · строки 12–25

```
14 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::UnorderedAccess))
16   Возвращает GET_STATID(STAT_D3D12UAVBuffers)
19 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::AccelerationStructure))
21   Возвращает GET_STATID(STAT_D3D12RTBuffers)
24 Возвращает GET_STATID(STAT_D3D12Buffer)
```

<a id="sym-1269119"></a>

## D3D12BufferStats::UpdateBufferStats

Source/Runtime/D3D12RHI/Private/D3D12Stats.cpp, строка 27 · function

```
void D3D12BufferStats::UpdateBufferStats(FD3D12Buffer & Buffer,bool bAllocating)
```

AST · строки 27–59

```
29 Объявляет — const FRHIBufferDesc& BufferDesc = Buffer.GetDesc();
30 Объявляет — const FD3D12ResourceLocation& Location = Buffer.ResourceLocation;
32 Объявляет — const int64 BufferSize = Location.GetSize();
33 Объявляет — const int64 RequestedSize = bAllocating ? BufferSize : -BufferSize;
35 Вызывает UE::RHICore::UpdateGlobalBufferStats(BufferDesc, RequestedSize)
37 Вызывает INC_MEMORY_STAT_BY_FName(GetD3D12BufferStat(BufferDesc).GetName(), RequestedSize)
38 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, RequestedSize)
41 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED && (D3D12RHI_PLATFORM_LOW_LEVEL_RES_TRACK == 0)
42   Объявляет — const D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = Location.GetGPUVirtualAddress();
44   Если (bAllocating)
49     Если (!Location.IsStandaloneOrPooledPlacedResource())
51       Вызывает MemoryTrace_Alloc(GPUAddress, BufferSize, Buffer.BufferAlignment, EMemoryTraceRootHeap::VideoMemory)
54   Иначе
56     Вызывает MemoryTrace_Free(GPUAddress, EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1269120"></a>

## FD3D12Thread::FD3D12Thread

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 84 · function

```
FD3D12Thread::FD3D12Thread(TCHAR const * Name,EThreadPriority Priority,FD3D12DynamicRHI * RHI,FQueueFunc QueueFunc)
```

AST · строки 84–89

```
85 Инициализирует — : RHI(RHI) , QueueFunc(QueueFunc) , Event(CreateEvent(nullptr, false, false, nullptr)) , Thread(FRunnableThread::Create(this, Name, 0, Priority))
89 Пустое тело функции.
```

<a id="sym-1269121"></a>

## FD3D12Thread::~FD3D12Thread

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 91 · function

```
FD3D12Thread::~FD3D12Thread()
```

AST · строки 91–100

```
93 Записывает в bExit значение true
94 Вызывает SetEvent(Event)
96 Вызывает Thread->WaitForCompletion()
97 Операция — delete Thread
99 Вызывает CloseHandle(Event)
```

<a id="sym-1269122"></a>

## FD3D12Thread::Kick

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 102 · function

```
void FD3D12Thread::Kick() const
```

Передаёт управление SetEvent с аргументами Event. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает SetEvent(Event)
```

<a id="sym-1269123"></a>

## FD3D12Thread::Join

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 107 · function

```
void FD3D12Thread::Join() const
```

Передаёт управление Thread->WaitForCompletion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Thread->WaitForCompletion()
```

<a id="sym-1269124"></a>

## FD3D12Thread::GetThreadID

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 112 · function

```
uint32 FD3D12Thread::GetThreadID() const
```

Возвращает результат Thread->GetThreadID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Thread->GetThreadID()
```

<a id="sym-1269125"></a>

## FD3D12Thread::Run

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 118 · function

```
uint32 FD3D12Thread::Run()
```

AST с фрагментами · строки 118–134

```
120 Цикл с условием — while (!bExit)
123   Объявляет — FD3D12DynamicRHI::FProcessResult Result;
124   Тело цикла — do
124     Записывает в Result значение (RHI->*QueueFunc)()
124   Условие продолжения — (EnumHasAllFlags(Result.Status, FD3D12DynamicRHI::EQueueStatus::Processed))
127   Вызывает WaitForSingleObject(Event, Result.WaitTimeout)
131 Цикл с условием — while (EnumHasAllFlags((RHI->*QueueFunc)().Status, FD3D12DynamicRHI::EQueueStatus::Pending))
133 Возвращает 0
```

<a id="sym-1269126"></a>

## FD3D12DynamicRHI::InitializeSubmissionPipe

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 149 · function

```
void FD3D12DynamicRHI::InitializeSubmissionPipe()
```

AST · строки 149–191

```
151 Если (FPlatformProcess::SupportsMultithreading())
153   Ветка препроцессора — #if D3D12_USE_INTERRUPT_THREAD
154     Записывает в InterruptThread значение new FD3D12Thread(TEXT("RHIInterruptThread"), TPri_Highest, this, &FD3D12DynamicRHI::ProcessInterruptQueue)
157   Ветка препроцессора — #if D3D12_USE_SUBMISSION_THREAD
158     Объявляет — bool bUseSubmissionThread = false;
159     Выбор ветви — switch (CVarRHIUseSubmissionThread.GetValueOnAnyThread())
161       Ветка 1
161         Записывает в bUseSubmissionThread значение FRHIGPUMask::All().HasSingleIndex()
161         Выходит из ближайшего цикла или switch — break;
162       Ветка 2
162         Записывает в bUseSubmissionThread значение true
162         Выходит из ближайшего цикла или switch — break;
166     Обновляет bUseSubmissionThread операцией &= с !IRenderCaptureProvider::IsAvailable() || IRenderCaptureProvider::Get().CanSupportSubmissionThread()
168     Если (bUseSubmissionThread)
170       Записывает в SubmissionThread значение new FD3D12Thread(TEXT("RHISubmissionThread"), TPri_Highest, this, &FD3D12DynamicRHI::ProcessSubmissionQueue)
177 Объявляет — TArray<FD3D12Payload*> Payloads;
178 Объявляет — TArray<UE::RHI::GPUProfiler::FQueue> ProfilerQueues;
180 Вызывает ForEachQueue([&](FD3D12Queue& Queue) { FD3D12Payload* Payload = Payloads.Emplace_GetRef(new FD3D12Payload(Queue)); Payload->Timing = CurrentTimingPerQueue.CreateNew(Queue); ProfilerQueues.Add(Queue.GetProfilerQueue()); })
188 Вызывает UE::RHI::GPUProfiler::InitializeQueues(ProfilerQueues)
189 Вызывает SubmitPayloads(MoveTemp(Payloads))
```

<a id="sym-1269127"></a>

## FD3D12DynamicRHI::InitializeSubmissionPipe::__anon624c47cd0102

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 181 · function

```
FD3D12DynamicRHI::InitializeSubmissionPipe::__anon624c47cd0102(FD3D12Queue& Queue)
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — [&]
182 Объявляет — FD3D12Payload* Payload = Payloads.Emplace_GetRef(new FD3D12Payload(Queue));
183 Записывает в Payload->Timing значение CurrentTimingPerQueue.CreateNew(Queue)
185 Вызывает ProfilerQueues.Add(Queue.GetProfilerQueue())
```

<a id="sym-1269128"></a>

## FD3D12DynamicRHI::ShutdownSubmissionPipe

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 193 · function

```
void FD3D12DynamicRHI::ShutdownSubmissionPipe()
```

AST · строки 193–206

```
195 Операция — delete SubmissionThread
196 Записывает в SubmissionThread значение nullptr
198 Операция — delete InterruptThread
199 Записывает в InterruptThread значение nullptr
201 Если (EopTask)
203   Вызывает ProcessInterruptQueueUntil(EopTask)
204   Записывает в EopTask значение nullptr
```

<a id="sym-1269129"></a>

## FD3D12DynamicRHI::RHIFinalizeContexts

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 212 · function

```
FDynamicRHI::FRHIFinalizeContextsResult FD3D12DynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 212–258

```
214 Вызывает checkf(Args.UploadContext == nullptr, TEXT("D3D12 RHI does not implement upload contexts."))
216 Объявляет — auto FinalizeContext = [](FD3D12CommandContext* CmdContext, FD3D12FinalizedCommands& Result) { CmdContext->Finalize(Result); if (!CmdContext->IsDefaultContext()) { CmdContext->ClearState(); CmdContext->GetParentDevice()->ReleaseContext(CmdContext); } };
227 Объявляет — FDynamicRHI::FRHIFinalizeContextsResult Result;
228 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
230   Если (FD3D12CommandContextBase* ContextBase = static_cast<FD3D12CommandContextBase*>(Args.Contexts[Pipeline]))
232     Объявляет — FD3D12FinalizedCommands FinalizedCommands;
233     Если (FD3D12CommandContextRedirector* Redirector = ContextBase->AsRedirector())
235       Перебор — for (uint32 GPUIndex : Redirector->GetPhysicalGPUMask())
237         Вызывает FinalizeContext(Redirector->GetSingleDeviceContext(GPUIndex), FinalizedCommands)
240       Если (!Redirector->bIsDefaultContext)
242         Операция — delete Redirector
245     Иначе
247       Вызывает FinalizeContext(static_cast<FD3D12CommandContext*>(ContextBase), FinalizedCommands)
250     Если (FinalizedCommands.Num())
252       Записывает в Result.CommandLists[Pipeline] значение new FD3D12FinalizedCommands(MoveTemp(FinalizedCommands))
257 Возвращает Result
```

<a id="sym-1269130"></a>

## FD3D12DynamicRHI::RHIFinalizeContexts::__anon624c47cd0202

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 217 · function

```
FD3D12DynamicRHI::RHIFinalizeContexts::__anon624c47cd0202(FD3D12CommandContext* CmdContext, FD3D12FinalizedCommands& Result)
```

Лямбда AST · строки 217–225

```
216 Захват лямбды — []
218 Вызывает CmdContext->Finalize(Result)
220 Если (!CmdContext->IsDefaultContext())
222   Вызывает CmdContext->ClearState()
223   Вызывает CmdContext->GetParentDevice()->ReleaseContext(CmdContext)
```

<a id="sym-1269131"></a>

## FD3D12DynamicRHI::RHISubmitCommandLists

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 260 · function

```
void FD3D12DynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 260–263

```
262 Вызывает SubmitCommands(MakeArrayView(reinterpret_cast<FD3D12FinalizedCommands**>(Args.CommandLists.GetData()), Args.CommandLists.Num()))
```

<a id="sym-1269132"></a>

## FD3D12DynamicRHI::SubmitCommands

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 265 · function

```
void FD3D12DynamicRHI::SubmitCommands(TConstArrayView<FD3D12FinalizedCommands * > Commands)
```

AST · строки 265–295

```
267 Вызывает SCOPED_NAMED_EVENT_TEXT("CommandList_Submit", FColor::Magenta)
269 Объявляет — TArray<FD3D12Payload*> AllPayloads;
270 Перебор — for (FD3D12FinalizedCommands* Payloads : Commands)
272   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
273     Объявляет — TSharedPtr<FRHIBreadcrumbAllocatorArray> BreadcrumbAllocators {};
274     Если (Payloads->BreadcrumbAllocators.Num())
276       Записывает в BreadcrumbAllocators значение MakeShared<FRHIBreadcrumbAllocatorArray>(MoveTemp(Payloads->BreadcrumbAllocators))
279     Перебор — for (FD3D12Payload* Payload : *Payloads)
281       Записывает в Payload->BreadcrumbRange значение Payloads->BreadcrumbRange
282       Если (BreadcrumbAllocators.IsValid())
284         Вызывает check(!Payload->BreadcrumbAllocators.IsValid())
285         Записывает в Payload->BreadcrumbAllocators значение BreadcrumbAllocators
290   Вызывает AllPayloads.Append(MoveTemp(*Payloads))
291   Операция — delete Payloads
294 Вызывает SubmitPayloads(MoveTemp(AllPayloads))
```

<a id="sym-1269133"></a>

## FD3D12DynamicRHI::SubmitPayloads

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 297 · function

```
void FD3D12DynamicRHI::SubmitPayloads(TArray<FD3D12Payload * > && Payloads)
```

AST · строки 297–322

```
299 Если (Payloads.Num())
301   Вызывает PendingPayloadsForSubmission.Enqueue(new TArray<FD3D12Payload*>(MoveTemp(Payloads)))
304 Если (SubmissionThread)
306   Вызывает SubmissionThread->Kick()
308 Иначе
313   Объявляет — FScopeLock Lock(&SubmissionCS);
316   Цикл с условием — while (EnumHasAnyFlags(ProcessSubmissionQueue().Status, EQueueStatus::Processed))
321 Вызывает ProcessInterruptQueueUntil(nullptr)
```

<a id="sym-1269134"></a>

## GetMaxExecuteBatchSize

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 324 · function

```
int32 GetMaxExecuteBatchSize(ED3D12QueueType QueueType)
```

AST · строки 324–339

```
326 Выбор ветви — switch (QueueType)
328   Ветка ED3D12QueueType::Direct
329     Возвращает std::max(1, GD3D12SubmissionMaxExecuteBatchSizeDirect)
330   Ветка ED3D12QueueType::Copy
331     Возвращает std::max(1, GD3D12SubmissionMaxExecuteBatchSizeCopy)
332   Ветка ED3D12QueueType::Async
333     Возвращает std::max(1, GD3D12SubmissionMaxExecuteBatchSizeAsync)
334   Ветка default
336     Вызывает checkNoEntry()
337     Возвращает std::numeric_limits<int32>::max()
```

<a id="sym-1269135"></a>

## FD3D12DynamicRHI::ProcessSubmissionQueue

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 341 · function

```
FD3D12DynamicRHI::FProcessResult FD3D12DynamicRHI::ProcessSubmissionQueue()
```

AST · строки 341–500

```
343 Вызывает SCOPED_NAMED_EVENT_TEXT("SubmissionQueue_Process", FColor::Turquoise)
344 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12Submit)
345 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ProcessSubmissionQueue"))
347 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::ProcessSubmissionQueueEnter())
349 Объявляет — FD3D12Queue::FPayloadArray PayloadsToHandDown;
351 Объявляет — FProcessResult Result;
353 Объявляет — auto FlushPayloads = [&PayloadsToHandDown, &Result, DynamicRHI = this](int32 MinPayloadsToFlush = 1) { if (PayloadsToHandDown.Num() >= MinPayloadsToFlush) { Result.Status |= EQueueStatus::Processed; DynamicRHI->FlushBatchedPayloads(PayloadsToHandDown); } };
362 Объявляет — bool bProgress;
363 Объявляет — bool bKickInterruptThread = false;
365 Тело цикла — do
367   Записывает в bProgress значение false
368   Вызывает EnumRemoveFlags(Result.Status, EQueueStatus::Pending)
372   Объявляет — TArray<FD3D12Payload*>* Array;
373   Цикл с условием — while (PendingPayloadsForSubmission.Dequeue(Array))
375     Перебор — for (FD3D12Payload* Payload : *Array)
377       Вызывает Payload->Queue.PendingSubmission.Enqueue(Payload)
379     Операция — delete Array
395   Вызывает ForEachQueue([&](FD3D12Queue& CurrentQueue) { while (true) { { FD3D12Payload** PayloadPtr = CurrentQueue.PendingSubmission.Peek(); if (!PayloadPtr) return; FD3D12Payload* Payload = *PayloadPtr; // Accumulate the list of fences to await, and their maximum values while (Payload->SyncPointsToWait.Index < Payload->SyncPointsToWait.Num()) { FD3D12SyncPointRef& SyncPoint = Payload->SyncPointsToWait[Payload->SyncPointsToWait.Index]; if (!SyncPoint->ResolvedFence.IsSet()) { // Need to wait on a sync point, but the fence value has not been resolved yet // (no other payloads have signaled the sync point yet). // Skip processing this queue, and move on to the next. We will retry later when // further work is submitted, which may contain the sync point we need. Result.Status |= EQueueStatus::Pending; IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitYieldOnUnresolvedSyncPoint(CurrentQueue, Payload, SyncPoint)); return; } Payload->AddQueueFenceWait( SyncPoint->ResolvedFence->Fence, SyncPoint->ResolvedFence->Value ); Payload->SyncPointsToWait.Index++; bProgress = true; } while (Payload->ManualFencesToWait.Index < Payload->ManualFencesToWait.Num()) { FD3D12PayloadBase::FManualFence& ManualFence = Payload->ManualFencesToWait[Payload->ManualFencesToWait.Index]; if (ManualFence.bHasSignalled != nullptr && !(*ManualFence.bHasSignalled)) { // The CPU-side submit action for a manual fence has not happened yet. // Don't process this payload until that has, otherwise we can deadlock due to inversion of submission order. // Skip processing this queue, and move on to the next. We will retry later when // further work is submitted, which may contain the fence we need. Result.Status |= EQueueStatus::Pending; IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitYieldOnUnresolvedManualFence(CurrentQueue, Payload, ManualFence.Fence, ManualFence.Value)); return; } Payload->ManualFencesToWait.Index++; bProgress = true; } // All necessary sync points have been resolved. Payload->SyncPointsToWait = {}; CurrentQueue.PendingSubmission.Dequeue(); bProgress = true; check(!CurrentQueue.PayloadToSubmit); CurrentQueue.PayloadToSubmit = Payload; Result.Status |= EQueueStatus::Processed; bKickInterruptThread = true; // // Now we generate any required barrier command lists. These may require // executing on a different queue (e.g. graphics-only transitions required // before async compute work), so we gather potential work across all // queues for this device. // auto AccumulateQueries = [&](FD3D12CommandList* CommandList) { FD3D12Queue& TargetQueue = CommandList->Device->GetQueue(CommandList->QueueType); const uint32 MaxBatchSize = GetMaxExecuteBatchSize(TargetQueue.QueueType); TargetQueue.BatchedObjects.OcclusionQueries .Append(MoveTemp(CommandList->State.OcclusionQueries )); TargetQueue.BatchedObjects.PipelineStatsQueries.Append(MoveTemp(CommandList->State.PipelineStatsQueries)); TargetQueue.BatchedObjects.TimestampQueries .Append(MoveTemp(CommandList->State.TimestampQueries )); }; for (int32 Index = 0; Index < Payload->CommandListsToExecute.Num(); Index++) { FD3D12CommandList* CurrentCommandList = Payload->CommandListsToExecute[Index]; AccumulateQueries(CurrentCommandList); } } FlushPayloads(FD3D12Queue::MaxBatchedPayloads); // Now submit the original payload CurrentQueue.FinalizePayload(false, PayloadsToHandDown); FlushPayloads(FD3D12Queue::MaxBatchedPayloads); } })
365 Условие продолжения — (bProgress)
491 Вызывает FlushPayloads()
493 Если (InterruptThread && bKickInterruptThread)
495   Вызывает InterruptThread->Kick()
498 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::ProcessSubmissionQueueExit(static_cast<uint8>(Result.Status)))
499 Возвращает Result
```

<a id="sym-1269136"></a>

## FD3D12DynamicRHI::ProcessSubmissionQueue::__anon624c47cd0302

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 354 · function

```
FD3D12DynamicRHI::ProcessSubmissionQueue::__anon624c47cd0302(int32 MinPayloadsToFlush = 1)
```

Лямбда AST · строки 354–360

```
353 Захват лямбды — [&PayloadsToHandDown, &Result, DynamicRHI = this]
355 Если (PayloadsToHandDown.Num() >= MinPayloadsToFlush)
357   Обновляет Result.Status операцией |= с EQueueStatus::Processed
358   Вызывает DynamicRHI->FlushBatchedPayloads(PayloadsToHandDown)
```

<a id="sym-1269137"></a>

## FD3D12DynamicRHI::ProcessSubmissionQueue::__anon624c47cd0402

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 396 · function

```
FD3D12DynamicRHI::ProcessSubmissionQueue::__anon624c47cd0402(FD3D12Queue& CurrentQueue)
```

Лямбда AST · строки 396–488

```
395 Захват лямбды — [&]
397 Цикл с условием — while (true)
400   Объявляет — FD3D12Payload** PayloadPtr = CurrentQueue.PendingSubmission.Peek();
401   Если (!PayloadPtr)
402     Завершает вызов без значения
404   Объявляет — FD3D12Payload* Payload = *PayloadPtr;
407   Цикл с условием — while (Payload->SyncPointsToWait.Index < Payload->SyncPointsToWait.Num())
409     Объявляет — FD3D12SyncPointRef& SyncPoint = Payload->SyncPointsToWait[Payload->SyncPointsToWait.Index];
410     Если (!SyncPoint->ResolvedFence.IsSet())
417       Обновляет Result.Status операцией |= с EQueueStatus::Pending
418       Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitYieldOnUnresolvedSyncPoint(CurrentQueue, Payload, SyncPoint))
419       Завершает вызов без значения
422     Вызывает Payload->AddQueueFenceWait( SyncPoint->ResolvedFence->Fence, SyncPoint->ResolvedFence->Value )
427     Операция — Payload->SyncPointsToWait.Index++
428     Записывает в bProgress значение true
431   Цикл с условием — while (Payload->ManualFencesToWait.Index < Payload->ManualFencesToWait.Num())
433     Объявляет — FD3D12PayloadBase::FManualFence& ManualFence = Payload->ManualFencesToWait[Payload->ManualFencesToWait.Index];
434     Если (ManualFence.bHasSignalled != nullptr && !(*ManualFence.bHasSignalled))
440       Обновляет Result.Status операцией |= с EQueueStatus::Pending
441       Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitYieldOnUnresolvedManualFence(CurrentQueue, Payload, ManualFence.Fence, ManualFence.Value))
442       Завершает вызов без значения
445     Операция — Payload->ManualFencesToWait.Index++
446     Записывает в bProgress значение true
450   Записывает в Payload->SyncPointsToWait значение {}
451   Вызывает CurrentQueue.PendingSubmission.Dequeue()
452   Записывает в bProgress значение true
454   Вызывает check(!CurrentQueue.PayloadToSubmit)
455   Записывает в CurrentQueue.PayloadToSubmit значение Payload
456   Обновляет Result.Status операцией |= с EQueueStatus::Processed
457   Записывает в bKickInterruptThread значение true
465   Объявляет — auto AccumulateQueries = [&](FD3D12CommandList* CommandList) { FD3D12Queue& TargetQueue = CommandList->Device->GetQueue(CommandList->QueueType); const uint32 MaxBatchSize = GetMaxExecuteBatchSize(TargetQueue.QueueType); TargetQueue.BatchedObjects.OcclusionQueries .Append(MoveTemp(CommandList->State.OcclusionQueries )); TargetQueue.BatchedObjects.PipelineStatsQueries.Append(MoveTemp(CommandList->State.PipelineStatsQueries)); TargetQueue.BatchedObjects.TimestampQueries .Append(MoveTemp(CommandList->State.TimestampQueries )); };
475   Цикл — for (int32 Index = 0; Index < Payload->CommandListsToExecute.Num(); Index++)
477     Объявляет — FD3D12CommandList* CurrentCommandList = Payload->CommandListsToExecute[Index];
478     Вызывает AccumulateQueries(CurrentCommandList)
482   Вызывает FlushPayloads(FD3D12Queue::MaxBatchedPayloads)
485   Вызывает CurrentQueue.FinalizePayload(false, PayloadsToHandDown)
486   Вызывает FlushPayloads(FD3D12Queue::MaxBatchedPayloads)
```

<a id="sym-1269138"></a>

## FD3D12DynamicRHI::ProcessSubmissionQueue::__anon624c47cd0402::__anon624c47cd0502

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 466 · function

```
FD3D12DynamicRHI::ProcessSubmissionQueue::__anon624c47cd0402::__anon624c47cd0502(FD3D12CommandList* CommandList)
```

Лямбда AST · строки 466–473

```
465 Захват лямбды — [&]
467 Объявляет — FD3D12Queue& TargetQueue = CommandList->Device->GetQueue(CommandList->QueueType);
468 Объявляет — const uint32 MaxBatchSize = GetMaxExecuteBatchSize(TargetQueue.QueueType);
470 Вызывает TargetQueue.BatchedObjects.OcclusionQueries .Append(MoveTemp(CommandList->State.OcclusionQueries ))
471 Вызывает TargetQueue.BatchedObjects.PipelineStatsQueries.Append(MoveTemp(CommandList->State.PipelineStatsQueries))
472 Вызывает TargetQueue.BatchedObjects.TimestampQueries .Append(MoveTemp(CommandList->State.TimestampQueries ))
```

<a id="sym-1269139"></a>

## FD3D12Queue::FinalizePayload

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 502 · function

```
uint64 FD3D12Queue::FinalizePayload(bool bRequiresSignal,FPayloadArray & PayloadsToHandDown)
```

AST · строки 502–647

```
504 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ExecuteCommandList)
505 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ExecuteCommandLists"))
507 Вызывает check(PayloadToSubmit && this == &PayloadToSubmit->Queue)
508 Вызывает check(PayloadToSubmit->SyncPointsToWait.Num() == 0)
510 Вызывает BarrierTimestamps.CloseAndReset(PayloadToSubmit->BatchedObjects.QueryRanges)
513 Если (BatchedObjects.QueryRanges.Num())
515   Перебор — for (auto& [Heap, Ranges] : PayloadToSubmit->BatchedObjects.QueryRanges)
517     Вызывает BatchedObjects.QueryRanges.FindOrAdd(Heap).Append(MoveTemp(Ranges))
519   Вызывает PayloadToSubmit->BatchedObjects.QueryRanges.Reset()
521 Иначе
523   Записывает в BatchedObjects.QueryRanges значение MoveTemp(PayloadToSubmit->BatchedObjects.QueryRanges)
526 Вызывает check(PayloadToSubmit->BatchedObjects.IsEmpty())
528 Если (!BatchedObjects.IsEmpty())
532   Объявляет — bool bResolveQueries = PayloadToSubmit->Timing.IsSet();
534   Если (!bResolveQueries)
538     Перебор — for (FD3D12SyncPoint* SyncPoint : PayloadToSubmit->SyncPointsToSignal)
540       Если (SyncPoint->GetType() == ED3D12SyncPointType::GPUAndCPU)
542         Записывает в bResolveQueries значение true
543         Выходит из ближайшего цикла или switch — break;
548   Если (bResolveQueries)
551     Объявляет — FD3D12CommandList* ResolveCommandList = nullptr;
554     Объявляет — auto GetResolveCommandList = [&]() -> FD3D12CommandList* { if (ResolveCommandList) return ResolveCommandList; if (!BarrierAllocator) BarrierAllocator = Device->ObtainCommandAllocator(QueueType); return ResolveCommandList = Device->ObtainCommandList(BarrierAllocator, nullptr, nullptr); };
566     Перебор — for (auto& [Heap, Ranges] : BatchedObjects.QueryRanges)
569       Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
570         Объявляет — TArray<FD3D12ResidencyHandle*, TInlineAllocator<2>> ResidencyHandles;
571         Вызывает ResidencyHandles.Add(&Heap->GetHeapResidencyHandle())
572         Вызывает ResidencyHandles.Append(Heap->GetResultBuffer()->GetResidencyHandles())
573         Вызывает GetResolveCommandList()->AddToResidencySet(ResidencyHandles)
577       Если (Heap->GetD3DQueryHeap())
581         Вызывает Ranges.Sort()
583         Цикл — for (int32 Index = 0; Index < Ranges.Num(); )
585           Объявляет — FD3D12QueryRange Range = Ranges[Index++];
587           Цикл с условием — while (Index < Ranges.Num() && Ranges[Index].Start == Range.End)
590             Записывает в Range.End значение Ranges[Index++].End
593           Вызывает GetResolveCommandList()->GraphicsCommandList()->ResolveQueryData( Heap->GetD3DQueryHeap(), Heap->QueryType, Range.Start, Range.End - Range.Start, Heap->GetResultBuffer()->GetResource(), Range.Start * Heap->GetResultSize() )
605     Если (ResolveCommandList)
607       Вызывает ResolveCommandList->Close()
608       Вызывает PayloadToSubmit->CommandListsToExecute.Add(ResolveCommandList)
613     Записывает в PayloadToSubmit->BatchedObjects значение MoveTemp(BatchedObjects)
617 Если (BarrierAllocator)
619   Вызывает PayloadToSubmit->AllocatorsToRelease.Add(BarrierAllocator)
620   Записывает в BarrierAllocator значение nullptr
625 Объявляет — uint64 NextCompletionValue = Fence.NextCompletionValue;
628 Перебор — for (FD3D12SyncPointRef& SyncPoint : PayloadToSubmit->SyncPointsToSignal)
630   Вызывает check(!SyncPoint->ResolvedFence.IsSet())
631   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitResolveSyncPoint(*this, PayloadToSubmit, SyncPoint, Fence.NextCompletionValue))
632   Вызывает SyncPoint->ResolvedFence.Emplace(Fence, NextCompletionValue)
635 Записывает в PayloadToSubmit->CompletionFenceValue значение NextCompletionValue
636 Обновляет PayloadToSubmit->bAlwaysSignal операцией |= с bRequiresSignal
638 Если (PayloadToSubmit->RequiresQueueFenceSignal())
640   Операция — ++Fence.NextCompletionValue
643 Вызывает PayloadsToHandDown.Add(PayloadToSubmit)
644 Записывает в PayloadToSubmit значение nullptr
646 Возвращает NextCompletionValue
```

<a id="sym-1269140"></a>

## FD3D12Queue::FinalizePayload::__anon624c47cd0602

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 555 · function

```
FD3D12CommandList * FD3D12Queue::FinalizePayload::__anon624c47cd0602()
```

Лямбда AST · строки 555–563

```
554 Захват лямбды — [&]
556 Если (ResolveCommandList)
557   Возвращает ResolveCommandList
559 Если (!BarrierAllocator)
560   Записывает в BarrierAllocator значение Device->ObtainCommandAllocator(QueueType)
562 Возвращает ResolveCommandList = Device->ObtainCommandList(BarrierAllocator, nullptr, nullptr)
```

<a id="sym-1269141"></a>

## FD3D12DynamicRHI::UpdateReservedResources

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 649 · function

```
void FD3D12DynamicRHI::UpdateReservedResources(FD3D12Payload * Payload)
```

AST · строки 649–684

```
651 Объявляет — FD3D12Queue& Queue = Payload->Queue;
660 Объявляет — ID3D12CommandQueue* TileMappingQueue = (Queue.bSupportsTileMapping ? Queue.D3DCommandQueue : Queue.Device->TileMappingQueue).GetReference();
661 Объявляет — FD3D12Fence& TileMappingFence = Queue.Device->TileMappingFence;
663 Объявляет — const bool bCrossQueueSyncRequired = TileMappingQueue != Queue.D3DCommandQueue.GetReference();
665 Если (bCrossQueueSyncRequired)
668   Вызывает Queue.D3DCommandQueue->Signal(TileMappingFence.D3DFence, ++TileMappingFence.LastSignaledValue)
669   Вызывает TileMappingQueue->Wait(TileMappingFence.D3DFence, TileMappingFence.LastSignaledValue)
672 Перебор — for (const FD3D12CommitReservedResourceDesc& CommitDesc : Payload->ReservedResourcesToCommit)
674   Вызывает checkf(CommitDesc.Resource, TEXT("FD3D12CommitReservedResourceDesc::Resource must be set"))
675   Вызывает CommitDesc.Resource->CommitReservedResource(TileMappingQueue, CommitDesc.CommitSizeInBytes)
678 Если (bCrossQueueSyncRequired)
681   Вызывает TileMappingQueue->Signal(TileMappingFence.D3DFence, ++TileMappingFence.LastSignaledValue)
682   Вызывает Queue.D3DCommandQueue->Wait(TileMappingFence.D3DFence, TileMappingFence.LastSignaledValue)
```

<a id="sym-1269142"></a>

## FD3D12DynamicRHI::FlushBatchedPayloads

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 686 · function

```
void FD3D12DynamicRHI::FlushBatchedPayloads(FD3D12Queue::FPayloadArray & PayloadsToSubmit)
```

AST с фрагментами · строки 686–918

```
688 Объявляет — uint32 FirstPayload = 0, LastPayload = 0;
690 Объявляет — auto Wait = [this](FD3D12Payload* Payload) { FD3D12Queue& Queue = Payload->Queue; // Wait for queue fences for (auto& [LocalFence, Value] : Payload->QueueFencesToWait) { Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FWaitFence>( FPlatformTime::Cycles64() , Value , LocalFence.OwnerQueue->GetProfilerQueue() ); IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitWaitQueueFence(Payload, Queue, *LocalFence.OwnerQueue, Value)); VERIFYD3D12RESULT(Queue.D3DCommandQueue->Wait(LocalFence.D3DFence, Value)); } // Wait for manual fences for (auto& [LocalFence, Value, bFenceSignalled] : Payload->ManualFencesToWait) { checkf(!bFenceSignalled.IsValid() || *bFenceSignalled, TEXT("The signal operation for a provided manual D3D12 fence has not yet happened.")); IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitWaitManualFence(Payload, Queue, LocalFence, Value)); VERIFYD3D12RESULT(Queue.D3DCommandQueue->Wait(LocalFence, Value)); } };
716 Объявляет — auto Flush = [&]() { if (FirstPayload == LastPayload) return; FD3D12Queue& Queue = PayloadsToSubmit[FirstPayload]->Queue; // Build SOA layout needed to call ExecuteCommandLists(). TArray<FD3D12CommandList*, TInlineAllocator<128>> CommandLists; TArray<ID3D12CommandList*, TInlineAllocator<128>> D3DCommandLists; #if ENABLE_RESIDENCY_MANAGEMENT TArray<FD3D12ResidencySet*, TInlineAllocator<128>> ResidencySets; #endif uint64 Time = FPlatformTime::Cycles64(); // Accumulate the command lists from the payload for (uint32 Index = FirstPayload; Index < LastPayload; ++Index) { FD3D12Payload* Payload = PayloadsToSubmit[Index]; check(&Payload->Queue == &Queue); for (FD3D12CommandList* CommandList : Payload->CommandListsToExecute) { check(CommandList->IsClosed()); CommandList->FlushProfilerEvents(Payload->EventStream, Time); D3DCommandLists.Add(CommandList->Interfaces.CommandList); #if ENABLE_RESIDENCY_MANAGEMENT ResidencySets.Add(CommandList->CloseResidencySet()); #endif } CommandLists.Append(MoveTemp(Payload->CommandListsToExecute)); } IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitPlatformCommandLists( Queue, MakeConstArrayView<FD3D12Payload*>(&PayloadsToSubmit[FirstPayload], LastPayload - FirstPayload), D3DCommandLists )); const int32 MaxBatchSize = GetMaxExecuteBatchSize(Queue.QueueType); const int32 NumCommandLists = D3DCommandLists.Num(); for (int32 DispatchNum, Offset = 0; Offset < NumCommandLists; Offset += DispatchNum) { DispatchNum = FMath::Min(NumCommandLists - Offset, MaxBatchSize); extern int32 GD3D12MaxCommandsPerCommandList; if (GD3D12MaxCommandsPerCommandList > 0) { // Limit the dispatch group based on the total number of commands each command list contains, so that we // don't submit more than approx "GD3D12MaxCommandsPerCommandList" commands per call to ExecuteCommandLists(). int32 Index = 0; for (int32 NumCommands = 0; Index < DispatchNum && NumCommands < GD3D12MaxCommandsPerCommandList; ++Index) { NumCommands += CommandLists[Offset + Index]->State.NumCommands; } DispatchNum = Index; } INC_DWORD_STAT(STAT_D3D12ExecutedCommandListBatches); INC_DWORD_STAT_BY(STAT_D3D12ExecutedCommandLists, DispatchNum); Queue.ExecuteCommandLists( MakeArrayView<ID3D12CommandList*>(&D3DCommandLists[Offset], DispatchNum) #if ENABLE_RESIDENCY_MANAGEMENT , MakeArrayView<FD3D12ResidencySet*>(&ResidencySets[Offset], DispatchNum) #endif ); #if LOG_EXECUTE_COMMAND_LISTS LogExecuteCommandLists(DispatchNum, &D3DCommandLists[Offset]); #endif } // Release the FD3D12CommandList instances back to the parent device object pool. for (FD3D12CommandList* CommandList : CommandLists) { CommandList->Device->ReleaseCommandList(CommandList); } FirstPayload = LastPayload; };
803 Объявляет — auto Signal = [this](FD3D12Payload* Payload) { FD3D12Queue& Queue = Payload->Queue; // Signal any manual fences for (auto& [ManualFence, Value, bFenceSignalled] : Payload->ManualFencesToSignal) { IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitSignalManualFence(Payload, Queue, ManualFence, Value)); VERIFYD3D12RESULT(Queue.D3DCommandQueue->Signal(ManualFence, Value)); if (bFenceSignalled) { *bFenceSignalled = true; } } // Signal the queue fence if (Payload->RequiresQueueFenceSignal()) { check(Queue.Fence.LastSignaledValue < Payload->CompletionFenceValue); Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FSignalFence>( FPlatformTime::Cycles64() , Payload->CompletionFenceValue ); IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitSignalQueueFence(Payload, Queue, Payload->CompletionFenceValue)); VERIFYD3D12RESULT(Queue.D3DCommandQueue->Signal(Queue.Fence.D3DFence, Payload->CompletionFenceValue)); Queue.Fence.LastSignaledValue.store(Payload->CompletionFenceValue, std::memory_order_release); } if (Payload->EndFrameEvent.IsSet()) { Payload->EndFrameEvent->CPUTimestamp = FPlatformTime::Cycles64(); Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(*Payload->EndFrameEvent); } if (Payload->PresentArgs.IsValid()) { Payload->PresentArgs.DrawingViewport->PresentOnSubmissionThread(Payload->PresentArgs); } // Submission of this payload is completed. Signal the submission event if one was provided. if (Payload->SubmissionEvent) { Payload->SubmissionEvent->DispatchSubsequents(); } };
853 Объявляет — FD3D12Queue* PrevQueue = nullptr;
854 Перебор — for (FD3D12Payload* Payload : PayloadsToSubmit)
856   Если (PrevQueue != &Payload->Queue)
858     Вызывает Flush()
859     Записывает в PrevQueue значение &Payload->Queue
862   Вызывает Payload->Queue.PendingInterrupt.Enqueue(Payload)
864   Если (Payload->Timing.IsSet())
866     Вызывает Flush()
868     Если (FD3D12Timing* LocalTiming = *Payload->Timing)
871       Если (Payload->Queue.QueueType != ED3D12QueueType::Copy || Payload->Queue.Device->GetParentAdapter()->AreCopyQueueTimestampQueriesSupported())
873         Вызывает SCOPED_NAMED_EVENT(CalibrateClocks, FColor::Red)
874         Вызывает VERIFYD3D12RESULT(Payload->Queue.D3DCommandQueue->GetClockCalibration(&LocalTiming->GPUTimestamp, &LocalTiming->CPUTimestamp))
875         Вызывает VERIFYD3D12RESULT(Payload->Queue.D3DCommandQueue->GetTimestampFrequency(&LocalTiming->GPUFrequency))
876         Вызывает QueryPerformanceFrequency(reinterpret_cast<LARGE_INTEGER*>(&LocalTiming->CPUFrequency))
881   Если (Payload->HasWaitWork())
883     Вызывает Flush()
884     Вызывает Wait(Payload)
887   Если (Payload->HasUpdateReservedResourcesWork())
889     Вызывает Flush()
890     Вызывает UpdateReservedResources(Payload)
893   Если (Payload->HasPreExecuteWork())
895     Вызывает Flush()
896     Вызывает Payload->PreExecute()
899   Операция — LastPayload++
901   Если (Payload->HasSignalWork())
903     Вызывает Flush()
904     Вызывает Signal(Payload)
908 Вызывает Flush()
910 Перебор — for (FD3D12Payload* Payload : PayloadsToSubmit)
914   Записывает в Payload->bSubmitted значение true
917 Вызывает PayloadsToSubmit.Reset()
```

<a id="sym-1269143"></a>

## FD3D12DynamicRHI::FlushBatchedPayloads::__anon624c47cd0702

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 691 · function

```
FD3D12DynamicRHI::FlushBatchedPayloads::__anon624c47cd0702(FD3D12Payload* Payload)
```

Лямбда AST · строки 691–714

```
690 Захват лямбды — [this]
692 Объявляет — FD3D12Queue& Queue = Payload->Queue;
695 Перебор — for (auto& [LocalFence, Value] : Payload->QueueFencesToWait)
697   Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FWaitFence>( FPlatformTime::Cycles64() , Value , LocalFence.OwnerQueue->GetProfilerQueue() )
703   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitWaitQueueFence(Payload, Queue, *LocalFence.OwnerQueue, Value))
704   Вызывает VERIFYD3D12RESULT(Queue.D3DCommandQueue->Wait(LocalFence.D3DFence, Value))
708 Перебор — for (auto& [LocalFence, Value, bFenceSignalled] : Payload->ManualFencesToWait)
710   Вызывает checkf(!bFenceSignalled.IsValid() || *bFenceSignalled, TEXT("The signal operation for a provided manual D3D12 fence has not yet happened."))
711   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitWaitManualFence(Payload, Queue, LocalFence, Value))
712   Вызывает VERIFYD3D12RESULT(Queue.D3DCommandQueue->Wait(LocalFence, Value))
```

<a id="sym-1269144"></a>

## FD3D12DynamicRHI::FlushBatchedPayloads::__anon624c47cd0802

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 717 · function

```
FD3D12DynamicRHI::FlushBatchedPayloads::__anon624c47cd0802()
```

Лямбда AST с фрагментами · строки 717–801

```
716 Захват лямбды — [&]
718 Если (FirstPayload == LastPayload)
719   Завершает вызов без значения
721 Объявляет — FD3D12Queue& Queue = PayloadsToSubmit[FirstPayload]->Queue;
724 Объявляет — TArray<FD3D12CommandList*, TInlineAllocator<128>> CommandLists;
725 Объявляет — TArray<ID3D12CommandList*, TInlineAllocator<128>> D3DCommandLists;
726 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
727   Объявляет — TArray<FD3D12ResidencySet*, TInlineAllocator<128>> ResidencySets;
730 Объявляет — uint64 Time = FPlatformTime::Cycles64();
733 Цикл — for (uint32 Index = FirstPayload; Index < LastPayload; ++Index)
735   Объявляет — FD3D12Payload* Payload = PayloadsToSubmit[Index];
736   Вызывает check(&Payload->Queue == &Queue)
738   Перебор — for (FD3D12CommandList* CommandList : Payload->CommandListsToExecute)
740     Вызывает check(CommandList->IsClosed())
741     Вызывает CommandList->FlushProfilerEvents(Payload->EventStream, Time)
743     Вызывает D3DCommandLists.Add(CommandList->Interfaces.CommandList)
745     Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
746       Вызывает ResidencySets.Add(CommandList->CloseResidencySet())
749   Вызывает CommandLists.Append(MoveTemp(Payload->CommandListsToExecute))
752 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitPlatformCommandLists( Queue, MakeConstArrayView<FD3D12Payload*>(&PayloadsToSubmit[FirstPayload], LastPayload - FirstPayload), D3DCommandLists ))
758 Объявляет — const int32 MaxBatchSize = GetMaxExecuteBatchSize(Queue.QueueType);
759 Объявляет — const int32 NumCommandLists = D3DCommandLists.Num();
761 Цикл — for (int32 DispatchNum, Offset = 0; Offset < NumCommandLists; Offset += DispatchNum)
763   Записывает в DispatchNum значение FMath::Min(NumCommandLists - Offset, MaxBatchSize)
765   Объявляет — extern int32 GD3D12MaxCommandsPerCommandList;
766   Если (GD3D12MaxCommandsPerCommandList > 0)
770     Объявляет — int32 Index = 0;
771     Цикл — for (int32 NumCommands = 0; Index < DispatchNum && NumCommands < GD3D12MaxCommandsPerCommandList; ++Index)
773       Обновляет NumCommands операцией += с CommandLists[Offset + Index]->State.NumCommands
776     Записывает в DispatchNum значение Index
779   Вызывает INC_DWORD_STAT(STAT_D3D12ExecutedCommandListBatches)
780   Вызывает INC_DWORD_STAT_BY(STAT_D3D12ExecutedCommandLists, DispatchNum)
782   Вызывает Queue.ExecuteCommandLists( MakeArrayView<ID3D12CommandList*>(&D3DCommandLists[Offset], DispatchNum) #if ENABLE_RESIDENCY_MANAGEMENT , MakeArrayView<FD3D12ResidencySet*>(&ResidencySets[Offset], DispatchNum) #endif )
789   Ветка препроцессора — #if LOG_EXECUTE_COMMAND_LISTS
790     Вызывает LogExecuteCommandLists(DispatchNum, &D3DCommandLists[Offset])
795 Перебор — for (FD3D12CommandList* CommandList : CommandLists)
797   Вызывает CommandList->Device->ReleaseCommandList(CommandList)
800 Записывает в FirstPayload значение LastPayload
```

<a id="sym-1269145"></a>

## FD3D12DynamicRHI::FlushBatchedPayloads::__anon624c47cd0902

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 804 · function

```
FD3D12DynamicRHI::FlushBatchedPayloads::__anon624c47cd0902(FD3D12Payload* Payload)
```

Лямбда AST · строки 804–851

```
803 Захват лямбды — [this]
805 Объявляет — FD3D12Queue& Queue = Payload->Queue;
808 Перебор — for (auto& [ManualFence, Value, bFenceSignalled] : Payload->ManualFencesToSignal)
810   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitSignalManualFence(Payload, Queue, ManualFence, Value))
812   Вызывает VERIFYD3D12RESULT(Queue.D3DCommandQueue->Signal(ManualFence, Value))
813   Если (bFenceSignalled)
815     Записывает в *bFenceSignalled значение true
820 Если (Payload->RequiresQueueFenceSignal())
822   Вызывает check(Queue.Fence.LastSignaledValue < Payload->CompletionFenceValue)
824   Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FSignalFence>( FPlatformTime::Cycles64() , Payload->CompletionFenceValue )
829   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SubmitSignalQueueFence(Payload, Queue, Payload->CompletionFenceValue))
831   Вызывает VERIFYD3D12RESULT(Queue.D3DCommandQueue->Signal(Queue.Fence.D3DFence, Payload->CompletionFenceValue))
832   Вызывает Queue.Fence.LastSignaledValue.store(Payload->CompletionFenceValue, std::memory_order_release)
835 Если (Payload->EndFrameEvent.IsSet())
837   Записывает в Payload->EndFrameEvent->CPUTimestamp значение FPlatformTime::Cycles64()
838   Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(*Payload->EndFrameEvent)
841 Если (Payload->PresentArgs.IsValid())
843   Вызывает Payload->PresentArgs.DrawingViewport->PresentOnSubmissionThread(Payload->PresentArgs)
847 Если (Payload->SubmissionEvent)
849   Вызывает Payload->SubmissionEvent->DispatchSubsequents()
```

<a id="sym-1269146"></a>

## FD3D12PayloadBase::AddQueueFenceWait

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 920 · function

```
void FD3D12PayloadBase::AddQueueFenceWait(FD3D12Fence & InFence,uint64 InValue)
```

AST · строки 920–932

```
922 Перебор — for (auto& [Fence, Value] : QueueFencesToWait)
924   Если (&Fence == &InFence)
926     Записывает в Value значение FMath::Max(Value, InValue)
927     Завершает вызов без значения
931 Вызывает QueueFencesToWait.Add({ InFence, InValue })
```

<a id="sym-1269147"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 934 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,SyncPoint_Wait,NoSync)
```

Границы Ctags · строки 934–954

```
940 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event. Cannot wait for completion on the CPU."))
942 Если (!GraphEvent->IsComplete())
945   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
946     Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SyncPoint_Wait, CpuChannel) << SyncPoint_Wait.WaitingForName(*GetDebugName().ToString())
950   Вызывает FD3D12DynamicRHI::GetD3DRHI()->ProcessInterruptQueueUntil(GraphEvent)
953 Вызывает check(GraphEvent->IsComplete())
```

<a id="sym-1269148"></a>

## FD3D12DynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 956 · function

```
void FD3D12DynamicRHI::ProcessInterruptQueueUntil(FGraphEvent * GraphEvent)
```

AST · строки 956–998

```
958 Если (InterruptThread)
960   Если (GraphEvent && !GraphEvent->IsComplete())
962     Вызывает GraphEvent->Wait()
965 Иначе
969   Если (!GraphEvent || !GraphEvent->IsComplete())
972     Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle IdleScope(/* bIgnore = */GraphEvent == nullptr);
974     Операция — Retry: if (InterruptCS.TryLock()) { TGuardValue<uint32> Guard(InterruptThreadID, FPlatformTLS::GetCurrentThreadId()); FProcessResult Result; do { Result = ProcessInterruptQueue(); } // If we have a sync point, keep processing until the sync point is signaled. // Otherwise, process until no more progress is being made. while (GraphEvent ? !GraphEvent->IsComplete() : EnumHasAllFlags(Result.Status, EQueueStatus::Processed) ); InterruptCS.Unlock(); } else if (GraphEvent && !GraphEvent->IsComplete()) { // Failed to get the lock. Another thread is processing the interrupt queue. Try again... FPlatformProcess::SleepNoStats(0); goto Retry; }
```

<a id="sym-1269149"></a>

## FD3D12DynamicRHI::ProcessInterruptQueueOnGPUCrash

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1000 · function

```
void FD3D12DynamicRHI::ProcessInterruptQueueOnGPUCrash(HRESULT D3DResult)
```

AST · строки 1000–1029

```
1005 Записывает в GGPUD3DResult значение D3DResult
1006 Вызывает GGPUCrashDetected.store(true)
1008 Если (InterruptThread)
1012   Вызывает InterruptThread->Kick()
1015   Вызывает InterruptThread->Join()
1017 Иначе
1021   Объявляет — FScopeLock Lock(&InterruptCS);
1022   Объявляет — TGuardValue<uint32> Guard(InterruptThreadID, FPlatformTLS::GetCurrentThreadId());
1024   Цикл с условием — while (true)
1026     Вызывает ProcessInterruptQueue()
```

<a id="sym-1269150"></a>

## FD3D12DynamicRHI::IsInInterruptThread

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1031 · function

```
bool FD3D12DynamicRHI::IsInInterruptThread() const
```

AST · строки 1031–1046

```
1033 Объявляет — uint32 ThisThreadID = FPlatformTLS::GetCurrentThreadId();
1038 Если (InterruptThread)
1040   Возвращает ThisThreadID == InterruptThread->GetThreadID()
1042 Иначе
1044   Возвращает ThisThreadID == InterruptThreadID
```

<a id="sym-1269151"></a>

## operator +=

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1048 · function

```
D3D12_QUERY_DATA_PIPELINE_STATISTICS & operator +=(D3D12_QUERY_DATA_PIPELINE_STATISTICS & LHS,D3D12_QUERY_DATA_PIPELINE_STATISTICS const & RHS)
```

Границы Ctags · строки 1048–1062

```
1050 Обновляет LHS.IAVertices операцией += с RHS.IAVertices
1051 Обновляет LHS.IAPrimitives операцией += с RHS.IAPrimitives
1052 Обновляет LHS.VSInvocations операцией += с RHS.VSInvocations
1053 Обновляет LHS.GSInvocations операцией += с RHS.GSInvocations
1054 Обновляет LHS.GSPrimitives операцией += с RHS.GSPrimitives
1055 Обновляет LHS.CInvocations операцией += с RHS.CInvocations
1056 Обновляет LHS.CPrimitives операцией += с RHS.CPrimitives
1057 Обновляет LHS.PSInvocations операцией += с RHS.PSInvocations
1058 Обновляет LHS.HSInvocations операцией += с RHS.HSInvocations
1059 Обновляет LHS.DSInvocations операцией += с RHS.DSInvocations
1060 Обновляет LHS.CSInvocations операцией += с RHS.CSInvocations
1061 Возвращает LHS
```

<a id="sym-1269152"></a>

## FD3D12DynamicRHI::ProcessInterruptQueue

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1064 · function

```
FD3D12DynamicRHI::FProcessResult FD3D12DynamicRHI::ProcessInterruptQueue()
```

AST · строки 1064–1286

```
1066 Вызывает SCOPED_NAMED_EVENT_TEXT("InterruptQueue_Process", FColor::Yellow)
1067 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ProcessInterruptQueue"))
1069 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::ProcessInterruptQueueEnter())
1073 Объявляет — struct FTimer { uint64 Elapsed; uint64 Last; FTimer() : Elapsed(0) , Last(FPlatformTime::Cycles64()) {} void Tick() { static const uint64 MaxDeltaCycles = uint64(1.0 / FPlatformTime::GetSecondsPerCycle64()); // 1 second uint64 Current = FPlatformTime::Cycles64(); Elapsed += FMath::Min(MaxDeltaCycles, Current - Last); Last = Current; } } static Timer;
1092 Вызывает Timer.Tick()
1094 Объявляет — auto CheckForDeviceRemoved = [this](FD3D12Queue& Queue) { // If we get an error code here, we can't pass it directly to VERIFYD3D12RESULT, because that expects DXGI_ERROR_DEVICE_REMOVED, // DXGI_ERROR_DEVICE_RESET etc. and wants to obtain the reason code itself by calling GetDeviceRemovedReason (again). HRESULT DeviceRemovedReason = Queue.Device->GetDevice()->GetDeviceRemovedReason(); if (DeviceRemovedReason != S_OK) { TerminateOnGPUCrash(NullOpt); } };
1105 Объявляет — FProcessResult Result;
1106 Вызывает ForEachQueue([&](FD3D12Queue& CurrentQueue) { while (FD3D12Payload** PayloadPtr = CurrentQueue.PendingInterrupt.Peek()) { FD3D12Payload* Payload = *PayloadPtr; if (!Payload->bSubmitted) break; // Check for GPU completion uint64 CompletedFenceValue = CurrentQueue.Fence.D3DFence->GetCompletedValue(); uint64 LastSignaledFenceValue = CurrentQueue.Fence.LastSignaledValue.load(std::memory_order_acquire); // If the GPU crashes or hangs, the driver will signal all fences to UINT64_MAX. if (CompletedFenceValue == UINT64_MAX) { CheckForDeviceRemoved(CurrentQueue); } if (CompletedFenceValue < Payload->CompletionFenceValue) { // Command list batch has not yet completed on this queue. // Ask the driver to wake this thread again when the required value is reached. if (InterruptThread && !CurrentQueue.Fence.bInterruptAwaited) { SCOPED_NAMED_EVENT_TEXT("SetEventOnCompletion", FColor::Red); VERIFYD3D12RESULT(CurrentQueue.Fence.D3DFence->SetEventOnCompletion(Payload->CompletionFenceValue, InterruptThread->Event)); CurrentQueue.Fence.bInterruptAwaited = true; } // Skip processing this queue and move on to the next. Result.Status |= EQueueStatus::Pending; // Detect a hung GPU if (!Payload->SubmissionTime.IsSet() && LastSignaledFenceValue >= Payload->CompletionFenceValue) { // // Keep track of the first time we've checked for completion on the interrupt thread.
					// We set this here to avoid false positives when a debugger is attached. If we'd set this on the submission thread, it // is possible for the title to be paused by the debugger after the time is set but before the payload has reached the GPU. // Payload->SubmissionTime = Timer.Elapsed; } if (Payload->SubmissionTime.IsSet() && Payload->SubmissionTime != TNumericLimits<uint64>::Max()) { static const double CyclesPerSecond = 1.0 / FPlatformTime::GetSecondsPerCycle64(); const uint64 TimeoutCycles = FMath::TruncToInt64(GD3D12SubmissionTimeout * CyclesPerSecond); uint64 ElapsedCycles = Timer.Elapsed - Payload->SubmissionTime.GetValue(); if (ElapsedCycles > TimeoutCycles) { // The last submission on this pipe did not complete within the timeout period. Assume the GPU has hung. HandleGpuTimeout(Payload, ElapsedCycles * FPlatformTime::GetSecondsPerCycle64()); // Set to int max to indicate we've already reported the timeout for this payload.
						Payload->SubmissionTime = TNumericLimits<uint64>::Max();
					}
					else
					{
						// Adjust the event wait timeout to cause the interrupt thread to wake automatically when
						// the timeout for this payload is reached, assuming it hasn't been woken by the GPU already. uint64 RemainingCycles = TimeoutCycles - ElapsedCycles; uint32 RemainingMilliseconds = FMath::TruncToInt(RemainingCycles * FPlatformTime::GetSecondsPerCycle64() * 1000.0); Result.WaitTimeout = FMath::Min(Result.WaitTimeout, RemainingMilliseconds); } } break; } // At this point, the current command list has completed on the GPU. CurrentQueue.Fence.bInterruptAwaited = false; CurrentQueue.PendingInterrupt.Dequeue(); Result.Status |= EQueueStatus::Processed; IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::InterruptQueueFenceSignaled(CurrentQueue, Payload, CompletedFenceValue, LastSignaledFenceValue)); // Resolve query results { for (FD3D12QueryLocation& Query : Payload->BatchedObjects.OcclusionQueries) { check(Query.Target); Query.CopyResultTo(Query.Target); } for (FD3D12QueryLocation& Query : Payload->BatchedObjects.PipelineStatsQueries) { if (Query.Target) { Query.CopyResultTo(Query.Target); } else { // Pipeline stats queries without targets are the ones that surround whole command lists. CurrentQueue.Timing->PipelineStats += Query.GetResult<D3D12_QUERY_DATA_PIPELINE_STATISTICS>(); } } if (Payload->BatchedObjects.TimestampQueries.Num()) { // Some timestamp queries report in microseconds const double MicrosecondsScale = 1000000.0 / CurrentQueue.Device->GetTimestampFrequency(CurrentQueue.QueueType); for (FD3D12QueryLocation& Query : Payload->BatchedObjects.TimestampQueries) { if (Query.Target) { Query.CopyResultTo(Query.Target); } switch (Query.Type) { case ED3D12QueryType::TimestampMicroseconds: case ED3D12QueryType::TimestampRaw: check(Query.Target); if (Query.Type == ED3D12QueryType::TimestampMicroseconds) { // Convert to microseconds *static_cast<uint64*>(Query.Target) = FPlatformMath::TruncToInt(double(*static_cast<uint64*>(Query.Target)) * MicrosecondsScale); } break; case ED3D12QueryType::ProfilerTimestampTOP: case ED3D12QueryType::ProfilerTimestampBOP: { // Convert from GPU timestamp to CPU timestamp (relative to FPlatformTime::Cycles64()) uint64& Target = *static_cast<uint64*>(Query.Target); uint64 GPUDelta = Target - CurrentQueue.Timing->GPUTimestamp; uint64 CPUDelta = (GPUDelta * CurrentQueue.Timing->CPUFrequency) / CurrentQueue.Timing->GPUFrequency; Target = CPUDelta + CurrentQueue.Timing->CPUTimestamp; } break; } } } } if (!Payload->EventStream.IsEmpty()) { check(CurrentQueue.Timing); CurrentQueue.Timing->EventStream.Append(MoveTemp(Payload->EventStream)); } if (Payload->Timing.IsSet()) { // Switch the new timing struct into the queue. This redirects timestamp results to separate each frame's work.
				CurrentQueue.Timing = Payload->Timing.GetValue();
			}

			// Signal the CPU events of all sync points associated with this batch.
			for (FD3D12SyncPointRef& SyncPoint : Payload->SyncPointsToSignal)
			{
				if (SyncPoint->GraphEvent)
				{
					SyncPoint->GraphEvent->DispatchSubsequents();
				}
			}

			// We're done with this payload now. // GPU resources the payload is holding a reference to will be cleaned up here. // E.g. command list allocators, which get recycled on the parent device. delete Payload; } CheckForDeviceRemoved(CurrentQueue); })
1277 Если (GGPUCrashDetected.load())
1281   Вызывает TerminateOnGPUCrash(GGPUD3DResult)
1284 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::ProcessInterruptQueueExit(static_cast<uint8>(Result.Status)))
1285 Возвращает Result
```

<a id="sym-1269153"></a>

## FD3D12DynamicRHI::ProcessInterruptQueue::FTimer::FTimer

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1078 · function

```
FD3D12DynamicRHI::ProcessInterruptQueue::FTimer::FTimer()
```

AST · строки 1078–1081

```
1079 Инициализирует — : Elapsed(0) , Last(FPlatformTime::Cycles64())
1081 Пустое тело функции.
```

<a id="sym-1269154"></a>

## FD3D12DynamicRHI::ProcessInterruptQueue::FTimer::Tick

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1083 · function

```
void FD3D12DynamicRHI::ProcessInterruptQueue::FTimer::Tick()
```

AST · строки 1083–1089

```
1085 Объявляет — static const uint64 MaxDeltaCycles = uint64(1.0 / FPlatformTime::GetSecondsPerCycle64());
1086 Объявляет — uint64 Current = FPlatformTime::Cycles64();
1087 Обновляет Elapsed операцией += с FMath::Min(MaxDeltaCycles, Current - Last)
1088 Записывает в Last значение Current
```

<a id="sym-1269155"></a>

## FD3D12DynamicRHI::ProcessInterruptQueue::__anon624c47cd0a02

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1095 · function

```
FD3D12DynamicRHI::ProcessInterruptQueue::__anon624c47cd0a02(FD3D12Queue& Queue)
```

Лямбда AST · строки 1095–1103

```
1094 Захват лямбды — [this]
1098 Объявляет — HRESULT DeviceRemovedReason = Queue.Device->GetDevice()->GetDeviceRemovedReason();
1099 Если (DeviceRemovedReason != S_OK)
1101   Вызывает TerminateOnGPUCrash(NullOpt)
```

<a id="sym-1269156"></a>

## FD3D12DynamicRHI::ProcessInterruptQueue::__anon624c47cd0b02

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1107 · function

```
FD3D12DynamicRHI::ProcessInterruptQueue::__anon624c47cd0b02(FD3D12Queue& CurrentQueue)
```

Лямбда AST · строки 1107–1275

```
1106 Захват лямбды — [&]
1108 Цикл с условием — while (FD3D12Payload** PayloadPtr = CurrentQueue.PendingInterrupt.Peek())
1110   Объявляет — FD3D12Payload* Payload = *PayloadPtr;
1112   Если (!Payload->bSubmitted)
1113     Выходит из ближайшего цикла или switch — break;
1116   Объявляет — uint64 CompletedFenceValue = CurrentQueue.Fence.D3DFence->GetCompletedValue();
1117   Объявляет — uint64 LastSignaledFenceValue = CurrentQueue.Fence.LastSignaledValue.load(std::memory_order_acquire);
1120   Если (CompletedFenceValue == UINT64_MAX)
1122     Вызывает CheckForDeviceRemoved(CurrentQueue)
1125   Если (CompletedFenceValue < Payload->CompletionFenceValue)
1129     Если (InterruptThread && !CurrentQueue.Fence.bInterruptAwaited)
1131       Вызывает SCOPED_NAMED_EVENT_TEXT("SetEventOnCompletion", FColor::Red)
1132       Вызывает VERIFYD3D12RESULT(CurrentQueue.Fence.D3DFence->SetEventOnCompletion(Payload->CompletionFenceValue, InterruptThread->Event))
1133       Записывает в CurrentQueue.Fence.bInterruptAwaited значение true
1137     Обновляет Result.Status операцией |= с EQueueStatus::Pending
1140     Если (!Payload->SubmissionTime.IsSet() && LastSignaledFenceValue >= Payload->CompletionFenceValue)
1147       Записывает в Payload->SubmissionTime значение Timer.Elapsed
1150     Если (Payload->SubmissionTime.IsSet() && Payload->SubmissionTime != TNumericLimits<uint64>::Max())
1152       Объявляет — static const double CyclesPerSecond = 1.0 / FPlatformTime::GetSecondsPerCycle64();
1153       Объявляет — const uint64 TimeoutCycles = FMath::TruncToInt64(GD3D12SubmissionTimeout * CyclesPerSecond);
1155       Объявляет — uint64 ElapsedCycles = Timer.Elapsed - Payload->SubmissionTime.GetValue();
1157       Если (ElapsedCycles > TimeoutCycles)
1160         Вызывает HandleGpuTimeout(Payload, ElapsedCycles * FPlatformTime::GetSecondsPerCycle64())
1163         Записывает в Payload->SubmissionTime значение TNumericLimits<uint64>::Max()
1165       Иначе
1169         Объявляет — uint64 RemainingCycles = TimeoutCycles - ElapsedCycles;
1170         Объявляет — uint32 RemainingMilliseconds = FMath::TruncToInt(RemainingCycles * FPlatformTime::GetSecondsPerCycle64() * 1000.0);
1171         Записывает в Result.WaitTimeout значение FMath::Min(Result.WaitTimeout, RemainingMilliseconds)
1174     Выходит из ближайшего цикла или switch — break;
1178   Записывает в CurrentQueue.Fence.bInterruptAwaited значение false
1179   Вызывает CurrentQueue.PendingInterrupt.Dequeue()
1180   Обновляет Result.Status операцией |= с EQueueStatus::Processed
1182   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::InterruptQueueFenceSignaled(CurrentQueue, Payload, CompletedFenceValue, LastSignaledFenceValue))
1186   Перебор — for (FD3D12QueryLocation& Query : Payload->BatchedObjects.OcclusionQueries)
1188     Вызывает check(Query.Target)
1189     Вызывает Query.CopyResultTo(Query.Target)
1192   Перебор — for (FD3D12QueryLocation& Query : Payload->BatchedObjects.PipelineStatsQueries)
1194     Если (Query.Target)
1196       Вызывает Query.CopyResultTo(Query.Target)
1198     Иначе
1201       Обновляет CurrentQueue.Timing->PipelineStats операцией += с Query.GetResult<D3D12_QUERY_DATA_PIPELINE_STATISTICS>()
1205   Если (Payload->BatchedObjects.TimestampQueries.Num())
1208     Объявляет — const double MicrosecondsScale = 1000000.0 / CurrentQueue.Device->GetTimestampFrequency(CurrentQueue.QueueType);
1210     Перебор — for (FD3D12QueryLocation& Query : Payload->BatchedObjects.TimestampQueries)
1212       Если (Query.Target)
1214         Вызывает Query.CopyResultTo(Query.Target)
1217       Выбор ветви — switch (Query.Type)
1219         Ветка ED3D12QueryType::TimestampMicroseconds
1220         Ветка ED3D12QueryType::TimestampRaw
1221           Вызывает check(Query.Target)
1222           Если (Query.Type == ED3D12QueryType::TimestampMicroseconds)
1225             Записывает в *static_cast<uint64*>(Query.Target) значение FPlatformMath::TruncToInt(double(*static_cast<uint64*>(Query.Target)) * MicrosecondsScale)
1227           Выходит из ближайшего цикла или switch — break;
1229         Ветка ED3D12QueryType::ProfilerTimestampTOP
1230         Ветка ED3D12QueryType::ProfilerTimestampBOP
1233           Объявляет — uint64& Target = *static_cast<uint64*>(Query.Target);
1235           Объявляет — uint64 GPUDelta = Target - CurrentQueue.Timing->GPUTimestamp;
1236           Объявляет — uint64 CPUDelta = (GPUDelta * CurrentQueue.Timing->CPUFrequency) / CurrentQueue.Timing->GPUFrequency;
1238           Записывает в Target значение CPUDelta + CurrentQueue.Timing->CPUTimestamp
1240           Выходит из ближайшего цикла или switch — break;
1246   Если (!Payload->EventStream.IsEmpty())
1248     Вызывает check(CurrentQueue.Timing)
1249     Вызывает CurrentQueue.Timing->EventStream.Append(MoveTemp(Payload->EventStream))
1252   Если (Payload->Timing.IsSet())
1255     Записывает в CurrentQueue.Timing значение Payload->Timing.GetValue()
1259   Перебор — for (FD3D12SyncPointRef& SyncPoint : Payload->SyncPointsToSignal)
1261     Если (SyncPoint->GraphEvent)
1263       Вызывает SyncPoint->GraphEvent->DispatchSubsequents()
1271   Операция — delete Payload
1274 Вызывает CheckForDeviceRemoved(CurrentQueue)
```

<a id="sym-1269157"></a>

## FD3D12PayloadBase::FD3D12PayloadBase

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1288 · function

```
FD3D12PayloadBase::FD3D12PayloadBase(FD3D12Queue & Queue)
```

AST · строки 1288–1292

```
1289 Инициализирует — : Queue(Queue) , EventStream(Queue.GetProfilerQueue())
1291 Пустое тело функции.
```

<a id="sym-1269158"></a>

## FD3D12PayloadBase::~FD3D12PayloadBase

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1294 · function

```
FD3D12PayloadBase::~FD3D12PayloadBase()
```

AST · строки 1294–1300

```
1296 Перебор — for (FD3D12CommandAllocator* Allocator : AllocatorsToRelease)
1298   Вызывает Queue.Device->ReleaseCommandAllocator(Allocator)
```

<a id="sym-1269159"></a>

## FD3D12PayloadBase::PreExecute

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1302 · function

```
void FD3D12PayloadBase::PreExecute()
```

AST · строки 1302–1308

```
1304 Если (PreExecuteCallback)
1306   Вызывает PreExecuteCallback(Queue.D3DCommandQueue)
```

<a id="sym-1269160"></a>

## FD3D12DynamicRHI::ProcessTimestamps

Source/Runtime/D3D12RHI/Private/D3D12Submission.cpp, строка 1310 · function

```
void FD3D12DynamicRHI::ProcessTimestamps(FD3D12TimingArray const & TimingPerQueue)
```

AST · строки 1310–1338

```
1313 Объявляет — TArray<UE::RHI::GPUProfiler::FEventStream, TInlineAllocator<GD3D12MaxNumQueues>> Streams;
1314 Перебор — for (auto const& Timing : TimingPerQueue)
1316   Вызывает Streams.Add(MoveTemp(Timing->EventStream))
1318 Вызывает UE::RHI::GPUProfiler::ProcessEvents(Streams)
1321 Объявляет — D3D12_QUERY_DATA_PIPELINE_STATISTICS PipelineStats{};
1322 Перебор — for (auto const& Current : TimingPerQueue)
1324   Обновляет PipelineStats операцией += с Current->PipelineStats
1327 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_IAVertices , PipelineStats.IAVertices )
1328 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_IAPrimitives , PipelineStats.IAPrimitives )
1329 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_VSInvocations, PipelineStats.VSInvocations)
1330 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_GSInvocations, PipelineStats.GSInvocations)
1331 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_GSPrimitives , PipelineStats.GSPrimitives )
1332 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_CInvocations , PipelineStats.CInvocations )
1333 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_CPrimitives , PipelineStats.CPrimitives )
1334 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_PSInvocations, PipelineStats.PSInvocations)
1335 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_HSInvocations, PipelineStats.HSInvocations)
1336 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_DSInvocations, PipelineStats.DSInvocations)
1337 Вызывает SET_DWORD_STAT(STAT_D3D12RHI_CSInvocations, PipelineStats.CSInvocations)
```

<a id="sym-1269161"></a>

## FD3D12Fence::FD3D12Fence

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 53 · function

```
FD3D12Fence::FD3D12Fence(FD3D12Queue * OwnerQueue)
```

AST · строки 53–55

```
54 Инициализирует — : OwnerQueue(OwnerQueue)
55 Пустое тело функции.
```

<a id="sym-1269162"></a>

## FD3D12ResolvedFence::FD3D12ResolvedFence

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 64 · function

```
FD3D12ResolvedFence::FD3D12ResolvedFence(FD3D12Fence & Fence,uint64 Value)
```

AST · строки 64–67

```
65 Инициализирует — : Fence(Fence) , Value(Value)
67 Пустое тело функции.
```

<a id="sym-1269163"></a>

## FD3D12SyncPoint::FD3D12SyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 87 · prototype

```
FD3D12SyncPoint::FD3D12SyncPoint(FD3D12SyncPoint const &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1269164"></a>

## FD3D12SyncPoint::FD3D12SyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 88 · prototype

```
FD3D12SyncPoint::FD3D12SyncPoint(FD3D12SyncPoint &&)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1269165"></a>

## FD3D12SyncPoint::FD3D12SyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 93 · function

```
FD3D12SyncPoint::FD3D12SyncPoint(ED3D12SyncPointType Type,FName InDebugName)
```

Границы Ctags · строки 93–102

```
98 Если (Type == ED3D12SyncPointType::GPUAndCPU)
100   Записывает в GraphEvent значение FGraphEvent::CreateGraphEvent()
```

<a id="sym-1269166"></a>

## FD3D12SyncPoint::Create

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 105 · function

```
FD3D12SyncPointRef FD3D12SyncPoint::Create(ED3D12SyncPointType Type,FName InDebugName)
```

AST · строки 105–109

```
107 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateSyncPoint"))
108 Возвращает new FD3D12SyncPoint(Type, InDebugName)
```

<a id="sym-1269167"></a>

## FD3D12SyncPoint::IsComplete

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 111 · function

```
bool FD3D12SyncPoint::IsComplete() const
```

AST · строки 111–115

```
113 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event. Cannot check completion on the CPU."))
114 Возвращает GraphEvent->IsComplete()
```

<a id="sym-1269168"></a>

## FD3D12SyncPoint::Wait

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 117 · prototype

```
void FD3D12SyncPoint::Wait() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1269169"></a>

## FD3D12SyncPoint::GetGraphEvent

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 119 · function

```
FGraphEvent * FD3D12SyncPoint::GetGraphEvent() const
```

AST · строки 119–123

```
121 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event."))
122 Возвращает GraphEvent
```

<a id="sym-1269170"></a>

## FD3D12SyncPoint::GetType

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 125 · function

```
ED3D12SyncPointType FD3D12SyncPoint::GetType() const
```

AST · строки 125–130

```
127 Возвращает GraphEvent != nullptr ? ED3D12SyncPointType::GPUAndCPU : ED3D12SyncPointType::GPUOnly
```

<a id="sym-1269171"></a>

## FD3D12SyncPoint::operator new

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 132 · function

```
void * FD3D12SyncPoint::operator new(size_t Size)
```

AST · строки 132–142

```
134 Вызывает check(Size == sizeof(FD3D12SyncPoint))
136 Объявляет — void* Memory = MemoryPool.Pop();
137 Если (!Memory)
139   Записывает в Memory значение FMemory::Malloc(sizeof(FD3D12SyncPoint), alignof(FD3D12SyncPoint))
141 Возвращает Memory
```

<a id="sym-1269172"></a>

## FD3D12SyncPoint::operator delete

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 144 · function

```
void FD3D12SyncPoint::operator delete(void * Pointer)
```

Передаёт управление MemoryPool.Push с аргументами Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает MemoryPool.Push(Pointer)
```

<a id="sym-1269173"></a>

## FD3D12SyncPoint::GetDebugName

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 149 · function

```
FName FD3D12SyncPoint::GetDebugName() const
```

AST · строки 149–156

```
151 Ветка препроцессора — #if RHI_USE_SYNC_POINT_DEBUG_NAME
152   Возвращает DebugName
153   Ветка препроцессора — #else
154     Возвращает UE_D3D12_STATIC_FNAME("SyncPointBusyWait")
```

<a id="sym-1269174"></a>

## FD3D12BatchedPayloadObjects::IsEmpty

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 179 · function

```
bool FD3D12BatchedPayloadObjects::IsEmpty() const
```

AST · строки 179–187

```
181 Возвращает TimestampQueries .Num() == 0 && OcclusionQueries .Num() == 0 && PipelineStatsQueries.Num() == 0 && QueryRanges .Num() == 0
```

<a id="sym-1269175"></a>

## FD3D12PayloadBaseFixLayout::~FD3D12PayloadBaseFixLayout

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 193 · prototype

```
FD3D12PayloadBaseFixLayout::~FD3D12PayloadBaseFixLayout()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269176"></a>

## FD3D12PresentArgs::IsValid

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 206 · function

```
bool FD3D12PresentArgs::IsValid() const
```

Результат определяет оператор != для левого операнда DrawingViewport и правого операнда nullptr.

AST · строки 206–209

```
208 Возвращает DrawingViewport != nullptr
```

<a id="sym-1269177"></a>

## FD3D12PayloadBase::FManualFence::FManualFence

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 227 · prototype

```
FD3D12PayloadBase::FManualFence::FManualFence()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269178"></a>

## FD3D12PayloadBase::FManualFence::FManualFence

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 228 · function

```
FD3D12PayloadBase::FManualFence::FManualFence(TRefCountPtr<ID3D12Fence> && Fence,uint64 Value,const TSharedPtr<std::atomic<bool>> & bHasSignalled)
```

AST · строки 228–232

```
229 Инициализирует — : Fence(MoveTemp(Fence)) , Value(Value) , bHasSignalled(bHasSignalled)
232 Пустое тело функции.
```

<a id="sym-1269179"></a>

## FD3D12PayloadBase::AddQueueFenceWait

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 259 · prototype

```
void FD3D12PayloadBase::AddQueueFenceWait(FD3D12Fence & Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269146)

<a id="sym-1269180"></a>

## FD3D12PayloadBase::~FD3D12PayloadBase

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 299 · prototype

```
FD3D12PayloadBase::~FD3D12PayloadBase()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269158)

<a id="sym-1269181"></a>

## FD3D12PayloadBase::PreExecute

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 301 · prototype

```
void FD3D12PayloadBase::PreExecute()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269159)

<a id="sym-1269182"></a>

## FD3D12PayloadBase::HasPreExecuteWork

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 303 · function

```
bool FD3D12PayloadBase::HasPreExecuteWork() const
```

Результат определяет оператор != для левого операнда PreExecuteCallback и правого операнда nullptr.

AST · строки 303–306

```
305 Возвращает PreExecuteCallback != nullptr
```

<a id="sym-1269183"></a>

## FD3D12PayloadBase::RequiresQueueFenceSignal

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 308 · function

```
bool FD3D12PayloadBase::RequiresQueueFenceSignal() const
```

AST · строки 308–311

```
310 Возвращает bAlwaysSignal || SyncPointsToSignal.Num() > 0 || HasPreExecuteWork()
```

<a id="sym-1269184"></a>

## FD3D12PayloadBase::HasWaitWork

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 313 · function

```
bool FD3D12PayloadBase::HasWaitWork() const
```

AST · строки 313–316

```
315 Возвращает ManualFencesToWait.Num() > 0 || QueueFencesToWait.Num() > 0
```

<a id="sym-1269185"></a>

## FD3D12PayloadBase::HasUpdateReservedResourcesWork

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 318 · function

```
bool FD3D12PayloadBase::HasUpdateReservedResourcesWork() const
```

AST · строки 318–321

```
320 Возвращает ReservedResourcesToCommit.Num() > 0
```

<a id="sym-1269186"></a>

## FD3D12PayloadBase::HasSignalWork

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 323 · function

```
bool FD3D12PayloadBase::HasSignalWork() const
```

AST · строки 323–330

```
325 Возвращает RequiresQueueFenceSignal() || ManualFencesToSignal.Num() > 0 || SubmissionEvent != nullptr || PresentArgs.IsValid() || EndFrameEvent.IsSet()
```

<a id="sym-1269187"></a>

## FD3D12PayloadBase::FD3D12PayloadBase

Source/Runtime/D3D12RHI/Private/D3D12Submission.h, строка 333 · prototype

```
FD3D12PayloadBase::FD3D12PayloadBase(FD3D12Queue & Queue)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269157)

<a id="sym-1269188"></a>

## GetD3D12StatEnum

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 56 · function

```
TStatId GetD3D12StatEnum(const FD3D12ResourceDesc & ResourceDesc)
```

AST · строки 56–69

```
58 Если (EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL))
60   Возвращает GET_STATID(STAT_D3D12RenderTargets)
63 Если (EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS))
65   Возвращает GET_STATID(STAT_D3D12UAVTextures)
68 Возвращает GET_STATID(STAT_D3D12Textures)
```

<a id="sym-1269189"></a>

## FD3D12TextureStats::UpdateD3D12TextureStats

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 73 · function

```
void FD3D12TextureStats::UpdateD3D12TextureStats(FD3D12Texture & Texture,const FD3D12ResourceDesc & ResourceDesc,const FRHITextureDesc & TextureDesc,uint64 TextureSize,bool bNewTexture,bool bAllocating)
```

AST · строки 73–138

```
75 Если (TextureSize == 0)
77   Завершает вызов без значения
80 Вызывает UE::RHICore::UpdateGlobalTextureStats(TextureDesc, TextureSize, GTexturePoolOnlyAccountStreamableTexture, bAllocating)
82 Объявляет — const int64 TextureSizeDeltaInBytes = bAllocating ? static_cast<int64>(TextureSize) : -static_cast<int64>(TextureSize);
84 Вызывает INC_MEMORY_STAT_BY_FName(GetD3D12StatEnum(ResourceDesc).GetName(), TextureSizeDeltaInBytes)
85 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, TextureSizeDeltaInBytes)
87 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = Texture.ResourceLocation.GetGPUVirtualAddress();
88 Если (GPUAddress == 0)
90   Записывает в GPUAddress значение reinterpret_cast<D3D12_GPU_VIRTUAL_ADDRESS>(Texture.ResourceLocation.GetAddressForLLMTracking())
93 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
95   Объявляет — const bool bTrackingAllAllocations = Texture.GetParentDevice()->GetParentAdapter()->IsTrackingAllAllocations();
96   Объявляет — const bool bMemoryTrace = bTrackingAllAllocations || GPUAddress != 0;
99 Если (bAllocating)
101   Ветка препроцессора — #if PLATFORM_WINDOWS
104     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Texture.ResourceLocation.GetAddressForLLMTracking(), TextureSize, ELLMTag::GraphicsPlatform))
105     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Texture.ResourceLocation.GetAddressForLLMTracking(), TextureSize, ELLMTag::Textures))
107     Вызывает LLM(UE_MEMSCOPE_DEFAULT(ELLMTag::Textures))
109     Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
113       Если (bMemoryTrace && !Texture.ResourceLocation.IsStandaloneOrPooledPlacedResource())
115         Вызывает MemoryTrace_Alloc(GPUAddress, TextureSize, ResourceDesc.Alignment, EMemoryTraceRootHeap::VideoMemory)
120   Вызывает INC_DWORD_STAT(STAT_D3D12TexturesAllocated)
122 Иначе
124   Ветка препроцессора — #if PLATFORM_WINDOWS
125     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Texture.ResourceLocation.GetAddressForLLMTracking()))
126     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Texture.ResourceLocation.GetAddressForLLMTracking()))
128     Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
130       Если (GPUAddress != 0)
132         Вызывает MemoryTrace_Free(GPUAddress, EMemoryTraceRootHeap::VideoMemory)
136   Вызывает INC_DWORD_STAT(STAT_D3D12TexturesReleased)
```

<a id="sym-1269190"></a>

## FD3D12TextureStats::D3D12TextureAllocated

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 141 · function

```
void FD3D12TextureStats::D3D12TextureAllocated(FD3D12Texture & Texture)
```

AST · строки 141–158

```
143 Если (FD3D12Resource* D3D12Resource = Texture.GetResource())
145   Объявляет — const FD3D12ResourceDesc& ResourceDesc = D3D12Resource->GetDesc();
146   Объявляет — const FRHITextureDesc& TextureDesc = Texture.GetDesc();
149   Если (!EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::Virtual | ETextureCreateFlags::CPUReadback) && !Texture.ResourceLocation.IsTransient())
151     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::UpdateTextureStats)
153     Объявляет — const uint64 TextureSize = Texture.ResourceLocation.GetSize();
154     Объявляет — const bool bNewTexture = true;
155     Вызывает UpdateD3D12TextureStats(Texture, ResourceDesc, TextureDesc, TextureSize, bNewTexture, true)
```

<a id="sym-1269191"></a>

## FD3D12TextureStats::D3D12TextureDeleted

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 161 · function

```
void FD3D12TextureStats::D3D12TextureDeleted(FD3D12Texture & Texture)
```

AST · строки 161–178

```
163 Если (FD3D12Resource* D3D12Resource = Texture.GetResource())
165   Объявляет — const FD3D12ResourceDesc& ResourceDesc = D3D12Resource->GetDesc();
166   Объявляет — const FRHITextureDesc& TextureDesc = Texture.GetDesc();
169   Если (!EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::CPUReadback) && !Texture.ResourceLocation.IsTransient())
171     Объявляет — const uint64 TextureSize = Texture.ResourceLocation.GetSize();
172     Вызывает ensure(TextureSize > 0 || EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::Virtual) || Texture.ResourceLocation.IsAliased())
174     Объявляет — const bool bNewTexture = false;
175     Вызывает UpdateD3D12TextureStats(Texture, ResourceDesc, TextureDesc, TextureSize, bNewTexture, false)
```

<a id="sym-1269192"></a>

## FD3D12Texture::CanBe4KAligned

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 181 · function

```
bool FD3D12Texture::CanBe4KAligned(const FD3D12ResourceDesc & Desc,EPixelFormat UEFormat)
```

AST · строки 181–211

```
183 Если (Desc.bReservedResource)
185   Возвращает false
189 Если (UEFormat == PF_NV12 || UEFormat == PF_P010)
192   Возвращает false
196 Если (!EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL) && Desc.SampleDesc.Count == 1)
199   Объявляет — D3D12_TILE_SHAPE Tile = {};
200   Вызывает Get4KTileShape(&Tile, Desc.Format, UEFormat, Desc.Dimension, Desc.SampleDesc.Count)
202   Объявляет — uint32 TilesNeeded = GetTilesNeeded(Desc.Width, Desc.Height, Desc.DepthOrArraySize, Tile);
204   Объявляет — constexpr uint32 NUM_4K_BLOCKS_PER_64K_PAGE = 16;
205   Возвращает TilesNeeded <= NUM_4K_BLOCKS_PER_64K_PAGE
207 Иначе
209   Возвращает false
```

<a id="sym-1269193"></a>

## FD3D12DynamicRHI::SetFormatAliasedTexturesMustBeCreatedUsingCommonLayout

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 219 · function

```
void FD3D12DynamicRHI::SetFormatAliasedTexturesMustBeCreatedUsingCommonLayout(bool bValue)
```

Выполняет присваивание bFormatAliasedTexturesMustBeCreatedUsingCommonLayout из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bFormatAliasedTexturesMustBeCreatedUsingCommonLayout значение bValue
```

<a id="sym-1269194"></a>

## FD3D12DynamicRHI::GetResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 224 · function

```
FD3D12ResourceDesc FD3D12DynamicRHI::GetResourceDesc(const FRHITextureDesc & TextureDesc) const
```

AST · строки 224–361

```
226 Объявляет — FD3D12ResourceDesc ResourceDesc;
228 Вызывает check(TextureDesc.Extent.X > 0 && TextureDesc.Extent.Y > 0 && TextureDesc.NumMips > 0)
230 Объявляет — const DXGI_FORMAT PlatformResourceFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat((DXGI_FORMAT)GPixelFormats[TextureDesc.Format].PlatformFormat, TextureDesc.Flags);
232 Объявляет — bool bDenyShaderResource = false;
233 Если (TextureDesc.Dimension != ETextureDimension::Texture3D)
235   Если (TextureDesc.IsTextureCube())
237     Вызывает check(TextureDesc.Extent.X <= (int32)GetMaxCubeTextureDimension())
238     Вызывает check(TextureDesc.Extent.X == TextureDesc.Extent.Y)
240   Иначе
242     Вызывает check(TextureDesc.Extent.X <= (int32)GetMax2DTextureDimension())
243     Вызывает check(TextureDesc.Extent.Y <= (int32)GetMax2DTextureDimension())
246   Если (TextureDesc.IsTextureArray())
248     Вызывает check(TextureDesc.ArraySize <= (int32)GetMaxTextureArrayLayers())
251   Объявляет — uint32 ActualMSAACount = TextureDesc.NumSamples;
252   Объявляет — uint32 ActualMSAAQuality = GetMaxMSAAQuality(ActualMSAACount);
255   Если (ActualMSAAQuality == 0xffffffff || EnumHasAnyFlags(TextureDesc.Flags, TexCreate_Shared))
258     Записывает в ActualMSAACount значение 1
259     Записывает в ActualMSAAQuality значение 0
262   Записывает в ResourceDesc значение CD3DX12_RESOURCE_DESC::Tex2D( PlatformResourceFormat, TextureDesc.Extent.X, TextureDesc.Extent.Y, TextureDesc.ArraySize * (TextureDesc.IsTextureCube() ? 6 : 1), // Array size TextureDesc.NumMips, ActualMSAACount, ActualMSAAQuality, D3D12_RESOURCE_FLAG_NONE)
272   Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_RenderTargetable))
274     Вызывает check(!EnumHasAnyFlags(TextureDesc.Flags, TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable))
275     Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
277   Иначе
277     Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_DepthStencilTargetable))
279       Вызывает check(!EnumHasAnyFlags(TextureDesc.Flags, TexCreate_RenderTargetable | TexCreate_ResolveTargetable))
280       Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL
282     Иначе
282       Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_ResolveTargetable))
284         Вызывает check(!EnumHasAnyFlags(TextureDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable))
285         Если (TextureDesc.Format == PF_DepthStencil || TextureDesc.Format == PF_ShadowDepth || TextureDesc.Format == PF_D24)
287           Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL
289         Иначе
291           Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
296   Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_DepthStencilTargetable) && !EnumHasAnyFlags(TextureDesc.Flags, TexCreate_ShaderResource))
298     Записывает в bDenyShaderResource значение true
301 Иначе
303   Вызывает check(TextureDesc.Dimension == ETextureDimension::Texture3D)
304   Вызывает check(!EnumHasAnyFlags(TextureDesc.Flags, TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable))
306   Записывает в ResourceDesc значение CD3DX12_RESOURCE_DESC::Tex3D( PlatformResourceFormat, TextureDesc.Extent.X, TextureDesc.Extent.Y, TextureDesc.Depth, TextureDesc.NumMips)
313   Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_RenderTargetable))
315     Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
319 Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_Shared))
321   Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS
324 Если (bDenyShaderResource)
326   Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE
329 Если (EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::UAV) && IsBlockCompressedFormat(TextureDesc.Format))
331   Записывает в ResourceDesc.UAVPixelFormat значение GetBlockCompressedFormatUAVAliasFormat(TextureDesc.Format)
334 Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_UAV))
336   Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS
339 Если (EnumHasAllFlags(TextureDesc.Flags, TexCreate_ReservedResource))
341   Вызывает checkf(GRHIGlobals.ReservedResources.Supported, TEXT("Reserved resources resources are not supported on this machine"))
342   Вызывает checkf(TextureDesc.IsTexture2D() || TextureDesc.IsTexture3D(), TEXT("Only 2D and 3D textures can be created as reserved resources"))
343   Вызывает checkf(!TextureDesc.IsTexture3D() || GRHIGlobals.ReservedResources.SupportsVolumeTextures, TEXT("Current RHI does not support reserved volume textures"))
345   Записывает в ResourceDesc.bReservedResource значение true
346   Записывает в ResourceDesc.Layout значение D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE
349 Записывает в ResourceDesc.PixelFormat значение TextureDesc.Format
351 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
352   Записывает в ResourceDesc.bRequires64BitAtomicSupport значение EnumHasAnyFlags(TextureDesc.Flags, ETextureCreateFlags::Atomic64Compatible)
354   Вызывает checkf(!(ResourceDesc.bRequires64BitAtomicSupport&& ResourceDesc.SupportsUncompressedUAV()), TEXT("Intel resource creation extensions don't support the new resource casting parameters."))
358 Записывает в ResourceDesc.Alignment значение FD3D12Texture::CanBe4KAligned(ResourceDesc, (EPixelFormat)TextureDesc.Format) ? D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT : D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
360 Возвращает ResourceDesc
```

<a id="sym-1269195"></a>

## FD3D12DynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 364 · function

```
FDynamicRHI::FRHICalcTextureSizeResult FD3D12DynamicRHI::RHICalcTexturePlatformSize(const FRHITextureDesc & InTextureDesc,uint32 FirstMipIndex)
```

AST · строки 364–373

```
366 Объявляет — const D3D12_RESOURCE_DESC Desc = GetResourceDesc(InTextureDesc);
367 Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO AllocationInfo = GetAdapter().GetDevice(0)->GetResourceAllocationInfo(Desc);
369 Объявляет — FDynamicRHI::FRHICalcTextureSizeResult Result;
370 Записывает в Result.Size значение AllocationInfo.SizeInBytes
371 Записывает в Result.Align значение AllocationInfo.Alignment
372 Возвращает Result
```

<a id="sym-1269196"></a>

## FD3D12DynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 379 · function

```
void FD3D12DynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 379–459

```
381 Вызывает UE::RHICore::FillBaselineTextureMemoryStats(OutStats)
383 Записывает в OutStats.DedicatedVideoMemory значение FD3D12GlobalStats::GDedicatedVideoMemory
384 Записывает в OutStats.DedicatedSystemMemory значение FD3D12GlobalStats::GDedicatedSystemMemory
385 Записывает в OutStats.SharedSystemMemory значение FD3D12GlobalStats::GSharedSystemMemory
386 Записывает в OutStats.TotalGraphicsMemory значение FD3D12GlobalStats::GTotalGraphicsMemory ? FD3D12GlobalStats::GTotalGraphicsMemory : -1
388 Записывает в OutStats.LargestContiguousAllocation значение OutStats.StreamingMemorySize
390 Ветка препроцессора — #if PLATFORM_WINDOWS
391   Если (GAdjustTexturePoolSizeBasedOnBudget)
393     Объявляет — const FRHIMemoryStats& CurrentMemoryStats = GetAdapter().CollectMemoryStats();
398     Объявляет — const int64 TargetBudget = CurrentMemoryStats.BudgetLocal * 0.90f;
399     Записывает в OutStats.TotalGraphicsMemory значение TargetBudget
401     Объявляет — const int64 BudgetPadding = TargetBudget * 0.05f;
402     Объявляет — const int64 AvailableSpace = TargetBudget - int64(CurrentMemoryStats.UsedLocal);
403     Объявляет — const int64 PreviousTexturePoolSize = RequestedTexturePoolSize;
404     Объявляет — const bool bOverbudget = AvailableSpace < 0;
407     Объявляет — const int64 MinTexturePoolSize = int64(100 * 1024 * 1024);
408     Если (bOverbudget)
411       Объявляет — const bool bOverActualBudget = CurrentMemoryStats.UsedLocal > CurrentMemoryStats.BudgetLocal;
412       Вызывает UE_CLOG(bOverActualBudget, LogD3D12RHI, Warning, //-V567 TEXT("Video memory usage is overbudget by %llu MB (using %lld MB/%lld MB budget). Usage breakdown: %lld MB (Streaming Textures), %lld MB (Non Streaming Textures). Last requested texture pool size is %lld MB. This can cause stuttering due to paging."), (CurrentMemoryStats.UsedLocal - CurrentMemoryStats.BudgetLocal) / 1024ll / 1024ll, CurrentMemoryStats.UsedLocal / 1024ll / 1024ll, CurrentMemoryStats.BudgetLocal / 1024ll / 1024ll, GRHIGlobals.StreamingTextureMemorySizeInKB / 1024ll, GRHIGlobals.NonStreamingTextureMemorySizeInKB / 1024ll, PreviousTexturePoolSize / 1024ll / 1024ll)
421       Объявляет — const int64 DesiredTexturePoolSize = PreviousTexturePoolSize + AvailableSpace - BudgetPadding;
422       Записывает в OutStats.TexturePoolSize значение FMath::Max(DesiredTexturePoolSize, MinTexturePoolSize)
424       Вызывает UE_CLOGF(bOverActualBudget && (OutStats.TexturePoolSize >= PreviousTexturePoolSize) && (OutStats.TexturePoolSize > MinTexturePoolSize), LogD3D12RHI, Fatal, "Video memory usage is overbudget by %llu MB and the texture pool size didn't shrink.", (CurrentMemoryStats.UsedLocal - CurrentMemoryStats.BudgetLocal) / 1024ll / 1024ll)
428     Иначе
428       Если (AvailableSpace > BudgetPadding)
431         Объявляет — int64 DesiredTexturePoolSize = PreviousTexturePoolSize + AvailableSpace - BudgetPadding;
432         Если (GPoolSizeVRAMPercentage > 0)
435           Объявляет — const float PoolSize = float(GPoolSizeVRAMPercentage) * 0.01f * float(OutStats.TotalGraphicsMemory);
438           Записывает в DesiredTexturePoolSize значение int64(FGenericPlatformMath::TruncToFloat(PoolSize / 1024.0f / 1024.0f)) * 1024 * 1024
442         Объявляет — const bool bIsLimitedTexturePoolSize = GTexturePoolSize > 0;
443         Объявляет — const int64 LimitedMaxTexturePoolSize = bIsLimitedTexturePoolSize ? GTexturePoolSize : INT64_MAX;
444         Объявляет — const int64 MaxTexturePoolSize = FMath::Min(PreviousTexturePoolSize + AvailableSpace - BudgetPadding, LimitedMaxTexturePoolSize);
445         Записывает в OutStats.TexturePoolSize значение FMath::Min(DesiredTexturePoolSize, MaxTexturePoolSize)
447       Иначе
450         Записывает в OutStats.TexturePoolSize значение PreviousTexturePoolSize
453     Вызывает check(OutStats.TexturePoolSize >= MinTexturePoolSize)
457   Записывает в RequestedTexturePoolSize значение OutStats.TexturePoolSize
```

<a id="sym-1269197"></a>

## FD3D12DynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 472 · function

```
bool FD3D12DynamicRHI::RHIGetTextureMemoryVisualizeData(FColor *,int32,int32,int32,int32)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 472–476

```
475 Возвращает false
```

<a id="sym-1269198"></a>

## SafeCreateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 481 · function

```
void SafeCreateTexture2D(FD3D12Device * pDevice,FD3D12Adapter * Adapter,const FD3D12ResourceDesc & TextureDesc,const D3D12_CLEAR_VALUE * ClearValue,FD3D12ResourceLocation * OutTexture2D,FD3D12BaseShaderResource * Owner,EPixelFormat Format,ETextureCreateFlags Flags,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

AST с фрагментами · строки 481–587

```
494 Ветка препроцессора — #if GUARDED_TEXTURE_CREATES
495   Объявляет — bool bDriverCrash = true;
496   Операция — __try { #endif // #if GUARDED_TEXTURE_CREATES const D3D12_HEAP_TYPE HeapType = EnumHasAnyFlags(Flags, TexCreate_CPUReadback) ? D3D12_HEAP_TYPE_READBACK : D3D12_HEAP_TYPE_DEFAULT; switch (HeapType) { case D3D12_HEAP_TYPE_READBACK: { uint64 Size = 0; pDevice->GetDevice()->GetCopyableFootprints(&TextureDesc, 0, TextureDesc.MipLevels * TextureDesc.DepthOrArraySize, 0, nullptr, nullptr, nullptr, &Size); FD3D12Resource* Resource = nullptr; VERIFYD3D12CREATETEXTURERESULT(Adapter->CreateBuffer(HeapType, pDevice->GetGPUMask(), pDevice->GetVisibilityMask(), Size, &Resource, Name), TextureDesc, pDevice->GetDevice()); OutTexture2D->AsStandAlone(Resource); } break; case D3D12_HEAP_TYPE_DEFAULT: { if (TextureDesc.bReservedResource) { FD3D12Resource* Resource = nullptr; VERIFYD3D12CREATETEXTURERESULT( Adapter->CreateReservedResource( TextureDesc, pDevice->GetGPUMask(), InInitialD3D12Access, ED3D12ResourceStateMode::MultiState, InDefaultD3D12Access, ClearValue, &Resource, Name, false), TextureDesc, pDevice->GetDevice()); D3D12_RESOURCE_ALLOCATION_INFO AllocInfo = pDevice->GetResourceAllocationInfo(TextureDesc); OutTexture2D->AsStandAlone(Resource, AllocInfo.SizeInBytes); if (EnumHasAllFlags(Flags, TexCreate_ImmediateCommit)) { // NOTE: Accessing the queue from this thread is OK, as D3D12 runtime acquires a lock around all command queue APIs. // https://microsoft.github.io/DirectX-Specs/d3d/CPUEfficiency.html#threading Resource->CommitReservedResource(pDevice->GetQueue(ED3D12QueueType::Direct).D3DCommandQueue, UINT64_MAX /*commit entire resource*/); } } else { VERIFYD3D12CREATETEXTURERESULT( pDevice->GetTextureAllocator().AllocateTexture( TextureDesc, ClearValue, Format, *OutTexture2D, InInitialD3D12Access, InDefaultD3D12Access, Name), TextureDesc, pDevice->GetDevice()); } OutTexture2D->SetOwner(Owner); break; } default: check(false); // Need to create a resource here } #if GUARDED_TEXTURE_CREATES bDriverCrash = false; } __finally { if (bDriverCrash) { UE_LOGF(LogD3D12RHI, Error, "Driver crashed while creating texture: %llux%ux%u %ls(0x%08x) with %u mips", TextureDesc.Width, TextureDesc.Height, TextureDesc.DepthOrArraySize, UE::DXGIUtilities::GetFormatString(TextureDesc.Format), (uint32)TextureDesc.Format, TextureDesc.MipLevels ); } }
```

<a id="sym-1269199"></a>

## FD3D12DynamicRHI::CreateNewD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 589 · function

```
FD3D12Texture * FD3D12DynamicRHI::CreateNewD3D12Texture(const FRHITextureCreateDesc & CreateDesc,FD3D12Device * Device)
```

AST · строки 589–592

```
591 Возвращает new FD3D12Texture(CreateDesc, Device)
```

<a id="sym-1269200"></a>

## UE::D3D12RHI::TextureUtils::FillClearValue

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 594 · function

```
D3D12_CLEAR_VALUE * UE::D3D12RHI::TextureUtils::FillClearValue(D3D12_CLEAR_VALUE & ClearValue,const FD3D12ResourceDesc & ResourceDesc,const FRHITextureDesc & TextureDesc)
```

Границы Ctags · строки 594–619

```
596 Объявляет — bool bCreateRTV = EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET);
597 Объявляет — bool bCreateDSV = EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
599 Объявляет — const DXGI_FORMAT PlatformResourceFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat((DXGI_FORMAT)GPixelFormats[TextureDesc.Format].PlatformFormat, TextureDesc.Flags);
601 Объявляет — D3D12_CLEAR_VALUE* ClearValuePtr = nullptr;
602 Если (bCreateDSV && TextureDesc.ClearValue.ColorBinding == EClearBinding::EDepthStencilBound)
604   Объявляет — const DXGI_FORMAT PlatformDepthStencilFormat = UE::DXGIUtilities::FindDepthStencilFormat(PlatformResourceFormat);
606   Записывает в ClearValue значение CD3DX12_CLEAR_VALUE(PlatformDepthStencilFormat, TextureDesc.ClearValue.Value.DSValue.Depth, (uint8)TextureDesc.ClearValue.Value.DSValue.Stencil)
607   Записывает в ClearValuePtr значение &ClearValue
609 Иначе
609   Если (bCreateRTV && TextureDesc.ClearValue.ColorBinding == EClearBinding::EColorBound)
611     Объявляет — const bool bSRGB = EnumHasAnyFlags(TextureDesc.Flags, TexCreate_SRGB);
612     Объявляет — const DXGI_FORMAT PlatformRenderTargetFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
614     Записывает в ClearValue значение CD3DX12_CLEAR_VALUE(PlatformRenderTargetFormat, TextureDesc.ClearValue.Value.Color)
615     Записывает в ClearValuePtr значение &ClearValue
618 Возвращает ClearValuePtr
```

<a id="sym-1269201"></a>

## FD3D12DynamicRHI::CreateTextureInternal

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 621 · function

```
FD3D12DynamicRHI::FCreateTextureInternalResult FD3D12DynamicRHI::CreateTextureInternal(const FRHITextureCreateDesc & InCreateDesc,ID3D12ResourceAllocator * ResourceAllocator)
```

AST · строки 621–820

```
623 Ветка препроцессора — #if PLATFORM_WINDOWS
624   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::CreateTextureInternal)
627   Объявляет — FRHITextureCreateDesc CreateDesc = InCreateDesc;
628   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
629   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
630   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
633   Вызывает check(!EnumHasAnyFlags(CreateDesc.Flags, TexCreate_Virtual))
635   Объявляет — const bool bCreateAsCopyDest = (ResourceAllocator == nullptr && CreateDesc.InitAction != ERHITextureInitAction::Default);
638   Объявляет — FD3D12ResourceDesc ResourceDesc = GetResourceDesc(CreateDesc);
640   Объявляет — D3D12_CLEAR_VALUE ClearValue;
641   Объявляет — D3D12_CLEAR_VALUE* ClearValuePtr = UE::D3D12RHI::TextureUtils::FillClearValue(ClearValue, ResourceDesc, CreateDesc);
643   Объявляет — const FD3D12Resource::FD3D12ResourceTypeHelper Type(ResourceDesc, D3D12_HEAP_TYPE_DEFAULT);
644   Объявляет — const ED3D12Access DesiredD3D12Access = Type.GetOptimalInitialD3D12Access(ConvertToD3D12Access(CreateDesc.InitialState), true);
646   Объявляет — const ED3D12Access InitialD3D12Access = [DesiredD3D12Access, bCreateAsCopyDest, &ResourceDesc]() { if (bFormatAliasedTexturesMustBeCreatedUsingCommonLayout && ResourceDesc.SupportsUncompressedUAV()) { // When creating a resource with castable formats, d3d12 uses enhanced barriers behind the scenes // which means we have to start it in the "common" state to then transition it to "legacy" barriers return ED3D12Access::Common; } else { return bCreateAsCopyDest ? // If we have initial data, we want the resource created in COPY_DEST so we can copy the data immediately ED3D12Access::CopyDest : // Otherwise, create the resource in the calculated optimal state DesiredD3D12Access; } }();
664   Объявляет — FD3D12Adapter* Adapter = &GetAdapter();
665   Объявляет — FD3D12Texture* D3D12TextureOut = Adapter->CreateLinkedObject<FD3D12Texture>(CreateDesc.GPUMask, [&](FD3D12Device* Device, FD3D12Texture* FirstLinkedObject) { FD3D12Texture* NewTexture = CreateNewD3D12Texture(CreateDesc, Device); #if NAME_OBJECTS if (CreateDesc.DebugName) { TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::SetDebugName); NewTexture->SetName(CreateDesc.DebugName); } #endif // NAME_OBJECTS FD3D12ResourceLocation& Location = NewTexture->ResourceLocation; if (ResourceAllocator) { const D3D12_HEAP_TYPE HeapType = EnumHasAnyFlags(CreateDesc.Flags, TexCreate_CPUReadback) ? D3D12_HEAP_TYPE_READBACK : D3D12_HEAP_TYPE_DEFAULT; ResourceAllocator->AllocateTexture( Device->GetGPUIndex(), HeapType, ResourceDesc, (EPixelFormat)CreateDesc.Format, InitialD3D12Access, ED3D12ResourceStateMode::Default, DesiredD3D12Access, ClearValuePtr, CreateDesc.DebugName, Location); Location.SetOwner(NewTexture); } else if(EnumHasAnyFlags(CreateDesc.Flags, TexCreate_CPUReadback)) { uint64 Size = 0; uint32 NumSubResources = ResourceDesc.MipLevels; if (CreateDesc.IsTextureArray()) { NumSubResources *= ResourceDesc.DepthOrArraySize; } Device->GetDevice()->GetCopyableFootprints(&ResourceDesc, 0, NumSubResources, 0, nullptr, nullptr, nullptr, &Size); FD3D12Resource* Resource = nullptr; VERIFYD3D12CREATETEXTURERESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, Device->GetGPUMask(), Device->GetVisibilityMask(), Size, &Resource, CreateDesc.DebugName), ResourceDesc, Device->GetDevice()); Location.AsStandAlone(Resource); } else if (CreateDesc.IsTexture3D()) { if (ResourceDesc.bReservedResource) { FD3D12Resource* Resource = nullptr; VERIFYD3D12CREATETEXTURERESULT( Adapter->CreateReservedResource( ResourceDesc, Device->GetGPUMask(), InitialD3D12Access, ED3D12ResourceStateMode::MultiState, DesiredD3D12Access, ClearValuePtr, &Resource, CreateDesc.DebugName, false), ResourceDesc, Device->GetDevice()); D3D12_RESOURCE_ALLOCATION_INFO AllocInfo = Device->GetResourceAllocationInfo(ResourceDesc); Location.AsStandAlone(Resource, AllocInfo.SizeInBytes); if (EnumHasAllFlags(CreateDesc.Flags, TexCreate_ImmediateCommit)) { Resource->CommitReservedResource(Device->GetQueue(ED3D12QueueType::Direct).D3DCommandQueue, UINT64_MAX /*commit entire resource*/); } } else { VERIFYD3D12CREATETEXTURERESULT( Device->GetTextureAllocator().AllocateTexture( ResourceDesc, ClearValuePtr, CreateDesc.Format, Location, InitialD3D12Access, DesiredD3D12Access, CreateDesc.DebugName), ResourceDesc, Device->GetDevice()); } Location.SetOwner(NewTexture); } else { SafeCreateTexture2D( Device, Adapter, ResourceDesc, ClearValuePtr, &Location, NewTexture, CreateDesc.Format, CreateDesc.Flags, InitialD3D12Access, DesiredD3D12Access, CreateDesc.DebugName); } // Unlock immediately if no initial data if (!bCreateAsCopyDest) { Location.UnlockPoolData(); } check(Location.IsValid()); #if !D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV if (ResourceDesc.NeedsUAVAliasWorkarounds()) { Adapter->CreateUAVAliasResourceDesc(Location); } #endif NewTexture->CreateViews(FirstLinkedObject); #if WITH_GPUDEBUGCRASH if (EnumHasAnyFlags(CreateDesc.Flags, TexCreate_Invalid)) { ID3D12Pageable* EvictableTexture = NewTexture->GetResource()->GetPageable(); Device->GetDevice()->Evict(1, &EvictableTexture); } #endif return NewTexture; });
797   Вызывает FD3D12TextureStats::D3D12TextureAllocated(*D3D12TextureOut)
804   Объявляет — const bool bNeedsDiscard = (DesiredD3D12Access != ED3D12Access::Discard) && !EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS) && EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
808   Объявляет — FCreateTextureInternalResult Result{};
809   Записывает в Result.Texture значение D3D12TextureOut
810   Записывает в Result.CreateD3D12Access значение InitialD3D12Access
811   Записывает в Result.DesiredD3D12Access значение DesiredD3D12Access
812   Записывает в Result.bNeedsDiscard значение bNeedsDiscard
814   Возвращает Result
815   Ветка препроцессора — #else
816     Вызывает checkf(false, TEXT("XBOX_CODE_MERGE : Removed. The Xbox platform version should be used."))
817     Объявляет — FCreateTextureInternalResult Result{};
818     Возвращает Result
```

<a id="sym-1269202"></a>

## FD3D12DynamicRHI::CreateTextureInternal::__anon60160ff20102

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 646 · function

```
FD3D12DynamicRHI::CreateTextureInternal::__anon60160ff20102()
```

Лямбда AST · строки 646–662

```
646 Захват лямбды — [DesiredD3D12Access, bCreateAsCopyDest, &ResourceDesc]
647 Если (bFormatAliasedTexturesMustBeCreatedUsingCommonLayout && ResourceDesc.SupportsUncompressedUAV())
652   Возвращает ED3D12Access::Common
654 Иначе
656   Возвращает bCreateAsCopyDest ? // If we have initial data, we want the resource created in COPY_DEST so we can copy the data immediately ED3D12Access::CopyDest : // Otherwise, create the resource in the calculated optimal state DesiredD3D12Access
```

<a id="sym-1269203"></a>

## FD3D12DynamicRHI::CreateTextureInternal::__anon60160ff20202

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 666 · function

```
FD3D12DynamicRHI::CreateTextureInternal::__anon60160ff20202(FD3D12Device* Device, FD3D12Texture* FirstLinkedObject)
```

Лямбда AST · строки 666–795

```
665 Захват лямбды — [&]
667 Объявляет — FD3D12Texture* NewTexture = CreateNewD3D12Texture(CreateDesc, Device);
669 Ветка препроцессора — #if NAME_OBJECTS
670   Если (CreateDesc.DebugName)
672     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::SetDebugName)
673     Вызывает NewTexture->SetName(CreateDesc.DebugName)
677 Объявляет — FD3D12ResourceLocation& Location = NewTexture->ResourceLocation;
679 Если (ResourceAllocator)
681   Объявляет — const D3D12_HEAP_TYPE HeapType = EnumHasAnyFlags(CreateDesc.Flags, TexCreate_CPUReadback) ? D3D12_HEAP_TYPE_READBACK : D3D12_HEAP_TYPE_DEFAULT;
682   Вызывает ResourceAllocator->AllocateTexture( Device->GetGPUIndex(), HeapType, ResourceDesc, (EPixelFormat)CreateDesc.Format, InitialD3D12Access, ED3D12ResourceStateMode::Default, DesiredD3D12Access, ClearValuePtr, CreateDesc.DebugName, Location)
693   Вызывает Location.SetOwner(NewTexture)
695 Иначе
695   Если (EnumHasAnyFlags(CreateDesc.Flags, TexCreate_CPUReadback))
697     Объявляет — uint64 Size = 0;
698     Объявляет — uint32 NumSubResources = ResourceDesc.MipLevels;
699     Если (CreateDesc.IsTextureArray())
701       Обновляет NumSubResources операцией *= с ResourceDesc.DepthOrArraySize
703     Вызывает Device->GetDevice()->GetCopyableFootprints(&ResourceDesc, 0, NumSubResources, 0, nullptr, nullptr, nullptr, &Size)
705     Объявляет — FD3D12Resource* Resource = nullptr;
706     Вызывает VERIFYD3D12CREATETEXTURERESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, Device->GetGPUMask(), Device->GetVisibilityMask(), Size, &Resource, CreateDesc.DebugName), ResourceDesc, Device->GetDevice())
707     Вызывает Location.AsStandAlone(Resource)
709   Иначе
709     Если (CreateDesc.IsTexture3D())
711       Если (ResourceDesc.bReservedResource)
713         Объявляет — FD3D12Resource* Resource = nullptr;
714         Вызывает VERIFYD3D12CREATETEXTURERESULT( Adapter->CreateReservedResource( ResourceDesc, Device->GetGPUMask(), InitialD3D12Access, ED3D12ResourceStateMode::MultiState, DesiredD3D12Access, ClearValuePtr, &Resource, CreateDesc.DebugName, false), ResourceDesc, Device->GetDevice())
728         Объявляет — D3D12_RESOURCE_ALLOCATION_INFO AllocInfo = Device->GetResourceAllocationInfo(ResourceDesc);
730         Вызывает Location.AsStandAlone(Resource, AllocInfo.SizeInBytes)
732         Если (EnumHasAllFlags(CreateDesc.Flags, TexCreate_ImmediateCommit))
734           Вызывает Resource->CommitReservedResource(Device->GetQueue(ED3D12QueueType::Direct).D3DCommandQueue, UINT64_MAX /*commit entire resource*/)
737       Иначе
739         Вызывает VERIFYD3D12CREATETEXTURERESULT( Device->GetTextureAllocator().AllocateTexture( ResourceDesc, ClearValuePtr, CreateDesc.Format, Location, InitialD3D12Access, DesiredD3D12Access, CreateDesc.DebugName), ResourceDesc, Device->GetDevice())
752       Вызывает Location.SetOwner(NewTexture)
754     Иначе
756       Вызывает SafeCreateTexture2D( Device, Adapter, ResourceDesc, ClearValuePtr, &Location, NewTexture, CreateDesc.Format, CreateDesc.Flags, InitialD3D12Access, DesiredD3D12Access, CreateDesc.DebugName)
771 Если (!bCreateAsCopyDest)
773   Вызывает Location.UnlockPoolData()
776 Вызывает check(Location.IsValid())
778 Ветка препроцессора — #if !D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
779   Если (ResourceDesc.NeedsUAVAliasWorkarounds())
781     Вызывает Adapter->CreateUAVAliasResourceDesc(Location)
785 Вызывает NewTexture->CreateViews(FirstLinkedObject)
787 Ветка препроцессора — #if WITH_GPUDEBUGCRASH
788   Если (EnumHasAnyFlags(CreateDesc.Flags, TexCreate_Invalid))
790     Объявляет — ID3D12Pageable* EvictableTexture = NewTexture->GetResource()->GetPageable();
791     Вызывает Device->GetDevice()->Evict(1, &EvictableTexture)
794 Возвращает NewTexture
```

<a id="sym-1269204"></a>

## UE::D3D12RHI::TextureUtils::ReconcileInitialState

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 822 · function

```
void UE::D3D12RHI::TextureUtils::ReconcileInitialState(FRHICommandListBase & RHICmdList,FD3D12Texture * Texture,ED3D12Access CurrentD3D12Access,ED3D12Access NeededD3D12Access,bool bNeedsDiscard)
```

Границы Ctags · строки 822–900

```
829 Если (bNeedsDiscard)
831   Вызывает RHICmdList.EnqueueLambda([Texture, CurrentD3D12Access, NeededD3D12Access](FRHICommandListBase& ExecutingCmdList) { for (FD3D12Texture::FLinkedObjectIterator TextureIt(Texture); TextureIt; ++TextureIt) { const ETextureCreateFlags Flags = TextureIt->GetDesc().Flags; const uint32 GPUIndex = TextureIt->GetParentDevice()->GetGPUIndex(); FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FD3D12Resource* const Resource = TextureIt->GetResource(); ED3D12Access NextD3D12Access = CurrentD3D12Access; if (Context.GetPipeline() == ERHIPipeline::AsyncCompute) { if (!EnumHasAnyFlags(Flags, TexCreate_UAV)) { checkf(false, TEXT("Can't discard non-UAVs for ERHIPipeline::AsyncCompute.")); goto SkipDiscard; } NextD3D12Access = ED3D12Access::UAVMask; } else if (EnumHasAnyFlags(Flags, TexCreate_RenderTargetable)) { NextD3D12Access = ED3D12Access::RTV; } else if (EnumHasAnyFlags(Flags, TexCreate_DepthStencilTargetable)) { NextD3D12Access = ED3D12Access::DSVWrite; } if (CurrentD3D12Access != NextD3D12Access) { Context.AddBarrier( Resource, CurrentD3D12Access, NextD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); Context.FlushResourceBarriers(); } Context.GetCommandList().GraphicsCommandList()->DiscardResource(Resource->GetResource(), nullptr); SkipDiscard: if (NextD3D12Access != NeededD3D12Access) { Context.AddBarrier( Resource, NextD3D12Access, NeededD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); } } })
884 Иначе
884   Если (CurrentD3D12Access != NeededD3D12Access)
886     Вызывает RHICmdList.EnqueueLambda([Texture, CurrentD3D12Access, NeededD3D12Access](FRHICommandListBase& ExecutingCmdList) { for (FD3D12Texture::FLinkedObjectIterator TextureIt(Texture); TextureIt; ++TextureIt) { const uint32 GPUIndex = TextureIt->GetParentDevice()->GetGPUIndex(); FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); Context.AddBarrier( TextureIt->GetResource(), CurrentD3D12Access, NeededD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); } })
```

<a id="sym-1269205"></a>

## UE::D3D12RHI::TextureUtils::ReconcileInitialState::__anon60160ff20302

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 832 · function

```
UE::D3D12RHI::TextureUtils::ReconcileInitialState::__anon60160ff20302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 832–882

```
831 Захват лямбды — [Texture, CurrentD3D12Access, NeededD3D12Access]
833 Цикл — for (FD3D12Texture::FLinkedObjectIterator TextureIt(Texture); TextureIt; ++TextureIt)
835   Объявляет — const ETextureCreateFlags Flags = TextureIt->GetDesc().Flags;
836   Объявляет — const uint32 GPUIndex = TextureIt->GetParentDevice()->GetGPUIndex();
837   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
838   Объявляет — FD3D12Resource* const Resource = TextureIt->GetResource();
840   Объявляет — ED3D12Access NextD3D12Access = CurrentD3D12Access;
841   Если (Context.GetPipeline() == ERHIPipeline::AsyncCompute)
843     Если (!EnumHasAnyFlags(Flags, TexCreate_UAV))
845       Вызывает checkf(false, TEXT("Can't discard non-UAVs for ERHIPipeline::AsyncCompute."))
846       Переходит к метке — goto SkipDiscard;
849     Записывает в NextD3D12Access значение ED3D12Access::UAVMask
851   Иначе
851     Если (EnumHasAnyFlags(Flags, TexCreate_RenderTargetable))
853       Записывает в NextD3D12Access значение ED3D12Access::RTV
855     Иначе
855       Если (EnumHasAnyFlags(Flags, TexCreate_DepthStencilTargetable))
857         Записывает в NextD3D12Access значение ED3D12Access::DSVWrite
860   Если (CurrentD3D12Access != NextD3D12Access)
862     Вызывает Context.AddBarrier( Resource, CurrentD3D12Access, NextD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
867     Вызывает Context.FlushResourceBarriers()
870   Вызывает Context.GetCommandList().GraphicsCommandList()->DiscardResource(Resource->GetResource(), nullptr)
872   Операция — SkipDiscard: if (NextD3D12Access != NeededD3D12Access) { Context.AddBarrier( Resource, NextD3D12Access, NeededD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); }
```

<a id="sym-1269206"></a>

## UE::D3D12RHI::TextureUtils::ReconcileInitialState::__anon60160ff20402

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 887 · function

```
UE::D3D12RHI::TextureUtils::ReconcileInitialState::__anon60160ff20402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 887–898

```
886 Захват лямбды — [Texture, CurrentD3D12Access, NeededD3D12Access]
888 Цикл — for (FD3D12Texture::FLinkedObjectIterator TextureIt(Texture); TextureIt; ++TextureIt)
890   Объявляет — const uint32 GPUIndex = TextureIt->GetParentDevice()->GetGPUIndex();
891   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
892   Вызывает Context.AddBarrier( TextureIt->GetResource(), CurrentD3D12Access, NeededD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
```

<a id="sym-1269207"></a>

## CalculateSubresourceCount

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 902 · function

```
uint32 CalculateSubresourceCount(const FRHITextureDesc & TextureDesc)
```

AST · строки 902–911

```
905 Объявляет — uint16 ArraySize = TextureDesc.IsTextureArray() ? TextureDesc.ArraySize : 1;
906 Если (TextureDesc.IsTextureCube())
908   Обновляет ArraySize операцией *= с 6
910 Возвращает TextureDesc.NumMips * ArraySize
```

<a id="sym-1269208"></a>

## UE::D3D12RHI::TextureUtils::CalculateResourceSize

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 913 · function

```
uint64 UE::D3D12RHI::TextureUtils::CalculateResourceSize(FD3D12Texture * Texture)
```

Границы Ctags · строки 913–931

```
915 Объявляет — const uint32 NumSubresources = CalculateSubresourceCount(Texture->GetDesc());
917 Объявляет — const D3D12_RESOURCE_DESC& ResourceDesc = Texture->GetResource()->GetDesc();
918 Объявляет — uint64 AllocationSize = 0;
919 Вызывает Texture->GetParentDevice()->GetDevice()->GetCopyableFootprints( &ResourceDesc, 0, NumSubresources, 0, nullptr, nullptr, nullptr, &AllocationSize )
930 Возвращает AllocationSize
```

<a id="sym-1269209"></a>

## UE::D3D12RHI::TextureUtils::CopyBulkData

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 933 · function

```
void UE::D3D12RHI::TextureUtils::CopyBulkData(void * UploadMemory,uint64 UploadMemorySize,FD3D12Texture * Texture,FResourceBulkDataInterface * BulkData)
```

Границы Ctags с фрагментами · строки 933–994

```
935 Объявляет — const uint32 NumSubresources = CalculateSubresourceCount(Texture->GetDesc());
936 Вызывает CA_ASSUME(NumSubresources > 0)
938 Объявляет — const size_t FootprintsMemorySize = NumSubresources * (sizeof(D3D12_PLACED_SUBRESOURCE_FOOTPRINT) + sizeof(UINT) + sizeof(UINT64));
939 Объявляет — const bool bAllocateOnStack = (FootprintsMemorySize < 4096);
940 Объявляет — void* const FootprintsMemory = bAllocateOnStack ? FMemory_Alloca(FootprintsMemorySize) : FMemory::Malloc(FootprintsMemorySize);
941 Операция — ON_SCOPE_EXIT { if (!bAllocateOnStack) { FMemory::Free(FootprintsMemory); } }
949 Вызывает CA_ASSUME(FootprintsMemory != nullptr)
951 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT* const Footprints = reinterpret_cast<D3D12_PLACED_SUBRESOURCE_FOOTPRINT*>(FootprintsMemory);
952 Объявляет — UINT* const Rows = reinterpret_cast<UINT*>(Footprints + NumSubresources);
953 Объявляет — UINT64* const RowSizeInBytes = reinterpret_cast<UINT64*>(Rows + NumSubresources);
955 Объявляет — FD3D12Device* Device = Texture->GetParentDevice();
957 Объявляет — const D3D12_RESOURCE_DESC& ResourceDesc = Texture->GetResource()->GetDesc();
958 Вызывает Device->GetDevice()->GetCopyableFootprints(&ResourceDesc, 0, NumSubresources, 0, Footprints, Rows, RowSizeInBytes, nullptr)
960 Вызывает check(UploadMemorySize >= BulkData->GetResourceBulkDataSize())
962 Объявляет — uint8* const DestinationDataStart = reinterpret_cast<uint8*>(UploadMemory);
963 Объявляет — const uint8* const SourceDataStart = reinterpret_cast<const uint8*>(BulkData->GetResourceBulkData());
965 Объявляет — const uint8* SrcData = SourceDataStart;
967 Цикл — for (uint32 Subresource = 0; Subresource < NumSubresources; Subresource++)
969   Объявляет — uint8* DstData = DestinationDataStart + Footprints[Subresource].Offset;
971   Объявляет — const uint32 NumRows = Rows[Subresource] * Footprints[Subresource].Footprint.Depth;
972   Объявляет — const uint32 SrcRowPitch = RowSizeInBytes[Subresource];
973   Объявляет — const uint32 DstRowPitch = Footprints[Subresource].Footprint.RowPitch;
976   Если (SrcRowPitch == DstRowPitch)
978     Вызывает FMemory::Memcpy(DstData, SrcData, SrcRowPitch * NumRows)
979     Обновляет SrcData операцией += с SrcRowPitch * NumRows
981   Иначе
983     Цикл — for (uint32 Row = 0; Row < NumRows; ++Row)
985       Вызывает FMemory::Memcpy(DstData, SrcData, SrcRowPitch)
987       Обновляет SrcData операцией += с SrcRowPitch
988       Обновляет DstData операцией += с DstRowPitch
993 Вызывает check(SrcData == SourceDataStart + BulkData->GetResourceBulkDataSize())
```

<a id="sym-1269210"></a>

## UE::D3D12RHI::TextureUtils::GetInitializerSubresourceFootprint

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 997 · function

```
D3D12_PLACED_SUBRESOURCE_FOOTPRINT UE::D3D12RHI::TextureUtils::GetInitializerSubresourceFootprint(FD3D12Texture * Texture,uint32 Subresource,uint32 & NumRows)
```

Границы Ctags с фрагментами · строки 997–1027

```
999 Объявляет — FD3D12Device* Device = Texture->GetParentDevice();
1000 Объявляет — const FD3D12ResourceDesc& ResourceDesc = Texture->GetResource()->GetDesc();
1002 Объявляет — const uint32 MaxSubresources = CalculateSubresourceCount(Texture->GetDesc());
1003 Объявляет — const uint32 SubresourceIndex = Subresource < MaxSubresources ? Subresource : (MaxSubresources - 1);
1005 Объявляет — const uint32 NumSubresources = SubresourceIndex + 1;
1007 Объявляет — const size_t FootprintsMemorySize = NumSubresources * (sizeof(D3D12_PLACED_SUBRESOURCE_FOOTPRINT) + sizeof(UINT));
1008 Объявляет — const bool bAllocateOnStack = (FootprintsMemorySize < 4096);
1009 Объявляет — void* const FootprintsMemory = bAllocateOnStack ? FMemory_Alloca(FootprintsMemorySize) : FMemory::Malloc(FootprintsMemorySize);
1010 Операция — ON_SCOPE_EXIT { if (!bAllocateOnStack) { FMemory::Free(FootprintsMemory); } }
1018 Вызывает CA_ASSUME(FootprintsMemory != nullptr)
1020 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT* const Footprints = reinterpret_cast<D3D12_PLACED_SUBRESOURCE_FOOTPRINT*>(FootprintsMemory);
1021 Объявляет — UINT* const Rows = reinterpret_cast<UINT*>(Footprints + NumSubresources);
1023 Вызывает Device->GetDevice()->GetCopyableFootprints(&ResourceDesc, 0, NumSubresources, 0, Footprints, Rows, nullptr, nullptr)
1025 Записывает в NumRows значение Rows[SubresourceIndex]
1026 Возвращает Footprints[SubresourceIndex]
```

<a id="sym-1269211"></a>

## CreateTextureInitializerForWriting

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1029 · function

```
UE::RHICore::FBaseTextureInitializerImplementation CreateTextureInitializerForWriting(FRHICommandListBase & RHICmdList,const FD3D12DynamicRHI::FCreateTextureInternalResult & CreateResult)
```

AST · строки 1029–1067

```
1031 Объявляет — FD3D12Texture* Texture = CreateResult.Texture;
1033 Объявляет — const uint64 TextureSize = UE::D3D12RHI::TextureUtils::CalculateResourceSize(Texture);
1035 Объявляет — FD3D12ResourceLocation UploadLocation(Texture->GetParentDevice());
1036 Вызывает Texture->GetParentDevice()->GetDefaultFastAllocator().Allocate(TextureSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, &UploadLocation)
1038 Объявляет — void* WritableData = UploadLocation.GetMappedBaseAddress();
1040 Возвращает UE::RHICore::FBaseTextureInitializerImplementation(RHICmdList, Texture, WritableData, TextureSize, [Texture = TRefCountPtr<FD3D12Texture>(Texture), CreateD3D12Access = CreateResult.CreateD3D12Access, DesiredD3D12Access = CreateResult.DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)](FRHICommandListBase& RHICmdList) mutable { UE::D3D12RHI::TextureUtils::ReconcileInitialState(RHICmdList, Texture, CreateD3D12Access, ED3D12Access::CopyDest, false); Texture->UploadInitialData(RHICmdList, MoveTemp(UploadLocation), DesiredD3D12Access); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); }, [Texture = TRefCountPtr<FD3D12Texture>(Texture), WritableData](FRHITextureInitializer::FSubresourceIndex SubresourceIndex) { const FD3D12ResourceDesc& ResourceDesc = Texture->GetResource()->GetDesc(); const uint32 ArrayOffset = UE::RHICore::GetCombinedArrayIndex(Texture->GetDesc(), SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex); const uint32 Subresource = CalcSubresource(SubresourceIndex.MipIndex, ArrayOffset, ResourceDesc.MipLevels); uint32 NumRows = 0; const D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedFootprint = UE::D3D12RHI::TextureUtils::GetInitializerSubresourceFootprint(Texture, Subresource, NumRows); FRHITextureSubresourceInitializer Result{}; Result.Data = reinterpret_cast<uint8*>(WritableData) + PlacedFootprint.Offset; Result.Stride = PlacedFootprint.Footprint.RowPitch; Result.Size = PlacedFootprint.Footprint.RowPitch * NumRows * PlacedFootprint.Footprint.Depth; return Result; } )
```

<a id="sym-1269212"></a>

## CreateTextureInitializerForWriting::__anon60160ff20502

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1042 · function

```
CreateTextureInitializerForWriting::__anon60160ff20502(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1042–1047

```
1041 Захват лямбды — [Texture = TRefCountPtr<FD3D12Texture>(Texture), CreateD3D12Access = CreateResult.CreateD3D12Access, DesiredD3D12Access = CreateResult.DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)]
1043 Вызывает UE::D3D12RHI::TextureUtils::ReconcileInitialState(RHICmdList, Texture, CreateD3D12Access, ED3D12Access::CopyDest, false)
1045 Вызывает Texture->UploadInitialData(RHICmdList, MoveTemp(UploadLocation), DesiredD3D12Access)
1046 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1269213"></a>

## CreateTextureInitializerForWriting::__anon60160ff20602

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1049 · function

```
CreateTextureInitializerForWriting::__anon60160ff20602(FRHITextureInitializer::FSubresourceIndex SubresourceIndex)
```

Лямбда AST · строки 1049–1065

```
1048 Захват лямбды — [Texture = TRefCountPtr<FD3D12Texture>(Texture), WritableData]
1050 Объявляет — const FD3D12ResourceDesc& ResourceDesc = Texture->GetResource()->GetDesc();
1052 Объявляет — const uint32 ArrayOffset = UE::RHICore::GetCombinedArrayIndex(Texture->GetDesc(), SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex);
1053 Объявляет — const uint32 Subresource = CalcSubresource(SubresourceIndex.MipIndex, ArrayOffset, ResourceDesc.MipLevels);
1055 Объявляет — uint32 NumRows = 0;
1056 Объявляет — const D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedFootprint = UE::D3D12RHI::TextureUtils::GetInitializerSubresourceFootprint(Texture, Subresource, NumRows);
1058 Объявляет — FRHITextureSubresourceInitializer Result{};
1060 Записывает в Result.Data значение reinterpret_cast<uint8*>(WritableData) + PlacedFootprint.Offset
1061 Записывает в Result.Stride значение PlacedFootprint.Footprint.RowPitch
1062 Записывает в Result.Size значение PlacedFootprint.Footprint.RowPitch * NumRows * PlacedFootprint.Footprint.Depth
1064 Возвращает Result
```

<a id="sym-1269214"></a>

## FD3D12DynamicRHI::RHICreateTextureInitializer

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1069 · function

```
FRHITextureInitializer FD3D12DynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1069–1110

```
1071 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::RHICreateTextureInitializer)
1072 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
1073 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
1074 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
1076 Объявляет — FCreateTextureInternalResult CreateResult = CreateTextureInternal(CreateDesc, nullptr);
1078 Если (CreateDesc.InitAction == ERHITextureInitAction::Default)
1081   Возвращает UE::RHICore::FBaseTextureInitializerImplementation(RHICmdList, CreateResult.Texture, [Texture = TRefCountPtr<FD3D12Texture>(CreateResult.Texture), CreateD3D12Access = CreateResult.CreateD3D12Access, DesiredD3D12Access = CreateResult.DesiredD3D12Access, bNeedsDiscard = CreateResult.bNeedsDiscard](FRHICommandListBase& RHICmdList) mutable { UE::D3D12RHI::TextureUtils::ReconcileInitialState(RHICmdList, Texture, CreateD3D12Access, DesiredD3D12Access, bNeedsDiscard); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); } )
1090 Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData)
1092   Вызывает check(CreateDesc.BulkData)
1094   Объявляет — UE::RHICore::FBaseTextureInitializerImplementation Initializer(CreateTextureInitializerForWriting(RHICmdList, CreateResult));
1096   Вызывает UE::D3D12RHI::TextureUtils::CopyBulkData(Initializer.GetWritableData(), Initializer.GetWritableSize(), CreateResult.Texture, CreateDesc.BulkData)
1099   Вызывает CreateDesc.BulkData->Discard()
1101   Возвращает MoveTemp(Initializer)
1104 Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
1106   Возвращает CreateTextureInitializerForWriting(RHICmdList, CreateResult)
1109 Возвращает UE::RHICore::HandleUnknownTextureInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1269215"></a>

## FD3D12DynamicRHI::RHICreateTextureInitializer::__anon60160ff20702

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1083 · function

```
FD3D12DynamicRHI::RHICreateTextureInitializer::__anon60160ff20702(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1083–1086

```
1082 Захват лямбды — [Texture = TRefCountPtr<FD3D12Texture>(CreateResult.Texture), CreateD3D12Access = CreateResult.CreateD3D12Access, DesiredD3D12Access = CreateResult.DesiredD3D12Access, bNeedsDiscard = CreateResult.bNeedsDiscard]
1084 Вызывает UE::D3D12RHI::TextureUtils::ReconcileInitialState(RHICmdList, Texture, CreateD3D12Access, DesiredD3D12Access, bNeedsDiscard)
1085 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1269216"></a>

## FWaitInitialMipDataUploadTask::FWaitInitialMipDataUploadTask

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1119 · function

```
FWaitInitialMipDataUploadTask::FWaitInitialMipDataUploadTask(FD3D12Texture * InTexture,FD3D12ResourceLocation && InTempResourceLocation,FD3D12ResourceLocation && InTempResourceLocationLowMips)
```

AST · строки 1119–1127

```
1123 Инициализирует — : Texture(InTexture) , TempResourceLocation(MoveTemp(InTempResourceLocation)) , TempResourceLocationLowMips(MoveTemp(InTempResourceLocationLowMips))
1126 Пустое тело функции.
```

<a id="sym-1269217"></a>

## FWaitInitialMipDataUploadTask::DoTask

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1129 · function

```
void FWaitInitialMipDataUploadTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1129–1136

```
1131 Перебор — for (FD3D12Texture& CurrentTexture : *Texture)
1134   Вызывает CurrentTexture.ResourceLocation.UnlockPoolData()
```

<a id="sym-1269218"></a>

## FWaitInitialMipDataUploadTask::GetSubsequentsMode

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1138 · function

```
ESubsequentsMode::Type FWaitInitialMipDataUploadTask::GetSubsequentsMode()
```

AST · строки 1138–1141

```
1140 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1269219"></a>

## FWaitInitialMipDataUploadTask::GetDesiredThread

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1143 · function

```
ENamedThreads::Type FWaitInitialMipDataUploadTask::GetDesiredThread()
```

AST · строки 1143–1146

```
1145 Возвращает ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1269220"></a>

## FWaitInitialMipDataUploadTask::GetStatId

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1148 · function

```
TStatId FWaitInitialMipDataUploadTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FGatherRequestsTask, STATGROUP_D3D12RHI. Сам вызов записан как отдельная инструкция.

AST · строки 1148–1151

```
1150 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FGatherRequestsTask, STATGROUP_D3D12RHI)
```

<a id="sym-1269221"></a>

## FD3D12DynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1154 · function

```
FTextureRHIRef FD3D12DynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 1154–1421

```
1156 Вызывает check(GRHISupportsAsyncTextureCreation)
1157 Объявляет — const ETextureCreateFlags InvalidFlags = TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilTargetable | TexCreate_UAV | TexCreate_Presentable | TexCreate_CPUReadback;
1158 Вызывает check(!EnumHasAnyFlags(Flags, InvalidFlags))
1160 Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(DebugName) .SetExtent(FIntPoint(SizeX, SizeY)) .SetFormat((EPixelFormat)Format) .SetFlags(Flags) .SetNumMips(NumMips) .SetInitialState(ERHIAccess::SRVMask);
1168 Объявляет — const DXGI_FORMAT PlatformResourceFormat = (DXGI_FORMAT)GPixelFormats[Format].PlatformFormat;
1169 Объявляет — const DXGI_FORMAT PlatformShaderResourceFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, EnumHasAnyFlags(Flags, TexCreate_SRGB));
1170 Объявляет — const D3D12_RESOURCE_DESC TextureDesc = CD3DX12_RESOURCE_DESC::Tex2D( PlatformResourceFormat, SizeX, SizeY, 1, NumMips, 1, // Sample count 0);
1179 Объявляет — D3D12_SUBRESOURCE_DATA SubResourceData[MAX_TEXTURE_MIP_COUNT] = { };
1180 Цикл — for (uint32 MipIndex = 0; MipIndex < NumInitialMips; ++MipIndex)
1182   Объявляет — uint64 RowPitch = 0;
1183   Объявляет — uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(CreateDesc, MipIndex, RowPitch);
1185   Записывает в SubResourceData[MipIndex].pData значение InitialMipData[MipIndex]
1186   Записывает в SubResourceData[MipIndex].RowPitch значение RowPitch
1187   Записывает в SubResourceData[MipIndex].SlicePitch значение MipSize
1190 Объявляет — void* TempBuffer = ZeroBuffer;
1191 Объявляет — uint64 TempBufferSize = ZeroBufferSize;
1192 Цикл — for (uint32 MipIndex = NumInitialMips; MipIndex < NumMips; ++MipIndex)
1194   Объявляет — uint64 RowPitch = 0;
1195   Объявляет — uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(CreateDesc, MipIndex, RowPitch);
1197   Если (MipSize > TempBufferSize)
1199     Вызывает UE_LOGF(LogD3D12RHI, Verbose, "Temp texture streaming buffer not large enough, needed %llu bytes", MipSize)
1200     Вызывает check(TempBufferSize == ZeroBufferSize)
1201     Записывает в TempBufferSize значение MipSize
1202     Записывает в TempBuffer значение FMemory::Malloc(TempBufferSize)
1203     Вызывает FMemory::Memzero(TempBuffer, TempBufferSize)
1206   Записывает в SubResourceData[MipIndex].pData значение TempBuffer
1207   Записывает в SubResourceData[MipIndex].RowPitch значение RowPitch
1208   Записывает в SubResourceData[MipIndex].SlicePitch значение MipSize
1211 Ветка препроцессора — #if !PLATFORM_WINDOWS
1212   Объявляет — FRWScopeLock ReadLock(*RHIGetSuspendedLock(), SLT_ReadOnly);
1215 Объявляет — FD3D12Adapter* Adapter = &GetAdapter();
1216 Объявляет — FD3D12Texture* TextureOut = Adapter->CreateLinkedObject<FD3D12Texture>(FRHIGPUMask::All(), [&](FD3D12Device* Device, FD3D12Texture* FirstLinkedObject) { FD3D12Texture* NewTexture = CreateNewD3D12Texture(CreateDesc, Device); SafeCreateTexture2D(Device, Adapter, TextureDesc, nullptr, &NewTexture->ResourceLocation, NewTexture, (EPixelFormat)Format, Flags, // All resources used in a COPY command list must begin in the COMMON state. ED3D12Access::Common, ED3D12Access::SRVMask, nullptr); D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {}; SRVDesc.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING; SRVDesc.Format = PlatformShaderResourceFormat; SRVDesc.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D; SRVDesc.Texture2D.MostDetailedMip = 0; SRVDesc.Texture2D.MipLevels = NumMips; SRVDesc.Texture2D.PlaneSlice = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, SRVDesc.Format); // Create a wrapper for the SRV and set it on the texture NewTexture->EmplaceSRV(SRVDesc, FirstLinkedObject); return NewTexture; });
1246 Объявляет — FTextureRHIRef TextureOutRHI = TextureOut;
1248 Объявляет — FGraphEventArray CopyCompleteEvents;
1249 Записывает в OutCompletionEvent значение nullptr
1251 Если (TextureOut)
1256   Вызывает check((TextureDesc.Flags & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE) == 0)
1258   Объявляет — FD3D12Device* Device = TextureOut->GetParentDevice();
1259   Объявляет — FD3D12UploadHeapAllocator& UploadHeapAllocator = Adapter->GetUploadHeapAllocator(Device->GetGPUIndex());
1260   Объявляет — uint64 Size = GetRequiredIntermediateSize(TextureOut->GetResource()->GetResource(), 0, NumMips);
1261   Объявляет — uint64 SizeLowMips = 0;
1263   Объявляет — FD3D12ResourceLocation TempResourceLocation(Device);
1264   Объявляет — FD3D12ResourceLocation TempResourceLocationLowMips(Device);
1270   Объявляет — const bool bSplitAllocation = (Size > 4 * 1024 * 1024) && (NumMips > 1);
1273   Объявляет — ID3D12Device* D3D12Device = TextureOut->GetParentDevice()->GetDevice();
1274   Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT Layouts[MAX_TEXTURE_MIP_COUNT] = { };
1275   Объявляет — UINT NumRows[MAX_TEXTURE_MIP_COUNT] = { };
1276   Объявляет — UINT64 RowSizesInBytes[MAX_TEXTURE_MIP_COUNT] = { };
1277   Объявляет — UINT64 TotalBytes = 0;
1278   Объявляет — uint64 SizeMip0 = 0;
1279   Если (bSplitAllocation)
1282     Объявляет — const uint64 FirstSubresource = 0;
1283     Вызывает D3D12Device->GetCopyableFootprints(&TextureDesc, FirstSubresource, NumMips, 0, Layouts, NumRows, RowSizesInBytes, &TotalBytes)
1286     Записывает в SizeMip0 значение Layouts[1].Offset
1287     Вызывает UploadHeapAllocator.AllocUploadResource(SizeMip0, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, TempResourceLocation)
1288     Записывает в Layouts[0].Offset значение TempResourceLocation.GetOffsetFromBaseOfResource()
1291     Записывает в SizeLowMips значение TotalBytes - SizeMip0
1292     Вызывает UploadHeapAllocator.AllocUploadResource(SizeLowMips, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, TempResourceLocationLowMips)
1294     Объявляет — const uint64 LowMipsTotalBufferSize = TempResourceLocationLowMips.GetResource()->GetDesc().Width;
1296     Объявляет — const uint64 BaseOffset = Layouts[1].Offset;
1298     Цикл — for (uint64 MipIndex = 1; MipIndex < NumMips; ++MipIndex)
1300       Вызывает check(Layouts[MipIndex].Offset >= BaseOffset)
1302       Объявляет — const uint64 RelativeMipCopyOffset = Layouts[MipIndex].Offset - BaseOffset;
1305       Обновляет Layouts[MipIndex].Offset операцией -= с BaseOffset
1307       Обновляет Layouts[MipIndex].Offset операцией += с TempResourceLocationLowMips.GetOffsetFromBaseOfResource()
1313       Вызывает check(NumRows[MipIndex] != 0)
1314       Объявляет — const uint64 MipCopySize = Layouts[MipIndex].Footprint.RowPitch * (NumRows[MipIndex] - 1) + RowSizesInBytes[MipIndex];
1318       Объявляет — const uint64 RelativeMipCopyEndOffset = RelativeMipCopyOffset + MipCopySize;
1319       Вызывает checkf(RelativeMipCopyEndOffset <= SizeLowMips, TEXT("Mip tail upload buffer allocation is too small for mip %llu. RelativeMipCopyOffset=%llu, MipCopySize=%llu, RelativeMipCopyEndOffset=%llu, SizeLowMips=%llu."), MipIndex, RelativeMipCopyOffset, MipCopySize, RelativeMipCopyEndOffset, SizeLowMips)
1323       Объявляет — const uint64 AbsoluteMipCopyEndOffset = Layouts[MipIndex].Offset + MipCopySize;
1324       Вызывает checkf(AbsoluteMipCopyEndOffset <= LowMipsTotalBufferSize, TEXT("Mip tail upload buffer total size is too small for mip %llu. Layouts[MipIndex].Offset=%llu, MipCopySize=%llu, AbsoluteMipCopyEndOffset=%llu, LowMipsTotalBufferSize=%llu."), MipIndex, Layouts[MipIndex].Offset, MipCopySize, AbsoluteMipCopyEndOffset, LowMipsTotalBufferSize)
1329   Иначе
1331     Вызывает UploadHeapAllocator.AllocUploadResource(Size, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, TempResourceLocation)
1334   Перебор — for (FD3D12Texture& CurrentTexture : *TextureOut)
1337     Записывает в Device значение CurrentTexture.GetParentDevice()
1339     Объявляет — FD3D12Resource* Resource = CurrentTexture.GetResource();
1341     Объявляет — FD3D12SyncPointRef SyncPoint;
1343     Объявляет — FD3D12CopyScope CopyScope(Device, ED3D12SyncPointType::GPUAndCPU);
1344     Записывает в SyncPoint значение CopyScope.GetSyncPoint()
1346     Вызывает CopyCompleteEvents.Add(SyncPoint->GetGraphEvent())
1353     Если (bSplitAllocation)
1355       Объявляет — UINT64 SizeCopiedMip0 = UpdateSubresources( CopyScope.Context.CopyCommandList().Get(), Resource->GetResource(), TempResourceLocation.GetResource()->GetResource(), 0, // FirstSubresource 1, // NumSubresources SizeMip0, // RequiredSize Layouts, NumRows, RowSizesInBytes, SubResourceData);
1367       Вызывает ensure(SizeCopiedMip0 == SizeMip0)
1369       Объявляет — UINT64 SizeCopiedLowMips = UpdateSubresources( CopyScope.Context.CopyCommandList().Get(), Resource->GetResource(), TempResourceLocationLowMips.GetResource()->GetResource(), 1, // FirstSubresource NumMips-1, // NumSubresources SizeLowMips, // RequiredSize Layouts+1, NumRows+1, RowSizesInBytes+1, SubResourceData+1);
1381       Вызывает ensure(SizeCopiedLowMips == SizeLowMips)
1384     Иначе
1386       Вызывает UpdateSubresources( CopyScope.Context.CopyCommandList().Get(), Resource->GetResource(), TempResourceLocation.GetResource()->GetResource(), TempResourceLocation.GetOffsetFromBaseOfResource(), 0, NumMips, SubResourceData)
1395     Вызывает CopyScope.Context.UpdateResidency(Resource)
1396     Вызывает CopyScope.Context.UpdateResidency(TempResourceLocation.GetResource())
1398     Если (bSplitAllocation)
1400       Вызывает CopyScope.Context.UpdateResidency(TempResourceLocationLowMips.GetResource())
1405   Вызывает FD3D12TextureStats::D3D12TextureAllocated(*TextureOut)
1407   Вызывает check(CopyCompleteEvents.Num() > 0)
1409   Записывает в OutCompletionEvent значение TGraphTask<FWaitInitialMipDataUploadTask>::CreateTask(&CopyCompleteEvents).ConstructAndDispatchWhenReady( TextureOut, MoveTemp(TempResourceLocation), MoveTemp(TempResourceLocationLowMips))
1415 Если (TempBufferSize != ZeroBufferSize)
1417   Вызывает FMemory::Free(TempBuffer)
1420 Возвращает MoveTemp(TextureOutRHI)
```

<a id="sym-1269222"></a>

## FD3D12DynamicRHI::RHIAsyncCreateTexture2D::__anon60160ff20802

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1217 · function

```
FD3D12DynamicRHI::RHIAsyncCreateTexture2D::__anon60160ff20802(FD3D12Device* Device, FD3D12Texture* FirstLinkedObject)
```

Лямбда AST · строки 1217–1245

```
1216 Захват лямбды — [&]
1218 Объявляет — FD3D12Texture* NewTexture = CreateNewD3D12Texture(CreateDesc, Device);
1220 Вызывает SafeCreateTexture2D(Device, Adapter, TextureDesc, nullptr, &NewTexture->ResourceLocation, NewTexture, (EPixelFormat)Format, Flags, // All resources used in a COPY command list must begin in the COMMON state. ED3D12Access::Common, ED3D12Access::SRVMask, nullptr)
1233 Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
1234 Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
1235 Записывает в SRVDesc.Format значение PlatformShaderResourceFormat
1236 Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2D
1237 Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
1238 Записывает в SRVDesc.Texture2D.MipLevels значение NumMips
1239 Записывает в SRVDesc.Texture2D.PlaneSlice значение UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, SRVDesc.Format)
1242 Вызывает NewTexture->EmplaceSRV(SRVDesc, FirstLinkedObject)
1244 Возвращает NewTexture
```

<a id="sym-1269223"></a>

## FD3D12DynamicRHI::RHIComputeMemorySize

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1430 · function

```
uint32 FD3D12DynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

AST · строки 1430–1439

```
1432 Если (!TextureRHI)
1434   Возвращает 0
1437 Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI);
1438 Возвращает Texture->ResourceLocation.GetSize()
```

<a id="sym-1269224"></a>

## GetSubresourceIndices

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1448 · function

```
FSubresourceIndices GetSubresourceIndices(const D3D12_RESOURCE_DESC & Desc,uint32 Index)
```

AST · строки 1448–1458

```
1450 Объявляет — const uint32 MipCount = Desc.MipLevels;
1451 Объявляет — const uint32 SliceCount = Desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D ? 1 : Desc.DepthOrArraySize;
1453 Возвращает FSubresourceIndices { .MipIndex = Index % MipCount, .SliceIndex = (Index / MipCount) % SliceCount, .PlaneIndex = Index / (MipCount * SliceCount) }
```

<a id="sym-1269225"></a>

## GetSubresourceCopyBox

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1460 · function

```
D3D12_BOX GetSubresourceCopyBox(const D3D12_RESOURCE_DESC & Desc,const D3D12_TEXTURE_COPY_LOCATION * OtherLocation,const FSubresourceIndices & Indices,const FPixelFormatInfo & PixelInfo)
```

AST · строки 1460–1480

```
1463 Если (OtherLocation->Type == D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT)
1465   Возвращает { .left = 0, .top = 0, .front = 0, .right = OtherLocation->PlacedFootprint.Footprint.Width, .bottom = OtherLocation->PlacedFootprint.Footprint.Height, .back = OtherLocation->PlacedFootprint.Footprint.Depth }
1474 Возвращает { .left = 0, .top = 0, .front = 0, .right = AlignArbitrary<uint32>(FMath::Max<uint32>(1u, Desc.Width >> Indices.MipIndex), PixelInfo.BlockSizeX), .bottom = AlignArbitrary<uint32>(FMath::Max<uint32>(1u, Desc.Height >> Indices.MipIndex), PixelInfo.BlockSizeY), .back = AlignArbitrary<uint32>(Desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D ? FMath::Max<uint32>(1u, Desc.DepthOrArraySize >> Indices.MipIndex) : 1, PixelInfo.BlockSizeZ) }
```

<a id="sym-1269226"></a>

## GetBoxAdjustedForPixelFormat

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1482 · function

```
D3D12_BOX GetBoxAdjustedForPixelFormat(const D3D12_BOX & SourceBox,const FPixelFormatInfo & SourcePixelFormatInfo,const FPixelFormatInfo & DestPixelFormatInfo)
```

AST · строки 1482–1492

```
1484 Возвращает { .left = SourceBox.left * DestPixelFormatInfo.BlockSizeX / SourcePixelFormatInfo.BlockSizeX, .top = SourceBox.top * DestPixelFormatInfo.BlockSizeY / SourcePixelFormatInfo.BlockSizeY, .front = SourceBox.front, .right = SourceBox.right * DestPixelFormatInfo.BlockSizeX / SourcePixelFormatInfo.BlockSizeX, .bottom = SourceBox.bottom * DestPixelFormatInfo.BlockSizeY / SourcePixelFormatInfo.BlockSizeY, .back = SourceBox.back }
```

<a id="sym-1269227"></a>

## GetPlacedBufferRequiredSize

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1494 · function

```
uint64 GetPlacedBufferRequiredSize(FD3D12CommandContext & Context,const D3D12_SUBRESOURCE_FOOTPRINT & Footprint,const FPixelFormatInfo & Format,const FName & DebugName)
```

AST · строки 1494–1507

```
1496 Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(Context, (Footprint.Width % Format.BlockSizeX) == 0, TEXT("Width not aligned to block size for: '%s'"), *DebugName.ToString())
1497 Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(Context, (Footprint.Height % Format.BlockSizeY) == 0, TEXT("Height not aligned to block size for: '%s'"), *DebugName.ToString())
1499 Объявляет — const uint32 NumColumns = FMath::DivideAndRoundUp(Footprint.Width, static_cast<uint32>(Format.BlockSizeX));
1500 Объявляет — const uint32 NumRows = FMath::DivideAndRoundUp(Footprint.Height, static_cast<uint32>(Format.BlockSizeY));
1503 Объявляет — const uint32 SubresourceSizeAligned = Footprint.RowPitch * (NumRows - 1) * Footprint.Depth;
1504 Объявляет — const uint32 SubresourceSizeUnaligned = Format.BlockBytes * NumColumns * Footprint.Depth;
1506 Возвращает SubresourceSizeAligned + SubresourceSizeUnaligned
```

<a id="sym-1269228"></a>

## GetTextureCopyRegionString

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1509 · function

```
FString GetTextureCopyRegionString(const FSubresourceIndices & Indices,const D3D12_BOX & CopyBox,uint32 SubresourceWidth,uint32 SubresourceHeight,uint32 SubresourceDepth)
```

AST · строки 1509–1518

```
1511 Возвращает FString::Printf( TEXT("Subresource (Mip: %u, Slice: %u, Plane: %u) with dimensions [%u, %u, %u], copying from [%u, %u, %u] to [%u, %u, %u]"), Indices.MipIndex, Indices.SliceIndex, Indices.PlaneIndex, SubresourceWidth, SubresourceHeight, SubresourceDepth, CopyBox.left, CopyBox.top, CopyBox.front, CopyBox.right, CopyBox.bottom, CopyBox.back )
```

<a id="sym-1269229"></a>

## FD3D12CommandContext::CopyTextureRegionChecked

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1520 · function

```
FORCENOINLINE void FD3D12CommandContext::CopyTextureRegionChecked(const D3D12_TEXTURE_COPY_LOCATION * DestCopyLocation,int DestX,int DestY,int DestZ,EPixelFormat DestPixelFormat,const D3D12_TEXTURE_COPY_LOCATION * SourceCopyLocation,const D3D12_BOX * SourceBox,EPixelFormat SourcePixelFormat,const FName & DestName,const FName & SourceName)
```

AST · строки 1520–1606

```
1526 Ветка препроцессора — #if ENABLE_COPY_TEXTURE_REGION_CHECK
1527   Объявляет — const D3D12_RESOURCE_DESC DestDesc = DestCopyLocation->pResource->GetDesc();
1528   Объявляет — const D3D12_RESOURCE_DESC SourceDesc = SourceCopyLocation->pResource->GetDesc();
1530   Объявляет — const FPixelFormatInfo& DestPixelFormatInfo = GPixelFormats[DestPixelFormat];
1531   Объявляет — const FPixelFormatInfo& SourcePixelFormatInfo = GPixelFormats[SourcePixelFormat];
1533   Операция — #define LAZY_COPY_DECORATOR *GetTextureCopyRegionString(Indices, CopyBox, SubresourceWidth, SubresourceHeight, SubresourceDepth)
1535   Выбор ветви — switch (SourceCopyLocation->Type)
1538     Ветка D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
1540       Объявляет — const FSubresourceIndices Indices = GetSubresourceIndices(SourceDesc, SourceCopyLocation->SubresourceIndex);
1542       Объявляет — const D3D12_BOX CopyBox = SourceBox ? *SourceBox : GetSubresourceCopyBox(SourceDesc, DestCopyLocation, Indices, SourcePixelFormatInfo);
1544       Объявляет — const uint32 SubresourceWidth = AlignArbitrary<uint32>(FMath::Max<uint32>(1u, SourceDesc.Width >> Indices.MipIndex), SourcePixelFormatInfo.BlockSizeX);
1545       Объявляет — const uint32 SubresourceHeight = AlignArbitrary<uint32>(FMath::Max<uint32>(1u, SourceDesc.Height >> Indices.MipIndex), SourcePixelFormatInfo.BlockSizeY);
1546       Объявляет — const uint32 SubresourceDepth = AlignArbitrary<uint32>(SourceDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D ? FMath::Max<uint32>(1u, SourceDesc.DepthOrArraySize >> Indices.MipIndex) : 1, SourcePixelFormatInfo.BlockSizeZ);
1548       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, (CopyBox.left % SourcePixelFormatInfo.BlockSizeX) == 0 && (CopyBox.right % SourcePixelFormatInfo.BlockSizeX) == 0, TEXT("Width not aligned to block size for: '%s' -> '%s', %s"), *SourceName.ToString(), *DestName.ToString(), LAZY_COPY_DECORATOR)
1549       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, (CopyBox.top % SourcePixelFormatInfo.BlockSizeY) == 0 && (CopyBox.bottom % SourcePixelFormatInfo.BlockSizeY) == 0, TEXT("Height not aligned to block size for: '%s' -> '%s', %s"), *SourceName.ToString(), *DestName.ToString(), LAZY_COPY_DECORATOR)
1551       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, CopyBox.left <= CopyBox.right && CopyBox.right <= SubresourceWidth, TEXT("Source width out of bounds for: '%s' -> '%s', %s"), *SourceName.ToString(), *DestName.ToString(), LAZY_COPY_DECORATOR)
1552       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, CopyBox.top <= CopyBox.bottom && CopyBox.bottom <= SubresourceHeight, TEXT("Source height out of bounds for: '%s' -> '%s', %s"), *SourceName.ToString(), *DestName.ToString(), LAZY_COPY_DECORATOR)
1553       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, CopyBox.front <= CopyBox.back && CopyBox.back <= SubresourceDepth, TEXT("Source depth out of bounds for:  '%s' -> '%s', %s"), *SourceName.ToString(), *DestName.ToString(), LAZY_COPY_DECORATOR)
1554       Выходит из ближайшего цикла или switch — break;
1558     Ветка D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT
1560       Объявляет — const uint32 RequiredPlacedSize = GetPlacedBufferRequiredSize(*this, SourceCopyLocation->PlacedFootprint.Footprint, SourcePixelFormatInfo, SourceName);
1561       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, SourceCopyLocation->PlacedFootprint.Offset + RequiredPlacedSize <= SourceDesc.Width, TEXT("Source placed buffer width out of bounds for: '%s' -> '%s'"), *SourceName.ToString(), *DestName.ToString())
1562       Выходит из ближайшего цикла или switch — break;
1566   Выбор ветви — switch (DestCopyLocation->Type)
1569     Ветка D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
1571       Объявляет — const FSubresourceIndices Indices = GetSubresourceIndices(DestDesc, DestCopyLocation->SubresourceIndex);
1572       Объявляет — const D3D12_BOX CopyBox = SourceBox ? GetBoxAdjustedForPixelFormat(*SourceBox, SourcePixelFormatInfo, DestPixelFormatInfo) : GetSubresourceCopyBox(DestDesc, SourceCopyLocation, Indices, DestPixelFormatInfo);
1574       Объявляет — const uint32 SubresourceWidth = AlignArbitrary<uint32>(FMath::Max<uint32>(1u, DestDesc.Width >> Indices.MipIndex), DestPixelFormatInfo.BlockSizeX);
1575       Объявляет — const uint32 SubresourceHeight = AlignArbitrary<uint32>(FMath::Max<uint32>(1u, DestDesc.Height >> Indices.MipIndex), DestPixelFormatInfo.BlockSizeY);
1576       Объявляет — const uint32 SubresourceDepth = AlignArbitrary<uint32>(DestDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D ? FMath::Max<uint32>(1u, DestDesc.DepthOrArraySize >> Indices.MipIndex) : 1, DestPixelFormatInfo.BlockSizeZ);
1578       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestX % DestPixelFormatInfo.BlockSizeX == 0 && (CopyBox.right - CopyBox.left) % DestPixelFormatInfo.BlockSizeX == 0, TEXT("Width not aligned to block size for: '%s' <- '%s', %s"), *DestName.ToString(), *SourceName.ToString(), LAZY_COPY_DECORATOR)
1579       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestY % DestPixelFormatInfo.BlockSizeY == 0 && (CopyBox.bottom - CopyBox.top) % DestPixelFormatInfo.BlockSizeY == 0, TEXT("Height not aligned to block size for: '%s' <- '%s', %s"), *DestName.ToString(), *SourceName.ToString(), LAZY_COPY_DECORATOR)
1581       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestX + (CopyBox.right - CopyBox.left) <= SubresourceWidth, TEXT("Dest width out of bounds for: '%s' <- '%s', %s"), *DestName.ToString(), *SourceName.ToString(), LAZY_COPY_DECORATOR)
1582       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestY + (CopyBox.bottom - CopyBox.top) <= SubresourceHeight, TEXT("Dest height out of bounds for: '%s' <- '%s', %s"), *DestName.ToString(), *SourceName.ToString(), LAZY_COPY_DECORATOR)
1583       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestZ + (CopyBox.back - CopyBox.front) <= SubresourceDepth, TEXT("Dest depth out of bounds for: '%s' <- '%s', %s"), *DestName.ToString(), *SourceName.ToString(), LAZY_COPY_DECORATOR)
1584       Выходит из ближайшего цикла или switch — break;
1588     Ветка D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT
1590       Объявляет — const uint32 RequiredPlacedSize = GetPlacedBufferRequiredSize(*this, DestCopyLocation->PlacedFootprint.Footprint, DestPixelFormatInfo, DestName);
1591       Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestCopyLocation->PlacedFootprint.Offset + RequiredPlacedSize <= DestDesc.Width, TEXT("Dest placed buffer width out of bounds for: '%s' <- '%s'"), *DestName.ToString(), *SourceName.ToString())
1592       Выходит из ближайшего цикла или switch — break;
1596   Операция — #undef LAZY_COPY_DECORATOR
1600 Вызывает GraphicsCommandList()->CopyTextureRegion( DestCopyLocation, DestX, DestY, DestZ, SourceCopyLocation, SourceBox )
```

<a id="sym-1269230"></a>

## FD3D12Texture::~FD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1612 · function

```
FD3D12Texture::~FD3D12Texture()
```

AST · строки 1612–1619

```
1614 Если (IsHeadLink())
1617   Вызывает FD3D12TextureStats::D3D12TextureDeleted(*this)
```

<a id="sym-1269231"></a>

## FD3D12Texture::GetResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1622 · function

```
bool FD3D12Texture::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 1622–1634

```
1624 Записывает в OutResourceInfo значение FRHIResourceInfo{}
1625 Записывает в OutResourceInfo.Name значение GetName()
1626 Записывает в OutResourceInfo.Type значение GetType()
1627 Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение ResourceLocation.GetSize()
1628 Записывает в OutResourceInfo.IsTransient значение ResourceLocation.IsTransient()
1629 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1630   Записывает в OutResourceInfo.bResident значение GetResource() && GetResource()->IsResident()
1633 Возвращает true
```

<a id="sym-1269232"></a>

## FD3D12Texture::GetNativeResource

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1637 · function

```
void * FD3D12Texture::GetNativeResource() const
```

AST · строки 1637–1658

```
1639 Объявляет — void* NativeResource = nullptr;
1640 Объявляет — FD3D12Resource* Resource = GetResource();
1641 Если (Resource)
1643   Записывает в NativeResource значение Resource->GetResource()
1645 Если (!NativeResource)
1647   Объявляет — FD3D12Texture* Base = GetD3D12TextureFromRHITexture((FRHITexture*)this);
1648   Если (Base)
1650     Записывает в Resource значение Base->GetResource()
1651     Если (Resource)
1653       Записывает в NativeResource значение Resource->GetResource()
1657 Возвращает NativeResource
```

<a id="sym-1269233"></a>

## FD3D12Texture::GetDefaultBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1660 · function

```
FRHIDescriptorHandle FD3D12Texture::GetDefaultBindlessHandle() const
```

AST · строки 1660–1667

```
1662 Если (FD3D12ShaderResourceView* View = GetShaderResourceView())
1664   Возвращает View->GetBindlessHandle()
1666 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1269234"></a>

## FD3D12Texture::CreateViews

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1670 · function

```
void FD3D12Texture::CreateViews(FD3D12Texture * FirstLinkedObject)
```

AST · строки 1670–1918

```
1672 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::CreateViews)
1674 Объявляет — D3D12_RESOURCE_DESC ResourceDesc = ResourceLocation.GetResource()->GetDesc();
1675 Объявляет — const FRHITextureDesc Desc = GetDesc();
1677 Объявляет — const bool bSRGB = EnumHasAnyFlags(Desc.Flags, TexCreate_SRGB);
1678 Объявляет — const DXGI_FORMAT PlatformResourceFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat((DXGI_FORMAT)GPixelFormats[Desc.Format].PlatformFormat, Desc.Flags);
1679 Объявляет — const DXGI_FORMAT PlatformShaderResourceFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
1680 Объявляет — const DXGI_FORMAT PlatformRenderTargetFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
1681 Объявляет — const DXGI_FORMAT PlatformDepthStencilFormat = UE::DXGIUtilities::FindDepthStencilFormat(PlatformResourceFormat);
1683 Объявляет — const bool bTexture2D = Desc.IsTexture2D();
1684 Объявляет — const bool bTexture3D = Desc.IsTexture3D();
1685 Объявляет — const bool bCubeTexture = Desc.IsTextureCube();
1686 Объявляет — const bool bTextureArray = Desc.IsTextureArray();
1689 Объявляет — bool bCreateRTV = EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET);
1690 Объявляет — bool bCreateDSV = EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
1691 Объявляет — bool bCreateShaderResource = !EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE);
1693 Если (EnumHasAllFlags(Desc.Flags, TexCreate_CPUReadback))
1695   Вызывает check(!EnumHasAnyFlags(Desc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ShaderResource))
1696   Записывает в bCreateShaderResource значение false
1699 Если (EnumHasAnyFlags(Desc.Flags, TexCreate_DisableSRVCreation))
1701   Записывает в bCreateShaderResource значение false
1704 Если (Desc.Format == PF_NV12 || Desc.Format == PF_P010)
1707   Записывает в bCreateRTV значение false
1708   Записывает в bCreateShaderResource значение false
1711 Объявляет — const bool bIsMultisampled = ResourceDesc.SampleDesc.Count > 1;
1713 Объявляет — FD3D12Device* Device = GetParentDevice();
1715 Если (bCreateRTV)
1717   Если (bTexture3D)
1720     Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDesc;
1721     Вызывает FMemory::Memzero(&RTVDesc, sizeof(RTVDesc))
1722     Записывает в RTVDesc.Format значение PlatformRenderTargetFormat
1723     Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE3D
1724     Записывает в RTVDesc.Texture3D.MipSlice значение 0
1725     Записывает в RTVDesc.Texture3D.FirstWSlice значение 0
1726     Записывает в RTVDesc.Texture3D.WSize значение Desc.Depth
1728     Вызывает SetNumRTVs(1)
1729     Вызывает EmplaceRTV(RTVDesc, 0, FirstLinkedObject)
1731   Иначе
1733     Объявляет — const bool bCreateRTVsPerSlice = EnumHasAnyFlags(Desc.Flags, TexCreate_TargetArraySlicesIndependently) && (bTextureArray || bCubeTexture);
1734     Вызывает SetNumRTVs(bCreateRTVsPerSlice ? Desc.NumMips * ResourceDesc.DepthOrArraySize : Desc.NumMips)
1737     Объявляет — uint32 RTVIndex = 0;
1738     Цикл — for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; MipIndex++)
1740       Если (bCreateRTVsPerSlice)
1742         Вызывает SetCreatedRTVsPerSlice(true, ResourceDesc.DepthOrArraySize)
1744         Цикл — for (uint32 SliceIndex = 0; SliceIndex < ResourceDesc.DepthOrArraySize; SliceIndex++)
1746           Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDesc;
1747           Вызывает FMemory::Memzero(RTVDesc)
1749           Записывает в RTVDesc.Format значение PlatformRenderTargetFormat
1750           Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2DARRAY
1751           Записывает в RTVDesc.Texture2DArray.FirstArraySlice значение SliceIndex
1752           Записывает в RTVDesc.Texture2DArray.ArraySize значение 1
1753           Записывает в RTVDesc.Texture2DArray.MipSlice значение MipIndex
1754           Записывает в RTVDesc.Texture2DArray.PlaneSlice значение UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, RTVDesc.Format)
1756           Вызывает EmplaceRTV(RTVDesc, RTVIndex++, FirstLinkedObject)
1759       Иначе
1761         Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDesc;
1762         Вызывает FMemory::Memzero(RTVDesc)
1764         Записывает в RTVDesc.Format значение PlatformRenderTargetFormat
1766         Если (bTextureArray || bCubeTexture)
1768           Если (bIsMultisampled)
1770             Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2DMSARRAY
1771             Записывает в RTVDesc.Texture2DMSArray.FirstArraySlice значение 0
1772             Записывает в RTVDesc.Texture2DMSArray.ArraySize значение ResourceDesc.DepthOrArraySize
1774           Иначе
1776             Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2DARRAY
1777             Записывает в RTVDesc.Texture2DArray.FirstArraySlice значение 0
1778             Записывает в RTVDesc.Texture2DArray.ArraySize значение ResourceDesc.DepthOrArraySize
1779             Записывает в RTVDesc.Texture2DArray.MipSlice значение MipIndex
1780             Записывает в RTVDesc.Texture2DArray.PlaneSlice значение UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, RTVDesc.Format)
1783         Иначе
1785           Если (bIsMultisampled)
1787             Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2DMS
1790           Иначе
1792             Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2D
1793             Записывает в RTVDesc.Texture2D.MipSlice значение MipIndex
1794             Записывает в RTVDesc.Texture2D.PlaneSlice значение UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, RTVDesc.Format)
1798         Вызывает EmplaceRTV(RTVDesc, RTVIndex++, FirstLinkedObject)
1804 Если (bCreateDSV)
1806   Вызывает check(!bTexture3D)
1809   Объявляет — D3D12_DEPTH_STENCIL_VIEW_DESC DSVDesc = {};
1810   Записывает в DSVDesc.Format значение UE::DXGIUtilities::FindDepthStencilFormat(PlatformResourceFormat)
1811   Если (bTextureArray || bCubeTexture)
1813     Если (bIsMultisampled)
1815       Записывает в DSVDesc.ViewDimension значение D3D12_DSV_DIMENSION_TEXTURE2DMSARRAY
1816       Записывает в DSVDesc.Texture2DMSArray.FirstArraySlice значение 0
1817       Записывает в DSVDesc.Texture2DMSArray.ArraySize значение ResourceDesc.DepthOrArraySize
1819     Иначе
1821       Записывает в DSVDesc.ViewDimension значение D3D12_DSV_DIMENSION_TEXTURE2DARRAY
1822       Записывает в DSVDesc.Texture2DArray.FirstArraySlice значение 0
1823       Записывает в DSVDesc.Texture2DArray.ArraySize значение ResourceDesc.DepthOrArraySize
1824       Записывает в DSVDesc.Texture2DArray.MipSlice значение 0
1827   Иначе
1829     Если (bIsMultisampled)
1831       Записывает в DSVDesc.ViewDimension значение D3D12_DSV_DIMENSION_TEXTURE2DMS
1834     Иначе
1836       Записывает в DSVDesc.ViewDimension значение D3D12_DSV_DIMENSION_TEXTURE2D
1837       Записывает в DSVDesc.Texture2D.MipSlice значение 0
1841   Объявляет — const bool HasStencil = UE::DXGIUtilities::HasStencilBits(DSVDesc.Format);
1842   Цикл — for (uint32 AccessType = 0; AccessType < FExclusiveDepthStencil::MaxIndex; ++AccessType)
1845     Записывает в DSVDesc.Flags значение (AccessType & FExclusiveDepthStencil::DepthRead_StencilWrite) ? D3D12_DSV_FLAG_READ_ONLY_DEPTH : D3D12_DSV_FLAG_NONE
1846     Если (HasStencil)
1848       Обновляет DSVDesc.Flags операцией |= с (AccessType & FExclusiveDepthStencil::DepthWrite_StencilRead) ? D3D12_DSV_FLAG_READ_ONLY_STENCIL : D3D12_DSV_FLAG_NONE
1851     Вызывает EmplaceDSV(DSVDesc, AccessType, FirstLinkedObject)
1856 Если (bCreateShaderResource)
1858   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
1859   Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
1860   Записывает в SRVDesc.Format значение PlatformShaderResourceFormat
1862   Если (bCubeTexture && bTextureArray)
1864     Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURECUBEARRAY
1865     Записывает в SRVDesc.TextureCubeArray.MostDetailedMip значение 0
1866     Записывает в SRVDesc.TextureCubeArray.MipLevels значение Desc.NumMips
1867     Записывает в SRVDesc.TextureCubeArray.First2DArrayFace значение 0
1868     Записывает в SRVDesc.TextureCubeArray.NumCubes значение Desc.ArraySize
1870   Иначе
1870     Если (bCubeTexture)
1872       Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURECUBE
1873       Записывает в SRVDesc.TextureCube.MostDetailedMip значение 0
1874       Записывает в SRVDesc.TextureCube.MipLevels значение Desc.NumMips
1876     Иначе
1876       Если (bTextureArray)
1878         Если (bIsMultisampled)
1880           Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2DMSARRAY
1881           Записывает в SRVDesc.Texture2DMSArray.FirstArraySlice значение 0
1882           Записывает в SRVDesc.Texture2DMSArray.ArraySize значение ResourceDesc.DepthOrArraySize
1884         Иначе
1886           Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2DARRAY
1887           Записывает в SRVDesc.Texture2DArray.MostDetailedMip значение 0
1888           Записывает в SRVDesc.Texture2DArray.MipLevels значение Desc.NumMips
1889           Записывает в SRVDesc.Texture2DArray.FirstArraySlice значение 0
1890           Записывает в SRVDesc.Texture2DArray.ArraySize значение ResourceDesc.DepthOrArraySize
1891           Записывает в SRVDesc.Texture2DArray.PlaneSlice значение UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, SRVDesc.Format)
1894       Иначе
1894         Если (bTexture3D)
1896           Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE3D
1897           Записывает в SRVDesc.Texture3D.MipLevels значение Desc.NumMips
1898           Записывает в SRVDesc.Texture3D.MostDetailedMip значение 0
1900         Иначе
1902           Если (bIsMultisampled)
1904             Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2DMS
1907           Иначе
1909             Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2D
1910             Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
1911             Записывает в SRVDesc.Texture2D.MipLevels значение Desc.NumMips
1912             Записывает в SRVDesc.Texture2D.PlaneSlice значение UE::DXGIUtilities::GetPlaneSliceFromViewFormat(PlatformResourceFormat, SRVDesc.Format)
1916   Вызывает EmplaceSRV(SRVDesc, FirstLinkedObject)
```

<a id="sym-1269235"></a>

## FD3D12Texture::AliasResources

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1922 · function

```
void FD3D12Texture::AliasResources(FD3D12Texture * Texture)
```

AST · строки 1922–1941

```
1925 Вызывает FD3D12ResourceLocation::Alias(ResourceLocation, Texture->ResourceLocation)
1927 Записывает в ShaderResourceView значение Texture->ShaderResourceView
1929 Цикл — for (uint32 Index = 0; Index < FExclusiveDepthStencil::MaxIndex; Index++)
1931   Записывает в DepthStencilViews[Index] значение Texture->DepthStencilViews[Index]
1934 Записывает в bCreatedRTVsPerSlice значение Texture->bCreatedRTVsPerSlice
1935 Записывает в RTVArraySizePerMip значение Texture->RTVArraySizePerMip
1936 Вызывает RenderTargetViews.SetNum(Texture->RenderTargetViews.Num())
1937 Цикл — for (int32 Index = 0; Index < Texture->RenderTargetViews.Num(); Index++)
1939   Записывает в RenderTargetViews[Index] значение Texture->RenderTargetViews[Index]
```

<a id="sym-1269236"></a>

## FD3D12Texture::ReuseStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1944 · function

```
void FD3D12Texture::ReuseStagingBuffer(TUniquePtr<FD3D12LockedResource> && LockedResource,uint32 Subresource)
```

AST · строки 1944–1956

```
1947 Если (!LockedMap.Contains(Subresource))
1949   Вызывает LockedMap.Emplace(Subresource, MoveTemp(LockedResource))
1951 Иначе
1954   Объявляет — TUniquePtr<FD3D12LockedResource> DiscardLockedResource(MoveTemp(LockedResource));
```

<a id="sym-1269237"></a>

## FD3D12Texture::Lock

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 1958 · function

```
FRHILockTextureResult FD3D12Texture::Lock(FRHICommandListBase & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1958–2090

```
1960 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12LockTextureTime)
1962 Объявляет — const static FName RHITextureLockName("FRHITexture Lock");
1963 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(GetName(), RHITextureLockName, GetOwnerName())
1965 Объявляет — FD3D12Device* Device = GetParentDevice();
1966 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
1968 Объявляет — const FRHITextureDesc& Desc = GetDesc();
1969 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Desc, Arguments);
1972 Объявляет — const uint32 Subresource = CalcSubresource(Arguments.MipIndex, ArrayIndex, this->GetNumMips());
1974 Объявляет — const D3D12_RESOURCE_DESC& ResourceDesc = GetResource()->GetDesc();
1976 Объявляет — uint32 NumRows = 0;
1978 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedFootprint;
1979 Вызывает Device->GetDevice()->GetCopyableFootprints(&ResourceDesc, Subresource, 1, 0, &PlacedFootprint, &NumRows, nullptr, nullptr)
1981 Объявляет — FRHILockTextureResult Result;
1982 Записывает в Result.Stride значение PlacedFootprint.Footprint.RowPitch
1984 Объявляет — const uint64 SubresourceSize = PlacedFootprint.Footprint.RowPitch * NumRows * PlacedFootprint.Footprint.Depth;
1985 Записывает в Result.ByteCount значение SubresourceSize
1989 Если (Arguments.LockMode == RLM_WriteOnly && EnumHasAnyFlags(GetDesc().Flags, ETextureCreateFlags::Dynamic))
1991   Вызывает check(Arguments.LockMode == RLM_WriteOnly)
1992   Объявляет — TUniquePtr<FD3D12LockedResource>* ExistingLockedResource = LockedMap.Find(Subresource);
1993   Если (ExistingLockedResource)
1995     Записывает в Result.Data значение (*ExistingLockedResource)->ResourceLocation.GetMappedBaseAddress()
1996     Возвращает Result
2000 Вызывает check(LockedMap.Find(Subresource) == nullptr)
2001 Объявляет — TUniquePtr<FD3D12LockedResource> LockedResource = MakeUnique<FD3D12LockedResource>(Device);
2005 Записывает в PlacedFootprint.Offset значение 0
2008 Записывает в LockedResource->Footprint значение PlacedFootprint.Footprint
2010 Если (FD3D12DynamicRHI::GetD3DRHI()->HandleSpecialLock(Result, this, Arguments))
2013   Вызывает check(Result.Data != nullptr)
2015 Иначе
2015   Если (Arguments.LockMode == RLM_WriteOnly)
2020     Объявляет — const uint64 BufferSize = Align(SubresourceSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT);
2021     Объявляет — void* pData = Device->GetDefaultFastAllocator().Allocate(BufferSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, &LockedResource->ResourceLocation);
2022     Если (nullptr == pData)
2024       Вызывает check(false)
2025       Возвращает Result
2028     Записывает в Result.Data значение LockedResource->ResourceLocation.GetMappedBaseAddress()
2030   Иначе
2032     Записывает в LockedResource->bLockedForReadOnly значение true
2035     Вызывает ensure(GNumExplicitGPUsForRendering == 1)
2040     Объявляет — FD3D12Resource* StagingTexture = nullptr;
2042     Объявляет — const FRHIGPUMask Node = Device->GetGPUMask();
2043     Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, Node, Node, SubresourceSize, &StagingTexture, nullptr))
2045     Вызывает LockedResource->ResourceLocation.AsStandAlone(StagingTexture, SubresourceSize)
2047     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(StagingTexture->GetResource(), PlacedFootprint);
2048     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(GetResource()->GetResource(), Subresource);
2050     Если (RHICmdList.NeedsExtraTransitions())
2052       Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(this, ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState, Arguments.MipIndex, 0, 0))
2055     Вызывает RHICmdList.EnqueueLambda([this, StagingTexture, DestCopyLocation, SourceCopyLocation](FRHICommandListBase& ExecutingCmdList) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, 0); Context.FlushResourceBarriers(); Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, GetFormat(), &SourceCopyLocation, nullptr, GetFormat(), StagingTexture->GetName(), // DestName GetName() // SourceName ); Context.UpdateResidency(StagingTexture); Context.UpdateResidency(GetResource()); })
2075     Если (RHICmdList.NeedsExtraTransitions())
2077       Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(this, ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState, Arguments.MipIndex, 0 , 0))
2081     Вызывает RHICmdList.GetAsImmediate().SubmitAndBlockUntilGPUIdle()
2083     Записывает в Result.Data значение LockedResource->ResourceLocation.GetMappedBaseAddress()
2086 Вызывает LockedMap.Emplace(Subresource, MoveTemp(LockedResource))
2088 Вызывает check(Result.Data != nullptr)
2089 Возвращает Result
```

<a id="sym-1269238"></a>

## FD3D12Texture::Lock::__anon60160ff20902

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2056 · function

```
FD3D12Texture::Lock::__anon60160ff20902(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 2056–2073

```
2055 Захват лямбды — [this, StagingTexture, DestCopyLocation, SourceCopyLocation]
2057 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, 0);
2059 Вызывает Context.FlushResourceBarriers()
2060 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, GetFormat(), &SourceCopyLocation, nullptr, GetFormat(), StagingTexture->GetName(), // DestName GetName() // SourceName )
2071 Вызывает Context.UpdateResidency(StagingTexture)
2072 Вызывает Context.UpdateResidency(GetResource())
```

<a id="sym-1269239"></a>

## FD3D12Texture::UpdateTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2092 · function

```
void FD3D12Texture::UpdateTexture(FD3D12CommandContext & Context,uint32 MipIndex,uint32 DestX,uint32 DestY,uint32 DestZ,const D3D12_TEXTURE_COPY_LOCATION & SourceCopyLocation,FD3D12Resource * SourceResource)
```

AST · строки 2092–2123

```
2094 Вызывает LLM_SCOPE_BYNAME(TEXT("D3D12CopyTextureRegion"))
2096 Объявляет — FScopedResourceBarrier ScopeResourceBarrierDest( Context, GetResource(), ED3D12Access::CopyDest, MipIndex);
2103 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(GetResource()->GetResource(), MipIndex);
2105 Вызывает Context.FlushResourceBarriers()
2106 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, DestX, DestY, DestZ, GetFormat(), &SourceCopyLocation, nullptr, GetFormat(), GetName(), // DestName SourceResource->GetName() // SourceName )
2117 Вызывает Context.UpdateResidency(GetResource())
2118 Вызывает Context.UpdateResidency(SourceResource)
2120 Вызывает Context.ConditionalSplitCommandList()
2122 Вызывает DEBUG_EXECUTE_COMMAND_CONTEXT(Context)
```

<a id="sym-1269240"></a>

## FD3D12Texture::CopyTextureRegion

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2125 · function

```
void FD3D12Texture::CopyTextureRegion(FD3D12CommandContext & Context,uint32 DestX,uint32 DestY,uint32 DestZ,FD3D12Texture * SourceTexture,const D3D12_BOX & SourceBox)
```

AST · строки 2125–2156

```
2127 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(GetResource()->GetResource(), 0);
2128 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(SourceTexture->GetResource()->GetResource(), 0);
2130 Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrierDst( Context, GetResource(), ED3D12Access::CopyDest, DestCopyLocation.SubresourceIndex);
2136 Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrierSrc( Context, SourceTexture->GetResource(), ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex);
2142 Вызывает Context.FlushResourceBarriers()
2143 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, DestX, DestY, DestZ, GetFormat(), &SourceCopyLocation, &SourceBox, SourceTexture->GetFormat(), GetName(), // DestName SourceTexture->GetName() // SourceName )
2154 Вызывает Context.UpdateResidency(SourceTexture->GetResource())
2155 Вызывает Context.UpdateResidency(GetResource())
```

<a id="sym-1269241"></a>

## FD3D12Texture::UploadInitialData

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2158 · function

```
void FD3D12Texture::UploadInitialData(FRHICommandListBase & RHICmdList,FD3D12ResourceLocation && SourceLocation,ED3D12Access InDestinationD3D12Access)
```

AST с фрагментами · строки 2158–2231

```
2163 Вызывает RHICmdList.EnqueueLambda([Texture = this, SourceLocation = MoveTemp(SourceLocation), InDestinationD3D12Access](FRHICommandListBase& ExecutingCmdList) { const uint32 NumSubresources = CalculateSubresourceCount(Texture->GetDesc()); size_t MemSize = NumSubresources * (sizeof(D3D12_PLACED_SUBRESOURCE_FOOTPRINT) + sizeof(UINT) + sizeof(UINT64)); const bool bAllocateOnStack = (MemSize < 4096); void* Mem = bAllocateOnStack ? FMemory_Alloca(MemSize) : FMemory::Malloc(MemSize); ON_SCOPE_EXIT { if (!bAllocateOnStack) { FMemory::Free(Mem); } }; D3D12_PLACED_SUBRESOURCE_FOOTPRINT * Footprints = (D3D12_PLACED_SUBRESOURCE_FOOTPRINT*)Mem; check(Footprints); UINT * Rows = (UINT*)(Footprints + NumSubresources); UINT64 * RowSizeInBytes = (UINT64*)(Rows + NumSubresources); uint64 Size = 0; const D3D12_RESOURCE_DESC & Desc = Texture->GetResource()->GetDesc(); Texture->GetParentDevice()->GetDevice()->GetCopyableFootprints(&Desc, 0, NumSubresources, SourceLocation.GetOffsetFromBaseOfResource(), Footprints, Rows, RowSizeInBytes, &Size); D3D12_TEXTURE_COPY_LOCATION Src; Src.pResource = SourceLocation.GetResource()->GetResource(); Src.Type = D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT; // Initialize all the textures in the chain for (FD3D12Texture& CurrentTexture : *Texture) { FD3D12Device* Device = CurrentTexture.GetParentDevice(); FD3D12Resource* Resource = CurrentTexture.GetResource(); FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Device->GetGPUIndex()); // resource should be in copy dest already, because it's created like that, so no transition required here D3D12_TEXTURE_COPY_LOCATION Dst; Dst.pResource = Resource->GetResource(); Dst.Type = D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX; for (uint32 Subresource = 0; Subresource < NumSubresources; Subresource++) { // Src in this case is an anonymous resource location, named UploadLocation in the calling code, so use that name here. const static FName UploadLocationName("UploadLocation"); Dst.SubresourceIndex = Subresource; Src.PlacedFootprint = Footprints[Subresource]; Context.CopyTextureRegionChecked(&Dst, 0, 0, 0, Texture->GetFormat(), &Src, nullptr, Texture->GetFormat(), Texture->GetName(), UploadLocationName); } Context.UpdateResidency(SourceLocation.GetResource()); Context.UpdateResidency(Resource); // Update the resource state after the copy has been done (will take care of updating the residency as well) Context.AddBarrier( Resource, ED3D12Access::CopyDest, InDestinationD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); Context.ConditionalSplitCommandList(); // Texture is now written and ready, so unlock the block (locked after creation and can be defragmented if needed) CurrentTexture.ResourceLocation.UnlockPoolData(); // If the resource is untracked, the destination state must match the default state of the resource. check(Resource->RequiresResourceStateTracking() || (Resource->GetDefaultAccess() == InDestinationD3D12Access)); } })
```

<a id="sym-1269242"></a>

## FD3D12Texture::UploadInitialData::__anon60160ff20a02

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2164 · function

```
FD3D12Texture::UploadInitialData::__anon60160ff20a02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST с фрагментами · строки 2164–2230

```
2163 Захват лямбды — [Texture = this, SourceLocation = MoveTemp(SourceLocation), InDestinationD3D12Access]
2165 Объявляет — const uint32 NumSubresources = CalculateSubresourceCount(Texture->GetDesc());
2167 Объявляет — size_t MemSize = NumSubresources * (sizeof(D3D12_PLACED_SUBRESOURCE_FOOTPRINT) + sizeof(UINT) + sizeof(UINT64));
2168 Объявляет — const bool bAllocateOnStack = (MemSize < 4096);
2169 Объявляет — void* Mem = bAllocateOnStack ? FMemory_Alloca(MemSize) : FMemory::Malloc(MemSize);
2170 Операция — ON_SCOPE_EXIT { if (!bAllocateOnStack) { FMemory::Free(Mem); } }
2178 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT * Footprints = (D3D12_PLACED_SUBRESOURCE_FOOTPRINT*)Mem;
2179 Вызывает check(Footprints)
2180 Объявляет — UINT * Rows = (UINT*)(Footprints + NumSubresources);
2181 Объявляет — UINT64 * RowSizeInBytes = (UINT64*)(Rows + NumSubresources);
2183 Объявляет — uint64 Size = 0;
2184 Объявляет — const D3D12_RESOURCE_DESC & Desc = Texture->GetResource()->GetDesc();
2185 Вызывает Texture->GetParentDevice()->GetDevice()->GetCopyableFootprints(&Desc, 0, NumSubresources, SourceLocation.GetOffsetFromBaseOfResource(), Footprints, Rows, RowSizeInBytes, &Size)
2187 Объявляет — D3D12_TEXTURE_COPY_LOCATION Src;
2188 Записывает в Src.pResource значение SourceLocation.GetResource()->GetResource()
2189 Записывает в Src.Type значение D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT
2192 Перебор — for (FD3D12Texture& CurrentTexture : *Texture)
2194   Объявляет — FD3D12Device* Device = CurrentTexture.GetParentDevice();
2195   Объявляет — FD3D12Resource* Resource = CurrentTexture.GetResource();
2196   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Device->GetGPUIndex());
2200   Объявляет — D3D12_TEXTURE_COPY_LOCATION Dst;
2201   Записывает в Dst.pResource значение Resource->GetResource()
2202   Записывает в Dst.Type значение D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
2204   Цикл — for (uint32 Subresource = 0; Subresource < NumSubresources; Subresource++)
2207     Объявляет — const static FName UploadLocationName("UploadLocation");
2208     Записывает в Dst.SubresourceIndex значение Subresource
2209     Записывает в Src.PlacedFootprint значение Footprints[Subresource]
2210     Вызывает Context.CopyTextureRegionChecked(&Dst, 0, 0, 0, Texture->GetFormat(), &Src, nullptr, Texture->GetFormat(), Texture->GetName(), UploadLocationName)
2213   Вызывает Context.UpdateResidency(SourceLocation.GetResource())
2214   Вызывает Context.UpdateResidency(Resource)
2217   Вызывает Context.AddBarrier( Resource, ED3D12Access::CopyDest, InDestinationD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
2222   Вызывает Context.ConditionalSplitCommandList()
2225   Вызывает CurrentTexture.ResourceLocation.UnlockPoolData()
2228   Вызывает check(Resource->RequiresResourceStateTracking() || (Resource->GetDefaultAccess() == InDestinationD3D12Access))
```

<a id="sym-1269243"></a>

## FD3D12Texture::Unlock

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2233 · function

```
void FD3D12Texture::Unlock(FRHICommandListBase & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 2233–2298

```
2235 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12UnlockTextureTime)
2236 Вызывает check(IsHeadLink())
2238 Объявляет — const FRHITextureDesc& Desc = GetDesc();
2239 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Desc, Arguments);
2242 Объявляет — const uint32 Subresource = CalcSubresource(Arguments.MipIndex, ArrayIndex, Desc.NumMips);
2244 Объявляет — TUniquePtr<FD3D12LockedResource> LockedResource = LockedMap.FindAndRemoveChecked(Subresource);
2245 Вызывает check(LockedResource)
2247 Если (FD3D12DynamicRHI::GetD3DRHI()->HandleSpecialUnlock(RHICmdList, this, Arguments))
2251 Иначе
2251   Если (!LockedResource->bLockedForReadOnly)
2254     Если (RHICmdList.NeedsExtraTransitions())
2256       Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(this, ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState, Arguments.MipIndex, ArrayIndex, 0))
2259     Вызывает RHICmdList.EnqueueLambda([ RootTexture = this, Subresource, ArrayIndex, LockedResource = MoveTemp(LockedResource) ](FRHICommandListBase& ExecutingCmdList) mutable // Mutable required to allow DeferredDelete to move the captured LockedResource variable again { D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedFootprint { .Offset = LockedResource->ResourceLocation.GetOffsetFromBaseOfResource(), .Footprint = LockedResource->Footprint }; CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(LockedResource->ResourceLocation.GetResource()->GetResource(), PlacedFootprint); // Copy the mip-map data from the real resource into the staging resource for (FD3D12Texture& Texture : *RootTexture) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Texture.GetParentDevice()->GetGPUIndex()); Texture.UpdateTexture(Context, Subresource, 0, 0, 0, SourceCopyLocation, LockedResource->ResourceLocation.GetResource()); } // For Dynamic textures, the staging resource location is recycled back to the texture via the deferred deletion queue, // saving the cost of reallocating it, or allowing it to be reused again more quickly in the context of high resolution tiled // rendering (whenever commands get flushed, rather than at the end of the frame when pool elements are recycled). if (EnumHasAnyFlags(RootTexture->GetDesc().Flags, ETextureCreateFlags::Dynamic) && (LockedResource->ResourceLocation.GetType() == FD3D12ResourceLocation::ResourceLocationType::eStandAlone || LockedResource->ResourceLocation.GetAllocatorType() == FD3D12ResourceLocation::EAllocatorType::AT_Pool)) { FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(RootTexture, MoveTemp(LockedResource), Subresource); } })
2292     Если (RHICmdList.NeedsExtraTransitions())
2294       Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(this, ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState, Arguments.MipIndex, ArrayIndex, 0))
```

<a id="sym-1269244"></a>

## FD3D12Texture::Unlock::__anon60160ff20b02

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2265 · function

```
FD3D12Texture::Unlock::__anon60160ff20b02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 2265–2290

```
2259 Захват лямбды — [ RootTexture = this, Subresource, ArrayIndex, LockedResource = MoveTemp(LockedResource) ]
2266 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedFootprint { .Offset = LockedResource->ResourceLocation.GetOffsetFromBaseOfResource(), .Footprint = LockedResource->Footprint };
2272 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(LockedResource->ResourceLocation.GetResource()->GetResource(), PlacedFootprint);
2275 Перебор — for (FD3D12Texture& Texture : *RootTexture)
2277   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Texture.GetParentDevice()->GetGPUIndex());
2278   Вызывает Texture.UpdateTexture(Context, Subresource, 0, 0, 0, SourceCopyLocation, LockedResource->ResourceLocation.GetResource())
2284 Если (EnumHasAnyFlags(RootTexture->GetDesc().Flags, ETextureCreateFlags::Dynamic) && (LockedResource->ResourceLocation.GetType() == FD3D12ResourceLocation::ResourceLocationType::eStandAlone || LockedResource->ResourceLocation.GetAllocatorType() == FD3D12ResourceLocation::EAllocatorType::AT_Pool))
2288   Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(RootTexture, MoveTemp(LockedResource), Subresource)
```

<a id="sym-1269245"></a>

## FD3D12Texture::UpdateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2300 · function

```
void FD3D12Texture::UpdateTexture2D(FRHICommandListBase & RHICmdList,uint32 MipIndex,const FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST с фрагментами · строки 2300–2399

```
2302 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[GetFormat()];
2304 Вызывает check(UpdateRegion.Width % FormatInfo.BlockSizeX == 0)
2305 Вызывает check(UpdateRegion.Height % FormatInfo.BlockSizeY == 0)
2306 Вызывает check(UpdateRegion.DestX % FormatInfo.BlockSizeX == 0)
2307 Вызывает check(UpdateRegion.DestY % FormatInfo.BlockSizeY == 0)
2308 Вызывает check(UpdateRegion.SrcX % FormatInfo.BlockSizeX == 0)
2309 Вызывает check(UpdateRegion.SrcY % FormatInfo.BlockSizeY == 0)
2311 Объявляет — const uint32 SrcXInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcX, FormatInfo.BlockSizeX);
2312 Объявляет — const uint32 SrcYInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcY, FormatInfo.BlockSizeY);
2313 Объявляет — const uint32 WidthInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
2314 Объявляет — const uint32 HeightInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
2317 Объявляет — size_t StagingPitch = Align(static_cast<size_t>(WidthInBlocks) * FormatInfo.BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
2318 Объявляет — const size_t StagingBufferSize = Align(StagingPitch * HeightInBlocks, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT);
2320 Объявляет — FD3D12Device* Device = GetParentDevice();
2321 Объявляет — FD3D12ResourceLocation UploadHeapResourceLocation(Device);
2322 Объявляет — void* StagingMemory;
2326 Объявляет — uint32 MipBlockWidth = UE::RHITextureUtils::CalculateMipBlockCount(GetDesc().Extent.X, MipIndex, FormatInfo.BlockSizeX);
2327 Объявляет — uint32 MipBlockHeight = UE::RHITextureUtils::CalculateMipBlockCount(GetDesc().Extent.Y, MipIndex, FormatInfo.BlockSizeY);
2328 Объявляет — bool bLockFullTexture = RHICmdList.IsImmediate() && UpdateRegion.DestX == 0 && UpdateRegion.DestY == 0 && MipBlockWidth == WidthInBlocks && MipBlockHeight == HeightInBlocks;
2329 Объявляет — FRHILockTextureArgs LockArgs = FRHILockTextureArgs::Lock2D(this, MipIndex, RLM_WriteOnly, false, false);
2331 Если (bLockFullTexture)
2333   Объявляет — FRHILockTextureResult LockResult = Lock(RHICmdList, LockArgs);
2334   Записывает в StagingMemory значение LockResult.Data
2335   Записывает в StagingPitch значение LockResult.Stride
2337 Иначе
2339   Записывает в StagingMemory значение Device->GetDefaultFastAllocator().Allocate(StagingBufferSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, &UploadHeapResourceLocation)
2341 Вызывает check(StagingMemory)
2343 Объявляет — const uint8* CopySrc = SourceData + FormatInfo.BlockBytes * SrcXInBlocks + SourcePitch * SrcYInBlocks;
2344 Объявляет — uint8* CopyDst = (uint8*)StagingMemory;
2345 Цикл — for (uint32 BlockRow = 0; BlockRow < HeightInBlocks; BlockRow++)
2347   Вызывает FMemory::Memcpy(CopyDst, CopySrc, WidthInBlocks * FormatInfo.BlockBytes)
2348   Обновляет CopySrc операцией += с SourcePitch
2349   Обновляет CopyDst операцией += с StagingPitch
2352 Если (bLockFullTexture)
2354   Вызывает Unlock(RHICmdList, LockArgs)
2355   Завершает вызов без значения
2358 Вызывает check(StagingPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT == 0)
2360 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedTexture2D { .Offset = UploadHeapResourceLocation.GetOffsetFromBaseOfResource(), .Footprint { .Format = (DXGI_FORMAT)FormatInfo.PlatformFormat, .Width = UpdateRegion.Width, .Height = UpdateRegion.Height, .Depth = 1, .RowPitch = (uint32)StagingPitch } };
2373 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(UploadHeapResourceLocation.GetResource()->GetResource(), PlacedTexture2D);
2375 Если (RHICmdList.NeedsExtraTransitions())
2377   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(this, ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState, MipIndex, 0, 0), ERHITransitionCreateFlags::AllowDuringRenderPass)
2380 Вызывает RHICmdList.EnqueueLambda([ RootTexture = this, SourceCopyLocation, UploadHeapResourceLocation = MoveTemp(UploadHeapResourceLocation), MipIndex, UpdateRegion ](FRHICommandListBase& ExecutingCmdList) { for (FD3D12Texture& Texture : *RootTexture) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Texture.GetParentDevice()->GetGPUIndex()); Texture.UpdateTexture(Context, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, 0, SourceCopyLocation, UploadHeapResourceLocation.GetResource()); } })
2395 Если (RHICmdList.NeedsExtraTransitions())
2397   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(this, ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState, MipIndex, 0, 0), ERHITransitionCreateFlags::AllowDuringRenderPass)
```

<a id="sym-1269246"></a>

## FD3D12Texture::UpdateTexture2D::__anon60160ff20c02

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2387 · function

```
FD3D12Texture::UpdateTexture2D::__anon60160ff20c02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 2387–2393

```
2380 Захват лямбды — [ RootTexture = this, SourceCopyLocation, UploadHeapResourceLocation = MoveTemp(UploadHeapResourceLocation), MipIndex, UpdateRegion ]
2388 Перебор — for (FD3D12Texture& Texture : *RootTexture)
2390   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Texture.GetParentDevice()->GetGPUIndex());
2391   Вызывает Texture.UpdateTexture(Context, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, 0, SourceCopyLocation, UploadHeapResourceLocation.GetResource())
```

<a id="sym-1269247"></a>

## GetReadBackHeapDescImpl

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2401 · function

```
void GetReadBackHeapDescImpl(D3D12_PLACED_SUBRESOURCE_FOOTPRINT & OutFootprint,ID3D12Device * InDevice,D3D12_RESOURCE_DESC const & InResourceDesc,uint32 InSubresource)
```

AST · строки 2401–2412

```
2403 Объявляет — uint64 Offset = 0;
2404 Если (InSubresource > 0)
2406   Вызывает InDevice->GetCopyableFootprints(&InResourceDesc, 0, InSubresource, 0, nullptr, nullptr, nullptr, &Offset)
2407   Записывает в Offset значение Align(Offset, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT)
2409 Вызывает InDevice->GetCopyableFootprints(&InResourceDesc, InSubresource, 1, Offset, &OutFootprint, nullptr, nullptr, nullptr)
2411 Вызывает check(OutFootprint.Footprint.Width > 0 && OutFootprint.Footprint.Height > 0)
```

<a id="sym-1269248"></a>

## FD3D12Texture::GetReadBackHeapDesc

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2414 · function

```
void FD3D12Texture::GetReadBackHeapDesc(D3D12_PLACED_SUBRESOURCE_FOOTPRINT & OutFootprint,uint32 InSubresource) const
```

AST · строки 2414–2442

```
2416 Вызывает check(EnumHasAnyFlags(GetFlags(), TexCreate_CPUReadback))
2418 Если (InSubresource == 0 && FirstSubresourceFootprint)
2420   Записывает в OutFootprint значение *FirstSubresourceFootprint
2421   Завершает вызов без значения
2424 Объявляет — FIntVector TextureSize = GetSizeXYZ();
2426 Объявляет — D3D12_RESOURCE_DESC Desc = {};
2427 Записывает в Desc.Dimension значение D3D12_RESOURCE_DIMENSION_TEXTURE2D
2428 Записывает в Desc.Width значение TextureSize.X
2429 Записывает в Desc.Height значение TextureSize.Y
2430 Записывает в Desc.DepthOrArraySize значение TextureSize.Z
2431 Записывает в Desc.MipLevels значение GetNumMips()
2432 Записывает в Desc.Format значение (DXGI_FORMAT) GPixelFormats[GetFormat()].PlatformFormat
2433 Записывает в Desc.SampleDesc.Count значение GetNumSamples()
2435 Вызывает GetReadBackHeapDescImpl(OutFootprint, GetParentDevice()->GetDevice(), Desc, InSubresource)
2437 Если (InSubresource == 0)
2439   Записывает в FirstSubresourceFootprint значение MakeUnique<D3D12_PLACED_SUBRESOURCE_FOOTPRINT>()
2440   Записывает в *FirstSubresourceFootprint значение OutFootprint
```

<a id="sym-1269249"></a>

## FD3D12DynamicRHI::RHILockTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2444 · function

```
FRHILockTextureResult FD3D12DynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 2444–2448

```
2446 Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(Arguments.Texture);
2447 Возвращает Texture->Lock(RHICmdList, Arguments)
```

<a id="sym-1269250"></a>

## FD3D12DynamicRHI::RHIUnlockTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2450 · function

```
void FD3D12DynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 2450–2454

```
2452 Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(Arguments.Texture);
2453 Вызывает Texture->Unlock(RHICmdList, Arguments)
```

<a id="sym-1269251"></a>

## FD3D12DynamicRHI::RHIUpdateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2456 · function

```
void FD3D12DynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 2456–2461

```
2458 Вызывает check(TextureRHI)
2459 Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(TextureRHI);
2460 Вызывает Texture->UpdateTexture2D(RHICmdList, MipIndex, UpdateRegion, SourcePitch, SourceData)
```

<a id="sym-1269252"></a>

## FD3D12DynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2463 · function

```
FUpdateTexture3DData FD3D12DynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

Возвращает результат BeginUpdateTexture3D_Internal с аргументами Texture, MipIndex, UpdateRegion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2463–2466

```
2465 Возвращает BeginUpdateTexture3D_Internal(Texture, MipIndex, UpdateRegion)
```

<a id="sym-1269253"></a>

## FD3D12DynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2468 · function

```
void FD3D12DynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

Передаёт управление EndUpdateTexture3D_Internal с аргументами RHICmdList, UpdateData. Сам вызов записан как отдельная инструкция.

AST · строки 2468–2471

```
2470 Вызывает EndUpdateTexture3D_Internal(RHICmdList, UpdateData)
```

<a id="sym-1269254"></a>

## FD3D12RHICmdEndMultiUpdateTexture3DString::TStr

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2475 · function

```
const TCHAR * FD3D12RHICmdEndMultiUpdateTexture3DString::TStr()
```

Возвращает результат TEXT с аргументами "FD3D12RHICmdEndMultiUpdateTexture3D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2475–2475

```
2475 Возвращает TEXT("FD3D12RHICmdEndMultiUpdateTexture3D")
```

<a id="sym-1269255"></a>

## FD3D12RHICmdEndMultiUpdateTexture3D::FD3D12RHICmdEndMultiUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2480 · function

```
FD3D12RHICmdEndMultiUpdateTexture3D::FD3D12RHICmdEndMultiUpdateTexture3D(TArray<FUpdateTexture3DData> & UpdateDataArray)
```

AST · строки 2480–2511

```
2480 Инициализирует — : MipIdx(UpdateDataArray[0].MipIndex), DstTexture(UpdateDataArray[0].Texture)
2484 Объявляет — const int32 NumUpdates = UpdateDataArray.Num();
2485 Вызывает UpdateInfos.Empty(NumUpdates)
2486 Вызывает UpdateInfos.AddZeroed(NumUpdates)
2488 Цикл — for (int32 Idx = 0; Idx < UpdateInfos.Num(); ++Idx)
2490   Объявляет — FUpdateInfo& UpdateInfo = UpdateInfos[Idx];
2491   Объявляет — FUpdateTexture3DData& UpdateData = UpdateDataArray[Idx];
2493   Записывает в UpdateInfo.DstStartX значение UpdateData.UpdateRegion.DestX
2494   Записывает в UpdateInfo.DstStartY значение UpdateData.UpdateRegion.DestY
2495   Записывает в UpdateInfo.DstStartZ значение UpdateData.UpdateRegion.DestZ
2497   Объявляет — D3D12_SUBRESOURCE_FOOTPRINT& SubresourceFootprint = UpdateInfo.PlacedSubresourceFootprint.Footprint;
2498   Записывает в SubresourceFootprint.Depth значение UpdateData.UpdateRegion.Depth
2499   Записывает в SubresourceFootprint.Height значение UpdateData.UpdateRegion.Height
2500   Записывает в SubresourceFootprint.Width значение UpdateData.UpdateRegion.Width
2501   Записывает в SubresourceFootprint.Format значение static_cast<DXGI_FORMAT>(GPixelFormats[DstTexture->GetFormat()].PlatformFormat)
2502   Записывает в SubresourceFootprint.RowPitch значение UpdateData.RowPitch
2503   Вызывает check(SubresourceFootprint.RowPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT == 0)
2505   Объявляет — FD3D12UpdateTexture3DData* UpdateDataD3D12 = reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateData.PlatformData[0]);
2508   Записывает в UpdateInfo.SrcResourceLocation значение UpdateDataD3D12->UploadHeapResourceLocation
2509   Записывает в UpdateInfo.PlacedSubresourceFootprint.Offset значение UpdateInfo.SrcResourceLocation->GetOffsetFromBaseOfResource()
```

<a id="sym-1269256"></a>

## FD3D12RHICmdEndMultiUpdateTexture3D::~FD3D12RHICmdEndMultiUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2513 · function

```
FD3D12RHICmdEndMultiUpdateTexture3D::~FD3D12RHICmdEndMultiUpdateTexture3D()
```

AST · строки 2513–2524

```
2515 Цикл — for (int32 Idx = 0; Idx < UpdateInfos.Num(); ++Idx)
2517   Объявляет — const FUpdateInfo& UpdateInfo = UpdateInfos[Idx];
2518   Если (UpdateInfo.SrcResourceLocation)
2520     Операция — delete UpdateInfo.SrcResourceLocation
2523 Вызывает UpdateInfos.Empty()
```

<a id="sym-1269257"></a>

## FD3D12RHICmdEndMultiUpdateTexture3D::Execute

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2526 · function

```
void FD3D12RHICmdEndMultiUpdateTexture3D::Execute(FRHICommandListBase & ExecutingCmdList)
```

AST · строки 2526–2573

```
2528 Объявляет — FD3D12Texture* NativeTexture = FD3D12DynamicRHI::ResourceCast(DstTexture.GetReference());
2530 Перебор — for (FD3D12Texture& TextureLink : *NativeTexture)
2532   Объявляет — FD3D12Device* Device = TextureLink.GetParentDevice();
2533   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Device->GetGPUIndex());
2535   Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(TextureLink.GetResource()->GetResource(), MipIdx);
2537   Объявляет — FScopedResourceBarrier ScopeResourceBarrierDest( Context, TextureLink.GetResource(), ED3D12Access::CopyDest, DestCopyLocation.SubresourceIndex);
2543   Вызывает Context.FlushResourceBarriers()
2545   Цикл — for (int32 Idx = 0; Idx < UpdateInfos.Num(); ++Idx)
2547     Объявляет — const FUpdateInfo& UpdateInfo = UpdateInfos[Idx];
2548     Объявляет — FD3D12Resource* UploadBuffer = UpdateInfo.SrcResourceLocation->GetResource();
2549     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(UploadBuffer->GetResource(), UpdateInfo.PlacedSubresourceFootprint);
2551     Вызывает RHI_BREADCRUMB_EVENT(Context, "EndMultiUpdateTexture3D")
2553     Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, UpdateInfo.DstStartX, UpdateInfo.DstStartY, UpdateInfo.DstStartZ, TextureLink.GetFormat(), &SourceCopyLocation, nullptr, TextureLink.GetFormat(), TextureLink.GetName(), // DestName UploadBuffer->GetName() // SourceName )
2566     Вызывает Context.UpdateResidency(TextureLink.GetResource())
2567     Вызывает Context.UpdateResidency(UploadBuffer)
2568     Вызывает DEBUG_EXECUTE_COMMAND_CONTEXT(Context)
2571   Вызывает Context.ConditionalSplitCommandList()
```

<a id="sym-1269258"></a>

## FD3D12DynamicRHI::RHIEndMultiUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2591 · function

```
void FD3D12DynamicRHI::RHIEndMultiUpdateTexture3D(FRHICommandListBase & RHICmdList,TArray<FUpdateTexture3DData> & UpdateDataArray)
```

AST · строки 2591–2635

```
2593 Вызывает check(IsInParallelRenderingThread())
2594 Вызывает check(UpdateDataArray.Num() > 0)
2595 Вызывает check(GFrameNumberRenderThread == UpdateDataArray[0].FrameNumber)
2596 Ветка препроцессора — #if DO_CHECK
2597   Перебор — for (FUpdateTexture3DData& UpdateData : UpdateDataArray)
2599     Вызывает check(UpdateData.FrameNumber == UpdateDataArray[0].FrameNumber)
2600     Вызывает check(UpdateData.MipIndex == UpdateDataArray[0].MipIndex)
2601     Вызывает check(UpdateData.Texture == UpdateDataArray[0].Texture)
2602     Объявляет — FD3D12UpdateTexture3DData* UpdateDataD3D12 = reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateData.PlatformData[0]);
2604     Вызывает check(!!UpdateDataD3D12->UploadHeapResourceLocation)
2605     Вызывает check(UpdateDataD3D12->bComputeShaderCopy == reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateDataArray[0].PlatformData[0])->bComputeShaderCopy)
2610 Объявляет — bool bComputeShaderCopy = reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateDataArray[0].PlatformData[0])->bComputeShaderCopy;
2612 Если (bComputeShaderCopy)
2615   Цикл — for (int32 Idx = 0; Idx < UpdateDataArray.Num(); ++Idx)
2617     Объявляет — FUpdateTexture3DData& UpdateData = UpdateDataArray[Idx];
2618     Объявляет — FD3D12UpdateTexture3DData* UpdateDataD3D12 = reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateData.PlatformData[0]);
2620     Вызывает EndUpdateTexture3D_ComputeShader(static_cast<FRHIComputeCommandList&>(RHICmdList), UpdateData, UpdateDataD3D12)
2623 Иначе
2625   Если (RHICmdList.IsBottomOfPipe())
2627     Объявляет — FD3D12RHICmdEndMultiUpdateTexture3D RHICmd(UpdateDataArray);
2628     Вызывает RHICmd.Execute(RHICmdList)
2630   Иначе
2632     Операция — new (RHICmdList.AllocCommand<FD3D12RHICmdEndMultiUpdateTexture3D>()) FD3D12RHICmdEndMultiUpdateTexture3D(UpdateDataArray)
```

<a id="sym-1269259"></a>

## FD3D12DynamicRHI::RHIUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2637 · function

```
void FD3D12DynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion3D & InUpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 2637–2690

```
2639 Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(TextureRHI);
2640 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[Texture->GetFormat()];
2643 Объявляет — FUpdateTextureRegion3D UpdateRegion = InUpdateRegion;
2645 Объявляет — const uint32 NumBlockX = (uint32)FMath::DivideAndRoundUp<int32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
2646 Объявляет — const uint32 NumBlockY = (uint32)FMath::DivideAndRoundUp<int32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
2648 Записывает в UpdateRegion.Width значение NumBlockX * FormatInfo.BlockSizeX
2649 Записывает в UpdateRegion.Height значение NumBlockY * FormatInfo.BlockSizeY
2651 Объявляет — FUpdateTexture3DData UpdateData = BeginUpdateTexture3D_Internal(TextureRHI, MipIndex, UpdateRegion);
2653 Объявляет — const uint32 UpdateBytesRow = NumBlockX * FormatInfo.BlockBytes;
2654 Объявляет — const uint32 UpdateBytesDepth = NumBlockY * UpdateBytesRow;
2657 Вызывает check(nullptr != UpdateData.Data)
2658 Вызывает check(SourceRowPitch >= UpdateBytesRow)
2659 Вызывает check(SourceDepthPitch >= UpdateBytesDepth)
2661 Объявляет — const uint32 NumRows = UpdateRegion.Height / (uint32)FormatInfo.BlockSizeY;
2663 Цикл — for (uint32 i = 0; i < UpdateRegion.Depth; i++)
2665   Объявляет — uint8* DestRowData = UpdateData.Data + UpdateData.DepthPitch * i;
2666   Объявляет — const uint8* SourceRowData = SourceData + SourceDepthPitch * i;
2668   Цикл — for (uint32 j = 0; j < NumRows; j++)
2670     Вызывает FMemory::Memcpy(DestRowData, SourceRowData, UpdateBytesRow)
2671     Обновляет SourceRowData операцией += с SourceRowPitch
2672     Обновляет DestRowData операцией += с UpdateData.RowPitch
2676 Объявляет — FD3D12UpdateTexture3DData* UpdateDataD3D12 = reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateData.PlatformData[0]);
2677 Объявляет — bool bNeedTransition = (!(UpdateDataD3D12->bComputeShaderCopy)) && RHICmdList.NeedsExtraTransitions();
2679 Если (bNeedTransition)
2681   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(TextureRHI, ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState, MipIndex, 0, 0))
2684 Вызывает EndUpdateTexture3D_Internal(RHICmdList, UpdateData)
2686 Если (bNeedTransition)
2688   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(TextureRHI, ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState, MipIndex, 0, 0))
```

<a id="sym-1269260"></a>

## FD3D12DynamicRHI::BeginUpdateTexture3D_Internal

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2693 · function

```
FUpdateTexture3DData FD3D12DynamicRHI::BeginUpdateTexture3D_Internal(FRHITexture * TextureRHI,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

AST · строки 2693–2736

```
2695 Вызывает check(IsInParallelRenderingThread())
2696 Объявляет — FUpdateTexture3DData UpdateData(TextureRHI, MipIndex, UpdateRegion, 0, 0, nullptr, 0, GFrameNumberRenderThread);
2699 Операция — static_assert(sizeof(FD3D12UpdateTexture3DData) < sizeof(UpdateData.PlatformData), "Platform data in FUpdateTexture3DData too small to support D3D12");
2700 Объявляет — FD3D12UpdateTexture3DData* UpdateDataD3D12 = new (&UpdateData.PlatformData[0]) FD3D12UpdateTexture3DData;
2701 Записывает в UpdateDataD3D12->bComputeShaderCopy значение false
2702 Записывает в UpdateDataD3D12->UploadHeapResourceLocation значение nullptr
2704 Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(TextureRHI);
2705 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[Texture->GetFormat()];
2706 Вызывает check(FormatInfo.BlockSizeZ == 1)
2708 Объявляет — bool bDoComputeShaderCopy = false;
2709 Если (CVarUseUpdateTexture3DComputeShader.GetValueOnRenderThread() != 0 && FormatInfo.BlockSizeX == 1 && FormatInfo.BlockSizeY == 1 && Texture->ResourceLocation.GetGPUVirtualAddress() && !EnumHasAnyFlags(Texture->GetFlags(), TexCreate_OfflineProcessed))
2712   Записывает в bDoComputeShaderCopy значение BeginUpdateTexture3D_ComputeShader(UpdateData, UpdateDataD3D12)
2715 Если (!bDoComputeShaderCopy)
2717   Объявляет — const int32 NumBlockX = FMath::DivideAndRoundUp<int32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
2718   Объявляет — const int32 NumBlockY = FMath::DivideAndRoundUp<int32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
2720   Записывает в UpdateData.RowPitch значение Align(NumBlockX * FormatInfo.BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT)
2721   Записывает в UpdateData.DepthPitch значение Align(UpdateData.RowPitch * NumBlockY, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT)
2722   Объявляет — const uint32 BufferSize = Align(UpdateRegion.Depth * UpdateData.DepthPitch, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT);
2723   Записывает в UpdateData.DataSizeBytes значение BufferSize
2726   Объявляет — const uint32 HeapGPUIndex = 0;
2727   Записывает в UpdateDataD3D12->UploadHeapResourceLocation значение new FD3D12ResourceLocation(GetRHIDevice(HeapGPUIndex))
2731   Записывает в UpdateData.Data значение (uint8*)GetRHIDevice(HeapGPUIndex)->GetDefaultFastAllocator().Allocate(BufferSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, UpdateDataD3D12->UploadHeapResourceLocation)
2733   Вызывает check(UpdateData.Data != nullptr)
2735 Возвращает UpdateData
```

<a id="sym-1269261"></a>

## FD3D12DynamicRHI::EndUpdateTexture3D_Internal

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2738 · function

```
void FD3D12DynamicRHI::EndUpdateTexture3D_Internal(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

AST с фрагментами · строки 2738–2815

```
2740 Вызывает check(GFrameNumberRenderThread == UpdateData.FrameNumber)
2742 Объявляет — FD3D12UpdateTexture3DData* UpdateDataD3D12 = reinterpret_cast<FD3D12UpdateTexture3DData*>(&UpdateData.PlatformData[0]);
2743 Вызывает check(UpdateDataD3D12->UploadHeapResourceLocation != nullptr)
2745 Если (UpdateDataD3D12->bComputeShaderCopy)
2747   Вызывает EndUpdateTexture3D_ComputeShader(static_cast<FRHIComputeCommandList&>(RHICmdList), UpdateData, UpdateDataD3D12)
2749 Иначе
2751   Вызывает check(UpdateData.RowPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT == 0)
2752   Объявляет — FD3D12ResourceLocation* SrcResourceLocation = UpdateDataD3D12->UploadHeapResourceLocation;
2754   Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedSubresourceFootprint { .Offset = SrcResourceLocation->GetOffsetFromBaseOfResource(), .Footprint { .Format = static_cast<DXGI_FORMAT>(GPixelFormats[UpdateData.Texture->GetFormat()].PlatformFormat), .Width = UpdateData.UpdateRegion.Width, .Height = UpdateData.UpdateRegion.Height, .Depth = UpdateData.UpdateRegion.Depth, .RowPitch = UpdateData.RowPitch } };
2767   Вызывает RHICmdList.EnqueueLambda([ MipIdx = UpdateData.MipIndex, DstStartX = UpdateData.UpdateRegion.DestX, DstStartY = UpdateData.UpdateRegion.DestY, DstStartZ = UpdateData.UpdateRegion.DestZ, RootTexture = UpdateData.Texture, PlacedSubresourceFootprint, SrcResourceLocation ](FRHICommandListBase& ExecutingCmdList) { for (FD3D12Texture& Texture : *FD3D12DynamicRHI::ResourceCast(RootTexture)) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Texture.GetParentDevice()->GetGPUIndex()); RHI_BREADCRUMB_EVENT(Context, "EndUpdateTexture3D"); CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(Texture.GetResource()->GetResource(), MipIdx); CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(SrcResourceLocation->GetResource()->GetResource(), PlacedSubresourceFootprint); FScopedResourceBarrier ScopeResourceBarrierDest( Context, Texture.GetResource(), ED3D12Access::CopyDest, DestCopyLocation.SubresourceIndex); Context.FlushResourceBarriers(); Context.UpdateResidency(Texture.GetResource()); Context.UpdateResidency(SrcResourceLocation->GetResource()); Context.CopyTextureRegionChecked( &DestCopyLocation, DstStartX, DstStartY, DstStartZ, Texture.GetFormat(), &SourceCopyLocation, nullptr, Texture.GetFormat(), Texture.GetName(), // DestName SrcResourceLocation->GetResource()->GetName() // SourceName ); Context.ConditionalSplitCommandList(); DEBUG_EXECUTE_COMMAND_CONTEXT(Context); } delete SrcResourceLocation; })
```

<a id="sym-1269262"></a>

## FD3D12DynamicRHI::EndUpdateTexture3D_Internal::__anon60160ff20d02

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2776 · function

```
FD3D12DynamicRHI::EndUpdateTexture3D_Internal::__anon60160ff20d02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 2776–2813

```
2767 Захват лямбды — [ MipIdx = UpdateData.MipIndex, DstStartX = UpdateData.UpdateRegion.DestX, DstStartY = UpdateData.UpdateRegion.DestY, DstStartZ = UpdateData.UpdateRegion.DestZ, RootTexture = UpdateData.Texture, PlacedSubresourceFootprint, SrcResourceLocation ]
2777 Перебор — for (FD3D12Texture& Texture : *FD3D12DynamicRHI::ResourceCast(RootTexture))
2779   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Texture.GetParentDevice()->GetGPUIndex());
2780   Вызывает RHI_BREADCRUMB_EVENT(Context, "EndUpdateTexture3D")
2782   Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(Texture.GetResource()->GetResource(), MipIdx);
2783   Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(SrcResourceLocation->GetResource()->GetResource(), PlacedSubresourceFootprint);
2785   Объявляет — FScopedResourceBarrier ScopeResourceBarrierDest( Context, Texture.GetResource(), ED3D12Access::CopyDest, DestCopyLocation.SubresourceIndex);
2791   Вызывает Context.FlushResourceBarriers()
2792   Вызывает Context.UpdateResidency(Texture.GetResource())
2793   Вызывает Context.UpdateResidency(SrcResourceLocation->GetResource())
2795   Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, DstStartX, DstStartY, DstStartZ, Texture.GetFormat(), &SourceCopyLocation, nullptr, Texture.GetFormat(), Texture.GetName(), // DestName SrcResourceLocation->GetResource()->GetName() // SourceName )
2808   Вызывает Context.ConditionalSplitCommandList()
2809   Вызывает DEBUG_EXECUTE_COMMAND_CONTEXT(Context)
2812 Операция — delete SrcResourceLocation
```

<a id="sym-1269263"></a>

## FD3D12DynamicRHI::RHIBindDebugLabelName

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2817 · function

```
void FD3D12DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,const TCHAR * Name)
```

AST · строки 2817–2864

```
2819 Если (!TextureRHI || !GD3D12BindResourceLabels)
2821   Завершает вызов без значения
2824 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
2826   Вызывает TextureRHI->SetName(Name)
2828   Объявляет — FD3D12Texture::FLinkedObjectIterator BaseTexture(GetD3D12TextureFromRHITexture(TextureRHI));
2830   Если (GNumExplicitGPUsForRendering > 1)
2834     Операция — static_assert(MAX_NUM_GPUS <= 10);
2836     Объявляет — static const TCHAR NameSuffix[] = TEXT(" (GPU #)");
2837     Объявляет — constexpr int32 NameSuffixLengthWithTerminator = (int32)UE_ARRAY_COUNT(NameSuffix);
2838     Объявляет — constexpr int32 NameBufferLength = 256;
2839     Объявляет — constexpr int32 GPUIndexSuffixOffset = 6;
2843     Объявляет — int32 NameLength = FMath::Min(FCString::Strlen(Name), NameBufferLength - NameSuffixLengthWithTerminator);
2844     Объявляет — int32 GPUIndexOffset = NameLength + GPUIndexSuffixOffset;
2846     Объявляет — TCHAR DebugName[NameBufferLength];
2847     Вызывает FMemory::Memcpy(&DebugName[0], Name, NameLength * sizeof(TCHAR))
2848     Вызывает FMemory::Memcpy(&DebugName[NameLength], NameSuffix, NameSuffixLengthWithTerminator * sizeof(TCHAR))
2850     Цикл — for (; BaseTexture; ++BaseTexture)
2852       Объявляет — FD3D12Resource* Resource = BaseTexture->GetResource();
2854       Записывает в DebugName[GPUIndexOffset] значение TEXT('0') + BaseTexture->GetParentDevice()->GetGPUIndex()
2856       Вызывает SetD3D12ResourceName(Resource, DebugName)
2859   Иначе
2861     Вызывает SetD3D12ResourceName(BaseTexture->GetResource(), Name)
```

<a id="sym-1269264"></a>

## FD3D12DynamicRHI::CreateTextureFromResource

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2866 · function

```
FD3D12Texture * FD3D12DynamicRHI::CreateTextureFromResource(bool bTextureArray,bool bCubeTexture,EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

AST · строки 2866–2932

```
2868 Вызывает check(Resource)
2869 Объявляет — FD3D12Adapter* Adapter = &GetAdapter();
2871 Объявляет — FD3D12ResourceDesc TextureDesc = Resource->GetDesc();
2872 Записывает в TextureDesc.bExternal значение true
2873 Записывает в TextureDesc.Alignment значение 0
2875 Объявляет — uint32 SizeX = TextureDesc.Width;
2876 Объявляет — uint32 SizeY = TextureDesc.Height;
2877 Объявляет — uint32 SizeZ = TextureDesc.DepthOrArraySize;
2878 Объявляет — uint32 NumMips = TextureDesc.MipLevels;
2879 Объявляет — uint32 NumSamples = TextureDesc.SampleDesc.Count;
2881 Вызывает check(TextureDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D)
2882 Вызывает check(bTextureArray || (!bCubeTexture && SizeZ == 1) || (bCubeTexture && SizeZ == 6))
2886 Если (TextureDesc.Flags & D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET)
2888   Записывает в TextureDesc.Alignment значение D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
2891 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CreateTextureTime)
2894 Объявляет — const FD3D12Resource::FD3D12ResourceTypeHelper Type(TextureDesc, D3D12_HEAP_TYPE_DEFAULT);
2895 Объявляет — const ED3D12Access DestinationD3D12Access = Type.GetOptimalInitialD3D12Access(ED3D12Access::Unknown, !EnumHasAnyFlags(TexCreateFlags, TexCreate_Shared));
2897 Объявляет — FD3D12Device* Device = Adapter->GetDevice(0);
2898 Объявляет — FD3D12Resource* TextureResource = new FD3D12Resource(Device, Device->GetGPUMask(), Resource, DestinationD3D12Access, TextureDesc);
2899 Вызывает TextureResource->AddRef()
2900 Вызывает TextureResource->SetName(TEXT("TextureFromResource"))
2902 Объявляет — const ETextureDimension Dimension = bTextureArray ? (bCubeTexture ? ETextureDimension::TextureCubeArray : ETextureDimension::Texture2DArray) : (bCubeTexture ? ETextureDimension::TextureCube : ETextureDimension::Texture2D );
2906 Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create(TEXT("TextureFromResource"), Dimension) .SetExtent(SizeX, SizeY) .SetArraySize(bCubeTexture ? SizeZ / 6 : SizeZ) .SetFormat(Format) .SetClearValue(ClearValueBinding) .SetFlags(TexCreateFlags) .SetNumMips(NumMips) .SetNumSamples(NumSamples) .SetInitialState(ERHIAccess::SRVMask);
2917 Объявляет — FD3D12Texture* Texture2D = Adapter->CreateLinkedObject<FD3D12Texture>(Device->GetGPUMask(), [&](FD3D12Device* Device, FD3D12Texture* FirstLinkedObject) { return CreateNewD3D12Texture(CreateDesc, Device); });
2922 Объявляет — FD3D12ResourceLocation& Location = Texture2D->ResourceLocation;
2923 Вызывает Location.SetType(FD3D12ResourceLocation::ResourceLocationType::eAliased)
2924 Вызывает Location.SetResource(TextureResource)
2925 Вызывает Location.SetGPUVirtualAddress(TextureResource->GetGPUVirtualAddress())
2927 Вызывает Texture2D->CreateViews(nullptr)
2929 Вызывает FD3D12TextureStats::D3D12TextureAllocated(*Texture2D)
2931 Возвращает Texture2D
```

<a id="sym-1269265"></a>

## FD3D12DynamicRHI::CreateTextureFromResource::__anon60160ff20e02

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2918 · function

```
FD3D12DynamicRHI::CreateTextureFromResource::__anon60160ff20e02(FD3D12Device* Device, FD3D12Texture* FirstLinkedObject)
```

Лямбда AST · строки 2918–2920

```
2917 Захват лямбды — [&]
2919 Возвращает CreateNewD3D12Texture(CreateDesc, Device)
```

<a id="sym-1269266"></a>

## FD3D12DynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2934 · function

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

Возвращает результат CreateTextureFromResource с аргументами false, false, Format, TexCreateFlags, ClearValueBinding, Resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2934–2937

```
2936 Возвращает CreateTextureFromResource(false, false, Format, TexCreateFlags, ClearValueBinding, Resource)
```

<a id="sym-1269267"></a>

## FD3D12DynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2939 · function

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

Возвращает результат CreateTextureFromResource с аргументами true, false, Format, TexCreateFlags, ClearValueBinding, Resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2939–2942

```
2941 Возвращает CreateTextureFromResource(true, false, Format, TexCreateFlags, ClearValueBinding, Resource)
```

<a id="sym-1269268"></a>

## FD3D12DynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2944 · function

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

Возвращает результат CreateTextureFromResource с аргументами false, true, Format, TexCreateFlags, ClearValueBinding, Resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2944–2947

```
2946 Возвращает CreateTextureFromResource(false, true, Format, TexCreateFlags, ClearValueBinding, Resource)
```

<a id="sym-1269269"></a>

## FD3D12DynamicRHI::RHIAliasTextureResources

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2950 · function

```
void FD3D12DynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTextureRHI,FTextureRHIRef & SrcTextureRHI)
```

AST · строки 2950–2966

```
2952 Объявляет — FD3D12Texture* DestTexture = GetD3D12TextureFromRHITexture(DestTextureRHI);
2953 Объявляет — FD3D12Texture* SrcTexture = GetD3D12TextureFromRHITexture(SrcTextureRHI);
2957 Вызывает DestTexture->SetAliasingSource(SrcTextureRHI)
2959 Цикл — for (FD3D12Texture::FDualLinkedObjectIterator It(DestTexture, SrcTexture); It; ++It)
2961   Объявляет — FD3D12Texture* DestLinkedTexture = It.GetFirst();
2962   Объявляет — FD3D12Texture* SrcLinkedTexture = It.GetSecond();
2964   Вызывает DestLinkedTexture->AliasResources(SrcLinkedTexture)
```

<a id="sym-1269270"></a>

## FD3D12DynamicRHI::CreateAliasedD3D12Texture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 2968 · function

```
FD3D12Texture * FD3D12DynamicRHI::CreateAliasedD3D12Texture2D(FD3D12Texture * SourceTexture)
```

AST · строки 2968–3011

```
2970 Объявляет — FD3D12Adapter* Adapter = &GetAdapter();
2972 Объявляет — D3D12_RESOURCE_DESC TextureDesc = SourceTexture->GetResource()->GetDesc();
2973 Записывает в TextureDesc.Alignment значение 0
2975 Объявляет — uint32 SizeX = TextureDesc.Width;
2976 Объявляет — uint32 SizeY = TextureDesc.Height;
2977 Объявляет — uint32 SizeZ = TextureDesc.DepthOrArraySize;
2978 Объявляет — uint32 NumMips = TextureDesc.MipLevels;
2979 Объявляет — uint32 NumSamples = TextureDesc.SampleDesc.Count;
2981 Вызывает check(TextureDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D)
2985 Если (TextureDesc.Flags & D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET)
2987   Записывает в TextureDesc.Alignment значение D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
2990 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CreateTextureTime)
2992 Объявляет — FD3D12Device* Device = Adapter->GetDevice(0);
2994 Объявляет — const bool bSRGB = EnumHasAnyFlags(SourceTexture->GetFlags(), TexCreate_SRGB);
2996 Объявляет — const DXGI_FORMAT PlatformResourceFormat = TextureDesc.Format;
2997 Объявляет — const DXGI_FORMAT PlatformShaderResourceFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
2998 Объявляет — const DXGI_FORMAT PlatformRenderTargetFormat = UE::DXGIUtilities::FindShaderResourceFormat(PlatformResourceFormat, bSRGB);
3000 Объявляет — const FString Name = SourceTexture->GetName().ToString() + TEXT("Alias");
3001 Объявляет — FRHITextureCreateDesc CreateDesc(SourceTexture->GetDesc(), ERHIAccess::SRVMask, *Name);
3003 Объявляет — FD3D12Texture* Texture2D = Adapter->CreateLinkedObject<FD3D12Texture>(Device->GetGPUMask(), [&](FD3D12Device* Device, FD3D12Texture* FirstLinkedObject) { return CreateNewD3D12Texture(CreateDesc, Device); });
3008 Вызывает RHIAliasTextureResources((FTextureRHIRef&)Texture2D, (FTextureRHIRef&)SourceTexture)
3010 Возвращает Texture2D
```

<a id="sym-1269271"></a>

## FD3D12DynamicRHI::CreateAliasedD3D12Texture2D::__anon60160ff20f02

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 3004 · function

```
FD3D12DynamicRHI::CreateAliasedD3D12Texture2D::__anon60160ff20f02(FD3D12Device* Device, FD3D12Texture* FirstLinkedObject)
```

Лямбда AST · строки 3004–3006

```
3003 Захват лямбды — [&]
3005 Возвращает CreateNewD3D12Texture(CreateDesc, Device)
```

<a id="sym-1269272"></a>

## FD3D12DynamicRHI::RHICreateAliasedTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 3013 · function

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTextureRHI)
```

AST · строки 3013–3024

```
3015 Объявляет — FD3D12Texture* SourceTexture = GetD3D12TextureFromRHITexture(SourceTextureRHI);
3016 Объявляет — FD3D12Texture* ReturnTexture = CreateAliasedD3D12Texture2D(SourceTexture);
3017 Если (ReturnTexture == nullptr)
3019   Вызывает UE_LOGF(LogD3D12RHI, Error, "Currently FD3D12DynamicRHI::RHICreateAliasedTexture only supports 2D, 2D Array and Cube textures.")
3020   Возвращает nullptr
3023 Возвращает ReturnTexture
```

<a id="sym-1269273"></a>

## FD3D12CommandContext::RHICopyTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 3031 · function

```
void FD3D12CommandContext::RHICopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 3031–3147

```
3033 Объявляет — FD3D12Texture* SourceTexture = RetrieveTexture(SourceTextureRHI);
3034 Объявляет — FD3D12Texture* DestTexture = RetrieveTexture(DestTextureRHI);
3036 Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrierSrc( *this, SourceTexture->GetResource(), ED3D12Access::CopySrc, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES);
3041 Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrierDst( *this, DestTexture->GetResource(), ED3D12Access::CopyDest, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES);
3047 Вызывает FlushResourceBarriers()
3049 Объявляет — const bool bReadback = EnumHasAnyFlags(DestTextureRHI->GetFlags(), TexCreate_CPUReadback);
3051 Объявляет — const FRHITextureDesc& SourceDesc = SourceTextureRHI->GetDesc();
3052 Объявляет — const FRHITextureDesc& DestDesc = DestTextureRHI->GetDesc();
3054 Объявляет — const uint16 SourceArraySize = SourceDesc.ArraySize * (SourceDesc.IsTextureCube() ? 6 : 1);
3055 Объявляет — const uint16 DestArraySize = DestDesc.ArraySize * (DestDesc.IsTextureCube() ? 6 : 1);
3057 Объявляет — const bool bAllPixels = SourceDesc.GetSize() == DestDesc.GetSize() && (CopyInfo.Size == FIntVector::ZeroValue || CopyInfo.Size == SourceDesc.GetSize());
3060 Объявляет — const bool bAllSubresources = SourceDesc.NumMips == DestDesc.NumMips && SourceDesc.NumMips == CopyInfo.NumMips && SourceArraySize == DestArraySize && SourceArraySize == CopyInfo.NumSlices;
3064 Если (!bAllPixels || !bAllSubresources || bReadback)
3066   Объявляет — const FIntVector SourceSize = SourceDesc.GetSize();
3067   Объявляет — const FIntVector CopySize = CopyInfo.Size == FIntVector::ZeroValue ? SourceSize >> CopyInfo.SourceMipIndex : CopyInfo.Size;
3069   Объявляет — D3D12_TEXTURE_COPY_LOCATION Src;
3070   Записывает в Src.pResource значение SourceTexture->GetResource()->GetResource()
3071   Записывает в Src.Type значение D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
3073   Объявляет — D3D12_TEXTURE_COPY_LOCATION Dst;
3074   Записывает в Dst.pResource значение DestTexture->GetResource()->GetResource()
3075   Записывает в Dst.Type значение bReadback ? D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT : D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX
3077   Объявляет — const FPixelFormatInfo& SourcePixelFormatInfo = GPixelFormats[SourceTextureRHI->GetFormat()];
3078   Объявляет — const FPixelFormatInfo& DestPixelFormatInfo = GPixelFormats[DestTextureRHI->GetFormat()];
3080   Объявляет — D3D12_RESOURCE_DESC DstDesc = {};
3081   Объявляет — FIntVector TextureSize = DestTextureRHI->GetSizeXYZ();
3082   Записывает в DstDesc.Dimension значение DestTextureRHI->GetTexture3D() ? D3D12_RESOURCE_DIMENSION_TEXTURE3D : D3D12_RESOURCE_DIMENSION_TEXTURE2D
3083   Записывает в DstDesc.Width значение TextureSize.X
3084   Записывает в DstDesc.Height значение TextureSize.Y
3085   Записывает в DstDesc.DepthOrArraySize значение TextureSize.Z
3086   Записывает в DstDesc.MipLevels значение DestTextureRHI->GetNumMips()
3087   Записывает в DstDesc.Format значение (DXGI_FORMAT)DestPixelFormatInfo.PlatformFormat
3088   Записывает в DstDesc.SampleDesc.Count значение DestTextureRHI->GetNumSamples()
3090   Цикл — for (uint32 SliceIndex = 0; SliceIndex < CopyInfo.NumSlices; ++SliceIndex)
3092     Объявляет — uint32 SourceSliceIndex = CopyInfo.SourceSliceIndex + SliceIndex;
3093     Объявляет — uint32 DestSliceIndex = CopyInfo.DestSliceIndex + SliceIndex;
3095     Цикл — for (uint32 MipIndex = 0; MipIndex < CopyInfo.NumMips; ++MipIndex)
3097       Объявляет — uint32 SourceMipIndex = CopyInfo.SourceMipIndex + MipIndex;
3098       Объявляет — uint32 DestMipIndex = CopyInfo.DestMipIndex + MipIndex;
3100       Объявляет — D3D12_BOX SrcBox;
3101       Записывает в SrcBox.left значение CopyInfo.SourcePosition.X >> MipIndex
3102       Записывает в SrcBox.top значение CopyInfo.SourcePosition.Y >> MipIndex
3103       Записывает в SrcBox.front значение CopyInfo.SourcePosition.Z >> MipIndex
3104       Записывает в SrcBox.right значение AlignArbitrary<uint32>(FMath::Max<uint32>((CopyInfo.SourcePosition.X + CopySize.X) >> MipIndex, 1), SourcePixelFormatInfo.BlockSizeX)
3105       Записывает в SrcBox.bottom значение AlignArbitrary<uint32>(FMath::Max<uint32>((CopyInfo.SourcePosition.Y + CopySize.Y) >> MipIndex, 1), SourcePixelFormatInfo.BlockSizeY)
3106       Записывает в SrcBox.back значение AlignArbitrary<uint32>(FMath::Max<uint32>((CopyInfo.SourcePosition.Z + CopySize.Z) >> MipIndex, 1), SourcePixelFormatInfo.BlockSizeZ)
3108       Объявляет — const uint32 DestX = CopyInfo.DestPosition.X >> MipIndex;
3109       Объявляет — const uint32 DestY = CopyInfo.DestPosition.Y >> MipIndex;
3110       Объявляет — const uint32 DestZ = CopyInfo.DestPosition.Z >> MipIndex;
3113       Вызывает ensure(SrcBox.left % SourcePixelFormatInfo.BlockSizeX == 0 && SrcBox.top % SourcePixelFormatInfo.BlockSizeY == 0 && SrcBox.front % SourcePixelFormatInfo.BlockSizeZ == 0)
3114       Вызывает ensure(DestX % DestPixelFormatInfo.BlockSizeX == 0 && DestY % DestPixelFormatInfo.BlockSizeY == 0 && DestZ % DestPixelFormatInfo.BlockSizeZ == 0)
3116       Записывает в Src.SubresourceIndex значение CalcSubresource(SourceMipIndex, SourceSliceIndex, SourceTextureRHI->GetNumMips())
3117       Записывает в Dst.SubresourceIndex значение CalcSubresource(DestMipIndex, DestSliceIndex, DestTextureRHI->GetNumMips())
3119       Если (bReadback)
3121         Вызывает GetReadBackHeapDescImpl(Dst.PlacedFootprint, GetParentDevice()->GetDevice(), DstDesc, Dst.SubresourceIndex)
3124       Вызывает CopyTextureRegionChecked( &Dst, DestX, DestY, DestZ, DestTexture->GetFormat(), &Src, &SrcBox, SourceTexture->GetFormat(), DestTexture->GetName(), // DestName SourceTexture->GetName() // SourceName )
3137 Иначе
3140   Вызывает GraphicsCommandList()->CopyResource(DestTexture->GetResource()->GetResource(), SourceTexture->GetResource()->GetResource())
3143 Вызывает UpdateResidency(SourceTexture->GetResource())
3144 Вызывает UpdateResidency(DestTexture->GetResource())
3146 Вызывает ConditionalSplitCommandList()
```

<a id="sym-1269274"></a>

## FD3D12BackBufferReferenceTexture2D::GetBackBufferTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 3155 · function

```
FRHITexture * FD3D12BackBufferReferenceTexture2D::GetBackBufferTexture() const
```

Возвращает результат Viewport->GetBackBuffer_RHIThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3155–3158

```
3157 Возвращает Viewport->GetBackBuffer_RHIThread()
```

<a id="sym-1269275"></a>

## FD3D12BackBufferReferenceTexture2D::GetDefaultBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12Texture.cpp, строка 3160 · function

```
FRHIDescriptorHandle FD3D12BackBufferReferenceTexture2D::GetDefaultBindlessHandle() const
```

AST · строки 3160–3163

```
3162 Возвращает GetBackBufferTexture()->GetDefaultBindlessHandle()
```

<a id="sym-1269276"></a>

## SafeCreateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 16 · prototype

```
void SafeCreateTexture2D(FD3D12Device * pDevice,FD3D12Adapter * Adapter,const FD3D12ResourceDesc & TextureDesc,const D3D12_CLEAR_VALUE * ClearValue,FD3D12ResourceLocation * OutTexture2D,FD3D12BaseShaderResource * Owner,EPixelFormat Format,ETextureCreateFlags Flags,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269198)

Комментарий исходника

```
@todo don't make global here!
```

<a id="sym-1269277"></a>

## FD3D12Texture::CanBe4KAligned

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 35 · prototype

```
bool FD3D12Texture::CanBe4KAligned(const FD3D12ResourceDesc & Desc,EPixelFormat UEFormat)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269192)

Комментарий исходника

```
Static helper functions
```

<a id="sym-1269278"></a>

## FD3D12Texture::FD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 37 · prototype

```
FD3D12Texture::FD3D12Texture()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1269279"></a>

## FD3D12Texture::FD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 40 · function

```
FD3D12Texture::FD3D12Texture(const FRHITextureCreateDesc & InDesc,class FD3D12Device * InParent)
```

AST · строки 40–44

```
43 Инициализирует — : FRHITexture(InDesc) , FD3D12BaseShaderResource(InParent)
44 Пустое тело функции.
```

<a id="sym-1269280"></a>

## FD3D12Texture::~FD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 45 · prototype

```
FD3D12Texture::~FD3D12Texture()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269230)

<a id="sym-1269281"></a>

## FD3D12Texture::AddRef

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 48 · function

```
void FD3D12Texture::AddRef() const
```

Передаёт управление FRHIResource::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает FRHIResource::AddRef()
```

<a id="sym-1269282"></a>

## FD3D12Texture::Release

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 49 · function

```
FReturnedRefCountValue FD3D12Texture::Release() const
```

AST · строки 49–49

```
49 Возвращает FReturnedRefCountValue{ FRHIResource::Release() }
```

<a id="sym-1269283"></a>

## FD3D12Texture::GetRefCount

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 50 · function

```
FReturnedRefCountValue FD3D12Texture::GetRefCount() const
```

AST · строки 50–50

```
50 Возвращает FReturnedRefCountValue{ FRHIResource::GetRefCount() }
```

<a id="sym-1269284"></a>

## FD3D12Texture::GetResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 54 · prototype

```
bool FD3D12Texture::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269231)

<a id="sym-1269285"></a>

## FD3D12Texture::GetTextureBaseRHI

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 59 · function

```
void * FD3D12Texture::GetTextureBaseRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 59–59

```
59 Возвращает this
```

<a id="sym-1269286"></a>

## FD3D12Texture::GetTextureBaseRHI

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 61 · function

```
void * FD3D12Texture::GetTextureBaseRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 61–61

```
61 Возвращает this
```

<a id="sym-1269287"></a>

## FD3D12Texture::GetNativeResource

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 63 · prototype

```
void * FD3D12Texture::GetNativeResource() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269232)

<a id="sym-1269288"></a>

## FD3D12Texture::GetDefaultBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 64 · prototype

```
FRHIDescriptorHandle FD3D12Texture::GetDefaultBindlessHandle() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269233)

<a id="sym-1269289"></a>

## FD3D12Texture::IsStreamable

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 67 · function

```
bool FD3D12Texture::IsStreamable() const
```

AST · строки 67–67

```
67 Возвращает EnumHasAnyFlags(GetDesc().Flags, ETextureCreateFlags::Streamable)
```

<a id="sym-1269290"></a>

## FD3D12Texture::SkipsFastClearFinalize

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 68 · function

```
bool FD3D12Texture::SkipsFastClearFinalize() const
```

AST · строки 68–68

```
68 Возвращает EnumHasAnyFlags(GetDesc().Flags, ETextureCreateFlags::NoFastClearFinalize)
```

<a id="sym-1269291"></a>

## FD3D12Texture::GetReadBackHeapDesc

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 70 · prototype

```
void FD3D12Texture::GetReadBackHeapDesc(D3D12_PLACED_SUBRESOURCE_FOOTPRINT & OutFootprint,uint32 Subresource) const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269248)

<a id="sym-1269292"></a>

## FD3D12Texture::HasCreatedRTVsPerSlice

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 72 · function

```
bool FD3D12Texture::HasCreatedRTVsPerSlice() const
```

AST · строки 72–75

```
74 Возвращает bCreatedRTVsPerSlice
```

<a id="sym-1269293"></a>

## FD3D12Texture::HasRenderTargetViews

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 77 · function

```
bool FD3D12Texture::HasRenderTargetViews() const
```

AST · строки 77–77

```
77 Возвращает (RenderTargetViews.Num() > 0)
```

<a id="sym-1269294"></a>

## FD3D12Texture::GetRenderTargetViews

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 78 · function

```
TConstArrayView<TSharedPtr<FD3D12RenderTargetView>> FD3D12Texture::GetRenderTargetViews() const
```

AST · строки 78–78

```
78 Возвращает TConstArrayView<TSharedPtr<FD3D12RenderTargetView>>(RenderTargetViews)
```

<a id="sym-1269295"></a>

## FD3D12Texture::GetShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 80 · function

```
FD3D12ShaderResourceView * FD3D12Texture::GetShaderResourceView() const
```

Возвращает результат ShaderResourceView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает ShaderResourceView.Get()
```

<a id="sym-1269296"></a>

## FD3D12Texture::GetRenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 81 · prototype

```
FD3D12RenderTargetView * FD3D12Texture::GetRenderTargetView(int32 MipIndex,int32 ArraySliceIndex) const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269314)

<a id="sym-1269297"></a>

## FD3D12Texture::GetDepthStencilView

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 82 · function

```
FD3D12DepthStencilView * FD3D12Texture::GetDepthStencilView(FExclusiveDepthStencil AccessType) const
```

AST · строки 82–82

```
82 Возвращает DepthStencilViews[AccessType.GetIndex()].Get()
```

<a id="sym-1269298"></a>

## FD3D12Texture::GetRequiresTypelessResourceDiscardWorkaround

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 85 · function

```
bool FD3D12Texture::GetRequiresTypelessResourceDiscardWorkaround() const
```

AST · строки 85–85

```
85 Возвращает bRequiresTypelessResourceDiscardWorkaround
```

<a id="sym-1269299"></a>

## FD3D12Texture::UploadInitialData

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 89 · prototype

```
void FD3D12Texture::UploadInitialData(FRHICommandListBase & RHICmdList,FD3D12ResourceLocation && SourceLocation,ED3D12Access InDestinationD3D12Access)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269241)

Комментарий исходника

```
Setup functionality
```

<a id="sym-1269300"></a>

## FD3D12Texture::CreateViews

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 90 · prototype

```
void FD3D12Texture::CreateViews(FD3D12Texture * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269234)

<a id="sym-1269301"></a>

## FD3D12Texture::SetCreatedRTVsPerSlice

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 91 · function

```
void FD3D12Texture::SetCreatedRTVsPerSlice(bool Value,int32 InRTVArraySize)
```

AST · строки 91–95

```
93 Записывает в bCreatedRTVsPerSlice значение Value
94 Записывает в RTVArraySizePerMip значение InRTVArraySize
```

<a id="sym-1269302"></a>

## FD3D12Texture::SetNumRTVs

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 97 · function

```
void FD3D12Texture::SetNumRTVs(int32 Num)
```

Передаёт управление RenderTargetViews.SetNum с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает RenderTargetViews.SetNum(Num)
```

<a id="sym-1269303"></a>

## FD3D12Texture::EmplaceRTV

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 102 · function

```
void FD3D12Texture::EmplaceRTV(D3D12_RENDER_TARGET_VIEW_DESC const & RTVDesc,int32 Index,FD3D12Texture * FirstLinkedObject)
```

AST · строки 102–109

```
104 Вызывает check(RenderTargetViews.IsValidIndex(Index))
105 Вызывает check(!RenderTargetViews[Index])
107 Записывает в RenderTargetViews[Index] значение MakeShared<FD3D12RenderTargetView>(GetParentDevice(), FirstLinkedObject ? FirstLinkedObject->RenderTargetViews[Index].Get() : nullptr)
108 Вызывает RenderTargetViews[Index]->CreateView(this, RTVDesc)
```

<a id="sym-1269304"></a>

## FD3D12Texture::EmplaceDSV

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 111 · function

```
void FD3D12Texture::EmplaceDSV(D3D12_DEPTH_STENCIL_VIEW_DESC const & DSVDesc,int32 Index,FD3D12Texture * FirstLinkedObject)
```

AST · строки 111–118

```
113 Вызывает check(Index < FExclusiveDepthStencil::MaxIndex)
114 Вызывает check(!DepthStencilViews[Index])
116 Записывает в DepthStencilViews[Index] значение MakeShared<FD3D12DepthStencilView>(GetParentDevice(), FirstLinkedObject ? FirstLinkedObject->DepthStencilViews[Index].Get() : nullptr)
117 Вызывает DepthStencilViews[Index]->CreateView(this, DSVDesc)
```

<a id="sym-1269305"></a>

## FD3D12Texture::EmplaceSRV

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 120 · function

```
void FD3D12Texture::EmplaceSRV(D3D12_SHADER_RESOURCE_VIEW_DESC const & SRVDesc,FD3D12Texture * FirstLinkedObject)
```

AST · строки 120–132

```
122 Вызывает check(!ShaderResourceView)
124 Объявляет — const ERHIDescriptorType DescriptorType = RHIDescriptorTypeFromD3D12ViewDesc(SRVDesc);
126 Объявляет — FD3D12ShaderResourceView::EFlags Flags = SkipsFastClearFinalize() ? FD3D12ShaderResourceView::EFlags::SkipFastClearFinalize : FD3D12ShaderResourceView::EFlags::None;
130 Записывает в ShaderResourceView значение MakeShared<FD3D12ShaderResourceView>(GetParentDevice(), FirstLinkedObject ? FirstLinkedObject->ShaderResourceView.Get() : nullptr, DescriptorType)
131 Вызывает ShaderResourceView->CreateView(this, SRVDesc, Flags)
```

<a id="sym-1269306"></a>

## FD3D12Texture::Lock

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 135 · prototype

```
FRHILockTextureResult FD3D12Texture::Lock(FRHICommandListBase & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269237)

Комментарий исходника

```
Locking/update functions
```

<a id="sym-1269307"></a>

## FD3D12Texture::Unlock

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 136 · prototype

```
void FD3D12Texture::Unlock(FRHICommandListBase & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269243)

<a id="sym-1269308"></a>

## FD3D12Texture::UpdateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 138 · prototype

```
void FD3D12Texture::UpdateTexture2D(FRHICommandListBase & RHICmdList,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269245)

<a id="sym-1269309"></a>

## FD3D12Texture::UpdateTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 139 · prototype

```
void FD3D12Texture::UpdateTexture(FD3D12CommandContext & Context,uint32 MipIndex,uint32 DestX,uint32 DestY,uint32 DestZ,const D3D12_TEXTURE_COPY_LOCATION & SourceCopyLocation,FD3D12Resource * SourceResource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269239)

<a id="sym-1269310"></a>

## FD3D12Texture::CopyTextureRegion

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 141 · prototype

```
void FD3D12Texture::CopyTextureRegion(FD3D12CommandContext & Context,uint32 DestX,uint32 DestY,uint32 DestZ,FD3D12Texture * SourceTexture,const D3D12_BOX & SourceBox)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269240)

<a id="sym-1269311"></a>

## FD3D12Texture::AliasResources

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 145 · prototype

```
void FD3D12Texture::AliasResources(FD3D12Texture * Texture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269235)

Комментарий исходника

```
Resource aliasing
```

<a id="sym-1269312"></a>

## FD3D12Texture::SetAliasingSource

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 146 · function

```
void FD3D12Texture::SetAliasingSource(FTextureRHIRef & SourceTextureRHI)
```

Выполняет присваивание AliasingSourceTexture из SourceTextureRHI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в AliasingSourceTexture значение SourceTextureRHI
```

<a id="sym-1269313"></a>

## FD3D12Texture::ReuseStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 153 · prototype

```
void FD3D12Texture::ReuseStagingBuffer(TUniquePtr<FD3D12LockedResource> && LockedResource,uint32 Subresource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269236)

Комментарий исходника

```
Staging buffer reuse
```

<a id="sym-1269314"></a>

## FD3D12Texture::GetRenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 187 · function

```
FD3D12RenderTargetView * FD3D12Texture::GetRenderTargetView(int32 MipIndex,int32 ArraySliceIndex) const
```

AST · строки 187–208

```
189 Объявляет — int32 ArrayIndex = MipIndex;
191 Если (bCreatedRTVsPerSlice)
193   Вызывает check(ArraySliceIndex >= 0)
194   Записывает в ArrayIndex значение MipIndex * RTVArraySizePerMip + ArraySliceIndex
195   Вызывает check(ArrayIndex < RenderTargetViews.Num())
197 Иначе
200   Вызывает check(ArraySliceIndex == -1 || ArraySliceIndex == 0)
203 Если (ArrayIndex < RenderTargetViews.Num())
205   Возвращает RenderTargetViews[ArrayIndex].Get()
207 Возвращает 0
```

<a id="sym-1269315"></a>

## FD3D12BackBufferReferenceTexture2D::FD3D12BackBufferReferenceTexture2D

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 222 · function

```
FD3D12BackBufferReferenceTexture2D::FD3D12BackBufferReferenceTexture2D(const FRHITextureCreateDesc & InDesc,FD3D12Viewport * InViewPort,FD3D12Device * InDevice)
```

AST · строки 222–226

```
223 Инициализирует — : FD3D12Texture(InDesc, InDevice) , Viewport(InViewPort)
225 Пустое тело функции.
```

<a id="sym-1269316"></a>

## FD3D12BackBufferReferenceTexture2D::GetViewPort

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 228 · function

```
FD3D12Viewport * FD3D12BackBufferReferenceTexture2D::GetViewPort() const
```

AST · строки 228–228

```
228 Возвращает Viewport
```

<a id="sym-1269317"></a>

## FD3D12BackBufferReferenceTexture2D::GetBackBufferTexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 230 · prototype

```
FRHITexture * FD3D12BackBufferReferenceTexture2D::GetBackBufferTexture() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269274)

<a id="sym-1269318"></a>

## FD3D12BackBufferReferenceTexture2D::GetDefaultBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 231 · prototype

```
FRHIDescriptorHandle FD3D12BackBufferReferenceTexture2D::GetDefaultBindlessHandle() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269275)

<a id="sym-1269319"></a>

## FD3D12BackBufferReferenceTexture2D::GetTextureBaseRHI

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 234 · function

```
void * FD3D12BackBufferReferenceTexture2D::GetTextureBaseRHI()
```

AST · строки 234–234

```
234 Возвращает (void*)GetBackBufferTexture()
```

<a id="sym-1269320"></a>

## GetD3D12TextureFromRHITexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 242 · function

```
FD3D12Texture * GetD3D12TextureFromRHITexture(FRHITexture * Texture)
```

Границы Ctags · строки 242–253

```
244 Если (!Texture)
246   Возвращает NULL
249 Объявляет — FRHITexture* RHITexture = Texture;
250 Операция — FD3D12Texture* Result((FD3D12Texture*)RHITexture->GetTextureBaseRHI())
252 Возвращает Result
```

<a id="sym-1269321"></a>

## GetD3D12TextureFromRHITexture

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 255 · function

```
FD3D12Texture * GetD3D12TextureFromRHITexture(FRHITexture * Texture,uint32 GPUIndex)
```

Границы Ctags · строки 255–268

```
257 Объявляет — FD3D12Texture* Result = GetD3D12TextureFromRHITexture(Texture);
258 Если (Result != nullptr)
260   Записывает в Result значение Result->GetLinkedObject(GPUIndex)
261   Вызывает check(Result)
262   Возвращает Result
264 Иначе
266   Возвращает Result
```

<a id="sym-1269322"></a>

## FD3D12TextureStats::UpdateD3D12TextureStats

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 276 · prototype

```
void FD3D12TextureStats::UpdateD3D12TextureStats(FD3D12Texture & Texture,const FD3D12ResourceDesc & ResourceDesc,const FRHITextureDesc & TextureDesc,uint64 TextureSize,bool bNewTexture,bool bAllocating)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269189)

Комментарий исходника

```
Note: This function can be called from many different threads
@param TextureSize >0 to allocate, <0 to deallocate
@param b3D true:3D, false:2D or cube map
@param bStreamable true:Streamable, false:not streamable
```

<a id="sym-1269323"></a>

## FD3D12TextureStats::D3D12TextureAllocated

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 278 · prototype

```
void FD3D12TextureStats::D3D12TextureAllocated(FD3D12Texture & Texture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269190)

<a id="sym-1269324"></a>

## FD3D12TextureStats::D3D12TextureDeleted

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 279 · prototype

```
void FD3D12TextureStats::D3D12TextureDeleted(FD3D12Texture & Texture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269191)

<a id="sym-1269325"></a>

## UE::D3D12RHI::TextureUtils::FillClearValue

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 285 · prototype

```
D3D12_CLEAR_VALUE * UE::D3D12RHI::TextureUtils::FillClearValue(D3D12_CLEAR_VALUE & ClearValue,const FD3D12ResourceDesc & ResourceDesc,const FRHITextureDesc & TextureDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269200)

Комментарий исходника

```
Fills in the ClearValue argument based on the ResourceDesc and CreateDesc flags.
```

<a id="sym-1269326"></a>

## UE::D3D12RHI::TextureUtils::ReconcileInitialState

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 287 · prototype

```
void UE::D3D12RHI::TextureUtils::ReconcileInitialState(FRHICommandListBase & RHICmdList,FD3D12Texture * Texture,ED3D12Access CurrentD3D12Access,ED3D12Access NeededD3D12Access,bool bNeedsDiscard)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269204)

<a id="sym-1269327"></a>

## UE::D3D12RHI::TextureUtils::CalculateResourceSize

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 289 · prototype

```
uint64 UE::D3D12RHI::TextureUtils::CalculateResourceSize(FD3D12Texture * Texture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269208)

<a id="sym-1269328"></a>

## UE::D3D12RHI::TextureUtils::CopyBulkData

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 290 · prototype

```
void UE::D3D12RHI::TextureUtils::CopyBulkData(void * UploadMemory,uint64 UploadMemorySize,FD3D12Texture * Texture,FResourceBulkDataInterface * BulkData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269209)

<a id="sym-1269329"></a>

## UE::D3D12RHI::TextureUtils::GetInitializerSubresourceFootprint

Source/Runtime/D3D12RHI/Private/D3D12Texture.h, строка 291 · prototype

```
D3D12_PLACED_SUBRESOURCE_FOOTPRINT UE::D3D12RHI::TextureUtils::GetInitializerSubresourceFootprint(FD3D12Texture * Texture,uint32 Subresource,uint32 & NumRows)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269210)

<a id="sym-1269330"></a>

## FD3D12RHITextureReference::FD3D12RHITextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 5 · function

```
FD3D12RHITextureReference::FD3D12RHITextureReference(FD3D12Device * InDevice,FD3D12Texture * InReferencedTexture,FD3D12RHITextureReference * FirstLinkedObject)
```

AST · строки 5–24

```
6 Инициализирует — : FD3D12DeviceChild(InDevice) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , FRHITextureReference(InReferencedTexture, FirstLinkedObject ? FirstLinkedObject->BindlessHandle : InDevice->GetBindlessDescriptorAllocator().AllocateDescriptor(ERHIDescriptorType::TextureSRV)) #else , FRHITextureReference(InReferencedTexture)
13 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
14   Если (BindlessHandle.IsValid())
16     Вызывает InReferencedTexture->AddRenameListener(this)
18     Объявляет — FD3D12ShaderResourceView* View = InReferencedTexture->GetShaderResourceView();
19     Записывает в ReferencedDescriptorVersion значение View->GetOfflineCpuHandle().GetVersion()
21     Вызывает InDevice->GetBindlessDescriptorManager().InitializeDescriptor(BindlessHandle, View)
```

<a id="sym-1269331"></a>

## FD3D12RHITextureReference::~FD3D12RHITextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 26 · function

```
FD3D12RHITextureReference::~FD3D12RHITextureReference()
```

AST · строки 26–42

```
28 Вызывает check(!HasListeners())
30 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
31   Если (BindlessHandle.IsValid())
33     Вызывает FD3D12DynamicRHI::ResourceCast(GetReferencedTexture())->RemoveRenameListener(this)
36     Если (IsHeadLink())
38       Вызывает GetParentDevice()->GetBindlessDescriptorManager().DeferredFreeFromDestructor(BindlessHandle)
```

<a id="sym-1269332"></a>

## FD3D12RHITextureReference::SwitchToNewTexture

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 44 · function

```
void FD3D12RHITextureReference::SwitchToNewTexture(const FD3D12ContextArray & Contexts,FD3D12Texture * InNewTexture)
```

AST · строки 44–80

```
46 Объявляет — FD3D12Texture* CurrentTexture = FD3D12DynamicRHI::ResourceCast(GetReferencedTexture());
47 Объявляет — FD3D12Texture* NewTexture = InNewTexture ? InNewTexture : FD3D12DynamicRHI::ResourceCast(FRHITextureReference::GetDefaultTexture());
48 Если (CurrentTexture != NewTexture)
50   Вызывает NotifyListeners(Contexts, CurrentTexture, NewTexture)
53 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
54   Если (BindlessHandle.IsValid())
56     Объявляет — FD3D12ShaderResourceView* NewView = NewTexture->GetShaderResourceView();
57     Объявляет — const FD3D12OfflineDescriptor NewViewDescriptor = NewView->GetOfflineCpuHandle();
59     Если (CurrentTexture != NewTexture)
61       Если (CurrentTexture)
63         Вызывает CurrentTexture->RemoveRenameListener(this)
66       Вызывает NewTexture->AddRenameListener(this)
68       Вызывает GetParentDevice()->GetBindlessDescriptorManager().UpdateDescriptor(Contexts, BindlessHandle, NewView)
70     Иначе
70       Если (NewViewDescriptor.GetVersion() != ReferencedDescriptorVersion)
72         Вызывает GetParentDevice()->GetBindlessDescriptorManager().UpdateDescriptor(Contexts, BindlessHandle, NewView)
75     Записывает в ReferencedDescriptorVersion значение NewViewDescriptor.GetVersion()
79 Вызывает SetReferencedTexture(InNewTexture)
```

<a id="sym-1269333"></a>

## FD3D12RHITextureReference::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 83 · function

```
void FD3D12RHITextureReference::ResourceRenamed(const FD3D12ContextArray & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 83–95

```
85 Если (ensure(BindlessHandle.IsValid()))
87   Объявляет — FD3D12Texture* RenamedTexture = static_cast<FD3D12Texture*>(InRenamedResource);
88   Вызывает checkSlow(RenamedTexture == ReferencedTexture)
90   Объявляет — FD3D12ShaderResourceView* RenamedTextureView = RenamedTexture->GetShaderResourceView();
91   Записывает в ReferencedDescriptorVersion значение RenamedTextureView->GetOfflineCpuHandle().GetVersion()
93   Вызывает GetParentDevice()->GetBindlessDescriptorManager().UpdateDescriptor(Contexts, BindlessHandle, RenamedTextureView)
```

<a id="sym-1269334"></a>

## FD3D12DynamicRHI::RHICreateTextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 98 · function

```
FTextureReferenceRHIRef FD3D12DynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

AST · строки 98–107

```
100 Объявляет — FRHITexture* ReferencedTexture = InReferencedTexture ? InReferencedTexture : FRHITextureReference::GetDefaultTexture();
102 Объявляет — FD3D12Adapter* Adapter = &GetAdapter();
103 Возвращает Adapter->CreateLinkedObject<FD3D12RHITextureReference>(FRHIGPUMask::All(), [ReferencedTexture](FD3D12Device* Device, FD3D12RHITextureReference* FirstLinkedObject) { return new FD3D12RHITextureReference(Device, ResourceCast(ReferencedTexture, Device->GetGPUIndex()), FirstLinkedObject); })
```

<a id="sym-1269335"></a>

## FD3D12DynamicRHI::RHICreateTextureReference::__anon899b98e10102

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 104 · function

```
FD3D12DynamicRHI::RHICreateTextureReference::__anon899b98e10102(FD3D12Device* Device, FD3D12RHITextureReference* FirstLinkedObject)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [ReferencedTexture]
105 Возвращает new FD3D12RHITextureReference(Device, ResourceCast(ReferencedTexture, Device->GetGPUIndex()), FirstLinkedObject)
```

<a id="sym-1269336"></a>

## FD3D12DynamicRHI::RHIUpdateTextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 109 · function

```
void FD3D12DynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * InTextureReference,FRHITexture * InNewTexture)
```

AST · строки 109–124

```
113 Объявляет — TRefCountPtr<FD3D12RHITextureReference> TextureReferenceRef = ResourceCast(InTextureReference);
114 Объявляет — FD3D12Texture* NewTexture = ResourceCast(InNewTexture ? InNewTexture : FRHITextureReference::GetDefaultTexture());
116 Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FD3D12DynamicRHI::RHIUpdateTextureReference"), [TextureReference = MoveTemp(TextureReferenceRef), NewTexture](const FD3D12ContextArray& Contexts) { for (TD3D12DualLinkedObjectIterator<FD3D12RHITextureReference, FD3D12Texture> It(TextureReference.GetReference(), NewTexture); It; ++It) { It.GetFirst()->SwitchToNewTexture(Contexts, It.GetSecond()); } })
```

<a id="sym-1269337"></a>

## FD3D12DynamicRHI::RHIUpdateTextureReference::__anon899b98e10202

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.cpp, строка 118 · function

```
FD3D12DynamicRHI::RHIUpdateTextureReference::__anon899b98e10202(const FD3D12ContextArray& Contexts)
```

Лямбда AST · строки 118–123

```
117 Захват лямбды — [TextureReference = MoveTemp(TextureReferenceRef), NewTexture]
119 Цикл — for (TD3D12DualLinkedObjectIterator<FD3D12RHITextureReference, FD3D12Texture> It(TextureReference.GetReference(), NewTexture); It; ++It)
121   Вызывает It.GetFirst()->SwitchToNewTexture(Contexts, It.GetSecond())
```

<a id="sym-1269338"></a>

## FD3D12TextureReferenceReplaceListener::TextureReplaced

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 13 · prototype

```
void FD3D12TextureReferenceReplaceListener::TextureReplaced(FD3D12ContextArray const & Contexts,FD3D12RHITextureReference * TextureReference,FD3D12Texture * CurrentTexture,FD3D12Texture * NewTexture)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269339"></a>

## FD3D12RHITextureReference::FD3D12RHITextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 22 · prototype

```
FD3D12RHITextureReference::FD3D12RHITextureReference()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1269340"></a>

## FD3D12RHITextureReference::FD3D12RHITextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 23 · prototype

```
FD3D12RHITextureReference::FD3D12RHITextureReference(FD3D12Device * InDevice,FD3D12Texture * InReferencedTexture,FD3D12RHITextureReference * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269330)

<a id="sym-1269341"></a>

## FD3D12RHITextureReference::~FD3D12RHITextureReference

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 24 · prototype

```
FD3D12RHITextureReference::~FD3D12RHITextureReference()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269331)

<a id="sym-1269342"></a>

## FD3D12RHITextureReference::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 28 · prototype

```
void FD3D12RHITextureReference::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

Комментарий исходника

```
FD3D12ShaderResourceRenameListener
```

<a id="sym-1269343"></a>

## FD3D12RHITextureReference::SwitchToNewTexture

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 31 · prototype

```
void FD3D12RHITextureReference::SwitchToNewTexture(FD3D12ContextArray const & Contexts,FD3D12Texture * InNewTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269344"></a>

## FD3D12RHITextureReference::AddReplaceListener

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 37 · function

```
void FD3D12RHITextureReference::AddReplaceListener(FD3D12TextureReferenceReplaceListener * InListener)
```

AST · строки 37–42

```
39 Объявляет — FScopeLock Lock(&TextureReplaceListenersCS);
40 Вызывает check(!TextureReplaceListeners.Contains(InListener))
41 Вызывает TextureReplaceListeners.Add(InListener)
```

<a id="sym-1269345"></a>

## FD3D12RHITextureReference::RemoveReplaceListener

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 44 · function

```
void FD3D12RHITextureReference::RemoveReplaceListener(FD3D12TextureReferenceReplaceListener * InListener)
```

AST · строки 44–50

```
46 Объявляет — FScopeLock Lock(&TextureReplaceListenersCS);
47 Объявляет — uint32 Removed = TextureReplaceListeners.Remove(InListener);
49 Вызывает checkf(Removed == 1, TEXT("Should have exactly one registered listener during remove (same listener shouldn't registered twice and we shouldn't call this if not registered"))
```

<a id="sym-1269346"></a>

## FD3D12RHITextureReference::HasListeners

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 54 · function

```
bool FD3D12RHITextureReference::HasListeners() const
```

AST · строки 54–58

```
56 Объявляет — FScopeLock Lock(&TextureReplaceListenersCS);
57 Возвращает TextureReplaceListeners.Num() != 0
```

<a id="sym-1269347"></a>

## FD3D12RHITextureReference::NotifyListeners

Source/Runtime/D3D12RHI/Private/D3D12TextureReference.h, строка 60 · function

```
void FD3D12RHITextureReference::NotifyListeners(FD3D12ContextArray const & Contexts,FD3D12Texture * CurrentTexture,FD3D12Texture * NewTexture)
```

AST · строки 60–67

```
62 Объявляет — FScopeLock Lock(&TextureReplaceListenersCS);
63 Перебор — for (FD3D12TextureReferenceReplaceListener* ReplaceListener : TextureReplaceListeners)
65   Вызывает ReplaceListener->TextureReplaced(Contexts, this, CurrentTexture, NewTexture)
```

<a id="sym-1269348"></a>

## RenderTracing::D3D12::UE_TRACE_EVENT_FIELD

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 48 · function

```
SyncPointOp RenderTracing::D3D12::UE_TRACE_EVENT_FIELD(uint64,PayloadID)
```

Границы Ctags · строки 48–145

```
138 Выбор ветви — switch (Queue.QueueType)
140   Ветка ED3D12QueueType::Direct
140     Возвращает 0
141   Ветка ED3D12QueueType::Async
141     Возвращает 1
142   Ветка ED3D12QueueType::Copy
142     Возвращает 2
143   Ветка default
143     Вызывает checkNoEntry()
143     Возвращает 0
```

<a id="sym-1269349"></a>

## RenderTracing::D3D12::AssociateContext

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 147 · function

```
void RenderTracing::D3D12::AssociateContext(const FD3D12ContextCommon * D3D12Context,const IRHIComputeContext * RHIContext)
```

AST · строки 147–157

```
149 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
151   Завершает вызов без значения
154 Операция — RENDER_TRACE_LOG(AssociateContext) << RENDER_TRACE_VALUE(AssociateContext, PlatformContextID, reinterpret_cast<uintptr_t>(D3D12Context)) << RENDER_TRACE_VALUE(AssociateContext, RHIContextID, reinterpret_cast<uintptr_t>(RHIContext))
```

<a id="sym-1269350"></a>

## RenderTracing::D3D12::PayloadCreated

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 159 · function

```
void RenderTracing::D3D12::PayloadCreated(const FD3D12Payload * Payload,const FD3D12Queue & Queue)
```

AST · строки 159–169

```
161 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
163   Завершает вызов без значения
166 Операция — RENDER_TRACE_LOG(PayloadCreated) << RENDER_TRACE_VALUE(PayloadCreated, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(PayloadCreated, Queue, GetRenderTraceQueueIndex(Queue))
```

<a id="sym-1269351"></a>

## RenderTracing::D3D12::AddPayload

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 171 · function

```
void RenderTracing::D3D12::AddPayload(const FD3D12ContextCommon * D3D12Context,const FD3D12Payload * Payload)
```

AST · строки 171–181

```
173 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
175   Завершает вызов без значения
178 Операция — RENDER_TRACE_LOG(AddPayload) << RENDER_TRACE_VALUE(AddPayload, PlatformContextID, reinterpret_cast<uintptr_t>(D3D12Context)) << RENDER_TRACE_VALUE(AddPayload, PayloadID, reinterpret_cast<uintptr_t>(Payload))
```

<a id="sym-1269352"></a>

## RenderTracing::D3D12::CommandListOp

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 183 · function

```
void RenderTracing::D3D12::CommandListOp(const FD3D12Payload * Payload,const ID3D12CommandList * D3D12CmdList,ECommandListOpType OpType)
```

AST · строки 183–194

```
185 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
187   Завершает вызов без значения
190 Операция — RENDER_TRACE_LOG(CommandListOp) << RENDER_TRACE_VALUE(CommandListOp, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(CommandListOp, PlatformCmdListID, reinterpret_cast<uintptr_t>(D3D12CmdList)) << RENDER_TRACE_VALUE(CommandListOp, Op, OpType)
```

<a id="sym-1269353"></a>

## RenderTracing::D3D12::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 196 · function

```
void RenderTracing::D3D12::OpenCommandList(const FD3D12Payload * Payload,const ID3D12CommandList * D3D12CmdList)
```

Передаёт управление CommandListOp с аргументами Payload, D3D12CmdList, CommandListOp_Open. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает CommandListOp(Payload, D3D12CmdList, CommandListOp_Open)
```

<a id="sym-1269354"></a>

## RenderTracing::D3D12::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 201 · function

```
void RenderTracing::D3D12::CloseCommandList(const FD3D12Payload * Payload,const ID3D12CommandList * D3D12CmdList)
```

Передаёт управление CommandListOp с аргументами Payload, D3D12CmdList, CommandListOp_Close. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает CommandListOp(Payload, D3D12CmdList, CommandListOp_Close)
```

<a id="sym-1269355"></a>

## RenderTracing::D3D12::SyncPointOp

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 206 · function

```
void RenderTracing::D3D12::SyncPointOp(const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint,EFenceOpType OpType)
```

AST · строки 206–218

```
208 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
210   Завершает вызов без значения
213 Операция — RENDER_TRACE_LOG(SyncPointOp) << RENDER_TRACE_VALUE(SyncPointOp, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SyncPointOp, SyncPointID, reinterpret_cast<uintptr_t>(SyncPoint)) << RENDER_TRACE_VALUE(SyncPointOp, SyncPointType, static_cast<uint8>(SyncPoint->GetType())) << RENDER_TRACE_VALUE(SyncPointOp, Op, OpType)
```

<a id="sym-1269356"></a>

## RenderTracing::D3D12::WaitSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 220 · function

```
void RenderTracing::D3D12::WaitSyncPoint(const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint)
```

Передаёт управление SyncPointOp с аргументами Payload, SyncPoint, FenceOp_Wait. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает SyncPointOp(Payload, SyncPoint, FenceOp_Wait)
```

<a id="sym-1269357"></a>

## RenderTracing::D3D12::SignalSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 225 · function

```
void RenderTracing::D3D12::SignalSyncPoint(const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint)
```

Передаёт управление SyncPointOp с аргументами Payload, SyncPoint, FenceOp_Signal. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает SyncPointOp(Payload, SyncPoint, FenceOp_Signal)
```

<a id="sym-1269358"></a>

## RenderTracing::D3D12::ManualFenceOp

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 230 · function

```
void RenderTracing::D3D12::ManualFenceOp(const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value,EFenceOpType OpType)
```

AST · строки 230–242

```
232 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
234   Завершает вызов без значения
237 Операция — RENDER_TRACE_LOG(ManualFenceOp) << RENDER_TRACE_VALUE(ManualFenceOp, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(ManualFenceOp, FenceID, reinterpret_cast<uintptr_t>(Fence)) << RENDER_TRACE_VALUE(ManualFenceOp, FenceVal, Value) << RENDER_TRACE_VALUE(ManualFenceOp, Op, OpType)
```

<a id="sym-1269359"></a>

## RenderTracing::D3D12::WaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 244 · function

```
void RenderTracing::D3D12::WaitManualFence(const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value)
```

Передаёт управление ManualFenceOp с аргументами Payload, Fence, Value, FenceOp_Wait. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает ManualFenceOp(Payload, Fence, Value, FenceOp_Wait)
```

<a id="sym-1269360"></a>

## RenderTracing::D3D12::SignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 249 · function

```
void RenderTracing::D3D12::SignalManualFence(const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value)
```

Передаёт управление ManualFenceOp с аргументами Payload, Fence, Value, FenceOp_Signal. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает ManualFenceOp(Payload, Fence, Value, FenceOp_Signal)
```

<a id="sym-1269361"></a>

## RenderTracing::D3D12::ProcessSubmissionQueueEnter

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 254 · function

```
void RenderTracing::D3D12::ProcessSubmissionQueueEnter()
```

AST · строки 254–262

```
256 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
258   Завершает вызов без значения
261 Вызывает RENDER_TRACE_LOG(ProcessSubmissionQueueEnter)
```

<a id="sym-1269362"></a>

## RenderTracing::D3D12::SubmitYieldOnUnresolvedSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 264 · function

```
void RenderTracing::D3D12::SubmitYieldOnUnresolvedSyncPoint(const FD3D12Queue & Queue,const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint)
```

AST · строки 264–275

```
266 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
268   Завершает вызов без значения
271 Операция — RENDER_TRACE_LOG(SubmitYieldOnUnresolvedSyncPoint) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedSyncPoint, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedSyncPoint, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedSyncPoint, SyncPointID, reinterpret_cast<uintptr_t>(SyncPoint))
```

<a id="sym-1269363"></a>

## RenderTracing::D3D12::SubmitYieldOnUnresolvedManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 277 · function

```
void RenderTracing::D3D12::SubmitYieldOnUnresolvedManualFence(const FD3D12Queue & Queue,const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value)
```

AST · строки 277–289

```
279 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
281   Завершает вызов без значения
284 Операция — RENDER_TRACE_LOG(SubmitYieldOnUnresolvedManualFence) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedManualFence, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedManualFence, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedManualFence, FenceID, reinterpret_cast<uintptr_t>(Fence)) << RENDER_TRACE_VALUE(SubmitYieldOnUnresolvedManualFence, FenceValue, Value)
```

<a id="sym-1269364"></a>

## RenderTracing::D3D12::SubmitWaitQueueFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 291 · function

```
void RenderTracing::D3D12::SubmitWaitQueueFence(const FD3D12Payload * Payload,const FD3D12Queue & ExecutingQueue,const FD3D12Queue & WaitOnQueue,uint64 Value)
```

AST · строки 291–303

```
293 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
295   Завершает вызов без значения
298 Операция — RENDER_TRACE_LOG(SubmitWaitQueueFence) << RENDER_TRACE_VALUE(SubmitWaitQueueFence, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitWaitQueueFence, ExecutingQueue, GetRenderTraceQueueIndex(ExecutingQueue)) << RENDER_TRACE_VALUE(SubmitWaitQueueFence, WaitOnQueue, GetRenderTraceQueueIndex(WaitOnQueue)) << RENDER_TRACE_VALUE(SubmitWaitQueueFence, Value, Value)
```

<a id="sym-1269365"></a>

## RenderTracing::D3D12::SubmitWaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 305 · function

```
void RenderTracing::D3D12::SubmitWaitManualFence(const FD3D12Payload * Payload,const FD3D12Queue & ExecutingQueue,const ID3D12Fence * Fence,uint64 Value)
```

AST · строки 305–317

```
307 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
309   Завершает вызов без значения
312 Операция — RENDER_TRACE_LOG(SubmitWaitManualFence) << RENDER_TRACE_VALUE(SubmitWaitManualFence, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitWaitManualFence, ExecutingQueue, GetRenderTraceQueueIndex(ExecutingQueue)) << RENDER_TRACE_VALUE(SubmitWaitManualFence, FenceID, reinterpret_cast<uintptr_t>(Fence)) << RENDER_TRACE_VALUE(SubmitWaitManualFence, Value, Value)
```

<a id="sym-1269366"></a>

## RenderTracing::D3D12::SubmitPlatformCommandLists

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 319 · function

```
void RenderTracing::D3D12::SubmitPlatformCommandLists(const FD3D12Queue & Queue,TConstArrayView<FD3D12Payload * > Payloads,TConstArrayView<ID3D12CommandList * > CmdLists)
```

AST · строки 319–330

```
321 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
323   Завершает вызов без значения
326 Операция — RENDER_TRACE_LOG(SubmitPlatformCommandLists) << RENDER_TRACE_VALUE(SubmitPlatformCommandLists, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_ARRAY_VALUE(SubmitPlatformCommandLists, PayloadIDs, Payloads, uint64) << RENDER_TRACE_ARRAY_VALUE(SubmitPlatformCommandLists, PlatformCmdListIDs, CmdLists, uint64)
```

<a id="sym-1269367"></a>

## RenderTracing::D3D12::SubmitSignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 332 · function

```
void RenderTracing::D3D12::SubmitSignalManualFence(const FD3D12Payload * Payload,const FD3D12Queue & Queue,const ID3D12Fence * Fence,uint64 Value)
```

AST · строки 332–344

```
334 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
336   Завершает вызов без значения
339 Операция — RENDER_TRACE_LOG(SubmitSignalManualFence) << RENDER_TRACE_VALUE(SubmitSignalManualFence, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitSignalManualFence, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_VALUE(SubmitSignalManualFence, FenceID, reinterpret_cast<uintptr_t>(Fence)) << RENDER_TRACE_VALUE(SubmitSignalManualFence, Value, Value)
```

<a id="sym-1269368"></a>

## RenderTracing::D3D12::SubmitSignalQueueFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 346 · function

```
void RenderTracing::D3D12::SubmitSignalQueueFence(const FD3D12Payload * Payload,const FD3D12Queue & Queue,uint64 Value)
```

AST · строки 346–357

```
348 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
350   Завершает вызов без значения
353 Операция — RENDER_TRACE_LOG(SubmitSignalQueueFence) << RENDER_TRACE_VALUE(SubmitSignalQueueFence, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitSignalQueueFence, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_VALUE(SubmitSignalQueueFence, Value, Value)
```

<a id="sym-1269369"></a>

## RenderTracing::D3D12::SubmitResolveSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 359 · function

```
void RenderTracing::D3D12::SubmitResolveSyncPoint(const FD3D12Queue & Queue,const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint,uint64 Value)
```

AST · строки 359–371

```
361 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
363   Завершает вызов без значения
366 Операция — RENDER_TRACE_LOG(SubmitResolveSyncPoint) << RENDER_TRACE_VALUE(SubmitResolveSyncPoint, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_VALUE(SubmitResolveSyncPoint, PayloadID, reinterpret_cast<uintptr_t>(Payload)) << RENDER_TRACE_VALUE(SubmitResolveSyncPoint, SyncPointID, reinterpret_cast<uintptr_t>(SyncPoint)) << RENDER_TRACE_VALUE(SubmitResolveSyncPoint, Value, Value)
```

<a id="sym-1269370"></a>

## RenderTracing::D3D12::ProcessSubmissionQueueExit

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 373 · function

```
void RenderTracing::D3D12::ProcessSubmissionQueueExit(uint8 Status)
```

AST · строки 373–382

```
375 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
377   Завершает вызов без значения
380 Операция — RENDER_TRACE_LOG(ProcessSubmissionQueueExit) << RENDER_TRACE_VALUE(ProcessSubmissionQueueExit, Status, Status)
```

<a id="sym-1269371"></a>

## RenderTracing::D3D12::ProcessInterruptQueueEnter

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 384 · function

```
void RenderTracing::D3D12::ProcessInterruptQueueEnter()
```

AST · строки 384–392

```
386 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
388   Завершает вызов без значения
391 Вызывает RENDER_TRACE_LOG(ProcessInterruptQueueEnter)
```

<a id="sym-1269372"></a>

## RenderTracing::D3D12::InterruptQueueFenceSignaled

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 394 · function

```
void RenderTracing::D3D12::InterruptQueueFenceSignaled(const FD3D12Queue & Queue,FD3D12Payload * PendingPayload,uint64 CurrentFenceValue,uint64 LastCPUSignaledFenceValue)
```

AST · строки 394–406

```
396 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
398   Завершает вызов без значения
401 Операция — RENDER_TRACE_LOG(InterruptQueueFenceSignaled) << RENDER_TRACE_VALUE(InterruptQueueFenceSignaled, Queue, GetRenderTraceQueueIndex(Queue)) << RENDER_TRACE_VALUE(InterruptQueueFenceSignaled, PendingPayloadID, reinterpret_cast<uintptr_t>(PendingPayload)) << RENDER_TRACE_VALUE(InterruptQueueFenceSignaled, CurrentFenceValue, CurrentFenceValue) << RENDER_TRACE_VALUE(InterruptQueueFenceSignaled, LastCPUSignaledFenceValue, LastCPUSignaledFenceValue)
```

<a id="sym-1269373"></a>

## RenderTracing::D3D12::ProcessInterruptQueueExit

Source/Runtime/D3D12RHI/Private/D3D12Tracing.cpp, строка 408 · function

```
void RenderTracing::D3D12::ProcessInterruptQueueExit(uint8 Status)
```

AST · строки 408–417

```
410 Если (!IsEnabled(ERenderTracingChannels::RHISubmission))
412   Завершает вызов без значения
415 Операция — RENDER_TRACE_LOG(ProcessInterruptQueueExit) << RENDER_TRACE_VALUE(ProcessInterruptQueueExit, Status, Status)
```

<a id="sym-1269374"></a>

## RenderTracing::D3D12::AssociateContext

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 20 · prototype

```
void RenderTracing::D3D12::AssociateContext(const FD3D12ContextCommon * D3D12Context,const IRHIComputeContext * RHIContext)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269349)

<a id="sym-1269375"></a>

## RenderTracing::D3D12::PayloadCreated

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 21 · prototype

```
void RenderTracing::D3D12::PayloadCreated(const FD3D12Payload * Payload,const FD3D12Queue & Queue)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269350)

<a id="sym-1269376"></a>

## RenderTracing::D3D12::AddPayload

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 22 · prototype

```
void RenderTracing::D3D12::AddPayload(const FD3D12ContextCommon * D3D12Context,const FD3D12Payload * Payload)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269351)

<a id="sym-1269377"></a>

## RenderTracing::D3D12::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 23 · prototype

```
void RenderTracing::D3D12::OpenCommandList(const FD3D12Payload * Payload,const ID3D12CommandList * D3D12CmdList)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269353)

<a id="sym-1269378"></a>

## RenderTracing::D3D12::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 24 · prototype

```
void RenderTracing::D3D12::CloseCommandList(const FD3D12Payload * Payload,const ID3D12CommandList * D3D12CmdList)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269354)

<a id="sym-1269379"></a>

## RenderTracing::D3D12::WaitSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 25 · prototype

```
void RenderTracing::D3D12::WaitSyncPoint(const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269356)

<a id="sym-1269380"></a>

## RenderTracing::D3D12::SignalSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 26 · prototype

```
void RenderTracing::D3D12::SignalSyncPoint(const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269357)

<a id="sym-1269381"></a>

## RenderTracing::D3D12::WaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 27 · prototype

```
void RenderTracing::D3D12::WaitManualFence(const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269359)

<a id="sym-1269382"></a>

## RenderTracing::D3D12::SignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 28 · prototype

```
void RenderTracing::D3D12::SignalManualFence(const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269360)

<a id="sym-1269383"></a>

## RenderTracing::D3D12::ProcessSubmissionQueueEnter

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 30 · prototype

```
void RenderTracing::D3D12::ProcessSubmissionQueueEnter()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269361)

<a id="sym-1269384"></a>

## RenderTracing::D3D12::SubmitYieldOnUnresolvedSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 31 · prototype

```
void RenderTracing::D3D12::SubmitYieldOnUnresolvedSyncPoint(const FD3D12Queue & Queue,const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269362)

<a id="sym-1269385"></a>

## RenderTracing::D3D12::SubmitYieldOnUnresolvedManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 32 · prototype

```
void RenderTracing::D3D12::SubmitYieldOnUnresolvedManualFence(const FD3D12Queue & Queue,const FD3D12Payload * Payload,const ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269363)

<a id="sym-1269386"></a>

## RenderTracing::D3D12::SubmitWaitQueueFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 33 · prototype

```
void RenderTracing::D3D12::SubmitWaitQueueFence(const FD3D12Payload * Payload,const FD3D12Queue & ExecutingQueue,const FD3D12Queue & WaitOnQueue,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269364)

<a id="sym-1269387"></a>

## RenderTracing::D3D12::SubmitWaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 34 · prototype

```
void RenderTracing::D3D12::SubmitWaitManualFence(const FD3D12Payload * Payload,const FD3D12Queue & ExecutingQueue,const ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269365)

<a id="sym-1269388"></a>

## RenderTracing::D3D12::SubmitPlatformCommandLists

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 35 · prototype

```
void RenderTracing::D3D12::SubmitPlatformCommandLists(const FD3D12Queue & Queue,TConstArrayView<FD3D12Payload * > Payloads,TConstArrayView<ID3D12CommandList * > CmdLists)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269366)

<a id="sym-1269389"></a>

## RenderTracing::D3D12::SubmitSignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 36 · prototype

```
void RenderTracing::D3D12::SubmitSignalManualFence(const FD3D12Payload * Payload,const FD3D12Queue & Queue,const ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269367)

<a id="sym-1269390"></a>

## RenderTracing::D3D12::SubmitSignalQueueFence

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 37 · prototype

```
void RenderTracing::D3D12::SubmitSignalQueueFence(const FD3D12Payload * Payload,const FD3D12Queue & Queue,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269368)

<a id="sym-1269391"></a>

## RenderTracing::D3D12::SubmitResolveSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 38 · prototype

```
void RenderTracing::D3D12::SubmitResolveSyncPoint(const FD3D12Queue & Queue,const FD3D12Payload * Payload,const FD3D12SyncPoint * SyncPoint,uint64 Value)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269369)

<a id="sym-1269392"></a>

## RenderTracing::D3D12::ProcessSubmissionQueueExit

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 39 · prototype

```
void RenderTracing::D3D12::ProcessSubmissionQueueExit(uint8 Status)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269370)

<a id="sym-1269393"></a>

## RenderTracing::D3D12::ProcessInterruptQueueEnter

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 41 · prototype

```
void RenderTracing::D3D12::ProcessInterruptQueueEnter()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269371)

<a id="sym-1269394"></a>

## RenderTracing::D3D12::InterruptQueueFenceSignaled

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 42 · prototype

```
void RenderTracing::D3D12::InterruptQueueFenceSignaled(const FD3D12Queue & Queue,FD3D12Payload * PendingPayload,uint64 CurrentFenceValue,uint64 LastCPUSignaledFenceValue)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269372)

<a id="sym-1269395"></a>

## RenderTracing::D3D12::ProcessInterruptQueueExit

Source/Runtime/D3D12RHI/Private/D3D12Tracing.h, строка 43 · prototype

```
void RenderTracing::D3D12::ProcessInterruptQueueExit(uint8 Status)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269373)

<a id="sym-1269396"></a>

## FD3D12TransientHeap::FD3D12TransientHeap

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 9 · function

```
FD3D12TransientHeap::FD3D12TransientHeap(const FInitializer & Initializer,FD3D12Adapter * Adapter,FD3D12Device * Device,FRHIGPUMask VisibleNodeMask)
```

AST · строки 9–87

```
10 Инициализирует — : FRHITransientHeap(Initializer)
12 Объявляет — const static FLazyName D3D12TransientHeapName(TEXT("FD3D12TransientHeap"));
13 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(D3D12TransientHeapName, D3D12TransientHeapName, NAME_None)
15 Объявляет — D3D12_HEAP_FLAGS HeapFlags = D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES;
17 Если (Initializer.Flags != ERHITransientHeapFlags::AllowAll)
19   Выбор ветви — switch (Initializer.Flags)
21     Ветка ERHITransientHeapFlags::AllowBuffers
22       Записывает в HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS
23       Выходит из ближайшего цикла или switch — break;
25     Ветка ERHITransientHeapFlags::AllowTextures
26       Записывает в HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES
27       Выходит из ближайшего цикла или switch — break;
29     Ветка ERHITransientHeapFlags::AllowRenderTargets
30       Записывает в HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES
31       Выходит из ближайшего цикла или switch — break;
35 Объявляет — D3D12_HEAP_PROPERTIES HeapProperties = CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_DEFAULT);
36 Записывает в HeapProperties.CreationNodeMask значение FRHIGPUMask::FromIndex(Device->GetGPUIndex()).GetNative()
37 Записывает в HeapProperties.VisibleNodeMask значение VisibleNodeMask.GetNative()
39 Объявляет — D3D12_HEAP_DESC Desc = {};
40 Записывает в Desc.SizeInBytes значение Initializer.Size
41 Записывает в Desc.Properties значение HeapProperties
42 Записывает в Desc.Alignment значение D3D12_DEFAULT_MSAA_RESOURCE_PLACEMENT_ALIGNMENT
43 Записывает в Desc.Flags значение HeapFlags
45 Если (Adapter->IsHeapNotZeroedSupported())
47   Обновляет Desc.Flags операцией |= с FD3D12_HEAP_FLAG_CREATE_NOT_ZEROED
50 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
51   Если (!GD3D12StartResourceResident)
53     Обновляет Desc.Flags операцией |= с D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT
58 Объявляет — ID3D12Heap* D3DHeap = nullptr;
60 Объявляет — ID3D12Device* D3DDevice = Device->GetDevice();
62 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
64 Вызывает VERIFYD3D12RESULT(D3DDevice->CreateHeap(&Desc, IID_PPV_ARGS(&D3DHeap)))
66 Ветка препроцессора — #if PLATFORM_WINDOWS
69   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, D3DHeap, Desc.SizeInBytes, ELLMTag::GraphicsPlatform))
70   Вызывает MemoryTrace_Alloc((uint64)D3DHeap, Desc.SizeInBytes, 0, EMemoryTraceRootHeap::VideoMemory)
72   Объявляет — TRefCountPtr<ID3D12Device5> D3DDevice5;
73   Если (SUCCEEDED(D3DDevice->QueryInterface(IID_PPV_ARGS(D3DDevice5.GetInitReference()))))
75     Вызывает Adapter->SetResidencyPriority(D3DHeap, D3D12_RESIDENCY_PRIORITY_HIGH, Device->GetGPUIndex(), Desc.SizeInBytes)
80 Записывает в Heap значение new FD3D12Heap(Device, VisibleNodeMask)
81 Вызывает Heap->SetHeap(D3DHeap, TEXT("TransientResourceAllocator Backing Heap"), true, true)
82 Вызывает Heap->SetIsTransient(true)
83 Вызывает Heap->BeginTrackingResidency(Desc.SizeInBytes)
85 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12TransientHeaps, Desc.SizeInBytes)
86 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, Desc.SizeInBytes)
```

<a id="sym-1269397"></a>

## FD3D12TransientHeap::~FD3D12TransientHeap

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 89 · function

```
FD3D12TransientHeap::~FD3D12TransientHeap()
```

AST · строки 89–103

```
91 Если (Heap)
93   Объявляет — D3D12_HEAP_DESC Desc = Heap->GetHeapDesc();
94   Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12TransientHeaps, Desc.SizeInBytes)
95   Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, Desc.SizeInBytes)
96   Ветка препроцессора — #if PLATFORM_WINDOWS
97     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Heap->GetHeap()))
98     Вызывает MemoryTrace_Free((uint64)Heap->GetHeap(), EMemoryTraceRootHeap::VideoMemory)
101   Вызывает Heap->DeferDelete()
```

<a id="sym-1269398"></a>

## FD3D12TransientHeapCache::Create

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 105 · function

```
TUniquePtr<FD3D12TransientHeapCache> FD3D12TransientHeapCache::Create(FD3D12Adapter * ParentAdapter)
```

AST · строки 105–113

```
107 Объявляет — FRHITransientHeapCache::FInitializer Initializer = FRHITransientHeapCache::FInitializer::CreateDefault();
110 Записывает в Initializer.bSupportsAllHeapFlags значение ParentAdapter->GetResourceHeapTier() == D3D12_RESOURCE_HEAP_TIER_2
112 Возвращает TUniquePtr<FD3D12TransientHeapCache>(new FD3D12TransientHeapCache(Initializer, ParentAdapter))
```

<a id="sym-1269399"></a>

## FD3D12TransientHeapCache::FD3D12TransientHeapCache

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 115 · function

```
FD3D12TransientHeapCache::FD3D12TransientHeapCache(const FRHITransientHeapCache::FInitializer & Initializer,FD3D12Adapter * ParentAdapter)
```

AST · строки 115–118

```
116 Инициализирует — : FRHITransientHeapCache(Initializer) , FD3D12AdapterChild(ParentAdapter)
118 Пустое тело функции.
```

<a id="sym-1269400"></a>

## FD3D12TransientHeapCache::CreateHeap

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 120 · function

```
FRHITransientHeap * FD3D12TransientHeapCache::CreateHeap(const FRHITransientHeap::FInitializer & HeapInitializer)
```

AST · строки 120–129

```
123 Объявляет — FRHIGPUMask VisibleNodeMask = HeapInitializer.Flags == ERHITransientHeapFlags::AllowNNEBuffers ? FRHIGPUMask::GPU0() : FRHIGPUMask::All();
125 Возвращает GetParentAdapter()->CreateLinkedObject<FD3D12TransientHeap>(VisibleNodeMask, [&](FD3D12Device* Device, FD3D12TransientHeap* FirstLinkedObject) { return new FD3D12TransientHeap(HeapInitializer, GetParentAdapter(), Device, VisibleNodeMask); })
```

<a id="sym-1269401"></a>

## FD3D12TransientHeapCache::CreateHeap::__anon5d1f97e20102

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 126 · function

```
FD3D12TransientHeapCache::CreateHeap::__anon5d1f97e20102(FD3D12Device* Device, FD3D12TransientHeap* FirstLinkedObject)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [&]
127 Возвращает new FD3D12TransientHeap(HeapInitializer, GetParentAdapter(), Device, VisibleNodeMask)
```

<a id="sym-1269402"></a>

## FD3D12TransientResourceHeapAllocator::FD3D12TransientResourceHeapAllocator

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 131 · function

```
FD3D12TransientResourceHeapAllocator::FD3D12TransientResourceHeapAllocator(FD3D12TransientHeapCache & InHeapCache)
```

AST · строки 131–135

```
132 Инициализирует — : FRHITransientResourceHeapAllocator(InHeapCache) , FD3D12AdapterChild(InHeapCache.GetParentAdapter()) , AllocationInfoQueryDevice(GetParentAdapter()->GetDevice(0))
135 Пустое тело функции.
```

<a id="sym-1269403"></a>

## FD3D12TransientResourceHeapAllocator::CreateTexture

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 137 · function

```
FRHITransientTexture * FD3D12TransientResourceHeapAllocator::CreateTexture(const FRHITextureCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 137–162

```
139 Объявляет — FD3D12DynamicRHI* DynamicRHI = FD3D12DynamicRHI::GetD3DRHI();
141 Объявляет — FD3D12ResourceDesc Desc = DynamicRHI->GetResourceDesc(InCreateInfo);
142 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO Info = AllocationInfoQueryDevice->GetResourceAllocationInfo(Desc);
144 Записывает в Info.Alignment значение FMath::Max<uint32>(D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, Info.Alignment)
146 Возвращает CreateTextureInternal(InCreateInfo, InDebugName, Fences, Info.SizeInBytes, Info.Alignment, [&](const FRHITransientHeap::FResourceInitializer& Initializer) { FD3D12TransientHeap& Heap = static_cast<FD3D12TransientHeap&>(Initializer.Heap); return CreateTransientResource<FRHITransientTexture>([DynamicRHI, Adapter = GetParentAdapter(), &Heap, Allocation = Initializer.Allocation, Desc, InCreateInfo, InDebugName] { TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePlacedTexture); FResourceAllocatorAdapter ResourceAllocatorAdapter(Adapter, Heap, Allocation, Desc); FRHITextureCreateDesc CreateDesc(InCreateInfo, ERHIAccess::Discard, InDebugName); FD3D12Texture* Texture = DynamicRHI->CreateD3D12Texture(CreateDesc, &ResourceAllocatorAdapter); return FRHITransientResource::FResourceTaskResult{ Texture, ResourceAllocatorAdapter.GpuVirtualAddress }; }, Initializer.Hash, Info.SizeInBytes, InCreateInfo); })
```

<a id="sym-1269404"></a>

## FD3D12TransientResourceHeapAllocator::CreateTexture::__anon5d1f97e20202

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 148 · function

```
FD3D12TransientResourceHeapAllocator::CreateTexture::__anon5d1f97e20202(const FRHITransientHeap::FResourceInitializer& Initializer)
```

Лямбда AST · строки 148–161

```
147 Захват лямбды — [&]
149 Объявляет — FD3D12TransientHeap& Heap = static_cast<FD3D12TransientHeap&>(Initializer.Heap);
151 Возвращает CreateTransientResource<FRHITransientTexture>([DynamicRHI, Adapter = GetParentAdapter(), &Heap, Allocation = Initializer.Allocation, Desc, InCreateInfo, InDebugName] { TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePlacedTexture); FResourceAllocatorAdapter ResourceAllocatorAdapter(Adapter, Heap, Allocation, Desc); FRHITextureCreateDesc CreateDesc(InCreateInfo, ERHIAccess::Discard, InDebugName); FD3D12Texture* Texture = DynamicRHI->CreateD3D12Texture(CreateDesc, &ResourceAllocatorAdapter); return FRHITransientResource::FResourceTaskResult{ Texture, ResourceAllocatorAdapter.GpuVirtualAddress }; }, Initializer.Hash, Info.SizeInBytes, InCreateInfo)
```

<a id="sym-1269405"></a>

## FD3D12TransientResourceHeapAllocator::CreateTexture::__anon5d1f97e20202::__anon5d1f97e20302

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 152 · function

```
FD3D12TransientResourceHeapAllocator::CreateTexture::__anon5d1f97e20202::__anon5d1f97e20302
```

Лямбда AST · строки 152–160

```
151 Захват лямбды — [DynamicRHI, Adapter = GetParentAdapter(), &Heap, Allocation = Initializer.Allocation, Desc, InCreateInfo, InDebugName]
153 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePlacedTexture)
154 Объявляет — FResourceAllocatorAdapter ResourceAllocatorAdapter(Adapter, Heap, Allocation, Desc);
155 Объявляет — FRHITextureCreateDesc CreateDesc(InCreateInfo, ERHIAccess::Discard, InDebugName);
157 Объявляет — FD3D12Texture* Texture = DynamicRHI->CreateD3D12Texture(CreateDesc, &ResourceAllocatorAdapter);
158 Возвращает FRHITransientResource::FResourceTaskResult{ Texture, ResourceAllocatorAdapter.GpuVirtualAddress }
```

<a id="sym-1269406"></a>

## FD3D12TransientResourceHeapAllocator::FResourceAllocatorAdapter::AllocateResource

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 164 · function

```
void FD3D12TransientResourceHeapAllocator::FResourceAllocatorAdapter::AllocateResource(uint32 GPUIndex,D3D12_HEAP_TYPE,const FD3D12ResourceDesc & InDesc,uint64 InSize,uint32,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

Границы Ctags · строки 164–213

```
178 Ветка препроцессора — #if DO_CHECK
180   Объявляет — CD3DX12_RESOURCE_DESC CreatedDesc(InDesc);
181   Объявляет — CD3DX12_RESOURCE_DESC DerivedDesc(Desc);
182   Вызывает check(CreatedDesc == DerivedDesc)
186 Объявляет — FD3D12Resource* NewResource = nullptr;
187 Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
188 Вызывает VERIFYD3D12RESULT(Adapter->CreatePlacedResource( InDesc, Heap.GetLinkedObject(GPUIndex)->Get(), Allocation.Offset, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, InClearValue, &NewResource, InName))
199 Вызывает check(!ResourceLocation.IsValid())
200 Вызывает ResourceLocation.AsHeapAliased(NewResource)
201 Вызывает ResourceLocation.SetSize(InSize)
202 Вызывает ResourceLocation.SetTransient(true)
204 Записывает в GpuVirtualAddress значение NewResource->GetGPUVirtualAddress()
206 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
207   Если (Adapter->IsTrackingAllAllocations())
209     Объявляет — bool bCollectCallstack = false;
210     Вызывает Adapter->TrackAllocationData(&ResourceLocation, Allocation.Size, bCollectCallstack)
```

<a id="sym-1269407"></a>

## FD3D12TransientResourceHeapAllocator::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 215 · function

```
FRHITransientBuffer * FD3D12TransientResourceHeapAllocator::CreateBuffer(const FRHIBufferDesc & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 215–242

```
217 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(InDebugName, InCreateInfo) .SetInitialState(ERHIAccess::Discard);
221 Объявляет — D3D12_RESOURCE_DESC Desc{};
222 Объявляет — uint32 Alignment{};
223 Вызывает FD3D12Buffer::GetResourceDescAndAlignment(CreateDesc, Desc, Alignment)
225 Записывает в Alignment значение D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
226 Объявляет — uint64 Size = Align(Desc.Width, Alignment);
228 Возвращает CreateBufferInternal(CreateDesc, InDebugName, Fences, Size, Alignment, [&](const FRHITransientHeap::FResourceInitializer& Initializer) { FD3D12TransientHeap& Heap = static_cast<FD3D12TransientHeap&>(Initializer.Heap); return CreateTransientResource<FRHITransientBuffer>([Adapter = GetParentAdapter(), &Heap, Allocation = Initializer.Allocation, Desc, CreateDesc, InDebugName] { TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePlacedBuffer); FResourceAllocatorAdapter ResourceAllocatorAdapter(Adapter, Heap, Allocation, Desc); FRHIBuffer* Buffer = FD3D12DynamicRHI::GetD3DRHI()->CreateD3D12Buffer(CreateDesc, &ResourceAllocatorAdapter); return FRHITransientResource::FResourceTaskResult{ Buffer, ResourceAllocatorAdapter.GpuVirtualAddress }; }, Initializer.Hash, Size, CreateDesc); })
```

<a id="sym-1269408"></a>

## FD3D12TransientResourceHeapAllocator::CreateBuffer::__anon5d1f97e20402

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 230 · function

```
FD3D12TransientResourceHeapAllocator::CreateBuffer::__anon5d1f97e20402(const FRHITransientHeap::FResourceInitializer& Initializer)
```

Лямбда AST · строки 230–241

```
229 Захват лямбды — [&]
231 Объявляет — FD3D12TransientHeap& Heap = static_cast<FD3D12TransientHeap&>(Initializer.Heap);
233 Возвращает CreateTransientResource<FRHITransientBuffer>([Adapter = GetParentAdapter(), &Heap, Allocation = Initializer.Allocation, Desc, CreateDesc, InDebugName] { TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePlacedBuffer); FResourceAllocatorAdapter ResourceAllocatorAdapter(Adapter, Heap, Allocation, Desc); FRHIBuffer* Buffer = FD3D12DynamicRHI::GetD3DRHI()->CreateD3D12Buffer(CreateDesc, &ResourceAllocatorAdapter); return FRHITransientResource::FResourceTaskResult{ Buffer, ResourceAllocatorAdapter.GpuVirtualAddress }; }, Initializer.Hash, Size, CreateDesc)
```

<a id="sym-1269409"></a>

## FD3D12TransientResourceHeapAllocator::CreateBuffer::__anon5d1f97e20402::__anon5d1f97e20502

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.cpp, строка 234 · function

```
FD3D12TransientResourceHeapAllocator::CreateBuffer::__anon5d1f97e20402::__anon5d1f97e20502
```

Лямбда AST · строки 234–240

```
233 Захват лямбды — [Adapter = GetParentAdapter(), &Heap, Allocation = Initializer.Allocation, Desc, CreateDesc, InDebugName]
235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePlacedBuffer)
236 Объявляет — FResourceAllocatorAdapter ResourceAllocatorAdapter(Adapter, Heap, Allocation, Desc);
237 Объявляет — FRHIBuffer* Buffer = FD3D12DynamicRHI::GetD3DRHI()->CreateD3D12Buffer(CreateDesc, &ResourceAllocatorAdapter);
238 Возвращает FRHITransientResource::FResourceTaskResult{ Buffer, ResourceAllocatorAdapter.GpuVirtualAddress }
```

<a id="sym-1269410"></a>

## FD3D12TransientHeap::FD3D12TransientHeap

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 14 · prototype

```
FD3D12TransientHeap::FD3D12TransientHeap(const FInitializer & Initializer,FD3D12Adapter * Adapter,FD3D12Device * Device,FRHIGPUMask VisibleNodeMask)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269396)

<a id="sym-1269411"></a>

## FD3D12TransientHeap::~FD3D12TransientHeap

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 15 · prototype

```
FD3D12TransientHeap::~FD3D12TransientHeap()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269397)

<a id="sym-1269412"></a>

## FD3D12TransientHeap::Get

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 17 · function

```
FD3D12Heap * FD3D12TransientHeap::Get()
```

AST · строки 17–17

```
17 Возвращает Heap
```

<a id="sym-1269413"></a>

## FD3D12TransientHeapCache::Create

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 28 · prototype

```
TUniquePtr<FD3D12TransientHeapCache> FD3D12TransientHeapCache::Create(FD3D12Adapter * ParentAdapter)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269398)

<a id="sym-1269414"></a>

## FD3D12TransientHeapCache::CreateHeap

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 31 · prototype

```
FRHITransientHeap * FD3D12TransientHeapCache::CreateHeap(const FRHITransientHeap::FInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269400)

Комментарий исходника

```
! FRHITransientResourceSystem Overrides
```

<a id="sym-1269415"></a>

## FD3D12TransientHeapCache::FD3D12TransientHeapCache

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 34 · prototype

```
FD3D12TransientHeapCache::FD3D12TransientHeapCache(const FInitializer & Initializer,FD3D12Adapter * ParentAdapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269416"></a>

## FD3D12TransientResourceHeapAllocator::FD3D12TransientResourceHeapAllocator

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 42 · prototype

```
FD3D12TransientResourceHeapAllocator::FD3D12TransientResourceHeapAllocator(FD3D12TransientHeapCache & InHeapCache)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269402)

<a id="sym-1269417"></a>

## FD3D12TransientResourceHeapAllocator::SupportsResourceType

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 45 · function

```
bool FD3D12TransientResourceHeapAllocator::SupportsResourceType(ERHITransientResourceType InType) const
```

AST · строки 45–53

```
47 Выбор ветви — switch (InType)
49   Ветка ERHITransientResourceType::Buffer
49     Возвращает true
50   Ветка ERHITransientResourceType::Texture
50     Возвращает true
51   Ветка default
51     Вызывает checkNoEntry()
51     Возвращает false
```

<a id="sym-1269418"></a>

## FD3D12TransientResourceHeapAllocator::CreateTexture

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 55 · prototype

```
FRHITransientTexture * FD3D12TransientResourceHeapAllocator::CreateTexture(const FRHITextureCreateInfo & CreateInfo,const TCHAR * Name,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269403)

<a id="sym-1269419"></a>

## FD3D12TransientResourceHeapAllocator::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 56 · prototype

```
FRHITransientBuffer * FD3D12TransientResourceHeapAllocator::CreateBuffer(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * Name,const FRHITransientAllocationFences & Fences)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269420"></a>

## FD3D12TransientResourceHeapAllocator::FResourceAllocatorAdapter::FResourceAllocatorAdapter

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 64 · function

```
FD3D12TransientResourceHeapAllocator::FResourceAllocatorAdapter::FResourceAllocatorAdapter(FD3D12Adapter * Adapter,FD3D12TransientHeap & InHeap,const FRHITransientHeapAllocation & InAllocation,const D3D12_RESOURCE_DESC & InDesc)
```

AST · строки 64–69

```
65 Инициализирует — : FD3D12AdapterChild(Adapter) , Heap(InHeap) , Allocation(InAllocation) , Desc(InDesc)
69 Пустое тело функции.
```

<a id="sym-1269421"></a>

## FD3D12TransientResourceHeapAllocator::FResourceAllocatorAdapter::AllocateResource

Source/Runtime/D3D12RHI/Private/D3D12TransientResourceAllocator.h, строка 71 · prototype

```
void FD3D12TransientResourceHeapAllocator::FResourceAllocatorAdapter::AllocateResource(uint32 GPUIndex,D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,uint64 InSize,uint32 InAllocationAlignment,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269406)

<a id="sym-1269422"></a>

## FD3D12UnorderedAccessView::FD3D12UnorderedAccessView

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 6 · function

```
FD3D12UnorderedAccessView::FD3D12UnorderedAccessView(FD3D12Device * InDevice,FD3D12UnorderedAccessView * FirstLinkedObject,ERHIDescriptorType InDescriptorType)
```

AST · строки 6–9

```
7 Инициализирует — : TD3D12View(InDevice, InDescriptorType, ERHIDescriptorHeapType::Standard, FirstLinkedObject)
8 Пустое тело функции.
```

<a id="sym-1269423"></a>

## FD3D12UnorderedAccessView::UpdateResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 11 · function

```
void FD3D12UnorderedAccessView::UpdateResourceInfo(const FResourceInfo & InResource,const D3D12_UNORDERED_ACCESS_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

AST · строки 11–54

```
13 Записывает в OffsetInBytes значение 0
14 Записывает в StrideInBytes значение 0
22 Если (InD3DViewDesc.ViewDimension == D3D12_UAV_DIMENSION_BUFFER)
24   Записывает в StrideInBytes значение InD3DViewDesc.Format == DXGI_FORMAT_UNKNOWN ? InD3DViewDesc.Buffer.StructureByteStride : UE::DXGIUtilities::GetFormatSizeInBytes(InD3DViewDesc.Format)
28   Вызывает check(StrideInBytes > 0)
30   Записывает в OffsetInBytes значение (InD3DViewDesc.Buffer.FirstElement * StrideInBytes) - InResource.ResourceLocation->GetOffsetFromBaseOfResource()
31   Вызывает check((OffsetInBytes % StrideInBytes) == 0)
37 Если (EnumHasAnyFlags(InFlags, EFlags::NeedsCounter))
39   Объявляет — FD3D12Device* Device = GetParentDevice();
40   Объявляет — const FRHIGPUMask Node = Device->GetGPUMask();
42   Вызывает Device->GetParentAdapter()->CreateBuffer( CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_DEFAULT, Node.GetNative(), Node.GetNative()) , Node , ED3D12Access::UAVMask , ED3D12ResourceStateMode::MultiState , ED3D12Access::UAVMask , 4 , CounterResource.GetInitReference() , TEXT("Counter") , D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS )
```

<a id="sym-1269424"></a>

## FD3D12UnorderedAccessView::CreateView

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 56 · function

```
void FD3D12UnorderedAccessView::CreateView(FResourceInfo const & InResource,D3D12_UNORDERED_ACCESS_VIEW_DESC const & InD3DViewDesc,EFlags InFlags)
```

AST · строки 56–60

```
58 Вызывает UpdateResourceInfo(InResource, InD3DViewDesc, InFlags)
59 Вызывает TD3D12View::CreateView(InResource, InD3DViewDesc)
```

<a id="sym-1269425"></a>

## FD3D12UnorderedAccessView::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 62 · function

```
void FD3D12UnorderedAccessView::UpdateView(FD3D12ContextArray const & Contexts,const FResourceInfo & InResource,const D3D12_UNORDERED_ACCESS_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

AST · строки 62–66

```
64 Вызывает UpdateResourceInfo(InResource, InD3DViewDesc, InFlags)
65 Вызывает TD3D12View::UpdateView(Contexts, InResource, InD3DViewDesc)
```

<a id="sym-1269426"></a>

## FD3D12UnorderedAccessView::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 68 · function

```
void FD3D12UnorderedAccessView::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 68–77

```
71 Если (D3DViewDesc.ViewDimension == D3D12_UAV_DIMENSION_BUFFER)
73   Записывает в D3DViewDesc.Buffer.FirstElement значение (OffsetInBytes + InNewResourceLocation->GetOffsetFromBaseOfResource()) / StrideInBytes
76 Вызывает TD3D12View::ResourceRenamed(Contexts, InRenamedResource, InNewResourceLocation)
```

<a id="sym-1269427"></a>

## FD3D12UnorderedAccessView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 79 · function

```
void FD3D12UnorderedAccessView::UpdateDescriptor()
```

AST с фрагментами · строки 79–112

```
81 Объявляет — ID3D12Resource* Resource = ResourceInfo.Resource->GetResource();
83 Объявляет — ID3D12Resource* Counter = CounterResource ? CounterResource->GetResource() : nullptr;
87 Ветка препроцессора — #if !D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
88   Объявляет — const D3D12_RESOURCE_DESC* AliasResourceDesc = ResourceInfo.Resource->GetUAVAccessResourceDesc();
91   Если (AliasResourceDesc)
93     Вызывает GetParentDevice()->CreateUnorderedAccessViewAlias( Resource, Counter, *AliasResourceDesc, D3DViewDesc, OfflineCpuHandle)
100   Фрагмент с неоднозначным синтаксисом — else
103 Вызывает GetParentDevice()->GetDevice()->CreateUnorderedAccessView( Resource, Counter, &D3DViewDesc, OfflineCpuHandle )
111 Вызывает OfflineCpuHandle.IncrementVersion()
```

<a id="sym-1269428"></a>

## TranslateDesc

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 114 · function

```
FD3D12UnorderedAccessView::EFlags TranslateDesc(D3D12_UNORDERED_ACCESS_VIEW_DESC & UAVDesc,FD3D12Buffer * Buffer,const FRHIViewDesc::FBufferUAV::FViewInfo & Info)
```

AST · строки 114–151

```
116 Объявляет — FD3D12UnorderedAccessView::EFlags Flags = FD3D12UnorderedAccessView::EFlags::None;
117 Если (!Info.bNullView)
119   Если (Info.bAppendBuffer || Info.bAtomicCounter)
121     Записывает в Flags значение FD3D12UnorderedAccessView::EFlags::NeedsCounter
124   Записывает в UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_BUFFER
125   Записывает в UAVDesc.Format значение UE::DXGIUtilities::FindUnorderedAccessFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat))
126   Записывает в UAVDesc.Buffer.FirstElement значение (Info.OffsetInBytes + Buffer->ResourceLocation.GetOffsetFromBaseOfResource()) / Info.StrideInBytes
127   Записывает в UAVDesc.Buffer.NumElements значение Info.NumElements
129   Выбор ветви — switch (Info.BufferType)
131     Ветка FRHIViewDesc::EBufferType::Raw
132       Записывает в UAVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
133       Записывает в UAVDesc.Buffer.Flags значение D3D12_BUFFER_UAV_FLAG_RAW
134       Выходит из ближайшего цикла или switch — break;
136     Ветка FRHIViewDesc::EBufferType::Structured
137       Записывает в UAVDesc.Buffer.StructureByteStride значение Info.StrideInBytes
138       Выходит из ближайшего цикла или switch — break;
140     Ветка FRHIViewDesc::EBufferType::Typed
142       Выходит из ближайшего цикла или switch — break;
144     Ветка default
145       Вызывает checkNoEntry()
146       Выходит из ближайшего цикла или switch — break;
150 Возвращает Flags
```

<a id="sym-1269429"></a>

## TranslateDesc

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 153 · function

```
FD3D12UnorderedAccessView::EFlags TranslateDesc(D3D12_UNORDERED_ACCESS_VIEW_DESC & UAVDesc,FD3D12Texture * Texture,const FRHIViewDesc::FTextureUAV::FViewInfo & Info)
```

AST · строки 153–205

```
155 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
156 Вызывает check(TextureDesc.NumSamples == 1)
158 Объявляет — DXGI_FORMAT const ViewFormat = UE::DXGIUtilities::FindUnorderedAccessFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat));
159 Объявляет — DXGI_FORMAT const BaseFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat(DXGI_FORMAT(GPixelFormats[TextureDesc.Format].PlatformFormat), TextureDesc.Flags);
161 Записывает в UAVDesc.Format значение ViewFormat
163 Объявляет — uint32 const PlaneSlice = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(BaseFormat, ViewFormat);
164 Объявляет — FRHIRange8 const PlaneRange(PlaneSlice, 1);
166 Объявляет — FRHIViewDesc::EDimension ViewDimension = UE::RHICore::AdjustViewInfoDimensionForNarrowing(Info, TextureDesc);
167 Выбор ветви — switch (ViewDimension)
169   Ветка FRHIViewDesc::EDimension::Texture2D
170     Записывает в UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_TEXTURE2D
171     Записывает в UAVDesc.Texture2D.MipSlice значение Info.MipLevel
172     Записывает в UAVDesc.Texture2D.PlaneSlice значение PlaneSlice
173     Выходит из ближайшего цикла или switch — break;
175   Ветка FRHIViewDesc::EDimension::TextureCube
176   Ветка FRHIViewDesc::EDimension::TextureCubeArray
177     Записывает в UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_TEXTURE2DARRAY
178     Записывает в UAVDesc.Texture2DArray.FirstArraySlice значение Info.ArrayRange.First * 6
179     Записывает в UAVDesc.Texture2DArray.ArraySize значение Info.ArrayRange.Num * 6
180     Записывает в UAVDesc.Texture2DArray.MipSlice значение Info.MipLevel
181     Записывает в UAVDesc.Texture2DArray.PlaneSlice значение PlaneSlice
182     Выходит из ближайшего цикла или switch — break;
184   Ветка FRHIViewDesc::EDimension::Texture2DArray
185     Записывает в UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_TEXTURE2DARRAY
186     Записывает в UAVDesc.Texture2DArray.FirstArraySlice значение Info.ArrayRange.First
187     Записывает в UAVDesc.Texture2DArray.ArraySize значение Info.ArrayRange.Num
188     Записывает в UAVDesc.Texture2DArray.MipSlice значение Info.MipLevel
189     Записывает в UAVDesc.Texture2DArray.PlaneSlice значение PlaneSlice
190     Выходит из ближайшего цикла или switch — break;
192   Ветка FRHIViewDesc::EDimension::Texture3D
193     Записывает в UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_TEXTURE3D
194     Записывает в UAVDesc.Texture3D.FirstWSlice значение 0
195     Записывает в UAVDesc.Texture3D.WSize значение FMath::Max(TextureDesc.Depth >> Info.MipLevel, 1)
196     Записывает в UAVDesc.Texture3D.MipSlice значение Info.MipLevel
197     Выходит из ближайшего цикла или switch — break;
199   Ветка default
200     Вызывает checkNoEntry()
201     Выходит из ближайшего цикла или switch — break;
204 Возвращает FD3D12UnorderedAccessView::EFlags::None
```

<a id="sym-1269430"></a>

## FD3D12UnorderedAccessView_RHI::CreateView

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 207 · function

```
void FD3D12UnorderedAccessView_RHI::CreateView()
```

AST · строки 207–227

```
209 Если (IsBuffer())
211   Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(GetBuffer());
213   Объявляет — D3D12_UNORDERED_ACCESS_VIEW_DESC UAVDesc{};
214   Объявляет — const EFlags CreateFlags = TranslateDesc(UAVDesc, Buffer, ViewDesc.Buffer.UAV.GetViewInfo(Buffer));
216   Вызывает FD3D12UnorderedAccessView::CreateView(Buffer, UAVDesc, CreateFlags)
218 Иначе
220   Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(GetTexture());
222   Объявляет — D3D12_UNORDERED_ACCESS_VIEW_DESC UAVDesc{};
223   Объявляет — const EFlags CreateFlags = TranslateDesc(UAVDesc, Texture, ViewDesc.Texture.UAV.GetViewInfo(Texture));
225   Вызывает FD3D12UnorderedAccessView::CreateView(Texture, UAVDesc, CreateFlags)
```

<a id="sym-1269431"></a>

## FD3D12UnorderedAccessView_RHI::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 229 · function

```
void FD3D12UnorderedAccessView_RHI::UpdateView(FD3D12ContextArray const & Contexts)
```

AST · строки 229–249

```
231 Если (IsBuffer())
233   Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(GetBuffer());
235   Объявляет — D3D12_UNORDERED_ACCESS_VIEW_DESC UAVDesc{};
236   Объявляет — const EFlags CreateFlags = TranslateDesc(UAVDesc, Buffer, ViewDesc.Buffer.UAV.GetViewInfo(Buffer));
238   Вызывает FD3D12UnorderedAccessView::UpdateView(Contexts, Buffer, UAVDesc, CreateFlags)
240 Иначе
242   Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(GetTexture());
244   Объявляет — D3D12_UNORDERED_ACCESS_VIEW_DESC UAVDesc{};
245   Объявляет — const EFlags CreateFlags = TranslateDesc(UAVDesc, Texture, ViewDesc.Texture.UAV.GetViewInfo(Texture));
247   Вызывает FD3D12UnorderedAccessView::UpdateView(Contexts, Texture, UAVDesc, CreateFlags)
```

<a id="sym-1269432"></a>

## FD3D12UnorderedAccessView_RHI::FD3D12UnorderedAccessView_RHI

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 251 · function

```
FD3D12UnorderedAccessView_RHI::FD3D12UnorderedAccessView_RHI(FD3D12Device * InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc,FD3D12UnorderedAccessView_RHI * FirstLinkedObject)
```

AST · строки 251–255

```
252 Инициализирует — : FRHIUnorderedAccessView(InResource, InViewDesc) , FD3D12UnorderedAccessView(InDevice, FirstLinkedObject, RHIDescriptorTypeFromViewDesc(InViewDesc))
254 Пустое тело функции.
```

<a id="sym-1269433"></a>

## FD3D12DynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 263 · function

```
FUnorderedAccessViewRHIRef FD3D12DynamicRHI::RHICreateUnorderedAccessView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 263–280

```
265 Объявляет — FRHIGPUMask RelevantGPUs = ViewDesc.IsBuffer() ? FD3D12DynamicRHI::ResourceCast(static_cast<FRHIBuffer* >(Resource))->GetLinkedObjectsGPUMask() : FD3D12DynamicRHI::ResourceCast(static_cast<FRHITexture*>(Resource))->GetLinkedObjectsGPUMask();
269 Объявляет — FD3D12UnorderedAccessView_RHI* View = GetAdapter().CreateLinkedObject<FD3D12UnorderedAccessView_RHI>(RelevantGPUs, [&](FD3D12Device* Device, FD3D12UnorderedAccessView_RHI* FirstLinkedObject) { FRHIViewableResource* TargetResource = ViewDesc.IsBuffer() ? static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHIBuffer* >(Resource), Device->GetGPUIndex())) : static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHITexture*>(Resource), Device->GetGPUIndex())); return new FD3D12UnorderedAccessView_RHI(Device, TargetResource, ViewDesc, FirstLinkedObject); });
278 Вызывает View->CreateViews(RHICmdList)
279 Возвращает View
```

<a id="sym-1269434"></a>

## FD3D12DynamicRHI::RHICreateUnorderedAccessView::__anon47669fad0102

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 270 · function

```
FD3D12DynamicRHI::RHICreateUnorderedAccessView::__anon47669fad0102(FD3D12Device* Device, FD3D12UnorderedAccessView_RHI* FirstLinkedObject)
```

Лямбда AST · строки 270–276

```
269 Захват лямбды — [&]
271 Объявляет — FRHIViewableResource* TargetResource = ViewDesc.IsBuffer() ? static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHIBuffer* >(Resource), Device->GetGPUIndex())) : static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHITexture*>(Resource), Device->GetGPUIndex()));
275 Возвращает new FD3D12UnorderedAccessView_RHI(Device, TargetResource, ViewDesc, FirstLinkedObject)
```

<a id="sym-1269435"></a>

## FD3D12CommandContext::ClearUAV

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 290 · function

```
void FD3D12CommandContext::ClearUAV(TRHICommandList_RecursiveHazardous<FD3D12CommandContext> & RHICmdList,FD3D12UnorderedAccessView_RHI * UnorderedAccessView,const void * ClearValues,bool bFloat)
```

AST с фрагментами · строки 290–463

```
292 Объявляет — const D3D12_RESOURCE_DESC& ResourceDesc = static_cast<FD3D12UnorderedAccessView*>(UnorderedAccessView)->GetResource()->GetDesc();
293 Объявляет — const D3D12_UNORDERED_ACCESS_VIEW_DESC& UAVDesc = UnorderedAccessView->GetD3DDesc();
296 Вызывает check(UAVDesc.ViewDimension == D3D12_UAV_DIMENSION_BUFFER || UAVDesc.Format != DXGI_FORMAT_UNKNOWN)
298 Объявляет — EClearReplacementValueType ValueType = bFloat ? EClearReplacementValueType::Float : EClearReplacementValueType::Uint32;
299 Выбор ветви — switch (UAVDesc.Format)
301   Ветка DXGI_FORMAT_R32G32B32A32_SINT
302   Ветка DXGI_FORMAT_R32G32B32_SINT
303   Ветка DXGI_FORMAT_R16G16B16A16_SINT
304   Ветка DXGI_FORMAT_R32G32_SINT
305   Ветка DXGI_FORMAT_R8G8B8A8_SINT
306   Ветка DXGI_FORMAT_R16G16_SINT
307   Ветка DXGI_FORMAT_R32_SINT
308   Ветка DXGI_FORMAT_R8G8_SINT
309   Ветка DXGI_FORMAT_R16_SINT
310   Ветка DXGI_FORMAT_R8_SINT
311     Записывает в ValueType значение EClearReplacementValueType::Int32
312     Выходит из ближайшего цикла или switch — break;
314   Ветка DXGI_FORMAT_R32G32B32A32_UINT
315   Ветка DXGI_FORMAT_R32G32B32_UINT
316   Ветка DXGI_FORMAT_R16G16B16A16_UINT
317   Ветка DXGI_FORMAT_R32G32_UINT
318   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
319   Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
320   Ветка DXGI_FORMAT_R10G10B10A2_UINT
321   Ветка DXGI_FORMAT_R8G8B8A8_UINT
322   Ветка DXGI_FORMAT_R16G16_UINT
323   Ветка DXGI_FORMAT_R32_UINT
324   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
325   Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
326   Ветка DXGI_FORMAT_R8G8_UINT
327   Ветка DXGI_FORMAT_R16_UINT
328   Ветка DXGI_FORMAT_R8_UINT
329     Записывает в ValueType значение EClearReplacementValueType::Uint32
330     Выходит из ближайшего цикла или switch — break;
333 Вызывает ensureMsgf((UAVDesc.Format == DXGI_FORMAT_UNKNOWN) || (bFloat == (ValueType == EClearReplacementValueType::Float)), TEXT("Attempt to clear a UAV using the wrong RHIClearUAV function. Float vs Integer mismatch."))
335 Если (UAVDesc.ViewDimension == D3D12_UAV_DIMENSION_BUFFER)
337   Если (UAVDesc.Format == DXGI_FORMAT_UNKNOWN || (UAVDesc.Buffer.Flags & D3D12_BUFFER_UAV_FLAG_RAW) != 0)
340     Вызывает RHICmdList.RunOnContext([UnorderedAccessView, ClearValues](FD3D12CommandContext& Context) { const D3D12_UNORDERED_ACCESS_VIEW_DESC& UAVDesc = UnorderedAccessView->GetD3DDesc(); // Alias the structured buffer with an R32_UINT UAV to perform the clear. // We construct a temporary UAV on the offline heap, copy it to the online heap, and then call ClearUnorderedAccessViewUint. FD3D12Device* ParentDevice = Context.GetParentDevice(); ID3D12Device* Device = ParentDevice->GetDevice(); D3D12_UNORDERED_ACCESS_VIEW_DESC R32UAVDesc{}; if ((UAVDesc.Buffer.Flags & D3D12_BUFFER_UAV_FLAG_RAW) != 0) { // Raw UAVs will already be setup correctly for us. check(UAVDesc.Format == DXGI_FORMAT_R32_TYPELESS); R32UAVDesc = UAVDesc; } else { // Structured buffer stride must be a multiple of sizeof(uint32) check(UAVDesc.Buffer.StructureByteStride % sizeof(uint32) == 0); uint32 DwordsPerElement = UAVDesc.Buffer.StructureByteStride / sizeof(uint32); R32UAVDesc.Format = DXGI_FORMAT_R32_UINT; R32UAVDesc.ViewDimension = D3D12_UAV_DIMENSION_BUFFER; R32UAVDesc.Buffer.FirstElement = UAVDesc.Buffer.FirstElement * DwordsPerElement; R32UAVDesc.Buffer.NumElements = UAVDesc.Buffer.NumElements * DwordsPerElement; } Context.OpenIfNotAlready(); // The DescriptorType argument specifies which descriptor heap to allocate the view's descriptor from.
				// If we won't actually need the descriptor (ie bindless is disabled), we can signal to not allocate it in the first place by specifying an Invalid descriptor type. ERHIDescriptorType DescriptorType = ERHIDescriptorType::Invalid; #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (Context.StateCache.GetDescriptorCache()->IsUsingBindlessHeap()) { DescriptorType = ERHIDescriptorType::BufferUAV; } #endif // Scoped view will free the offline CPU handle once we return // Always single GPU object, so FirstLinkedObject is nullptr FD3D12UnorderedAccessView UAV(ParentDevice, nullptr, DescriptorType); UAV.CreateView(UnorderedAccessView->GetResourceLocation(), R32UAVDesc, FD3D12UnorderedAccessView::EFlags::None); FD3D12OfflineDescriptor OfflineHandle = UAV.GetOfflineCpuHandle(); D3D12_GPU_DESCRIPTOR_HANDLE GPUHandle{}; #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (Context.StateCache.GetDescriptorCache()->IsUsingBindlessHeap()) { check(UAV.GetBindlessHandle().IsValid()); // We just allocated a descriptor inline. Since this could have recreated the descriptor heaps, // force a refresh of the current GPU heap. If it didn't change, no extra commands should be added. Context.GetBindlessState().RefreshDescriptorHeap(); Context.FlushPendingDescriptorUpdates(); // Make sure a descriptor heap is actually bound. This will noop if they were bound previously. Context.StateCache.GetDescriptorCache()->SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::Bindless); FD3D12DescriptorHeap* BindlessHeap = Context.GetBindlessResourcesHeap(); UE::D3D12Descriptors::CopyDescriptor(ParentDevice, BindlessHeap, UAV.GetBindlessHandle(), OfflineHandle); GPUHandle = BindlessHeap->GetGPUSlotHandle(UAV.GetBindlessHandle().GetIndex()); } else #endif { // Check if the view heap is full and needs to rollover. if (!Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->CanReserveSlots(1)) { Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->RollOver(); } // Make sure a descriptor heap is actually bound. This will noop if they were bound previously. Context.StateCache.GetDescriptorCache()->SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::None); uint32 ReservedSlot = Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->ReserveSlots(1); D3D12_CPU_DESCRIPTOR_HANDLE DestSlot = Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->GetCPUSlotHandle(ReservedSlot); GPUHandle = Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->GetGPUSlotHandle(ReservedSlot); Device->CopyDescriptorsSimple(1, DestSlot, OfflineHandle, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV); } Context.FlushResourceBarriers(); Context.GraphicsCommandList()->ClearUnorderedAccessViewUint(GPUHandle, OfflineHandle, UAV.GetResource()->GetResource(), *reinterpret_cast<const UINT(*)[4]>(ClearValues), 0, nullptr); Context.UpdateResidency(UAV.GetResource()); Context.ConditionalSplitCommandList(); })
432   Иначе
434     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Buffer, 4, false>(RHICmdList, UnorderedAccessView, UAVDesc.Buffer.NumElements, 1, 1, ClearValues, ValueType)
437 Иначе
439   Если (UAVDesc.ViewDimension == D3D12_UAV_DIMENSION_TEXTURE2D)
441     Объявляет — uint32 Width = ResourceDesc.Width >> UAVDesc.Texture2D.MipSlice;
442     Объявляет — uint32 Height = ResourceDesc.Height >> UAVDesc.Texture2D.MipSlice;
443     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2D, 4, false>(RHICmdList, UnorderedAccessView, Width, Height, 1, ClearValues, ValueType)
445   Иначе
445     Если (UAVDesc.ViewDimension == D3D12_UAV_DIMENSION_TEXTURE2DARRAY)
447       Объявляет — uint32 Width = ResourceDesc.Width >> UAVDesc.Texture2DArray.MipSlice;
448       Объявляет — uint32 Height = ResourceDesc.Height >> UAVDesc.Texture2DArray.MipSlice;
449       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2DArray, 4, false>(RHICmdList, UnorderedAccessView, Width, Height, UAVDesc.Texture2DArray.ArraySize, ClearValues, ValueType)
451     Иначе
451       Если (UAVDesc.ViewDimension == D3D12_UAV_DIMENSION_TEXTURE3D)
454         Объявляет — uint32 Width = ResourceDesc.Width >> UAVDesc.Texture2DArray.MipSlice;
455         Объявляет — uint32 Height = ResourceDesc.Height >> UAVDesc.Texture2DArray.MipSlice;
456         Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture3D, 4, false>(RHICmdList, UnorderedAccessView, Width, Height, UAVDesc.Texture3D.WSize, ClearValues, ValueType)
458       Иначе
460         Вызывает ensure(0)
```

<a id="sym-1269436"></a>

## FD3D12CommandContext::ClearUAV::__anon47669fad0202

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 341 · function

```
FD3D12CommandContext::ClearUAV::__anon47669fad0202(FD3D12CommandContext& Context)
```

Лямбда AST с фрагментами · строки 341–430

```
340 Захват лямбды — [UnorderedAccessView, ClearValues]
342 Объявляет — const D3D12_UNORDERED_ACCESS_VIEW_DESC& UAVDesc = UnorderedAccessView->GetD3DDesc();
347 Объявляет — FD3D12Device* ParentDevice = Context.GetParentDevice();
348 Объявляет — ID3D12Device* Device = ParentDevice->GetDevice();
350 Объявляет — D3D12_UNORDERED_ACCESS_VIEW_DESC R32UAVDesc{};
351 Если ((UAVDesc.Buffer.Flags & D3D12_BUFFER_UAV_FLAG_RAW) != 0)
354   Вызывает check(UAVDesc.Format == DXGI_FORMAT_R32_TYPELESS)
355   Записывает в R32UAVDesc значение UAVDesc
357 Иначе
360   Вызывает check(UAVDesc.Buffer.StructureByteStride % sizeof(uint32) == 0)
361   Объявляет — uint32 DwordsPerElement = UAVDesc.Buffer.StructureByteStride / sizeof(uint32);
363   Записывает в R32UAVDesc.Format значение DXGI_FORMAT_R32_UINT
364   Записывает в R32UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_BUFFER
365   Записывает в R32UAVDesc.Buffer.FirstElement значение UAVDesc.Buffer.FirstElement * DwordsPerElement
366   Записывает в R32UAVDesc.Buffer.NumElements значение UAVDesc.Buffer.NumElements * DwordsPerElement
369 Вызывает Context.OpenIfNotAlready()
373 Объявляет — ERHIDescriptorType DescriptorType = ERHIDescriptorType::Invalid;
374 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
375   Если (Context.StateCache.GetDescriptorCache()->IsUsingBindlessHeap())
377     Записывает в DescriptorType значение ERHIDescriptorType::BufferUAV
383 Объявляет — FD3D12UnorderedAccessView UAV(ParentDevice, nullptr, DescriptorType);
384 Вызывает UAV.CreateView(UnorderedAccessView->GetResourceLocation(), R32UAVDesc, FD3D12UnorderedAccessView::EFlags::None)
386 Объявляет — FD3D12OfflineDescriptor OfflineHandle = UAV.GetOfflineCpuHandle();
387 Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE GPUHandle{};
389 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
390   Если (Context.StateCache.GetDescriptorCache()->IsUsingBindlessHeap())
392     Вызывает check(UAV.GetBindlessHandle().IsValid())
396     Вызывает Context.GetBindlessState().RefreshDescriptorHeap()
398     Вызывает Context.FlushPendingDescriptorUpdates()
401     Вызывает Context.StateCache.GetDescriptorCache()->SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::Bindless)
403     Объявляет — FD3D12DescriptorHeap* BindlessHeap = Context.GetBindlessResourcesHeap();
404     Вызывает UE::D3D12Descriptors::CopyDescriptor(ParentDevice, BindlessHeap, UAV.GetBindlessHandle(), OfflineHandle)
405     Записывает в GPUHandle значение BindlessHeap->GetGPUSlotHandle(UAV.GetBindlessHandle().GetIndex())
407   Фрагмент с неоднозначным синтаксисом — else
411 Если (!Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->CanReserveSlots(1))
413   Вызывает Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->RollOver()
417 Вызывает Context.StateCache.GetDescriptorCache()->SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::None)
419 Объявляет — uint32 ReservedSlot = Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->ReserveSlots(1);
420 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE DestSlot = Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->GetCPUSlotHandle(ReservedSlot);
421 Записывает в GPUHandle значение Context.StateCache.GetDescriptorCache()->GetCurrentViewHeap()->GetGPUSlotHandle(ReservedSlot)
423 Вызывает Device->CopyDescriptorsSimple(1, DestSlot, OfflineHandle, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
426 Вызывает Context.FlushResourceBarriers()
427 Вызывает Context.GraphicsCommandList()->ClearUnorderedAccessViewUint(GPUHandle, OfflineHandle, UAV.GetResource()->GetResource(), *reinterpret_cast<const UINT(*)[4]>(ClearValues), 0, nullptr)
428 Вызывает Context.UpdateResidency(UAV.GetResource())
429 Вызывает Context.ConditionalSplitCommandList()
```

<a id="sym-1269437"></a>

## FD3D12CommandContext::RHIClearUAVFloat

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 465 · function

```
void FD3D12CommandContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 465–469

```
467 Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
468 Вызывает ClearUAV(RHICmdList, RetrieveObject<FD3D12UnorderedAccessView_RHI>(UnorderedAccessViewRHI), &Values, true)
```

<a id="sym-1269438"></a>

## FD3D12CommandContext::RHIClearUAVUint

Source/Runtime/D3D12RHI/Private/D3D12UAV.cpp, строка 471 · function

```
void FD3D12CommandContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 471–475

```
473 Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
474 Вызывает ClearUAV(RHICmdList, RetrieveObject<FD3D12UnorderedAccessView_RHI>(UnorderedAccessViewRHI), &Values, false)
```

<a id="sym-1269439"></a>

## AreBindlessUniformConstantsEnabled

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 12 · function

```
bool AreBindlessUniformConstantsEnabled(FD3D12Device * Device)
```

AST · строки 12–22

```
14 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
15   Объявляет — FD3D12BindlessDescriptorManager& Manager = Device->GetBindlessDescriptorManager();
16   Если (!IsBindlessDisabled(Manager.GetConfiguration()))
18     Возвращает true
21 Возвращает false
```

<a id="sym-1269440"></a>

## DoesUniformBufferNeedBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 24 · function

```
bool DoesUniformBufferNeedBindlessHandle(FD3D12Device * Device,const FRHIUniformBufferLayout * Layout)
```

AST · строки 24–35

```
26 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
27   Если (EnumHasAnyFlags(Layout->Flags, ERHIUniformBufferFlags::BindlessAccessible))
29     Объявляет — FD3D12BindlessDescriptorManager& Manager = Device->GetBindlessDescriptorManager();
30     Возвращает IsBindlessEnabledForAnyGraphics(Manager.GetConfiguration())
34 Возвращает false
```

<a id="sym-1269441"></a>

## FD3D12DynamicRHI::RHICreateUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 37 · function

```
FUniformBufferRHIRef FD3D12DynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST с фрагментами · строки 37–131

```
39 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12UpdateUniformBufferTime)
41 Если (Contents && Validation == EUniformBufferValidation::ValidateResources)
43   Вызывает ValidateShaderParameterResourcesRHI(Contents, *Layout)
49 Объявляет — FD3D12UniformBuffer* UniformBufferOut = GetAdapter().CreateLinkedObject<FD3D12UniformBuffer>(FRHIGPUMask::All(), [&](FD3D12Device* Device, FD3D12UniformBuffer* FirstLinkedObject) -> FD3D12UniformBuffer* { // If NumBytesActualData == 0, this uniform buffer contains no constants, only a resource table. FD3D12UniformBuffer* NewUniformBuffer = new FD3D12UniformBuffer(Device, Layout, Usage); check(nullptr != NewUniformBuffer); const uint32 NumBytesActualData = Layout->ConstantBufferSize; if (NumBytesActualData > 0) { // Is this check really needed? check(Align(NumBytesActualData, 16) == NumBytesActualData); check(Align(Contents, 16) == Contents); check(NumBytesActualData <= D3D12_REQ_CONSTANT_BUFFER_ELEMENT_COUNT * 16); const bool bCreateBindlessHandle = DoesUniformBufferNeedBindlessHandle(Device, Layout); #if !D3D12RHI_USE_CONSTANT_BUFFER_VIEWS if (bCreateBindlessHandle) #endif { // Create an offline CBV descriptor NewUniformBuffer->View = new FD3D12ConstantBufferView(Device, FirstLinkedObject ? FirstLinkedObject->View : nullptr, bCreateBindlessHandle ? ERHIDescriptorType::CBV : ERHIDescriptorType::Invalid); } // Uniform buffers can be created without contents and updated later. if (Contents) { void* MappedData = nullptr; if (Usage == EUniformBufferUsage::UniformBuffer_MultiFrame) { // Uniform buffers that live for multiple frames must use the more expensive and persistent allocation path FD3D12UploadHeapAllocator& Allocator = GetAdapter().GetUploadHeapAllocator(Device->GetGPUIndex()); MappedData = Allocator.AllocUploadResource(NumBytesActualData, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT, NewUniformBuffer->ResourceLocation); } else { // Uniform buffers which will live for 1 frame at the max can be allocated very efficiently from a ring buffer FD3D12FastConstantAllocator& Allocator = GetAdapter().GetTransientUniformBufferAllocator(); MappedData = Allocator.Allocate(NumBytesActualData, NewUniformBuffer->ResourceLocation, nullptr); } check(NewUniformBuffer->ResourceLocation.GetOffsetFromBaseOfResource() % 16 == 0); // Copy the data to the upload heap check(MappedData != nullptr); UE::RHICore::UpdateUniformBufferConstants(MappedData, Contents, *Layout, AreBindlessUniformConstantsEnabled(Device)); if (NewUniformBuffer->View) { const uint32 NumBytes = Align(NumBytesActualData, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT); NewUniformBuffer->View->CreateView(&NewUniformBuffer->ResourceLocation, 0, NumBytes); } } } // The GPUVA is used to see if this uniform buffer contains constants or is just a resource table. check((Contents && NumBytesActualData > 0) ? (0 != NewUniformBuffer->ResourceLocation.GetGPUVirtualAddress()) : (0 == NewUniformBuffer->ResourceLocation.GetGPUVirtualAddress())); return NewUniformBuffer; });
108 Вызывает check(UniformBufferOut)
110 Если (Layout->Resources.Num())
112   Объявляет — const int32 NumResources = Layout->Resources.Num();
114   Перебор — for (FD3D12UniformBuffer& CurrentBuffer : *UniformBufferOut)
116     Вызывает CurrentBuffer.GetResourceTable().SetNumZeroed(NumResources)
118     Если (Contents)
120       Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
122         Записывает в CurrentBuffer.GetResourceTable()[Index] значение GetShaderParameterResourceRHI(Contents, Layout->Resources[Index].MemberOffset, Layout->Resources[Index].MemberType)
128 Вызывает INC_MEMORY_STAT_BY(STAT_UniformBufferMemory, UniformBufferOut->ResourceLocation.GetSize())
130 Возвращает UniformBufferOut
```

<a id="sym-1269442"></a>

## FD3D12DynamicRHI::RHICreateUniformBuffer::__anonc06146fb0102

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 50 · function

```
FD3D12UniformBuffer * FD3D12DynamicRHI::RHICreateUniformBuffer::__anonc06146fb0102(FD3D12Device* Device, FD3D12UniformBuffer* FirstLinkedObject)
```

Лямбда AST с фрагментами · строки 50–106

```
49 Захват лямбды — [&]
52 Объявляет — FD3D12UniformBuffer* NewUniformBuffer = new FD3D12UniformBuffer(Device, Layout, Usage);
53 Вызывает check(nullptr != NewUniformBuffer)
55 Объявляет — const uint32 NumBytesActualData = Layout->ConstantBufferSize;
56 Если (NumBytesActualData > 0)
59   Вызывает check(Align(NumBytesActualData, 16) == NumBytesActualData)
60   Вызывает check(Align(Contents, 16) == Contents)
61   Вызывает check(NumBytesActualData <= D3D12_REQ_CONSTANT_BUFFER_ELEMENT_COUNT * 16)
63   Объявляет — const bool bCreateBindlessHandle = DoesUniformBufferNeedBindlessHandle(Device, Layout);
64   Ветка препроцессора — #if !D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
65     Если (bCreateBindlessHandle)
65       Операция — 
69   Записывает в NewUniformBuffer->View значение new FD3D12ConstantBufferView(Device, FirstLinkedObject ? FirstLinkedObject->View : nullptr, bCreateBindlessHandle ? ERHIDescriptorType::CBV : ERHIDescriptorType::Invalid)
73   Если (Contents)
75     Объявляет — void* MappedData = nullptr;
76     Если (Usage == EUniformBufferUsage::UniformBuffer_MultiFrame)
79       Объявляет — FD3D12UploadHeapAllocator& Allocator = GetAdapter().GetUploadHeapAllocator(Device->GetGPUIndex());
80       Записывает в MappedData значение Allocator.AllocUploadResource(NumBytesActualData, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT, NewUniformBuffer->ResourceLocation)
82     Иначе
85       Объявляет — FD3D12FastConstantAllocator& Allocator = GetAdapter().GetTransientUniformBufferAllocator();
86       Записывает в MappedData значение Allocator.Allocate(NumBytesActualData, NewUniformBuffer->ResourceLocation, nullptr)
88     Вызывает check(NewUniformBuffer->ResourceLocation.GetOffsetFromBaseOfResource() % 16 == 0)
91     Вызывает check(MappedData != nullptr)
93     Вызывает UE::RHICore::UpdateUniformBufferConstants(MappedData, Contents, *Layout, AreBindlessUniformConstantsEnabled(Device))
95     Если (NewUniformBuffer->View)
97       Объявляет — const uint32 NumBytes = Align(NumBytesActualData, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT);
98       Вызывает NewUniformBuffer->View->CreateView(&NewUniformBuffer->ResourceLocation, 0, NumBytes)
104 Вызывает check((Contents && NumBytesActualData > 0) ? (0 != NewUniformBuffer->ResourceLocation.GetGPUVirtualAddress()) : (0 == NewUniformBuffer->ResourceLocation.GetGPUVirtualAddress()))
105 Возвращает NewUniformBuffer
```

<a id="sym-1269443"></a>

## DoUpdateD3D12UniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 133 · function

```
void DoUpdateD3D12UniformBuffer(const FD3D12ContextArray & Contexts,FD3D12UniformBuffer * UniformBuffer,FD3D12ResourceLocation && UpdatedLocation,TArrayView<FRHIResource * > UpdatedResources)
```

AST · строки 133–151

```
135 Цикл — for (int32 Index = 0; Index < UpdatedResources.Num(); Index++)
137   Записывает в UniformBuffer->GetResourceTable()[Index] значение UpdatedResources[Index]
139   Вызывает check(UniformBuffer->GetResourceTable()[Index])
141 Вызывает FD3D12ResourceLocation::TransferOwnership(UniformBuffer->ResourceLocation, UpdatedLocation)
143 Если (UniformBuffer->View)
145   Объявляет — const uint32 NumBytes = Align(UniformBuffer->GetLayout().ConstantBufferSize, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT);
146   Вызывает UniformBuffer->View->UpdateView(Contexts, &UniformBuffer->ResourceLocation, 0, NumBytes)
150 Вызывает UniformBuffer->UniformBufferUpdated(Contexts)
```

<a id="sym-1269444"></a>

## FD3D12DynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 153 · function

```
void FD3D12DynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 153–233

```
155 Вызывает check(UniformBufferRHI)
157 Объявляет — const FRHIUniformBufferLayout& Layout = UniformBufferRHI->GetLayout();
158 Вызывает ValidateShaderParameterResourcesRHI(Contents, Layout)
160 Объявляет — const bool bBypass = RHICmdList.Bypass();
162 Объявляет — FD3D12UniformBuffer* FirstUniformBuffer = ResourceCast(UniformBufferRHI);
164 Объявляет — const uint32 NumBytes = Layout.ConstantBufferSize;
166 Объявляет — TArrayView<FRHIResource*> CmdListResources;
168 Если (const int32 NumResources = Layout.Resources.Num())
170   Записывает в CmdListResources значение bBypass ? TArrayView<FRHIResource*>((FRHIResource**)FMemory_Alloca(sizeof(FRHIResource*) * NumResources), NumResources) : RHICmdList.AllocArrayUninitialized<FRHIResource*>(NumResources)
174   Цикл — for (int32 Index = 0; Index < NumResources; Index++)
176     Объявляет — const FRHIUniformBufferResource& Parameter = Layout.Resources[Index];
177     Записывает в CmdListResources[Index] значение GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType)
182 Перебор — for (FD3D12UniformBuffer& UniformBuffer : *FirstUniformBuffer)
184   Вызывает check(UniformBuffer.GetResourceTable().Num() == CmdListResources.Num())
186   Объявляет — FD3D12Device* Device = UniformBuffer.GetParentDevice();
188   Объявляет — FD3D12ResourceLocation UpdatedResourceLocation(Device);
190   Если (NumBytes > 0)
192     Объявляет — void* MappedData = nullptr;
194     Если (UniformBuffer.UniformBufferUsage == UniformBuffer_MultiFrame)
196       Объявляет — FD3D12UploadHeapAllocator& Allocator = GetAdapter().GetUploadHeapAllocator(Device->GetGPUIndex());
197       Записывает в MappedData значение Allocator.AllocUploadResource(NumBytes, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT, UpdatedResourceLocation)
199     Иначе
201       Объявляет — FD3D12FastConstantAllocator& Allocator = GetAdapter().GetTransientUniformBufferAllocator();
203       Записывает в MappedData значение Allocator.Allocate(NumBytes, UpdatedResourceLocation, nullptr)
206     Вызывает check(MappedData != nullptr)
207     Вызывает UE::RHICore::UpdateUniformBufferConstants(MappedData, Contents, Layout, AreBindlessUniformConstantsEnabled(Device))
210   Если (!bBypass)
212     Перебор — for (FRHIResource* Resource : CmdListResources)
214       Вызывает Resource->AddRef()
219   Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FD3D12DynamicRHI::RHIUpdateUniformBuffer"), [bReleaseResources = !bBypass, UniformBuffer = &UniformBuffer, UpdatedLocation = MoveTemp(UpdatedResourceLocation), CmdListResources = MoveTemp(CmdListResources)](const FRHIContextArray& Contexts) mutable { DoUpdateD3D12UniformBuffer(Contexts, UniformBuffer, MoveTemp(UpdatedLocation), CmdListResources); if (bReleaseResources) { for (FRHIResource* Resource : CmdListResources) { Resource->Release(); } } })
```

<a id="sym-1269445"></a>

## FD3D12DynamicRHI::RHIUpdateUniformBuffer::__anonc06146fb0202

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 221 · function

```
FD3D12DynamicRHI::RHIUpdateUniformBuffer::__anonc06146fb0202(const FRHIContextArray& Contexts)
```

Лямбда AST · строки 221–231

```
220 Захват лямбды — [bReleaseResources = !bBypass, UniformBuffer = &UniformBuffer, UpdatedLocation = MoveTemp(UpdatedResourceLocation), CmdListResources = MoveTemp(CmdListResources)]
222 Вызывает DoUpdateD3D12UniformBuffer(Contexts, UniformBuffer, MoveTemp(UpdatedLocation), CmdListResources)
224 Если (bReleaseResources)
226   Перебор — for (FRHIResource* Resource : CmdListResources)
228     Вызывает Resource->Release()
```

<a id="sym-1269446"></a>

## FD3D12UniformBuffer::~FD3D12UniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 235 · function

```
FD3D12UniformBuffer::~FD3D12UniformBuffer()
```

AST · строки 235–255

```
237 Вызывает check(IsInRHIThread() || IsInRenderingThread())
239 Если (!UpdateListeners.IsEmpty())
245   Цикл с условием — while (!UpdateListeners.IsEmpty())
247     Вызывает UpdateListeners.Pop()->RemoveListener(this)
251 Объявляет — int64 BufferSize = ResourceLocation.GetSize();
252 Вызывает DEC_MEMORY_STAT_BY(STAT_UniformBufferMemory, BufferSize)
254 Операция — delete View
```

<a id="sym-1269447"></a>

## FD3D12UniformBuffer::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12UniformBuffer.cpp, строка 257 · function

```
FRHIDescriptorHandle FD3D12UniformBuffer::GetBindlessHandle() const
```

AST · строки 257–260

```
259 Возвращает View ? View->GetBindlessHandle() : FRHIDescriptorHandle()
```

<a id="sym-1269448"></a>

## FD3D12DynamicRHI::ForEachDevice

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 35 · function

```
void FD3D12DynamicRHI::ForEachDevice(ID3D12Device * inDevice,const PerDeviceFunction & pfPerDeviceFunction)
```

AST · строки 35–48

```
37 Если (FD3D12Adapter* const D3D12Adapter = ChosenAdapter.Get())
39   Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
41     Объявляет — FD3D12Device* D3D12Device = D3D12Adapter->GetDevice(GPUIndex);
42     Если (inDevice == nullptr || D3D12Device->GetDevice() == inDevice)
44       Вызывает pfPerDeviceFunction(D3D12Device)
```

<a id="sym-1269449"></a>

## ShouldSetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 50 · function

```
bool ShouldSetD3D12ResourceName(const FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 50–58

```
52 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
54   Возвращает ResourceLocation.GetResource() && (ResourceLocation.GetResource()->RequiresResourceStateTracking() || ResourceLocation.GetType() == FD3D12ResourceLocation::ResourceLocationType::eStandAlone)
55   Ветка препроцессора — #else
56     Возвращает false
```

<a id="sym-1269450"></a>

## SetD3D12ObjectName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 60 · function

```
void SetD3D12ObjectName(ID3D12Object * Object,const TCHAR * Name)
```

AST · строки 60–68

```
62 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
63   Если (Object && Name)
65     Вызывает VERIFYD3D12RESULT(Object->SetName(Name))
```

<a id="sym-1269451"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 70 · function

```
void SetD3D12ResourceName(FD3D12Resource * Resource,const TCHAR * Name)
```

AST · строки 70–78

```
72 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
73   Если (Resource)
75     Вызывает Resource->SetName(Name)
```

<a id="sym-1269452"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 80 · function

```
void SetD3D12ResourceName(FD3D12ResourceLocation & ResourceLocation,const TCHAR * Name)
```

AST · строки 80–88

```
82 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
83   Если (ShouldSetD3D12ResourceName(ResourceLocation))
85     Вызывает SetD3D12ResourceName(ResourceLocation.GetResource(), Name)
```

<a id="sym-1269453"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 90 · function

```
void SetD3D12ResourceName(FD3D12Buffer * Buffer,const TCHAR * Name)
```

AST · строки 90–96

```
92 Если (Buffer)
94   Вызывает SetD3D12ResourceName(Buffer->ResourceLocation, Name)
```

<a id="sym-1269454"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 98 · function

```
void SetD3D12ResourceName(FD3D12Texture * Texture,const TCHAR * Name)
```

AST · строки 98–104

```
100 Если (Texture)
102   Вызывает SetD3D12ResourceName(Texture->ResourceLocation, Name)
```

<a id="sym-1269455"></a>

## GetD312ObjectName

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 106 · function

```
FString GetD312ObjectName(ID3D12Object * const Object)
```

AST · строки 106–126

```
108 Ветка препроцессора — #if NAME_OBJECTS
109   Если (Object == nullptr)
110     Возвращает FString("Unknown Resource")
112   Операция — #define MAX_OBJECT_NAME_LEN 512
114   Объявляет — TCHAR OutName[MAX_OBJECT_NAME_LEN];
115   Объявляет — UINT size = MAX_OBJECT_NAME_LEN;
116   Объявляет — HRESULT hr = Object->GetPrivateData(WKPDID_D3DDebugObjectNameW, &size, OutName);
117   Вызывает check(size <= MAX_OBJECT_NAME_LEN)
119   Если (hr != S_OK)
120     Возвращает FString("Unknown Resource")
122   Возвращает FString(OutName)
123   Ветка препроцессора — #else
124     Возвращает FString()
```

<a id="sym-1269456"></a>

## GetD3D12DeviceHungErrorString

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 128 · function

```
FString GetD3D12DeviceHungErrorString(HRESULT ErrorCode)
```

AST с фрагментами · строки 128–144

```
130 Объявляет — FString ErrorCodeText;
132 Выбор ветви — switch (ErrorCode)
134   Вызывает D3DERR(DXGI_ERROR_DEVICE_HUNG)
135   Вызывает D3DERR(DXGI_ERROR_DEVICE_REMOVED)
136   Вызывает D3DERR(DXGI_ERROR_DEVICE_RESET)
137   Вызывает D3DERR(DXGI_ERROR_DRIVER_INTERNAL_ERROR)
138   Вызывает D3DERR(DXGI_ERROR_INVALID_CALL)
139   Ветка default
140     Записывает в ErrorCodeText значение FString::Printf(TEXT("%08X"), (int32)ErrorCode)
143 Возвращает ErrorCodeText
```

<a id="sym-1269457"></a>

## GetD3D12ErrorString

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 146 · function

```
FString GetD3D12ErrorString(HRESULT ErrorCode,ID3D12Device * Device)
```

AST с фрагментами · строки 146–176

```
148 Объявляет — FString ErrorCodeText;
150 Выбор ветви — switch (ErrorCode)
152   Вызывает D3DERR(S_OK)
153   Вызывает D3DERR(D3D11_ERROR_FILE_NOT_FOUND)
154   Вызывает D3DERR(D3D11_ERROR_TOO_MANY_UNIQUE_STATE_OBJECTS)
155   Вызывает D3DERR(E_FAIL)
156   Вызывает D3DERR(E_INVALIDARG)
157   Вызывает D3DERR(E_OUTOFMEMORY)
158   Вызывает D3DERR(DXGI_ERROR_INVALID_CALL)
159   Вызывает D3DERR(DXGI_ERROR_WAS_STILL_DRAWING)
160   Вызывает D3DERR(E_NOINTERFACE)
161   Вызывает D3DERR(DXGI_ERROR_DEVICE_REMOVED)
162   Ветка препроцессора — #if PLATFORM_WINDOWS
163     Фрагмент с неоднозначным синтаксисом — EMBED_DXGI_ERROR_LIST(D3DERR, )
165   Ветка default
166     Записывает в ErrorCodeText значение FString::Printf(TEXT("%08X"), (int32)ErrorCode)
169 Если (ErrorCode == DXGI_ERROR_DEVICE_REMOVED && Device)
171   Объявляет — HRESULT hResDeviceRemoved = Device->GetDeviceRemovedReason();
172   Обновляет ErrorCodeText операцией += с FString(" with Reason: ") + GetD3D12DeviceHungErrorString(hResDeviceRemoved)
175 Возвращает ErrorCodeText
```

<a id="sym-1269458"></a>

## GetD3D12TextureFlagString

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 180 · function

```
FString GetD3D12TextureFlagString(uint32 TextureFlags)
```

AST · строки 180–204

```
182 Объявляет — FString TextureFormatText;
184 Если (TextureFlags & D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET)
186   Обновляет TextureFormatText операцией += с TEXT("D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET ")
189 Если (TextureFlags & D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)
191   Обновляет TextureFormatText операцией += с TEXT("D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL ")
194 Если (TextureFlags & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
196   Обновляет TextureFormatText операцией += с TEXT("D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE ")
199 Если (TextureFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
201   Обновляет TextureFormatText операцией += с TEXT("D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS ")
203 Возвращает TextureFormatText
```

<a id="sym-1269459"></a>

## GetBreadcrumbContexts

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 208 · function

```
TArrayView<D3D12_DRED_BREADCRUMB_CONTEXT> GetBreadcrumbContexts(const D3D12_AUTO_BREADCRUMB_NODE * Node)
```

AST · строки 208–211

```
210 Возвращает {}
```

<a id="sym-1269460"></a>

## GetBreadcrumbContexts

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 213 · function

```
TArrayView<D3D12_DRED_BREADCRUMB_CONTEXT> GetBreadcrumbContexts(const D3D12_AUTO_BREADCRUMB_NODE1 * Node)
```

AST · строки 213–216

```
215 Возвращает MakeArrayView<D3D12_DRED_BREADCRUMB_CONTEXT>(Node->pBreadcrumbContexts, Node->BreadcrumbContextsCount)
```

<a id="sym-1269461"></a>

## FDred_1_1::FDred_1_1

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 220 · function

```
FDred_1_1::FDred_1_1(ID3D12Device * Device)
```

AST · строки 220–230

```
222 Если (SUCCEEDED(Device->QueryInterface(IID_PPV_ARGS(Data.GetInitReference()))))
224   Объявляет — D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT DredAutoBreadcrumbsOutput;
225   Если (SUCCEEDED(Data->GetAutoBreadcrumbsOutput(&DredAutoBreadcrumbsOutput)))
227     Записывает в BreadcrumbHead значение DredAutoBreadcrumbsOutput.pHeadAutoBreadcrumbNode
```

<a id="sym-1269462"></a>

## FDred_1_2::FDred_1_2

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 237 · function

```
FDred_1_2::FDred_1_2(ID3D12Device * Device)
```

AST · строки 237–247

```
239 Если (SUCCEEDED(Device->QueryInterface(IID_PPV_ARGS(Data.GetInitReference()))))
241   Объявляет — D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT1 DredAutoBreadcrumbsOutput;
242   Если (SUCCEEDED(Data->GetAutoBreadcrumbsOutput1(&DredAutoBreadcrumbsOutput)))
244     Записывает в BreadcrumbHead значение DredAutoBreadcrumbsOutput.pHeadAutoBreadcrumbNode
```

<a id="sym-1269463"></a>

## UE_ARRAY_COUNT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 305 · prototype

```
static_assert (==D3D12_AUTO_BREADCRUMB_OP_SETPROGRAM+1,"OpNames array length mismatch") UE_ARRAY_COUNT(BreadcrumbOpNames)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1269464"></a>

## CalculateDREDUnknownActiveScopes

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 314 · function

```
uint32 CalculateDREDUnknownActiveScopes(const FDredNode_T * DredNode)
```

AST · строки 314–336

```
316 Вызывает check(DredNode)
318 Объявляет — int32 NumOpenEvents = 0;
319 Объявляет — int32 MaxUnknownActiveScopes = 0;
320 Цикл — for (uint32 Op = 0; Op < DredNode->BreadcrumbCount; ++Op)
322   Объявляет — D3D12_AUTO_BREADCRUMB_OP BreadcrumbOp = DredNode->pCommandHistory[Op];
323   Если (BreadcrumbOp == D3D12_AUTO_BREADCRUMB_OP_BEGINEVENT)
325     Операция — NumOpenEvents++
327   Иначе
327     Если (BreadcrumbOp == D3D12_AUTO_BREADCRUMB_OP_ENDEVENT)
329       Операция — NumOpenEvents--
332   Записывает в MaxUnknownActiveScopes значение FMath::Min(NumOpenEvents, MaxUnknownActiveScopes)
335 Возвращает FMath::Abs(MaxUnknownActiveScopes)
```

<a id="sym-1269465"></a>

## CollectDREDBreadcrumbNodes

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 339 · function

```
FGPUBreadcrumbCrashData::FQueueData CollectDREDBreadcrumbNodes(const FDredNode_T * DredNode)
```

AST · строки 339–452

```
341 Вызывает check(DredNode && DredNode->pLastBreadcrumbValue)
342 Объявляет — uint32 LastCompletedOp = *DredNode->pLastBreadcrumbValue;
343 Если (LastCompletedOp == DredNode->BreadcrumbCount || LastCompletedOp == 0)
345   Возвращает {}
348 Объявляет — TMap<uint32, const wchar_t*> ContextStrings;
349 Перебор — for (const D3D12_DRED_BREADCRUMB_CONTEXT& Context : GetBreadcrumbContexts(DredNode))
351   Вызывает ContextStrings.Add(Context.BreadcrumbIndex, Context.pContextString)
354 Операция — using EState = FGPUBreadcrumbCrashData::EState;
355 Операция — struct FBreadcrumbNode { TOptional<EState> State {}; FString Name; TArray<FBreadcrumbNode> Children; }
363 Объявляет — FBreadcrumbNode Root;
364 Объявляет — TArray<FBreadcrumbNode*> ParentChain = { &Root };
367 Объявляет — uint32 NumOpenScopes = CalculateDREDUnknownActiveScopes(DredNode);
368 Цикл — for (uint32 i = 0; i < NumOpenScopes; ++i)
370   Объявляет — FBreadcrumbNode& UnknownNode = ParentChain.Last()->Children.Emplace_GetRef();
371   Записывает в UnknownNode.Name значение TEXT("Unknown event")
372   Записывает в UnknownNode.State значение EState::Active
373   Вызывает ParentChain.Push(&UnknownNode)
376 Цикл — for (uint32 Op = 0; Op < DredNode->BreadcrumbCount; ++Op)
378   Объявляет — D3D12_AUTO_BREADCRUMB_OP BreadcrumbOp = DredNode->pCommandHistory[Op];
379   Объявляет — bool bCompleted = Op < LastCompletedOp;
380   Объявляет — auto OpContextStr = ContextStrings.Find(Op);
382   Если (BreadcrumbOp == D3D12_AUTO_BREADCRUMB_OP_BEGINEVENT)
385     Объявляет — FBreadcrumbNode& BreadcrumbNode = ParentChain.Last()->Children.Emplace_GetRef();
386     Записывает в BreadcrumbNode.Name значение OpContextStr ? *OpContextStr : TEXT("Unknown event")
387     Записывает в BreadcrumbNode.State значение bCompleted ? EState::Active : EState::NotStarted
389     Вызывает ParentChain.Push(&BreadcrumbNode)
391   Иначе
391     Если (BreadcrumbOp == D3D12_AUTO_BREADCRUMB_OP_ENDEVENT)
393       Объявляет — FBreadcrumbNode* Parent = ParentChain.Pop();
394       Если (!Parent->State.IsSet())
399         Возвращает {}
404       Если (bCompleted && Parent->State == EState::Active)
406         Записывает в Parent->State значение EState::Finished
409     Иначе
412       Объявляет — const TCHAR* OpName = (BreadcrumbOp < UE_ARRAY_COUNT(BreadcrumbOpNames)) ? BreadcrumbOpNames[BreadcrumbOp] : TEXT("Unknown Op");
414       Объявляет — FBreadcrumbNode& BreadcrumbNode = ParentChain.Last()->Children.Emplace_GetRef();
415       Если (OpContextStr)
417         Записывает в BreadcrumbNode.Name значение FString::Printf(TEXT("%s [%s]"), OpName, *OpContextStr)
419       Иначе
421         Записывает в BreadcrumbNode.Name значение OpName
423       Записывает в BreadcrumbNode.State значение bCompleted ? EState::Finished : EState::NotStarted
427 Объявляет — FGPUBreadcrumbCrashData::FQueueData Result {};
429 Если (!Root.Children.IsEmpty())
431   Объявляет — FGPUBreadcrumbCrashData::FSerializer Serializer;
432   Перебор — for (FBreadcrumbNode const& ActualRoot : Root.Children)
434     Объявляет — auto Recurse = [&](FBreadcrumbNode const& Current, auto& Recurse) -> void { Serializer.BeginNode(Current.Name, *Current.State); for (FBreadcrumbNode const& Child : Current.Children) { Recurse(Child, Recurse); } Serializer.EndNode(); };
445     Вызывает Recurse(ActualRoot, Recurse)
448   Записывает в Result значение Serializer.GetResult()
451 Возвращает Result
```

<a id="sym-1269466"></a>

## CollectDREDBreadcrumbNodes::__anonbaab5bff0102

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 435 · function

```
void CollectDREDBreadcrumbNodes::__anonbaab5bff0102(FBreadcrumbNode const& Current, auto& Recurse)
```

Лямбда AST · строки 435–444

```
434 Захват лямбды — [&]
436 Вызывает Serializer.BeginNode(Current.Name, *Current.State)
438 Перебор — for (FBreadcrumbNode const& Child : Current.Children)
440   Вызывает Recurse(Child, Recurse)
443 Вызывает Serializer.EndNode()
```

<a id="sym-1269467"></a>

## LogDREDData

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 456 · function

```
bool LogDREDData(ID3D12Device * Device,bool bTrackingAllAllocations,D3D12_GPU_VIRTUAL_ADDRESS & OutPageFaultGPUAddress)
```

AST · строки 456–631

```
459 Объявляет — static const TCHAR* AllocTypesNames[] = { TEXT("CommandQueue"), TEXT("CommandAllocator"), TEXT("PipelineState"), TEXT("CommandList"), TEXT("Fence"), TEXT("DescriptorHeap"), TEXT("Heap"), TEXT("Unknown"), // Unknown type - missing enum value in D3D12_DRED_ALLOCATION_TYPE TEXT("QueryHeap"), TEXT("CommandSignature"), TEXT("PipelineLibrary"), TEXT("VideoDecoder"), TEXT("Unknown"), // Unknown type - missing enum value in D3D12_DRED_ALLOCATION_TYPE TEXT("VideoProcessor"), TEXT("Unknown"), // Unknown type - missing enum value in D3D12_DRED_ALLOCATION_TYPE TEXT("Resource"), TEXT("Pass"), TEXT("CryptoSession"), TEXT("CryptoSessionPolicy"), TEXT("ProtectedResourceSession"), TEXT("VideoDecoderHeap"), TEXT("CommandPool"), TEXT("CommandRecorder"), TEXT("StateObjectr"), TEXT("MetaCommand"), TEXT("SchedulingGroup"), TEXT("VideoMotionEstimator"), TEXT("VideoMotionVectorHeap"), TEXT("VideoExtensionCommand"), };
491 Операция — static_assert(UE_ARRAY_COUNT(AllocTypesNames) == D3D12_DRED_ALLOCATION_TYPE_VIDEO_EXTENSION_COMMAND - D3D12_DRED_ALLOCATION_TYPE_COMMAND_QUEUE + 1, "AllocTypes array length mismatch");
493 Объявляет — bool bHasValidBreadcrumbData = false;
494 Объявляет — FDred_T Dred(Device);
495 Если (Dred.Data.IsValid())
497   Если (Dred.BreadcrumbHead)
499     Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: Last tracked GPU operations:")
501     Объявляет — FGPUBreadcrumbCrashData CrashData(TEXT("DRED"));
503     Объявляет — FString ContextStr;
504     Объявляет — TMap<int32, const wchar_t*> ContextStrings;
506     Объявляет — uint32 TracedCommandLists = 0;
507     Объявляет — auto Node = Dred.BreadcrumbHead;
508     Цикл с условием — while (Node && Node->pLastBreadcrumbValue)
510       Объявляет — int32 LastCompletedOp = *Node->pLastBreadcrumbValue;
512       Если (LastCompletedOp != Node->BreadcrumbCount && LastCompletedOp != 0)
514         Записывает в bHasValidBreadcrumbData значение true
515         Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: Commandlist \"%ls\" on CommandQueue \"%ls\", %d completed of %d", Node->pCommandListDebugNameW, Node->pCommandQueueDebugNameW, LastCompletedOp, Node->BreadcrumbCount)
516         Операция — TracedCommandLists++
518         Объявляет — int32 FirstOp = FMath::Max(LastCompletedOp - 100, 0);
519         Объявляет — int32 LastOp = FMath::Min(LastCompletedOp + 20, int32(Node->BreadcrumbCount) - 1);
521         Вызывает ContextStrings.Reset()
522         Перебор — for (const D3D12_DRED_BREADCRUMB_CONTEXT& Context : GetBreadcrumbContexts(Node))
524           Вызывает ContextStrings.Add(Context.BreadcrumbIndex, Context.pContextString)
527         Цикл — for (int32 Op = FirstOp; Op <= LastOp; ++Op)
529           Объявляет — D3D12_AUTO_BREADCRUMB_OP BreadcrumbOp = Node->pCommandHistory[Op];
531           Объявляет — auto OpContextStr = ContextStrings.Find(Op);
532           Если (OpContextStr)
534             Записывает в ContextStr значение " ["
535             Обновляет ContextStr операцией += с *OpContextStr
536             Обновляет ContextStr операцией += с "]"
538           Иначе
540             Вызывает ContextStr.Reset()
543           Объявляет — const TCHAR* OpName = (BreadcrumbOp < UE_ARRAY_COUNT(BreadcrumbOpNames)) ? BreadcrumbOpNames[BreadcrumbOp] : TEXT("Unknown Op");
544           Вызывает UE_LOGF(LogD3D12RHI, Error, "\tOp: %d, %ls%ls%ls", Op, OpName, *ContextStr, (Op + 1 == LastCompletedOp) ? TEXT(" - LAST COMPLETED") : TEXT(""))
548         Если (FGPUBreadcrumbCrashData::FQueueData QueueData = CollectDREDBreadcrumbNodes(Node))
550           Вызывает CrashData.Queues.FindOrAdd(Node->pCommandQueueDebugNameW, MoveTemp(QueueData))
554       Записывает в Node значение Node->pNext
557     Если (CrashData.Queues.Num())
559       Вызывает FGenericCrashContext::SetGPUBreadcrumbs(MoveTemp(CrashData))
562     Если (TracedCommandLists == 0)
564       Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: No command list found with active outstanding operations (all finished or not started yet).")
567   Иначе
569     Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: No breadcrumb head found.")
572   Вызывает FPlatformCrashContext::SetEngineData(TEXT("RHI.DREDHasBreadcrumbData"), bHasValidBreadcrumbData ? TEXT("true") : TEXT("false"))
574   Объявляет — bool bHasValidPageFaultData = false;
575   Объявляет — D3D12_DRED_PAGE_FAULT_OUTPUT DredPageFaultOutput;
576   Если (SUCCEEDED(Dred.Data->GetPageFaultAllocationOutput(&DredPageFaultOutput)) && DredPageFaultOutput.PageFaultVA != 0)
578     Записывает в bHasValidPageFaultData значение true
579     Записывает в OutPageFaultGPUAddress значение DredPageFaultOutput.PageFaultVA
580     Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: PageFault at VA GPUAddress \"0x%llX\"", (long long)DredPageFaultOutput.PageFaultVA)
582     Объявляет — const D3D12_DRED_ALLOCATION_NODE* Node = DredPageFaultOutput.pHeadExistingAllocationNode;
583     Если (Node)
585       Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: Active objects with VA ranges that match the faulting VA:")
586       Цикл с условием — while (Node)
590         Если (!bTrackingAllAllocations || Node->ObjectNameW)
592           Объявляет — int32 alloc_type_index = Node->AllocationType - D3D12_DRED_ALLOCATION_TYPE_COMMAND_QUEUE;
593           Объявляет — const TCHAR* AllocTypeName = (alloc_type_index < UE_ARRAY_COUNT(AllocTypesNames)) ? AllocTypesNames[alloc_type_index] : TEXT("Unknown Alloc");
594           Вызывает UE_LOGF(LogD3D12RHI, Error, "\tName: %ls (Type: %ls)", Node->ObjectNameW, AllocTypeName)
596         Записывает в Node значение Node->pNext
600     Записывает в Node значение DredPageFaultOutput.pHeadRecentFreedAllocationNode
601     Если (Node)
603       Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: Recent freed objects with VA ranges that match the faulting VA:")
604       Цикл с условием — while (Node)
607         Если (!bTrackingAllAllocations || Node->ObjectNameW)
609           Объявляет — int32 alloc_type_index = Node->AllocationType - D3D12_DRED_ALLOCATION_TYPE_COMMAND_QUEUE;
610           Объявляет — const TCHAR* AllocTypeName = (alloc_type_index < UE_ARRAY_COUNT(AllocTypesNames)) ? AllocTypesNames[alloc_type_index] : TEXT("Unknown Alloc");
611           Вызывает UE_LOGF(LogD3D12RHI, Error, "\tName: %ls (Type: %ls)", Node->ObjectNameW, AllocTypeName)
614         Записывает в Node значение Node->pNext
618   Иначе
620     Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: No PageFault data.")
623   Вызывает FPlatformCrashContext::SetEngineData(TEXT("RHI.DREDHasPageFaultData"), bHasValidPageFaultData ? TEXT("true") : TEXT("false"))
625   Возвращает true
627 Иначе
629   Возвращает false
```

<a id="sym-1269468"></a>

## D3D12RHI::MakeResourceDescDebugString

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 638 · function

```
FString D3D12RHI::MakeResourceDescDebugString(const D3D12_RESOURCE_DESC & Desc)
```

AST с фрагментами · строки 638–655

```
640 Объявляет — FString ResourceDescString;
641 Выбор ветви — switch (Desc.Dimension)
643   Ветка default
644     Записывает в ResourceDescString значение TEXT("Unknown")
645     Выходит из ближайшего цикла или switch — break;
646   Ветка D3D12_RESOURCE_DIMENSION_BUFFER
647     Записывает в ResourceDescString значение FString::Printf(TEXT("Buffer %" UINT64_FMT " bytes"), Desc.Width)
648     Выходит из ближайшего цикла или switch — break;
649   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE1D
650   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE2D
651   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE3D
652     Записывает в ResourceDescString значение FString::Printf(TEXT("Texture %" UINT64_FMT "x%dx%d %s"), Desc.Width, Desc.Height, Desc.DepthOrArraySize, LexToString(Desc.Format))
654 Возвращает ResourceDescString
```

<a id="sym-1269469"></a>

## D3D12RHI::LogPageFaultData

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 657 · function

```
void D3D12RHI::LogPageFaultData(FD3D12Adapter * InAdapter,FD3D12Device * InDevice,D3D12_GPU_VIRTUAL_ADDRESS InPageFaultAddress)
```

AST · строки 657–739

```
659 Если (InPageFaultAddress == 0)
661   Завершает вызов без значения
664 Объявляет — FD3D12ManualFence& FrameFence = InAdapter->GetFrameFence();
666 Вызывает UE_LOGF(LogD3D12RHI, Error, "PageFault: PageFault at VA GPUAddress \"0x%llX\" (GPU %d)", (long long)InPageFaultAddress, InDevice->GetGPUIndex())
667 Объявляет — uint64 CachedFenceValue = FrameFence.GetCompletedFenceValue(false);
668 Объявляет — uint64 ActualFenceValue = FrameFence.GetCompletedFenceValue(true);
669 Объявляет — uint64 NextFenceValue = FrameFence.GetNextFenceToSignal();
670 Вызывает UE_LOGF(LogD3D12RHI, Error, "PageFault: Last completed frame ID: %lld (cached: %lld) - Current frame ID: %lld", ActualFenceValue, CachedFenceValue, NextFenceValue)
671 Вызывает UE_LOGF(LogD3D12RHI, Error, "PageFault: Logging all resource enabled: %ls", InAdapter->IsTrackingAllAllocations() ? TEXT("Yes") : TEXT("No"))
674 Объявляет — static const int64 CheckRangeRadius = 16 * 1024 * 1024;
675 Объявляет — TArray<FD3D12Adapter::FAllocatedResourceResult> OverlappingResources;
676 Вызывает InAdapter->FindResourcesNearGPUAddress(InPageFaultAddress, CheckRangeRadius, OverlappingResources)
677 Вызывает UE_LOGF(LogD3D12RHI, Error, "PageFault: Found %d active tracked resources in %3.2f MB range of page fault address", OverlappingResources.Num(), CheckRangeRadius / (1024.0f * 1024))
678 Если (OverlappingResources.Num() > 0)
680   Объявляет — uint32 PrintCount = FMath::Min(OverlappingResources.Num(), 100);
681   Цикл — for (uint32 Index = 0; Index < PrintCount; ++Index)
683     Объявляет — FD3D12Adapter::FAllocatedResourceResult OverlappingResource = OverlappingResources[Index];
684     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS ResourceAddress = OverlappingResource.Allocation->GetGPUVirtualAddress();
686     Объявляет — const FD3D12Resource* Resource = OverlappingResource.Allocation->GetResource();
687     Объявляет — FString ResourceDescString = MakeResourceDescDebugString(Resource->GetDesc());
689     Вызывает UE_LOGF(LogD3D12RHI, Error, "\tGPU Address: [0x%llX .. 0x%llX] - Size: %lld bytes, %3.2f MB - Distance to page fault: %lld bytes, %3.2f MB - Transient: %d - Name: %ls - Desc: %ls", (uint64)ResourceAddress, (uint64)ResourceAddress + OverlappingResource.Allocation->GetSize(), OverlappingResource.Allocation->GetSize(), OverlappingResource.Allocation->GetSize() / (1024.0f * 1024), OverlappingResource.Distance, OverlappingResource.Distance / (1024.0f * 1024), OverlappingResource.Allocation->IsTransient(), *Resource->GetName().ToString(), *ResourceDescString)
703 Объявляет — TArray<FD3D12Heap*> OverlappingHeaps;
704 Вызывает InAdapter->FindHeapsContainingGPUAddress(InPageFaultAddress, OverlappingHeaps)
705 Вызывает UE_LOGF(LogD3D12RHI, Error, "PageFault: Found %d active heaps containing page fault address", OverlappingHeaps.Num())
706 Цикл — for (int32 Index = 0; Index < OverlappingHeaps.Num(); ++Index)
708   Объявляет — FD3D12Heap* Heap = OverlappingHeaps[Index];
709   Вызывает UE_LOGF(LogD3D12RHI, Error, "\tGPU Address: \"0x%llX\" - Size: %3.2f MB - Name: %ls", (long long)Heap->GetGPUVirtualAddress(), Heap->GetHeapDesc().SizeInBytes / (1024.0f * 1024), *(Heap->GetName().ToString()))
714 Объявляет — TArray<FD3D12Adapter::FReleasedAllocationData> ReleasedResources;
715 Вызывает InAdapter->FindReleasedAllocationData(InPageFaultAddress, ReleasedResources)
716 Вызывает UE_LOGF(LogD3D12RHI, Error, "PageFault: Found %d released resources containing the page fault address during last 100 frames", ReleasedResources.Num())
717 Если (ReleasedResources.Num() > 0)
719   Объявляет — uint32 PrintCount = FMath::Min(ReleasedResources.Num(), 100);
720   Цикл — for (uint32 Index = 0; Index < PrintCount; ++Index)
722     Объявляет — FD3D12Adapter::FReleasedAllocationData& AllocationData = ReleasedResources[Index];
724     Объявляет — FString ResourceDescString = MakeResourceDescDebugString(AllocationData.ResourceDesc);
726     Вызывает UE_LOGF(LogD3D12RHI, Error, "\tGPU Address: [0x%llX .. 0x%llX] - Size: %lld bytes, %3.2f MB - FrameID: %4lld - DefragFree: %d - Transient: %d - Heap: %d - Name: %ls - Desc: %ls", (uint64)AllocationData.GPUVirtualAddress, (uint64)AllocationData.GPUVirtualAddress + AllocationData.AllocationSize, AllocationData.AllocationSize, AllocationData.AllocationSize / (1024.0f * 1024), AllocationData.ReleasedFrameID, AllocationData.bDefragFree, AllocationData.bTransient, AllocationData.bHeap, *AllocationData.ResourceName.ToString(), *ResourceDescString)
```

<a id="sym-1269470"></a>

## LogMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 743 · function

```
void LogMemoryStats(FD3D12Adapter * InAdapter)
```

AST · строки 743–752

```
745 Объявляет — const FRHIMemoryStats& MemoryStats = InAdapter->GetMemoryStats();
747 Вызывает UE_LOGF(LogD3D12RHI, Error, "Video Memory Stats from frame ID %lld:", InAdapter->GetMemoryStatsUpdateFrame())
748 Вызывает UE_LOGF(LogD3D12RHI, Error, "\tLocal Budget:\t%7.2f MB", MemoryStats.BudgetLocal / (1024.0f * 1024))
749 Вызывает UE_LOGF(LogD3D12RHI, Error, "\tLocal Used:\t%7.2f MB", MemoryStats.UsedLocal / (1024.0f * 1024))
750 Вызывает UE_LOGF(LogD3D12RHI, Error, "\tSystem Budget:\t%7.2f MB", MemoryStats.BudgetSystem / (1024.0f * 1024))
751 Вызывает UE_LOGF(LogD3D12RHI, Error, "\tSystem Used:\t%7.2f MB", MemoryStats.UsedSystem / (1024.0f * 1024))
```

<a id="sym-1269471"></a>

## FD3D12DynamicRHI::TerminateOnOutOfMemory

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 758 · function

```
void FD3D12DynamicRHI::TerminateOnOutOfMemory(ID3D12Device * InDevice,HRESULT D3DResult,bool bCreatingTextures)
```

AST · строки 758–825

```
760 Ветка препроцессора — #if PLATFORM_WINDOWS
762   Объявляет — FD3D12Adapter* Adapter = nullptr;
763   Вызывает ForEachDevice(InDevice, [&](FD3D12Device* IterationDevice) { if (InDevice == IterationDevice->GetDevice()) { Adapter = IterationDevice->GetParentAdapter(); } })
772   Если (!Adapter && ChosenAdapter.IsValid())
774     Вызывает check(!InDevice)
775     Записывает в Adapter значение ChosenAdapter.Get()
778   Если (Adapter)
780     Объявляет — const auto& CurrentMemoryStats = Adapter->GetMemoryStats();
781     Вызывает FCoreDelegates::GetGPUOutOfMemoryDelegate().Broadcast(CurrentMemoryStats.BudgetLocal, CurrentMemoryStats.UsedLocal)
784   Если (!FApp::IsUnattended())
786     Если (bCreatingTextures)
788       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *LOCTEXT("OutOfVideoMemoryTextures", "Out of video memory trying to allocate a texture! Make sure your video card has the minimum required memory, try lowering the resolution and/or closing other applications that are running. Exiting...").ToString(), TEXT("Error"))
790     Иначе
792       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *NSLOCTEXT("D3D12RHI", "OutOfMemory", "Out of video memory trying to allocate a rendering resource. Make sure your video card has the minimum required memory, try lowering the resolution and/or closing other applications that are running. Exiting...").ToString(), TEXT("Error"))
796   Ветка препроцессора — #if STATS
797     Ветка препроцессора — #if WITH_ENGINE
798       Вызывает GetRendererModule().DebugLogOnCrash()
802   Объявляет — static IConsoleVariable* GPUCrashOOM = IConsoleManager::Get().FindConsoleVariable(TEXT("r.GPUCrashOnOutOfMemory"));
803   Объявляет — const bool bGPUCrashOOM = GPUCrashOOM && GPUCrashOOM->GetInt();
805   Вызывает ForEachDevice(InDevice, [&](FD3D12Device* IterationDevice) { FD3D12Adapter* Adapter = IterationDevice->GetParentAdapter(); LogMemoryStats(Adapter); })
812   Вызывает FPlatformMemory::DumpStats(*GLog)
813   Записывает в FPlatformMemory::bIsOOM значение true
815   Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Out of video memory trying to allocate a rendering resource")
816   Если (!bGPUCrashOOM)
819     Вызывает FPlatformMisc::RequestExit(true, TEXT("D3D12Util.TerminateOnOutOfMemory"))
822   Ветка препроцессора — #else // PLATFORM_WINDOWS
823     Вызывает UE_LOGF(LogInit, Fatal, "Out of video memory trying to allocate a rendering resource")
```

<a id="sym-1269472"></a>

## FD3D12DynamicRHI::TerminateOnOutOfMemory::__anonbaab5bff0202

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 764 · function

```
FD3D12DynamicRHI::TerminateOnOutOfMemory::__anonbaab5bff0202(FD3D12Device* IterationDevice)
```

Лямбда AST · строки 764–769

```
763 Захват лямбды — [&]
765 Если (InDevice == IterationDevice->GetDevice())
767   Записывает в Adapter значение IterationDevice->GetParentAdapter()
```

<a id="sym-1269473"></a>

## FD3D12DynamicRHI::TerminateOnOutOfMemory::__anonbaab5bff0302

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 806 · function

```
FD3D12DynamicRHI::TerminateOnOutOfMemory::__anonbaab5bff0302(FD3D12Device* IterationDevice)
```

Лямбда AST · строки 806–809

```
805 Захват лямбды — [&]
807 Объявляет — FD3D12Adapter* Adapter = IterationDevice->GetParentAdapter();
808 Вызывает LogMemoryStats(Adapter)
```

<a id="sym-1269474"></a>

## FD3D12DynamicRHI::DumpActiveBreadcrumbs

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 828 · function

```
void FD3D12DynamicRHI::DumpActiveBreadcrumbs(FRHIBreadcrumbState::EVerbosity Verbosity)
```

AST · строки 828–873

```
830 Вызывает check(IsInInterruptThread())
832 Если (UE::RHI::UseGPUCrashBreadcrumbs())
834   Объявляет — TMap<FRHIBreadcrumbState::FQueueID, TArray<FRHIBreadcrumbRange>> QueueRanges;
835   Объявляет — FRHIBreadcrumbState BreadcrumbState;
837   Вызывает ForEachQueue([&](FD3D12Queue& Queue) { if (!Queue.DiagnosticBuffer || !Queue.DiagnosticBuffer->IsValid()) return; uint32 const DeviceIndex = Queue.Device->GetGPUIndex(); ERHIPipeline Pipeline; switch (Queue.QueueType) { default: return; // Skip pipelines that the RHI doesn't handle case ED3D12QueueType::Direct: Pipeline = ERHIPipeline::Graphics; break; case ED3D12QueueType::Async: Pipeline = ERHIPipeline::AsyncCompute; break; } TArray<FRHIBreadcrumbRange>& Ranges = QueueRanges.Add({ DeviceIndex, Pipeline }); // Extract the breadcrumb ranges for the payloads still in the interrupt queue. for (FD3D12Payload* Payload : Queue.PendingInterrupt) { if (Payload->BreadcrumbRange) { Ranges.AddUnique(Payload->BreadcrumbRange); } } BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerOut = Queue.DiagnosticBuffer->ReadMarkerOut(); BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerIn = Queue.DiagnosticBuffer->ReadMarkerIn(); })
868   Если (!QueueRanges.IsEmpty())
870     Вызывает BreadcrumbState.DumpActiveBreadcrumbs(QueueRanges, Verbosity)
```

<a id="sym-1269475"></a>

## FD3D12DynamicRHI::DumpActiveBreadcrumbs::__anonbaab5bff0402

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 838 · function

```
FD3D12DynamicRHI::DumpActiveBreadcrumbs::__anonbaab5bff0402(FD3D12Queue& Queue)
```

Лямбда AST · строки 838–865

```
837 Захват лямбды — [&]
839 Если (!Queue.DiagnosticBuffer || !Queue.DiagnosticBuffer->IsValid())
840   Завершает вызов без значения
842 Объявляет — uint32 const DeviceIndex = Queue.Device->GetGPUIndex();
844 Объявляет — ERHIPipeline Pipeline;
845 Выбор ветви — switch (Queue.QueueType)
847   Ветка default
847     Завершает вызов без значения
848   Ветка ED3D12QueueType::Direct
848     Записывает в Pipeline значение ERHIPipeline::Graphics
848     Выходит из ближайшего цикла или switch — break;
849   Ветка ED3D12QueueType::Async
849     Записывает в Pipeline значение ERHIPipeline::AsyncCompute
849     Выходит из ближайшего цикла или switch — break;
852 Объявляет — TArray<FRHIBreadcrumbRange>& Ranges = QueueRanges.Add({ DeviceIndex, Pipeline });
855 Перебор — for (FD3D12Payload* Payload : Queue.PendingInterrupt)
857   Если (Payload->BreadcrumbRange)
859     Вызывает Ranges.AddUnique(Payload->BreadcrumbRange)
863 Записывает в BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerOut значение Queue.DiagnosticBuffer->ReadMarkerOut()
864 Записывает в BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerIn значение Queue.DiagnosticBuffer->ReadMarkerIn()
```

<a id="sym-1269476"></a>

## FD3D12DynamicRHI::OutputGPUCrashReport

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 876 · function

```
void FD3D12DynamicRHI::OutputGPUCrashReport(FTextBuilder & ErrorMessage)
```

AST · строки 876–986

```
879 Записывает в GIsCriticalError значение true
880 Записывает в GIsGPUCrashed значение true
884 Объявляет — FString RemovedReasons;
885 Объявляет — TConstArrayView<FD3D12Device*> Devices = GetAdapter().GetDevices();
886 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
888   Объявляет — HRESULT Reason = Devices[DeviceIndex]->GetDevice()->GetDeviceRemovedReason();
889   Если (FAILED(Reason))
891     Объявляет — FString ReasonString = GetD3D12DeviceHungErrorString(Reason);
892     Обновляет RemovedReasons операцией += с FString::Printf(TEXT("\r\n\t- Device %d Removed: %s"), DeviceIndex, *ReasonString)
894   Иначе
896     Обновляет RemovedReasons операцией += с FString::Printf(TEXT("\r\n\t- Device %d OK (no device removed reason)"), DeviceIndex)
900 Вызывает UE_LOGF(LogD3D12RHI, Error, "GPU crash detected:%ls\r\n", *RemovedReasons)
906 Объявляет — FString ShaderDiagnostics;
907 Вызывает ForEachQueue([&](FD3D12Queue& Queue) { if (!Queue.DiagnosticBuffer || !Queue.DiagnosticBuffer->IsValid()) return; ShaderDiagnostics += Queue.DiagnosticBuffer->GetShaderDiagnosticMessages(Queue.Device->GetGPUIndex(), Queue.QueueIndex, GetD3DCommandQueueTypeName(Queue.QueueType)); })
915 Если (!ShaderDiagnostics.IsEmpty())
917   Вызывает UE_LOGF(LogD3D12RHI, Error, "Shader diagnostic messages and asserts:%ls\r\n", *ShaderDiagnostics)
921 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
928   Вызывает DumpActiveBreadcrumbs(FRHIBreadcrumbState::EVerbosity::Error)
931 Ветка препроцессора — #if NV_AFTERMATH
932   Объявляет — TArray<UE::RHICore::Nvidia::Aftermath::FCrashResult> AftermathResults;
933   Вызывает UE::RHICore::Nvidia::Aftermath::OnGPUCrash(AftermathResults)
935   Перебор — for (const UE::RHICore::Nvidia::Aftermath::FCrashResult& AftermathResult : AftermathResults)
937     Если (AftermathResult.GPUFaultAddress.IsSet())
939       Вызывает ForEachDevice(nullptr, [&](FD3D12Device* Device) { D3D12RHI::LogPageFaultData(Device->GetParentAdapter(), Device, D3D12_GPU_VIRTUAL_ADDRESS(*AftermathResult.GPUFaultAddress)); })
946 Ветка препроцессора — #if INTEL_GPU_CRASH_DUMPS
947   Вызывает UE::RHICore::Intel::GPUCrashDumps::OnGPUCrash()
950 Ветка препроцессора — #if PLATFORM_WINDOWS
951   Вызывает ForEachDevice(nullptr, [&](FD3D12Device* Device) { D3D12_GPU_VIRTUAL_ADDRESS PageFaultAddress = 0; bool bIsTrackingAllAllocations = Device->GetParentAdapter()->IsTrackingAllAllocations(); if (!LogDREDData<FDred_1_2>(Device->GetDevice(), bIsTrackingAllAllocations, PageFaultAddress)) { if (!LogDREDData<FDred_1_1>(Device->GetDevice(), bIsTrackingAllAllocations, PageFaultAddress)) { UE_LOGF(LogD3D12RHI, Error, "DRED: could not find DRED data (might not be enabled or available). Run with -dred or -gpucrashdebugging to enable dred if available."); } } FD3D12Adapter* Adapter = Device->GetParentAdapter(); LogPageFaultData(Adapter, Device, PageFaultAddress); LogMemoryStats(Adapter); })
970 Вызывает GLog->Panic()
973 Вызывает ErrorMessage.AppendLine(LOCTEXT("GPU Crashed", "GPU Crashed or D3D Device Removed.\n"))
974 Вызывает ErrorMessage.AppendLine(LOCTEXT("GPU Crash Debugging enabled", "Check log for GPU state information."))
975 Ветка препроцессора — #if NV_AFTERMATH
976   Перебор — for (const UE::RHICore::Nvidia::Aftermath::FCrashResult& AftermathResult : AftermathResults)
978     Если (AftermathResult.DumpPath.IsSet())
980       Объявляет — FFormatOrderedArguments Args;
981       Вызывает Args.Add(FText::FromString(*AftermathResult.DumpPath))
982       Вызывает ErrorMessage.AppendLineFormat(LOCTEXT("GPU CrashDump", "\nA GPU mini dump has been written to \"{0}\"."), Args)
```

<a id="sym-1269477"></a>

## FD3D12DynamicRHI::OutputGPUCrashReport::__anonbaab5bff0502

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 908 · function

```
FD3D12DynamicRHI::OutputGPUCrashReport::__anonbaab5bff0502(FD3D12Queue& Queue)
```

Лямбда AST · строки 908–913

```
907 Захват лямбды — [&]
909 Если (!Queue.DiagnosticBuffer || !Queue.DiagnosticBuffer->IsValid())
910   Завершает вызов без значения
912 Обновляет ShaderDiagnostics операцией += с Queue.DiagnosticBuffer->GetShaderDiagnosticMessages(Queue.Device->GetGPUIndex(), Queue.QueueIndex, GetD3DCommandQueueTypeName(Queue.QueueType))
```

<a id="sym-1269478"></a>

## FD3D12DynamicRHI::OutputGPUCrashReport::__anonbaab5bff0602

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 940 · function

```
FD3D12DynamicRHI::OutputGPUCrashReport::__anonbaab5bff0602(FD3D12Device* Device)
```

Лямбда AST · строки 940–942

```
939 Захват лямбды — [&]
941 Вызывает D3D12RHI::LogPageFaultData(Device->GetParentAdapter(), Device, D3D12_GPU_VIRTUAL_ADDRESS(*AftermathResult.GPUFaultAddress))
```

<a id="sym-1269479"></a>

## FD3D12DynamicRHI::OutputGPUCrashReport::__anonbaab5bff0702

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 952 · function

```
FD3D12DynamicRHI::OutputGPUCrashReport::__anonbaab5bff0702(FD3D12Device* Device)
```

Лямбда AST · строки 952–966

```
951 Захват лямбды — [&]
953 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS PageFaultAddress = 0;
954 Объявляет — bool bIsTrackingAllAllocations = Device->GetParentAdapter()->IsTrackingAllAllocations();
955 Если (!LogDREDData<FDred_1_2>(Device->GetDevice(), bIsTrackingAllAllocations, PageFaultAddress))
957   Если (!LogDREDData<FDred_1_1>(Device->GetDevice(), bIsTrackingAllAllocations, PageFaultAddress))
959     Вызывает UE_LOGF(LogD3D12RHI, Error, "DRED: could not find DRED data (might not be enabled or available). Run with -dred or -gpucrashdebugging to enable dred if available.")
963 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
964 Вызывает LogPageFaultData(Adapter, Device, PageFaultAddress)
965 Вызывает LogMemoryStats(Adapter)
```

<a id="sym-1269480"></a>

## FD3D12DynamicRHI::TerminateOnGPUCrash

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 988 · function

```
void FD3D12DynamicRHI::TerminateOnGPUCrash(TOptional<HRESULT> D3DResult)
```

AST с фрагментами · строки 988–1050

```
993 Если (D3DResult.IsSet())
995   Вызывает FGenericCrashContext::SetEngineData(TEXT("GPUCrash.D3DResult"), FString::FromInt(*D3DResult))
998 Объявляет — TConstArrayView<FD3D12Device*> Devices = GetAdapter().GetDevices();
999 Перебор — for (FD3D12Device* Device : Devices)
1001   Объявляет — HRESULT Reason = Device->GetDevice()->GetDeviceRemovedReason();
1002   Если (Reason != S_OK)
1004     Вызывает FGenericCrashContext::SetEngineData(TEXT("GPUCrash.D3DDeviceRemovedReason"), FString::FromInt(Reason))
1007     Выходит из ближайшего цикла или switch — break;
1011 Ветка препроцессора — #if WITH_NVAPI_RAYTRACING_VALIDATION
1012   Вызывает FlushRaytracingValidationMessages()
1015 Объявляет — FTextBuilder ErrorMessage;
1016 Вызывает OutputGPUCrashReport(ErrorMessage)
1018 Ветка препроцессора — #if WITH_ENGINE
1019   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
1020   Если (GameEngine)
1022     Вызывает GameEngine->OnGPUCrash()
1027 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1028   Если (!FApp::IsUnattended() && !IsDebuggerPresent())
1030     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ErrorMessage.ToText().ToString(), TEXT("Error"))
1032   Фрагмент с неоднозначным синтаксисом — else
1035 Вызывает UE_LOGF(LogD3D12RHI, D3D12RHI_GPU_CRASH_LOG_VERBOSITY, "%ls", *ErrorMessage.ToText().ToString())
1039 Если (IsDebuggerPresent())
1041   Вызывает UE_DEBUG_BREAK()
1044 Ветка препроцессора — #if PLATFORM_WINDOWS
1045   Вызывает ReportGPUCrash(TEXT("GPU Crash dump Triggered"), nullptr)
1049 Вызывает FPlatformMisc::RequestExit(true, TEXT("D3D12Util.TerminateOnGPUCrash"))
```

<a id="sym-1269481"></a>

## FD3D12DynamicRHI::HandleFailedD3D12Result

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1056 · function

```
void FD3D12DynamicRHI::HandleFailedD3D12Result(HRESULT D3DResult,ID3D12Device * Device,bool bCreatingTextures,const TCHAR * Message)
```

AST · строки 1056–1129

```
1058 Объявляет — auto LogMessage = [Message](bool bFatal) { if (bFatal) { UE_LOGF(LogD3D12RHI, Fatal, "%ls", Message); } else { UE_LOGF(LogD3D12RHI, Error, "%ls", Message); } };
1070 Если (D3DResult == E_OUTOFMEMORY)
1073   Вызывает GD3DCallFailedCS.Lock()
1074   Вызывает LogMessage(false)
1077   Вызывает TerminateOnOutOfMemory(Device, D3DResult, bCreatingTextures)
1079 Иначе
1079   Если (D3DResult == DXGI_ERROR_DEVICE_REMOVED || D3DResult == DXGI_ERROR_DEVICE_HUNG || D3DResult == DXGI_ERROR_DEVICE_RESET)
1081     Если (IsInInterruptThread())
1089       Если (GD3DCallFailedCS.TryLock())
1092         Вызывает LogMessage(false)
1096       Вызывает TerminateOnGPUCrash(D3DResult)
1098     Иначе
1101       Вызывает GD3DCallFailedCS.Lock()
1102       Вызывает LogMessage(false)
1106       Вызывает ProcessInterruptQueueOnGPUCrash(D3DResult)
1109   Иначе
1112     Вызывает GD3DCallFailedCS.Lock()
1113     Вызывает LogMessage(false)
1121 Вызывает GLog->Panic()
1124 Вызывает LogMessage(true)
1127 Записывает в GIsCriticalError значение true
1128 Вызывает FPlatformMisc::RequestExit(true, TEXT("D3D12Util.HandleFailedD3D12Result"))
```

<a id="sym-1269482"></a>

## FD3D12DynamicRHI::HandleFailedD3D12Result::__anonbaab5bff0802

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1059 · function

```
FD3D12DynamicRHI::HandleFailedD3D12Result::__anonbaab5bff0802(bool bFatal)
```

Лямбда AST · строки 1059–1068

```
1058 Захват лямбды — [Message]
1060 Если (bFatal)
1062   Вызывает UE_LOGF(LogD3D12RHI, Fatal, "%ls", Message)
1064 Иначе
1066   Вызывает UE_LOGF(LogD3D12RHI, Error, "%ls", Message)
```

<a id="sym-1269483"></a>

## D3D12RHI::VerifyD3D12Result

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1133 · function

```
void D3D12RHI::VerifyD3D12Result(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D12Device * Device,FString Message)
```

AST · строки 1133–1145

```
1135 Объявляет — const FString& ErrorString = GetD3D12ErrorString(D3DResult, Device);
1137 Вызывает FD3D12DynamicRHI::GetD3DRHI()->HandleFailedD3D12Result(D3DResult, Device, false, *FString::Printf( TEXT("%s failed \n at %s:%u \n with error %s\n%s"), ANSI_TO_TCHAR(Code), ANSI_TO_TCHAR(Filename), Line, *ErrorString, *Message ))
```

<a id="sym-1269484"></a>

## D3D12RHI::VerifyD3D12CreateTextureResult

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1147 · function

```
void D3D12RHI::VerifyD3D12CreateTextureResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,const D3D12_RESOURCE_DESC & TextureDesc,ID3D12Device * Device)
```

AST · строки 1147–1166

```
1149 Объявляет — const FString ErrorString = GetD3D12ErrorString(D3DResult, Device);
1150 Объявляет — const TCHAR* D3DFormatString = UE::DXGIUtilities::GetFormatString(TextureDesc.Format);
1152 Вызывает FD3D12DynamicRHI::GetD3DRHI()->HandleFailedD3D12Result(D3DResult, Device, true, *FString::Printf( TEXT("%s failed \n at %s:%u \n with error %s, \n Size=%llix%ix%i Format=%s(0x%08X), NumMips=%i, Flags=%s"), ANSI_TO_TCHAR(Code), ANSI_TO_TCHAR(Filename), Line, *ErrorString, TextureDesc.Width, TextureDesc.Height, TextureDesc.DepthOrArraySize, D3DFormatString, TextureDesc.Format, TextureDesc.MipLevels, *GetD3D12TextureFlagString(TextureDesc.Flags) ))
```

<a id="sym-1269485"></a>

## FD3D12QuantizedBoundShaderState::InitShaderRegisterCounts

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1169 · function

```
void FD3D12QuantizedBoundShaderState::InitShaderRegisterCounts(const D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,const FShaderCodePackedResourceCounts & Counts,FShaderRegisterCounts & Shader,bool bAllowUAVs)
```

AST · строки 1169–1210

```
1171 Объявляет — uint32 MaxSRVs = MAX_SRVS;
1172 Объявляет — uint32 MaxSamplers = MAX_SAMPLERS;
1173 Объявляет — uint32 MaxUAVs = MAX_UAVS;
1174 Объявляет — uint32 MaxCBs = MAX_CBS;
1187 Вызывает check(bAllowUAVs || (!bAllowUAVs && Counts.NumUAVs == 0))
1189 Если (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_1)
1191   Записывает в Shader.SamplerCount значение (Counts.NumSamplers > 0) ? FMath::Min(MaxSamplers, FMath::RoundUpToPowerOfTwo(Counts.NumSamplers)) : Counts.NumSamplers
1192   Записывает в Shader.ShaderResourceCount значение (Counts.NumSRVs > 0) ? FMath::Min(MaxSRVs, FMath::RoundUpToPowerOfTwo(Counts.NumSRVs)) : Counts.NumSRVs
1194 Иначе
1196   Записывает в Shader.SamplerCount значение Counts.NumSamplers > 0 ? MaxSamplers : 0
1197   Записывает в Shader.ShaderResourceCount значение Counts.NumSRVs > 0 ? MaxSRVs : 0
1200 Если (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_2)
1202   Записывает в Shader.ConstantBufferCount значение (Counts.NumCBs > MAX_ROOT_CBVS) ? FMath::Min(MaxCBs, FMath::RoundUpToPowerOfTwo(Counts.NumCBs)) : Counts.NumCBs
1203   Записывает в Shader.UnorderedAccessCount значение (Counts.NumUAVs > 0 && bAllowUAVs) ? FMath::Min(MaxUAVs, FMath::RoundUpToPowerOfTwo(Counts.NumUAVs)) : 0
1205 Иначе
1207   Записывает в Shader.ConstantBufferCount значение (Counts.NumCBs > MAX_ROOT_CBVS) ? MaxCBs : Counts.NumCBs
1208   Записывает в Shader.UnorderedAccessCount значение (Counts.NumUAVs > 0 && bAllowUAVs) ? MaxUAVs : 0
```

<a id="sym-1269486"></a>

## NeedsAgsIntrinsicsSpace

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1212 · function

```
bool NeedsAgsIntrinsicsSpace(const FD3D12ShaderData & ShaderData)
```

AST · строки 1212–1226

```
1214 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
1215   Перебор — for (const FShaderCodeVendorExtension& Extension : ShaderData.VendorExtensions)
1217     Если (Extension.VendorId == EGpuVendorId::Amd)
1220       Возвращает true
1225 Возвращает false
```

<a id="sym-1269487"></a>

## NeedsNvIntrinsicsSpace

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1228 · function

```
bool NeedsNvIntrinsicsSpace(const FD3D12ShaderData & ShaderData)
```

AST · строки 1228–1242

```
1230 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
1231   Перебор — for (const FShaderCodeVendorExtension& Extension : ShaderData.VendorExtensions)
1233     Если (Extension.VendorId == EGpuVendorId::Nvidia)
1236       Возвращает true
1241 Возвращает false
```

<a id="sym-1269488"></a>

## SetBoundShaderStateFlags

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1244 · function

```
void SetBoundShaderStateFlags(FD3D12QuantizedBoundShaderState & OutQBSS,const FD3D12ShaderData * ShaderData)
```

AST · строки 1244–1258

```
1246 Если (ShaderData)
1248   Обновляет OutQBSS.bUseDiagnosticBuffer операцией |= с ShaderData->UsesDiagnosticBuffer()
1249   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1250     Обновляет OutQBSS.bUseDirectlyIndexedResourceHeap операцией |= с ShaderData->UsesBindlessResources()
1251     Обновляет OutQBSS.bUseDirectlyIndexedSamplerHeap операцией |= с ShaderData->UsesBindlessSamplers()
1253   Если (GRHISupportsShaderRootConstants)
1255     Обновляет OutQBSS.bUseRootConstants операцией |= с ShaderData->UsesRootConstants()
```

<a id="sym-1269489"></a>

## QuantizeBoundShaderStateCommon

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1260 · function

```
void QuantizeBoundShaderStateCommon(FD3D12QuantizedBoundShaderState & OutQBSS,const FD3D12ShaderData * ShaderData,D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,EShaderVisibility ShaderVisibility,bool bAllowUAVs=false)
```

AST · строки 1260–1276

```
1268 Если (ShaderData)
1270   Вызывает FD3D12QuantizedBoundShaderState::InitShaderRegisterCounts(ResourceBindingTier, ShaderData->ResourceCounts, OutQBSS.RegisterCounts[ShaderVisibility], bAllowUAVs)
1271   Обновляет OutQBSS.bNeedsAgsIntrinsicsSpace операцией |= с NeedsAgsIntrinsicsSpace(*ShaderData)
1272   Обновляет OutQBSS.bNeedsNvIntrinsicsSpace операцией |= с NeedsNvIntrinsicsSpace(*ShaderData)
1275 Вызывает SetBoundShaderStateFlags(OutQBSS, ShaderData)
```

<a id="sym-1269490"></a>

## IsCompatibleWithBindlessSamplers

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1279 · function

```
bool IsCompatibleWithBindlessSamplers(const FD3D12ShaderData * ShaderData)
```

AST · строки 1279–1287

```
1281 Если (ensure(ShaderData))
1283   Возвращает ShaderData->UsesBindlessSamplers() || ShaderData->ResourceCounts.NumSamplers == 0
1286 Возвращает true
```

<a id="sym-1269491"></a>

## IsCompatibleWithBindlessResources

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1289 · function

```
bool IsCompatibleWithBindlessResources(const FD3D12ShaderData * ShaderData)
```

AST · строки 1289–1297

```
1291 Если (ensure(ShaderData))
1293   Возвращает ShaderData->UsesBindlessResources() || (ShaderData->ResourceCounts.NumSRVs + ShaderData->ResourceCounts.NumUAVs) == 0
1296 Возвращает true
```

<a id="sym-1269492"></a>

## BSSUsesRootConstants

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1302 · function

```
bool BSSUsesRootConstants(const FBoundShaderStateInput & BSS)
```

AST · строки 1302–1336

```
1304 Если (!GRHISupportsShaderRootConstants)
1306   Возвращает false
1309 Объявляет — TArray<const FD3D12ShaderData*, TInlineAllocator<5>> ShaderData;
1311 Вызывает ShaderData.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetVertexShader()))
1312 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1313   Вызывает ShaderData.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetMeshShader()))
1314   Вызывает ShaderData.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetAmplificationShader()))
1316 Вызывает ShaderData.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetPixelShader()))
1317 Вызывает ShaderData.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetGeometryShader()))
1319 Объявляет — bool bUsesRootConstants = false;
1320 Цикл — for (int32 DataIndex = 0; DataIndex < ShaderData.Num(); ++DataIndex)
1322   Если (ShaderData[DataIndex] == nullptr)
1324     Переходит к следующей итерации — continue;
1327   Записывает в bUsesRootConstants значение EnumHasAnyFlags(ShaderData[DataIndex]->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::RootConstants)
1329   Если (bUsesRootConstants)
1331     Выходит из ближайшего цикла или switch — break;
1335 Возвращает bUsesRootConstants
```

<a id="sym-1269493"></a>

## BSSUsesBindless

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1339 · function

```
bool BSSUsesBindless(const FBoundShaderStateInput & BSS)
```

AST · строки 1339–1378

```
1341 Если (!GRHIGlobals.bSupportsBindless)
1343   Возвращает false
1346 Объявляет — TArray<const FD3D12ShaderData*, TInlineAllocator<5>> ShaderDatas;
1348 Вызывает ShaderDatas.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetVertexShader()))
1349 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1350   Вызывает ShaderDatas.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetMeshShader()))
1351   Вызывает ShaderDatas.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetAmplificationShader()))
1353 Вызывает ShaderDatas.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetPixelShader()))
1354 Вызывает ShaderDatas.Add(FD3D12DynamicRHI::ResourceCast(BSS.GetGeometryShader()))
1356 Объявляет — bool bAnyBindless = false;
1357 Объявляет — bool bAnyBindful = false;
1358 Перебор — for (const FD3D12ShaderData* ShaderData : ShaderDatas)
1360   Если (ShaderData)
1362     Если (ShaderData->UsesBindlessResources())
1365       Вызывает checkSlow(ShaderData->UsesBindlessSamplers())
1366       Записывает в bAnyBindless значение true
1368     Иначе
1370       Записывает в bAnyBindful значение true
1375 Вызывает check(bAnyBindful != bAnyBindless)
1377 Возвращает bAnyBindless
```

<a id="sym-1269494"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1383 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(const FBoundShaderStateInput & BSS)
```

AST с фрагментами · строки 1383–1470

```
1385 Ветка препроцессора — #if USE_STATIC_ROOT_SIGNATURE
1387   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1388     Если (BSSUsesBindless(BSS))
1390       Если (BSSUsesRootConstants(BSS))
1392         Возвращает &StaticBindlessGraphicsWithConstantsRootSignature
1394       Иначе
1396         Возвращает &StaticBindlessGraphicsRootSignature
1399     Фрагмент с неоднозначным синтаксисом — else
1402   Если (BSSUsesRootConstants(BSS))
1404     Возвращает &StaticGraphicsWithConstantsRootSignature
1406   Иначе
1408     Возвращает &StaticGraphicsRootSignature
1412   Ветка препроцессора — #else //! USE_STATIC_ROOT_SIGNATURE
1417     Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1419     Записывает в QBSS.bAllowIAInputLayout значение BSS.VertexDeclarationRHI != nullptr
1421     Объявляет — const D3D12_RESOURCE_BINDING_TIER ResourceBindingTier = GetResourceBindingTier();
1423     Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetVertexShader()), ResourceBindingTier, SV_Vertex, true /*bAllowUAVs*/)
1424     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1425       Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetMeshShader()), ResourceBindingTier, SV_Mesh, true /*bAllowUAVs*/)
1426       Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetAmplificationShader()), ResourceBindingTier, SV_Amplification, true /*bAllowUAVs*/)
1428     Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetPixelShader()), ResourceBindingTier, SV_Pixel, true /*bAllowUAVs*/)
1429     Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetGeometryShader()), ResourceBindingTier, SV_Geometry)
1431     Ветка препроцессора — #if DO_CHECK && PLATFORM_SUPPORTS_BINDLESS_RENDERING
1432       Если (QBSS.bUseDirectlyIndexedResourceHeap || QBSS.bUseDirectlyIndexedSamplerHeap)
1434         Операция — struct FGenericShaderPair { const FD3D12ShaderData* Data; const FRHIGraphicsShader* RHI; }
1439         Объявляет — const FGenericShaderPair ShaderDatas[] = { { FD3D12DynamicRHI::ResourceCast(BSS.GetVertexShader()), BSS.GetVertexShader() }, #if PLATFORM_SUPPORTS_MESH_SHADERS { FD3D12DynamicRHI::ResourceCast(BSS.GetMeshShader()), BSS.GetMeshShader() }, { FD3D12DynamicRHI::ResourceCast(BSS.GetAmplificationShader()), BSS.GetAmplificationShader() }, #endif { FD3D12DynamicRHI::ResourceCast(BSS.GetPixelShader()), BSS.GetPixelShader() }, { FD3D12DynamicRHI::ResourceCast(BSS.GetGeometryShader()), BSS.GetGeometryShader() }, };
1450         Перебор — for (const FGenericShaderPair& ShaderPair : ShaderDatas)
1452           Если (ShaderPair.RHI)
1454             Если (QBSS.bUseDirectlyIndexedResourceHeap)
1456               Вызывает checkf(IsCompatibleWithBindlessResources(ShaderPair.Data), TEXT("Mismatched dynamic resource usage. %s doesn't support binding with stages that use dynamic resources"), ShaderPair.RHI->GetShaderName())
1458             Если (QBSS.bUseDirectlyIndexedSamplerHeap)
1460               Вызывает checkf(IsCompatibleWithBindlessSamplers(ShaderPair.Data), TEXT("Mismatched dynamic resource usage. %s doesn't support binding with stages that use dynamic samplers"), ShaderPair.RHI->GetShaderName())
1467     Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269495"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1472 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(const FD3D12ComputeShader * ComputeShader)
```

AST с фрагментами · строки 1472–1517

```
1474 Ветка препроцессора — #if USE_STATIC_ROOT_SIGNATURE
1476   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1477     Если (ComputeShader->UsesBindlessResources() && GRHIGlobals.bSupportsBindless)
1479       Если (ComputeShader->UsesRootConstants() && GRHISupportsShaderRootConstants)
1481         Возвращает &StaticBindlessComputeWithConstantsRootSignature
1483       Иначе
1485         Возвращает &StaticBindlessComputeRootSignature
1488     Фрагмент с неоднозначным синтаксисом — else
1491   Если (ComputeShader->UsesRootConstants() && GRHISupportsShaderRootConstants)
1493     Возвращает &StaticComputeWithConstantsRootSignature
1495   Иначе
1497     Возвращает &StaticComputeRootSignature
1501   Ветка препроцессора — #else //! USE_STATIC_ROOT_SIGNATURE
1503     Вызывает check(ComputeShader)
1508     Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1510     Вызывает QuantizeBoundShaderStateCommon(QBSS, ComputeShader, GetResourceBindingTier(), SV_All, true /*bAllowUAVs*/)
1512     Вызывает check(QBSS.bAllowIAInputLayout == false)
1514     Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269496"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1519 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(ERHIShaderBundleMode ShaderBundleMode,bool bBindless)
```

AST · строки 1519–1549

```
1522 Ветка препроцессора — #if USE_STATIC_ROOT_SIGNATURE
1523   Если (ShaderBundleMode == ERHIShaderBundleMode::CS)
1525     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1526       Если (bBindless)
1528         Возвращает &StaticBindlessComputeWithConstantsRootSignature
1531     Возвращает &StaticComputeWithConstantsRootSignature
1534   Если (ShaderBundleMode == ERHIShaderBundleMode::MSPS || ShaderBundleMode == ERHIShaderBundleMode::VSPS)
1536     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1537       Если (bBindless)
1539         Возвращает &StaticBindlessGraphicsWithConstantsRootSignature
1543     Возвращает &StaticGraphicsWithConstantsRootSignature
1547 Вызывает checkNoEntry()
1548 Возвращает nullptr
```

<a id="sym-1269497"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1551 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(const FD3D12WorkGraphShader * WorkGraphShader)
```

AST · строки 1551–1562

```
1553 Вызывает check(WorkGraphShader)
1555 Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1556 Вызывает QuantizeBoundShaderStateCommon(QBSS, WorkGraphShader, GetResourceBindingTier(), SV_All, true /*bAllowUAVs*/)
1558 Записывает в QBSS.RootSignatureType значение WorkGraphShader->GetFrequency() == SF_WorkGraphRoot ? RS_WorkGraphGlobal : RS_WorkGraphLocalCompute
1559 Вызывает check(QBSS.bAllowIAInputLayout == false)
1561 Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269498"></a>

## FD3D12Adapter::GetGlobalWorkGraphRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1564 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetGlobalWorkGraphRootSignature(const FRHIShaderBindingLayout & ShaderBindingLayout)
```

AST · строки 1564–1584

```
1566 Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1567 Объявляет — FShaderRegisterCounts& QBSSRegisterCounts = QBSS.RegisterCounts[SV_All];
1569 Записывает в QBSS.ShaderBindingLayout значение ShaderBindingLayout
1570 Записывает в QBSS.RootSignatureType значение RS_WorkGraphGlobal
1571 Записывает в QBSS.bUseDiagnosticBuffer значение true
1573 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1574   Записывает в QBSS.bUseDirectlyIndexedResourceHeap значение GetBindlessDescriptorAllocator().AreResourcesBindless()
1575   Записывает в QBSS.bUseDirectlyIndexedSamplerHeap значение GetBindlessDescriptorAllocator().AreSamplersBindless()
1578 Записывает в QBSSRegisterCounts.SamplerCount значение MAX_SAMPLERS
1579 Записывает в QBSSRegisterCounts.ShaderResourceCount значение MAX_SRVS
1580 Записывает в QBSSRegisterCounts.ConstantBufferCount значение MAX_CBS
1581 Записывает в QBSSRegisterCounts.UnorderedAccessCount значение MAX_UAVS
1583 Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269499"></a>

## FD3D12Adapter::GetWorkGraphGraphicsRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1586 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetWorkGraphGraphicsRootSignature(const FBoundShaderStateInput & BSS)
```

AST · строки 1586–1600

```
1588 Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1590 Объявляет — const D3D12_RESOURCE_BINDING_TIER ResourceBindingTier = GetResourceBindingTier();
1592 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1593   Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetWorkGraphShader()), ResourceBindingTier, SV_Mesh)
1595 Вызывает QuantizeBoundShaderStateCommon(QBSS, FD3D12DynamicRHI::ResourceCast(BSS.GetPixelShader()), ResourceBindingTier, SV_Pixel, true /*bAllowUAVs*/)
1597 Записывает в QBSS.RootSignatureType значение RS_WorkGraphLocalRaster
1599 Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269500"></a>

## FD3D12Adapter::GetGlobalRayTracingRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1604 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetGlobalRayTracingRootSignature(const FRHIShaderBindingLayout & ShaderBindingLayout)
```

AST · строки 1604–1637

```
1606 Ветка препроцессора — #if USE_STATIC_ROOT_SIGNATURE
1608   Возвращает &StaticRayTracingGlobalRootSignature
1610   Ветка препроцессора — #else //!USE_STATIC_ROOT_SIGNATURE
1612     Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1613     Объявляет — FShaderRegisterCounts& QBSSRegisterCounts = QBSS.RegisterCounts[SV_All];
1615     Записывает в QBSS.ShaderBindingLayout значение ShaderBindingLayout
1616     Записывает в QBSS.RootSignatureType значение RS_RayTracingGlobal
1617     Записывает в QBSS.bUseDiagnosticBuffer значение true
1622     Записывает в QBSS.bNeedsNvIntrinsicsSpace значение IsRHIDeviceNVIDIA() || FDataDrivenShaderPlatformInfo::GetSupportsRayTracingClusterOps(GMaxRHIShaderPlatform)
1624     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1625       Записывает в QBSS.bUseDirectlyIndexedResourceHeap значение GetBindlessDescriptorAllocator().AreResourcesBindless()
1626       Записывает в QBSS.bUseDirectlyIndexedSamplerHeap значение GetBindlessDescriptorAllocator().AreSamplersBindless()
1629     Записывает в QBSSRegisterCounts.SamplerCount значение MAX_SAMPLERS
1630     Записывает в QBSSRegisterCounts.ShaderResourceCount значение MAX_SRVS
1631     Записывает в QBSSRegisterCounts.ConstantBufferCount значение MAX_CBS
1632     Записывает в QBSSRegisterCounts.UnorderedAccessCount значение MAX_UAVS
1634     Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269501"></a>

## FD3D12Adapter::GetLocalRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1639 · function

```
const FD3D12RootSignature * FD3D12Adapter::GetLocalRootSignature(const FD3D12RayTracingShader * RayTracingShader)
```

AST · строки 1639–1702

```
1641 Ветка препроцессора — #if USE_STATIC_ROOT_SIGNATURE
1643   Выбор ветви — switch (RayTracingShader->GetFrequency())
1645     Ветка default
1646       Вызывает checkNoEntry()
1647       Возвращает nullptr
1649     Ветка SF_RayGen
1650       Возвращает &StaticRayTracingGlobalRootSignature
1652     Ветка SF_RayHitGroup
1653     Ветка SF_RayCallable
1654     Ветка SF_RayMiss
1655       Возвращает &StaticRayTracingLocalRootSignature
1658   Ветка препроцессора — #else //! USE_STATIC_ROOT_SIGNATURE
1660     Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1662     Объявляет — FShaderRegisterCounts& QBSSRegisterCounts = QBSS.RegisterCounts[SV_All];
1664     Выбор ветви — switch (RayTracingShader->GetFrequency())
1666       Ветка SF_RayGen
1669         Вызывает checkNoEntry()
1670         Выходит из ближайшего цикла или switch — break;
1671       Ветка SF_RayHitGroup
1672       Ветка SF_RayCallable
1673       Ветка SF_RayMiss
1676         Вызывает check(RayTracingShader)
1677         Объявляет — const FShaderCodePackedResourceCounts& Counts = RayTracingShader->ResourceCounts;
1679         Записывает в QBSS.RootSignatureType значение RS_RayTracingLocal
1681         Записывает в QBSSRegisterCounts.SamplerCount значение Counts.NumSamplers
1682         Записывает в QBSSRegisterCounts.ShaderResourceCount значение Counts.NumSRVs
1683         Записывает в QBSSRegisterCounts.ConstantBufferCount значение Counts.NumCBs
1684         Записывает в QBSSRegisterCounts.UnorderedAccessCount значение Counts.NumUAVs
1686         Вызывает check(QBSSRegisterCounts.SamplerCount <= MAX_SAMPLERS)
1687         Вызывает check(QBSSRegisterCounts.ShaderResourceCount <= MAX_SRVS)
1688         Вызывает check(QBSSRegisterCounts.ConstantBufferCount <= MAX_CBS)
1689         Вызывает check(QBSSRegisterCounts.UnorderedAccessCount <= MAX_UAVS)
1691         Выходит из ближайшего цикла или switch — break;
1693       Ветка default
1694         Вызывает checkNoEntry()
1697     Вызывает SetBoundShaderStateFlags(QBSS, RayTracingShader)
1699     Возвращает RootSignatureManager.GetRootSignature(QBSS)
```

<a id="sym-1269502"></a>

## FD3D12BoundRenderTargets::FD3D12BoundRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1705 · function

```
FD3D12BoundRenderTargets::FD3D12BoundRenderTargets(FD3D12RenderTargetView ** RTArray,uint32 NumActiveRTs,FD3D12DepthStencilView * DSView)
```

AST · строки 1705–1710

```
1707 Вызывает FMemory::Memcpy(RenderTargetViews, RTArray, sizeof(RenderTargetViews))
1708 Записывает в DepthStencilView значение DSView
1709 Записывает в NumActiveTargets значение NumActiveRTs
```

<a id="sym-1269503"></a>

## FD3D12BoundRenderTargets::~FD3D12BoundRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1712 · function

```
FD3D12BoundRenderTargets::~FD3D12BoundRenderTargets()
```

AST · строки 1712–1714

```
1713 Пустое тело функции.
```

<a id="sym-1269504"></a>

## LogExecuteCommandLists

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1716 · function

```
void LogExecuteCommandLists(uint32 NumCommandLists,ID3D12CommandList * const * ppCommandLists)
```

AST · строки 1716–1723

```
1718 Цикл — for (uint32 i = 0; i < NumCommandLists; i++)
1720   Объявляет — ID3D12CommandList* const pCurrentCommandList = ppCommandLists[i];
1721   Вызывает UE_LOGF(LogD3D12RHI, Log, "*** [tid:%08x] EXECUTE (CmdList: %016llX) %u/%u ***", FPlatformTLS::GetCurrentThreadId(), pCurrentCommandList, i + 1, NumCommandLists)
```

<a id="sym-1269505"></a>

## AssertResourceState

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1742 · function

```
bool AssertResourceState(ID3D12CommandList * pCommandList,FD3D12Resource * pResource,const D3D12_RESOURCE_STATES & State,uint32 Subresource)
```

AST · строки 1742–1754

```
1745 Если (!pResource)
1749   Возвращает true
1752 Объявляет — FD3D12ViewSubset ViewSubset(Subresource, pResource->GetMipLevels(), pResource->GetArraySize(), pResource->GetPlaneCount());
1753 Возвращает AssertResourceState(pCommandList, pResource, State, ViewSubset)
```

<a id="sym-1269506"></a>

## AssertResourceState

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1756 · function

```
bool AssertResourceState(ID3D12CommandList * pCommandList,FD3D12Resource * pResource,const D3D12_RESOURCE_STATES & State,const FD3D12ViewSubset & ViewSubset)
```

AST · строки 1756–1795

```
1758 Ветка препроцессора — #if PLATFORM_WINDOWS
1760   Если (!pResource)
1764     Возвращает true
1768   Объявляет — static const bool bWithD3DDebug = GRHIGlobals.IsDebugLayerEnabled;
1769   Если (!bWithD3DDebug)
1771     Вызывает UE_LOGF(LogD3D12RHI, Fatal, "*** AssertResourceState requires the debug layer ***")
1772     Возвращает false
1776   Объявляет — TRefCountPtr<ID3D12DebugCommandList> pDebugCommandList;
1777   Вызывает VERIFYD3D12RESULT(pCommandList->QueryInterface(pDebugCommandList.GetInitReference()))
1780   Объявляет — ID3D12Resource* pD3D12Resource = pResource->GetResource();
1781   Вызывает check(pD3D12Resource)
1784   Перебор — for (uint32 SubresourceIndex : ViewSubset)
1786     Объявляет — const bool bGoodState = !!pDebugCommandList->AssertResourceState(pD3D12Resource, SubresourceIndex, State);
1787     Если (!bGoodState)
1789       Возвращает false
1794 Возвращает true
```

<a id="sym-1269507"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1802 · prototype

```
DEFINE_STAT(STAT_D3D12PresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269508"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1803 · prototype

```
DEFINE_STAT(STAT_D3D12CustomPresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269509"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1805 · prototype

```
DEFINE_STAT(STAT_D3D12NumCommandAllocators)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269510"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1806 · prototype

```
DEFINE_STAT(STAT_D3D12NumCommandLists)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269511"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1807 · prototype

```
DEFINE_STAT(STAT_D3D12NumQueryHeaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269512"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1808 · prototype

```
DEFINE_STAT(STAT_D3D12NumPSOs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269513"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1809 · prototype

```
DEFINE_STAT(STAT_D3D12ExecutedCommandLists)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269514"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1810 · prototype

```
DEFINE_STAT(STAT_D3D12ExecutedCommandListBatches)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269515"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1812 · prototype

```
DEFINE_STAT(STAT_D3D12TexturesAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269516"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1813 · prototype

```
DEFINE_STAT(STAT_D3D12TexturesReleased)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269517"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1814 · prototype

```
DEFINE_STAT(STAT_D3D12CreateTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269518"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1815 · prototype

```
DEFINE_STAT(STAT_D3D12LockTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269519"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1816 · prototype

```
DEFINE_STAT(STAT_D3D12UnlockTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269520"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1817 · prototype

```
DEFINE_STAT(STAT_D3D12CreateBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269521"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1818 · prototype

```
DEFINE_STAT(STAT_D3D12CopyToStagingBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269522"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1819 · prototype

```
DEFINE_STAT(STAT_D3D12LockBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269523"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1820 · prototype

```
DEFINE_STAT(STAT_D3D12UnlockBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269524"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1821 · prototype

```
DEFINE_STAT(STAT_D3D12CommitTransientResourceTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269525"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1822 · prototype

```
DEFINE_STAT(STAT_D3D12DecommitTransientResourceTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269526"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1824 · prototype

```
DEFINE_STAT(STAT_D3D12UAVBarriers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269527"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1826 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceHeapsAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269528"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1827 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceHeapsActive)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269529"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1828 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceHeapsInUseByGPU)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269530"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1829 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceHeapsVersioned)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269531"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1830 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceDescriptorsInitialized)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269532"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1831 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceDescriptorsUpdated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269533"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1832 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceGPUDescriptorsCopied)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269534"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1833 · prototype

```
DEFINE_STAT(STAT_D3D12BindlessResourceHeapGPUMemoryUsage)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269535"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1835 · prototype

```
DEFINE_STAT(STAT_D3D12NewBoundShaderStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269536"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1836 · prototype

```
DEFINE_STAT(STAT_D3D12CreateBoundShaderStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269537"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1837 · prototype

```
DEFINE_STAT(STAT_D3D12NumBoundShaderState)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269538"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1838 · prototype

```
DEFINE_STAT(STAT_D3D12SetBoundShaderState)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269539"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1840 · prototype

```
DEFINE_STAT(STAT_D3D12UpdateUniformBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269540"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1842 · prototype

```
DEFINE_STAT(STAT_D3D12CommitResourceTables)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269541"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1843 · prototype

```
DEFINE_STAT(STAT_D3D12SetTextureInTableCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269542"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1845 · prototype

```
DEFINE_STAT(STAT_D3D12DispatchShaderBundle)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269543"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1847 · prototype

```
DEFINE_STAT(STAT_D3D12ClearShaderResourceViewsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269544"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1848 · prototype

```
DEFINE_STAT(STAT_D3D12SetShaderResourceViewTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269545"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1849 · prototype

```
DEFINE_STAT(STAT_D3D12SetUnorderedAccessViewTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269546"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1850 · prototype

```
DEFINE_STAT(STAT_D3D12CommitGraphicsConstants)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269547"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1851 · prototype

```
DEFINE_STAT(STAT_D3D12CommitComputeConstants)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269548"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1852 · prototype

```
DEFINE_STAT(STAT_D3D12SetShaderUniformBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269549"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1854 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269550"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1855 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateRebuildPSOTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269551"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1856 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateFindPSOTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269552"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1857 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateSetSRVTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269553"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1858 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateSetUAVTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269554"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1859 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateSetVertexBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269555"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1860 · prototype

```
DEFINE_STAT(STAT_D3D12ApplyStateSetConstantBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269556"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1861 · prototype

```
DEFINE_STAT(STAT_D3D12ClearMRT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269557"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1863 · prototype

```
DEFINE_STAT(STAT_D3D12ExecuteCommandListTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269558"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1864 · prototype

```
DEFINE_STAT(STAT_D3D12WaitForFenceTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269559"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1866 · prototype

```
DEFINE_STAT(STAT_D3D12MemoryCurrentTotal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269560"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1867 · prototype

```
DEFINE_STAT(STAT_D3D12RenderTargets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269561"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1868 · prototype

```
DEFINE_STAT(STAT_D3D12UAVTextures)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269562"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1869 · prototype

```
DEFINE_STAT(STAT_D3D12Textures)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269563"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1870 · prototype

```
DEFINE_STAT(STAT_D3D12UAVBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269564"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1871 · prototype

```
DEFINE_STAT(STAT_D3D12RTBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269565"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1872 · prototype

```
DEFINE_STAT(STAT_D3D12Buffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269566"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1873 · prototype

```
DEFINE_STAT(STAT_D3D12TransientHeaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269567"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1875 · prototype

```
DEFINE_STAT(STAT_D3D12RenderTargetStandAloneAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269568"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1876 · prototype

```
DEFINE_STAT(STAT_D3D12UAVTextureStandAloneAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269569"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1877 · prototype

```
DEFINE_STAT(STAT_D3D12TextureStandAloneAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269570"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1878 · prototype

```
DEFINE_STAT(STAT_D3D12UAVBufferStandAloneAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269571"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1879 · prototype

```
DEFINE_STAT(STAT_D3D12BufferStandAloneAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269572"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1881 · prototype

```
DEFINE_STAT(STAT_D3D12RenderTargetStandAloneCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269573"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1882 · prototype

```
DEFINE_STAT(STAT_D3D12UAVTextureStandAloneCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269574"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1883 · prototype

```
DEFINE_STAT(STAT_D3D12TextureStandAloneCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269575"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1884 · prototype

```
DEFINE_STAT(STAT_D3D12UAVBufferStandAloneCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269576"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1885 · prototype

```
DEFINE_STAT(STAT_D3D12BufferStandAloneCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269577"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1887 · prototype

```
DEFINE_STAT(STAT_D3D12TextureAllocatorAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269578"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1888 · prototype

```
DEFINE_STAT(STAT_D3D12TextureAllocatorUnused)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269579"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1889 · prototype

```
DEFINE_STAT(STAT_D3D12TextureAllocatorCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269580"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1891 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolMemoryAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269581"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1892 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolMemoryUsed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269582"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1893 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolMemoryFree)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269583"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1894 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolAlignmentWaste)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269584"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1895 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolPageCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269585"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1896 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolFullPages)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269586"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1897 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolFragmentation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269587"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1898 · prototype

```
DEFINE_STAT(STAT_D3D12BufferPoolFragmentationPercentage)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269588"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1900 · prototype

```
DEFINE_STAT(STAT_D3D12UploadPoolMemoryAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269589"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1901 · prototype

```
DEFINE_STAT(STAT_D3D12UploadPoolMemoryUsed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269590"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1902 · prototype

```
DEFINE_STAT(STAT_D3D12UploadPoolMemoryFree)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269591"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1903 · prototype

```
DEFINE_STAT(STAT_D3D12UploadPoolAlignmentWaste)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269592"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1904 · prototype

```
DEFINE_STAT(STAT_D3D12UploadPoolPageCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269593"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1905 · prototype

```
DEFINE_STAT(STAT_D3D12UploadPoolFullPages)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269594"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1907 · prototype

```
DEFINE_STAT(STAT_D3D12ReservedResourcePhysical)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269595"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1909 · prototype

```
DEFINE_STAT(STAT_UniqueSamplers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269596"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1911 · prototype

```
DEFINE_STAT(STAT_ViewHeapChanged)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269597"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1912 · prototype

```
DEFINE_STAT(STAT_SamplerHeapChanged)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269598"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1914 · prototype

```
DEFINE_STAT(STAT_NumViewOnlineDescriptorHeaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269599"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1915 · prototype

```
DEFINE_STAT(STAT_NumSamplerOnlineDescriptorHeaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269600"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1916 · prototype

```
DEFINE_STAT(STAT_NumReuseableSamplerOnlineDescriptorTables)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269601"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1917 · prototype

```
DEFINE_STAT(STAT_NumReuseableSamplerOnlineDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269602"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1918 · prototype

```
DEFINE_STAT(STAT_NumReservedViewOnlineDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269603"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1919 · prototype

```
DEFINE_STAT(STAT_NumReservedSamplerOnlineDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269604"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1920 · prototype

```
DEFINE_STAT(STAT_NumReusedSamplerOnlineDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269605"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1922 · prototype

```
DEFINE_STAT(STAT_GlobalViewHeapFreeDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269606"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1923 · prototype

```
DEFINE_STAT(STAT_GlobalViewHeapReservedDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269607"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1924 · prototype

```
DEFINE_STAT(STAT_GlobalViewHeapUsedDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269608"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1925 · prototype

```
DEFINE_STAT(STAT_GlobalViewHeapWastedDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269609"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1926 · prototype

```
DEFINE_STAT(STAT_GlobalViewHeapBlockAllocations)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269610"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1928 · prototype

```
DEFINE_STAT(STAT_ViewOnlineDescriptorHeapMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269611"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1929 · prototype

```
DEFINE_STAT(STAT_SamplerOnlineDescriptorHeapMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269612"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1931 · prototype

```
DEFINE_STAT(STAT_ExplicitSamplerDescriptorHeaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269613"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1932 · prototype

```
DEFINE_STAT(STAT_ExplicitSamplerDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269614"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1934 · prototype

```
DEFINE_STAT(STAT_ExplicitViewDescriptorHeaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269615"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1935 · prototype

```
DEFINE_STAT(STAT_ExplicitViewDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269616"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1937 · prototype

```
DEFINE_STAT(STAT_ExplicitMaxUsedSamplerDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269617"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1938 · prototype

```
DEFINE_STAT(STAT_ExplicitUsedSamplerDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269618"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1939 · prototype

```
DEFINE_STAT(STAT_ExplicitUsedViewDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1269619"></a>

## BuildComputeShaderRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 1948 · function

```
bool BuildComputeShaderRootSignature(const TConstArrayView<uint8> & ShaderCode,D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,TRefCountPtr<ID3DBlob> & OutRootSigBlob,int32 & OutNativeBytecodeOffset)
```

AST · строки 1948–2017

```
1950 Если (ShaderCode.Num() == 0)
1952   Возвращает false
1956 Объявляет — FShaderCodeReader CodeReader(ShaderCode);
1959 Объявляет — const FShaderCodePackedResourceCounts* PackedResourceCounts = CodeReader.FindOptionalData<FShaderCodePackedResourceCounts>();
1960 Если (!PackedResourceCounts)
1962   Вызывает UE_LOGF(LogD3D12RHI, Warning, "BuildComputeShaderRootSignature: No resource counts found in shader blob")
1963   Возвращает false
1967 Объявляет — FMemoryReaderView Ar(ShaderCode, true);
1968 Объявляет — FShaderResourceTable SRT;
1969 Операция — Ar << SRT
1970 Записывает в OutNativeBytecodeOffset значение Ar.Tell()
1973 Объявляет — FD3D12QuantizedBoundShaderState QBSS{};
1977 Объявляет — FD3D12ShaderData TempShaderData;
1978 Записывает в TempShaderData.ResourceCounts значение *PackedResourceCounts
1980 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
1982   Объявляет — int32 VendorExtensionTableSize = 0;
1983   Объявляет — auto* VendorExtensionData = CodeReader.FindOptionalDataAndSize(FShaderCodeVendorExtension::Key, VendorExtensionTableSize);
1984   Если (VendorExtensionData && VendorExtensionTableSize > 0)
1986     Объявляет — FBufferReader VendorAr((void*)VendorExtensionData, VendorExtensionTableSize, false);
1987     Операция — VendorAr << TempShaderData.VendorExtensions
1993 Записывает в GRHISupportsShaderRootConstants значение true
1996 Вызывает QuantizeBoundShaderStateCommon(QBSS, &TempShaderData, ResourceBindingTier, SV_All, true /*bAllowUAVs*/)
1999 Объявляет — FD3D12RootSignatureDesc RootSigDesc(QBSS, ResourceBindingTier);
2002 Объявляет — TRefCountPtr<ID3DBlob> ErrorBlob;
2003 Объявляет — HRESULT hr = D3DX12SerializeVersionedRootSignature( &RootSigDesc.GetDesc(), D3D_ROOT_SIGNATURE_VERSION_1_1, OutRootSigBlob.GetInitReference(), ErrorBlob.GetInitReference());
2009 Если (FAILED(hr))
2011   Вызывает UE_LOGF(LogD3D12RHI, Error, "BuildComputeShaderRootSignature: Failed to serialize root signature: 0x%08X %ls", hr, ErrorBlob ? ANSI_TO_TCHAR((const char*)ErrorBlob->GetBufferPointer()) : TEXT(""))
2013   Возвращает false
2016 Возвращает true
```

<a id="sym-1269620"></a>

## BuildGraphicsShaderRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Util.cpp, строка 2026 · function

```
bool BuildGraphicsShaderRootSignature(const TArray<uint8> ShaderBlobs[SF_NumGraphicsFrequencies],D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,bool bHasInputLayout,TRefCountPtr<ID3DBlob> & OutRootSigBlob)
```

AST с фрагментами · строки 2026–2117

```
2029 Операция — struct FStageInfo { EShaderFrequency Freq; EShaderVisibility Visibility; bool bAllowUAVs; }
2030 Объявляет — const FStageInfo StageInfos[] = { { SF_Vertex, SV_Vertex, true }, { SF_Pixel, SV_Pixel, true }, { SF_Geometry, SV_Geometry, false }, #if PLATFORM_SUPPORTS_MESH_SHADERS { SF_Mesh, SV_Mesh, true }, { SF_Amplification, SV_Amplification, true }, #endif };
2044 Объявляет — const bool bPrevRootConstants = GRHISupportsShaderRootConstants;
2045 Объявляет — const bool bPrevMeshShaders = GRHISupportsMeshShadersTier0;
2046 Записывает в GRHISupportsShaderRootConstants значение true
2047 Записывает в GRHISupportsMeshShadersTier0 значение true
2048 Операция — ON_SCOPE_EXIT { GRHISupportsShaderRootConstants = bPrevRootConstants
2051 Записывает в GRHISupportsMeshShadersTier0 значение bPrevMeshShaders
```

<a id="sym-1269621"></a>

## D3D12RHI::VerifyD3D12Result

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 27 · prototype

```
void D3D12RHI::VerifyD3D12Result(HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,ID3D12Device * Device,FString Message=FString ())
```

[Разбор связанной реализации](symbols-1270.md#sym-1269483)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application exits with an appropriate error message.
@param	Result - The result code to check
@param	Code - The code which yielded the result.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
```

<a id="sym-1269622"></a>

## D3D12RHI::VerifyD3D12CreateTextureResult

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 36 · prototype

```
void D3D12RHI::VerifyD3D12CreateTextureResult(HRESULT D3DResult,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,const D3D12_RESOURCE_DESC & TextureDesc,ID3D12Device * Device)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269484)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application exits with an appropriate error message.
@param	Result - The result code to check
@param	Code - The code which yielded the result.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
```

<a id="sym-1269623"></a>

## D3D12RHI::LogPageFaultData

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 47 · prototype

```
void D3D12RHI::LogPageFaultData(class FD3D12Adapter * InAdapter,FD3D12Device * InDevice,D3D12_GPU_VIRTUAL_ADDRESS InPageFaultAddress)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269469)

Комментарий исходника

```
Checks if given GPU virtual address corresponds to any known resource allocations and logs results
```

<a id="sym-1269624"></a>

## ShouldSetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 58 · prototype

```
bool ShouldSetD3D12ResourceName(const FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269449)

<a id="sym-1269625"></a>

## SetD3D12ObjectName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 60 · prototype

```
void SetD3D12ObjectName(ID3D12Object * Object,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269450)

<a id="sym-1269626"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 62 · prototype

```
void SetD3D12ResourceName(FD3D12ResourceLocation & ResourceLocation,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269452)

<a id="sym-1269627"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 63 · prototype

```
void SetD3D12ResourceName(FD3D12Resource * Resource,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269451)

<a id="sym-1269628"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 64 · prototype

```
void SetD3D12ResourceName(FD3D12Buffer * Resource,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269453)

<a id="sym-1269629"></a>

## SetD3D12ResourceName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 65 · prototype

```
void SetD3D12ResourceName(FD3D12Texture * Resource,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269454)

<a id="sym-1269630"></a>

## GetD312ObjectName

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 67 · prototype

```
FString GetD312ObjectName(ID3D12Object * const Object)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269455)

<a id="sym-1269631"></a>

## FShaderRegisterCounts::operator ==

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 99 · function

```
bool FShaderRegisterCounts::operator ==(const FShaderRegisterCounts & RHS) const
```

AST · строки 99–105

```
101 Возвращает SamplerCount == RHS.SamplerCount && ConstantBufferCount == RHS.ConstantBufferCount && ShaderResourceCount == RHS.ShaderResourceCount && UnorderedAccessCount == RHS.UnorderedAccessCount
```

<a id="sym-1269632"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 107 · function

```
uint32 GetTypeHash(const FShaderRegisterCounts & Counts)
```

AST · строки 107–114

```
109 Объявляет — uint32 Hash = GetTypeHash(Counts.SamplerCount);
110 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Counts.ConstantBufferCount))
111 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Counts.ShaderResourceCount))
112 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Counts.UnorderedAccessCount))
113 Возвращает Hash
```

<a id="sym-1269633"></a>

## FD3D12QuantizedBoundShaderState::operator ==

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 138 · function

```
bool FD3D12QuantizedBoundShaderState::operator ==(const FD3D12QuantizedBoundShaderState & RHS) const
```

AST · строки 138–144

```
140 Возвращает ShaderBindingLayout == RHS.ShaderBindingLayout && RegisterCounts == RHS.RegisterCounts && RootSignatureType == RHS.RootSignatureType && Flags == RHS.Flags
```

<a id="sym-1269634"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 146 · function

```
uint32 GetTypeHash(const FD3D12QuantizedBoundShaderState & State)
```

AST · строки 146–156

```
148 Объявляет — uint32 Hash = GetTypeHash(State.ShaderBindingLayout);
149 Цикл — for (int32 Index = 0; Index < SV_ShaderVisibilityCount; ++Index)
151   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(State.RegisterCounts[Index]))
153 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(State.RootSignatureType))
154 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(State.Flags))
155 Возвращает Hash
```

<a id="sym-1269635"></a>

## FD3D12QuantizedBoundShaderState::InitShaderRegisterCounts

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 158 · prototype

```
void FD3D12QuantizedBoundShaderState::InitShaderRegisterCounts(D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,const FShaderCodePackedResourceCounts & Counts,FShaderRegisterCounts & Shader,bool bAllowUAVs=false)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269485)

<a id="sym-1269636"></a>

## GetD3D12CubeFace

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 166 · function

```
uint32 GetD3D12CubeFace(ECubeFace Face)
```

AST · строки 166–184

```
168 Выбор ветви — switch (Face)
170   Ветка CubeFace_PosX
171   Ветка default
172     Возвращает 0
173   Ветка CubeFace_NegX
174     Возвращает 1
175   Ветка CubeFace_PosY
176     Возвращает 2
177   Ветка CubeFace_NegY
178     Возвращает 3
179   Ветка CubeFace_PosZ
180     Возвращает 4
181   Ветка CubeFace_NegZ
182     Возвращает 5
183 Операция — ;
```

<a id="sym-1269637"></a>

## CalcSubresource

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 189 · function

```
uint32 CalcSubresource(uint32 MipSlice,uint32 ArraySlice,uint32 MipLevels)
```

AST · строки 189–192

```
191 Возвращает MipSlice + ArraySlice * MipLevels
```

<a id="sym-1269638"></a>

## FD3D12LockedKey::FD3D12LockedKey

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 204 · function

```
FD3D12LockedKey::FD3D12LockedKey()
```

AST · строки 204–206

```
204 Инициализирует — : SourceObject(NULL) , Subresource(0)
206 Пустое тело функции.
```

<a id="sym-1269639"></a>

## FD3D12LockedKey::FD3D12LockedKey

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 207 · function

```
FD3D12LockedKey::FD3D12LockedKey(FD3D12Resource * source,uint32 subres=0)
```

AST · строки 207–209

```
207 Инициализирует — : SourceObject((void*)source) , Subresource(subres)
209 Пустое тело функции.
```

<a id="sym-1269640"></a>

## FD3D12LockedKey::FD3D12LockedKey

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 210 · function

```
FD3D12LockedKey::FD3D12LockedKey(class FD3D12ResourceLocation * source,uint32 subres=0)
```

AST · строки 210–212

```
210 Инициализирует — : SourceObject((void*)source) , Subresource(subres)
212 Пустое тело функции.
```

<a id="sym-1269641"></a>

## FD3D12LockedKey::FD3D12LockedKey

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 215 · function

```
FD3D12LockedKey::FD3D12LockedKey(ClassType * source,uint32 subres=0)
```

AST · строки 215–217

```
215 Инициализирует — : SourceObject((void*)source) , Subresource(subres)
217 Пустое тело функции.
```

<a id="sym-1269642"></a>

## FD3D12LockedKey::operator ==

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 218 · function

```
bool FD3D12LockedKey::operator ==(const FD3D12LockedKey & Other) const
```

AST · строки 218–221

```
220 Возвращает SourceObject == Other.SourceObject && Subresource == Other.Subresource
```

<a id="sym-1269643"></a>

## FD3D12LockedKey::operator !=

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 222 · function

```
bool FD3D12LockedKey::operator !=(const FD3D12LockedKey & Other) const
```

AST · строки 222–225

```
224 Возвращает SourceObject != Other.SourceObject || Subresource != Other.Subresource
```

<a id="sym-1269644"></a>

## FD3D12LockedKey::GetHash

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 226 · function

```
uint32 FD3D12LockedKey::GetHash() const
```

Возвращает результат PointerHash с аргументами SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает PointerHash(SourceObject)
```

<a id="sym-1269645"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 232 · function

```
uint32 GetTypeHash(const FD3D12LockedKey & K)
```

Возвращает результат K.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает K.GetHash()
```

<a id="sym-1269646"></a>

## FD3D12BoundRenderTargets::FD3D12BoundRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 248 · prototype

```
FD3D12BoundRenderTargets::FD3D12BoundRenderTargets(FD3D12RenderTargetView ** RTArray,uint32 NumActiveRTs,FD3D12DepthStencilView * DSView)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269502)

Комментарий исходника

```
Initialization constructor: requires the state cache.
```

<a id="sym-1269647"></a>

## FD3D12BoundRenderTargets::~FD3D12BoundRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 251 · prototype

```
FD3D12BoundRenderTargets::~FD3D12BoundRenderTargets()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269503)

Комментарий исходника

```
Destructor.
```

<a id="sym-1269648"></a>

## FD3D12BoundRenderTargets::GetNumActiveTargets

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 254 · function

```
int32 FD3D12BoundRenderTargets::GetNumActiveTargets() const
```

AST · строки 254–254

```
254 Возвращает NumActiveTargets
```

<a id="sym-1269649"></a>

## FD3D12BoundRenderTargets::GetRenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 255 · function

```
FD3D12RenderTargetView * FD3D12BoundRenderTargets::GetRenderTargetView(int32 TargetIndex)
```

Возвращает результат индексирования RenderTargetViews значением TargetIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RenderTargetViews.

Границы Ctags · строки 255–255

```
255 Возвращает RenderTargetViews[TargetIndex]
```

<a id="sym-1269650"></a>

## FD3D12BoundRenderTargets::GetDepthStencilView

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 256 · function

```
FD3D12DepthStencilView * FD3D12BoundRenderTargets::GetDepthStencilView()
```

Границы Ctags · строки 256–256

```
256 Возвращает DepthStencilView
```

<a id="sym-1269651"></a>

## LogExecuteCommandLists

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 269 · prototype

```
void LogExecuteCommandLists(uint32 NumCommandLists,ID3D12CommandList * const * ppCommandLists)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269504)

<a id="sym-1269652"></a>

## FThreadsafeQueue::GetSize

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 283 · function

```
const uint32 FThreadsafeQueue::GetSize() const
```

AST · строки 283–283

```
283 Возвращает Size
```

<a id="sym-1269653"></a>

## FThreadsafeQueue::Enqueue

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 285 · function

```
void FThreadsafeQueue::Enqueue(const Type & Item)
```

AST · строки 285–290

```
287 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
288 Вызывает Items.Enqueue(Item)
289 Операция — Size++
```

<a id="sym-1269654"></a>

## FThreadsafeQueue::Dequeue

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 292 · function

```
bool FThreadsafeQueue::Dequeue(Type & Result)
```

AST · строки 292–297

```
294 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
295 Операция — Size--
296 Возвращает Items.Dequeue(Result)
```

<a id="sym-1269655"></a>

## FThreadsafeQueue::Dequeue

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 300 · function

```
bool FThreadsafeQueue::Dequeue(Type & Result,const CompareFunc & Func)
```

AST · строки 300–316

```
302 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
304 Если (Items.Peek(Result))
306   Если (Func(Result))
308     Вызывает Items.Dequeue(Result)
309     Операция — Size--
311     Возвращает true
315 Возвращает false
```

<a id="sym-1269656"></a>

## FThreadsafeQueue::BatchDequeue

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 319 · function

```
bool FThreadsafeQueue::BatchDequeue(TArray<ResultType> & Result,const CompareFunc & Func,uint32 MaxItems)
```

AST · строки 319–342

```
321 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
323 Объявляет — uint32 i = 0;
324 Объявляет — Type Item;
325 Цикл с условием — while (Items.Peek(Item) && i <= MaxItems)
327   Если (Func(Item))
329     Вызывает Items.Dequeue(Item)
330     Операция — Size--
331     Вызывает Result.Emplace(Item)
333     Операция — i++
335   Иначе
337     Выходит из ближайшего цикла или switch — break;
341 Возвращает i > 0
```

<a id="sym-1269657"></a>

## FThreadsafeQueue::Peek

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 344 · function

```
bool FThreadsafeQueue::Peek(Type & Result)
```

AST · строки 344–348

```
346 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
347 Возвращает Items.Peek(Result)
```

<a id="sym-1269658"></a>

## FThreadsafeQueue::IsEmpty

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 350 · function

```
bool FThreadsafeQueue::IsEmpty()
```

AST · строки 350–354

```
352 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
353 Возвращает Items.IsEmpty()
```

<a id="sym-1269659"></a>

## FThreadsafeQueue::Empty

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 356 · function

```
void FThreadsafeQueue::Empty()
```

AST · строки 356–362

```
358 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
360 Объявляет — Type Result;
361 Цикл с условием — while (Items.Dequeue(Result))
```

<a id="sym-1269660"></a>

## IsCPUWritable

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 365 · function

```
bool IsCPUWritable(D3D12_HEAP_TYPE HeapType,const D3D12_HEAP_PROPERTIES * pCustomHeapProperties=nullptr)
```

AST · строки 365–371

```
367 Вызывает check(HeapType == D3D12_HEAP_TYPE_CUSTOM ? pCustomHeapProperties != nullptr : true)
368 Возвращает HeapType == D3D12_HEAP_TYPE_UPLOAD || (HeapType == D3D12_HEAP_TYPE_CUSTOM && (pCustomHeapProperties->CPUPageProperty == D3D12_CPU_PAGE_PROPERTY_WRITE_COMBINE || pCustomHeapProperties->CPUPageProperty == D3D12_CPU_PAGE_PROPERTY_WRITE_BACK))
```

<a id="sym-1269661"></a>

## IsGPUOnly

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 373 · function

```
bool IsGPUOnly(D3D12_HEAP_TYPE HeapType,const D3D12_HEAP_PROPERTIES * pCustomHeapProperties=nullptr)
```

AST · строки 373–379

```
375 Вызывает check(HeapType == D3D12_HEAP_TYPE_CUSTOM ? pCustomHeapProperties != nullptr : true)
376 Возвращает HeapType == D3D12_HEAP_TYPE_DEFAULT || (HeapType == D3D12_HEAP_TYPE_CUSTOM && (pCustomHeapProperties->CPUPageProperty == D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE))
```

<a id="sym-1269662"></a>

## IsCPUAccessible

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 381 · function

```
bool IsCPUAccessible(D3D12_HEAP_TYPE HeapType,const D3D12_HEAP_PROPERTIES * pCustomHeapProperties=nullptr)
```

AST · строки 381–384

```
383 Возвращает !IsGPUOnly(HeapType, pCustomHeapProperties)
```

<a id="sym-1269663"></a>

## DetermineInitialBufferD3D12Access

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 386 · function

```
ED3D12Access DetermineInitialBufferD3D12Access(D3D12_HEAP_TYPE HeapType,const D3D12_HEAP_PROPERTIES * pCustomHeapProperties=nullptr)
```

AST · строки 386–397

```
388 Если (HeapType == D3D12_HEAP_TYPE_DEFAULT || IsCPUWritable(HeapType, pCustomHeapProperties))
390   Возвращает ED3D12Access::GenericRead
392 Иначе
394   Вызывает check(HeapType == D3D12_HEAP_TYPE_READBACK)
395   Возвращает ED3D12Access::CopyDest
```

<a id="sym-1269664"></a>

## GetTilesNeeded

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 399 · function

```
uint64 GetTilesNeeded(uint32 Width,uint32 Height,uint32 Depth,const D3D12_TILE_SHAPE & Shape)
```

AST · строки 399–404

```
401 Возвращает uint64((Width + Shape.WidthInTexels - 1) / Shape.WidthInTexels) * ((Height + Shape.HeightInTexels - 1) / Shape.HeightInTexels) * ((Depth + Shape.DepthInTexels - 1) / Shape.DepthInTexels)
```

<a id="sym-1269665"></a>

## Get4KTileShape

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 406 · function

```
void Get4KTileShape(D3D12_TILE_SHAPE * pTileShape,DXGI_FORMAT DXGIFormat,EPixelFormat UEFormat,D3D12_RESOURCE_DIMENSION Dimension,uint32 SampleCount)
```

AST · строки 406–569

```
409 Объявляет — uint32 BPU = GPixelFormats[UEFormat].BlockBytes * 8;
411 Выбор ветви — switch (Dimension)
413   Ветка D3D12_RESOURCE_DIMENSION_BUFFER
414   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE1D
416     Вызывает check(!UE::DXGIUtilities::IsBlockCompressedFormat(DXGIFormat))
417     Записывает в pTileShape->WidthInTexels значение (BPU == 0) ? 4096 : 4096 * 8 / BPU
418     Записывает в pTileShape->HeightInTexels значение 1
419     Записывает в pTileShape->DepthInTexels значение 1
421     Выходит из ближайшего цикла или switch — break;
422   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE2D
424     Записывает в pTileShape->DepthInTexels значение 1
425     Если (UE::DXGIUtilities::IsBlockCompressedFormat(DXGIFormat))
429       Вызывает check(BPU == 64 || BPU == 128)
430       Записывает в pTileShape->WidthInTexels значение 16 * UE::DXGIUtilities::GetWidthAlignment(DXGIFormat)
431       Записывает в pTileShape->HeightInTexels значение 16 * UE::DXGIUtilities::GetHeightAlignment(DXGIFormat)
432       Если (BPU == 64)
436         Вызывает check((DXGIFormat >= DXGI_FORMAT_BC1_TYPELESS && DXGIFormat <= DXGI_FORMAT_BC1_UNORM_SRGB) || (DXGIFormat >= DXGI_FORMAT_BC4_TYPELESS && DXGIFormat <= DXGI_FORMAT_BC4_SNORM))
438         Обновляет pTileShape->WidthInTexels операцией *= с 2
441     Иначе
443       Если (BPU <= 8)
445         Записывает в pTileShape->WidthInTexels значение 64
446         Записывает в pTileShape->HeightInTexels значение 64
448       Иначе
448         Если (BPU <= 16)
450           Записывает в pTileShape->WidthInTexels значение 64
451           Записывает в pTileShape->HeightInTexels значение 32
453         Иначе
453           Если (BPU <= 32)
455             Записывает в pTileShape->WidthInTexels значение 32
456             Записывает в pTileShape->HeightInTexels значение 32
458           Иначе
458             Если (BPU <= 64)
460               Записывает в pTileShape->WidthInTexels значение 32
461               Записывает в pTileShape->HeightInTexels значение 16
463             Иначе
463               Если (BPU <= 128)
465                 Записывает в pTileShape->WidthInTexels значение 16
466                 Записывает в pTileShape->HeightInTexels значение 16
468               Иначе
470                 Вызывает check(false)
473       Если (SampleCount <= 1)
476       Иначе
476         Если (SampleCount <= 2)
478           Обновляет pTileShape->WidthInTexels операцией /= с 2
479           Обновляет pTileShape->HeightInTexels операцией /= с 1
481         Иначе
481           Если (SampleCount <= 4)
483             Обновляет pTileShape->WidthInTexels операцией /= с 2
484             Обновляет pTileShape->HeightInTexels операцией /= с 2
486           Иначе
486             Если (SampleCount <= 8)
488               Обновляет pTileShape->WidthInTexels операцией /= с 4
489               Обновляет pTileShape->HeightInTexels операцией /= с 2
491             Иначе
491               Если (SampleCount <= 16)
493                 Обновляет pTileShape->WidthInTexels операцией /= с 4
494                 Обновляет pTileShape->HeightInTexels операцией /= с 4
496               Иначе
498                 Вызывает check(false)
501       Вызывает check(UE::DXGIUtilities::GetWidthAlignment(DXGIFormat) == 1)
502       Вызывает check(UE::DXGIUtilities::GetHeightAlignment(DXGIFormat) == 1)
505     Выходит из ближайшего цикла или switch — break;
507   Ветка D3D12_RESOURCE_DIMENSION_TEXTURE3D
509     Если (UE::DXGIUtilities::IsBlockCompressedFormat(DXGIFormat))
513       Вызывает check(BPU == 64 || BPU == 128)
514       Записывает в pTileShape->WidthInTexels значение 8 * UE::DXGIUtilities::GetWidthAlignment(DXGIFormat)
515       Записывает в pTileShape->HeightInTexels значение 8 * UE::DXGIUtilities::GetHeightAlignment(DXGIFormat)
516       Записывает в pTileShape->DepthInTexels значение 4
517       Если (BPU == 64)
521         Вызывает check((DXGIFormat >= DXGI_FORMAT_BC1_TYPELESS && DXGIFormat <= DXGI_FORMAT_BC1_UNORM_SRGB) || (DXGIFormat >= DXGI_FORMAT_BC4_TYPELESS && DXGIFormat <= DXGI_FORMAT_BC4_SNORM))
523         Обновляет pTileShape->DepthInTexels операцией *= с 2
526     Иначе
528       Если (BPU <= 8)
530         Записывает в pTileShape->WidthInTexels значение 16
531         Записывает в pTileShape->HeightInTexels значение 16
532         Записывает в pTileShape->DepthInTexels значение 16
534       Иначе
534         Если (BPU <= 16)
536           Записывает в pTileShape->WidthInTexels значение 16
537           Записывает в pTileShape->HeightInTexels значение 16
538           Записывает в pTileShape->DepthInTexels значение 8
540         Иначе
540           Если (BPU <= 32)
542             Записывает в pTileShape->WidthInTexels значение 16
543             Записывает в pTileShape->HeightInTexels значение 8
544             Записывает в pTileShape->DepthInTexels значение 8
546           Иначе
546             Если (BPU <= 64)
548               Записывает в pTileShape->WidthInTexels значение 8
549               Записывает в pTileShape->HeightInTexels значение 8
550               Записывает в pTileShape->DepthInTexels значение 8
552             Иначе
552               Если (BPU <= 128)
554                 Записывает в pTileShape->WidthInTexels значение 8
555                 Записывает в pTileShape->HeightInTexels значение 8
556                 Записывает в pTileShape->DepthInTexels значение 4
558               Иначе
560                 Вызывает check(false)
563       Вызывает check(UE::DXGIUtilities::GetWidthAlignment(DXGIFormat) == 1)
564       Вызывает check(UE::DXGIUtilities::GetHeightAlignment(DXGIFormat) == 1)
567     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1269666"></a>

## AssertResourceState

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 580 · prototype

```
bool AssertResourceState(ID3D12CommandList * pCommandList,FD3D12Resource * pResource,const D3D12_RESOURCE_STATES & State,uint32 Subresource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269505)

<a id="sym-1269667"></a>

## AssertResourceState

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 581 · prototype

```
bool AssertResourceState(ID3D12CommandList * pCommandList,FD3D12Resource * pResource,const D3D12_RESOURCE_STATES & State,const FD3D12ViewSubset & ViewSubset)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269506)

<a id="sym-1269668"></a>

## TranslatePrimitiveTopologyType

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 584 · function

```
D3D12_PRIMITIVE_TOPOLOGY_TYPE TranslatePrimitiveTopologyType(EPrimitiveTopologyType TopologyType)
```

AST · строки 584–596

```
586 Выбор ветви — switch (TopologyType)
588   Ветка EPrimitiveTopologyType::Triangle
588     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE
589   Ветка EPrimitiveTopologyType::Patch
589     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_PATCH
590   Ветка EPrimitiveTopologyType::Line
590     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_LINE
591   Ветка EPrimitiveTopologyType::Point
591     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT
592   Ветка default
593     Вызывает ensure(0)
594     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_UNDEFINED
```

<a id="sym-1269669"></a>

## TranslatePrimitiveType

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 598 · function

```
D3D_PRIMITIVE_TOPOLOGY TranslatePrimitiveType(EPrimitiveType PrimitiveType)
```

AST · строки 598–614

```
600 Выбор ветви — switch (PrimitiveType)
602   Ветка PT_TriangleList
602     Возвращает D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST
603   Ветка PT_TriangleStrip
603     Возвращает D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP
604   Ветка PT_LineList
604     Возвращает D3D_PRIMITIVE_TOPOLOGY_LINELIST
605   Ветка PT_PointList
605     Возвращает D3D_PRIMITIVE_TOPOLOGY_POINTLIST
606   Ветка препроцессора — #if defined(D3D12RHI_PRIMITIVE_TOPOLOGY_RECTLIST)
607     Ветка PT_RectList
607       Возвращает D3D12RHI_PRIMITIVE_TOPOLOGY_RECTLIST
610   Ветка default
611     Вызывает ensure(0)
612     Возвращает D3D_PRIMITIVE_TOPOLOGY_UNDEFINED
```

<a id="sym-1269670"></a>

## D3D12PrimitiveTypeToTopologyType

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 618 · function

```
D3D12_PRIMITIVE_TOPOLOGY_TYPE D3D12PrimitiveTypeToTopologyType(D3D_PRIMITIVE_TOPOLOGY PrimitiveType)
```

AST · строки 618–648

```
620 Выбор ветви — switch (PrimitiveType)
622   Ветка D3D_PRIMITIVE_TOPOLOGY_POINTLIST
623     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT
625   Ветка D3D_PRIMITIVE_TOPOLOGY_LINELIST
626   Ветка D3D_PRIMITIVE_TOPOLOGY_LINESTRIP
627   Ветка D3D_PRIMITIVE_TOPOLOGY_LINELIST_ADJ
628   Ветка D3D_PRIMITIVE_TOPOLOGY_LINESTRIP_ADJ
629     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_LINE
631   Ветка D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST
632   Ветка D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP
633   Ветка D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST_ADJ
634   Ветка D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP_ADJ
635     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE
637   Ветка препроцессора — #if defined(D3D12RHI_PRIMITIVE_TOPOLOGY_RECTLIST)
638     Ветка D3D12RHI_PRIMITIVE_TOPOLOGY_RECTLIST
639       Возвращает D3D12RHI_PRIMITIVE_TOPOLOGY_TYPE_RECT
642   Ветка D3D_PRIMITIVE_TOPOLOGY_UNDEFINED
643     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_UNDEFINED
645   Ветка default
646     Возвращает D3D12_PRIMITIVE_TOPOLOGY_TYPE_PATCH
```

<a id="sym-1269671"></a>

## GetMaxMSAAQuality

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 652 · function

```
uint32 GetMaxMSAAQuality(uint32 SampleCount)
```

AST · строки 652–663

```
654 Если (SampleCount <= DX_MAX_MSAA_COUNT)
658   Возвращает 0
662 Возвращает 0xffffffff
```

<a id="sym-1269672"></a>

## FD3D12ScopeLock::FD3D12ScopeLock

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 668 · function

```
FD3D12ScopeLock::FD3D12ScopeLock(FCriticalSection * CritSec)
```

AST · строки 668–668

```
668 Инициализирует — : CS(CritSec)
668 Вызывает CS->Lock()
```

<a id="sym-1269673"></a>

## FD3D12ScopeLock::~FD3D12ScopeLock

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 669 · function

```
FD3D12ScopeLock::~FD3D12ScopeLock()
```

Передаёт управление CS->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 669–669

```
669 Вызывает CS->Unlock()
```

<a id="sym-1269674"></a>

## FD3D12ScopeNoLock::FD3D12ScopeNoLock

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 677 · function

```
FD3D12ScopeNoLock::FD3D12ScopeNoLock(FCriticalSection * CritSec)
```

AST · строки 677–677

```
677 Пустое тело функции.
```

<a id="sym-1269675"></a>

## FD3D12ScopeNoLock::~FD3D12ScopeNoLock

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 678 · function

```
FD3D12ScopeNoLock::~FD3D12ScopeNoLock()
```

AST · строки 678–678

```
678 Пустое тело функции.
```

<a id="sym-1269676"></a>

## CheckResourceStateCompatibility

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 682 · function

```
bool CheckResourceStateCompatibility(D3D12_RESOURCE_STATES State,D3D12_RESOURCE_FLAGS Flags,FString & IncompatibilityReason)
```

AST · строки 682–725

```
685 Если (State & D3D12_RESOURCE_STATE_RENDER_TARGET)
687   Если (!(Flags & D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET))
689     Вызывает IncompatibilityReason.Append(TEXT("D3D12_RESOURCE_STATE_RENDER_TARGET requires D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET.\n"))
690     Возвращает false
695 Если (State & D3D12_RESOURCE_STATE_DEPTH_WRITE || State & D3D12_RESOURCE_STATE_DEPTH_READ)
697   Если (!(Flags & D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL))
699     Вызывает IncompatibilityReason.Append(TEXT("D3D12_RESOURCE_STATE_DEPTH_WRITE or D3D12_RESOURCE_STATE_DEPTH_READ requires D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL.\n"))
700     Возвращает false
705 Если (State & D3D12_RESOURCE_STATE_UNORDERED_ACCESS)
707   Если (!(Flags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS))
709     Вызывает IncompatibilityReason.Append(TEXT("D3D12_RESOURCE_STATE_UNORDERED_ACCESS requires D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.\n"))
710     Возвращает false
715 Если (State & (D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE))
717   Если (Flags & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
719     Вызывает IncompatibilityReason.Append(TEXT("D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE or D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE cannot be used with D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE.\n"))
720     Возвращает false
724 Возвращает true
```

<a id="sym-1269677"></a>

## D3D12DoesShaderFrequencySupportUAV

Source/Runtime/D3D12RHI/Private/D3D12Util.h, строка 727 · function

```
bool D3D12DoesShaderFrequencySupportUAV(EShaderFrequency ShaderFrequency)
```

AST с фрагментами · строки 727–737

```
729 Возвращает ShaderFrequency == SF_Pixel || ShaderFrequency == SF_Vertex || ShaderFrequency == SF_Compute #if PLATFORM_SUPPORTS_MESH_SHADERS || ShaderFrequency == SF_Mesh || ShaderFrequency == SF_Amplification #endif
```

<a id="sym-1269678"></a>

## TranslateVertexDeclaration

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 11 · function

```
void TranslateVertexDeclaration(const FVertexDeclarationElementList & Elements,TArray<D3D12_INPUT_ELEMENT_DESC> & OutElements)
```

AST · строки 11–69

```
13 Вызывает OutElements.Reset(Elements.Num())
15 Перебор — for (const FVertexElement& Element : Elements)
17   Объявляет — D3D12_INPUT_ELEMENT_DESC D3DElement = {};
18   Записывает в D3DElement.InputSlot значение Element.StreamIndex
19   Записывает в D3DElement.AlignedByteOffset значение Element.Offset
21   Выбор ветви — switch (Element.Type)
23     Ветка VET_Float1
23       Записывает в D3DElement.Format значение DXGI_FORMAT_R32_FLOAT
23       Выходит из ближайшего цикла или switch — break;
24     Ветка VET_Float2
24       Записывает в D3DElement.Format значение DXGI_FORMAT_R32G32_FLOAT
24       Выходит из ближайшего цикла или switch — break;
25     Ветка VET_Float3
25       Записывает в D3DElement.Format значение DXGI_FORMAT_R32G32B32_FLOAT
25       Выходит из ближайшего цикла или switch — break;
26     Ветка VET_Float4
26       Записывает в D3DElement.Format значение DXGI_FORMAT_R32G32B32A32_FLOAT
26       Выходит из ближайшего цикла или switch — break;
27     Ветка VET_PackedNormal
27       Записывает в D3DElement.Format значение DXGI_FORMAT_R8G8B8A8_SNORM
27       Выходит из ближайшего цикла или switch — break;
28     Ветка VET_UByte4
28       Записывает в D3DElement.Format значение DXGI_FORMAT_R8G8B8A8_UINT
28       Выходит из ближайшего цикла или switch — break;
29     Ветка VET_UByte4N
29       Записывает в D3DElement.Format значение DXGI_FORMAT_R8G8B8A8_UNORM
29       Выходит из ближайшего цикла или switch — break;
30     Ветка VET_Color
30       Записывает в D3DElement.Format значение DXGI_FORMAT_B8G8R8A8_UNORM
30       Выходит из ближайшего цикла или switch — break;
31     Ветка VET_Short2
31       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_SINT
31       Выходит из ближайшего цикла или switch — break;
32     Ветка VET_Short4
32       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_SINT
32       Выходит из ближайшего цикла или switch — break;
33     Ветка VET_Short2N
33       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_SNORM
33       Выходит из ближайшего цикла или switch — break;
34     Ветка VET_Half2
34       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_FLOAT
34       Выходит из ближайшего цикла или switch — break;
35     Ветка VET_Half4
35       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_FLOAT
35       Выходит из ближайшего цикла или switch — break;
36     Ветка VET_Short4N
36       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_SNORM
36       Выходит из ближайшего цикла или switch — break;
37     Ветка VET_UShort2
37       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_UINT
37       Выходит из ближайшего цикла или switch — break;
38     Ветка VET_UShort4
38       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_UINT
38       Выходит из ближайшего цикла или switch — break;
39     Ветка VET_UShort2N
39       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16_UNORM
39       Выходит из ближайшего цикла или switch — break;
40     Ветка VET_UShort4N
40       Записывает в D3DElement.Format значение DXGI_FORMAT_R16G16B16A16_UNORM
40       Выходит из ближайшего цикла или switch — break;
41     Ветка VET_URGB10A2N
41       Записывает в D3DElement.Format значение DXGI_FORMAT_R10G10B10A2_UNORM
41       Выходит из ближайшего цикла или switch — break;
42     Ветка VET_UInt
42       Записывает в D3DElement.Format значение DXGI_FORMAT_R32_UINT
42       Выходит из ближайшего цикла или switch — break;
43     Ветка default
43       Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Unknown RHI vertex element type %u", (uint8)Element.Type)
43       Выходит из ближайшего цикла или switch — break;
47   Записывает в D3DElement.SemanticIndex значение Element.AttributeIndex
48   Записывает в D3DElement.InputSlotClass значение Element.bUseInstanceIndex ? D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA : D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA
51   Записывает в D3DElement.InstanceDataStepRate значение Element.bUseInstanceIndex ? 1u : 0u
53   Вызывает OutElements.Add(D3DElement)
57 Вызывает Algo::Sort(OutElements, [](const D3D12_INPUT_ELEMENT_DESC& A, const D3D12_INPUT_ELEMENT_DESC& B) { if (A.InputSlot != B.InputSlot) { return A.InputSlot < B.InputSlot; } if (A.AlignedByteOffset != B.AlignedByteOffset) { return A.AlignedByteOffset < B.AlignedByteOffset; } return A.SemanticIndex < B.SemanticIndex; })
65 Перебор — for (D3D12_INPUT_ELEMENT_DESC& Elem : OutElements)
67   Записывает в Elem.SemanticName значение "ATTRIBUTE"
```

<a id="sym-1269679"></a>

## TranslateVertexDeclaration::__anonc1f086650102

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 58 · function

```
TranslateVertexDeclaration::__anonc1f086650102(const D3D12_INPUT_ELEMENT_DESC& A, const D3D12_INPUT_ELEMENT_DESC& B)
```

Лямбда AST · строки 58–62

```
57 Захват лямбды — []
59 Если (A.InputSlot != B.InputSlot)
59   Возвращает A.InputSlot < B.InputSlot
60 Если (A.AlignedByteOffset != B.AlignedByteOffset)
60   Возвращает A.AlignedByteOffset < B.AlignedByteOffset
61 Возвращает A.SemanticIndex < B.SemanticIndex
```

<a id="sym-1269680"></a>

## FD3D12VertexDeclarationKey::FD3D12VertexDeclarationKey

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 87 · function

```
FD3D12VertexDeclarationKey::FD3D12VertexDeclarationKey(const FVertexDeclarationElementList & InElements)
```

AST · строки 87–114

```
89 Вызывает FMemory::Memzero(StreamStrides)
93 Объявляет — TArray<D3D12_INPUT_ELEMENT_DESC> TranslatedElements;
94 Вызывает TranslateVertexDeclaration(InElements, TranslatedElements)
95 Записывает в VertexElements значение TranslatedElements
98 Перебор — for (const FVertexElement& Element : InElements)
100   Если (StreamStrides[Element.StreamIndex] != 0)
102     Вызывает ensure(StreamStrides[Element.StreamIndex] == Element.Stride)
104   Записывает в StreamStrides[Element.StreamIndex] значение Element.Stride
108 Перебор — for (D3D12_INPUT_ELEMENT_DESC& Elem : VertexElements)
108   Записывает в Elem.SemanticName значение nullptr
109 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(VertexElements.GetData(), VertexElements.Num() * sizeof(D3D12_INPUT_ELEMENT_DESC))
110 Записывает в HashNoStrides значение Hash
111 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(StreamStrides, sizeof(StreamStrides), Hash)
113 Перебор — for (D3D12_INPUT_ELEMENT_DESC& Elem : VertexElements)
113   Записывает в Elem.SemanticName значение "ATTRIBUTE"
```

<a id="sym-1269681"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 118 · function

```
uint32 GetTypeHash(const FD3D12VertexDeclarationKey & Key)
```

AST · строки 118–121

```
120 Возвращает Key.Hash
```

<a id="sym-1269682"></a>

## operator ==

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 124 · function

```
bool operator ==(const FD3D12VertexDeclarationKey & A,const FD3D12VertexDeclarationKey & B)
```

AST · строки 124–128

```
126 Возвращает A.VertexElements == B.VertexElements && !FMemory::Memcmp(A.StreamStrides, B.StreamStrides, sizeof(A.StreamStrides))
```

<a id="sym-1269683"></a>

## FVertexDeclarationCache::Find

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 133 · function

```
FVertexDeclarationRHIRef * FVertexDeclarationCache::Find(FD3D12VertexDeclarationKey Key)
```

Границы Ctags · строки 133–137

```
135 Объявляет — FScopeLock RWGuard(&LockGuard);
136 Возвращает Cache.Find(Key)
```

<a id="sym-1269684"></a>

## FVertexDeclarationCache::Add

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 139 · function

```
FVertexDeclarationRHIRef & FVertexDeclarationCache::Add(const FD3D12VertexDeclarationKey & InKey,const FVertexDeclarationRHIRef & InValue)
```

Границы Ctags · строки 139–143

```
141 Объявляет — FScopeLock RWGuard(&LockGuard);
142 Возвращает Cache.Add(InKey, InValue)
```

<a id="sym-1269685"></a>

## FVertexDeclarationCache::FindOrAdd

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 145 · function

```
FVertexDeclarationRHIRef * FVertexDeclarationCache::FindOrAdd(const FD3D12VertexDeclarationKey & InKey)
```

Границы Ctags · строки 145–156

```
147 Объявляет — FScopeLock RWGuard(&LockGuard);
149 Объявляет — FVertexDeclarationRHIRef* VertexDeclarationRefPtr = Cache.Find(InKey);
150 Если (VertexDeclarationRefPtr == nullptr)
152   Записывает в VertexDeclarationRefPtr значение &Cache.Add(InKey, new FD3D12VertexDeclaration(InKey.VertexElements, InKey.StreamStrides, InKey.Hash, InKey.HashNoStrides))
155 Возвращает VertexDeclarationRefPtr
```

<a id="sym-1269686"></a>

## FD3D12DynamicRHI::RHICreateVertexDeclaration

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 164 · function

```
FVertexDeclarationRHIRef FD3D12DynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 164–179

```
167 Объявляет — FD3D12VertexDeclarationKey Key(Elements);
170 Объявляет — FVertexDeclarationRHIRef* VertexDeclarationRefPtr = GVertexDeclarationCache.FindOrAdd(Key);
173 Вызывает check(VertexDeclarationRefPtr)
174 Вызывает check(IsValidRef(*VertexDeclarationRefPtr))
175 Объявляет — FD3D12VertexDeclaration* D3D12VertexDeclaration = (FD3D12VertexDeclaration*)VertexDeclarationRefPtr->GetReference();
176 Вызывает checkSlow(D3D12VertexDeclaration->VertexElements == Key.VertexElements)
178 Возвращает *VertexDeclarationRefPtr
```

<a id="sym-1269687"></a>

## FD3D12VertexDeclaration::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12VertexDeclaration.cpp, строка 181 · function

```
bool FD3D12VertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

AST · строки 181–224

```
183 Объявляет — const int32 NumVertElems = VertexElements.Num();
184 Вызывает Init.Empty(NumVertElems)
185 Вызывает Init.AddUninitialized(NumVertElems)
187 Цикл — for (int32 Idx = 0; Idx < NumVertElems; ++Idx)
189   Объявляет — const D3D12_INPUT_ELEMENT_DESC& Elem = VertexElements[Idx];
190   Объявляет — FVertexElement& Out = Init[Idx];
192   Записывает в Out.StreamIndex значение Elem.InputSlot
193   Записывает в Out.Offset значение Elem.AlignedByteOffset
194   Выбор ветви — switch (Elem.Format)
196     Ветка DXGI_FORMAT_R32_FLOAT
196       Записывает в Out.Type значение VET_Float1
196       Выходит из ближайшего цикла или switch — break;
197     Ветка DXGI_FORMAT_R32G32_FLOAT
197       Записывает в Out.Type значение VET_Float2
197       Выходит из ближайшего цикла или switch — break;
198     Ветка DXGI_FORMAT_R32G32B32_FLOAT
198       Записывает в Out.Type значение VET_Float3
198       Выходит из ближайшего цикла или switch — break;
199     Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
199       Записывает в Out.Type значение VET_Float4
199       Выходит из ближайшего цикла или switch — break;
200     Ветка DXGI_FORMAT_R8G8B8A8_SNORM
200       Записывает в Out.Type значение VET_PackedNormal
200       Выходит из ближайшего цикла или switch — break;
201     Ветка DXGI_FORMAT_R8G8B8A8_UINT
201       Записывает в Out.Type значение VET_UByte4
201       Выходит из ближайшего цикла или switch — break;
202     Ветка DXGI_FORMAT_R8G8B8A8_UNORM
202       Записывает в Out.Type значение VET_UByte4N
202       Выходит из ближайшего цикла или switch — break;
203     Ветка DXGI_FORMAT_B8G8R8A8_UNORM
203       Записывает в Out.Type значение VET_Color
203       Выходит из ближайшего цикла или switch — break;
204     Ветка DXGI_FORMAT_R16G16_SINT
204       Записывает в Out.Type значение VET_Short2
204       Выходит из ближайшего цикла или switch — break;
205     Ветка DXGI_FORMAT_R16G16B16A16_SINT
205       Записывает в Out.Type значение VET_Short4
205       Выходит из ближайшего цикла или switch — break;
206     Ветка DXGI_FORMAT_R16G16_SNORM
206       Записывает в Out.Type значение VET_Short2N
206       Выходит из ближайшего цикла или switch — break;
207     Ветка DXGI_FORMAT_R16G16_FLOAT
207       Записывает в Out.Type значение VET_Half2
207       Выходит из ближайшего цикла или switch — break;
208     Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
208       Записывает в Out.Type значение VET_Half4
208       Выходит из ближайшего цикла или switch — break;
209     Ветка DXGI_FORMAT_R16G16B16A16_SNORM
209       Записывает в Out.Type значение VET_Short4N
209       Выходит из ближайшего цикла или switch — break;
210     Ветка DXGI_FORMAT_R16G16_UINT
210       Записывает в Out.Type значение VET_UShort2
210       Выходит из ближайшего цикла или switch — break;
211     Ветка DXGI_FORMAT_R16G16B16A16_UINT
211       Записывает в Out.Type значение VET_UShort4
211       Выходит из ближайшего цикла или switch — break;
212     Ветка DXGI_FORMAT_R16G16_UNORM
212       Записывает в Out.Type значение VET_UShort2N
212       Выходит из ближайшего цикла или switch — break;
213     Ветка DXGI_FORMAT_R16G16B16A16_UNORM
213       Записывает в Out.Type значение VET_UShort4N
213       Выходит из ближайшего цикла или switch — break;
214     Ветка DXGI_FORMAT_R10G10B10A2_UNORM
214       Записывает в Out.Type значение VET_URGB10A2N
214       Выходит из ближайшего цикла или switch — break;
215     Ветка DXGI_FORMAT_R32_UINT
215       Записывает в Out.Type значение VET_UInt
215       Выходит из ближайшего цикла или switch — break;
216     Ветка default
217       Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Unknown D3D vertex element type %u", Elem.Format)
219   Записывает в Out.AttributeIndex значение Elem.SemanticIndex
220   Записывает в Out.Stride значение StreamStrides[Elem.InputSlot]
221   Записывает в Out.bUseInstanceIndex значение Elem.InputSlotClass == D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA
223 Возвращает true
```

<a id="sym-1269688"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 12 · function

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_CONSTANT_BUFFER_VIEW_DESC const & ViewDesc)
```

AST · строки 12–16

```
13 Инициализирует — : Array(0, 1) , Plane(0, 1) , Mip (0, 1)
16 Пустое тело функции.
```

<a id="sym-1269689"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 18 · function

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_RENDER_TARGET_VIEW_DESC const & ViewDesc)
```

AST · строки 18–61

```
20 Объявляет — uint32 FirstPlane = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(ViewDesc.Format, ViewDesc.Format);
21 Объявляет — uint32 NumPlanes = UE::DXGIUtilities::GetPlaneCount(ViewDesc.Format);
22 Записывает в Plane значение { FirstPlane, NumPlanes - FirstPlane }
24 Выбор ветви — switch (ViewDesc.ViewDimension)
26   Ветка default
26     Вызывает checkNoEntry()
26     Завершает вызов без значения
28   Ветка D3D12_RTV_DIMENSION_UNKNOWN
29     Записывает в Mip значение { 0, 0 }
30     Записывает в Plane значение { 0, 0 }
31     Записывает в Array значение { 0, 0 }
32     Выходит из ближайшего цикла или switch — break;
34   Ветка D3D12_RTV_DIMENSION_TEXTURE2D
35     Записывает в Mip значение { ViewDesc.Texture2D.MipSlice , 1 }
36     Записывает в Plane значение { ViewDesc.Texture2D.PlaneSlice, 1 }
37     Записывает в Array значение { 0, 1 }
38     Выходит из ближайшего цикла или switch — break;
40   Ветка D3D12_RTV_DIMENSION_TEXTURE2DARRAY
41     Записывает в Mip значение { ViewDesc.Texture2DArray.MipSlice , 1 }
42     Записывает в Plane значение { ViewDesc.Texture2DArray.PlaneSlice, 1 }
43     Записывает в Array значение { ViewDesc.Texture2DArray.FirstArraySlice, ViewDesc.Texture2DArray.ArraySize }
44     Выходит из ближайшего цикла или switch — break;
46   Ветка D3D12_RTV_DIMENSION_TEXTURE2DMS
47     Записывает в Mip значение { 0, 1 }
48     Записывает в Array значение { 0, 1 }
49     Выходит из ближайшего цикла или switch — break;
51   Ветка D3D12_RTV_DIMENSION_TEXTURE2DMSARRAY
52     Записывает в Mip значение { 0, 1 }
53     Записывает в Array значение { ViewDesc.Texture2DMSArray.FirstArraySlice, ViewDesc.Texture2DMSArray.ArraySize }
54     Выходит из ближайшего цикла или switch — break;
56   Ветка D3D12_RTV_DIMENSION_TEXTURE3D
57     Записывает в Mip значение { ViewDesc.Texture3D.MipSlice, 1 }
58     Записывает в Array значение { 0, 1 }
59     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1269690"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 63 · function

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_SHADER_RESOURCE_VIEW_DESC const & ViewDesc)
```

AST · строки 63–128

```
65 Объявляет — uint32 FirstPlane = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(ViewDesc.Format, ViewDesc.Format);
66 Объявляет — uint32 NumPlanes = UE::DXGIUtilities::GetPlaneCount(ViewDesc.Format);
67 Записывает в Plane значение { FirstPlane, NumPlanes - FirstPlane }
69 Выбор ветви — switch (ViewDesc.ViewDimension)
71   Ветка default
71     Вызывает checkNoEntry()
71     Завершает вызов без значения
73   Ветка D3D12_SRV_DIMENSION_UNKNOWN
74     Записывает в Mip значение { 0, 0 }
75     Записывает в Plane значение { 0, 0 }
76     Записывает в Array значение { 0, 0 }
77     Выходит из ближайшего цикла или switch — break;
79   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
80     Ветка D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE
81       Записывает в Mip значение { 0, 1 }
82       Записывает в Array значение { 0, 1 }
83       Выходит из ближайшего цикла или switch — break;
86   Ветка D3D12_SRV_DIMENSION_BUFFER
87     Записывает в Mip значение { 0, 1 }
88     Записывает в Array значение { 0, 1 }
89     Выходит из ближайшего цикла или switch — break;
91   Ветка D3D12_SRV_DIMENSION_TEXTURE2D
92     Записывает в Mip значение { ViewDesc.Texture2D.MostDetailedMip, ViewDesc.Texture2D.MipLevels }
93     Записывает в Plane значение { ViewDesc.Texture2D.PlaneSlice, 1 }
94     Записывает в Array значение { 0, 1 }
95     Выходит из ближайшего цикла или switch — break;
97   Ветка D3D12_SRV_DIMENSION_TEXTURE2DARRAY
98     Записывает в Mip значение { ViewDesc.Texture2DArray.MostDetailedMip, ViewDesc.Texture2DArray.MipLevels }
99     Записывает в Plane значение { ViewDesc.Texture2DArray.PlaneSlice, 1 }
100     Записывает в Array значение { ViewDesc.Texture2DArray.FirstArraySlice, ViewDesc.Texture2DArray.ArraySize }
101     Выходит из ближайшего цикла или switch — break;
103   Ветка D3D12_SRV_DIMENSION_TEXTURE2DMS
104     Записывает в Mip значение { 0, 1 }
105     Записывает в Array значение { 0, 1 }
106     Выходит из ближайшего цикла или switch — break;
108   Ветка D3D12_SRV_DIMENSION_TEXTURE2DMSARRAY
109     Записывает в Mip значение { 0, 1 }
110     Записывает в Array значение { ViewDesc.Texture2DMSArray.FirstArraySlice, ViewDesc.Texture2DMSArray.ArraySize }
111     Выходит из ближайшего цикла или switch — break;
113   Ветка D3D12_SRV_DIMENSION_TEXTURE3D
114     Записывает в Mip значение { ViewDesc.Texture3D.MostDetailedMip, ViewDesc.Texture3D.MipLevels }
115     Записывает в Array значение { 0, 1 }
116     Выходит из ближайшего цикла или switch — break;
118   Ветка D3D12_SRV_DIMENSION_TEXTURECUBE
119     Записывает в Mip значение { ViewDesc.TextureCube.MostDetailedMip, ViewDesc.TextureCube.MipLevels }
120     Записывает в Array значение { 0, 6 }
121     Выходит из ближайшего цикла или switch — break;
123   Ветка D3D12_SRV_DIMENSION_TEXTURECUBEARRAY
124     Записывает в Mip значение { ViewDesc.TextureCubeArray.MostDetailedMip, ViewDesc.TextureCubeArray.MipLevels }
125     Записывает в Array значение { ViewDesc.TextureCubeArray.First2DArrayFace, ViewDesc.TextureCubeArray.NumCubes * 6 }
126     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1269691"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 130 · function

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_DEPTH_STENCIL_VIEW_DESC const & ViewDesc)
```

AST · строки 130–166

```
132 Объявляет — uint32 FirstPlane = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(ViewDesc.Format, ViewDesc.Format);
133 Объявляет — uint32 NumPlanes = UE::DXGIUtilities::GetPlaneCount(ViewDesc.Format);
134 Записывает в Plane значение { FirstPlane, NumPlanes - FirstPlane }
136 Выбор ветви — switch (ViewDesc.ViewDimension)
138   Ветка default
138     Вызывает checkNoEntry()
138     Завершает вызов без значения
140   Ветка D3D12_DSV_DIMENSION_UNKNOWN
141     Записывает в Mip значение { 0, 0 }
142     Записывает в Plane значение { 0, 0 }
143     Записывает в Array значение { 0, 0 }
144     Выходит из ближайшего цикла или switch — break;
146   Ветка D3D12_DSV_DIMENSION_TEXTURE2D
147     Записывает в Mip значение { ViewDesc.Texture2D.MipSlice, 1 }
148     Записывает в Array значение { 0, 1 }
149     Выходит из ближайшего цикла или switch — break;
151   Ветка D3D12_DSV_DIMENSION_TEXTURE2DARRAY
152     Записывает в Mip значение { ViewDesc.Texture2DArray.MipSlice, 1 }
153     Записывает в Array значение { ViewDesc.Texture2DArray.FirstArraySlice, ViewDesc.Texture2DArray.ArraySize }
154     Выходит из ближайшего цикла или switch — break;
156   Ветка D3D12_DSV_DIMENSION_TEXTURE2DMS
157     Записывает в Mip значение { 0, 1 }
158     Записывает в Array значение { 0, 1 }
159     Выходит из ближайшего цикла или switch — break;
161   Ветка D3D12_DSV_DIMENSION_TEXTURE2DMSARRAY
162     Записывает в Mip значение { 0, 1 }
163     Записывает в Array значение { ViewDesc.Texture2DMSArray.FirstArraySlice, ViewDesc.Texture2DMSArray.ArraySize }
164     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1269692"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 168 · function

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_UNORDERED_ACCESS_VIEW_DESC const & ViewDesc)
```

AST · строки 168–206

```
170 Объявляет — uint32 FirstPlane = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(ViewDesc.Format, ViewDesc.Format);
171 Объявляет — uint32 NumPlanes = UE::DXGIUtilities::GetPlaneCount(ViewDesc.Format);
172 Записывает в Plane значение { FirstPlane, NumPlanes - FirstPlane }
174 Выбор ветви — switch (ViewDesc.ViewDimension)
176   Ветка default
176     Вызывает checkNoEntry()
176     Завершает вызов без значения
178   Ветка D3D12_UAV_DIMENSION_UNKNOWN
179     Записывает в Mip значение { 0, 0 }
180     Записывает в Plane значение { 0, 0 }
181     Записывает в Array значение { 0, 0 }
182     Выходит из ближайшего цикла или switch — break;
184   Ветка D3D12_UAV_DIMENSION_BUFFER
185     Записывает в Mip значение { 0, 1 }
186     Записывает в Array значение { 0, 1 }
187     Выходит из ближайшего цикла или switch — break;
189   Ветка D3D12_UAV_DIMENSION_TEXTURE2D
190     Записывает в Mip значение { ViewDesc.Texture2D.MipSlice , 1 }
191     Записывает в Plane значение { ViewDesc.Texture2D.PlaneSlice, 1 }
192     Записывает в Array значение { 0, 1 }
193     Выходит из ближайшего цикла или switch — break;
195   Ветка D3D12_UAV_DIMENSION_TEXTURE2DARRAY
196     Записывает в Mip значение { ViewDesc.Texture2DArray.MipSlice , 1 }
197     Записывает в Plane значение { ViewDesc.Texture2DArray.PlaneSlice, 1 }
198     Записывает в Array значение { ViewDesc.Texture2DArray.FirstArraySlice, ViewDesc.Texture2DArray.ArraySize }
199     Выходит из ближайшего цикла или switch — break;
201   Ветка D3D12_UAV_DIMENSION_TEXTURE3D
202     Записывает в Mip значение { ViewDesc.Texture3D.MipSlice, 1 }
203     Записывает в Array значение { 0, 1 }
204     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1269693"></a>

## ViewTypeSupportsBindless

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 217 · function

```
bool ViewTypeSupportsBindless(ED3D12ViewType InViewType)
```

AST · строки 217–220

```
219 Возвращает (InViewType == ED3D12ViewType::ShaderResource || InViewType == ED3D12ViewType::UnorderedAccess)
```

<a id="sym-1269694"></a>

## FD3D12View::FD3D12View

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 223 · function

```
FD3D12View::FD3D12View(FD3D12Device * InDevice,ERHIDescriptorType InDescriptorType,ERHIDescriptorHeapType InHeapType,FD3D12View * FirstLinkedObject)
```

AST · строки 223–238

```
224 Инициализирует — : FD3D12DeviceChild(InDevice) , OfflineCpuHandle(InDevice->GetOfflineDescriptorManager(InHeapType).AllocateHeapSlot()) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , bFirstLinkedObject(FirstLinkedObject == nullptr) // If FirstLinkedObject is nullptr, this newly constructed object itself must be the first #endif , HeapType(InHeapType)
231 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
232   Если (InDescriptorType != ERHIDescriptorType::Invalid)
235     Записывает в BindlessHandle значение FirstLinkedObject ? FirstLinkedObject->BindlessHandle : InDevice->GetBindlessDescriptorAllocator().AllocateDescriptor(InDescriptorType)
```

<a id="sym-1269695"></a>

## FD3D12View::~FD3D12View

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 240 · function

```
FD3D12View::~FD3D12View()
```

AST · строки 240–262

```
243 Если (ResourceInfo.BaseResource)
245   Вызывает ResourceInfo.BaseResource->RemoveRenameListener(this)
248 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
249   Если (BindlessHandle.IsValid())
252     Если (bFirstLinkedObject)
254       Вызывает GetParentDevice()->GetBindlessDescriptorManager().DeferredFreeFromDestructor(BindlessHandle)
256     Записывает в BindlessHandle значение {}
261 Вызывает GetParentDevice()->GetOfflineDescriptorManager(HeapType).FreeHeapSlot(OfflineCpuHandle)
```

<a id="sym-1269696"></a>

## FD3D12View::InitializeBindlessSlot

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 264 · function

```
void FD3D12View::InitializeBindlessSlot()
```

AST · строки 264–272

```
266 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
267   Если (BindlessHandle.IsValid())
269     Вызывает GetParentDevice()->GetBindlessDescriptorManager().InitializeDescriptor(BindlessHandle, this)
```

<a id="sym-1269697"></a>

## FD3D12View::UpdateBindlessSlot

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 274 · function

```
void FD3D12View::UpdateBindlessSlot(FD3D12ContextArray const & Contexts)
```

AST · строки 274–282

```
276 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
277   Если (BindlessHandle.IsValid())
279     Вызывает GetParentDevice()->GetBindlessDescriptorManager().UpdateDescriptor(Contexts, BindlessHandle, this)
```

<a id="sym-1269698"></a>

## FD3D12View::UpdateResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 284 · function

```
void FD3D12View::UpdateResourceInfo(FResourceInfo const & InResource,FNullDescPtr NullDescriptor)
```

AST · строки 284–318

```
286 Если (ResourceInfo.BaseResource != InResource.BaseResource)
288   Если (ResourceInfo.BaseResource)
289     Вызывает ResourceInfo.BaseResource->RemoveRenameListener(this)
291   Если (InResource.BaseResource)
292     Вызывает InResource.BaseResource->AddRenameListener(this)
295 Записывает в ResourceInfo значение InResource
297 Если (ResourceInfo.Resource)
299   Записывает в ViewSubset.Layout значение ResourceInfo.Resource->GetDesc()
300   Вызывает UpdateDescriptor()
302 Иначе
304   Записывает в ViewSubset.Layout значение {}
307   Объявляет — FD3D12Device* Device = GetParentDevice();
309   Вызывает Device->GetDevice()->CopyDescriptorsSimple( 1, OfflineCpuHandle, Device->GetDefaultViews().*NullDescriptor, Translate(HeapType) )
316   Вызывает OfflineCpuHandle.IncrementVersion()
```

<a id="sym-1269699"></a>

## FD3D12View::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 320 · function

```
void FD3D12View::CreateView(FResourceInfo const & InResource,FNullDescPtr NullDescriptor)
```

AST · строки 320–324

```
322 Вызывает UpdateResourceInfo(InResource, NullDescriptor)
323 Вызывает InitializeBindlessSlot()
```

<a id="sym-1269700"></a>

## FD3D12View::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 326 · function

```
void FD3D12View::UpdateView(FD3D12ContextArray const & Contexts,const FResourceInfo & InResource,FNullDescPtr NullDescriptor)
```

AST · строки 326–330

```
328 Вызывает UpdateResourceInfo(InResource, NullDescriptor)
329 Вызывает UpdateBindlessSlot(Contexts)
```

<a id="sym-1269701"></a>

## FD3D12ConstantBufferView::FD3D12ConstantBufferView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 340 · function

```
FD3D12ConstantBufferView::FD3D12ConstantBufferView(FD3D12Device * InDevice,FD3D12ConstantBufferView * FirstLinkedObject,ERHIDescriptorType InDescriptorType)
```

AST · строки 340–343

```
341 Инициализирует — : TD3D12View(InDevice, InDescriptorType, ERHIDescriptorHeapType::Standard, FirstLinkedObject)
342 Пустое тело функции.
```

<a id="sym-1269702"></a>

## FD3D12ConstantBufferView::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 345 · function

```
void FD3D12ConstantBufferView::CreateView(FResourceInfo const & InResource,uint32 InOffset,uint32 InAlignedSize)
```

AST · строки 345–354

```
347 Записывает в Offset значение InOffset
349 Объявляет — D3D12_CONSTANT_BUFFER_VIEW_DESC CBVDesc = {};
350 Записывает в CBVDesc.BufferLocation значение InResource.ResourceLocation->GetGPUVirtualAddress() + Offset
351 Записывает в CBVDesc.SizeInBytes значение InAlignedSize
353 Вызывает TD3D12View::CreateView(InResource, CBVDesc)
```

<a id="sym-1269703"></a>

## FD3D12ConstantBufferView::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 356 · function

```
void FD3D12ConstantBufferView::UpdateView(const FD3D12ContextArray & Contexts,const FResourceInfo & InResource,uint32 InOffset,uint32 InAlignedSize)
```

AST · строки 356–365

```
358 Записывает в Offset значение InOffset
360 Объявляет — D3D12_CONSTANT_BUFFER_VIEW_DESC CBVDesc = {};
361 Записывает в CBVDesc.BufferLocation значение InResource.ResourceLocation->GetGPUVirtualAddress() + Offset
362 Записывает в CBVDesc.SizeInBytes значение InAlignedSize
364 Вызывает TD3D12View::UpdateView(Contexts, InResource, CBVDesc)
```

<a id="sym-1269704"></a>

## FD3D12ConstantBufferView::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 367 · function

```
void FD3D12ConstantBufferView::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 367–371

```
369 Записывает в D3DViewDesc.BufferLocation значение InNewResourceLocation->GetGPUVirtualAddress() + Offset
370 Вызывает TD3D12View::ResourceRenamed(Contexts, InRenamedResource, InNewResourceLocation)
```

<a id="sym-1269705"></a>

## FD3D12ConstantBufferView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 373 · function

```
void FD3D12ConstantBufferView::UpdateDescriptor()
```

AST · строки 373–378

```
375 Вызывает GetParentDevice()->GetDevice()->CreateConstantBufferView(&D3DViewDesc, OfflineCpuHandle)
377 Вызывает OfflineCpuHandle.IncrementVersion()
```

<a id="sym-1269706"></a>

## FD3D12RenderTargetView::FD3D12RenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 388 · function

```
FD3D12RenderTargetView::FD3D12RenderTargetView(FD3D12Device * InDevice,FD3D12RenderTargetView * FirstLinkedObject)
```

AST · строки 388–391

```
389 Инициализирует — : TD3D12View(InDevice, ERHIDescriptorType::Invalid, ERHIDescriptorHeapType::RenderTarget, FirstLinkedObject)
390 Пустое тело функции.
```

<a id="sym-1269707"></a>

## FD3D12RenderTargetView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 393 · function

```
void FD3D12RenderTargetView::UpdateDescriptor()
```

AST · строки 393–402

```
395 Вызывает GetParentDevice()->GetDevice()->CreateRenderTargetView( ResourceInfo.Resource->GetResource(), &D3DViewDesc, OfflineCpuHandle )
401 Вызывает OfflineCpuHandle.IncrementVersion()
```

<a id="sym-1269708"></a>

## FD3D12DepthStencilView::FD3D12DepthStencilView

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 412 · function

```
FD3D12DepthStencilView::FD3D12DepthStencilView(FD3D12Device * InDevice,FD3D12DepthStencilView * FirstLinkedObject)
```

AST · строки 412–415

```
413 Инициализирует — : TD3D12View(InDevice, ERHIDescriptorType::Invalid, ERHIDescriptorHeapType::DepthStencil, FirstLinkedObject)
414 Пустое тело функции.
```

<a id="sym-1269709"></a>

## FD3D12DepthStencilView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.cpp, строка 417 · function

```
void FD3D12DepthStencilView::UpdateDescriptor()
```

AST · строки 417–426

```
419 Вызывает GetParentDevice()->GetDevice()->CreateDepthStencilView( ResourceInfo.Resource->GetResource(), &D3DViewDesc, OfflineCpuHandle )
425 Вызывает OfflineCpuHandle.IncrementVersion()
```

<a id="sym-1269710"></a>

## RHIDescriptorTypeFromD3D12ViewDesc

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 17 · function

```
ERHIDescriptorType RHIDescriptorTypeFromD3D12ViewDesc(const D3D12_SHADER_RESOURCE_VIEW_DESC & ViewDesc)
```

AST · строки 17–37

```
19 Если (ViewDesc.ViewDimension == D3D12_SRV_DIMENSION_UNKNOWN)
21   Возвращает ERHIDescriptorType::Invalid
24 Если (ViewDesc.ViewDimension == D3D12_SRV_DIMENSION_BUFFER)
26   Возвращает ERHIDescriptorType::BufferSRV
29 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
30   Если (ViewDesc.ViewDimension == D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE)
32     Возвращает ERHIDescriptorType::AccelerationStructure
36 Возвращает ERHIDescriptorType::TextureSRV
```

<a id="sym-1269711"></a>

## RHIDescriptorTypeFromD3D12ViewDesc

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 39 · function

```
ERHIDescriptorType RHIDescriptorTypeFromD3D12ViewDesc(const D3D12_UNORDERED_ACCESS_VIEW_DESC & ViewDesc)
```

AST · строки 39–52

```
41 Если (ViewDesc.ViewDimension == D3D12_UAV_DIMENSION_UNKNOWN)
43   Возвращает ERHIDescriptorType::Invalid
46 Если (ViewDesc.ViewDimension == D3D12_UAV_DIMENSION_BUFFER)
48   Возвращает ERHIDescriptorType::BufferUAV
51 Возвращает ERHIDescriptorType::TextureUAV
```

<a id="sym-1269712"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 68 · prototype

```
FD3D12ViewRange::FD3D12ViewRange()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269713"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 69 · prototype

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_CONSTANT_BUFFER_VIEW_DESC const & ViewDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269688)

<a id="sym-1269714"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 70 · prototype

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_SHADER_RESOURCE_VIEW_DESC const & ViewDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269690)

<a id="sym-1269715"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 71 · prototype

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_UNORDERED_ACCESS_VIEW_DESC const & ViewDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269692)

<a id="sym-1269716"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 72 · prototype

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_RENDER_TARGET_VIEW_DESC const & ViewDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269689)

<a id="sym-1269717"></a>

## FD3D12ViewRange::FD3D12ViewRange

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 73 · prototype

```
FD3D12ViewRange::FD3D12ViewRange(D3D12_DEPTH_STENCIL_VIEW_DESC const & ViewDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269691)

<a id="sym-1269718"></a>

## FD3D12ViewRange::DoesNotOverlap

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 76 · function

```
bool FD3D12ViewRange::DoesNotOverlap(FD3D12ViewRange const & Other) const
```

AST · строки 76–81

```
78 Возвращает Mip .ExclusiveLast() <= Other.Mip .First || Other.Mip .ExclusiveLast() <= Mip .First || Array.ExclusiveLast() <= Other.Array.First || Other.Array.ExclusiveLast() <= Array.First || Plane.ExclusiveLast() <= Other.Plane.First || Other.Plane.ExclusiveLast() <= Plane.First
```

<a id="sym-1269719"></a>

## FD3D12ViewRange::MostDetailedMip

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 84 · function

```
uint8 FD3D12ViewRange::MostDetailedMip() const
```

AST · строки 84–87

```
86 Возвращает Mip.First
```

<a id="sym-1269720"></a>

## FD3D12ResourceLayout::FD3D12ResourceLayout

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 97 · prototype

```
FD3D12ResourceLayout::FD3D12ResourceLayout()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269721"></a>

## FD3D12ResourceLayout::FD3D12ResourceLayout

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 98 · function

```
FD3D12ResourceLayout::FD3D12ResourceLayout(FD3D12ResourceDesc const & ResourceDesc)
```

AST · строки 98–102

```
99 Инициализирует — : NumArraySlices(ResourceDesc.DepthOrArraySize) , NumPlanes (UE::DXGIUtilities::GetPlaneCount(ResourceDesc.Format)) , NumMips (ResourceDesc.MipLevels)
102 Пустое тело функции.
```

<a id="sym-1269722"></a>

## FD3D12ViewSubset::FD3D12ViewSubset

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 111 · prototype

```
FD3D12ViewSubset::FD3D12ViewSubset()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269723"></a>

## FD3D12ViewSubset::FD3D12ViewSubset

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 112 · function

```
FD3D12ViewSubset::FD3D12ViewSubset(FD3D12ResourceLayout const & Layout,FD3D12ViewRange const & Range)
```

AST · строки 112–115

```
113 Инициализирует — : Layout(Layout) , Range (Range)
115 Пустое тело функции.
```

<a id="sym-1269724"></a>

## FD3D12ViewSubset::IsWholeResource

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 117 · function

```
bool FD3D12ViewSubset::IsWholeResource() const
```

AST · строки 117–123

```
119 Возвращает Range.Mip .First == 0 && Range.Mip .Num == Layout.NumMips && Range.Array.First == 0 && Range.Array.Num == Layout.NumArraySlices && Range.Plane.First == 0 && Range.Plane.Num == Layout.NumPlanes
```

<a id="sym-1269725"></a>

## FD3D12ViewSubset::HasPlane

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 125 · function

```
bool FD3D12ViewSubset::HasPlane(uint32 PlaneIndex) const
```

Возвращает результат Range.Plane.IsInRange с аргументами PlaneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Range.Plane.IsInRange(PlaneIndex)
```

<a id="sym-1269726"></a>

## FD3D12ViewSubset::SelectPlane

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 130 · function

```
FD3D12ViewSubset FD3D12ViewSubset::SelectPlane(uint32 PlaneIndex) const
```

AST · строки 130–138

```
132 Вызывает check(PlaneIndex >= Range.Plane.First && PlaneIndex < Range.Plane.ExclusiveLast())
134 Объявляет — FD3D12ViewSubset Copy { *this };
135 Записывает в Copy.Range.Plane значение { PlaneIndex, 1 }
137 Возвращает Copy
```

<a id="sym-1269727"></a>

## FD3D12ViewSubset::FIterator::FIterator

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 151 · function

```
FD3D12ViewSubset::FIterator::FIterator(FD3D12ViewSubset const & ViewSubset,uint8 MipSlice,uint16 ArraySlice,uint8 PlaneSlice)
```

AST · строки 151–164

```
152 Инициализирует — : MipMax (ViewSubset.Range.Mip.Num) , ArrayMax (ViewSubset.Range.Array.Num) , ArrayStride(ViewSubset.Layout.NumMips) , PlaneStride(ViewSubset.Layout.NumMips * (ViewSubset.Layout.NumArraySlices - ViewSubset.Range.Array.Num))
157 Записывает в MipRangeStart значение D3D12CalcSubresource( MipSlice, ArraySlice, PlaneSlice, ViewSubset.Layout.NumMips, ViewSubset.Layout.NumArraySlices )
```

<a id="sym-1269728"></a>

## FD3D12ViewSubset::FIterator::operator ++

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 166 · function

```
FIterator & FD3D12ViewSubset::FIterator::operator ++()
```

Границы Ctags · строки 166–183

```
168 Если (++MipOffset == MipMax)
171   Записывает в MipOffset значение 0
172   Обновляет MipRangeStart операцией += с ArrayStride
174   Если (++ArrayOffset == ArrayMax)
177     Записывает в ArrayOffset значение 0
178     Обновляет MipRangeStart операцией += с PlaneStride
182 Возвращает *this
```

<a id="sym-1269729"></a>

## FD3D12ViewSubset::FIterator::operator *

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 185 · function

```
uint32 FD3D12ViewSubset::FIterator::operator *() const
```

AST · строки 185–185

```
185 Возвращает MipRangeStart + MipOffset
```

<a id="sym-1269730"></a>

## FD3D12ViewSubset::FIterator::operator ==

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 187 · function

```
bool FD3D12ViewSubset::FIterator::operator ==(FIterator const & RHS) const
```

AST · строки 187–187

```
187 Возвращает *(*this) == *RHS
```

<a id="sym-1269731"></a>

## FD3D12ViewSubset::FIterator::operator !=

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 188 · function

```
bool FD3D12ViewSubset::FIterator::operator !=(FIterator const & RHS) const
```

AST · строки 188–188

```
188 Возвращает !(*this == RHS)
```

<a id="sym-1269732"></a>

## FD3D12ViewSubset::begin

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 203 · function

```
FIterator FD3D12ViewSubset::begin() const
```

Возвращает результат FIterator с аргументами *this, Range.Mip.First, Range.Array.First, Range.Plane.First . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает FIterator(*this, Range.Mip.First, Range.Array.First, Range.Plane.First )
```

<a id="sym-1269733"></a>

## FD3D12ViewSubset::end

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 204 · function

```
FIterator FD3D12ViewSubset::end() const
```

AST · строки 204–204

```
204 Возвращает FIterator(*this, Range.Mip.First, Range.Array.First, Range.Plane.ExclusiveLast())
```

<a id="sym-1269734"></a>

## FD3D12View::FResourceInfo::FResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 238 · prototype

```
FD3D12View::FResourceInfo::FResourceInfo()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269735"></a>

## FD3D12View::FResourceInfo::FResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 241 · function

```
FD3D12View::FResourceInfo::FResourceInfo(FD3D12BaseShaderResource * InBaseResource)
```

AST · строки 241–245

```
242 Инициализирует — : BaseResource (InBaseResource) , ResourceLocation(InBaseResource ? &InBaseResource->ResourceLocation : nullptr) , Resource (InBaseResource ? InBaseResource->GetResource() : nullptr)
245 Пустое тело функции.
```

<a id="sym-1269736"></a>

## FD3D12View::FResourceInfo::FResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 248 · function

```
FD3D12View::FResourceInfo::FResourceInfo(FD3D12ResourceLocation * InResourceLocation)
```

AST · строки 248–252

```
249 Инициализирует — : BaseResource (nullptr) , ResourceLocation(InResourceLocation) , Resource (InResourceLocation ? InResourceLocation->GetResource() : nullptr)
252 Пустое тело функции.
```

<a id="sym-1269737"></a>

## FD3D12View::GetResource

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 255 · function

```
FD3D12Resource * FD3D12View::GetResource() const
```

AST · строки 255–255

```
255 Вызывает check(IsInitialized())
255 Возвращает ResourceInfo.Resource
```

<a id="sym-1269738"></a>

## FD3D12View::GetShaderResource

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 256 · function

```
FD3D12BaseShaderResource * FD3D12View::GetShaderResource() const
```

AST · строки 256–256

```
256 Вызывает check(IsInitialized())
256 Возвращает ResourceInfo.BaseResource
```

<a id="sym-1269739"></a>

## FD3D12View::GetResourceLocation

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 257 · function

```
FD3D12ResourceLocation * FD3D12View::GetResourceLocation() const
```

AST · строки 257–257

```
257 Вызывает check(IsInitialized())
257 Возвращает ResourceInfo.ResourceLocation
```

<a id="sym-1269740"></a>

## FD3D12View::GetResidencyHandles

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 258 · function

```
TConstArrayView<FD3D12ResidencyHandle * > FD3D12View::GetResidencyHandles() const
```

AST · строки 258–258

```
258 Вызывает check(IsInitialized())
258 Возвращает ResourceInfo.Resource ? ResourceInfo.Resource->GetResidencyHandles() : TConstArrayView<FD3D12ResidencyHandle*>()
```

<a id="sym-1269741"></a>

## FD3D12View::GetViewSubset

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 259 · function

```
FD3D12ViewSubset const & FD3D12View::GetViewSubset() const
```

Границы Ctags · строки 259–259

```
259 Вызывает check(IsInitialized())
259 Возвращает ViewSubset
```

<a id="sym-1269742"></a>

## FD3D12View::GetOfflineCpuHandle

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 260 · function

```
FD3D12OfflineDescriptor FD3D12View::GetOfflineCpuHandle() const
```

AST · строки 260–260

```
260 Вызывает check(IsInitialized())
260 Возвращает OfflineCpuHandle
```

<a id="sym-1269743"></a>

## FD3D12View::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 263 · function

```
FRHIDescriptorHandle FD3D12View::GetBindlessHandle() const
```

AST · строки 263–263

```
263 Возвращает BindlessHandle
```

<a id="sym-1269744"></a>

## FD3D12View::IsBindless

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 264 · function

```
bool FD3D12View::IsBindless() const
```

Возвращает результат BindlessHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает BindlessHandle.IsValid()
```

<a id="sym-1269745"></a>

## FD3D12View::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 266 · function

```
FRHIDescriptorHandle FD3D12View::GetBindlessHandle() const
```

Возвращает результат FRHIDescriptorHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1269746"></a>

## FD3D12View::IsBindless

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 267 · function

```
bool FD3D12View::IsBindless() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–267

```
267 Возвращает false
```

<a id="sym-1269747"></a>

## FD3D12View::FD3D12View

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 271 · prototype

```
FD3D12View::FD3D12View()
```

Явное объявление · строки 271–271

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1269748"></a>

## FD3D12View::FD3D12View

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 272 · prototype

```
FD3D12View::FD3D12View(FD3D12Device * InDevice,ERHIDescriptorType InDescriptorType,ERHIDescriptorHeapType InHeapType,FD3D12View * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269694)

<a id="sym-1269749"></a>

## FD3D12View::~FD3D12View

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 273 · prototype

```
FD3D12View::~FD3D12View()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269695)

<a id="sym-1269750"></a>

## FD3D12View::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 275 · prototype

```
void FD3D12View::UpdateDescriptor()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269751"></a>

## FD3D12View::UpdateResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 277 · prototype

```
void FD3D12View::UpdateResourceInfo(FResourceInfo const & InResource,FNullDescPtr NullDescriptor)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269698)

<a id="sym-1269752"></a>

## FD3D12View::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 278 · prototype

```
void FD3D12View::CreateView(FResourceInfo const & InResource,FNullDescPtr NullDescriptor)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269699)

<a id="sym-1269753"></a>

## FD3D12View::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 279 · prototype

```
void FD3D12View::UpdateView(FD3D12ContextArray const & Contexts,const FResourceInfo & InResource,FNullDescPtr NullDescriptor)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269700)

<a id="sym-1269754"></a>

## FD3D12View::IsInitialized

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 281 · function

```
bool FD3D12View::IsInitialized() const
```

Результат определяет оператор != для левого операнда ResourceInfo.ResourceLocation и правого операнда nullptr.

AST · строки 281–281

```
281 Возвращает ResourceInfo.ResourceLocation != nullptr
```

<a id="sym-1269755"></a>

## FD3D12View::InitializeBindlessSlot

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 283 · prototype

```
void FD3D12View::InitializeBindlessSlot()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269696)

<a id="sym-1269756"></a>

## FD3D12View::UpdateBindlessSlot

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 284 · prototype

```
void FD3D12View::UpdateBindlessSlot(FD3D12ContextArray const & Contexts)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269697)

<a id="sym-1269757"></a>

## TD3D12View::TD3D12View

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 306 · function

```
TD3D12View::TD3D12View(FD3D12Device * InDevice,ERHIDescriptorType InDescriptorType,ERHIDescriptorHeapType InHeapType,TD3D12View * FirstLinkedObject)
```

AST · строки 306–308

```
307 Инициализирует — : FD3D12View(InDevice, InDescriptorType, InHeapType, FirstLinkedObject)
308 Пустое тело функции.
```

<a id="sym-1269758"></a>

## TD3D12View::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 310 · function

```
void TD3D12View::CreateView(FResourceInfo const & InResource,TDesc const & InD3DViewDesc)
```

AST · строки 310–315

```
312 Записывает в D3DViewDesc значение InD3DViewDesc
313 Записывает в ViewSubset.Range значение InD3DViewDesc
314 Вызывает FD3D12View::CreateView(InResource, TParent::Null)
```

<a id="sym-1269759"></a>

## TD3D12View::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 317 · function

```
void TD3D12View::UpdateView(FD3D12ContextArray const & Contexts,FResourceInfo const & InResource,TDesc const & InD3DViewDesc)
```

AST · строки 317–322

```
319 Записывает в D3DViewDesc значение InD3DViewDesc
320 Записывает в ViewSubset.Range значение InD3DViewDesc
321 Вызывает FD3D12View::UpdateView(Contexts, InResource, TParent::Null)
```

<a id="sym-1269760"></a>

## TD3D12View::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 324 · function

```
void TD3D12View::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 324–330

```
327 Вызывает check(ResourceInfo.BaseResource == InRenamedResource && ResourceInfo.ResourceLocation == InNewResourceLocation)
329 Вызывает UpdateView(Contexts, InRenamedResource, D3DViewDesc)
```

<a id="sym-1269761"></a>

## TD3D12View::GetD3DDesc

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 333 · function

```
TDesc const & TD3D12View::GetD3DDesc() const
```

Границы Ctags · строки 333–333

```
333 Возвращает D3DViewDesc
```

<a id="sym-1269762"></a>

## FD3D12ConstantBufferView::FD3D12ConstantBufferView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 341 · prototype

```
FD3D12ConstantBufferView::FD3D12ConstantBufferView(FD3D12Device * InParent,FD3D12ConstantBufferView * FirstLinkedObject,ERHIDescriptorType InDescriptorType=ERHIDescriptorType::Invalid)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269701)

<a id="sym-1269763"></a>

## FD3D12ConstantBufferView::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 342 · prototype

```
void FD3D12ConstantBufferView::CreateView(const FResourceInfo & InResource,uint32 InOffset,uint32 InAlignedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269764"></a>

## FD3D12ConstantBufferView::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 343 · prototype

```
void FD3D12ConstantBufferView::UpdateView(const FD3D12ContextArray & Contexts,const FResourceInfo & InResource,uint32 InOffset,uint32 InAlignedSize)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269703)

<a id="sym-1269765"></a>

## FD3D12ConstantBufferView::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 346 · prototype

```
void FD3D12ConstantBufferView::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269704)

<a id="sym-1269766"></a>

## FD3D12ConstantBufferView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 347 · prototype

```
void FD3D12ConstantBufferView::UpdateDescriptor()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269705)

<a id="sym-1269767"></a>

## FD3D12ShaderResourceView::FD3D12ShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 364 · prototype

```
EFlags FD3D12ShaderResourceView::FD3D12ShaderResourceView(FD3D12Device * InDevice,FD3D12ShaderResourceView * FirstLinkedObject,ERHIDescriptorType InDescriptorType,FD3D12RayTracingScene * InRayTracingScene=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269768"></a>

## FD3D12ShaderResourceView::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 365 · prototype

```
void FD3D12ShaderResourceView::CreateView(FResourceInfo const & InResource,D3D12_SHADER_RESOURCE_VIEW_DESC const & InD3DViewDesc,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268887)

<a id="sym-1269769"></a>

## FD3D12ShaderResourceView::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 366 · prototype

```
void FD3D12ShaderResourceView::UpdateView(FD3D12ContextArray const & Contexts,const FResourceInfo & InResource,const D3D12_SHADER_RESOURCE_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268888)

<a id="sym-1269770"></a>

## FD3D12ShaderResourceView::GetSkipFastClearFinalize

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 368 · function

```
bool FD3D12ShaderResourceView::GetSkipFastClearFinalize() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EFlags::SkipFastClearFinalize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает EnumHasAnyFlags(Flags, EFlags::SkipFastClearFinalize)
```

<a id="sym-1269771"></a>

## FD3D12ShaderResourceView::UpdateMinLODClamp

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 369 · prototype

```
void FD3D12ShaderResourceView::UpdateMinLODClamp(FD3D12ContextArray const & Contexts,float MinLODClamp)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268890)

<a id="sym-1269772"></a>

## FD3D12ShaderResourceView::GetRayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 371 · function

```
FD3D12RayTracingScene * FD3D12ShaderResourceView::GetRayTracingScene() const
```

AST · строки 371–371

```
371 Возвращает RayTracingScene
```

<a id="sym-1269773"></a>

## FD3D12ShaderResourceView::UpdateResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 374 · prototype

```
void FD3D12ShaderResourceView::UpdateResourceInfo(const FResourceInfo & InResource,const D3D12_SHADER_RESOURCE_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268886)

<a id="sym-1269774"></a>

## FD3D12ShaderResourceView::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 375 · prototype

```
void FD3D12ShaderResourceView::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268889)

<a id="sym-1269775"></a>

## FD3D12ShaderResourceView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 376 · prototype

```
void FD3D12ShaderResourceView::UpdateDescriptor()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268891)

<a id="sym-1269776"></a>

## FD3D12UnorderedAccessView::FD3D12UnorderedAccessView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 401 · prototype

```
EFlags FD3D12UnorderedAccessView::FD3D12UnorderedAccessView(FD3D12Device * InDevice,FD3D12UnorderedAccessView * FirstLinkedObject,ERHIDescriptorType InDescriptorType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269777"></a>

## FD3D12UnorderedAccessView::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 402 · prototype

```
void FD3D12UnorderedAccessView::CreateView(FResourceInfo const & InResource,D3D12_UNORDERED_ACCESS_VIEW_DESC const & InD3DViewDesc,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269424)

<a id="sym-1269778"></a>

## FD3D12UnorderedAccessView::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 403 · prototype

```
void FD3D12UnorderedAccessView::UpdateView(FD3D12ContextArray const & Contexts,const FResourceInfo & InResource,const D3D12_UNORDERED_ACCESS_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269425)

<a id="sym-1269779"></a>

## FD3D12UnorderedAccessView::GetCounterResource

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 405 · function

```
FD3D12Resource * FD3D12UnorderedAccessView::GetCounterResource() const
```

AST · строки 405–408

```
407 Возвращает CounterResource
```

<a id="sym-1269780"></a>

## FD3D12UnorderedAccessView::UpdateResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 411 · prototype

```
void FD3D12UnorderedAccessView::UpdateResourceInfo(const FResourceInfo & InResource,const D3D12_UNORDERED_ACCESS_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269423)

<a id="sym-1269781"></a>

## FD3D12UnorderedAccessView::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 412 · prototype

```
void FD3D12UnorderedAccessView::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269426)

<a id="sym-1269782"></a>

## FD3D12UnorderedAccessView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 413 · prototype

```
void FD3D12UnorderedAccessView::UpdateDescriptor()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269427)

<a id="sym-1269783"></a>

## FD3D12RenderTargetView::FD3D12RenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 429 · prototype

```
FD3D12RenderTargetView::FD3D12RenderTargetView(FD3D12Device * InDevice,FD3D12RenderTargetView * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269706)

<a id="sym-1269784"></a>

## FD3D12RenderTargetView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 433 · prototype

```
void FD3D12RenderTargetView::UpdateDescriptor()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269707)

<a id="sym-1269785"></a>

## FD3D12DepthStencilView::FD3D12DepthStencilView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 441 · prototype

```
FD3D12DepthStencilView::FD3D12DepthStencilView(FD3D12Device * InDevice,FD3D12DepthStencilView * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269708)

<a id="sym-1269786"></a>

## FD3D12DepthStencilView::HasDepth

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 444 · function

```
bool FD3D12DepthStencilView::HasDepth() const
```

AST · строки 444–444

```
444 Возвращает GetViewSubset().HasPlane(0)
```

<a id="sym-1269787"></a>

## FD3D12DepthStencilView::HasStencil

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 445 · function

```
bool FD3D12DepthStencilView::HasStencil() const
```

AST · строки 445–445

```
445 Возвращает GetViewSubset().HasPlane(1)
```

<a id="sym-1269788"></a>

## FD3D12DepthStencilView::GetDepthOnlySubset

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 447 · function

```
FD3D12ViewSubset FD3D12DepthStencilView::GetDepthOnlySubset() const
```

AST · строки 447–447

```
447 Возвращает GetViewSubset().SelectPlane(0)
```

<a id="sym-1269789"></a>

## FD3D12DepthStencilView::GetStencilOnlySubset

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 448 · function

```
FD3D12ViewSubset FD3D12DepthStencilView::GetStencilOnlySubset() const
```

AST · строки 448–448

```
448 Возвращает GetViewSubset().SelectPlane(1)
```

<a id="sym-1269790"></a>

## FD3D12DepthStencilView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 451 · prototype

```
void FD3D12DepthStencilView::UpdateDescriptor()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269709)

<a id="sym-1269791"></a>

## FD3D12DeferredInitView::CreateViews

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 457 · function

```
void FD3D12DeferredInitView::CreateViews(FRHICommandListBase & RHICmdList)
```

AST · строки 457–479

```
459 Объявляет — auto InitLambda = [this](FRHICommandListBase&) { for (TParent& LinkedView : *this) { LinkedView.CreateView(); } };
467 Если (RHICmdList.IsTopOfPipe())
471   Вызывает RHICmdList.EnqueueLambda(MoveTemp(InitLambda))
472   Вызывает RHICmdList.RHIThreadFence(true)
474 Иначе
477   Вызывает InitLambda(RHICmdList)
```

<a id="sym-1269792"></a>

## FD3D12DeferredInitView::CreateViews::__anon647391c10102

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 460 · function

```
FD3D12DeferredInitView::CreateViews::__anon647391c10102(FRHICommandListBase&)
```

Лямбда AST · строки 460–465

```
459 Захват лямбды — [this]
461 Перебор — for (TParent& LinkedView : *this)
463   Вызывает LinkedView.CreateView()
```

<a id="sym-1269793"></a>

## FD3D12ShaderResourceView_RHI::FD3D12ShaderResourceView_RHI

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 489 · prototype

```
FD3D12ShaderResourceView_RHI::FD3D12ShaderResourceView_RHI(FD3D12Device * InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc,FD3D12ShaderResourceView_RHI * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268897)

<a id="sym-1269794"></a>

## FD3D12ShaderResourceView_RHI::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 491 · prototype

```
void FD3D12ShaderResourceView_RHI::CreateView()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268894)

<a id="sym-1269795"></a>

## FD3D12ShaderResourceView_RHI::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 492 · prototype

```
void FD3D12ShaderResourceView_RHI::UpdateView(FD3D12ContextArray const & Contexts)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268895)

<a id="sym-1269796"></a>

## FD3D12ShaderResourceView_RHI::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 494 · function

```
void FD3D12ShaderResourceView_RHI::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource *,FD3D12ResourceLocation *)
```

Передаёт управление UpdateView с аргументами Contexts. Сам вызов записан как отдельная инструкция.

AST · строки 494–499

```
498 Вызывает UpdateView(Contexts)
```

<a id="sym-1269797"></a>

## FD3D12ShaderResourceView_RHI::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 501 · function

```
FRHIDescriptorHandle FD3D12ShaderResourceView_RHI::GetBindlessHandle() const
```

Возвращает результат FD3D12ShaderResourceView::GetBindlessHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает FD3D12ShaderResourceView::GetBindlessHandle()
```

<a id="sym-1269798"></a>

## FD3D12UnorderedAccessView_RHI::FD3D12UnorderedAccessView_RHI

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 510 · prototype

```
FD3D12UnorderedAccessView_RHI::FD3D12UnorderedAccessView_RHI(FD3D12Device * InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc,FD3D12UnorderedAccessView_RHI * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269432)

<a id="sym-1269799"></a>

## FD3D12UnorderedAccessView_RHI::CreateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 512 · prototype

```
void FD3D12UnorderedAccessView_RHI::CreateView()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269430)

<a id="sym-1269800"></a>

## FD3D12UnorderedAccessView_RHI::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 513 · prototype

```
void FD3D12UnorderedAccessView_RHI::UpdateView(FD3D12ContextArray const & Contexts)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269431)

<a id="sym-1269801"></a>

## FD3D12UnorderedAccessView_RHI::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 515 · function

```
void FD3D12UnorderedAccessView_RHI::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource *,FD3D12ResourceLocation *)
```

Передаёт управление UpdateView с аргументами Contexts. Сам вызов записан как отдельная инструкция.

AST · строки 515–520

```
519 Вызывает UpdateView(Contexts)
```

<a id="sym-1269802"></a>

## FD3D12UnorderedAccessView_RHI::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12View.h, строка 522 · function

```
FRHIDescriptorHandle FD3D12UnorderedAccessView_RHI::GetBindlessHandle() const
```

Возвращает результат FD3D12UnorderedAccessView::GetBindlessHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–522

```
522 Возвращает FD3D12UnorderedAccessView::GetBindlessHandle()
```

<a id="sym-1269803"></a>

## GetSwapChainSurface

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 59 · function

```
FD3D12Texture * GetSwapChainSurface(FD3D12Device * Parent,EPixelFormat PixelFormat,uint32 SizeX,uint32 SizeY,IDXGISwapChain * SwapChain,uint32 BackBufferIndex,TRefCountPtr<ID3D12Resource> BackBufferResourceOverride)
```

AST · строки 59–223

```
61 Вызывает verify(D3D12_VIEWPORT_EXPOSES_SWAP_CHAIN || SwapChain == nullptr)
63 Объявляет — FD3D12Adapter* Adapter = Parent->GetParentAdapter();
66 Объявляет — TRefCountPtr<ID3D12Resource> BackBufferResource;
67 Если (SwapChain)
69   Ветка препроцессора — #if D3D12_VIEWPORT_EXPOSES_SWAP_CHAIN
70     Вызывает VERIFYD3D12RESULT_EX(SwapChain->GetBuffer(BackBufferIndex, IID_PPV_ARGS(BackBufferResource.GetInitReference())), Parent->GetDevice())
71     Ветка препроцессора — #else // #if D3D12_VIEWPORT_EXPOSES_SWAP_CHAIN
72       Возвращает nullptr
75 Иначе
75   Если (BackBufferResourceOverride.IsValid())
77     Записывает в BackBufferResource значение BackBufferResourceOverride
79   Иначе
81     Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_DEFAULT, (uint32)Parent->GetGPUIndex(), Parent->GetGPUMask().GetNative());
84     Объявляет — D3D12_RESOURCE_DESC TextureDesc;
85     Записывает в TextureDesc.Dimension значение D3D12_RESOURCE_DIMENSION_TEXTURE2D
86     Записывает в TextureDesc.Alignment значение 0
87     Записывает в TextureDesc.Width значение SizeX
88     Записывает в TextureDesc.Height значение SizeY
89     Записывает в TextureDesc.DepthOrArraySize значение 1
90     Записывает в TextureDesc.MipLevels значение 1
91     Записывает в TextureDesc.Format значение UE::DXGIUtilities::GetSwapChainFormat(PixelFormat)
92     Записывает в TextureDesc.SampleDesc.Count значение 1
93     Записывает в TextureDesc.SampleDesc.Quality значение 0
94     Записывает в TextureDesc.Layout значение D3D12_TEXTURE_LAYOUT_UNKNOWN
95     Записывает в TextureDesc.Flags значение D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
97     Вызывает Parent->GetParentAdapter()->CreateCommittedResourceRaw( HeapProps, D3D12_HEAP_FLAG_NONE, TextureDesc, ED3D12Access::Present, nullptr, BackBufferResource)
106 Объявляет — FD3D12ResourceDesc BackBufferDesc = BackBufferResource->GetDesc();
107 Записывает в BackBufferDesc.bBackBuffer значение true
109 Объявляет — FString Name = FString::Printf(TEXT("BackBuffer%d"), BackBufferIndex);
111 Объявляет — ETextureCreateFlags SwapchainTextureCreateFlags = ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::Presentable | ETextureCreateFlags::ResolveTargetable;
113 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UAV_BACKBUFFER
114   Обновляет SwapchainTextureCreateFlags операцией |= с ETextureCreateFlags::UAV
117 Объявляет — bool const bQuadBufferStereo = FD3D12DynamicRHI::GetD3DRHI()->IsQuadBufferStereoEnabled();
119 Объявляет — FRHITextureCreateDesc CreateDesc = bQuadBufferStereo ? FRHITextureCreateDesc::Create2DArray(*Name) : FRHITextureCreateDesc::Create2D(*Name);
123 Вызывает CreateDesc .SetExtent(FIntPoint((uint32)BackBufferDesc.Width, BackBufferDesc.Height)) .SetFormat(PixelFormat) .SetFlags(SwapchainTextureCreateFlags) .SetInitialState(ERHIAccess::Present)
129 Если (bQuadBufferStereo)
131   Вызывает CreateDesc.SetArraySize(2)
134 Объявляет — FD3D12DynamicRHI* DynamicRHI = FD3D12DynamicRHI::GetD3DRHI();
136 Объявляет — FD3D12Texture* SwapChainTexture = Adapter->CreateLinkedObject<FD3D12Texture>(FRHIGPUMask::All(), [&](FD3D12Device* Device, FD3D12Texture* FirstLinkedObject) { FD3D12Texture* NewTexture = DynamicRHI->CreateNewD3D12Texture(CreateDesc, Device); if (Device->GetGPUIndex() == Parent->GetGPUIndex()) { FD3D12Resource* NewResourceWrapper = new FD3D12Resource( Device, FRHIGPUMask::All(), BackBufferResource, ED3D12Access::Common, BackBufferDesc); NewResourceWrapper->AddRef(); NewTexture->ResourceLocation.AsStandAlone(NewResourceWrapper); } else // If this is not the GPU which will hold the back buffer, create a compatible texture so that it can still render to the viewport. { FClearValueBinding ClearValueBinding; SafeCreateTexture2D(Device, Adapter, BackBufferDesc, nullptr, // &ClearValueBinding, &NewTexture->ResourceLocation, NewTexture, PixelFormat, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_Presentable, ED3D12Access::Common, ED3D12Access::Common, *Name); } // active stereoscopy initialization if (FD3D12DynamicRHI::GetD3DRHI()->IsQuadBufferStereoEnabled()) { // left D3D12_RENDER_TARGET_VIEW_DESC RTVDescLeft = {}; RTVDescLeft.ViewDimension = D3D12_RTV_DIMENSION_TEXTURE2DARRAY; RTVDescLeft.Format = BackBufferDesc.Format; RTVDescLeft.Texture2DArray.MipSlice = 0; RTVDescLeft.Texture2DArray.FirstArraySlice = 0; RTVDescLeft.Texture2DArray.ArraySize = 1; // right D3D12_RENDER_TARGET_VIEW_DESC RTVDescRight = {}; RTVDescRight.ViewDimension = D3D12_RTV_DIMENSION_TEXTURE2DARRAY; RTVDescRight.Format = BackBufferDesc.Format; RTVDescRight.Texture2DArray.MipSlice = 0; RTVDescRight.Texture2DArray.FirstArraySlice = 1; RTVDescRight.Texture2DArray.ArraySize = 1; NewTexture->SetNumRTVs(2); NewTexture->EmplaceRTV(RTVDescLeft, 0, FirstLinkedObject); NewTexture->EmplaceRTV(RTVDescRight, 1, FirstLinkedObject); } else { // create the render target view D3D12_RENDER_TARGET_VIEW_DESC RTVDesc = {}; RTVDesc.Format = BackBufferDesc.Format; RTVDesc.ViewDimension = D3D12_RTV_DIMENSION_TEXTURE2D; RTVDesc.Texture2D.MipSlice = 0; NewTexture->SetNumRTVs(1); NewTexture->EmplaceRTV(RTVDesc, 0, FirstLinkedObject); } // create a shader resource view to allow using the backbuffer as a texture D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {}; SRVDesc.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING; SRVDesc.Format = BackBufferDesc.Format; SRVDesc.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D; SRVDesc.Texture2D.MostDetailedMip = 0; SRVDesc.Texture2D.MipLevels = 1; NewTexture->EmplaceSRV(SRVDesc, FirstLinkedObject); return NewTexture; });
216 Вызывает SetD3D12ResourceName(SwapChainTexture->GetResource(), *Name)
218 Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO AllocationInfo = Parent->GetDevice()->GetResourceAllocationInfo(0, 1, &SwapChainTexture->GetResource()->GetDesc());
219 Вызывает SwapChainTexture->ResourceLocation.SetSize(AllocationInfo.SizeInBytes)
221 Вызывает FD3D12TextureStats::D3D12TextureAllocated(*SwapChainTexture)
222 Возвращает SwapChainTexture
```

<a id="sym-1269804"></a>

## GetSwapChainSurface::__anon89cec9610102

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 137 · function

```
GetSwapChainSurface::__anon89cec9610102(FD3D12Device* Device, FD3D12Texture* FirstLinkedObject)
```

Лямбда AST · строки 137–214

```
136 Захват лямбды — [&]
138 Объявляет — FD3D12Texture* NewTexture = DynamicRHI->CreateNewD3D12Texture(CreateDesc, Device);
140 Если (Device->GetGPUIndex() == Parent->GetGPUIndex())
142   Объявляет — FD3D12Resource* NewResourceWrapper = new FD3D12Resource( Device, FRHIGPUMask::All(), BackBufferResource, ED3D12Access::Common, BackBufferDesc);
149   Вызывает NewResourceWrapper->AddRef()
150   Вызывает NewTexture->ResourceLocation.AsStandAlone(NewResourceWrapper)
152 Иначе
154   Объявляет — FClearValueBinding ClearValueBinding;
155   Вызывает SafeCreateTexture2D(Device, Adapter, BackBufferDesc, nullptr, // &ClearValueBinding, &NewTexture->ResourceLocation, NewTexture, PixelFormat, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_Presentable, ED3D12Access::Common, ED3D12Access::Common, *Name)
169 Если (FD3D12DynamicRHI::GetD3DRHI()->IsQuadBufferStereoEnabled())
172   Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDescLeft = {};
173   Записывает в RTVDescLeft.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2DARRAY
174   Записывает в RTVDescLeft.Format значение BackBufferDesc.Format
175   Записывает в RTVDescLeft.Texture2DArray.MipSlice значение 0
176   Записывает в RTVDescLeft.Texture2DArray.FirstArraySlice значение 0
177   Записывает в RTVDescLeft.Texture2DArray.ArraySize значение 1
180   Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDescRight = {};
181   Записывает в RTVDescRight.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2DARRAY
182   Записывает в RTVDescRight.Format значение BackBufferDesc.Format
183   Записывает в RTVDescRight.Texture2DArray.MipSlice значение 0
184   Записывает в RTVDescRight.Texture2DArray.FirstArraySlice значение 1
185   Записывает в RTVDescRight.Texture2DArray.ArraySize значение 1
187   Вызывает NewTexture->SetNumRTVs(2)
188   Вызывает NewTexture->EmplaceRTV(RTVDescLeft, 0, FirstLinkedObject)
189   Вызывает NewTexture->EmplaceRTV(RTVDescRight, 1, FirstLinkedObject)
191 Иначе
194   Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDesc = {};
195   Записывает в RTVDesc.Format значение BackBufferDesc.Format
196   Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2D
197   Записывает в RTVDesc.Texture2D.MipSlice значение 0
199   Вызывает NewTexture->SetNumRTVs(1)
200   Вызывает NewTexture->EmplaceRTV(RTVDesc, 0, FirstLinkedObject)
204 Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
205 Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
206 Записывает в SRVDesc.Format значение BackBufferDesc.Format
207 Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2D
208 Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
209 Записывает в SRVDesc.Texture2D.MipLevels значение 1
211 Вызывает NewTexture->EmplaceSRV(SRVDesc, FirstLinkedObject)
213 Возвращает NewTexture
```

<a id="sym-1269805"></a>

## FD3D12Viewport::~FD3D12Viewport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 225 · function

```
FD3D12Viewport::~FD3D12Viewport()
```

AST · строки 225–244

```
227 Вызывает check(IsInRHIThread() || IsInRenderingThread())
229 Ветка препроцессора — #if D3D12_VIEWPORT_EXPOSES_SWAP_CHAIN
232   Если (SwapChain1)
234     Вызывает SwapChain1->SetFullscreenState(0, nullptr)
239 Вызывает WaitForLastPresent()
241 Вызывает GetParentAdapter()->GetViewports().Remove(this)
243 Вызывает FinalDestroyInternal()
```

<a id="sym-1269806"></a>

## SetupDXGI_MODE_DESC

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 247 · function

```
DXGI_MODE_DESC SetupDXGI_MODE_DESC(uint32 SizeX,uint32 SizeY,EPixelFormat PixelFormat)
```

AST · строки 247–254

```
249 Объявляет — DXGI_MODE_DESC Ret{};
250 Записывает в Ret.Width значение SizeX
251 Записывает в Ret.Height значение SizeY
252 Записывает в Ret.Format значение UE::DXGIUtilities::GetSwapChainFormat(PixelFormat)
253 Возвращает Ret
```

<a id="sym-1269807"></a>

## FD3D12Viewport::InitializeBackBufferArrays

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 257 · function

```
void FD3D12Viewport::InitializeBackBufferArrays()
```

AST · строки 257–276

```
259 Ветка препроцессора — #if WITH_MGPU
262   Записывает в BackbufferMultiGPUBinding значение 0
263   Если (GNumExplicitGPUsForRendering > 1)
265     Если (FParse::Value(FCommandLine::Get(), TEXT("PresentGPU="), BackbufferMultiGPUBinding))
267       Записывает в BackbufferMultiGPUBinding значение FMath::Clamp<int32>(BackbufferMultiGPUBinding, INDEX_NONE, (int32)GNumExplicitGPUsForRendering - 1)
272 Перебор — for (FBackBufferData& Data : BackBuffers)
274   Записывает в Data значение FBackBufferData()
```

<a id="sym-1269808"></a>

## FD3D12Viewport::Resize

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 278 · function

```
void FD3D12Viewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat)
```

AST с фрагментами · строки 278–444

```
280 Если (bResizeInProgress)
282   Завершает вызов без значения
285 Записывает в bResizeInProgress значение true
286 Операция — ON_SCOPE_EXIT { bResizeInProgress = false; }
291 Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
293 Ветка препроцессора — #if !UE_BUILD_SHIPPING
294   Если (RHIConsoleVariables::LogViewportEvents)
296     Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
297     Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: Resize Viewport, %ls", ThreadName.GetCharArray().GetData(), *GetStateString())
302 Объявляет — const bool bLogEvent = (bIsFullscreen != bInIsFullscreen) || (bIsFullscreen && (InSizeX != SizeX || InSizeY != SizeY));
306 Объявляет — FString OldState;
307 Если (bLogEvent)
309   Записывает в OldState значение GetStateString()
313 Вызывает FlushRenderingCommands()
314 Вызывает Adapter->BlockUntilIdle()
317 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
319   Объявляет — FD3D12Device* Device = Adapter->GetDevice(GPUIndex);
320   Вызывает Device->GetDefaultCommandContext().ClearState(FD3D12ContextCommon::EClearStateMode::TransientOnly)
323 Если (IsValidRef(CustomPresent))
325   Вызывает CustomPresent->OnBackBufferResize()
329 Объявляет — auto ReleaseBackBufferTexture = [](TRefCountPtr<FD3D12Texture>&Texture) { if (IsValidRef(Texture)) { // Tell the back buffer to delete immediately so that we can call resize. for (FD3D12Texture& SubResource : *Texture) { SubResource.GetResource()->DoNotDeferDelete(); } } Texture.SafeRelease(); check(Texture == nullptr); };
344 Цикл — for (uint32 Index = 0; Index < NumBackBuffers; Index++)
346   Вызывает ReleaseBackBufferTexture(BackBuffers[Index].Texture)
347   Ветка препроцессора — #if D3D12RHI_USE_SDR_BACKBUFFER
348     Вызывает ReleaseBackBufferTexture(BackBuffers[Index].TextureSDR)
353 Вызывает ClearPresentQueue()
356 Вызывает FlushRenderingCommands()
357 Вызывает Adapter->BlockUntilIdle()
360 Если (PreferredPixelFormat == PF_Unknown)
362   Записывает в PreferredPixelFormat значение PixelFormat
367 Записывает в bFullscreenLost значение false
369 Если (SizeX != InSizeX || SizeY != InSizeY || PixelFormat != PreferredPixelFormat)
371   Записывает в SizeX значение InSizeX
372   Записывает в SizeY значение InSizeY
373   Записывает в PixelFormat значение PreferredPixelFormat
375   Вызывает check(SizeX > 0)
376   Вызывает check(SizeY > 0)
377   Ветка препроцессора — #if D3D12_VIEWPORT_EXPOSES_SWAP_CHAIN
378     Если (bNeedSwapChain)
380       Если (bInIsFullscreen)
382         Объявляет — const DXGI_MODE_DESC BufferDesc = SetupDXGI_MODE_DESC(SizeX, SizeY, PixelFormat);
383         Если (FAILED(SwapChain1->ResizeTarget(&BufferDesc)))
385           Вызывает ConditionalResetSwapChain(true)
392 Если (bIsFullscreen != bInIsFullscreen)
394   Записывает в bIsFullscreen значение bInIsFullscreen
395   Записывает в bIsValid значение false
397   Если (bNeedSwapChain)
401     Вызывает ConditionalResetSwapChain(true)
403     Ветка препроцессора — #if D3D12_VIEWPORT_EXPOSES_SWAP_CHAIN
404       Если (!bIsFullscreen)
412         Объявляет — const DXGI_MODE_DESC BufferDesc = SetupDXGI_MODE_DESC(SizeX, SizeY, PixelFormat);
413         Вызывает SwapChain1->ResizeTarget(&BufferDesc)
419 Объявляет — RECT WindowRect = {};
420 Ветка препроцессора — #if PLATFORM_WINDOWS
421   Вызывает GetWindowRect(WindowHandle, &WindowRect)
423 Объявляет — FVector2D WindowTopLeft((float)WindowRect.left, (float)WindowRect.top);
424 Объявляет — FVector2D WindowBottomRight((float)WindowRect.right, (float)WindowRect.bottom);
425 Объявляет — bool bHDREnabled;
426 Вызывает HDRGetMetaData(DisplayOutputFormat, DisplayColorGamut, bHDREnabled, WindowTopLeft, WindowBottomRight, (void*)WindowHandle)
428 Вызывает ResizeInternal()
431 Если (bHDREnabled)
433   Вызывает EnableHDR()
435 Иначе
437   Вызывает ShutdownHDR()
440 Если (bLogEvent)
442   Вызывает UE_LOGF(LogD3D12RHI, Log, "Swapchain Resized:\n\tBefore: %ls\n\tAfter: %ls", *OldState, *GetStateString())
```

<a id="sym-1269809"></a>

## FD3D12Viewport::Resize::__anon89cec9610202

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 330 · function

```
FD3D12Viewport::Resize::__anon89cec9610202(TRefCountPtr<FD3D12Texture>&Texture)
```

Лямбда AST · строки 330–342

```
329 Захват лямбды — []
331 Если (IsValidRef(Texture))
334   Перебор — for (FD3D12Texture& SubResource : *Texture)
336     Вызывает SubResource.GetResource()->DoNotDeferDelete()
340 Вызывает Texture.SafeRelease()
341 Вызывает check(Texture == nullptr)
```

<a id="sym-1269810"></a>

## FD3D12Viewport::GetNativeSwapChain

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 447 · function

```
void * FD3D12Viewport::GetNativeSwapChain() const
```

AST · строки 447–450

```
449 Возвращает SwapChain1
```

<a id="sym-1269811"></a>

## FD3D12Viewport::GetNativeBackBufferTexture

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 453 · function

```
void * FD3D12Viewport::GetNativeBackBufferTexture() const
```

AST · строки 453–456

```
455 Возвращает GetBackBuffer_RHIThread()->GetResource()
```

<a id="sym-1269812"></a>

## FD3D12Viewport::GetNativeBackBufferRT

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 458 · function

```
void * FD3D12Viewport::GetNativeBackBufferRT() const
```

AST · строки 458–461

```
460 Возвращает GetBackBuffer_RHIThread()->GetRenderTargetView(0, 0)
```

<a id="sym-1269813"></a>

## FD3D12Viewport::SetCustomPresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 463 · function

```
void FD3D12Viewport::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

Выполняет присваивание CustomPresent из InCustomPresent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в CustomPresent значение InCustomPresent
```

<a id="sym-1269814"></a>

## FD3D12Viewport::GetCustomPresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 468 · function

```
FRHICustomPresent * FD3D12Viewport::GetCustomPresent() const
```

AST · строки 468–471

```
470 Возвращает CustomPresent
```

<a id="sym-1269815"></a>

## FD3D12Viewport::AdvanceExpectedBackBufferIndex_RenderThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 474 · function

```
void FD3D12Viewport::AdvanceExpectedBackBufferIndex_RenderThread(bool bPresent)
```

AST · строки 474–495

```
476 Объявляет — bool bNeedsNativePresent = IsValidRef(CustomPresent) ? CustomPresent->NeedsNativePresent() || CustomPresent->NeedsAdvanceBackbuffer() : bPresent;
479 Если (bNeedsNativePresent && IsPresentAllowed())
481   Ветка препроцессора — #if WITH_MGPU
482     Объявляет — FScopeLock Lock(&ExpectedBackBufferIndexLock);
485   Вызывает SetBackBufferIndex_RenderThread(ExpectedBackBufferIndex_RenderThread + 1)
487   Ветка препроцессора — #if !UE_BUILD_SHIPPING
488     Если (RHIConsoleVariables::LogViewportEvents)
490       Объявляет — const FString ThreadName(FThreadManager::Get().GetThreadName(FPlatformTLS::GetCurrentThreadId()));
491       Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: Incrementing Expected RenderThread back buffer index of viewport: %#016llx to value: %u", ThreadName.GetCharArray().GetData(), this, ExpectedBackBufferIndex_RenderThread)
```

<a id="sym-1269816"></a>

## FD3D12Viewport::GetStateString

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 497 · function

```
FString FD3D12Viewport::GetStateString()
```

AST · строки 497–507

```
499 Возвращает FString::Printf( TEXT("Viewport=0x%p, Num=%d, Size=(%d,%d), PF=%d, DXGIFormat=0x%x, Fullscreen=%d, AllowTearing=%d"), this, NumBackBuffers, SizeX, SizeY, static_cast<int32>(PixelFormat), static_cast<int32>(UE::DXGIUtilities::GetSwapChainFormat(PixelFormat)), static_cast<int32>(bIsFullscreen), static_cast<int32>(bAllowTearing) )
```

<a id="sym-1269817"></a>

## IsTransientPresentationError

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 509 · function

```
bool IsTransientPresentationError(HRESULT Result)
```

AST · строки 509–513

```
511 Возвращает Result == E_INVALIDARG || Result == DXGI_ERROR_INVALID_CALL
```

<a id="sym-1269818"></a>

## FD3D12Viewport::PresentChecked

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 516 · function

```
void FD3D12Viewport::PresentChecked(int32 SyncInterval)
```

AST · строки 516–558

```
518 Объявляет — static constexpr uint32 MaxPresentFailures = 5;
520 Если (PresentBeginLatencyCallback)
522   Вызывает PresentBeginLatencyCallback()
527 Объявляет — HRESULT Result = PresentInternal(SyncInterval);
528 Если (SUCCEEDED(Result))
530   Записывает в CheckedPresentFailureCounter значение 0
532 Иначе
532   Если (!IsTransientPresentationError(Result) || ++CheckedPresentFailureCounter >= MaxPresentFailures)
534     Вызывает VERIFYD3D12RESULT_LAMBDA(Result, GetParentAdapter()->GetD3DDevice(), [this] { return GetStateString(); })
539   Иначе
541     Вызывает UE_LOGF( LogD3D12RHI, Error, "Swapchain presentation try %u/%u failed with HR(0x%x): %ls", CheckedPresentFailureCounter, MaxPresentFailures, Result, *GetStateString() )
549 Если (PresentEndLatencyCallback)
551   Вызывает PresentEndLatencyCallback()
554 Ветка препроцессора — #if LOG_PRESENT
555   Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
556   Вызывает UE_LOGF(LogD3D12RHI, Log, "*** PRESENT: Thread %ls: Viewport %#016llx: BackBuffer %#016llx (SyncInterval %u) ***", ThreadName.GetCharArray().GetData(), this, GetBackBuffer_RHIThread(), SyncInterval)
```

<a id="sym-1269819"></a>

## FD3D12Viewport::PresentChecked::__anon89cec9610302

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 535 · function

```
FD3D12Viewport::PresentChecked::__anon89cec9610302
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [this]
536 Возвращает GetStateString()
```

<a id="sym-1269820"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 560 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,GetBackBufferOnRhiThread,NoSync)
```

Границы Ctags · строки 560–581

```
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12Viewport::GetBackBuffer_RHIThread)
568 Если (bWaitForLastPresent)
570   Вызывает WaitForLastPresent()
574 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
575   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, GetBackBufferOnRhiThread, CpuChannel) << GetBackBufferOnRhiThread.BackBuffer(CurrentBackBufferIndex_RHIThread)
580 Возвращает CurrentBackBuffer_RHIThread->Texture
```

<a id="sym-1269821"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 584 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,SchedulePresent,NoSync)
```

Границы Ctags · строки 584–630

```
605 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
606   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SchedulePresent, CpuChannel) << SchedulePresent.BackBuffer(CurrentBackBufferIndex_RHIThread) << SchedulePresent.PresentCounter(GRHIPresentCounter) << SchedulePresent.FrameCounter(InPresentArgs.FrameCounter)
613 Вызывает check(BaseContext->GetParentAdapter() == GetParentAdapter())
614 Вызывает check(InPresentArgs.bPresent)
616 Вызывает WaitForLastPresent()
618 Объявляет — FD3D12PresentArgs PresentArgs;
619 Записывает в PresentEvent значение FGraphEvent::CreateGraphEvent()
620 Записывает в PresentArgs.DrawingViewport значение this
621 Записывает в PresentArgs.bLockToVsync значение InPresentArgs.bLockToVsync
622 Записывает в PresentArgs.FrameCounter значение InPresentArgs.FrameCounter
623 Записывает в PresentArgs.PresentEvent значение PresentEvent
626 Объявляет — FD3D12CommandContext& Context = *BaseContext->GetSingleDeviceContext(0);
627 Вызывает Context.SetPresent(PresentArgs)
629 Возвращает true
```

<a id="sym-1269822"></a>

## FD3D12Viewport::PresentOnSubmissionThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 632 · function

```
void FD3D12Viewport::PresentOnSubmissionThread(FD3D12PresentArgs & PresentArgs)
```

AST с фрагментами · строки 632–692

```
635 Объявляет — FTaskTagScope TaskTagScope(ETaskTag::EParallelRhiThread);
637 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
638   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, Present_SubmissionThread, CpuChannel) << Present_SubmissionThread.BackBuffer(CurrentBackBufferIndex_RHIThread) << Present_SubmissionThread.PresentCounter(GRHIPresentCounter) << Present_SubmissionThread.FrameCounter(PresentArgs.FrameCounter)
644 Вызывает check(PresentArgs.IsValid())
647 Объявляет — int32 SyncInterval = PresentArgs.bLockToVsync ? RHIGetSyncInterval() : 0;
649 Объявляет — bool bNeedNativePresent = true;
651 Если (IsValidRef(CustomPresent))
653   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CustomPresentTime)
655   Записывает в bNeedNativePresent значение CustomPresent->PresentOnSubmissionThread(SyncInterval)
658 Если (bNeedNativePresent)
660   Вызывает PresentChecked(SyncInterval)
663 Если (IsValidRef(CustomPresent))
665   Вызывает CustomPresent->PostPresent()
668 Если (bNeedNativePresent || (IsValidRef(CustomPresent) && CustomPresent->NeedsAdvanceBackbuffer()))
671   Ветка препроцессора — #if DXGI_MAX_SWAPCHAIN_INTERFACE >= 3
672     Если (SwapChain3)
674       Вызывает SetBackBufferIndex_RHIThread(SwapChain3->GetCurrentBackBufferIndex())
676     Фрагмент с неоднозначным синтаксисом — else
679   Вызывает SetBackBufferIndex_RHIThread(CurrentBackBufferIndex_RHIThread + 1)
682   Ветка препроцессора — #if !UE_BUILD_SHIPPING
683     Если (RHIConsoleVariables::LogViewportEvents)
685       Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
686       Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: Incrementing RHIThread back buffer index of viewport: %#016llx to value: %u BackBuffer %#016llx", ThreadName.GetCharArray().GetData(), this, CurrentBackBufferIndex_RHIThread, CurrentBackBuffer_RHIThread->Texture.GetReference())
691 Вызывает PresentArgs.PresentEvent->DispatchSubsequents()
```

<a id="sym-1269823"></a>

## FD3D12Viewport::WaitForLastPresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 694 · function

```
void FD3D12Viewport::WaitForLastPresent() const
```

AST · строки 694–708

```
696 Объявляет — FRenderThreadIdleScope Scope(ERenderThreadIdleTypes::WaitingForGPUPresent);
698 Если ( (!PresentEvent.IsValid()) || (!PresentEvent->IsAwaitable()) || (PresentEvent->IsComplete()) )
700   Завершает вызов без значения
704 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(TEXT("PresentEvent_Wait Frame"))
705 Вызывает PresentEvent->Wait()
```

<a id="sym-1269824"></a>

## FD3D12Viewport::EndRendering

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 710 · function

```
bool FD3D12Viewport::EndRendering(FD3D12CommandContextBase & ContextBase,const FRHIPresentArgs & InPresentArgs)
```

AST с фрагментами · строки 710–794

```
712 Если (!IsPresentAllowed() || !InPresentArgs.bPresent )
714   Записывает в bLastFramePresented значение false
715   Возвращает false
718 Записывает в bLastFramePresented значение true
720 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
721   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, End_Rendering, CpuChannel) << End_Rendering.BackBuffer(CurrentBackBufferIndex_RHIThread) << End_Rendering.PresentCounter(GRHIPresentCounter) << End_Rendering.FrameCounter(InPresentArgs.FrameCounter)
727 Вызывает check(ContextBase.GetParentAdapter() == GetParentAdapter())
729 Объявляет — const bool bCustomPresent = IsValidRef(CustomPresent);
730 Объявляет — bool bNeedNativePresent = true;
731 Объявляет — bool bNativelyPresented = false;
732 Объявляет — FRHIPresentArgs LocalArgs = InPresentArgs;
734 Если (CheckSwapChain())
736   Если (GUseSubmissionThreadPresent)
738     Вызывает SchedulePresent(&ContextBase, InPresentArgs)
741     Записывает в bNativelyPresented значение false
743   Иначе
745     Вызывает SyncToSubmissionThread(ContextBase)
747     Объявляет — int32 SyncInterval = InPresentArgs.bLockToVsync ? RHIGetSyncInterval() : 0;
749     Если (bCustomPresent)
751       Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CustomPresentTime)
754       Записывает в bNeedNativePresent значение CustomPresent->Present(this, ContextBase, SyncInterval)
757     Если (bNeedNativePresent)
759       Вызывает PresentChecked(SyncInterval)
760       Записывает в bNativelyPresented значение true
763     Если (bCustomPresent)
765       Вызывает CustomPresent->PostPresent()
768     Если (bNativelyPresented || (bCustomPresent && CustomPresent->NeedsAdvanceBackbuffer()))
771       Ветка препроцессора — #if DXGI_MAX_SWAPCHAIN_INTERFACE >= 3
772         Если (bNativelyPresented && SwapChain3)
774           Вызывает SetBackBufferIndex_RHIThread(SwapChain3->GetCurrentBackBufferIndex())
776         Фрагмент с неоднозначным синтаксисом — else
779       Вызывает SetBackBufferIndex_RHIThread(CurrentBackBufferIndex_RHIThread + 1)
782       Ветка препроцессора — #if !UE_BUILD_SHIPPING
783         Если (RHIConsoleVariables::LogViewportEvents)
785           Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
786           Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: Incrementing RHIThread back buffer index of viewport: %#016llx to value: %u BackBuffer %#016llx", ThreadName.GetCharArray().GetData(), this, CurrentBackBufferIndex_RHIThread, CurrentBackBuffer_RHIThread->Texture.GetReference())
793 Возвращает bNativelyPresented
```

<a id="sym-1269825"></a>

## FD3D12Viewport::WaitForFrameEventCompletion

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 796 · function

```
void FD3D12Viewport::WaitForFrameEventCompletion()
```

AST · строки 796–810

```
798 Если (FrameSyncPoints.Num())
800   Перебор — for (auto& SyncPoint : FrameSyncPoints)
802     Если (SyncPoint)
804       Вызывает SyncPoint->Wait()
808   Вызывает FrameSyncPoints.Reset()
```

<a id="sym-1269826"></a>

## FD3D12Viewport::IssueFrameEvent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 812 · function

```
void FD3D12Viewport::IssueFrameEvent()
```

AST · строки 812–828

```
814 Объявляет — TArray<FD3D12Payload*> Payloads;
815 Перебор — for (FD3D12Device* Device : ParentAdapter->GetDevices())
817   Объявляет — FD3D12CommandContext& Context = Device->GetDefaultCommandContext();
819   Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, UE_D3D12_STATIC_FNAME("WaitPreviousFrameEvent"));
821   Вызывает Context.SignalSyncPoint(SyncPoint)
822   Вызывает Context.Finalize(Payloads)
824   Вызывает FrameSyncPoints.Emplace(MoveTemp(SyncPoint))
827 Вызывает FD3D12DynamicRHI::GetD3DRHI()->SubmitPayloads(MoveTemp(Payloads))
```

<a id="sym-1269827"></a>

## FD3D12Viewport::CheckHDRSupport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 830 · function

```
bool FD3D12Viewport::CheckHDRSupport()
```

Возвращает результат IsHDREnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает IsHDREnabled()
```

<a id="sym-1269828"></a>

## FD3D12DynamicRHI::RHICreateViewport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 838 · function

```
FViewportRHIRef FD3D12DynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 838–847

```
840 Вызывает check(IsInGameThread())
842 Объявляет — const uint32 InNumBackBuffers = GD3D12NumViewportBuffers;
844 Объявляет — FD3D12Viewport* RenderingViewport = new FD3D12Viewport(&GetAdapter(), (HWND)WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat, InNumBackBuffers);
845 Вызывает RenderingViewport->Init()
846 Возвращает RenderingViewport
```

<a id="sym-1269829"></a>

## FD3D12DynamicRHI::RHIResizeViewport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 849 · function

```
void FD3D12DynamicRHI::RHIResizeViewport(FRHIViewport * ViewportRHI,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 849–853

```
851 Вызывает check(IsInGameThread())
852 Вызывает ResourceCast(ViewportRHI)->Resize(SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1269830"></a>

## FD3D12DynamicRHI::RHITick

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 855 · function

```
void FD3D12DynamicRHI::RHITick(float DeltaTime)
```

AST · строки 855–865

```
857 Вызывает check(IsInGameThread())
860 Объявляет — auto& Viewports = GetAdapter().GetViewports();
861 Цикл — for (int32 ViewportIndex = 0; ViewportIndex < Viewports.Num(); ViewportIndex++)
863   Вызывает Viewports[ViewportIndex]->ConditionalResetSwapChain(false)
```

<a id="sym-1269831"></a>

## FD3D12DynamicRHI::RHIEndDrawingViewport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 871 · function

```
void FD3D12DynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * ViewportRHI,const FRHIPresentArgs & PresentArgs)
```

AST · строки 871–954

```
883 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
886 Объявляет — FRHICommandListScopedPipeline PipelineScope(RHICmdList, ERHIPipeline::Graphics);
887 Вызывает RHICmdList.EnqueueLambda(TEXT("RHIEndDrawingViewport"), [this, ViewportRHI, PresentArgs](FRHICommandListImmediate& ExecutingCmdList) { FD3D12CommandContextBase& Context = FD3D12CommandContextBase::Get(ExecutingCmdList); // Not all platforms have control on the Present Counter, correlate the information FrameCounter -> PresentCounter before Presenting the frame RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter); FD3D12Viewport* Viewport = FD3D12DynamicRHI::ResourceCast(ViewportRHI); SCOPE_CYCLE_COUNTER(STAT_D3D12PresentTime); #if !UE_BUILD_SHIPPING if (RHIConsoleVariables::LogViewportEvents) { const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()); UE_LOGF(LogD3D12RHI, Log, "Thread %ls: RHIEndDrawingViewport (Viewport %#016llx: BackBuffer %#016llx: CmdList: %016llx)", ThreadName.GetCharArray().GetData(), Viewport, Viewport->GetBackBuffer_RHIThread(), Context.GetSingleDeviceContext(0)->BaseCommandList().GetNoRefCount() ); } #endif const bool bNativelyPresented = Viewport->EndRendering(Context, PresentArgs); if ((bNativelyPresented || GUseSubmissionThreadPresent) || (PresentArgs.bPresent == false)) { FRenderThreadIdleScope Scope(ERenderThreadIdleTypes::WaitingForAllOtherSleep); static const auto CFinishFrameVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FinishCurrentFrame")); int32 FinishCurrentFrame = CFinishFrameVar->GetValueOnRenderThread(); if (FinishCurrentFrame == 0) { // Wait for the GPU to finish rendering the previous frame before finishing this frame. Viewport->WaitForFrameEventCompletion(); Viewport->IssueFrameEvent(); } else if (FinishCurrentFrame > 0) { // Finish current frame immediately to reduce latency Viewport->IssueFrameEvent(); Viewport->WaitForFrameEventCompletion(); } else if (FinishCurrentFrame < 0) { //No frame wait } } })
939 Ветка препроцессора — #if !UE_BUILD_SHIPPING
940   Если (RHIConsoleVariables::LogViewportEvents)
942     Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
943     Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: RHIEndDrawingViewport", ThreadName.GetCharArray().GetData())
953 Вызывает ResourceCast(ViewportRHI)->AdvanceExpectedBackBufferIndex_RenderThread(PresentArgs.bPresent)
```

<a id="sym-1269832"></a>

## FD3D12DynamicRHI::RHIEndDrawingViewport::__anon89cec9610402

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 888 · function

```
FD3D12DynamicRHI::RHIEndDrawingViewport::__anon89cec9610402(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 888–936

```
887 Захват лямбды — [this, ViewportRHI, PresentArgs]
889 Объявляет — FD3D12CommandContextBase& Context = FD3D12CommandContextBase::Get(ExecutingCmdList);
892 Вызывает RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter)
894 Объявляет — FD3D12Viewport* Viewport = FD3D12DynamicRHI::ResourceCast(ViewportRHI);
895 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12PresentTime)
897 Ветка препроцессора — #if !UE_BUILD_SHIPPING
898   Если (RHIConsoleVariables::LogViewportEvents)
900     Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
901     Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: RHIEndDrawingViewport (Viewport %#016llx: BackBuffer %#016llx: CmdList: %016llx)", ThreadName.GetCharArray().GetData(), Viewport, Viewport->GetBackBuffer_RHIThread(), Context.GetSingleDeviceContext(0)->BaseCommandList().GetNoRefCount() )
910 Объявляет — const bool bNativelyPresented = Viewport->EndRendering(Context, PresentArgs);
912 Если ((bNativelyPresented || GUseSubmissionThreadPresent) || (PresentArgs.bPresent == false))
914   Объявляет — FRenderThreadIdleScope Scope(ERenderThreadIdleTypes::WaitingForAllOtherSleep);
915   Объявляет — static const auto CFinishFrameVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FinishCurrentFrame"));
917   Объявляет — int32 FinishCurrentFrame = CFinishFrameVar->GetValueOnRenderThread();
919   Если (FinishCurrentFrame == 0)
922     Вызывает Viewport->WaitForFrameEventCompletion()
923     Вызывает Viewport->IssueFrameEvent()
925   Иначе
925     Если (FinishCurrentFrame > 0)
928       Вызывает Viewport->IssueFrameEvent()
929       Вызывает Viewport->WaitForFrameEventCompletion()
931     Иначе
931       Если (FinishCurrentFrame < 0)
```

<a id="sym-1269833"></a>

## FD3D12DynamicRHI::RHIGetViewportNextPresentGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 956 · function

```
uint32 FD3D12DynamicRHI::RHIGetViewportNextPresentGPUIndex(FRHIViewport * ViewportRHI)
```

AST · строки 956–969

```
958 Вызывает check(IsInRenderingThread())
960 Ветка препроцессора — #if WITH_MGPU
961   Объявляет — const FD3D12Viewport* Viewport = FD3D12DynamicRHI::ResourceCast(ViewportRHI);
962   Если (Viewport)
964     Возвращает Viewport->GetNextPresentGPUIndex()
968 Возвращает 0
```

<a id="sym-1269834"></a>

## FD3D12DynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 971 · function

```
FTextureRHIRef FD3D12DynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * ViewportRHI)
```

AST · строки 971–987

```
973 Вызывает check(IsInRenderingThread())
975 Объявляет — const FD3D12Viewport* const Viewport = FD3D12DynamicRHI::ResourceCast(ViewportRHI);
977 Объявляет — FRHITexture* SelectedBackBuffer = Viewport->GetBackBuffer_RenderThread();
978 Ветка препроцессора — #if !UE_BUILD_SHIPPING
979   Если (RHIConsoleVariables::LogViewportEvents)
981     Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
982     Вызывает UE_LOGF(LogD3D12RHI, Log, "Thread %ls: RHIGetViewportBackBuffer (Viewport %#016llx: BackBuffer %#016llx)", ThreadName.GetCharArray().GetData(), Viewport, SelectedBackBuffer)
986 Возвращает SelectedBackBuffer
```

<a id="sym-1269835"></a>

## FD3D12Viewport::SyncToSubmissionThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 989 · function

```
void FD3D12Viewport::SyncToSubmissionThread(FD3D12CommandContextBase & ContextBase)
```

AST · строки 989–1002

```
992 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
994   Объявляет — FD3D12CommandContext& Context = *ContextBase.GetSingleDeviceContext(GPUIndex);
996   Вызывает Context.FlushResourceBarriers()
1000   Вызывает Context.FlushCommands(ED3D12FlushFlags::WaitForSubmission)
```

<a id="sym-1269836"></a>

## FD3D12Viewport::CheckSwapChain

Source/Runtime/D3D12RHI/Private/D3D12Viewport.cpp, строка 1004 · function

```
bool FD3D12Viewport::CheckSwapChain()
```

AST · строки 1004–1035

```
1006 Ветка препроцессора — #if PLATFORM_WINDOWS
1008   Если (bIsValid && SwapChain1.IsValid())
1011     Объявляет — BOOL bSwapChainFullscreenState;
1012     Объявляет — TRefCountPtr<IDXGIOutput> SwapChainOutput;
1013     Вызывает SwapChain1->GetFullscreenState(&bSwapChainFullscreenState, SwapChainOutput.GetInitReference())
1015     Если ((!!bSwapChainFullscreenState) != bIsFullscreen)
1017       Записывает в bFullscreenLost значение true
1018       Записывает в bIsValid значение false
1022   Если (!bIsValid)
1024     Ветка препроцессора — #if WITH_MGPU
1027       Объявляет — FScopeLock Lock(&ExpectedBackBufferIndexLock);
1028       Вызывает SetBackBufferIndex_RenderThread((ExpectedBackBufferIndex_RenderThread == 0) ? NumBackBuffers - 1 : ExpectedBackBufferIndex_RenderThread - 1)
1030     Возвращает false
1034 Возвращает true
```

<a id="sym-1269837"></a>

## FD3D12Viewport::FD3D12Viewport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 33 · prototype

```
FD3D12Viewport::FD3D12Viewport(class FD3D12Adapter * InParent,HWND InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InPixelFormat,uint32 InNumBackBuffers)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270089)

<a id="sym-1269838"></a>

## FD3D12Viewport::Init

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 35 · prototype

```
void FD3D12Viewport::Init()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270090)

<a id="sym-1269839"></a>

## FD3D12Viewport::~FD3D12Viewport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 37 · prototype

```
FD3D12Viewport::~FD3D12Viewport()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269805)

<a id="sym-1269840"></a>

## FD3D12Viewport::Resize

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 39 · prototype

```
void FD3D12Viewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269808)

<a id="sym-1269841"></a>

## FD3D12Viewport::ConditionalResetSwapChain

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 46 · prototype

```
void FD3D12Viewport::ConditionalResetSwapChain(bool bIgnoreFocus)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270093)

Комментарий исходника

```
If the swap chain has been invalidated by DXGI, resets the swap chain to the expected state; otherwise, does nothing.
Called once/frame by the game thread on all viewports.
@param bIgnoreFocus - Whether the reset should happen regardless of whether the window is focused.
```

<a id="sym-1269842"></a>

## FD3D12Viewport::SchedulePresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 51 · prototype

```
bool FD3D12Viewport::SchedulePresent(class FD3D12CommandContextBase * BaseContext,const FRHIPresentArgs & InPresentArgs)
```

Комментарий исходника

```
Schedule Present from the RHI Thread to the Submission Thread
Returns true if Present was correctly setup.
```

<a id="sym-1269843"></a>

## FD3D12Viewport::PresentOnSubmissionThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 55 · prototype

```
void FD3D12Viewport::PresentOnSubmissionThread(FD3D12PresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269822)

Комментарий исходника

```
Presents the swap chain on the Submission Thread
```

<a id="sym-1269844"></a>

## FD3D12Viewport::WaitForLastPresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 59 · prototype

```
void FD3D12Viewport::WaitForLastPresent() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269823)

Комментарий исходника

```
Wait for the last Present to be called from the Submission Thread
```

<a id="sym-1269845"></a>

## FD3D12Viewport::EndRendering

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 68 · prototype

```
bool FD3D12Viewport::EndRendering(class FD3D12CommandContextBase & Context,const FRHIPresentArgs & InPresentArgs)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269824)

Комментарий исходника

```
Presents the swap chain.
Returns true if Present was done by Engine.
```

<a id="sym-1269846"></a>

## FD3D12Viewport::GetSizeXY

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 71 · function

```
FIntPoint FD3D12Viewport::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами SizeX, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FIntPoint(SizeX, SizeY)
```

<a id="sym-1269847"></a>

## FD3D12Viewport::GetBackBuffer_RenderThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 76 · function

```
FD3D12Texture * FD3D12Viewport::GetBackBuffer_RenderThread() const
```

AST · строки 76–85

```
78 Вызывает check(IsInRenderingThread())
79 Ветка препроцессора — #if D3D12RHI_USE_DUMMY_BACKBUFFER
80   Возвращает DummyBackBuffer_RenderThread
81   Ветка препроцессора — #else
82     Вызывает checkSlow(CurrentBackBuffer_RenderThread)
83     Возвращает CurrentBackBuffer_RenderThread->Texture
```

<a id="sym-1269848"></a>

## FD3D12Viewport::GetBackBuffer_RHIThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 87 · prototype

```
FD3D12Texture * FD3D12Viewport::GetBackBuffer_RHIThread(bool bWaitForLastPresent=true) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 455](symbols-1270.md#sym-1269811) · [строка 460](symbols-1270.md#sym-1269812)

<a id="sym-1269849"></a>

## FD3D12Viewport::GetSDRBackBuffer_RHIThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 89 · function

```
FD3D12Texture * FD3D12Viewport::GetSDRBackBuffer_RHIThread(bool bWaitForLastPresent=true) const
```

AST · строки 89–104

```
91 Если (bWaitForLastPresent)
93   Вызывает WaitForLastPresent()
96 Ветка препроцессора — #if D3D12RHI_USE_SDR_BACKBUFFER
97   Если (PixelFormat != SDRPixelFormat)
99     Возвращает CurrentBackBuffer_RHIThread->TextureSDR
103 Возвращает CurrentBackBuffer_RHIThread->Texture
```

<a id="sym-1269850"></a>

## FD3D12Viewport::GetOptionalSDRBackBuffer

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 107 · function

```
FRHITexture * FD3D12Viewport::GetOptionalSDRBackBuffer(FRHITexture * BackBufferTex) const
```

AST · строки 107–118

```
109 Перебор — for (const FBackBufferData& CurBackBuffer : BackBuffers)
111   Если ( (FRHITexture*)CurBackBuffer.Texture.GetReference() == BackBufferTex)
113     Возвращает (FRHITexture*)CurBackBuffer.TextureSDR.GetReference()
117 Возвращает nullptr
```

<a id="sym-1269851"></a>

## FD3D12Viewport::GetNextPresentGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 123 · function

```
uint32 FD3D12Viewport::GetNextPresentGPUIndex() const
```

AST · строки 123–127

```
125 Объявляет — FScopeLock Lock(&ExpectedBackBufferIndexLock);
126 Возвращает BackBuffers[ExpectedBackBufferIndex_RenderThread].GPUIndex
```

<a id="sym-1269852"></a>

## FD3D12Viewport::WaitForFrameEventCompletion

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 130 · prototype

```
void FD3D12Viewport::WaitForFrameEventCompletion()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269825)

<a id="sym-1269853"></a>

## FD3D12Viewport::IssueFrameEvent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 131 · prototype

```
void FD3D12Viewport::IssueFrameEvent()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269826)

<a id="sym-1269854"></a>

## FD3D12Viewport::GetNativeSwapChain

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 134 · prototype

```
void * FD3D12Viewport::GetNativeSwapChain() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269810)

<a id="sym-1269855"></a>

## FD3D12Viewport::GetNativeBackBufferTexture

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 137 · prototype

```
void * FD3D12Viewport::GetNativeBackBufferTexture() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269811)

<a id="sym-1269856"></a>

## FD3D12Viewport::GetNativeBackBufferRT

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 138 · prototype

```
void * FD3D12Viewport::GetNativeBackBufferRT() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269812)

<a id="sym-1269857"></a>

## FD3D12Viewport::SetCustomPresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 140 · prototype

```
void FD3D12Viewport::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269813)

<a id="sym-1269858"></a>

## FD3D12Viewport::GetCustomPresent

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 141 · prototype

```
FRHICustomPresent * FD3D12Viewport::GetCustomPresent() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269814)

<a id="sym-1269859"></a>

## FD3D12Viewport::GetNativeWindow

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 143 · function

```
void * FD3D12Viewport::GetNativeWindow(void ** AddParam=nullptr) const
```

AST · строки 143–143

```
143 Возвращает (void*)WindowHandle
```

<a id="sym-1269860"></a>

## FD3D12Viewport::GetNumBackBuffers

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 145 · function

```
uint32 FD3D12Viewport::GetNumBackBuffers() const
```

AST · строки 145–145

```
145 Возвращает NumBackBuffers
```

<a id="sym-1269861"></a>

## FD3D12Viewport::IsFullscreen

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 147 · function

```
const bool FD3D12Viewport::IsFullscreen() const
```

AST · строки 147–147

```
147 Возвращает bIsFullscreen
```

<a id="sym-1269862"></a>

## FD3D12Viewport::CurrentOutputSupportsHDR

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 150 · prototype

```
bool FD3D12Viewport::CurrentOutputSupportsHDR() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270101)

Комментарий исходника

```
Query the swap chain's current connected output for HDR support.
```

<a id="sym-1269863"></a>

## FD3D12Viewport::AdvanceExpectedBackBufferIndex_RenderThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 153 · prototype

```
void FD3D12Viewport::AdvanceExpectedBackBufferIndex_RenderThread(bool bPresent)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269815)

Комментарий исходника

```
Advance and get the next present GPU index
```

<a id="sym-1269864"></a>

## FD3D12Viewport::OnResumeRendering

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 155 · prototype

```
void FD3D12Viewport::OnResumeRendering()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270105)

<a id="sym-1269865"></a>

## FD3D12Viewport::OnSuspendRendering

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 156 · prototype

```
void FD3D12Viewport::OnSuspendRendering()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270106)

<a id="sym-1269866"></a>

## FD3D12Viewport::PresentedLastFrame

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 158 · function

```
bool FD3D12Viewport::PresentedLastFrame()
```

AST · строки 158–158

```
158 Возвращает bLastFramePresented
```

<a id="sym-1269867"></a>

## FD3D12Viewport::IsPresentAllowed

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 161 · prototype

```
bool FD3D12Viewport::IsPresentAllowed()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270107)

<a id="sym-1269868"></a>

## FD3D12Viewport::CheckSwapChain

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 162 · prototype

```
bool FD3D12Viewport::CheckSwapChain()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269836)

<a id="sym-1269869"></a>

## FD3D12Viewport::SyncToSubmissionThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 163 · prototype

```
void FD3D12Viewport::SyncToSubmissionThread(FD3D12CommandContextBase & ContextBase)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269835)

<a id="sym-1269870"></a>

## FD3D12Viewport::GetStateString

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 165 · prototype

```
FString FD3D12Viewport::GetStateString()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269816)

<a id="sym-1269871"></a>

## FD3D12Viewport::CreateDummyBackBufferTextures

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 168 · prototype

```
FD3D12Texture * FD3D12Viewport::CreateDummyBackBufferTextures(FD3D12Adapter * InAdapter,EPixelFormat InPixelFormat,uint32 InSizeX,uint32 InSizeY)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270094)

<a id="sym-1269872"></a>

## FD3D12Viewport::PresentChecked

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 174 · prototype

```
void FD3D12Viewport::PresentChecked(int32 SyncInterval)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269818)

Комментарий исходника

```
Presents the swap chain checking the return result.
```

<a id="sym-1269873"></a>

## FD3D12Viewport::PresentInternal

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 180 · prototype

```
HRESULT FD3D12Viewport::PresentInternal(int32 SyncInterval)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270098)

Комментарий исходника

```
Presents the backbuffer to the viewport window.
Returns the HRESULT for the call.
```

<a id="sym-1269874"></a>

## FD3D12Viewport::ResizeInternal

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 182 · prototype

```
void FD3D12Viewport::ResizeInternal()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270096)

<a id="sym-1269875"></a>

## FD3D12Viewport::FinalDestroyInternal

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 183 · prototype

```
void FD3D12Viewport::FinalDestroyInternal()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270091)

<a id="sym-1269876"></a>

## FD3D12Viewport::ClearPresentQueue

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 184 · prototype

```
void FD3D12Viewport::ClearPresentQueue()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270092)

<a id="sym-1269877"></a>

## FD3D12Viewport::InitializeBackBufferArrays

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 187 · prototype

```
void FD3D12Viewport::InitializeBackBufferArrays()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269807)

Комментарий исходника

```
Determine how deep the swapchain should be
```

<a id="sym-1269878"></a>

## FD3D12Viewport::CheckHDRSupport

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 190 · prototype

```
bool FD3D12Viewport::CheckHDRSupport()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269827)

Комментарий исходника

```
See if HDR can be enabled or not based on RHI support and current engine settings.
```

<a id="sym-1269879"></a>

## FD3D12Viewport::EnableHDR

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 193 · prototype

```
void FD3D12Viewport::EnableHDR()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270099)

Комментарий исходника

```
Enable HDR meta data transmission and set the necessary color space.
```

<a id="sym-1269880"></a>

## FD3D12Viewport::ShutdownHDR

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 196 · prototype

```
void FD3D12Viewport::ShutdownHDR()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270100)

Комментарий исходника

```
Disable HDR meta data transmission and set the necessary color space.
```

<a id="sym-1269881"></a>

## FD3D12Viewport::EnsureColorSpace

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 200 · prototype

```
void FD3D12Viewport::EnsureColorSpace(DXGI_COLOR_SPACE_TYPE NewColorSpace)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270103)

Комментарий исходника

```
Ensure the correct color space is set on the swap chain
```

<a id="sym-1269882"></a>

## FD3D12Viewport::EnsureColorSpace

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 203 · prototype

```
void FD3D12Viewport::EnsureColorSpace(EDisplayColorGamut DisplayGamut,EDisplayOutputFormat OutputDevice)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270104)

Комментарий исходника

```
Ensure the correct color space is set on the swap chain
```

<a id="sym-1269883"></a>

## FD3D12Viewport::SetBackBufferIndex_RHIThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 206 · function

```
void FD3D12Viewport::SetBackBufferIndex_RHIThread(uint32 Index)
```

AST · строки 206–210

```
208 Записывает в CurrentBackBufferIndex_RHIThread значение Index % NumBackBuffers
209 Записывает в CurrentBackBuffer_RHIThread значение &BackBuffers[CurrentBackBufferIndex_RHIThread]
```

<a id="sym-1269884"></a>

## FD3D12Viewport::SetBackBufferIndex_RenderThread

Source/Runtime/D3D12RHI/Private/D3D12Viewport.h, строка 212 · function

```
void FD3D12Viewport::SetBackBufferIndex_RenderThread(uint32 Index)
```

AST · строки 212–216

```
214 Записывает в ExpectedBackBufferIndex_RenderThread значение Index % NumBackBuffers
215 Записывает в CurrentBackBuffer_RenderThread значение &BackBuffers[ExpectedBackBufferIndex_RenderThread]
```

<a id="sym-1269885"></a>

## FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 24 · function

```
FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState(FD3D12Device * Device,const FWorkGraphPipelineStateInitializer & Initializer)
```

AST · строки 24–310

```
25 Инициализирует — : Device(Device)
27 Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS
29   Записывает в RootArgStrideInBytes значение 0
32   Объявляет — ID3D12RootSignature* GlobalRootSignature = nullptr;
33   Объявляет — const int32 RootShaderIndex = Initializer.GetRootShaderIndex();
34   Если (RootShaderIndex != -1)
36     Если (Initializer.GetShaderTable().IsValidIndex(RootShaderIndex))
38       Объявляет — FRHIWorkGraphShader* Shader = Initializer.GetShaderTable()[RootShaderIndex];
39       Если (Shader != nullptr && Shader->GetFrequency() == SF_WorkGraphRoot)
41         Записывает в GlobalRootSignature значение FD3D12DynamicRHI::ResourceCast(Shader)->RootSignature->GetRootSignature()
45   Если (GlobalRootSignature == nullptr)
47     Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
48     Объявляет — FRHIShaderBindingLayout ShaderBindingLayout;
49     Записывает в GlobalRootSignature значение Adapter->GetGlobalWorkGraphRootSignature(ShaderBindingLayout)->GetRootSignature()
51   Записывает в RootSignature значение GlobalRootSignature
53   Объявляет — CD3DX12_STATE_OBJECT_DESC StateObjectDesc(D3D12_STATE_OBJECT_TYPE_EXECUTABLE);
55   Объявляет — CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT* GlobalRootSignatureSubobject = StateObjectDesc.CreateSubobject<CD3DX12_GLOBAL_ROOT_SIGNATURE_SUBOBJECT>();
56   Вызывает GlobalRootSignatureSubobject->SetRootSignature(RootSignature)
58   Объявляет — CD3DX12_WORK_GRAPH_SUBOBJECT* WorkGraphSubobject = StateObjectDesc.CreateSubobject<CD3DX12_WORK_GRAPH_SUBOBJECT>();
59   Объявляет — TCHAR const* ProgramName = Initializer.GetProgramName().IsEmpty() ? TEXT("WorkGraphProgram") : *Initializer.GetProgramName();
60   Вызывает WorkGraphSubobject->SetProgramName(ProgramName)
62   Объявляет — D3D12_NODE_ID EntryPoint;
64   Объявляет — FD3D12WorkGraphShader* EntryShader = FD3D12DynamicRHI::ResourceCast(Initializer.GetShaderTable()[0]);
65   Записывает в EntryPoint.Name значение *EntryShader->EntryPoint
66   Записывает в EntryPoint.ArrayIndex значение 0
68   Вызывает WorkGraphSubobject->AddEntrypoint(EntryPoint)
71   Объявляет — const int32 ShaderTableNum = Initializer.GetShaderTable().Num();
72   Цикл — for (int32 Index = 0; Index < ShaderTableNum; ++Index)
74     Объявляет — FD3D12WorkGraphShader* NodeShader = FD3D12DynamicRHI::ResourceCast(Initializer.GetShaderTable()[Index]);
75     Объявляет — static const FString EmptyString;
76     Объявляет — FString const& ExportName = NodeShader == nullptr ? EmptyString : NodeShader->EntryPoint;
77     Объявляет — const int32 NodeNameIndex = Initializer.GetNameTable().IndexOfByPredicate([ExportName](FWorkGraphPipelineStateInitializer::FNameMap const& NameMap) { return NameMap.ExportName == ExportName; });
82     Если (NodeNameIndex != INDEX_NONE)
84       Объявляет — FString const& NodeName = Initializer.GetNameTable()[NodeNameIndex].NodeName;
85       Объявляет — const uint32 NodeArrayIndex = (NodeCountPerName.FindOrAdd(NodeName))++;
87       Если (NodeShader != nullptr)
89         Объявляет — const FString NodePathName = FString::Printf(TEXT("%s_%d"), *NodeName, NodeArrayIndex);
91         Объявляет — CD3DX12_DXIL_LIBRARY_SUBOBJECT* Lib = StateObjectDesc.CreateSubobject<CD3DX12_DXIL_LIBRARY_SUBOBJECT>();
92         Объявляет — D3D12_SHADER_BYTECODE LibCode = NodeShader->GetShaderBytecode();
94         Вызывает Lib->SetDXILLibrary(&LibCode)
95         Вызывает Lib->DefineExport(*NodePathName, *NodeShader->EntryPoint)
97         Объявляет — CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT* LocalRootSignature = StateObjectDesc.CreateSubobject<CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT>();
98         Вызывает LocalRootSignature->SetRootSignature(NodeShader->RootSignature->GetRootSignature())
99         Объявляет — CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT* AssociationSubobject = StateObjectDesc.CreateSubobject<CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT>();
100         Вызывает AssociationSubobject->SetSubobjectToAssociate(*LocalRootSignature)
101         Вызывает AssociationSubobject->AddExport(*NodePathName)
103         Объявляет — CD3DX12_COMMON_COMPUTE_NODE_OVERRIDES* Override = WorkGraphSubobject->CreateCommonComputeNodeOverrides(*NodePathName);
104         Вызывает Override->NewName(D3D12_NODE_ID{ *NodeName, NodeArrayIndex })
106         Объявляет — const int32 LocalRootArgumentsTableIndex = RootArgOffsets.Num();
107         Вызывает RootArgOffsets.Add(LocalRootArgumentsTableIndex)
108         Вызывает Override->LocalRootArgumentsTableIndex(LocalRootArgumentsTableIndex)
110         Записывает в RootArgStrideInBytes значение FMath::Max(RootArgStrideInBytes, NodeShader->RootSignature->GetTotalRootSignatureSizeInBytes())
115   Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS_GRAPHICS
118     Объявляет — const int32 PSOTableNum = Initializer.GetGraphicsPSOTable().Num();
119     Если (PSOTableNum > 0)
121       Объявляет — CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT* ConfigSubobject = StateObjectDesc.CreateSubobject<CD3DX12_STATE_OBJECT_CONFIG_SUBOBJECT>();
122       Вызывает ConfigSubobject->SetFlags(D3D12_STATE_OBJECT_FLAG_WORK_GRAPHS_USE_GRAPHICS_STATE_FOR_GLOBAL_ROOT_SIGNATURE)
125     Цикл — for (int32 Index = 0; Index < PSOTableNum; ++Index)
127       Объявляет — FGraphicsPipelineStateInitializer const* NodePSO = Initializer.GetGraphicsPSOTable()[Index];
128       Объявляет — FRHIWorkGraphShader* MeshShader = NodePSO == nullptr ? nullptr : NodePSO->BoundShaderState.GetWorkGraphShader();
129       Объявляет — FRHIPixelShader* PixelShader = NodePSO == nullptr ? nullptr : NodePSO->BoundShaderState.GetPixelShader();
131       Объявляет — static const FString EmptyString;
132       Объявляет — FString const& ExportName = MeshShader == nullptr ? EmptyString : FD3D12DynamicRHI::ResourceCast(MeshShader)->EntryPoint;
133       Объявляет — const int32 NodeNameIndex = Initializer.GetNameTable().IndexOfByPredicate([ExportName](FWorkGraphPipelineStateInitializer::FNameMap const& NameMap) { return NameMap.ExportName == ExportName; });
138       Если (NodeNameIndex == INDEX_NONE)
140         Переходит к следующей итерации — continue;
143       Объявляет — FString const& NodeName = Initializer.GetNameTable()[NodeNameIndex].NodeName;
144       Объявляет — const uint32 NodeArrayIndex = (NodeCountPerName.FindOrAdd(NodeName))++;
146       Если (MeshShader == nullptr || PixelShader == nullptr)
148         Переходит к следующей итерации — continue;
151       Объявляет — const FString NodePathName = FString::Printf(TEXT("%s_%d"), *NodeName, NodeArrayIndex);
152       Объявляет — FString MeshShaderName = FString::Printf(TEXT("MeshShader_%d"), NodeArrayIndex);
153       Объявляет — FString PixelShaderName = FString::Printf(TEXT("PixelShader_%d"), NodeArrayIndex);
155       Объявляет — FD3D12RootSignature const* LocalRootSignature = Device->GetParentAdapter()->GetWorkGraphGraphicsRootSignature(NodePSO->BoundShaderState);
156       Объявляет — CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT* LocalRootSignatureSubobject = StateObjectDesc.CreateSubobject<CD3DX12_LOCAL_ROOT_SIGNATURE_SUBOBJECT>();
157       Вызывает LocalRootSignatureSubobject->SetRootSignature(LocalRootSignature->GetRootSignature())
158       Записывает в RootArgStrideInBytes значение FMath::Max(RootArgStrideInBytes, LocalRootSignature->GetTotalRootSignatureSizeInBytes())
161       Объявляет — FD3D12WorkGraphShader* D3D12Shader = FD3D12DynamicRHI::ResourceCast(MeshShader);
163       Объявляет — CD3DX12_DXIL_LIBRARY_SUBOBJECT* LibrarySubobject = StateObjectDesc.CreateSubobject<CD3DX12_DXIL_LIBRARY_SUBOBJECT>();
164       Объявляет — CD3DX12_SHADER_BYTECODE ByteCode(D3D12Shader->Code.GetData(), D3D12Shader->Code.Num());
165       Вызывает LibrarySubobject->SetDXILLibrary(&ByteCode)
166       Вызывает LibrarySubobject->DefineExport(*MeshShaderName, *D3D12Shader->EntryPoint)
168       Объявляет — CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT* ExportAssociationSubobject = StateObjectDesc.CreateSubobject<CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT>();
169       Вызывает ExportAssociationSubobject->SetSubobjectToAssociate(*LocalRootSignatureSubobject)
170       Вызывает ExportAssociationSubobject->AddExport(*MeshShaderName)
173       Объявляет — FD3D12PixelShader* D3D12Shader = FD3D12DynamicRHI::ResourceCast(PixelShader);
175       Объявляет — CD3DX12_DXIL_LIBRARY_SUBOBJECT* LibrarySubobject = StateObjectDesc.CreateSubobject<CD3DX12_DXIL_LIBRARY_SUBOBJECT>();
176       Объявляет — CD3DX12_SHADER_BYTECODE ByteCode(D3D12Shader->Code.GetData(), D3D12Shader->Code.Num());
177       Вызывает LibrarySubobject->SetDXILLibrary(&ByteCode)
178       Вызывает LibrarySubobject->DefineExport(*PixelShaderName, *D3D12Shader->EntryPoint)
180       Объявляет — CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT* ExportAssociationSubobject = StateObjectDesc.CreateSubobject<CD3DX12_SUBOBJECT_TO_EXPORTS_ASSOCIATION_SUBOBJECT>();
181       Вызывает ExportAssociationSubobject->SetSubobjectToAssociate(*LocalRootSignatureSubobject)
182       Вызывает ExportAssociationSubobject->AddExport(*PixelShaderName)
185       Объявляет — TArray<CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE*, TInlineAllocator<8>> StateSubobjects;
187       Объявляет — CD3DX12_PRIMITIVE_TOPOLOGY_SUBOBJECT* PrimitiveTopologyState = StateObjectDesc.CreateSubobject<CD3DX12_PRIMITIVE_TOPOLOGY_SUBOBJECT>();
188       Объявляет — const EPrimitiveType PrimitiveType = NodePSO->PrimitiveType;
189       Вызывает PrimitiveTopologyState->SetPrimitiveTopologyType(D3D12PrimitiveTypeToTopologyType(TranslatePrimitiveType(PrimitiveType)))
191       Объявляет — FD3D12RasterizerState* D3D12RasterizerState = FD3D12DynamicRHI::ResourceCast(NodePSO->RasterizerState);
192       Объявляет — CD3DX12_RASTERIZER_SUBOBJECT* RasterizerSubobject = StateObjectDesc.CreateSubobject<CD3DX12_RASTERIZER_SUBOBJECT>();
193       Вызывает RasterizerSubobject->SetFrontCounterClockwise(D3D12RasterizerState->Desc.FrontCounterClockwise)
194       Вызывает RasterizerSubobject->SetFillMode(D3D12RasterizerState->Desc.FillMode)
195       Вызывает RasterizerSubobject->SetCullMode(D3D12RasterizerState->Desc.CullMode)
196       Вызывает StateSubobjects.Add(RasterizerSubobject)
198       Объявляет — FD3D12DepthStencilState* D3D12DepthStencilState = FD3D12DynamicRHI::ResourceCast(NodePSO->DepthStencilState);
199       Объявляет — CD3DX12_DEPTH_STENCIL_SUBOBJECT* DepthStencilSubobject = StateObjectDesc.CreateSubobject<CD3DX12_DEPTH_STENCIL_SUBOBJECT>();
200       Вызывает DepthStencilSubobject->SetDepthEnable(D3D12DepthStencilState->Desc.DepthEnable)
201       Вызывает DepthStencilSubobject->SetDepthFunc(D3D12DepthStencilState->Desc.DepthFunc)
202       Вызывает DepthStencilSubobject->SetDepthWriteMask(D3D12DepthStencilState->Desc.DepthWriteMask)
203       Вызывает DepthStencilSubobject->SetStencilEnable(D3D12DepthStencilState->Desc.StencilEnable)
204       Вызывает DepthStencilSubobject->SetStencilReadMask(D3D12DepthStencilState->Desc.StencilReadMask)
205       Вызывает DepthStencilSubobject->SetStencilWriteMask(D3D12DepthStencilState->Desc.StencilWriteMask)
206       Вызывает StateSubobjects.Add(DepthStencilSubobject)
208       Если (NodePSO->DepthStencilTargetFormat != PF_Unknown)
210         Объявляет — CD3DX12_DEPTH_STENCIL_FORMAT_SUBOBJECT* DepthStencilFormatSubobject = StateObjectDesc.CreateSubobject<CD3DX12_DEPTH_STENCIL_FORMAT_SUBOBJECT>();
211         Вызывает DepthStencilFormatSubobject->SetDepthStencilFormat((DXGI_FORMAT)GPixelFormats[NodePSO->DepthStencilTargetFormat].PlatformFormat)
212         Вызывает StateSubobjects.Add(DepthStencilFormatSubobject)
215       Объявляет — CD3DX12_RENDER_TARGET_FORMATS_SUBOBJECT* RenderTargetFormatSubobject = StateObjectDesc.CreateSubobject<CD3DX12_RENDER_TARGET_FORMATS_SUBOBJECT>();
216       Объявляет — const int32 NumRenderTargets = NodePSO->ComputeNumValidRenderTargets();
217       Вызывает RenderTargetFormatSubobject->SetNumRenderTargets(NumRenderTargets)
218       Если (NumRenderTargets > 0)
220         Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < NumRenderTargets; ++RenderTargetIndex)
222           Вызывает RenderTargetFormatSubobject->SetRenderTargetFormat(RenderTargetIndex, (DXGI_FORMAT)GPixelFormats[NodePSO->RenderTargetFormats[RenderTargetIndex]].PlatformFormat)
225       Вызывает StateSubobjects.Add(RenderTargetFormatSubobject)
227       Объявляет — CD3DX12_GENERIC_PROGRAM_SUBOBJECT* ProgramSubobject = StateObjectDesc.CreateSubobject<CD3DX12_GENERIC_PROGRAM_SUBOBJECT>();
228       Вызывает ProgramSubobject->SetProgramName(*NodePathName)
229       Вызывает ProgramSubobject->AddExport(*MeshShaderName)
230       Вызывает ProgramSubobject->AddExport(*PixelShaderName)
231       Перебор — for (CD3DX12_STATE_OBJECT_DESC::SUBOBJECT_HELPER_BASE* StateSubobject : StateSubobjects)
233         Вызывает ProgramSubobject->AddSubobject(*StateSubobject)
235       Вызывает ProgramSubobject->Finalize()
237       Объявляет — CD3DX12_MESH_LAUNCH_NODE_OVERRIDES* NodeOverrides = WorkGraphSubobject->CreateMeshLaunchNodeOverrides(*NodePathName);
238       Вызывает NodeOverrides->NewName(D3D12_NODE_ID{ *NodeName, NodeArrayIndex })
239       Вызывает NodeOverrides->MaxInputRecordsPerGraphEntryRecord(1, false)
241       Объявляет — const int32 LocalRootArgumentsTableIndex = RootArgOffsets.Num();
242       Вызывает RootArgOffsets.Add(LocalRootArgumentsTableIndex)
243       Вызывает NodeOverrides->LocalRootArgumentsTableIndex(LocalRootArgumentsTableIndex)
248   Записывает в RootArgStrideInBytes значение ((RootArgStrideInBytes + 15) & ~15)
249   Записывает в MaxRootArgOffset значение RootArgOffsets.Last()
251   Ветка препроцессора — #if UE_D3D12_SDK_VERSION < 616
252     Вызывает WorkGraphSubobject->Finalize()
255   Объявляет — ID3D12Device9* Device9 = (ID3D12Device9*)Device->GetDevice();
256   Объявляет — HRESULT HResult = Device9->CreateStateObject(StateObjectDesc, IID_PPV_ARGS(StateObject.GetInitReference()));
257   Вызывает checkf(SUCCEEDED(HResult), TEXT("Failed to create work graph state object. Result=%08x"), uint32(HResult))
259   Объявляет — TRefCountPtr<ID3D12StateObjectProperties1> PipelineProperties;
260   Записывает в HResult значение StateObject->QueryInterface(IID_PPV_ARGS(PipelineProperties.GetInitReference()))
261   Вызывает checkf(SUCCEEDED(HResult), TEXT("Failed to query pipeline properties from the work graph pipeline state object. Result=%08x"), uint32(HResult))
263   Записывает в ProgramIdentifier значение PipelineProperties->GetProgramIdentifier(ProgramName)
265   Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS_GRAPHICS
266     Объявляет — TRefCountPtr<ID3D12WorkGraphProperties1> WorkGraphProperties;
267     Ветка препроцессора — #else
268       Объявляет — TRefCountPtr<ID3D12WorkGraphProperties> WorkGraphProperties;
271   Записывает в HResult значение StateObject->QueryInterface(IID_PPV_ARGS(WorkGraphProperties.GetInitReference()))
272   Вызывает checkf(SUCCEEDED(HResult), TEXT("Failed to query work graph properties from the work graph pipeline state object. Result=%08x"), uint32(HResult))
274   Объявляет — UINT WorkGraphIndex = WorkGraphProperties->GetWorkGraphIndex(ProgramName);
275   Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS_GRAPHICS
276     Вызывает WorkGraphProperties->SetMaximumInputRecords(WorkGraphIndex, 1, 1)
278   Объявляет — D3D12_WORK_GRAPH_MEMORY_REQUIREMENTS MemoryRequirements = {};
279   Вызывает WorkGraphProperties->GetWorkGraphMemoryRequirements(WorkGraphIndex, &MemoryRequirements)
281   Объявляет — ID3D12Resource* BackingMemoryBufferResource = nullptr;
283   Объявляет — CD3DX12_RESOURCE_DESC BufferDesc = CD3DX12_RESOURCE_DESC::Buffer(MemoryRequirements.MaxSizeInBytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, 65536ull);
284   Объявляет — CD3DX12_HEAP_PROPERTIES HeapProperties(D3D12_HEAP_TYPE_DEFAULT);
286   Записывает в HResult значение Device->GetDevice()->CreateCommittedResource( //TODO: don't use raw device? &HeapProperties, D3D12_HEAP_FLAG_NONE, &BufferDesc, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, NULL, __uuidof(ID3D12Resource), (void**)&BackingMemoryBufferResource)
294   Вызывает checkf(SUCCEEDED(HResult), TEXT("Failed to allocate backing memory for work graph. Result=%08x"), uint32(HResult))
296   Записывает в BackingMemoryAddressRange.StartAddress значение BackingMemoryBufferResource->GetGPUVirtualAddress()
297   Записывает в BackingMemoryAddressRange.SizeInBytes значение MemoryRequirements.MaxSizeInBytes
299   Ветка препроцессора — #if NV_AFTERMATH
300     Если (UE::RHICore::Nvidia::Aftermath::IsShaderRegistrationEnabled())
303       Перебор — for (FRHIWorkGraphShader* Shader : Initializer.GetShaderTable())
305         Вызывает Shaders.Add(TRefCountPtr<FRHIShader>(Shader))
```

<a id="sym-1269886"></a>

## FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState::__anonc8d296760102

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 78 · function

```
FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState::__anonc8d296760102(FWorkGraphPipelineStateInitializer::FNameMap const& NameMap)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [ExportName]
79 Возвращает NameMap.ExportName == ExportName
```

<a id="sym-1269887"></a>

## FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState::__anonc8d296760202

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 134 · function

```
FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState::__anonc8d296760202(FWorkGraphPipelineStateInitializer::FNameMap const& NameMap)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [ExportName]
135 Возвращает NameMap.ExportName == ExportName
```

<a id="sym-1269888"></a>

## FD3D12DynamicRHI::RHICreateWorkGraphPipelineState

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 312 · function

```
FWorkGraphPipelineStateRHIRef FD3D12DynamicRHI::RHICreateWorkGraphPipelineState(const FWorkGraphPipelineStateInitializer & Initializer)
```

AST · строки 312–316

```
314 Объявляет — FD3D12Device* Device = GetAdapter().GetDevice(0);
315 Возвращает new FD3D12WorkGraphPipelineState(Device, Initializer)
```

<a id="sym-1269889"></a>

## FShaderBundleBinderOps::AddResourceTransition

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 330 · function

```
void FShaderBundleBinderOps::AddResourceTransition(FD3D12ShaderResourceView * SRV)
```

AST · строки 330–341

```
332 Если (SRV->GetResource()->RequiresResourceStateTracking())
334   Объявляет — bool bAlreadyInSet = false;
335   Вызывает TransitionViewSet.Add(SRV, &bAlreadyInSet)
336   Если (!bAlreadyInSet)
338     Вызывает TransitionSRVs.Add(SRV)
```

<a id="sym-1269890"></a>

## FShaderBundleBinderOps::AddResourceTransition

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 343 · function

```
void FShaderBundleBinderOps::AddResourceTransition(FD3D12UnorderedAccessView * UAV)
```

AST · строки 343–354

```
345 Если (UAV->GetResource()->RequiresResourceStateTracking())
347   Объявляет — bool bAlreadyInSet = false;
348   Вызывает TransitionViewSet.Add(UAV, &bAlreadyInSet)
349   Если (!bAlreadyInSet)
351     Вызывает TransitionUAVs.Add(UAV)
```

<a id="sym-1269891"></a>

## FShaderBundleBinderOps::AddResourceClear

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 356 · function

```
void FShaderBundleBinderOps::AddResourceClear(FD3D12UnorderedAccessView * UAV)
```

AST · строки 356–364

```
358 Объявляет — bool bAlreadyInSet = false;
359 Вызывает TransitionClearSet.Add(UAV, &bAlreadyInSet)
360 Если (!bAlreadyInSet)
362   Вызывает ClearUAVs.Add(UAV)
```

<a id="sym-1269892"></a>

## FWorkGraphShaderBundleBinder::FWorkGraphShaderBundleBinder

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 392 · function

```
FWorkGraphShaderBundleBinder::FWorkGraphShaderBundleBinder(FD3D12CommandContext & InContext,EShaderFrequency InFrequency,FShaderBundleBinderOps & InBinderOps,FD3D12ShaderData const * ShaderData)
```

AST · строки 392–400

```
393 Инициализирует — : Context(InContext) , BinderOps(InBinderOps) , GPUIndex(InContext.GetGPUIndex()) , Frequency(InFrequency) , bBindlessResources(ShaderData->UsesBindlessResources()) , bBindlessSamplers(ShaderData->UsesBindlessSamplers())
399 Пустое тело функции.
```

<a id="sym-1269893"></a>

## FWorkGraphShaderBundleBinder::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 402 · function

```
void FWorkGraphShaderBundleBinder::SetUAV(FRHIUnorderedAccessView * InUnorderedAccessView,uint32 Index,bool bClearResources=false)
```

AST · строки 402–421

```
404 Объявляет — FD3D12UnorderedAccessView* UAV = FD3D12CommandContext::RetrieveObject<FD3D12UnorderedAccessView_RHI>(InUnorderedAccessView, GPUIndex);
405 Вызывает check(UAV != nullptr)
407 Если (bClearResources)
409   Вызывает BinderOps.AddResourceClear(UAV)
412 Если (!bBindlessResources)
414   Объявляет — FD3D12OfflineDescriptor Descriptor = UAV->GetOfflineCpuHandle();
415   Записывает в LocalUAVs[Index] значение Descriptor
416   Записывает в UAVVersions[Index] значение Descriptor.GetVersion()
417   Обновляет BoundUAVMask операцией |= с 1ull << Index
420 Вызывает BinderOps.AddResourceTransition(UAV)
```

<a id="sym-1269894"></a>

## FWorkGraphShaderBundleBinder::SetSRV

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 423 · function

```
void FWorkGraphShaderBundleBinder::SetSRV(FRHIShaderResourceView * InShaderResourceView,uint32 Index)
```

AST · строки 423–437

```
425 Объявляет — FD3D12ShaderResourceView_RHI* SRV = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(InShaderResourceView, GPUIndex);
426 Вызывает check(SRV != nullptr)
428 Если (!bBindlessResources)
430   Объявляет — FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle();
431   Записывает в LocalSRVs[Index] значение Descriptor
432   Записывает в SRVVersions[Index] значение Descriptor.GetVersion()
433   Обновляет BoundSRVMask операцией |= с 1ull << Index
436 Вызывает BinderOps.AddResourceTransition(SRV)
```

<a id="sym-1269895"></a>

## FWorkGraphShaderBundleBinder::SetTexture

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 439 · function

```
void FWorkGraphShaderBundleBinder::SetTexture(FRHITexture * InTexture,uint32 Index)
```

AST · строки 439–453

```
441 Объявляет — FD3D12ShaderResourceView* SRV = FD3D12CommandContext::RetrieveTexture(InTexture, GPUIndex)->GetShaderResourceView();
442 Вызывает check(SRV != nullptr)
444 Если (!bBindlessResources)
446   Объявляет — FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle();
447   Записывает в LocalSRVs[Index] значение Descriptor
448   Записывает в SRVVersions[Index] значение Descriptor.GetVersion()
449   Обновляет BoundSRVMask операцией |= с 1ull << Index
452 Вызывает BinderOps.AddResourceTransition(SRV)
```

<a id="sym-1269896"></a>

## FWorkGraphShaderBundleBinder::SetSampler

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 455 · function

```
void FWorkGraphShaderBundleBinder::SetSampler(FRHISamplerState * InSampler,uint32 Index)
```

AST · строки 455–467

```
457 Объявляет — FD3D12SamplerState* Sampler = FD3D12CommandContext::RetrieveObject<FD3D12SamplerState>(InSampler, GPUIndex);
458 Вызывает check(Sampler != nullptr)
460 Если (!bBindlessSamplers)
462   Объявляет — FD3D12OfflineDescriptor Descriptor = Sampler->OfflineDescriptor;
463   Записывает в LocalSamplers[Index] значение Descriptor
464   Записывает в SamplerVersions[Index] значение Descriptor.GetVersion()
465   Обновляет BoundSamplerMask операцией |= с 1ull << Index
```

<a id="sym-1269897"></a>

## FWorkGraphShaderBundleBinder::SetResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 469 · function

```
void FWorkGraphShaderBundleBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

AST · строки 469–489

```
471 Объявляет — FD3D12ResourceCollection* D3D12ResourceCollection = FD3D12CommandContext::RetrieveObject<FD3D12ResourceCollection>(ResourceCollection, GPUIndex);
472 Объявляет — FD3D12ShaderResourceView* SRV = D3D12ResourceCollection ? D3D12ResourceCollection->GetShaderResourceView() : nullptr;
474 Вызывает check(bBindlessResources)
475 Если (SRV && bBindlessResources)
477   Вызывает Context.StateCache.QueueBindlessSRV(Frequency, SRV)
478   Вызывает Context.StateCache.QueueBindlessSRVs(Frequency, D3D12ResourceCollection->AllSrvs)
481   Перебор — for (FD3D12RHITextureReference* TextureReference : D3D12ResourceCollection->AllTextureReferences)
483     Если (FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureReference))
485       Вызывает Context.StateCache.QueueBindlessSRV(Frequency, Texture->GetShaderResourceView())
```

<a id="sym-1269898"></a>

## FAllocatedConstantBuffer::FAllocatedConstantBuffer

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 495 · function

```
FAllocatedConstantBuffer::FAllocatedConstantBuffer(FD3D12CommandContext & Context)
```

AST · строки 495–498

```
496 Инициализирует — : ResourceLocation(Context.GetParentDevice())
497 Пустое тело функции.
```

<a id="sym-1269899"></a>

## RecordBindings

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 505 · function

```
void RecordBindings(FD3D12CommandContext & Context,EShaderFrequency Frequency,FD3D12ExplicitDescriptorCache & TransientDescriptorCache,FShaderBundleBinderOps & BinderOps,uint32 WorkerIndex,FRHIShader * ShaderRHI,FD3D12ShaderData const * D3D12ShaderData,FRHIBatchedShaderParameters const & Parameters,FD3D12RootSignature const * LocalRootSignature,FAllocatedConstantBuffer const & SharedConstantBuffer,FUint32Vector4 const & Constants,TArrayView<uint32> RootArgs)
```

AST с фрагментами · строки 505–680

```
520 Объявляет — const uint32 NumSMPs = D3D12ShaderData->ResourceCounts.NumSamplers;
521 Объявляет — const uint32 NumSRVs = D3D12ShaderData->ResourceCounts.NumSRVs;
522 Объявляет — const uint32 NumCBVs = D3D12ShaderData->ResourceCounts.NumCBs;
523 Объявляет — const uint32 NumUAVs = D3D12ShaderData->ResourceCounts.NumUAVs;
528 Вызывает check(!D3D12ShaderData->UsesGlobalUniformBuffer() || SharedConstantBuffer.ConstantBuffer != nullptr)
530 Объявляет — FWorkGraphShaderBundleBinder BundleBinder(Context, Frequency, BinderOps, D3D12ShaderData);
532 Объявляет — FD3D12UniformBuffer* BundleUniformBuffers[MAX_CBS] = { nullptr };
534 Объявляет — uint32 UniformBufferMask = 0u;
536 Объявляет — const bool bClearUAVResources = false;
538 Перебор — for (const FRHIShaderParameterResource& Parameter : Parameters.ResourceParameters)
540   Выбор ветви — switch (Parameter.Type)
542     Ветка FRHIShaderParameterResource::EType::Texture
543       Вызывает BundleBinder.SetTexture(static_cast<FRHITexture*>(Parameter.Resource), Parameter.Index)
544       Выходит из ближайшего цикла или switch — break;
545     Ветка FRHIShaderParameterResource::EType::ResourceView
546       Вызывает BundleBinder.SetSRV(static_cast<FRHIShaderResourceView*>(Parameter.Resource), Parameter.Index)
547       Выходит из ближайшего цикла или switch — break;
548     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
549       Вызывает BundleBinder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), Parameter.Index, bClearUAVResources)
550       Выходит из ближайшего цикла или switch — break;
551     Ветка FRHIShaderParameterResource::EType::Sampler
552       Вызывает BundleBinder.SetSampler(static_cast<FRHISamplerState*>(Parameter.Resource), Parameter.Index)
553       Выходит из ближайшего цикла или switch — break;
554     Ветка FRHIShaderParameterResource::EType::UniformBuffer
555       Записывает в BundleUniformBuffers[Parameter.Index] значение FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Parameter.Resource, 0 /*GpuIndex*/)
556       Обновляет UniformBufferMask операцией |= с (1 << Parameter.Index)
557       Выходит из ближайшего цикла или switch — break;
558     Ветка FRHIShaderParameterResource::EType::ResourceCollection
559       Вызывает BundleBinder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Parameter.Resource), Parameter.Index)
560       Выходит из ближайшего цикла или switch — break;
561     Ветка default
562       Вызывает checkf(false, TEXT("Unhandled resource type?"))
563       Выходит из ближайшего цикла или switch — break;
567 Вызывает UE::RHICore::ApplyStaticUniformBuffers(ShaderRHI, Context.GetStaticUniformBuffers(), [&](int32 BufferIndex, FRHIUniformBuffer* Buffer) { BundleUniformBuffers[BufferIndex] = Context.RetrieveObject<FD3D12UniformBuffer>(Buffer); })
574 Объявляет — uint32 FakeDirtyUniformBuffers = ~(0u);
575 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables(BundleBinder, *ShaderRHI, FakeDirtyUniformBuffers, BundleUniformBuffers #if ENABLE_RHI_VALIDATION , Context.Tracker #endif )
581 Если (SharedConstantBuffer.ConstantBuffer != nullptr)
583   Вызывает check(BundleUniformBuffers[0] == nullptr)
584   Обновляет BundleBinder.BoundCBVMask операцией |= с 1ull << 0
587 Цикл — for (uint32 CBVIndex = 0; CBVIndex < MAX_CBS; ++CBVIndex)
589   Объявляет — FD3D12UniformBuffer* UniformBuffer = BundleUniformBuffers[CBVIndex];
590   Если (UniformBuffer)
592     Обновляет BundleBinder.BoundCBVMask операцией |= с 1ull << CBVIndex
597 Объявляет — auto IsCompleteBinding = [](uint32 ExpectedCount, uint64 BoundMask) { if (ExpectedCount > 64) return false; // Bound resource mask can't be represented by uint64 // All bits of the mask [0..ExpectedCount) are expected to be set uint64 ExpectedMask = ExpectedCount == 64 ? ~0ull : ((1ull << ExpectedCount) - 1); return (ExpectedMask & BoundMask) == ExpectedMask; };
606 Вызывает check(IsCompleteBinding(D3D12ShaderData->ResourceCounts.NumSRVs, BundleBinder.BoundSRVMask))
607 Вызывает check(IsCompleteBinding(D3D12ShaderData->ResourceCounts.NumUAVs, BundleBinder.BoundUAVMask))
608 Вызывает check(IsCompleteBinding(D3D12ShaderData->ResourceCounts.NumCBs, BundleBinder.BoundCBVMask))
609 Вызывает check(IsCompleteBinding(D3D12ShaderData->ResourceCounts.NumSamplers, BundleBinder.BoundSamplerMask))
611 Если (NumSRVs > 0)
613   Объявляет — const int32 DescriptorTableBaseIndex = TransientDescriptorCache.Allocate(BundleBinder.LocalSRVs, NumSRVs, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, WorkerIndex);
614   Вызывает check(DescriptorTableBaseIndex != INDEX_NONE)
616   Объявляет — const uint32 BindSlot = LocalRootSignature->SRVRDTBindSlot(Frequency);
617   Объявляет — const uint32 BindSlotOffset = LocalRootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
619   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = TransientDescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
620   Вызывает FMemory::Memcpy(&RootArgs[BindSlotOffset], &ResourceDescriptorTableBaseGPU, sizeof(ResourceDescriptorTableBaseGPU))
623 Если (NumSMPs > 0)
625   Объявляет — const int32 DescriptorTableBaseIndex = TransientDescriptorCache.AllocateDeduplicated(BundleBinder.SamplerVersions, BundleBinder.LocalSamplers, NumSMPs, D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, WorkerIndex);
626   Вызывает check(DescriptorTableBaseIndex != INDEX_NONE)
628   Объявляет — const uint32 BindSlot = LocalRootSignature->SamplerRDTBindSlot(Frequency);
629   Объявляет — const uint32 BindSlotOffset = LocalRootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
631   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = TransientDescriptorCache.SamplerHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
632   Вызывает FMemory::Memcpy(&RootArgs[BindSlotOffset], &ResourceDescriptorTableBaseGPU, sizeof(ResourceDescriptorTableBaseGPU))
635 Если (NumUAVs > 0)
637   Объявляет — const int32 DescriptorTableBaseIndex = TransientDescriptorCache.AllocateDeduplicated(BundleBinder.UAVVersions, BundleBinder.LocalUAVs, NumUAVs, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, WorkerIndex);
639   Вызывает check(DescriptorTableBaseIndex != INDEX_NONE)
641   Объявляет — const uint32 BindSlot = LocalRootSignature->UAVRDTBindSlot(Frequency);
642   Объявляет — const uint32 BindSlotOffset = LocalRootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
644   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = TransientDescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
645   Вызывает FMemory::Memcpy(&RootArgs[BindSlotOffset], &ResourceDescriptorTableBaseGPU, sizeof(ResourceDescriptorTableBaseGPU))
648 Если (SharedConstantBuffer.ConstantBuffer != nullptr)
650   Объявляет — const uint32 BindSlot = LocalRootSignature->CBVRDBindSlot(Frequency, 0);
651   Объявляет — const uint32 BindSlotOffset = LocalRootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
653   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS Address = SharedConstantBuffer.ResourceLocation.GetGPUVirtualAddress();
654   Вызывает FMemory::Memcpy(&RootArgs[BindSlotOffset], &Address, sizeof(Address))
657 Цикл — for (uint32 CBVIndex = 0; CBVIndex < NumCBVs; ++CBVIndex)
659   Объявляет — const uint32 BindSlot = LocalRootSignature->CBVRDBindSlot(Frequency, CBVIndex);
660   Объявляет — const uint32 BindSlotOffset = LocalRootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
662   Объявляет — FD3D12UniformBuffer* UniformBuffer = BundleUniformBuffers[CBVIndex];
663   Если (UniformBuffer)
665     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS Address = UniformBuffer->ResourceLocation.GetGPUVirtualAddress();
666     Вызывает FMemory::Memcpy(&RootArgs[BindSlotOffset], &Address, sizeof(Address))
670 Объявляет — const int8 BindSlot = LocalRootSignature->GetRootConstantsSlot();
671 Если (BindSlot != -1)
673   Объявляет — const uint32 BindSlotOffset = LocalRootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
675   Записывает в RootArgs[BindSlotOffset] значение Constants.X
676   Записывает в RootArgs[BindSlotOffset + 1] значение Constants.Y
677   Записывает в RootArgs[BindSlotOffset + 2] значение Constants.Z
678   Записывает в RootArgs[BindSlotOffset + 3] значение Constants.W
```

<a id="sym-1269900"></a>

## RecordBindings::__anonc8d296760302

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 569 · function

```
RecordBindings::__anonc8d296760302(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — [&]
570 Записывает в BundleUniformBuffers[BufferIndex] значение Context.RetrieveObject<FD3D12UniformBuffer>(Buffer)
```

<a id="sym-1269901"></a>

## RecordBindings::__anonc8d296760402

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 598 · function

```
RecordBindings::__anonc8d296760402(uint32 ExpectedCount, uint64 BoundMask)
```

Лямбда AST · строки 598–604

```
597 Захват лямбды — []
599 Если (ExpectedCount > 64)
599   Возвращает false
602 Объявляет — uint64 ExpectedMask = ExpectedCount == 64 ? ~0ull : ((1ull << ExpectedCount) - 1);
603 Возвращает (ExpectedMask & BoundMask) == ExpectedMask
```

<a id="sym-1269902"></a>

## FD3D12BindlessConstantSetter::FD3D12BindlessConstantSetter

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 689 · function

```
FD3D12BindlessConstantSetter::FD3D12BindlessConstantSetter(FD3D12CommandContext & InContext,EShaderFrequency InFrequency)
```

AST · строки 689–695

```
690 Инициализирует — : Context(InContext) , ConstantBuffer(InContext.StageConstantBuffers[SF_Compute]) , GpuIndex(InContext.GetGPUIndex()) , Frequency(InFrequency)
694 Пустое тело функции.
```

<a id="sym-1269903"></a>

## FD3D12BindlessConstantSetter::SetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 697 · function

```
void FD3D12BindlessConstantSetter::SetBindlessHandle(const FRHIDescriptorHandle & Handle,uint32 Offset)
```

AST · строки 697–704

```
699 Если (Handle.IsValid())
701   Объявляет — const uint32 BindlessIndex = Handle.GetIndex();
702   Вызывает ConstantBuffer.UpdateConstant(reinterpret_cast<const uint8*>(&BindlessIndex), Offset, 4)
```

<a id="sym-1269904"></a>

## FD3D12BindlessConstantSetter::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 706 · function

```
void FD3D12BindlessConstantSetter::SetUAV(FD3D12UnorderedAccessView * D3D12UnorderedAccessView,uint32 Offset)
```

AST · строки 706–710

```
708 Вызывает SetBindlessHandle(D3D12UnorderedAccessView->GetBindlessHandle(), Offset)
709 Вызывает Context.StateCache.QueueBindlessUAV(Frequency, D3D12UnorderedAccessView)
```

<a id="sym-1269905"></a>

## FD3D12BindlessConstantSetter::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 712 · function

```
void FD3D12BindlessConstantSetter::SetUAV(FRHIUnorderedAccessView * InUnorderedAccessView,uint32 Offset)
```

AST · строки 712–716

```
714 Объявляет — FD3D12UnorderedAccessView_RHI* D3D12UnorderedAccessView = FD3D12CommandContext::RetrieveObject<FD3D12UnorderedAccessView_RHI>(InUnorderedAccessView, GpuIndex);
715 Вызывает SetUAV(static_cast<FD3D12UnorderedAccessView*>(D3D12UnorderedAccessView), Offset)
```

<a id="sym-1269906"></a>

## FD3D12BindlessConstantSetter::SetSRV

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 718 · function

```
void FD3D12BindlessConstantSetter::SetSRV(FD3D12ShaderResourceView * D3D12ShaderResourceView,uint32 Offset)
```

AST · строки 718–722

```
720 Вызывает SetBindlessHandle(D3D12ShaderResourceView->GetBindlessHandle(), Offset)
721 Вызывает Context.StateCache.QueueBindlessSRV(Frequency, D3D12ShaderResourceView)
```

<a id="sym-1269907"></a>

## FD3D12BindlessConstantSetter::SetSRV

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 724 · function

```
void FD3D12BindlessConstantSetter::SetSRV(FRHIShaderResourceView * InShaderResourceView,uint32 Offset)
```

AST · строки 724–728

```
726 Объявляет — FD3D12ShaderResourceView_RHI* D3D12ShaderResourceView = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(InShaderResourceView, GpuIndex);
727 Вызывает SetSRV(static_cast<FD3D12ShaderResourceView*>(D3D12ShaderResourceView), Offset)
```

<a id="sym-1269908"></a>

## FD3D12BindlessConstantSetter::SetTexture

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 730 · function

```
void FD3D12BindlessConstantSetter::SetTexture(FRHITexture * InTexture,uint32 Offset)
```

AST · строки 730–737

```
732 Объявляет — FD3D12Texture* D3D12Texture = FD3D12CommandContext::RetrieveTexture(InTexture, GpuIndex);
733 Объявляет — FD3D12ShaderResourceView* D3D12ShaderResourceView = D3D12Texture ? D3D12Texture->GetShaderResourceView() : nullptr;
735 Вызывает SetBindlessHandle(InTexture->GetDefaultBindlessHandle(), Offset)
736 Вызывает Context.StateCache.QueueBindlessSRV(Frequency, D3D12ShaderResourceView)
```

<a id="sym-1269909"></a>

## FD3D12BindlessConstantSetter::SetSampler

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 739 · function

```
void FD3D12BindlessConstantSetter::SetSampler(FRHISamplerState * InSampler,uint32 Offset)
```

AST · строки 739–744

```
741 Объявляет — FD3D12SamplerState* D3D12SamplerState = FD3D12CommandContext::RetrieveObject<FD3D12SamplerState>(InSampler, GpuIndex);
743 Вызывает SetBindlessHandle(D3D12SamplerState->GetBindlessHandle(), Offset)
```

<a id="sym-1269910"></a>

## FD3D12BindlessConstantSetter::SetResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 746 · function

```
void FD3D12BindlessConstantSetter::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Offset)
```

AST · строки 746–763

```
748 Если (FD3D12ResourceCollection* D3D12ResourceCollection = FD3D12CommandContext::RetrieveObject<FD3D12ResourceCollection>(ResourceCollection, GpuIndex))
750   Объявляет — FD3D12ShaderResourceView* D3D12ShaderResourceView = D3D12ResourceCollection->GetShaderResourceView();
751   Вызывает Context.StateCache.QueueBindlessSRV(Frequency, D3D12ShaderResourceView)
752   Вызывает Context.StateCache.QueueBindlessSRVs(Frequency, D3D12ResourceCollection->AllSrvs)
755   Перебор — for (FD3D12RHITextureReference* TextureReference : D3D12ResourceCollection->AllTextureReferences)
757     Если (FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureReference))
759       Вызывает Context.StateCache.QueueBindlessSRV(Frequency, Texture->GetShaderResourceView())
```

<a id="sym-1269911"></a>

## FD3D12BindlessConstantSetter::Finalize

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 765 · function

```
void FD3D12BindlessConstantSetter::Finalize(FAllocatedConstantBuffer & OutConstantBuffer)
```

AST · строки 765–769

```
767 Записывает в OutConstantBuffer.ConstantBuffer значение &ConstantBuffer
768 Вызывает ConstantBuffer.Version(OutConstantBuffer.ResourceLocation, false)
```

<a id="sym-1269912"></a>

## SetShaderBundleSharedBindlessConstants

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 772 · function

```
void SetShaderBundleSharedBindlessConstants(FD3D12CommandContext & Context,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,FAllocatedConstantBuffer & OutConstantBuffer)
```

AST · строки 772–804

```
774 Если (SharedBindlessParameters.Num())
776   Объявляет — FD3D12BindlessConstantSetter Setter(Context, SF_Compute);
778   Перебор — for (const FRHIShaderParameterResource& Parameter : SharedBindlessParameters)
780     Если (FRHIResource* Resource = Parameter.Resource)
782       Выбор ветви — switch (Parameter.Type)
784         Ветка FRHIShaderParameterResource::EType::Texture
785           Вызывает Setter.SetTexture(static_cast<FRHITexture*>(Resource), Parameter.Index)
786           Выходит из ближайшего цикла или switch — break;
787         Ветка FRHIShaderParameterResource::EType::ResourceView
788           Вызывает Setter.SetSRV(static_cast<FRHIShaderResourceView*>(Resource), Parameter.Index)
789           Выходит из ближайшего цикла или switch — break;
790         Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
791           Вызывает Setter.SetUAV(static_cast<FRHIUnorderedAccessView*>(Resource), Parameter.Index)
792           Выходит из ближайшего цикла или switch — break;
793         Ветка FRHIShaderParameterResource::EType::Sampler
794           Выходит из ближайшего цикла или switch — break;
795         Ветка FRHIShaderParameterResource::EType::ResourceCollection
796           Вызывает Setter.SetResourceCollection(static_cast<FRHIResourceCollection*>(Resource), Parameter.Index)
797           Выходит из ближайшего цикла или switch — break;
802   Вызывает Setter.Finalize(OutConstantBuffer)
```

<a id="sym-1269913"></a>

## FD3D12CommandContext::DispatchWorkGraphShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 808 · function

```
void FD3D12CommandContext::DispatchWorkGraphShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches)
```

AST · строки 808–1093

```
814 Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS
816   Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
818   Объявляет — FD3D12ShaderBundle* D3D12ShaderBundle = static_cast<FD3D12ShaderBundle*>(FD3D12DynamicRHI::ResourceCast(ShaderBundle));
820   Объявляет — TShaderRef<FDispatchShaderBundleWorkGraph> WorkGraphGlobalShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FDispatchShaderBundleWorkGraph>();
821   Объявляет — FD3D12WorkGraphShader* D3D12EntryShader = FD3D12DynamicRHI::ResourceCast(WorkGraphGlobalShader.GetWorkGraphShader());
822   Объявляет — const bool bBindlessResources = D3D12EntryShader->UsesBindlessResources();
824   Объявляет — uint32 ViewDescriptorCount = D3D12EntryShader->ResourceCounts.NumSRVs + D3D12EntryShader->ResourceCounts.NumCBs + D3D12EntryShader->ResourceCounts.NumUAVs;
825   Объявляет — uint32 SamplerDescriptorCount = D3D12EntryShader->ResourceCounts.NumSamplers;
827   Объявляет — const int32 NumRecords = Dispatches.Num();
828   Вызывает checkf(NumRecords <= FDispatchShaderBundleWorkGraph::GetMaxShaderBundleSize(), TEXT("Too many entries in a shader bundle (%d). Try increasing 'r.ShaderBundle.MaxSize'"), NumRecords)
830   Объявляет — TArray<uint32> ValidRecords;
831   Вызывает ValidRecords.Reserve(NumRecords)
832   Объявляет — TArray<FRHIWorkGraphShader*> LocalNodeShaders;
833   Вызывает LocalNodeShaders.Reserve(NumRecords + 1)
834   Вызывает LocalNodeShaders.Add(D3D12EntryShader)
836   Цикл — for (int32 DispatchIndex = 0; DispatchIndex < NumRecords; ++DispatchIndex)
838     Объявляет — const FRHIShaderBundleComputeDispatch& Dispatch = Dispatches[DispatchIndex];
839     Объявляет — FRHIWorkGraphShader* Shader = Dispatch.IsValid() ? Dispatch.WorkGraphShader : nullptr;
840     Вызывает LocalNodeShaders.Add(Shader)
842     Если (Shader != nullptr)
844       Вызывает ValidRecords.Add(uint32(DispatchIndex))
846       Если (FD3D12WorkGraphShader* D3D12Shader = FD3D12DynamicRHI::ResourceCast(Shader))
848         Обновляет ViewDescriptorCount операцией += с D3D12Shader->ResourceCounts.NumSRVs + D3D12Shader->ResourceCounts.NumCBs + D3D12Shader->ResourceCounts.NumUAVs
849         Обновляет SamplerDescriptorCount операцией += с D3D12Shader->ResourceCounts.NumSamplers
853   Объявляет — const int32 NumValidRecords = ValidRecords.Num();
855   Объявляет — FWorkGraphPipelineStateInitializer Initializer;
856   Вызывает Initializer.SetProgramName(TEXT("ShaderBundle"))
857   Объявляет — TArray<FWorkGraphPipelineStateInitializer::FNameMap> NameTable;
858   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT("WorkGraphMainCS"), TEXT("WorkGraphMainCS")))
859   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT(""), TEXT("ShaderBundleNode")))
860   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT("MainCS"), TEXT("ShaderBundleNode")))
861   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT("MicropolyRasterize"), TEXT("ShaderBundleNode")))
862   Вызывает Initializer.SetNameTable(NameTable)
863   Вызывает Initializer.SetShaderTable(LocalNodeShaders)
865   Объявляет — FWorkGraphPipelineState* WorkGraphPipelineState = PipelineStateCache::GetAndOrCreateWorkGraphPipelineState(RHICmdList, Initializer);
866   Объявляет — FD3D12WorkGraphPipelineState* Pipeline = static_cast<FD3D12WorkGraphPipelineState*>(GetRHIWorkGraphPipelineState(WorkGraphPipelineState));
868   Объявляет — const uint32 NumViewDescriptors = ViewDescriptorCount;
869   Объявляет — const uint32 NumSamplerDescriptors = SamplerDescriptorCount;
871   Объявляет — const uint32 MaxWorkers = 4u;
872   Объявляет — const uint32 NumWorkerThreads = FTaskGraphInterface::Get().GetNumWorkerThreads();
873   Объявляет — const uint32 MaxTasks = FApp::ShouldUseThreadingForPerformance() ? FMath::Min<uint32>(NumWorkerThreads, MaxWorkers) : 1u;
875   Операция — struct FTaskContext { uint32 WorkerIndex = 0; }
880   Объявляет — TArray<FTaskContext, TInlineAllocator<MaxWorkers>> TaskContexts;
881   Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxTasks; ++WorkerIndex)
883     Вызывает TaskContexts.Add(FTaskContext{ WorkerIndex })
886   Объявляет — FD3D12ExplicitDescriptorCache TransientDescriptorCache(GetParentDevice(), MaxTasks /* Worker Count */);
887   Вызывает TransientDescriptorCache.Init(0, NumViewDescriptors, NumSamplerDescriptors, ERHIBindlessConfiguration::Minimal)
889   Объявляет — TArray<FShaderBundleBinderOps, TInlineAllocator<MaxWorkers>> BinderOps;
890   Вызывает BinderOps.SetNum(MaxTasks)
892   Объявляет — TResourceArray<uint32> LocalRootArgs;
893   Объявляет — uint32 MinRootArgBufferSizeInDWords = (Pipeline->RootArgStrideInBytes / 4) * (Pipeline->MaxRootArgOffset + 1);
894   Вызывает LocalRootArgs.AddZeroed(MinRootArgBufferSizeInDWords)
896   Объявляет — FAllocatedConstantBuffer SharedConstantBuffer(*this);
897   Вызывает SetShaderBundleSharedBindlessConstants(*this, SharedBindlessParameters, SharedConstantBuffer)
899   Объявляет — auto RecordTask = [this, &LocalRootArgs, Pipeline, &TransientDescriptorCache, &ValidRecords, &Dispatches, &BinderOps, &SharedConstantBuffer](FTaskContext& Context, int32 RecordIndex) { const uint32 DispatchIndex = ValidRecords[RecordIndex]; const FRHIShaderBundleComputeDispatch& Dispatch = Dispatches[DispatchIndex]; check(Dispatch.IsValid()); const uint32 ShaderTableIndex = RecordIndex + 1; check(Pipeline->RootArgOffsets.IsValidIndex(ShaderTableIndex)); uint32 RootArgOffset = Pipeline->RootArgOffsets[ShaderTableIndex]; check((Pipeline->RootArgStrideInBytes / 4) * (RootArgOffset + 1) <= (uint32)LocalRootArgs.Num()); FD3D12WorkGraphShader* D3D12WorkGraphShader = FD3D12DynamicRHI::ResourceCast(Dispatch.WorkGraphShader); FD3D12RootSignature const* LocalRootSignature = D3D12WorkGraphShader->RootSignature; RecordBindings( *this, SF_Compute, TransientDescriptorCache, BinderOps[Context.WorkerIndex], Context.WorkerIndex, Dispatch.WorkGraphShader, D3D12WorkGraphShader, *Dispatch.Parameters, LocalRootSignature, SharedConstantBuffer, Dispatch.Constants, MakeArrayView(&LocalRootArgs[RootArgOffset * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4) ); };
932   Объявляет — const int32 ItemsPerTask = 1024;
934   Вызывает ParallelForWithExistingTaskContext(TEXT("DispatchShaderBundle"), MakeArrayView(TaskContexts), ValidRecords.Num(), ItemsPerTask, RecordTask)
937   Объявляет — FD3D12Buffer* RecordArgBufferPtr = FD3D12DynamicRHI::ResourceCast(RecordArgBuffer);
939   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
940   Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_BUFFER
941   Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
942   Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
943   Записывает в SRVDesc.Buffer.FirstElement значение 0
944   Записывает в SRVDesc.Buffer.NumElements значение RecordArgBufferPtr->GetSize() >> 2u
945   Записывает в SRVDesc.Buffer.StructureByteStride значение 0
946   Записывает в SRVDesc.Buffer.Flags значение D3D12_BUFFER_SRV_FLAG_RAW
948   Объявляет — TSharedPtr<FD3D12ShaderResourceView> RecordArgBufferSRV;
951   Записывает в RecordArgBufferSRV значение MakeShared<FD3D12ShaderResourceView>(GetParentDevice(), nullptr, ERHIDescriptorType::BufferSRV)
952   Вызывает RecordArgBufferSRV->CreateView(RecordArgBufferPtr, SRVDesc, FD3D12ShaderResourceView::EFlags::None)
954   Объявляет — uint32 RecordArgBufferBindlessHandle = 0;
956   Если (bBindlessResources)
958     Записывает в RecordArgBufferBindlessHandle значение RecordArgBufferSRV->GetBindlessHandle().GetIndex()
959     Вызывает check(RecordArgBufferBindlessHandle != INDEX_NONE)
961   Иначе
963     Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE LocalSRVs[MAX_SRVS];
964     Записывает в LocalSRVs[WorkGraphGlobalShader->RecordArgBufferParam.GetBaseIndex()] значение RecordArgBufferSRV->GetOfflineCpuHandle()
966     Объявляет — const int32 DescriptorTableBaseIndex = TransientDescriptorCache.Allocate(LocalSRVs, 1, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, 0);
967     Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = TransientDescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
969     Объявляет — const uint32 BindSlot = D3D12EntryShader->RootSignature->SRVRDTBindSlot(SF_Compute);
970     Объявляет — const uint32 BindSlotOffset = D3D12EntryShader->RootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
972     Объявляет — TArrayView<uint32> RootArgSlice = MakeArrayView(&LocalRootArgs[Pipeline->RootArgOffsets[0] * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4);
973     Вызывает FMemory::Memcpy(&RootArgSlice[BindSlotOffset], &ResourceDescriptorTableBaseGPU, sizeof(ResourceDescriptorTableBaseGPU))
977   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE NodeLocalRootArgumentsTable{ 0, 0, 0 };
978   Если (ValidRecords.Num() && LocalRootArgs.Num())
980     Объявляет — const uint32 DataSize = LocalRootArgs.GetResourceDataSize();
984     Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = CD3DX12_RESOURCE_DESC::Buffer(DataSize, D3D12_RESOURCE_FLAG_NONE);
986     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("BundleRecordBuffer"), DataSize, 0, EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::CopyDest) .SetGPUMask(FRHIGPUMask::FromIndex(GetParentDevice()->GetGPUIndex()));
991     Объявляет — FD3D12Buffer* RootArgBuffer = GetParentDevice()->GetParentAdapter()->CreateRHIBuffer( ResourceDesc, 16, CreateDesc, ED3D12ResourceStateMode::MultiState, ED3D12Access::CopyDest, true );
1000     Вызывает BatchedSyncPoints.ToWait.Emplace(RootArgBuffer->UploadResourceDataViaCopyQueue(*this, &LocalRootArgs))
1001     Вызывает AddBarrier(RootArgBuffer->GetResource(), ED3D12Access::CopyDest, ED3D12Access::Common, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
1003     Записывает в NodeLocalRootArgumentsTable.StartAddress значение RootArgBuffer->ResourceLocation.GetGPUVirtualAddress()
1004     Записывает в NodeLocalRootArgumentsTable.SizeInBytes значение RootArgBuffer->ResourceLocation.GetSize()
1005     Записывает в NodeLocalRootArgumentsTable.StrideInBytes значение Pipeline->RootArgStrideInBytes
1010   Цикл — for (int32 WorkerIndex = 1; WorkerIndex < BinderOps.Num(); ++WorkerIndex)
1012     Перебор — for (FD3D12ShaderResourceView* SRV : BinderOps[WorkerIndex].TransitionSRVs)
1014       Вызывает BinderOps[0].AddResourceTransition(SRV)
1017     Перебор — for (FD3D12UnorderedAccessView* UAV : BinderOps[WorkerIndex].TransitionUAVs)
1019       Вызывает BinderOps[0].AddResourceTransition(UAV)
1022     Вызывает BinderOps[WorkerIndex].TransitionSRVs.Empty()
1023     Вызывает BinderOps[WorkerIndex].TransitionUAVs.Empty()
1024     Вызывает BinderOps[WorkerIndex].TransitionViewSet.Empty()
1026     Вызывает BinderOps[WorkerIndex].ClearUAVs.Empty()
1027     Вызывает BinderOps[WorkerIndex].TransitionClearSet.Empty()
1030   Перебор — for (FD3D12UnorderedAccessView* UAV : BinderOps[0].ClearUAVs)
1032     Вызывает ClearShaderResources(UAV, EShaderParameterTypeMask::SRVMask)
1046   Вызывает FlushResourceBarriers()
1050   Вызывает SetExplicitDescriptorCache(TransientDescriptorCache)
1052   Если (bBindlessResources)
1054     Вызывает StateCache.ApplyBindlessResources(nullptr, SF_Compute, SF_NumStandardFrequencies)
1057   Вызывает GraphicsCommandList()->SetComputeRootSignature(Pipeline->RootSignature)
1060   Объявляет — D3D12_SET_PROGRAM_DESC SetProgramDesc = {};
1061   Записывает в SetProgramDesc.Type значение D3D12_PROGRAM_TYPE_WORK_GRAPH
1062   Записывает в SetProgramDesc.WorkGraph.ProgramIdentifier значение Pipeline->ProgramIdentifier
1063   Записывает в SetProgramDesc.WorkGraph.Flags значение !Pipeline->bInitialized ? D3D12_SET_WORK_GRAPH_FLAG_INITIALIZE : D3D12_SET_WORK_GRAPH_FLAG_NONE
1064   Записывает в SetProgramDesc.WorkGraph.BackingMemory значение Pipeline->BackingMemoryAddressRange
1065   Записывает в SetProgramDesc.WorkGraph.NodeLocalRootArgumentsTable значение NodeLocalRootArgumentsTable
1066   Вызывает GraphicsCommandList10()->SetProgram(&SetProgramDesc)
1068   Объявляет — FDispatchShaderBundleWorkGraph::FEntryNodeRecord InputRecord = FDispatchShaderBundleWorkGraph::MakeInputRecord(NumRecords, ShaderBundle->ArgOffset, ShaderBundle->ArgStride, RecordArgBufferBindlessHandle);
1070   Если (!GShaderBundleSkipDispatch)
1072     Объявляет — D3D12_DISPATCH_GRAPH_DESC DispatchGraphDesc = {};
1073     Записывает в DispatchGraphDesc.Mode значение D3D12_DISPATCH_MODE_NODE_CPU_INPUT
1074     Записывает в DispatchGraphDesc.NodeCPUInput.EntrypointIndex значение 0
1075     Записывает в DispatchGraphDesc.NodeCPUInput.NumRecords значение 1
1076     Записывает в DispatchGraphDesc.NodeCPUInput.RecordStrideInBytes значение sizeof(InputRecord)
1077     Записывает в DispatchGraphDesc.NodeCPUInput.pRecords значение &InputRecord
1078     Вызывает GraphicsCommandList10()->DispatchGraph(&DispatchGraphDesc)
1082   Записывает в Pipeline->bInitialized значение true
1085   Вызывает UnsetExplicitDescriptorCache()
1088   Вызывает StateCache.DirtyState()
1090   Вызывает ConditionalSplitCommandList()
```

<a id="sym-1269914"></a>

## FD3D12CommandContext::DispatchWorkGraphShaderBundle::__anonc8d296760502

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 900 · function

```
FD3D12CommandContext::DispatchWorkGraphShaderBundle::__anonc8d296760502(FTaskContext& Context, int32 RecordIndex)
```

Лямбда AST · строки 900–927

```
899 Захват лямбды — [this, &LocalRootArgs, Pipeline, &TransientDescriptorCache, &ValidRecords, &Dispatches, &BinderOps, &SharedConstantBuffer]
901 Объявляет — const uint32 DispatchIndex = ValidRecords[RecordIndex];
902 Объявляет — const FRHIShaderBundleComputeDispatch& Dispatch = Dispatches[DispatchIndex];
903 Вызывает check(Dispatch.IsValid())
905 Объявляет — const uint32 ShaderTableIndex = RecordIndex + 1;
906 Вызывает check(Pipeline->RootArgOffsets.IsValidIndex(ShaderTableIndex))
907 Объявляет — uint32 RootArgOffset = Pipeline->RootArgOffsets[ShaderTableIndex];
908 Вызывает check((Pipeline->RootArgStrideInBytes / 4) * (RootArgOffset + 1) <= (uint32)LocalRootArgs.Num())
910 Объявляет — FD3D12WorkGraphShader* D3D12WorkGraphShader = FD3D12DynamicRHI::ResourceCast(Dispatch.WorkGraphShader);
911 Объявляет — FD3D12RootSignature const* LocalRootSignature = D3D12WorkGraphShader->RootSignature;
913 Вызывает RecordBindings( *this, SF_Compute, TransientDescriptorCache, BinderOps[Context.WorkerIndex], Context.WorkerIndex, Dispatch.WorkGraphShader, D3D12WorkGraphShader, *Dispatch.Parameters, LocalRootSignature, SharedConstantBuffer, Dispatch.Constants, MakeArrayView(&LocalRootArgs[RootArgOffset * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4) )
```

<a id="sym-1269915"></a>

## FD3D12CommandContext::DispatchWorkGraphShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 1095 · function

```
void FD3D12CommandContext::DispatchWorkGraphShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches)
```

AST · строки 1095–1444

```
1102 Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS
1104   Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
1106   Объявляет — FD3D12ShaderBundle* D3D12ShaderBundle = static_cast<FD3D12ShaderBundle*>(FD3D12DynamicRHI::ResourceCast(ShaderBundle));
1108   Объявляет — TShaderRef<FDispatchShaderBundleWorkGraph> WorkGraphGlobalShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FDispatchShaderBundleWorkGraph>();
1109   Объявляет — FD3D12WorkGraphShader* D3D12EntryShader = FD3D12DynamicRHI::ResourceCast(WorkGraphGlobalShader.GetWorkGraphShader());
1110   Объявляет — const bool bBindlessResources = D3D12EntryShader->UsesBindlessResources();
1112   Объявляет — uint32 ViewDescriptorCount = D3D12EntryShader->ResourceCounts.NumSRVs + D3D12EntryShader->ResourceCounts.NumCBs + D3D12EntryShader->ResourceCounts.NumUAVs;
1113   Объявляет — uint32 SamplerDescriptorCount = D3D12EntryShader->ResourceCounts.NumSamplers;
1115   Объявляет — TArray<FRHIWorkGraphShader*> LocalNodeShaders;
1116   Вызывает LocalNodeShaders.Add(D3D12EntryShader)
1118   Объявляет — const int32 NumRecords = Dispatches.Num();
1119   Вызывает checkf(NumRecords <= FDispatchShaderBundleWorkGraph::GetMaxShaderBundleSize(), TEXT("Too many entries in a shader bundle (%d). Try increasing 'r.ShaderBundle.MaxSize'"), NumRecords)
1121   Объявляет — TArray<uint32> ValidRecords;
1122   Вызывает ValidRecords.Reserve(NumRecords)
1123   Объявляет — TArray<FGraphicsPipelineStateInitializer const*> LocalPSOs;
1124   Вызывает LocalPSOs.Reserve(NumRecords)
1126   Цикл — for (int32 DispatchIndex = 0; DispatchIndex < NumRecords; ++DispatchIndex)
1128     Объявляет — const FRHIShaderBundleGraphicsDispatch& Dispatch = Dispatches[DispatchIndex];
1129     Объявляет — FGraphicsPipelineStateInitializer const* PSO = Dispatch.IsValid() ? &Dispatch.PipelineInitializer : nullptr;
1130     Вызывает LocalPSOs.Add(PSO)
1132     Если (PSO != nullptr)
1134       Объявляет — FRHIWorkGraphShader* MeshShader = PSO->BoundShaderState.GetWorkGraphShader();
1135       Объявляет — FRHIPixelShader* PixelShader = PSO->BoundShaderState.GetPixelShader();
1136       Если (MeshShader != nullptr && PixelShader != nullptr)
1138         Вызывает ValidRecords.Add(uint32(DispatchIndex))
1140         Если (FD3D12WorkGraphShader* D3D12Shader = FD3D12DynamicRHI::ResourceCast(MeshShader))
1142           Обновляет ViewDescriptorCount операцией += с D3D12Shader->ResourceCounts.NumSRVs + D3D12Shader->ResourceCounts.NumCBs + D3D12Shader->ResourceCounts.NumUAVs
1143           Обновляет SamplerDescriptorCount операцией += с D3D12Shader->ResourceCounts.NumSamplers
1145         Если (FD3D12PixelShader* D3D12Shader = FD3D12DynamicRHI::ResourceCast(PixelShader))
1147           Обновляет ViewDescriptorCount операцией += с D3D12Shader->ResourceCounts.NumSRVs + D3D12Shader->ResourceCounts.NumCBs + D3D12Shader->ResourceCounts.NumUAVs
1148           Обновляет SamplerDescriptorCount операцией += с D3D12Shader->ResourceCounts.NumSamplers
1153   Объявляет — const int32 NumValidRecords = ValidRecords.Num();
1155   Объявляет — FWorkGraphPipelineStateInitializer Initializer;
1156   Вызывает Initializer.SetProgramName(TEXT("ShaderBundle"))
1157   Объявляет — TArray<FWorkGraphPipelineStateInitializer::FNameMap> NameTable;
1158   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT("WorkGraphMainCS"), TEXT("WorkGraphMainCS")))
1159   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT(""), TEXT("ShaderBundleNode")))
1160   Вызывает NameTable.Add(FWorkGraphPipelineStateInitializer::FNameMap(TEXT("HWRasterizeMS"), TEXT("ShaderBundleNode")))
1161   Вызывает Initializer.SetNameTable(NameTable)
1162   Вызывает Initializer.SetShaderTable(LocalNodeShaders)
1163   Вызывает Initializer.SetGraphicsPSOTable(LocalPSOs)
1165   Объявляет — FWorkGraphPipelineState* WorkGraphPipelineState = PipelineStateCache::GetAndOrCreateWorkGraphPipelineState(RHICmdList, Initializer);
1166   Объявляет — FD3D12WorkGraphPipelineState* Pipeline = static_cast<FD3D12WorkGraphPipelineState*>(GetRHIWorkGraphPipelineState(WorkGraphPipelineState));
1168   Объявляет — const uint32 NumViewDescriptors = ViewDescriptorCount;
1169   Объявляет — const uint32 NumSamplerDescriptors = SamplerDescriptorCount;
1171   Объявляет — const uint32 MaxWorkers = 4u;
1172   Объявляет — const uint32 NumWorkerThreads = FTaskGraphInterface::Get().GetNumWorkerThreads();
1173   Объявляет — const uint32 MaxTasks = FApp::ShouldUseThreadingForPerformance() ? FMath::Min<uint32>(NumWorkerThreads, MaxWorkers) : 1u;
1175   Операция — struct FTaskContext { uint32 WorkerIndex = 0; }
1180   Объявляет — TArray<FTaskContext, TInlineAllocator<MaxWorkers>> TaskContexts;
1181   Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxTasks; ++WorkerIndex)
1183     Вызывает TaskContexts.Add(FTaskContext{ WorkerIndex })
1186   Объявляет — FD3D12ExplicitDescriptorCache TransientDescriptorCache(GetParentDevice(), MaxTasks /* Worker Count */);
1187   Вызывает TransientDescriptorCache.Init(0, NumViewDescriptors, NumSamplerDescriptors, ERHIBindlessConfiguration::Minimal)
1189   Объявляет — TArray<FShaderBundleBinderOps, TInlineAllocator<MaxWorkers>> BinderOps;
1190   Вызывает BinderOps.SetNum(MaxTasks)
1192   Объявляет — TResourceArray<uint32> LocalRootArgs;
1193   Объявляет — uint32 MinRootArgBufferSizeInDWords = (Pipeline->RootArgStrideInBytes / 4) * (Pipeline->MaxRootArgOffset + 1);
1194   Вызывает LocalRootArgs.AddZeroed(MinRootArgBufferSizeInDWords)
1196   Объявляет — FAllocatedConstantBuffer SharedConstantBuffer(*this);
1197   Вызывает SetShaderBundleSharedBindlessConstants(*this, SharedBindlessParameters, SharedConstantBuffer)
1199   Объявляет — auto RecordTask = [this, &LocalRootArgs, Pipeline, &TransientDescriptorCache, &ValidRecords, &Dispatches, &BinderOps, &SharedConstantBuffer](FTaskContext& Context, int32 RecordIndex) { uint32 DispatchIndex = ValidRecords[RecordIndex]; const FRHIShaderBundleGraphicsDispatch& Dispatch = Dispatches[DispatchIndex]; check(Dispatch.IsValid()); const uint32 ShaderTableIndex = RecordIndex + 1; check(Pipeline->RootArgOffsets.IsValidIndex(ShaderTableIndex)); const uint32 RootArgOffset = Pipeline->RootArgOffsets[ShaderTableIndex]; check((Pipeline->RootArgStrideInBytes / 4) * (RootArgOffset + 1) <= (uint32)LocalRootArgs.Num()); FRHIWorkGraphShader* MeshShader = Dispatch.PipelineInitializer.BoundShaderState.GetWorkGraphShader(); FD3D12WorkGraphShader* D3D12MeshShader = FD3D12DynamicRHI::ResourceCast(MeshShader); FRHIPixelShader* PixelShader = Dispatch.PipelineInitializer.BoundShaderState.GetPixelShader(); FD3D12PixelShader* D3D12PixelShader = FD3D12DynamicRHI::ResourceCast(PixelShader); FD3D12RootSignature const* LocalRootSignature = GetParentAdapter()->GetWorkGraphGraphicsRootSignature(Dispatch.PipelineInitializer.BoundShaderState); RecordBindings( *this, SF_Pixel, TransientDescriptorCache, BinderOps[Context.WorkerIndex], Context.WorkerIndex, PixelShader, D3D12PixelShader, *Dispatch.Parameters_PS, LocalRootSignature, SharedConstantBuffer, Dispatch.Constants, MakeArrayView(&LocalRootArgs[RootArgOffset * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4) ); RecordBindings( *this, SF_Mesh, TransientDescriptorCache, BinderOps[Context.WorkerIndex], Context.WorkerIndex, MeshShader, D3D12MeshShader, *Dispatch.Parameters_MSVS, LocalRootSignature, SharedConstantBuffer, Dispatch.Constants, MakeArrayView(&LocalRootArgs[RootArgOffset * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4) ); };
1247   Объявляет — const int32 ItemsPerTask = 1024;
1248   Вызывает ParallelForWithExistingTaskContext(TEXT("DispatchShaderBundle"), MakeArrayView(TaskContexts), ValidRecords.Num(), ItemsPerTask, RecordTask)
1252   Цикл — for (int32 WorkerIndex = 1; WorkerIndex < BinderOps.Num(); ++WorkerIndex)
1254     Перебор — for (FD3D12ShaderResourceView* SRV : BinderOps[WorkerIndex].TransitionSRVs)
1256       Вызывает BinderOps[0].AddResourceTransition(SRV)
1259     Перебор — for (FD3D12UnorderedAccessView* UAV : BinderOps[WorkerIndex].TransitionUAVs)
1261       Вызывает BinderOps[0].AddResourceTransition(UAV)
1264     Вызывает BinderOps[WorkerIndex].TransitionSRVs.Empty()
1265     Вызывает BinderOps[WorkerIndex].TransitionUAVs.Empty()
1266     Вызывает BinderOps[WorkerIndex].TransitionViewSet.Empty()
1268     Вызывает BinderOps[WorkerIndex].ClearUAVs.Empty()
1269     Вызывает BinderOps[WorkerIndex].TransitionClearSet.Empty()
1272   Перебор — for (FD3D12UnorderedAccessView* UAV : BinderOps[0].ClearUAVs)
1274     Вызывает ClearShaderResources(UAV, EShaderParameterTypeMask::SRVMask)
1289   Вызывает FlushResourceBarriers()
1292   Объявляет — FD3D12Buffer* RecordArgBufferPtr = FD3D12DynamicRHI::ResourceCast(RecordArgBuffer);
1294   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
1295   Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_BUFFER
1296   Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
1297   Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
1298   Записывает в SRVDesc.Buffer.FirstElement значение 0
1299   Записывает в SRVDesc.Buffer.NumElements значение RecordArgBufferPtr->GetSize() >> 2u
1300   Записывает в SRVDesc.Buffer.StructureByteStride значение 0
1301   Записывает в SRVDesc.Buffer.Flags значение D3D12_BUFFER_SRV_FLAG_RAW
1303   Объявляет — TSharedPtr<FD3D12ShaderResourceView> RecordArgBufferSRV;
1305   Записывает в RecordArgBufferSRV значение MakeShared<FD3D12ShaderResourceView>(GetParentDevice(), nullptr, ERHIDescriptorType::BufferSRV)
1306   Вызывает RecordArgBufferSRV->CreateView(RecordArgBufferPtr, SRVDesc, FD3D12ShaderResourceView::EFlags::None)
1309   Объявляет — uint32 RecordArgBufferBindlessHandle = 0;
1310   Объявляет — uint32 BindSlot = 0;
1311   Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = {};
1313   Если (bBindlessResources)
1315     Записывает в RecordArgBufferBindlessHandle значение RecordArgBufferSRV->GetBindlessHandle().GetIndex()
1316     Вызывает check(RecordArgBufferBindlessHandle != INDEX_NONE)
1318     Вызывает StateCache.ApplyBindlessResources(nullptr, SF_Compute, SF_NumStandardFrequencies)
1320   Иначе
1322     Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE LocalSRVs[MAX_SRVS];
1323     Записывает в LocalSRVs[WorkGraphGlobalShader->RecordArgBufferParam.GetBaseIndex()] значение RecordArgBufferSRV->GetOfflineCpuHandle()
1325     Объявляет — const int32 DescriptorTableBaseIndex = TransientDescriptorCache.Allocate(LocalSRVs, 1, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, 0);
1326     Записывает в ResourceDescriptorTableBaseGPU значение TransientDescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex)
1328     Записывает в BindSlot значение D3D12EntryShader->RootSignature->SRVRDTBindSlot(SF_Compute)
1329     Объявляет — const uint32 BindSlotOffset = D3D12EntryShader->RootSignature->GetBindSlotOffsetInBytes(BindSlot) / 4;
1331     Объявляет — TArrayView<uint32> RootArgSlice = MakeArrayView(&LocalRootArgs[Pipeline->RootArgOffsets[0] * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4);
1332     Вызывает FMemory::Memcpy(&RootArgSlice[BindSlotOffset], &ResourceDescriptorTableBaseGPU, sizeof(ResourceDescriptorTableBaseGPU))
1336   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE NodeLocalRootArgumentsTable{ 0, 0, 0 };
1337   Если (LocalRootArgs.Num())
1339     Объявляет — const uint32 DataSize = LocalRootArgs.GetResourceDataSize();
1343     Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = CD3DX12_RESOURCE_DESC::Buffer(DataSize, D3D12_RESOURCE_FLAG_NONE);
1345     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("BundleRecordBuffer"), DataSize, 0, EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::CopyDest) .SetGPUMask(FRHIGPUMask::FromIndex(GetParentDevice()->GetGPUIndex()));
1350     Объявляет — FD3D12Buffer* RootArgBuffer = GetParentDevice()->GetParentAdapter()->CreateRHIBuffer( ResourceDesc, 16, CreateDesc, ED3D12ResourceStateMode::MultiState, ED3D12Access::CopyDest, true );
1359     Вызывает BatchedSyncPoints.ToWait.Emplace(RootArgBuffer->UploadResourceDataViaCopyQueue(*this, &LocalRootArgs))
1360     Вызывает AddBarrier(RootArgBuffer->GetResource(), ED3D12Access::CopyDest, ED3D12Access::Common, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
1362     Записывает в NodeLocalRootArgumentsTable.StartAddress значение RootArgBuffer->ResourceLocation.GetGPUVirtualAddress()
1363     Записывает в NodeLocalRootArgumentsTable.SizeInBytes значение RootArgBuffer->ResourceLocation.GetSize()
1364     Записывает в NodeLocalRootArgumentsTable.StrideInBytes значение Pipeline->RootArgStrideInBytes
1369   Вызывает SetExplicitDescriptorCache(TransientDescriptorCache)
1372   Вызывает GraphicsCommandList()->SetGraphicsRootSignature(Pipeline->RootSignature)
1374   Если (!bBindlessResources)
1376     Вызывает GraphicsCommandList()->SetGraphicsRootDescriptorTable(BindSlot, ResourceDescriptorTableBaseGPU)
1379   Вызывает GraphicsCommandList()->IASetVertexBuffers(0, D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT, nullptr)
1380   Вызывает GraphicsCommandList()->IASetIndexBuffer(nullptr)
1381   Вызывает GraphicsCommandList()->OMSetRenderTargets(0, nullptr, 0, nullptr)
1383   Объявляет — D3D12_VIEWPORT Viewport{};
1385   Записывает в Viewport.TopLeftX значение BundleState.ViewRect.Min.X
1386   Записывает в Viewport.TopLeftY значение BundleState.ViewRect.Min.Y
1387   Записывает в Viewport.Width значение BundleState.ViewRect.Width()
1388   Записывает в Viewport.Height значение BundleState.ViewRect.Height()
1389   Записывает в Viewport.MinDepth значение BundleState.DepthMin
1390   Записывает в Viewport.MaxDepth значение BundleState.DepthMax
1392   Вызывает GraphicsCommandList()->RSSetViewports(1, &Viewport)
1394   Объявляет — D3D12_RECT Rect{};
1396   Записывает в Rect.left значение BundleState.ViewRect.Min.X
1397   Записывает в Rect.top значение BundleState.ViewRect.Min.Y
1398   Записывает в Rect.right значение BundleState.ViewRect.Max.X
1399   Записывает в Rect.bottom значение BundleState.ViewRect.Max.Y
1401   Вызывает GraphicsCommandList()->RSSetScissorRects(1, &Rect)
1403   Объявляет — const D3D_PRIMITIVE_TOPOLOGY PrimitiveTopology = TranslatePrimitiveType(BundleState.PrimitiveType);
1404   Вызывает GraphicsCommandList()->IASetPrimitiveTopology(PrimitiveTopology)
1406   Вызывает GraphicsCommandList()->OMSetStencilRef(BundleState.StencilRef)
1407   Вызывает GraphicsCommandList()->OMSetBlendFactor(BundleState.BlendFactor)
1411   Объявляет — D3D12_SET_PROGRAM_DESC SetProgramDesc = {};
1412   Записывает в SetProgramDesc.Type значение D3D12_PROGRAM_TYPE_WORK_GRAPH
1413   Записывает в SetProgramDesc.WorkGraph.ProgramIdentifier значение Pipeline->ProgramIdentifier
1414   Записывает в SetProgramDesc.WorkGraph.Flags значение D3D12_SET_WORK_GRAPH_FLAG_INITIALIZE
1415   Записывает в SetProgramDesc.WorkGraph.BackingMemory значение Pipeline->BackingMemoryAddressRange
1416   Записывает в SetProgramDesc.WorkGraph.NodeLocalRootArgumentsTable значение NodeLocalRootArgumentsTable
1417   Вызывает GraphicsCommandList10()->SetProgram(&SetProgramDesc)
1419   Вызывает Pipeline->FrameCounter.Set(GetFrameFenceCounter())
1421   Объявляет — const uint32 RecordCount = Dispatches.Num();
1422   Объявляет — FDispatchShaderBundleWorkGraph::FEntryNodeRecord InputRecord = FDispatchShaderBundleWorkGraph::MakeInputRecord(RecordCount, ShaderBundle->ArgOffset, ShaderBundle->ArgStride, RecordArgBufferBindlessHandle);
1424   Если (!GShaderBundleSkipDispatch)
1426     Объявляет — D3D12_DISPATCH_GRAPH_DESC DispatchGraphDesc = {};
1427     Записывает в DispatchGraphDesc.Mode значение D3D12_DISPATCH_MODE_NODE_CPU_INPUT
1428     Записывает в DispatchGraphDesc.NodeCPUInput.EntrypointIndex значение 0
1429     Записывает в DispatchGraphDesc.NodeCPUInput.NumRecords значение 1
1430     Записывает в DispatchGraphDesc.NodeCPUInput.RecordStrideInBytes значение sizeof(InputRecord)
1431     Записывает в DispatchGraphDesc.NodeCPUInput.pRecords значение &InputRecord
1432     Вызывает GraphicsCommandList10()->DispatchGraph(&DispatchGraphDesc)
1436   Вызывает UnsetExplicitDescriptorCache()
1439   Вызывает StateCache.DirtyState()
1441   Вызывает ConditionalSplitCommandList()
```

<a id="sym-1269916"></a>

## FD3D12CommandContext::DispatchWorkGraphShaderBundle::__anonc8d296760602

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.cpp, строка 1200 · function

```
FD3D12CommandContext::DispatchWorkGraphShaderBundle::__anonc8d296760602(FTaskContext& Context, int32 RecordIndex)
```

Лямбда AST · строки 1200–1245

```
1199 Захват лямбды — [this, &LocalRootArgs, Pipeline, &TransientDescriptorCache, &ValidRecords, &Dispatches, &BinderOps, &SharedConstantBuffer]
1201 Объявляет — uint32 DispatchIndex = ValidRecords[RecordIndex];
1202 Объявляет — const FRHIShaderBundleGraphicsDispatch& Dispatch = Dispatches[DispatchIndex];
1203 Вызывает check(Dispatch.IsValid())
1205 Объявляет — const uint32 ShaderTableIndex = RecordIndex + 1;
1206 Вызывает check(Pipeline->RootArgOffsets.IsValidIndex(ShaderTableIndex))
1207 Объявляет — const uint32 RootArgOffset = Pipeline->RootArgOffsets[ShaderTableIndex];
1208 Вызывает check((Pipeline->RootArgStrideInBytes / 4) * (RootArgOffset + 1) <= (uint32)LocalRootArgs.Num())
1210 Объявляет — FRHIWorkGraphShader* MeshShader = Dispatch.PipelineInitializer.BoundShaderState.GetWorkGraphShader();
1211 Объявляет — FD3D12WorkGraphShader* D3D12MeshShader = FD3D12DynamicRHI::ResourceCast(MeshShader);
1212 Объявляет — FRHIPixelShader* PixelShader = Dispatch.PipelineInitializer.BoundShaderState.GetPixelShader();
1213 Объявляет — FD3D12PixelShader* D3D12PixelShader = FD3D12DynamicRHI::ResourceCast(PixelShader);
1214 Объявляет — FD3D12RootSignature const* LocalRootSignature = GetParentAdapter()->GetWorkGraphGraphicsRootSignature(Dispatch.PipelineInitializer.BoundShaderState);
1216 Вызывает RecordBindings( *this, SF_Pixel, TransientDescriptorCache, BinderOps[Context.WorkerIndex], Context.WorkerIndex, PixelShader, D3D12PixelShader, *Dispatch.Parameters_PS, LocalRootSignature, SharedConstantBuffer, Dispatch.Constants, MakeArrayView(&LocalRootArgs[RootArgOffset * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4) )
1231 Вызывает RecordBindings( *this, SF_Mesh, TransientDescriptorCache, BinderOps[Context.WorkerIndex], Context.WorkerIndex, MeshShader, D3D12MeshShader, *Dispatch.Parameters_MSVS, LocalRootSignature, SharedConstantBuffer, Dispatch.Constants, MakeArrayView(&LocalRootArgs[RootArgOffset * Pipeline->RootArgStrideInBytes / 4], Pipeline->RootArgStrideInBytes / 4) )
```

<a id="sym-1269917"></a>

## FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState

Source/Runtime/D3D12RHI/Private/D3D12WorkGraph.h, строка 17 · prototype

```
FD3D12WorkGraphPipelineState FD3D12WorkGraphPipelineState::FD3D12WorkGraphPipelineState(FD3D12Device * Device,const FWorkGraphPipelineStateInitializer & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1269918"></a>

## __anona97941090102

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 77 · function

```
__anona97941090102(IConsoleVariable* CVarFilter)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Записывает в GD3D12LogBarriersResourceFilter значение CVarFilter->GetString()
```

<a id="sym-1269919"></a>

## ID3D12BarriersForAdapter::~ID3D12BarriersForAdapter

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 85 · prototype

```
ID3D12BarriersForAdapter::~ID3D12BarriersForAdapter()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269920"></a>

## ID3D12BarriersForAdapter::ConfigureDevice

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 87 · prototype

```
void ID3D12BarriersForAdapter::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269921"></a>

## ID3D12BarriersForAdapter::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 91 · prototype

```
uint64 ID3D12BarriersForAdapter::GetTransitionDataSizeBytes() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269922"></a>

## ID3D12BarriersForAdapter::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 92 · prototype

```
uint64 ID3D12BarriersForAdapter::GetTransitionDataAlignmentBytes() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269923"></a>

## ID3D12BarriersForAdapter::CreateTransition

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 94 · prototype

```
void ID3D12BarriersForAdapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269924"></a>

## ID3D12BarriersForAdapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 98 · prototype

```
void ID3D12BarriersForAdapter::ReleaseTransition(FRHITransition * Transition) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269925"></a>

## ID3D12BarriersForAdapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 101 · prototype

```
HRESULT ID3D12BarriersForAdapter::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269926"></a>

## ID3D12BarriersForAdapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 110 · prototype

```
HRESULT ID3D12BarriersForAdapter::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269927"></a>

## ID3D12BarriersForAdapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 117 · prototype

```
HRESULT ID3D12BarriersForAdapter::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269928"></a>

## ID3D12BarriersForAdapter::GetImplementationName

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 126 · prototype

```
const TCHAR * ID3D12BarriersForAdapter::GetImplementationName() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269929"></a>

## ID3D12BarriersForContext::~ID3D12BarriersForContext

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 132 · prototype

```
ID3D12BarriersForContext::~ID3D12BarriersForContext()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1269930"></a>

## ID3D12BarriersForContext::BeginTransitions

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 134 · prototype

```
void ID3D12BarriersForContext::BeginTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269931"></a>

## ID3D12BarriersForContext::EndTransitions

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 138 · prototype

```
void ID3D12BarriersForContext::EndTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269932"></a>

## ID3D12BarriersForContext::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 142 · prototype

```
void ID3D12BarriersForContext::AddGlobalBarrier(FD3D12ContextCommon & Context,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269933"></a>

## ID3D12BarriersForContext::AddBarrier

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 147 · prototype

```
void ID3D12BarriersForContext::AddBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter,uint32 Subresource)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269934"></a>

## ID3D12BarriersForContext::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 154 · prototype

```
void ID3D12BarriersForContext::FlushIntoCommandList(FD3D12CommandList & CommandList,FD3D12QueryAllocator & TimestampAllocator)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269935"></a>

## ID3D12BarriersForContext::GetNumPendingBarriers

Source/Runtime/D3D12RHI/Private/ID3D12Barriers.h, строка 158 · prototype

```
int32 ID3D12BarriersForContext::GetNumPendingBarriers() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1269936"></a>

## FWindowsD3D12Adapter::FWindowsD3D12Adapter

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Adapter.h, строка 11 · function

```
FWindowsD3D12Adapter::FWindowsD3D12Adapter(FD3D12AdapterDesc & InDesc)
```

AST · строки 11–13

```
12 Инициализирует — : FD3D12Adapter(InDesc)
13 Пустое тело функции.
```

<a id="sym-1269937"></a>

## FWindowsD3D12Adapter::CreateCommandSignatures

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Adapter.h, строка 17 · prototype

```
void FWindowsD3D12Adapter::CreateCommandSignatures()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269995)

<a id="sym-1269938"></a>

## IMPLEMENT_MODULE

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FD3D12DynamicRHIModule,D3D12RHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1269939"></a>

## D3D12RHI_ShouldCreateWithWarp

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 28 · prototype

```
bool D3D12RHI_ShouldCreateWithWarp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1269940"></a>

## D3D12RHI_AllowSoftwareFallback

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 29 · prototype

```
bool D3D12RHI_AllowSoftwareFallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1269941"></a>

## D3D12RHI_ShouldAllowAsyncResourceCreation

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 30 · prototype

```
bool D3D12RHI_ShouldAllowAsyncResourceCreation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1269942"></a>

## D3D12RHI_ShouldForceCompatibility

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 31 · prototype

```
bool D3D12RHI_ShouldForceCompatibility()
```

Реализация для этой записи пока не установлена.

<a id="sym-1269943"></a>

## FindHighestFeatureLevel

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 128 · function

```
D3D_FEATURE_LEVEL FindHighestFeatureLevel(ID3D12Device * Device,D3D_FEATURE_LEVEL MinFeatureLevel)
```

AST с фрагментами · строки 128–153

```
130 Объявляет — const D3D_FEATURE_LEVEL FeatureLevels[] = { // Add new feature levels that the app supports here. #if D3D12_CORE_ENABLED D3D_FEATURE_LEVEL_12_2, #endif D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_0, D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0 };
143 Объявляет — D3D12_FEATURE_DATA_FEATURE_LEVELS FeatureLevelCaps{};
144 Записывает в FeatureLevelCaps.pFeatureLevelsRequested значение FeatureLevels
145 Записывает в FeatureLevelCaps.NumFeatureLevels значение UE_ARRAY_COUNT(FeatureLevels)
147 Если (SUCCEEDED(Device->CheckFeatureSupport(D3D12_FEATURE_FEATURE_LEVELS, &FeatureLevelCaps, sizeof(FeatureLevelCaps))))
149   Возвращает FeatureLevelCaps.MaxSupportedFeatureLevel
152 Возвращает MinFeatureLevel
```

<a id="sym-1269944"></a>

## FindHighestShaderModel

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 155 · function

```
D3D_SHADER_MODEL FindHighestShaderModel(ID3D12Device * Device)
```

AST с фрагментами · строки 155–186

```
159 Объявляет — const D3D_SHADER_MODEL ShaderModelsToCheck[] = { #if D3D12_CORE_ENABLED D3D_SHADER_MODEL_6_7, D3D_SHADER_MODEL_6_6, #endif D3D_SHADER_MODEL_6_5, D3D_SHADER_MODEL_6_4, D3D_SHADER_MODEL_6_3, D3D_SHADER_MODEL_6_2, D3D_SHADER_MODEL_6_1, D3D_SHADER_MODEL_6_0, };
173 Объявляет — D3D12_FEATURE_DATA_SHADER_MODEL FeatureShaderModel{};
174 Перебор — for (const D3D_SHADER_MODEL ShaderModelToCheck : ShaderModelsToCheck)
176   Записывает в FeatureShaderModel.HighestShaderModel значение ShaderModelToCheck
178   Если (SUCCEEDED(Device->CheckFeatureSupport(D3D12_FEATURE_SHADER_MODEL, &FeatureShaderModel, sizeof(FeatureShaderModel))))
180     Возвращает FeatureShaderModel.HighestShaderModel
185 Возвращает D3D_SHADER_MODEL_5_1
```

<a id="sym-1269945"></a>

## CreateIntelExtensionsContext

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 189 · function

```
INTCExtensionContext * CreateIntelExtensionsContext(ID3D12Device * Device,INTCExtensionInfo & INTCExtensionInfo,uint32 DeviceId)
```

AST · строки 189–268

```
191 Если (FAILED(INTC_LoadExtensionsLibrary(false, (uint32)EGpuVendorId::Intel, DeviceId)))
193   Вызывает UE_LOGF(LogD3D12RHI, Log, "Failed to load Intel Extensions Library!")
194   Возвращает nullptr
197 Объявляет — INTCExtensionVersion* SupportedExtensionsVersions = nullptr;
198 Объявляет — uint32_t SupportedExtensionsVersionCount = 0;
199 Если ( SUCCEEDED( INTC_D3D12_GetSupportedVersions( Device, nullptr, &SupportedExtensionsVersionCount ) ) )
201   Записывает в SupportedExtensionsVersions значение new INTCExtensionVersion[ SupportedExtensionsVersionCount ]{}
203   Если ( SUCCEEDED( INTC_D3D12_GetSupportedVersions( Device, SupportedExtensionsVersions, &SupportedExtensionsVersionCount ) ) && SupportedExtensionsVersions != nullptr )
206     Цикл — for( uint32_t i = 0; i < SupportedExtensionsVersionCount; i++ )
208       Вызывает CA_SUPPRESS( 6385 )
209       Если ( MatchIntelExtensionVersion( SupportedExtensionsVersions[ i ] ) )
211         Записывает в INTCExtensionInfo.RequestedExtensionVersion значение SupportedExtensionsVersions[ i ]
218 Если (SupportedExtensionsVersions != nullptr)
220   Операция — delete[] SupportedExtensionsVersions
224 Если (INTCExtensionInfo.RequestedExtensionVersion.HWFeatureLevel == 0 && INTCExtensionInfo.RequestedExtensionVersion.APIVersion == 0 )
227   Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions Framework not supported by driver. Please check if a driver update is available.")
228   Возвращает nullptr
231 Объявляет — INTCExtensionContext* IntelExtensionContext = nullptr;
234 Объявляет — INTCExtensionAppInfo1 AppInfo = GetIntelApplicationInfo();
236 Объявляет — const HRESULT hr = INTC_D3D12_CreateDeviceExtensionContext1(Device, &IntelExtensionContext, &INTCExtensionInfo, &AppInfo);
238 Если (SUCCEEDED(hr))
240   Вызывает UE_LOGF( LogD3D12RHI, Log, "Intel Extensions Framework enabled (version: %u.%u.%u).", INTCExtensionInfo.RequestedExtensionVersion.HWFeatureLevel, INTCExtensionInfo.RequestedExtensionVersion.APIVersion, INTCExtensionInfo.RequestedExtensionVersion.Revision )
245 Иначе
247   Если (hr == E_NOINTERFACE)
249     Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions Framework not supported by driver. Please check if a driver update is available.")
251   Иначе
251     Если (hr == E_INVALIDARG)
253       Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions Framework passed invalid creation arguments.")
255     Иначе
257       Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions Framework failed to initialize. Error code: 0x%08x. Please check if a driver update is available.", hr)
260   Если (IntelExtensionContext)
262     Вызывает DestroyIntelExtensionsContext(IntelExtensionContext)
263     Записывает в IntelExtensionContext значение nullptr
267 Возвращает IntelExtensionContext
```

<a id="sym-1269946"></a>

## DestroyIntelExtensionsContext

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 270 · function

```
void DestroyIntelExtensionsContext(INTCExtensionContext * IntelExtensionContext)
```

AST · строки 270–284

```
272 Если (IntelExtensionContext)
274   Объявляет — const HRESULT hr = INTC_DestroyDeviceExtensionContext(&IntelExtensionContext);
275   Если (SUCCEEDED(hr))
277     Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions Framework unloaded")
279   Иначе
281     Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions Framework error when unloading: 0x%08x", hr)
```

<a id="sym-1269947"></a>

## EnableIntelAtomic64Support

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 286 · function

```
bool EnableIntelAtomic64Support(INTCExtensionContext * IntelExtensionContext,INTCExtensionInfo & INTCExtensionInfo)
```

AST · строки 286–323

```
288 Если (IntelExtensionContext)
290   Объявляет — INTC_D3D12_FEATURE_DATA_D3D12_OPTIONS1 INTCFeatureSupportData;
291   Объявляет — const HRESULT hrCheck = INTC_D3D12_CheckFeatureSupport(IntelExtensionContext, INTC_D3D12_FEATURE_D3D12_OPTIONS1, &INTCFeatureSupportData, sizeof(INTCFeatureSupportData));
293   Если (SUCCEEDED(hrCheck))
295     Если (INTCFeatureSupportData.EmulatedTyped64bitAtomics)
297       Объявляет — INTC_D3D12_FEATURE INTCFeature;
298       Записывает в INTCFeature.EmulatedTyped64bitAtomics значение true
300       Объявляет — const HRESULT hrSet = INTC_D3D12_SetFeatureSupport(IntelExtensionContext, &INTCFeature);
301       Если (SUCCEEDED(hrSet))
303         Записывает в GDX12INTCAtomicUInt64Emulation значение true
304         Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions 64-bit Typed Atomics emulation enabled.")
306       Иначе
308         Вызывает UE_LOGF(LogD3D12RHI, Log, "Failed to enable Intel Extensions 64-bit Typed Atomics emulation, error code: 0x%08x.", hrSet)
311     Иначе
313       Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions 64-bit Typed Atomics emulation not needed.")
316   Иначе
318     Вызывает UE_LOGF(LogD3D12RHI, Log, "Failed to check for Intel Extensions 64-bit Typed Atomics emulation, error code: 0x%08x.", hrCheck)
322 Возвращает GDX12INTCAtomicUInt64Emulation
```

<a id="sym-1269948"></a>

## TryCheckIntelAsyncCompute

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 325 · function

```
bool TryCheckIntelAsyncCompute(ID3D12Device * Device,uint32 DeviceId,bool & bOutSupported)
```

AST · строки 325–351

```
327 Объявляет — bool bSuccess = false;
329 Если (UE::RHICore::AllowVendorDevice())
331   Объявляет — INTCExtensionInfo INTCExtensionInfo{};
332   Если (INTCExtensionContext* IntelExtensionContext = CreateIntelExtensionsContext(Device, INTCExtensionInfo, DeviceId))
334     Объявляет — INTC_D3D12_FEATURE_DATA_D3D12_OPTIONS3 INTCFeatureSupportData;
335     Объявляет — const HRESULT hr = INTC_D3D12_CheckFeatureSupport(IntelExtensionContext, INTC_D3D12_FEATURE_D3D12_OPTIONS3, &INTCFeatureSupportData, sizeof(INTCFeatureSupportData));
336     Записывает в bSuccess значение SUCCEEDED(hr)
337     Если (bSuccess)
339       Вызывает UE_LOGF(LogD3D12RHI, Log, "Intel Extensions AsyncCompute=%d.", INTCFeatureSupportData.AsyncCompute)
340       Записывает в bOutSupported значение INTCFeatureSupportData.AsyncCompute != 0
342     Иначе
344       Вызывает UE_LOGF(LogD3D12RHI, Log, "Failed to check for Intel Extensions AsyncCompute: 0x%08X", hr)
346     Вызывает DestroyIntelExtensionsContext(IntelExtensionContext)
350 Возвращает bSuccess
```

<a id="sym-1269949"></a>

## CheckDeviceForEmulatedAtomic64Support

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 354 · function

```
bool CheckDeviceForEmulatedAtomic64Support(IDXGIAdapter * Adapter,ID3D12Device * Device)
```

AST · строки 354–383

```
356 Объявляет — bool bEmulatedAtomic64Support = false;
358 Ветка препроцессора — #if INTEL_EXTENSIONS
359   Объявляет — DXGI_ADAPTER_DESC AdapterDesc{};
360   Вызывает Adapter->GetDesc(&AdapterDesc)
362   Если ((RHIConvertToGpuVendorId(AdapterDesc.VendorId) == EGpuVendorId::Intel) && UE::RHICore::AllowVendorDevice())
364     Объявляет — INTCExtensionInfo INTCExtensionInfo{};
365     Если (INTCExtensionContext* IntelExtensionContext = CreateIntelExtensionsContext(Device, INTCExtensionInfo, AdapterDesc.DeviceId))
367       Объявляет — INTC_D3D12_FEATURE_DATA_D3D12_OPTIONS1 INTCFeatureSupportData;
368       Объявляет — const HRESULT hr = INTC_D3D12_CheckFeatureSupport(IntelExtensionContext, INTC_D3D12_FEATURE_D3D12_OPTIONS1, &INTCFeatureSupportData, sizeof(INTCFeatureSupportData));
369       Если (SUCCEEDED(hr))
371         Записывает в bEmulatedAtomic64Support значение INTCFeatureSupportData.EmulatedTyped64bitAtomics
373       Иначе
375         Вызывает UE_LOGF(LogD3D12RHI, Log, "Failed to check for Intel Extensions 64-bit Typed Atomics emulation.")
377       Вызывает DestroyIntelExtensionsContext(IntelExtensionContext)
382 Возвращает bEmulatedAtomic64Support
```

<a id="sym-1269950"></a>

## ShouldCheckBindlessSupport

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 385 · function

```
bool ShouldCheckBindlessSupport(EShaderPlatform ShaderPlatform)
```

AST · строки 385–389

```
388 Возвращает UE::RHICore::GetBindlessConfigurationOnStartup(ShaderPlatform) > ERHIBindlessConfiguration::RayTracing
```

<a id="sym-1269951"></a>

## FindMaxRHIFeatureLevel

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 391 · function

```
ERHIFeatureLevel::Type FindMaxRHIFeatureLevel(D3D_FEATURE_LEVEL InMaxFeatureLevel,D3D_SHADER_MODEL InMaxShaderModel,D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,bool bSupportsWaveOps,bool bSupportsAtomic64)
```

AST · строки 391–426

```
393 Объявляет — ERHIFeatureLevel::Type MaxRHIFeatureLevel = ERHIFeatureLevel::Num;
395 Если (InMaxFeatureLevel >= D3D_FEATURE_LEVEL_12_0 && InMaxShaderModel >= D3D_SHADER_MODEL_6_6)
397   Объявляет — bool bHighEnoughBindingTier = true;
398   Если (ShouldCheckBindlessSupport(SP_PCD3D_SM6))
400     Записывает в bHighEnoughBindingTier значение ResourceBindingTier >= D3D12_RESOURCE_BINDING_TIER_3
402   Иначе
404     Записывает в bHighEnoughBindingTier значение ResourceBindingTier >= D3D12_RESOURCE_BINDING_TIER_2
407   Если (bSupportsWaveOps && bHighEnoughBindingTier && bSupportsAtomic64)
409     Если (FParse::Param(FCommandLine::Get(), TEXT("ForceDisableSM6")))
411       Вызывает UE_LOGF(LogD3D12RHI, Log, "ERHIFeatureLevel::SM6 disabled via -ForceDisableSM6")
413     Иначе
415       Записывает в MaxRHIFeatureLevel значение ERHIFeatureLevel::SM6
420 Если (MaxRHIFeatureLevel == ERHIFeatureLevel::Num && InMaxFeatureLevel >= D3D_FEATURE_LEVEL_11_0)
422   Записывает в MaxRHIFeatureLevel значение ERHIFeatureLevel::SM5
425 Возвращает MaxRHIFeatureLevel
```

<a id="sym-1269952"></a>

## GetResourceTiers

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 428 · function

```
void GetResourceTiers(ID3D12Device * Device,D3D12_RESOURCE_BINDING_TIER & OutResourceBindingTier,D3D12_RESOURCE_HEAP_TIER & OutResourceHeapTier)
```

AST · строки 428–435

```
430 Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS D3D12Caps{};
431 Вызывает Device->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS, &D3D12Caps, sizeof(D3D12Caps))
433 Записывает в OutResourceBindingTier значение D3D12Caps.ResourceBindingTier
434 Записывает в OutResourceHeapTier значение D3D12Caps.ResourceHeapTier
```

<a id="sym-1269953"></a>

## GetSupportsWaveOps

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 437 · function

```
bool GetSupportsWaveOps(ID3D12Device * Device)
```

AST · строки 437–443

```
439 Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS1 D3D12Caps1{};
440 Вызывает Device->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS1, &D3D12Caps1, sizeof(D3D12Caps1))
442 Возвращает D3D12Caps1.WaveOps
```

<a id="sym-1269954"></a>

## GetSupportsAtomic64

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 445 · function

```
bool GetSupportsAtomic64(IDXGIAdapter * Adapter,ID3D12Device * Device)
```

AST · строки 445–451

```
447 Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS9 D3D12Caps9{};
448 Вызывает Device->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS9, &D3D12Caps9, sizeof(D3D12Caps9))
450 Возвращает (D3D12Caps9.AtomicInt64OnTypedResourceSupported || CheckDeviceForEmulatedAtomic64Support(Adapter, Device))
```

<a id="sym-1269955"></a>

## GetDeviceArchitectureInformation

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 453 · function

```
bool GetDeviceArchitectureInformation(ID3D12Device * device,bool & OutTileBasedRenderer,bool & OutUMA,bool & OutCacheCoherentUMA)
```

AST · строки 453–464

```
455 Объявляет — D3D12_FEATURE_DATA_ARCHITECTURE data = { 0 };
456 Если (SUCCEEDED(device->CheckFeatureSupport(D3D12_FEATURE_ARCHITECTURE, &data, sizeof(D3D12_FEATURE_DATA_ARCHITECTURE))))
458   Записывает в OutTileBasedRenderer значение (bool)(data.TileBasedRenderer)
459   Записывает в OutUMA значение (bool)(data.UMA)
460   Записывает в OutCacheCoherentUMA значение (bool)(data.CacheCoherentUMA)
461   Возвращает true
463 Возвращает false
```

<a id="sym-1269956"></a>

## GetSupportGPUUploadHeaps

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 466 · function

```
bool GetSupportGPUUploadHeaps(ID3D12Device * device)
```

AST · строки 466–476

```
468 Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS16 options16 = {};
470 Если (SUCCEEDED(device->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS16, &options16, sizeof(options16))))
472   Возвращает (bool)(options16.GPUUploadHeapSupported)
475 Возвращает false
```

<a id="sym-1269957"></a>

## SafeTestD3D12CreateDevice

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 482 · function

```
bool SafeTestD3D12CreateDevice(IDXGIAdapter * Adapter,const DXGI_ADAPTER_DESC & AdapterDesc,FD3D12DeviceBasicInfo & OutInfo)
```

AST · строки 482–520

```
484 Объявляет — constexpr D3D_FEATURE_LEVEL MinFeatureLevel = D3D_FEATURE_LEVEL_11_0;
486 Объявляет — const uint64 Luid = BitCast<uint64>(AdapterDesc.AdapterLuid);
487 Объявляет — ID3D12Device* Device = FWindowsD3D::FindCachedD3D12AdapterDevice(Luid);
488 Если (!Device)
490   Объявляет — TRefCountPtr<ID3D12Device> DevicePtr;
491   Объявляет — const HRESULT D3D12CreateDeviceResult = D3D12CreateDevice(Adapter, MinFeatureLevel, IID_PPV_ARGS(DevicePtr.GetInitReference()));
492   Если (FAILED(D3D12CreateDeviceResult))
494     Вызывает UE_LOGF(LogD3D12RHI, Log, "D3D12CreateDevice failed with code 0x%08X", static_cast<int32>(D3D12CreateDeviceResult))
495     Возвращает false
498   Записывает в Device значение DevicePtr.GetReference()
499   Вызывает FWindowsD3D::CacheD3D12AdapterDevice(Luid, MoveTemp(DevicePtr))
502 Записывает в OutInfo.MaxFeatureLevel значение FindHighestFeatureLevel(Device, MinFeatureLevel)
503 Записывает в OutInfo.MaxShaderModel значение FindHighestShaderModel(Device)
504 Вызывает GetResourceTiers(Device, OutInfo.ResourceBindingTier, OutInfo.ResourceHeapTier)
505 Записывает в OutInfo.NumDeviceNodes значение Device->GetNodeCount()
507 Записывает в OutInfo.bSupportsWaveOps значение GetSupportsWaveOps(Device)
508 Записывает в OutInfo.bSupportsAtomic64 значение GetSupportsAtomic64(Adapter, Device)
510 Записывает в OutInfo.MaxRHIFeatureLevel значение FindMaxRHIFeatureLevel(OutInfo.MaxFeatureLevel, OutInfo.MaxShaderModel, OutInfo.ResourceBindingTier, OutInfo.bSupportsWaveOps, OutInfo.bSupportsAtomic64)
512 Если (!GetDeviceArchitectureInformation(Device, OutInfo.bTileBasedRenderer, OutInfo.bUMA, OutInfo.bCacheCoherentUMA))
514   Записывает в OutInfo.bTileBasedRenderer значение OutInfo.bUMA = OutInfo.bCacheCoherentUMA = false
517 Записывает в OutInfo.bSupportsGPUUploadHeaps значение GetSupportGPUUploadHeaps(Device)
519 Возвращает true
```

<a id="sym-1269958"></a>

## SupportsDepthBoundsTest

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 522 · function

```
bool SupportsDepthBoundsTest(FD3D12DynamicRHI * D3DRHI)
```

AST · строки 522–528

```
525 Вызывает check(D3DRHI && D3DRHI->HasAdapter())
527 Возвращает D3DRHI->GetAdapter().IsDepthBoundsTestSupported()
```

<a id="sym-1269959"></a>

## MakeColorSpaceFromDXGI

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 530 · function

```
UE::Color::FColorSpace MakeColorSpaceFromDXGI(const DXGI_OUTPUT_DESC1 & OutputDesc)
```

AST · строки 530–537

```
532 Возвращает UE::Color::FColorSpace( FVector2d(OutputDesc.RedPrimary[0], OutputDesc.RedPrimary[1]), FVector2d(OutputDesc.GreenPrimary[0], OutputDesc.GreenPrimary[1]), FVector2d(OutputDesc.BluePrimary[0], OutputDesc.BluePrimary[1]), FVector2d(OutputDesc.WhitePoint[0], OutputDesc.WhitePoint[1]))
```

<a id="sym-1269960"></a>

## FD3D12DynamicRHI::SetupDisplayHDRMetaData

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 539 · function

```
bool FD3D12DynamicRHI::SetupDisplayHDRMetaData()
```

AST · строки 539–630

```
542 Вызывает check(HasAdapter())
544 Объявляет — TArray<TRefCountPtr<IDXGIAdapter> > DXGIAdapters;
546 Объявляет — FD3D12Adapter& CurrentAdapter = *ChosenAdapter.Get();
547 Вызывает DXGIAdapters.Add(CurrentAdapter.GetAdapter())
548 Объявляет — const bool bStaleAdapters = CurrentAdapter.GetDXGIFactory2() && !CurrentAdapter.GetDXGIFactory2()->IsCurrent();
550 Ветка препроцессора — #if PLATFORM_WINDOWS
552   Если (bStaleAdapters)
554     Если (!DXGIFactoryForDisplayList.IsValid() || !DXGIFactoryForDisplayList->IsCurrent())
556       Вызывает FD3D12Adapter::CreateDXGIFactory(DXGIFactoryForDisplayList, false)
559     Если (DXGIFactoryForDisplayList.IsValid() && DXGIFactoryForDisplayList->IsCurrent())
561       Вызывает DXGIAdapters.Empty()
562       Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
563       Цикл — for (uint32 AdapterIndex = 0; DXGIFactoryForDisplayList->EnumAdapters(AdapterIndex, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
565         Вызывает DXGIAdapters.Add(TempAdapter)
571 Вызывает DisplayList.Empty()
573 Объявляет — bool bSupportsHDROutput = false;
574 Объявляет — const int32 NumDXGIAdapters = DXGIAdapters.Num();
575 Цикл — for (int32 AdapterIndex = 0; AdapterIndex < NumDXGIAdapters; ++AdapterIndex)
577   Объявляет — IDXGIAdapter* DXGIAdapter = DXGIAdapters[AdapterIndex];
579   Цикл — for (uint32 DisplayIndex = 0; true; ++DisplayIndex)
581     Объявляет — TRefCountPtr<IDXGIOutput> DXGIOutput;
582     Если (S_OK != DXGIAdapter->EnumOutputs(DisplayIndex, DXGIOutput.GetInitReference()))
584       Выходит из ближайшего цикла или switch — break;
587     Объявляет — TRefCountPtr<IDXGIOutput6> Output6;
588     Если (SUCCEEDED(DXGIOutput->QueryInterface(IID_PPV_ARGS(Output6.GetInitReference()))))
590       Объявляет — DXGI_OUTPUT_DESC1 OutputDesc;
591       Вызывает VERIFYD3D12RESULT(Output6->GetDesc1(&OutputDesc))
594       Объявляет — const bool bDisplaySupportsHDROutput = (OutputDesc.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020);
595       Если (bDisplaySupportsHDROutput)
597         Вызывает UE_LOGF(LogD3D12RHI, Log, "HDR output is supported on adapter %i, display %u:", AdapterIndex, DisplayIndex)
598         Вызывает UE_LOGF(LogD3D12RHI, Log, "\t\tMinLuminance = %f", OutputDesc.MinLuminance)
599         Вызывает UE_LOGF(LogD3D12RHI, Log, "\t\tMaxLuminance = %f", OutputDesc.MaxLuminance)
600         Вызывает UE_LOGF(LogD3D12RHI, Log, "\t\tMaxFullFrameLuminance = %f", OutputDesc.MaxFullFrameLuminance)
602         Записывает в bSupportsHDROutput значение true
605       Объявляет — FDisplayInformation& DisplayInformation = DisplayList.Emplace_GetRef();
606       Записывает в DisplayInformation.bHDRSupported значение bDisplaySupportsHDROutput
607       Объявляет — const RECT& DisplayCoords = OutputDesc.DesktopCoordinates;
608       Записывает в DisplayInformation.DesktopCoordinates значение FIntRect(DisplayCoords.left, DisplayCoords.top, DisplayCoords.right, DisplayCoords.bottom)
609       Записывает в DisplayInformation.MinimumLuminanceInNits значение OutputDesc.MinLuminance
610       Записывает в DisplayInformation.MaximumLuminanceInNits значение OutputDesc.MaxLuminance ? OutputDesc.MaxLuminance : (bDisplaySupportsHDROutput ? 1000.f : 100.f)
613       Записывает в DisplayInformation.MaximumFullFrameLuminanceInNits значение OutputDesc.MaxFullFrameLuminance ? OutputDesc.MaxFullFrameLuminance : (bDisplaySupportsHDROutput ? 600.f : 100.f)
616       Объявляет — const bool bIsGamutValid = OutputDesc.RedPrimary[0] && OutputDesc.RedPrimary[1] && OutputDesc.GreenPrimary[0] && OutputDesc.GreenPrimary[1] && OutputDesc.BluePrimary[0] && OutputDesc.BluePrimary[1] && OutputDesc.WhitePoint[0] && OutputDesc.WhitePoint[1];
620       Записывает в DisplayInformation.LimitingColorSpace значение bIsGamutValid ? MakeColorSpaceFromDXGI(OutputDesc) : (bDisplaySupportsHDROutput ? UE::Color::FColorSpace::GetP3D65() : UE::Color::FColorSpace::GetSRGB())
629 Возвращает bSupportsHDROutput
```

<a id="sym-1269961"></a>

## FD3D12DynamicRHI::RHIHandleDisplayChange

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 633 · function

```
void FD3D12DynamicRHI::RHIHandleDisplayChange()
```

AST · строки 633–642

```
635 Вызывает RHIBlockUntilGPUIdle()
636 Записывает в GRHISupportsHDROutput значение SetupDisplayHDRMetaData()
637 Ветка препроцессора — #if WITH_ENGINE
639   Объявляет — extern void HDRSettingChangedSinkCallback();
640   Вызывает HDRSettingChangedSinkCallback()
```

<a id="sym-1269962"></a>

## IsAdapterBlocked

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 645 · function

```
bool IsAdapterBlocked(const FD3D12Adapter * InAdapter)
```

AST · строки 645–669

```
647 Ветка препроцессора — #if !UE_BUILD_SHIPPING
648   Если (InAdapter)
650     Объявляет — FString BlockedIHVString;
651     Если (GConfig->GetString(TEXT("SystemSettings"), TEXT("RHI.BlockIHVD3D12"), BlockedIHVString, GEngineIni))
653       Объявляет — TArray<FString> BlockedIHVs;
654       Вызывает BlockedIHVString.ParseIntoArray(BlockedIHVs, TEXT(","))
656       Объявляет — const TCHAR* VendorId = RHIVendorIdToString(EGpuVendorId(InAdapter->GetD3DAdapterDesc().VendorId));
657       Перебор — for (const FString& BlockedVendor : BlockedIHVs)
659         Если (BlockedVendor.Equals(VendorId, ESearchCase::IgnoreCase))
661           Возвращает true
668 Возвращает false
```

<a id="sym-1269963"></a>

## GetAdapterMaxFeatureLevel

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 671 · function

```
ERHIFeatureLevel::Type GetAdapterMaxFeatureLevel(const FD3D12Adapter * InAdapter)
```

AST · строки 671–682

```
673 Если (InAdapter)
675   Если (const FD3D12AdapterDesc& Desc = InAdapter->GetDesc(); Desc.IsValid())
677     Возвращает Desc.MaxRHIFeatureLevel
681 Возвращает ERHIFeatureLevel::Num
```

<a id="sym-1269964"></a>

## IsAdapterSupported

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 684 · function

```
bool IsAdapterSupported(const FD3D12Adapter * InAdapter,ERHIFeatureLevel::Type InRequestedFeatureLevel)
```

AST · строки 684–688

```
686 Объявляет — const ERHIFeatureLevel::Type AdapterMaxFeatureLevel = GetAdapterMaxFeatureLevel(InAdapter);
687 Возвращает AdapterMaxFeatureLevel != ERHIFeatureLevel::Num && AdapterMaxFeatureLevel >= InRequestedFeatureLevel
```

<a id="sym-1269965"></a>

## CheckIfAgilitySDKLoaded

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 691 · function

```
bool CheckIfAgilitySDKLoaded()
```

AST · строки 691–696

```
693 Объявляет — const TCHAR* AgilitySDKDllName = TEXT("D3D12Core.dll");
694 Объявляет — HMODULE AgilitySDKDllHandle = ::GetModuleHandle(AgilitySDKDllName);
695 Возвращает AgilitySDKDllHandle != NULL
```

<a id="sym-1269966"></a>

## FD3D12DynamicRHIModule::IsSupported

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 699 · function

```
bool FD3D12DynamicRHIModule::IsSupported(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST · строки 699–758

```
701 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12DynamicRHIModule::IsSupported)
705 Если (!FPlatformMisc::VerifyWindowsVersion(10, 0, 15063))
707   Вызывает UE_LOGF(LogD3D12RHI, Warning, "Missing full support for Direct3D 12. Update to Windows 1703 or newer for D3D12 support.")
708   Возвращает false
712 Если (!ChosenAdapter.IsValid())
714   Вызывает FindAdapter()
717 Если (!ChosenAdapter.IsValid())
719   Вызывает UE_LOGF(LogD3D12RHI, Log, "No adapters were found.")
720   Возвращает false
723 Объявляет — const FD3D12Adapter* const Adapter = ChosenAdapter.Get();
724 Если (!Adapter || !Adapter->GetDesc().IsValid())
726   Вызывает UE_LOGF(LogD3D12RHI, Log, "Adapter was not found")
727   Возвращает false
730 Если (IsAdapterBlocked(Adapter))
732   Вызывает UE_LOGF(LogD3D12RHI, Log, "Adapter was blocked by RHI.BlockIHVD3D12")
733   Возвращает false
736 Если (!IsAdapterSupported(Adapter, RequestedFeatureLevel))
738   Объявляет — auto GetFeatureLevelNameInline = [](ERHIFeatureLevel::Type InFeatureLevel) { FString FeatureLevelName; ::GetFeatureLevelName(InFeatureLevel, FeatureLevelName); return FeatureLevelName; };
745   Объявляет — const FString SupportedFeatureLevelName = GetFeatureLevelNameInline(GetAdapterMaxFeatureLevel(Adapter));
746   Объявляет — const FString RequestedFeatureLevelName = GetFeatureLevelNameInline(RequestedFeatureLevel);
748   Вызывает UE_LOGF(LogD3D12RHI, Log, "Adapter only supports up to Feature Level '%ls', requested Feature Level was '%ls'", *SupportedFeatureLevelName, *RequestedFeatureLevelName )
754   Возвращает false
757 Возвращает true
```

<a id="sym-1269967"></a>

## FD3D12DynamicRHIModule::IsSupported::__anon44c8acd60102

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 739 · function

```
FD3D12DynamicRHIModule::IsSupported::__anon44c8acd60102(ERHIFeatureLevel::Type InFeatureLevel)
```

Лямбда AST · строки 739–743

```
738 Захват лямбды — []
740 Объявляет — FString FeatureLevelName;
741 Вызывает ::GetFeatureLevelName(InFeatureLevel, FeatureLevelName)
742 Возвращает FeatureLevelName
```

<a id="sym-1269968"></a>

## D3D12RHI::GetFeatureLevelString

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 762 · function

```
const TCHAR * D3D12RHI::GetFeatureLevelString(D3D_FEATURE_LEVEL FeatureLevel)
```

AST · строки 762–780

```
764 Выбор ветви — switch (FeatureLevel)
766   Ветка D3D_FEATURE_LEVEL_9_1
766     Возвращает TEXT("9_1")
767   Ветка D3D_FEATURE_LEVEL_9_2
767     Возвращает TEXT("9_2")
768   Ветка D3D_FEATURE_LEVEL_9_3
768     Возвращает TEXT("9_3")
769   Ветка D3D_FEATURE_LEVEL_10_0
769     Возвращает TEXT("10_0")
770   Ветка D3D_FEATURE_LEVEL_10_1
770     Возвращает TEXT("10_1")
771   Ветка D3D_FEATURE_LEVEL_11_0
771     Возвращает TEXT("11_0")
772   Ветка D3D_FEATURE_LEVEL_11_1
772     Возвращает TEXT("11_1")
773   Ветка D3D_FEATURE_LEVEL_12_0
773     Возвращает TEXT("12_0")
774   Ветка D3D_FEATURE_LEVEL_12_1
774     Возвращает TEXT("12_1")
775   Ветка препроцессора — #if D3D12_CORE_ENABLED
776     Ветка D3D_FEATURE_LEVEL_12_2
776       Возвращает TEXT("12_2")
779 Возвращает TEXT("X_X")
```

<a id="sym-1269969"></a>

## CountAdapterOutputs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 783 · function

```
uint32 CountAdapterOutputs(TRefCountPtr<IDXGIAdapter> & Adapter)
```

AST · строки 783–798

```
785 Объявляет — uint32 OutputCount = 0;
786 Цикл — for (;;)
788   Объявляет — TRefCountPtr<IDXGIOutput> Output;
789   Объявляет — HRESULT hr = Adapter->EnumOutputs(OutputCount, Output.GetInitReference());
790   Если (FAILED(hr))
792     Выходит из ближайшего цикла или switch — break;
794   Операция — ++OutputCount
797 Возвращает OutputCount
```

<a id="sym-1269970"></a>

## FD3D12DynamicRHIModule::FindAdapter

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 800 · function

```
void FD3D12DynamicRHIModule::FindAdapter()
```

AST · строки 800–955

```
803 Вызывает check(!ChosenAdapter.IsValid())
805 Ветка препроцессора — #if !UE_BUILD_SHIPPING
806   Если (CVarExperimentalShaderModels.GetValueOnAnyThread() == 1)
810     Объявляет — UUID ExperimentalFeatures[] = { D3D12ExperimentalShaderModels };
814     Объявляет — HRESULT hr = D3D12EnableExperimentalFeatures(UE_ARRAY_COUNT(ExperimentalFeatures), ExperimentalFeatures, nullptr, nullptr);
815     Если (SUCCEEDED(hr))
817       Вызывает UE_LOGF(LogD3D12RHI, Log, "D3D12 experimental shader models enabled")
823 Объявляет — TRefCountPtr<IDXGIFactory4> DXGIFactory4;
824 Ветка препроцессора — #if !defined(D3D12_CUSTOM_VIEWPORT_CONSTRUCTOR) || !D3D12_CUSTOM_VIEWPORT_CONSTRUCTOR
825   Записывает в bIsQuadBufferStereoEnabled значение FParse::Param(FCommandLine::Get(), TEXT("quad_buffer_stereo"))
826   Вызывает verify(SUCCEEDED(CreateDXGIFactory1(IID_PPV_ARGS(DXGIFactory4.GetInitReference()))))
828 Если (!DXGIFactory4)
830   Завершает вызов без значения
833 Объявляет — TRefCountPtr<IDXGIFactory6> DXGIFactory6;
834 Вызывает DXGIFactory4->QueryInterface(IID_PPV_ARGS(DXGIFactory6.GetInitReference()))
837 Ветка препроцессора — #if WITH_ENGINE
838   Объявляет — const uint64 HmdGraphicsAdapterLuid = IHeadMountedDisplayModule::IsAvailable() ? IHeadMountedDisplayModule::Get().GetGraphicsAdapterLuid() : 0;
839   Ветка препроцессора — #else
840     Объявляет — const uint64 HmdGraphicsAdapterLuid = 0;
842 Объявляет — const uint64 AdapterLuid = FWindowsD3D::ChooseD3D12Adapter(HmdGraphicsAdapterLuid);
844 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
846 Объявляет — int GpuPreferenceInt = DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE;
847 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-gpupreference="), GpuPreferenceInt)
848 Объявляет — DXGI_GPU_PREFERENCE GpuPreference;
849 Выбор ветви — switch(GpuPreferenceInt)
851   Ветка 1
851     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_MINIMUM_POWER
851     Выходит из ближайшего цикла или switch — break;
852   Ветка 2
852     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE
852     Выходит из ближайшего цикла или switch — break;
853   Ветка default
853     Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_UNSPECIFIED
853     Выходит из ближайшего цикла или switch — break;
857 Цикл — for (uint32 AdapterIndex = 0; FD3D12AdapterDesc::EnumAdapters(AdapterIndex, GpuPreference, DXGIFactory4, DXGIFactory6, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
860   Если (TempAdapter)
862     Объявляет — FD3D12DeviceBasicInfo DeviceInfo;
863     Объявляет — DXGI_ADAPTER_DESC AdapterDesc{};
864     Вызывает VERIFYD3D12RESULT(TempAdapter->GetDesc(&AdapterDesc))
866     Если (SafeTestD3D12CreateDevice(TempAdapter, AdapterDesc, DeviceInfo))
868       Вызывает check(DeviceInfo.NumDeviceNodes > 0)
870       Объявляет — const uint32 OutputCount = CountAdapterOutputs(TempAdapter);
872       Вызывает UE_LOGF(LogD3D12RHI, Log, "Found D3D12 adapter %u: %ls (VendorId: %04x, DeviceId: %04x, SubSysId: %04x, Revision: %04x", AdapterIndex, AdapterDesc.Description, AdapterDesc.VendorId, AdapterDesc.DeviceId, AdapterDesc.SubSysId, AdapterDesc.Revision )
878       Вызывает UE_LOGF(LogD3D12RHI, Log, "  Max supported Feature Level %ls, shader model %d.%d, binding tier %d, wave ops %ls, atomic64 %ls", GetFeatureLevelString(DeviceInfo.MaxFeatureLevel), (DeviceInfo.MaxShaderModel >> 4), (DeviceInfo.MaxShaderModel & 0xF), DeviceInfo.ResourceBindingTier, DeviceInfo.bSupportsWaveOps ? TEXT("supported") : TEXT("unsupported"), DeviceInfo.bSupportsAtomic64 ? TEXT("supported") : TEXT("unsupported") )
887       Вызывает UE_LOGF(LogD3D12RHI, Log, "  Adapter has %uMB of dedicated video memory, %uMB of dedicated system memory, and %uMB of shared system memory, %d output[s], TileBased:%ls UMA:%ls CacheCoherentUMA:%ls GPU Upload Heaps:%ls", (uint32)(AdapterDesc.DedicatedVideoMemory / (1024 * 1024)), (uint32)(AdapterDesc.DedicatedSystemMemory / (1024 * 1024)), (uint32)(AdapterDesc.SharedSystemMemory / (1024 * 1024)), OutputCount, DeviceInfo.bTileBasedRenderer ? TEXT("true") : TEXT("false"), DeviceInfo.bUMA ? TEXT("true") : TEXT("false"), DeviceInfo.bCacheCoherentUMA ? TEXT("true") : TEXT("false"), DeviceInfo.bSupportsGPUUploadHeaps ? TEXT("true") : TEXT("false") )
899       Объявляет — const bool bIsWARP = (RHIConvertToGpuVendorId(AdapterDesc.VendorId) == EGpuVendorId::Microsoft);
901       Если (!bIsWARP)
903         Объявляет — const FGPUDriverInfo GPUDriverInfo = FPlatformMisc::GetGPUDriverInfo(AdapterDesc.Description, false);
904         Вызывает UE_LOGF(LogD3D12RHI, Log, "  Driver Version: %ls (internal:%ls, unified:%ls)", *GPUDriverInfo.UserDriverVersion, *GPUDriverInfo.InternalDriverVersion, *GPUDriverInfo.GetUnifiedDriverVersion())
905         Вызывает UE_LOGF(LogD3D12RHI, Log, "     Driver Date: %ls", *GPUDriverInfo.DriverDate)
907       Иначе
909         Объявляет — const TCHAR* WarpDllName = TEXT("d3d10warp.dll");
910         Объявляет — void* WarpDllHandle = FPlatformProcess::GetDllHandle(WarpDllName);
911         Если (WarpDllHandle)
913           Объявляет — const uint64 WarpVersion = FPlatformMisc::GetFileVersion(WarpDllName);
914           Объявляет — const uint64 Major = ((WarpVersion >> 48) & 0xffff);
915           Объявляет — const uint64 Minor = ((WarpVersion >> 32) & 0xffff);
916           Объявляет — const uint64 Build = ((WarpVersion >> 16) & 0xffff);
917           Объявляет — const uint64 Revision = (WarpVersion & 0xffff);
918           Вызывает UE_LOGF(LogD3D12RHI, Log, "  D3D10Warp Version: %lld.%lld.%lld.%lld", Major, Minor, Build, Revision)
922       Объявляет — FD3D12AdapterDesc CurrentAdapter(AdapterDesc, AdapterIndex, DeviceInfo);
924       Записывает в CurrentAdapter.NumDeviceNodes значение DeviceInfo.NumDeviceNodes
925       Записывает в CurrentAdapter.GpuPreference значение GpuPreference
927       Если (!FMemory::Memcmp(&AdapterLuid, &AdapterDesc.AdapterLuid, sizeof(LUID)))
929         Записывает в ChosenAdapter значение MakeShareable(new FWindowsD3D12Adapter(CurrentAdapter))
936 Ветка препроцессора — #if D3D12_CORE_ENABLED
937   Вызывает UE_LOGF(LogD3D12RHI, Log, "DirectX Agility SDK runtime %ls.", CheckIfAgilitySDKLoaded() ? TEXT("found") : TEXT("not found"))
940 Если (ChosenAdapter.IsValid() && ChosenAdapter->GetDesc().IsValid())
942   Вызывает UE_LOGF(LogD3D12RHI, Log, "Chosen D3D12 Adapter Id = %u", ChosenAdapter->GetAdapterIndex())
944   Объявляет — const DXGI_ADAPTER_DESC& AdapterDesc = ChosenAdapter->GetD3DAdapterDesc();
945   Записывает в GRHIVendorId значение AdapterDesc.VendorId
946   Записывает в GRHIAdapterName значение AdapterDesc.Description
947   Записывает в GRHIDeviceId значение AdapterDesc.DeviceId
948   Записывает в GRHIDeviceRevision значение AdapterDesc.Revision
949   Записывает в GRHIGlobals.GpuInfo.DedicatedVideoMemory значение AdapterDesc.DedicatedVideoMemory
951 Иначе
953   Вызывает UE_LOGF(LogD3D12RHI, Error, "Failed to choose a D3D12 Adapter.")
```

<a id="sym-1269971"></a>

## FD3D12DynamicRHIModule::CreateRHI

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 957 · function

```
FDynamicRHI * FD3D12DynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST · строки 957–1032

```
959 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
960 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_PCD3D_ES3_1
961 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
962 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_PCD3D_SM5
963 Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_NumPlatforms
964 Если (IsAdapterSupported(ChosenAdapter.Get(), ERHIFeatureLevel::SM6))
966   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_PCD3D_SM6
969 Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel;
970 Если (!GIsEditor && RHIGetPreviewFeatureLevel(PreviewFeatureLevel))
972   Вызывает check(PreviewFeatureLevel == ERHIFeatureLevel::ES3_1)
975   Записывает в GMaxRHIFeatureLevel значение PreviewFeatureLevel
977 Иначе
979   Записывает в GMaxRHIFeatureLevel значение RequestedFeatureLevel
982 Если (!ensure(GMaxRHIFeatureLevel < ERHIFeatureLevel::Num))
984   Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM5
987 Записывает в GMaxRHIShaderPlatform значение GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]
988 Вызывает check(GMaxRHIShaderPlatform != SP_NumPlatforms)
990 Ветка препроцессора — #if D3D12RHI_SUPPORTS_WIN_PIX
991   Объявляет — bool bPixEventEnabled = (WindowsPixDllHandle != nullptr);
992   Ветка препроцессора — #else
993     Объявляет — bool bPixEventEnabled = false;
996 Если (ChosenAdapter.IsValid())
998   Объявляет — const FD3D12AdapterDesc& Desc = ChosenAdapter->GetDesc();
999   Объявляет — const bool bIsIntegrated = Desc.bUMA;
1000   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.IntegratedGPU"), bIsIntegrated ? TEXT("true") : TEXT("false"))
1001   Записывает в GRHIDeviceIsIntegrated значение bIsIntegrated
1002   Записывает в GRHIDeviceIsUMASeparateVA значение Desc.bUMA
1003   Записывает в GRHIDeviceIsCacheCoherentUMA значение Desc.bCacheCoherentUMA
1004   Записывает в GRHIDeviceSupportsGPUUploadHeaps значение Desc.bSupportsGPUUploadHeaps
1005   Вызывает UE_LOGF(LogD3D12RHI, Log, "Integrated GPU (iGPU): %ls", GRHIDeviceIsIntegrated ? TEXT("true") : TEXT("false"))
1008 Объявляет — const FString FeatureLevelString = LexToString(GMaxRHIFeatureLevel);
1009 Вызывает UE_LOGF(LogD3D12RHI, Display, "Creating D3D12 RHI with Max Feature Level %ls", *FeatureLevelString)
1011 Записывает в GD3D12RHI значение new FD3D12DynamicRHI(ChosenAdapter, bPixEventEnabled)
1012 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
1013   Если (FParse::Param(FCommandLine::Get(), TEXT("RHIValidation")))
1015     Возвращает new FValidationRHI(GD3D12RHI)
1019 Цикл — for (int32 Index = 0; Index < ERHIFeatureLevel::Num; ++Index)
1021   Если (GShaderPlatformForFeatureLevel[Index] != SP_NumPlatforms)
1023     Вызывает check(GMaxTextureSamplers >= (int32)FDataDrivenShaderPlatformInfo::GetMaxSamplers(GShaderPlatformForFeatureLevel[Index]))
1024     Если (GMaxTextureSamplers < (int32)FDataDrivenShaderPlatformInfo::GetMaxSamplers(GShaderPlatformForFeatureLevel[Index]))
1026       Вызывает UE_LOGF(LogD3D12RHI, Error, "Shader platform requires at least: %d samplers, device supports: %d.", FDataDrivenShaderPlatformInfo::GetMaxSamplers(GShaderPlatformForFeatureLevel[Index]), GMaxTextureSamplers)
1031 Возвращает GD3D12RHI
```

<a id="sym-1269972"></a>

## FD3D12DynamicRHIModule::StartupModule

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1034 · function

```
void FD3D12DynamicRHIModule::StartupModule()
```

AST · строки 1034–1055

```
1036 Ветка препроцессора — #if D3D12RHI_SUPPORTS_WIN_PIX
1037   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
1038     Объявляет — static FString WindowsPixDllRelativePath = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/WinPixEventRuntime/arm64"));
1039     Объявляет — static const TCHAR* WindowsPixDll = TEXT("WinPixEventRuntime.dll");
1040     Ветка препроцессора — #else
1041       Объявляет — static FString WindowsPixDllRelativePath = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/WinPixEventRuntime/x64"));
1042       Объявляет — static const TCHAR* WindowsPixDll = TEXT("WinPixEventRuntime.dll");
1045   Вызывает UE_LOGF(LogD3D12RHI, Log, "Loading %ls for PIX profiling (from %ls).", WindowsPixDll, *WindowsPixDllRelativePath)
1046   Записывает в WindowsPixDllHandle значение FPlatformProcess::GetDllHandle(*FPaths::Combine(WindowsPixDllRelativePath, WindowsPixDll))
1047   Если (WindowsPixDllHandle == nullptr)
1049     Объявляет — const int32 ErrorNum = FPlatformMisc::GetLastError();
1050     Объявляет — TCHAR ErrorMsg[1024];
1051     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, 1024, ErrorNum)
1052     Вызывает UE_LOGF(LogD3D12RHI, Error, "Failed to get %ls handle: %ls (%d)", WindowsPixDll, ErrorMsg, ErrorNum)
```

<a id="sym-1269973"></a>

## FD3D12DynamicRHIModule::ShutdownModule

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1057 · function

```
void FD3D12DynamicRHIModule::ShutdownModule()
```

AST · строки 1057–1066

```
1059 Ветка препроцессора — #if D3D12RHI_SUPPORTS_WIN_PIX
1060   Если (WindowsPixDllHandle)
1062     Вызывает FPlatformProcess::FreeDllHandle(WindowsPixDllHandle)
1063     Записывает в WindowsPixDllHandle значение nullptr
```

<a id="sym-1269974"></a>

## IsRayTracingEmulated

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1068 · function

```
bool IsRayTracingEmulated(uint32 DeviceId)
```

AST · строки 1068–1101

```
1070 Объявляет — uint32 EmulatedRayTracingIds[] = { 0x1B80, // "NVIDIA GeForce GTX 1080" 0x1B81, // "NVIDIA GeForce GTX 1070" 0x1B82, // "NVIDIA GeForce GTX 1070 Ti" 0x1B83, // "NVIDIA GeForce GTX 1060 6GB" 0x1B84, // "NVIDIA GeForce GTX 1060 3GB" 0x1C01, // "NVIDIA GeForce GTX 1050 Ti" 0x1C02, // "NVIDIA GeForce GTX 1060 3GB" 0x1C03, // "NVIDIA GeForce GTX 1060 6GB" 0x1C04, // "NVIDIA GeForce GTX 1060 5GB" 0x1C06, // "NVIDIA GeForce GTX 1060 6GB" 0x1C08, // "NVIDIA GeForce GTX 1050" 0x1C81, // "NVIDIA GeForce GTX 1050" 0x1C82, // "NVIDIA GeForce GTX 1050 Ti" 0x1C83, // "NVIDIA GeForce GTX 1050" 0x1B06, // "NVIDIA GeForce GTX 1080 Ti" 0x1B00, // "NVIDIA TITAN X (Pascal)" 0x1B02, // "NVIDIA TITAN Xp" 0x1D81, // "NVIDIA TITAN V" };
1092 Цикл — for (int Index = 0; Index < UE_ARRAY_COUNT(EmulatedRayTracingIds); ++Index)
1094   Если (DeviceId == EmulatedRayTracingIds[Index])
1096     Возвращает true
1100 Возвращает false
```

<a id="sym-1269975"></a>

## IsNvidiaAmpereGPU

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1103 · function

```
bool IsNvidiaAmpereGPU(uint32 DeviceId)
```

AST · строки 1103–1186

```
1105 Объявляет — uint32 DeviceList[] = { 0x2200, // GA102 0x2204, // GA102 - GeForce RTX 3090 0x2205, // GA102 - GeForce RTX 3080 Ti 20GB 0x2206, // GA102 - GeForce RTX 3080 0x2208, // GA102 - GeForce RTX 3080 Ti 0x220a, // GA102 - GeForce RTX 3080 12GB 0x220d, // GA102 - CMP 90HX 0x2216, // GA102 - GeForce RTX 3080 Lite Hash Rate 0x2230, // GA102GL - RTX A6000 0x2231, // GA102GL - RTX A5000 0x2232, // GA102GL - RTX A4500 0x2233, // GA102GL - RTX A5500 0x2235, // GA102GL - A40 0x2236, // GA102GL - A10 0x2237, // GA102GL - A10G 0x2238, // GA102GL - A10M 0x223f, // GA102G 0x2302, // GA103 0x2321, // GA103 0x2414, // GA103 - GeForce RTX 3060 Ti 0x2420, // GA103M - GeForce RTX 3080 Ti Mobile 0x2460, // GA103M - GeForce RTX 3080 Ti Laptop GPU 0x2482, // GA104 - GeForce RTX 3070 Ti 0x2483, // GA104 0x2484, // GA104 - GeForce RTX 3070 0x2486, // GA104 - GeForce RTX 3060 Ti 0x2487, // GA104 - GeForce RTX 3060 0x2488, // GA104 - GeForce RTX 3070 Lite Hash Rate 0x2489, // GA104 - GeForce RTX 3060 Ti Lite Hash Rate 0x248a, // GA104 - CMP 70HX 0x249c, // GA104M - GeForce RTX 3080 Mobile / Max-Q 8GB/16GB 0x249f, // GA104M 0x24a0, // GA104 - Geforce RTX 3070 Ti Laptop GPU 0x24b0, // GA104GL - RTX A4000 0x24b6, // GA104GLM - RTX A5000 Mobile 0x24b7, // GA104GLM - RTX A4000 Mobile 0x24b8, // GA104GLM - RTX A3000 Mobile 0x24dc, // GA104M - GeForce RTX 3080 Mobile / Max-Q 8GB/16GB 0x24dd, // GA104M - GeForce RTX 3070 Mobile / Max-Q 0x24e0, // GA104M - Geforce RTX 3070 Ti Laptop GPU 0x24fa, // GA104 - RTX A4500 Embedded GPU 0x2501, // GA106 - GeForce RTX 3060 0x2503, // GA106 - GeForce RTX 3060 0x2504, // GA106 - GeForce RTX 3060 Lite Hash Rate 0x2505, // GA106 0x2507, // GA106 - Geforce RTX 3050 0x2520, // GA106M - GeForce RTX 3060 Mobile / Max-Q 0x2523, // GA106M - GeForce RTX 3050 Ti Mobile / Max-Q 0x2531, // GA106 - RTX A2000 0x2560, // GA106M - GeForce RTX 3060 Mobile / Max-Q 0x2563, // GA106M - GeForce RTX 3050 Ti Mobile / Max-Q 0x2571, // GA106 - RTX A2000 12GB 0x2583, // GA107 - GeForce RTX 3050 0x25a0, // GA107M - GeForce RTX 3050 Ti Mobile 0x25a2, // GA107M - GeForce RTX 3050 Mobile 0x25a4, // GA107 0x25a5, // GA107M - GeForce RTX 3050 Mobile 0x25a6, // GA107M - GeForce MX570 0x25a7, // GA107M - GeForce MX570 0x25a9, // GA107M - GeForce RTX 2050 0x25b5, // GA107GLM - RTX A4 Mobile 0x25b8, // GA107GLM - RTX A2000 Mobile 0x25b9, // GA107GLM - RTX A1000 Laptop GPU 0x25e0, // GA107BM - GeForce RTX 3050 Ti Mobile 0x25e2, // GA107BM - GeForce RTX 3050 Mobile 0x25e5, // GA107BM - GeForce RTX 3050 Mobile 0x25f9, // GA107 - RTX A1000 Embedded GPU 0x25fa, // GA107 - RTX A2000 Embedded GPU };
1177 Перебор — for (uint32 KnownDeviceId : DeviceList)
1179   Если (DeviceId == KnownDeviceId)
1181     Возвращает true
1185 Возвращает false
```

<a id="sym-1269976"></a>

## DisableRayTracingSupport

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1188 · function

```
void DisableRayTracingSupport()
```

AST · строки 1188–1199

```
1190 Записывает в GRHISupportsRayTracing значение false
1191 Записывает в GRHISupportsRayTracingPSOAdditions значение false
1192 Записывает в GRHISupportsRayTracingDispatchIndirect значение false
1193 Записывает в GRHISupportsRayTracingAsyncBuildAccelerationStructure значение false
1194 Записывает в GRHISupportsRayTracingAMDHitToken значение false
1195 Записывает в GRHISupportsInlineRayTracing значение false
1196 Записывает в GRHISupportsRayTracingShaders значение false
1198 Записывает в GRHIGlobals.RayTracing.SupportsAsyncRayTraceDispatch значение false
```

<a id="sym-1269977"></a>

## ClearPSODriverCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1201 · function

```
void ClearPSODriverCache()
```

AST · строки 1201–1263

```
1203 Объявляет — FString LocalAppDataFolder = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
1204 Если (!LocalAppDataFolder.IsEmpty())
1206   Объявляет — auto DeleteFolder = [](const FString& PSOFolderPath) { IFileManager& FileManager = IFileManager::Get(); FileManager.DeleteDirectory(*PSOFolderPath, /*RequireExists*/ false, /*Tree*/ true); };
1211   Объявляет — auto ClearFolder = [](const FString& PSOPath, const TCHAR* Extension) { TArray<FString> Files; IFileManager& FileManager = IFileManager::Get(); FileManager.FindFiles(Files, *PSOPath, Extension); for (FString& File : Files) { FString FilePath = FString::Printf(L"%s\\%s", *PSOPath, *File); FileManager.Delete(*FilePath, /*RequireExists*/ false, /*EvenReadOnly*/ true, /*Quiet*/ true); } };
1223   Если (IsRHIDeviceNVIDIA())
1226     Объявляет — FString GlobalPSOPath = FPaths::Combine(*LocalAppDataFolder, TEXT("NVIDIA"), TEXT("DXCache"));
1227     Вызывает ClearFolder(GlobalPSOPath, nullptr)
1229     Объявляет — FString PerDriverPSOPath = FPaths::Combine(*LocalAppDataFolder, TEXT(".."), TEXT("LocalLow"), TEXT("NVIDIA"), TEXT("PerDriverVersion"), TEXT("DXCache"));
1230     Вызывает ClearFolder(PerDriverPSOPath, nullptr)
1232   Иначе
1232     Если (IsRHIDeviceAMD())
1234       Объявляет — FString PSOPath = FPaths::Combine(*LocalAppDataFolder, TEXT("AMD"), TEXT("DxCache"));
1235       Вызывает ClearFolder(PSOPath, nullptr)
1237       Записывает в PSOPath значение FPaths::Combine(*LocalAppDataFolder, TEXT("AMD"), TEXT("DxcCache"))
1238       Вызывает ClearFolder(PSOPath, nullptr)
1240       Записывает в PSOPath значение FPaths::Combine(*LocalAppDataFolder, TEXT(".."), TEXT("LocalLow"), TEXT("AMD"), TEXT("DxCache"))
1241       Вызывает ClearFolder(PSOPath, nullptr)
1243       Записывает в PSOPath значение FPaths::Combine(*LocalAppDataFolder, TEXT(".."), TEXT("LocalLow"), TEXT("AMD"), TEXT("DxcCache"))
1244       Вызывает ClearFolder(PSOPath, nullptr)
1246     Иначе
1246       Если (IsRHIDeviceIntel())
1249         Объявляет — FString PSOPath = FPaths::Combine(*LocalAppDataFolder, TEXT(".."), TEXT("LocalLow"), TEXT("Intel"), TEXT("ShaderCache"));
1250         Вызывает ClearFolder(PSOPath, nullptr)
1252       Иначе
1252         Если (IsRHIDeviceQualcomm())
1255           Объявляет — FString PSOPath = FPaths::Combine(*LocalAppDataFolder, TEXT("D3DSCache"));
1256           Вызывает DeleteFolder(PSOPath)
1259 Иначе
1261   Вызывает UE_LOGF(LogD3D12RHI, Error, "clearPSODriverCache failed: please ensure that LOCALAPPDATA points to C:\\Users\\<username>\\AppData\\Local")
```

<a id="sym-1269978"></a>

## ClearPSODriverCache::__anon44c8acd60202

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1206 · function

```
ClearPSODriverCache::__anon44c8acd60202(const FString& PSOFolderPath)
```

Лямбда AST · строки 1206–1209

```
1206 Захват лямбды — []
1207 Объявляет — IFileManager& FileManager = IFileManager::Get();
1208 Вызывает FileManager.DeleteDirectory(*PSOFolderPath, /*RequireExists*/ false, /*Tree*/ true)
```

<a id="sym-1269979"></a>

## ClearPSODriverCache::__anon44c8acd60302

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1212 · function

```
ClearPSODriverCache::__anon44c8acd60302(const FString& PSOPath, const TCHAR* Extension)
```

Лямбда AST · строки 1212–1221

```
1211 Захват лямбды — []
1213 Объявляет — TArray<FString> Files;
1214 Объявляет — IFileManager& FileManager = IFileManager::Get();
1215 Вызывает FileManager.FindFiles(Files, *PSOPath, Extension)
1216 Перебор — for (FString& File : Files)
1218   Объявляет — FString FilePath = FString::Printf(L"%s\\%s", *PSOPath, *File);
1219   Вызывает FileManager.Delete(*FilePath, /*RequireExists*/ false, /*EvenReadOnly*/ true, /*Quiet*/ true)
```

<a id="sym-1269980"></a>

## FD3D12DynamicRHI::InitializeDeviceAgnosticVendorAPI

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1265 · function

```
void FD3D12DynamicRHI::InitializeDeviceAgnosticVendorAPI()
```

AST · строки 1265–1364

```
1270 Если (!UE::RHICore::AllowVendorDevice())
1272   Завершает вызов без значения
1275 Объявляет — const DXGI_ADAPTER_DESC& AdapterDesc = GetAdapter().GetD3DAdapterDesc();
1277 Ветка препроцессора — #ifdef AMD_AGS_API
1278   Если (IsRHIDeviceAMD())
1280     Вызывает check(AmdAgsContext == nullptr)
1283     Если (agsInitialize(AGS_MAKE_VERSION(AMD_AGS_VERSION_MAJOR, AMD_AGS_VERSION_MINOR, AMD_AGS_VERSION_PATCH), nullptr, &AmdAgsContext, &AmdInfo.AmdGpuInfo) == AGS_SUCCESS)
1285       Записывает в AmdInfo.AmdAgsContext значение AmdAgsContext
1286       Цикл — for (int32 DeviceIndex = 0; DeviceIndex < AmdInfo.AmdGpuInfo.numDevices; DeviceIndex++)
1288         Объявляет — const AGSDeviceInfo& DeviceInfo = AmdInfo.AmdGpuInfo.devices[DeviceIndex];
1289         Если (AdapterDesc.VendorId == DeviceInfo.vendorId && AdapterDesc.DeviceId == DeviceInfo.deviceId)
1291           Объявляет — const uint32 AsicFamily = DeviceInfo.asicFamily;
1292           Вызывает UE_LOGF(LogD3D12RHI, Log, "AMD asicFamily=%u", AsicFamily)
1293           Записывает в GRHIDeviceIsAMDPreGCNArchitecture значение DeviceInfo.asicFamily == AGSDeviceInfo::AsicFamily_PreGCN
1294           Записывает в GRHIGlobals.GpuInfo.AdapterGeneration значение AsicFamily
1298       Если (GRHIDeviceIsAMDPreGCNArchitecture)
1300         Вызывает UE_LOGF(LogD3D12RHI, Log, "AMD Pre GCN architecture detected, some driver workarounds will be in place")
1303     Иначе
1305       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to initialize AMD AGS API")
1307       Вызывает FMemory::Memzero(&AmdInfo, sizeof(AmdInfo))
1310       Записывает в AmdAgsContext значение nullptr
1313   Иначе
1315     Вызывает FMemory::Memzero(&AmdInfo, sizeof(AmdInfo))
1319 Ветка препроцессора — #ifdef NVAPI_INTERFACE
1320   Если (IsRHIDeviceNVIDIA())
1322     Если (NvAPI_Initialize() == NVAPI_OK)
1324       Записывает в bNvAPIInitialized значение true
1326       Объявляет — NvPhysicalGpuHandle GPUHandles[NVAPI_MAX_PHYSICAL_GPUS];
1327       Объявляет — NvU32 NumGPUs = 0;
1328       Если (NvAPI_EnumPhysicalGPUs(GPUHandles, &NumGPUs) == NVAPI_OK)
1330         Цикл — for (NvU32 GPU = 0; GPU < NumGPUs; ++GPU)
1332           Объявляет — const NvPhysicalGpuHandle& GPUHandle = GPUHandles[GPU];
1334           Объявляет — NvU32 Unused = 0, SubsystemId = 0, RevisionId = 0, ExtDeviceId = 0;
1335           Если (NvAPI_GPU_GetPCIIdentifiers(GPUHandle, &Unused, &SubsystemId, &RevisionId, &ExtDeviceId) != NVAPI_OK)
1337             Переходит к следующей итерации — continue;
1340           Если (ExtDeviceId != AdapterDesc.DeviceId || SubsystemId != AdapterDesc.SubSysId || RevisionId != AdapterDesc.Revision)
1342             Переходит к следующей итерации — continue;
1345           Объявляет — NV_GPU_ARCH_INFO ArchInfo;
1346           Записывает в ArchInfo.version значение NV_GPU_ARCH_INFO_VER_2
1347           Если (NvAPI_GPU_GetArchInfo(GPUHandle, &ArchInfo) != NVAPI_OK)
1349             Переходит к следующей итерации — continue;
1352           Объявляет — const uint32 Architecture = ArchInfo.architecture;
1353           Вызывает UE_LOGF(LogD3D12RHI, Log, "NVIDIA Architecture=%u", Architecture)
1354           Записывает в GRHIGlobals.GpuInfo.AdapterGeneration значение Architecture
1358     Иначе
1360       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to initialize NVAPI")
```

<a id="sym-1269981"></a>

## FD3D12DynamicRHI::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1366 · function

```
void FD3D12DynamicRHI::Init()
```

AST с фрагментами · строки 1366–2031

```
1368 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12DynamicRHI::Init)
1370 Ветка препроцессора — #if D3D12RHI_SUPPORTS_WIN_PIX
1372   Если (GAutoAttachPIX || FParse::Param(FCommandLine::Get(), TEXT("attachPIX")))
1375     Если (!FPlatformProcess::GetDllHandle(L"WinPixGpuCapturer.dll"))
1379       Записывает в WinPixGpuCapturerHandle значение PIXLoadLatestWinPixGpuCapturerLibrary()
1384 Вызывает SetupD3D12Debug()
1386 Вызывает check(!GIsRHIInitialized)
1388 Если (FParse::Param(FCommandLine::Get(), TEXT("clearPSODriverCache")))
1390   Вызывает ClearPSODriverCache()
1393 Объявляет — const DXGI_ADAPTER_DESC& AdapterDesc = GetAdapter().GetD3DAdapterDesc();
1395 Вызывает UE_LOGF(LogD3D12RHI, Log, "    GPU DeviceId: 0x%x (for the marketing name, search the web for \"GPU Device Id\")", AdapterDesc.DeviceId)
1399 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
1401   Вызывает check(Adapter->GetDesc().IsValid())
1402   Вызывает Adapter->InitializeDevices()
1405 Если (GDevDisableD3DRuntimeBackgroundThreads)
1407   Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 6
1408     Объявляет — ID3D12Device6* Device6 = GetAdapter().GetD3DDevice6();
1409     Если (Device6)
1411       Объявляет — HRESULT Res = Device6->SetBackgroundProcessingMode( D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_PROFILING_BY_SYSTEM, D3D12_MEASUREMENTS_ACTION_KEEP_ALL, nullptr, nullptr);
1416       Если (SUCCEEDED(Res))
1418         Вызывает UE_LOGF(LogD3D12RHI, Log, "Disabled D3D runtime's background threads")
1420       Иначе
1422         Вызывает UE_LOGF(LogD3D12RHI, Error, "Could not disable D3D runtime's background threads: SetBackgroundProcessingMode returned error 0x%08X", Res)
1425     Фрагмент с неоднозначным синтаксисом — else
1428   Вызывает UE_LOGF(LogD3D12RHI, Warning, "Could not disable D3D runtime's background threads because the ID3D12Device6 interface is not available")
1432 Объявляет — bool bHasVendorSupportForAtomic64 = false;
1434 Ветка препроцессора — #if WITH_AMD_AGS
1436   Если (IsRHIDeviceAMD() && UE::RHICore::AllowVendorDevice() && AmdAgsContext)
1438     Цикл — for (int32 DeviceIndex = 0; DeviceIndex < AmdInfo.AmdGpuInfo.numDevices; DeviceIndex++)
1440       Объявляет — const AGSDeviceInfo& DeviceInfo = AmdInfo.AmdGpuInfo.devices[DeviceIndex];
1441       Если (DeviceInfo.deviceId == AdapterDesc.DeviceId && DeviceInfo.vendorId == AdapterDesc.VendorId)
1443         Если (DeviceInfo.asicFamily != AGSDeviceInfo::AsicFamily_Unknown && DeviceInfo.asicFamily < AGSDeviceInfo::AsicFamily_RDNA)
1445           Записывает в GRHIMinimumWaveSize значение 64
1446           Записывает в GRHIMaximumWaveSize значение 64
1449         Выходит из ближайшего цикла или switch — break;
1456   Если (IsRHIDeviceAMD())
1458     Если (UE::RHICore::AllowVendorDevice())
1460       Операция — static_assert(sizeof(AGSDX12ReturnedParams::ExtensionsSupported) == sizeof(uint32));
1461       Объявляет — AGSDX12ReturnedParams::ExtensionsSupported AMDSupportedExtensions;
1462       Вызывает FMemory::Memcpy(&AMDSupportedExtensions, &AmdSupportedExtensionFlags, sizeof(uint32))
1464       Если (GEmitRgpFrameMarkers && AMDSupportedExtensions.userMarkers == 0)
1466         Вызывает UE_LOGF(LogD3D12RHI, Warning, "Attempting to use RGP frame markers without driver support. Update AMD driver.")
1469       Записывает в bHasVendorSupportForAtomic64 значение AMDSupportedExtensions.intrinsics19 != 0
1470       Записывает в bHasVendorSupportForAtomic64 значение bHasVendorSupportForAtomic64 && AMDSupportedExtensions.UAVBindSlot != 0
1473   Иначе
1473     Если (GEmitRgpFrameMarkers)
1475       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Attempting to use RGP frame markers on a non-AMD device.")
1480 Если (GRHISupportsRayTracing && GMinimumWindowsBuildVersionForRayTracing > 0 && !FPlatformMisc::VerifyWindowsVersion(10, 0, GMinimumWindowsBuildVersionForRayTracing))
1484   Вызывает DisableRayTracingSupport()
1485   Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray tracing is disabled because it requires Windows 10 version %u", (uint32)GMinimumWindowsBuildVersionForRayTracing)
1488 Объявляет — const FDriverVersion CurrentDriverVersion(GRHIGlobals.GpuInfo.AdapterUserDriverVersion);
1490 Ветка препроцессора — #if WITH_NVAPI
1491   Если (IsRHIDeviceNVIDIA() && UE::RHICore::AllowVendorDevice())
1493     Объявляет — NvU32 PipelineFlags = NVAPI_D3D12_PIPELINE_CREATION_STATE_FLAGS_NONE;
1496     Объявляет — auto CheckPipelineStateCap = [&](NVAPI_D3D12_PIPELINE_CREATION_STATE_FLAGS Flag) -> bool { NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS PipelineStateOptions; PipelineStateOptions.version = NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS_VER; PipelineStateOptions.flags = Flag; if (NvAPI_D3D12_SetCreatePipelineStateOptions(GetAdapter().GetD3DDevice5(), &PipelineStateOptions) == NVAPI_OK) { PipelineFlags |= Flag; return true; } return false; };
1510     Если (bNvAPIInitialized)
1512       Объявляет — NvAPI_Status NvStatusAtomicU64 = NvAPI_D3D12_IsNvShaderExtnOpCodeSupported(GetAdapter().GetD3DDevice(), NV_EXTN_OP_UINT64_ATOMIC, &bHasVendorSupportForAtomic64);
1513       Если (NvStatusAtomicU64 != NVAPI_OK)
1515         Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to query support for 64 bit atomics")
1519       Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6)
1521         Ветка препроцессора — #if WITH_NVAPI_RAYTRACING_VALIDATION
1523           Объявляет — ID3D12Device5* Device5 = GetAdapter().GetD3DDevice5();
1524           Если (GRHISupportsRayTracing && Device5 != nullptr && (GEnableNVAPIRaytracingValidation || FParse::Param(FCommandLine::Get(), TEXT("validateRayTracing"))))
1528             Объявляет — const NvAPI_Status NvStatusVal = NvAPI_D3D12_EnableRaytracingValidation(Device5, NVAPI_D3D12_RAYTRACING_VALIDATION_FLAG_NONE);
1529             Если (NvStatusVal == NVAPI_OK)
1531               Объявляет — auto RtValidationMessageCB = [](void* pUserData, NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_SEVERITY Severity, const char* MessageCode, const char* Message, const char* MessageDetails) { TArray<FString>* RtValidationCodesToIgnoreList = (TArray<FString>*)pUserData; if (RtValidationCodesToIgnoreList->Contains(MessageCode)) { return; } switch (Severity) { case NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_SEVERITY_ERROR: { UE_LOGF(LogD3D12RHI, Error, "Ray Tracing Validation message: [%s] %s\n%s", MessageCode, Message, MessageDetails); break; } case NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_SEVERITY_WARNING: { UE_LOGF(LogD3D12RHI, Warning, "Ray Tracing Validation message: [%s] %s\n%s", MessageCode, Message, MessageDetails); break; } default: { UE_LOGF(LogD3D12RHI, Warning, "Ray Tracing Validation message: [%s] %s\n%s", MessageCode, Message, MessageDetails); break; } } };
1560               Объявляет — static TArray<FString> RtValidationCodesToIgnoreList = []() -> TArray<FString> { TArray<FString> Res; FString CodesToIgnoreStr = CVarNVAPIRaytracingFilterMessages.GetValueOnRenderThread(); CodesToIgnoreStr.ParseIntoArray(Res, TEXT(";")); return Res; }();
1567               Объявляет — const NvAPI_Status NvStatusCb = NvAPI_D3D12_RegisterRaytracingValidationMessageCallback(Device5, RtValidationMessageCB, &RtValidationCodesToIgnoreList, &RayTracingValidationCallbackHandle);
1568               Вызывает checkf(NvStatusCb == NVAPI_OK, TEXT("NvAPI Raytracing Validation Enabled, but NvAPI_D3D12_RegisterRaytracingValidationMessageCallback failed with %d."), (uint32)NvStatusCb)
1569               Если (NvStatusCb == NVAPI_OK)
1571                 Вызывает UE_LOGF(LogD3D12RHI, Log, "NvAPI Raytracing Validation Enabled (-validateRayTracing)")
1574             Иначе
1574               Если (NvStatusVal == NVAPI_ACCESS_DENIED)
1576                 Вызывает checkf(false, TEXT("Failed to enable NvAPI Raytracing Validation. The env variable NV_ALLOW_RAYTRACING_VALIDATION=1 must be set on the system."))
1578               Иначе
1578                 Если (NvStatusVal == NVAPI_INVALID_CALL)
1580                   Вызывает checkf(false, TEXT("Failed to enable NvAPI Raytracing Validation (NVAPI_INVALID_CALL). Raytracing Validation must be initialized before any RT-Related calls."))
1582                 Иначе
1584                   Вызывает checkf(false, TEXT("Failed to enable NvAPI Raytracing Validation. Error=%d"), (uint32)NvStatusVal)
1590         Объявляет — bool bSkipSERSupportCheck = false;
1592         Ветка препроцессора — #if D3D12RHI_SUPPORTS_WIN_PIX
1594           Если (PIXIsAttachedForGpuCapture())
1596             Записывает в bSkipSERSupportCheck значение true
1597             Записывает в GRHIGlobals.SupportsShaderExecutionReordering значение false
1598             Вызывает UE_LOGF(LogD3D12RHI, Log, "Skipping NvAPI Shader Execution Reordering support as Pix is attached to the process.")
1601         Если (!bSkipSERSupportCheck)
1603           Объявляет — ID3D12Device* D3DDevice = GetAdapter().GetD3DDevice();
1604           Объявляет — NvAPI_Status NvStatusSER = NvAPI_D3D12_IsNvShaderExtnOpCodeSupported(D3DDevice, NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD, &GRHIGlobals.SupportsShaderExecutionReordering);
1605           Если (NvStatusSER == NVAPI_OK && GRHIGlobals.SupportsShaderExecutionReordering)
1607             Объявляет — NVAPI_D3D12_RAYTRACING_THREAD_REORDERING_CAPS ReorderCaps = NVAPI_D3D12_RAYTRACING_THREAD_REORDERING_CAP_NONE;
1609             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NvAPI_D3D12_GetRaytracingCaps)
1610             Записывает в NvStatusSER значение NvAPI_D3D12_GetRaytracingCaps( D3DDevice, NVAPI_D3D12_RAYTRACING_CAPS_TYPE_THREAD_REORDERING, &ReorderCaps, sizeof(ReorderCaps))
1617             Если (NvStatusSER != NVAPI_OK || ReorderCaps == NVAPI_D3D12_RAYTRACING_THREAD_REORDERING_CAP_NONE)
1619               Записывает в GRHIGlobals.SupportsShaderExecutionReordering значение false
1624         Если (GRHIGlobals.SupportsShaderExecutionReordering)
1626           Вызывает UE_LOGF(LogD3D12RHI, Log, "NVIDIA Shader Execution Reordering interface supported!")
1628         Иначе
1630           Вызывает UE_LOGF(LogD3D12RHI, Log, "NVIDIA Shader Execution Reordering NOT supported!")
1635         Записывает в GRHIGlobals.RayTracing.SupportsClusterOps значение false
1637         Объявляет — ID3D12Device5* Device5 = GetAdapter().GetD3DDevice5();
1638         Объявляет — NVAPI_D3D12_RAYTRACING_CLUSTER_OPERATIONS_CAPS ClusterOpsCaps = {};
1639         Объявляет — NvAPI_Status NvStatusRayTracingClusterOps;
1641         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NvAPI_D3D12_GetRaytracingCaps)
1642         Записывает в NvStatusRayTracingClusterOps значение NvAPI_D3D12_GetRaytracingCaps(Device5, NVAPI_D3D12_RAYTRACING_CAPS_TYPE_CLUSTER_OPERATIONS, &ClusterOpsCaps, sizeof(NVAPI_D3D12_RAYTRACING_CLUSTER_OPERATIONS_CAPS))
1645         Если (NvStatusRayTracingClusterOps == NVAPI_OK && ClusterOpsCaps == NVAPI_D3D12_RAYTRACING_CLUSTER_OPERATIONS_CAP_STANDARD)
1647           Записывает в GRHIGlobals.RayTracing.SupportsClusterOps значение CheckPipelineStateCap(NVAPI_D3D12_PIPELINE_CREATION_STATE_FLAGS_ENABLE_CLUSTER_SUPPORT)
1650         Если (GRHIGlobals.RayTracing.SupportsClusterOps)
1652           Записывает в GRHIGlobals.RayTracing.ClusterAccelerationStructureAlignment значение NVAPI_D3D12_RAYTRACING_CLAS_BYTE_ALIGNMENT
1653           Записывает в GRHIGlobals.RayTracing.ClusterAccelerationStructureTemplateAlignment значение NVAPI_D3D12_RAYTRACING_CLUSTER_TEMPLATE_BYTE_ALIGNMENT
1654           Вызывает UE_LOGF(LogD3D12RHI, Log, "NVIDIA Ray Tracing Cluster Operations supported and enabled")
1656         Иначе
1658           Вызывает UE_LOGF(LogD3D12RHI, Log, "NVIDIA Ray Tracing Cluster Operations not supported on this device")
1662       Иначе
1664         Записывает в GRHIGlobals.SupportsShaderExecutionReordering значение false
1665         Записывает в GRHIGlobals.RayTracing.SupportsClusterOps значение false
1666         Вызывает UE_LOGF(LogD3D12RHI, Log, "Skipped NVAPI RT queries since we the feature level is below SM6")
1670       Записывает в GRHIGlobals.RayTracing.SupportsLinearSweptSpheres значение false
1671       Если (GRHISupportsRayTracing)
1673         Объявляет — ID3D12Device5* Device5 = GetAdapter().GetD3DDevice5();
1675         Объявляет — NVAPI_D3D12_RAYTRACING_LINEAR_SWEPT_SPHERES_CAPS LSSCaps = NVAPI_D3D12_RAYTRACING_LINEAR_SWEPT_SPHERES_CAP_NONE;
1676         Объявляет — NvAPI_Status NvStatusLSS;
1678         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NvAPI_D3D12_GetRaytracingCaps)
1679         Записывает в NvStatusLSS значение NvAPI_D3D12_GetRaytracingCaps(Device5, NVAPI_D3D12_RAYTRACING_CAPS_TYPE_LINEAR_SWEPT_SPHERES, &LSSCaps, sizeof(NVAPI_D3D12_RAYTRACING_LINEAR_SWEPT_SPHERES_CAPS))
1682         Если (NvStatusLSS == NVAPI_OK && LSSCaps != NVAPI_D3D12_RAYTRACING_LINEAR_SWEPT_SPHERES_CAP_NONE)
1684           Записывает в GRHIGlobals.RayTracing.SupportsLinearSweptSpheres значение CheckPipelineStateCap(NVAPI_D3D12_PIPELINE_CREATION_STATE_FLAGS_ENABLE_LSS_SUPPORT)
1687         Если (GRHIGlobals.RayTracing.SupportsLinearSweptSpheres)
1689           Вызывает UE_LOGF(LogD3D12RHI, Log, "LSS support is enabled.")
1691         Иначе
1693           Вызывает UE_LOGF(LogD3D12RHI, Log, "LSS not supported on this device.")
1699     Если (GRHISupportsRayTracing && !GMinimumDriverVersionForRayTracingNVIDIA.IsEmpty() && CurrentDriverVersion < FDriverVersion(GMinimumDriverVersionForRayTracingNVIDIA))
1703       Вызывает DisableRayTracingSupport()
1704       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray tracing is disabled because the driver is too old")
1708     Если (GRHISupportsRayTracingDispatchIndirect && CurrentDriverVersion < FDriverVersion(TEXT("466.11")))
1711       Записывает в GRHISupportsRayTracingDispatchIndirect значение false
1712       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Indirect ray tracing dispatch is disabled because of known bugs in the current driver. " "Please update to NVIDIA driver version 466.11 or newer.")
1716     Если (GRHISupportsRayTracing && IsRayTracingEmulated(AdapterDesc.DeviceId))
1719       Вызывает DisableRayTracingSupport()
1720       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray tracing is disabled for NVIDIA cards with the Pascal architecture.")
1723     Если (GRHISupportsRayTracing && PipelineFlags != NVAPI_D3D12_PIPELINE_CREATION_STATE_FLAGS_NONE)
1727       Объявляет — NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS PipelineStateOptions;
1728       Записывает в PipelineStateOptions.version значение NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS_VER
1729       Записывает в PipelineStateOptions.flags значение PipelineFlags
1731       Объявляет — NvAPI_Status Status = NvAPI_D3D12_SetCreatePipelineStateOptions(GetAdapter().GetD3DDevice5(), &PipelineStateOptions);
1732       Если (Status == NVAPI_OK)
1734         Вызывает UE_LOGF(LogD3D12RHI, Log, "NVIDIA Extended ray tracing pipeline state applied.")
1736       Иначе
1738         Вызывает checkf(0, TEXT("NvAPI SetCreatePipelineStateOptions failed, incompatible feature flags are enabled"))
1744 Если (IsRHIDeviceNVIDIA())
1756   Объявляет — const auto CVarD3D12SubmissionAsyncMaxExecuteBatchSize = IConsoleManager::Get().FindConsoleVariable(TEXT("r.D3D12.Submission.MaxExecuteBatchSize.Async"));
1757   Если (!ensure(CVarD3D12SubmissionAsyncMaxExecuteBatchSize))
1759     Вызывает UE_LOGF(LogD3D12RHI, Error, "Couldn't find CVar r.D3D12.Submission.MaxExecuteBatchSize.Async to work around a known bug in certain drivers.")
1761   Иначе
1761     Если (CurrentDriverVersion < FDriverVersion(TEXT("571.23")))
1763       Вызывает CVarD3D12SubmissionAsyncMaxExecuteBatchSize->Set(1)
1764       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Batched command list execution is disabled for async queues due to known bugs in the current driver.")
1773   Объявляет — const auto CVarTSR16BitVALUNvidia = IConsoleManager::Get().FindConsoleVariable(TEXT("r.TSR.16BitVALU.Nvidia"));
1774   Если (!ensure(CVarTSR16BitVALUNvidia))
1776     Вызывает UE_LOGF(LogD3D12RHI, Error, "Couldn't find CVar r.TSR.16BitVALU.Nvidia to work around a known bug in certain drivers.")
1778   Иначе
1778     Если (CurrentDriverVersion < FDriverVersion(TEXT("610.00")))
1780       Вызывает CVarTSR16BitVALUNvidia->Set(0)
1781       Вызывает UE_LOGF(LogD3D12RHI, Warning, "TSR 16-bit VALU is disabled on NVIDIA due to known compiler bugs in drivers older than 610.00.")
1785 Ветка препроцессора — #if WITH_AMD_AGS
1786   Если (GRHISupportsRayTracing && IsRHIDeviceAMD() && AmdAgsContext)
1790     Если (!GMinimumDriverVersionForRayTracingAMD.IsEmpty() && CurrentDriverVersion < FDriverVersion(GMinimumDriverVersionForRayTracingAMD))
1793       Вызывает DisableRayTracingSupport()
1794       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray tracing is disabled because the driver is too old")
1796     Иначе
1798       Операция — static_assert(sizeof(AGSDX12ReturnedParams::ExtensionsSupported) == sizeof(uint32));
1799       Объявляет — AGSDX12ReturnedParams::ExtensionsSupported AMDSupportedExtensions;
1800       Вызывает FMemory::Memcpy(&AMDSupportedExtensions, &AmdSupportedExtensionFlags, sizeof(uint32))
1802       Записывает в GRHISupportsRayTracingAMDHitToken значение AMDSupportedExtensions.rayHitToken
1803       Вызывает UE_LOGF(LogD3D12RHI, Log, "AMD hit token extension is %ls", GRHISupportsRayTracingAMDHitToken ? TEXT("supported") : TEXT("not supported"))
1808 Если (IsRHIDeviceIntel())
1810   Если (!GMinimumDriverVersionForRayTracingIntel.IsEmpty() && CurrentDriverVersion < FDriverVersion(GMinimumDriverVersionForRayTracingIntel))
1813     Вызывает DisableRayTracingSupport()
1816   Ветка препроцессора — #if INTEL_EXTENSIONS
1817     Если (UE::RHICore::AllowVendorDevice())
1819       Если (GDX12INTCAtomicUInt64Emulation)
1821         Записывает в bHasVendorSupportForAtomic64 значение GDX12INTCAtomicUInt64Emulation
1825       Объявляет — INTCExtensionInfo INTCExtensionInfo{};
1826       Записывает в IntelExtensionContext значение CreateIntelExtensionsContext(GetAdapter().GetD3DDevice(), INTCExtensionInfo)
1831 Записывает в GRHIPersistentThreadGroupCount значение 1440
1833 Записывает в GTexturePoolSize значение 0
1836 Записывает в FD3D12GlobalStats::GDedicatedVideoMemory значение int64(AdapterDesc.DedicatedVideoMemory)
1837 Записывает в FD3D12GlobalStats::GDedicatedSystemMemory значение int64(AdapterDesc.DedicatedSystemMemory)
1838 Записывает в FD3D12GlobalStats::GSharedSystemMemory значение int64(AdapterDesc.SharedSystemMemory)
1841 Объявляет — int64 TotalPhysicalMemory = FMath::Min(int64(FPlatformMemory::GetConstants().TotalPhysicalGB), 8ll) * (1024ll * 1024ll * 1024ll);
1844 Объявляет — int64 ConsideredSharedSystemMemory = FMath::Min(FD3D12GlobalStats::GSharedSystemMemory / 2ll, TotalPhysicalMemory / 4ll);
1846 Объявляет — TRefCountPtr<IDXGIAdapter3> DxgiAdapter3;
1847 Вызывает VERIFYD3D12RESULT(GetAdapter().GetAdapter()->QueryInterface(IID_PPV_ARGS(DxgiAdapter3.GetInitReference())))
1848 Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO LocalVideoMemoryInfo;
1849 Вызывает VERIFYD3D12RESULT(DxgiAdapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &LocalVideoMemoryInfo))
1850 Объявляет — const int64 TargetBudget = LocalVideoMemoryInfo.Budget * 0.90f;
1851 Записывает в FD3D12GlobalStats::GTotalGraphicsMemory значение TargetBudget
1853 Если (sizeof(SIZE_T) < 8)
1856   Записывает в FD3D12GlobalStats::GTotalGraphicsMemory значение FMath::Min(FD3D12GlobalStats::GTotalGraphicsMemory, 1024ll * 1024ll * 1024ll)
1859 Если (GPoolSizeVRAMPercentage > 0)
1861   Объявляет — float PoolSize = float(GPoolSizeVRAMPercentage) * 0.01f * float(FD3D12GlobalStats::GTotalGraphicsMemory);
1864   Записывает в GTexturePoolSize значение int64(FGenericPlatformMath::TruncToFloat(PoolSize / 1024.0f / 1024.0f)) * 1024 * 1024
1866   Вызывает UE_LOGF(LogRHI, Log, "Texture pool is %llu MB (%d%% of %llu MB)", GTexturePoolSize / 1024 / 1024, GPoolSizeVRAMPercentage, FD3D12GlobalStats::GTotalGraphicsMemory / 1024 / 1024)
1872 Записывает в RequestedTexturePoolSize значение GTexturePoolSize
1874 Вызывает VERIFYD3D12RESULT(DxgiAdapter3->SetVideoMemoryReservation(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, FMath::Min((int64)LocalVideoMemoryInfo.AvailableForReservation, FD3D12GlobalStats::GTotalGraphicsMemory)))
1877 Записывает в GRHISupportsAsyncTextureCreation значение D3D12RHI_ShouldAllowAsyncResourceCreation()
1878 Если (GRHISupportsAsyncTextureCreation)
1880   Записывает в GRHISupportAsyncTextureStreamOut значение true
1881   Вызывает UE_LOGF(LogD3D12RHI, Log, "Async texture creation enabled")
1883 Иначе
1885   Вызывает UE_LOGF(LogD3D12RHI, Log, "Async texture creation disabled: %ls", D3D12RHI_ShouldAllowAsyncResourceCreation() ? TEXT("no driver support") : TEXT("disabled by user"))
1889 Если (GRHISupportsAtomicUInt64)
1891   Вызывает UE_LOGF(LogD3D12RHI, Log, "RHI has support for 64 bit atomics")
1893 Иначе
1893   Если (bHasVendorSupportForAtomic64)
1895     Записывает в GRHISupportsAtomicUInt64 значение true
1897     Вызывает UE_LOGF(LogD3D12RHI, Log, "RHI has vendor support for 64 bit atomics")
1899   Иначе
1901     Вызывает UE_LOGF(LogD3D12RHI, Log, "RHI does not have support for 64 bit atomics")
1906 Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS Options = {};
1907 Если (SUCCEEDED(GetAdapter().GetD3DDevice()->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS, &Options, sizeof(Options))))
1910   Записывает в GRHIGlobals.ReservedResources.Supported значение Options.TiledResourcesTier >= D3D12_TILED_RESOURCES_TIER_2
1913   Записывает в GRHIGlobals.ReservedResources.SupportsVolumeTextures значение Options.TiledResourcesTier >= D3D12_TILED_RESOURCES_TIER_3
1917 Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS6 options = {};
1918 Объявляет — HRESULT Options6HR = GetAdapter().GetD3DDevice()->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS6, &options, sizeof(options));
1920 Ветка препроцессора — #if WITH_MGPU
1922   Если (GNumExplicitGPUsForRendering > 1)
1924     Записывает в GSupportsEfficientAsyncCompute значение false
1928 Записывает в GSupportsDepthBoundsTest значение SupportsDepthBoundsTest(this)
1931 Записывает в GRHISupportsHDROutput значение SetupDisplayHDRMetaData()
1942 Ветка препроцессора — #if WITH_EDITOR
1943   Записывает в GRHIHDRDisplayOutputFormat значение PF_FloatRGBA
1944   Ветка препроцессора — #else
1945     Записывает в GRHIHDRDisplayOutputFormat значение PF_A2B10G10R10
1949 Ветка препроцессора — #if WITH_ENGINE
1950   Вызывает FHardwareInfo::RegisterHardwareInfo(NAME_RHI, TEXT("D3D12"))
1953 Записывает в GRHISupportsTextureStreaming значение true
1954 Записывает в GRHISupportsFirstInstance значение true
1955 Записывает в GRHISupportsShaderRootConstants значение true
1957 Записывает в GRHIGlobals.ShaderBundles.SupportsDispatch значение false
1958 Записывает в GRHIGlobals.ShaderBundles.SupportsWorkGraphDispatch значение GRHIGlobals.SupportsShaderWorkGraphsTier1
1959 Записывает в GRHIGlobals.ShaderBundles.SupportsWorkGraphGraphicsDispatch значение GRHIGlobals.SupportsShaderWorkGraphsTier1_1
1960 Записывает в GRHIGlobals.ShaderBundles.SupportsParallel значение false
1963 Если (GRHIGlobals.RayTracing.Supported)
1965   Записывает в GRHIGlobals.RayTracing.SupportsAsyncRayTraceDispatch значение true
1966   Записывает в GRHIGlobals.RayTracing.SupportsPersistentSBTs значение true
1969 Записывает в GRHISupportsDynamicResolution значение true
1972 Записывает в GRHINeedsExtraDeletionLatency значение true
1977 Записывает в GRHIForceNoDeletionLatencyForStreamingTextures значение !!PLATFORM_WINDOWS
1979 Если (Options6HR == S_OK && options.VariableShadingRateTier != D3D12_VARIABLE_SHADING_RATE_TIER_NOT_SUPPORTED && HardwareVariableRateShadingSupportedByPlatform(GMaxRHIShaderPlatform))
1981   Записывает в GRHISupportsPipelineVariableRateShading значение true
1982   Записывает в GRHISupportsLargerVariableRateShadingSizes значение (options.AdditionalShadingRatesSupported != 0)
1984   Если (options.VariableShadingRateTier == D3D12_VARIABLE_SHADING_RATE_TIER_2)
1986     Записывает в GRHISupportsAttachmentVariableRateShading значение true
1987     Записывает в GRHISupportsComplexVariableRateShadingCombinerOps значение true
1989     Записывает в GRHIVariableRateShadingImageTileMinWidth значение options.ShadingRateImageTileSize
1990     Записывает в GRHIVariableRateShadingImageTileMinHeight значение options.ShadingRateImageTileSize
1991     Записывает в GRHIVariableRateShadingImageTileMaxWidth значение options.ShadingRateImageTileSize
1992     Записывает в GRHIVariableRateShadingImageTileMaxHeight значение options.ShadingRateImageTileSize
1994     Записывает в GRHIVariableRateShadingImageDataType значение VRSImage_Palette
1995     Записывает в GRHIVariableRateShadingImageFormat значение PF_R8_UINT
1998 Иначе
2000   Записывает в GRHISupportsAttachmentVariableRateShading значение GRHISupportsPipelineVariableRateShading = false
2001   Записывает в GRHIVariableRateShadingImageTileMinWidth значение 1
2002   Записывает в GRHIVariableRateShadingImageTileMinHeight значение 1
2003   Записывает в GRHIVariableRateShadingImageTileMaxWidth значение 1
2004   Записывает в GRHIVariableRateShadingImageTileMaxHeight значение 1
2007 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
2008   Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS12 Options12{};
2009   Если (SUCCEEDED(GetAdapter().GetD3DDevice()->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS12, &Options12, sizeof(Options12))))
2011     Записывает в GRHIGlobals.SupportsUAVFormatAliasing значение (Options12.RelaxedFormatCastingSupported != 0) // Our BCn casting requires enhanced barrier support && (Options12.EnhancedBarriersSupported != 0) // We require ID3D12Device12 for GetResourceAllocationInfo3 && GetAdapter().GetD3DDevice12() != nullptr
2017     Ветка препроцессора — #if PLATFORM_WINDOWS
2019       Фрагмент с неоднозначным синтаксисом — && (D3D12RHI_IsRenderDocPresent(GetAdapter().GetD3DDevice()) == D3D12RHI_IsRenderDocPresent(GetAdapter().GetD3DDevice12()))
2021     Операция — ;
2023   Ветка препроцессора — #else
2024     Записывает в GRHIGlobals.SupportsUAVFormatAliasing значение (GetAdapter().GetResourceHeapTier() > D3D12_RESOURCE_HEAP_TIER_1 && IsRHIDeviceNVIDIA())
2027 Вызывает InitializeSubmissionPipe()
2029 Вызывает FRenderResource::InitPreRHIResources()
2030 Записывает в GIsRHIInitialized значение true
```

<a id="sym-1269982"></a>

## FD3D12DynamicRHI::Init::__anon44c8acd60402

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1497 · function

```
bool FD3D12DynamicRHI::Init::__anon44c8acd60402(NVAPI_D3D12_PIPELINE_CREATION_STATE_FLAGS Flag)
```

Лямбда AST · строки 1497–1508

```
1496 Захват лямбды — [&]
1498 Объявляет — NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS PipelineStateOptions;
1499 Записывает в PipelineStateOptions.version значение NVAPI_D3D12_SET_CREATE_PIPELINE_STATE_OPTIONS_PARAMS_VER
1500 Записывает в PipelineStateOptions.flags значение Flag
1502 Если (NvAPI_D3D12_SetCreatePipelineStateOptions(GetAdapter().GetD3DDevice5(), &PipelineStateOptions) == NVAPI_OK)
1504   Обновляет PipelineFlags операцией |= с Flag
1505   Возвращает true
1507 Возвращает false
```

<a id="sym-1269983"></a>

## FD3D12DynamicRHI::Init::__anon44c8acd60502

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1532 · function

```
FD3D12DynamicRHI::Init::__anon44c8acd60502(void* pUserData, NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_SEVERITY Severity, const char* MessageCode, const char* Message, const char* MessageDetails)
```

Лямбда AST · строки 1532–1558

```
1531 Захват лямбды — []
1533 Объявляет — TArray<FString>* RtValidationCodesToIgnoreList = (TArray<FString>*)pUserData;
1535 Если (RtValidationCodesToIgnoreList->Contains(MessageCode))
1537   Завершает вызов без значения
1540 Выбор ветви — switch (Severity)
1542   Ветка NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_SEVERITY_ERROR
1544     Вызывает UE_LOGF(LogD3D12RHI, Error, "Ray Tracing Validation message: [%s] %s\n%s", MessageCode, Message, MessageDetails)
1545     Выходит из ближайшего цикла или switch — break;
1547   Ветка NVAPI_D3D12_RAYTRACING_VALIDATION_MESSAGE_SEVERITY_WARNING
1549     Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray Tracing Validation message: [%s] %s\n%s", MessageCode, Message, MessageDetails)
1550     Выходит из ближайшего цикла или switch — break;
1552   Ветка default
1554     Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray Tracing Validation message: [%s] %s\n%s", MessageCode, Message, MessageDetails)
1555     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1269984"></a>

## FD3D12DynamicRHI::Init::__anon44c8acd60602

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 1560 · function

```
TArray<FString> FD3D12DynamicRHI::Init::__anon44c8acd60602()
```

Лямбда AST · строки 1560–1565

```
1560 Захват лямбды — []
1561 Объявляет — TArray<FString> Res;
1562 Объявляет — FString CodesToIgnoreStr = CVarNVAPIRaytracingFilterMessages.GetValueOnRenderThread();
1563 Вызывает CodesToIgnoreStr.ParseIntoArray(Res, TEXT(";"))
1564 Возвращает Res
```

<a id="sym-1269985"></a>

## FD3D12DynamicRHI::IsQuadBufferStereoEnabled

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2033 · function

```
bool FD3D12DynamicRHI::IsQuadBufferStereoEnabled() const
```

AST · строки 2033–2036

```
2035 Возвращает bIsQuadBufferStereoEnabled
```

<a id="sym-1269986"></a>

## FD3D12DynamicRHI::DisableQuadBufferStereo

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2038 · function

```
void FD3D12DynamicRHI::DisableQuadBufferStereo()
```

Выполняет присваивание bIsQuadBufferStereoEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2038–2041

```
2040 Записывает в bIsQuadBufferStereoEnabled значение false
```

<a id="sym-1269987"></a>

## FD3D12Device::CreateSamplerInternal

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2043 · function

```
void FD3D12Device::CreateSamplerInternal(const D3D12_SAMPLER_DESC & Desc,D3D12_CPU_DESCRIPTOR_HANDLE Descriptor)
```

AST · строки 2043–2046

```
2045 Вызывает GetDevice()->CreateSampler(&Desc, Descriptor)
```

<a id="sym-1269988"></a>

## FD3D12Device::CopyDescriptors

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2048 · function

```
void FD3D12Device::CopyDescriptors(ID3D12Device * D3DDevice,D3D12_CPU_DESCRIPTOR_HANDLE Destination,const D3D12_CPU_DESCRIPTOR_HANDLE * Source,uint32 NumSourceDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type)
```

Передаёт управление D3DDevice->CopyDescriptors с аргументами 1, &Destination, &NumSourceDescriptors, NumSourceDescriptors, Source, nullptr, Type. Сам вызов записан как отдельная инструкция.

AST · строки 2048–2051

```
2050 Вызывает D3DDevice->CopyDescriptors(1, &Destination, &NumSourceDescriptors, NumSourceDescriptors, Source, nullptr, Type)
```

<a id="sym-1269989"></a>

## FD3D12Device::GetRaytracingAccelerationStructurePrebuildInfo

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2054 · function

```
void FD3D12Device::GetRaytracingAccelerationStructurePrebuildInfo(const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS * pDesc,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO * pInfo)
```

AST · строки 2054–2060

```
2058 Объявляет — ID3D12Device5* RayTracingDevice = GetParentAdapter()->GetD3DDevice5();
2059 Вызывает RayTracingDevice->GetRaytracingAccelerationStructurePrebuildInfo(pDesc, pInfo)
```

<a id="sym-1269990"></a>

## FD3D12Device::DeserializeRayTracingStateObject

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2062 · function

```
TRefCountPtr<ID3D12StateObject> FD3D12Device::DeserializeRayTracingStateObject(D3D12_SHADER_BYTECODE Bytecode,ID3D12RootSignature * RootSignature)
```

AST · строки 2062–2067

```
2064 Вызывает checkNoEntry()
2065 Объявляет — TRefCountPtr<ID3D12StateObject> Result;
2066 Возвращает Result
```

<a id="sym-1269991"></a>

## FD3D12Device::GetRayTracingPipelineInfo

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2069 · function

```
bool FD3D12Device::GetRayTracingPipelineInfo(ID3D12StateObject * Pipeline,FD3D12RayTracingPipelineInfo * OutInfo)
```

AST · строки 2069–2076

```
2072 Объявляет — FD3D12RayTracingPipelineInfo Result = {};
2073 Записывает в *OutInfo значение Result
2075 Возвращает false
```

<a id="sym-1269992"></a>

## GetAvailableResolutionsForOutput

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2080 · function

```
void GetAvailableResolutionsForOutput(IDXGIOutput * Output,FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 2080–2172

```
2084 Объявляет — DXGI_FORMAT Format = DXGI_FORMAT_R8G8B8A8_UNORM;
2085 Объявляет — uint32 NumModes = 0;
2086 Объявляет — HRESULT HResult = Output->GetDisplayModeList(Format, 0, &NumModes, nullptr);
2087 Если (HResult == DXGI_ERROR_NOT_FOUND)
2089   Завершает вызов без значения
2092 Если (HResult == DXGI_ERROR_NOT_CURRENTLY_AVAILABLE)
2094   Вызывает UE_LOGF(LogD3D12RHI, Warning, "RHIGetAvailableResolutions() can not be used over a remote desktop configuration" )
2097   Завершает вызов без значения
2100 Если (FAILED(HResult))
2102   Вызывает UE_LOGF(LogD3D12RHI, Warning, "RHIGetAvailableResolutions failed with unknown error (0x%x).", HResult)
2103   Завершает вызов без значения
2106 Если (NumModes > 0)
2108   Объявляет — TArray<DXGI_MODE_DESC> ModeList;
2109   Тело цикла — do
2111     Вызывает VERIFYD3D12RESULT(Output->GetDisplayModeList(Format, 0, &NumModes, nullptr))
2112     Вызывает ModeList.SetNum(NumModes)
2113     Записывает в HResult значение Output->GetDisplayModeList(Format, 0, &NumModes, ModeList.GetData())
2109   Условие продолжения — (HResult == DXGI_ERROR_MORE_DATA)
2115   Вызывает VERIFYD3D12RESULT(HResult)
2117   Объявляет — constexpr int32 MinAllowableResolutionX = 0;
2118   Объявляет — constexpr int32 MinAllowableResolutionY = 0;
2119   Объявляет — constexpr int32 MaxAllowableResolutionX = 10480;
2120   Объявляет — constexpr int32 MaxAllowableResolutionY = 10480;
2121   Объявляет — constexpr int32 MinAllowableRefreshRate = 0;
2122   Объявляет — constexpr int32 MaxAllowableRefreshRate = 10480;
2123   Цикл — for (uint32 m = 0; m < NumModes; m++)
2125     Вызывает CA_SUPPRESS(6385)
2126     Если (((int32)ModeList[m].Width >= MinAllowableResolutionX) && ((int32)ModeList[m].Width <= MaxAllowableResolutionX) && ((int32)ModeList[m].Height >= MinAllowableResolutionY) && ((int32)ModeList[m].Height <= MaxAllowableResolutionY) )
2132       Объявляет — bool bAddIt = true;
2133       Если (bIgnoreRefreshRate == false)
2135         Если (((int32)ModeList[m].RefreshRate.Numerator < MinAllowableRefreshRate * ModeList[m].RefreshRate.Denominator) || ((int32)ModeList[m].RefreshRate.Numerator > MaxAllowableRefreshRate * ModeList[m].RefreshRate.Denominator) )
2139           Переходит к следующей итерации — continue;
2142       Иначе
2145         Цикл — for (int32 CheckIndex = 0; CheckIndex < Resolutions.Num(); CheckIndex++)
2147           Объявляет — FScreenResolutionRHI& CheckResolution = Resolutions[CheckIndex];
2148           Если ((CheckResolution.Width == ModeList[m].Width) && (CheckResolution.Height == ModeList[m].Height))
2152             Записывает в bAddIt значение false
2153             Выходит из ближайшего цикла или switch — break;
2158       Если (bAddIt)
2160         Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions.Emplace_GetRef();
2161         Записывает в ScreenResolution.Width значение ModeList[m].Width
2162         Записывает в ScreenResolution.Height значение ModeList[m].Height
2163         Записывает в ScreenResolution.RefreshRate значение ModeList[m].RefreshRate.Numerator / ModeList[m].RefreshRate.Denominator
2168 Иначе
2170   Вызывает UE_LOGF(LogD3D12RHI, Warning, "No display modes found for the standard format DXGI_FORMAT_R8G8B8A8_UNORM!")
```

<a id="sym-1269993"></a>

## FD3D12DynamicRHI::RHIGetAvailableResolutions

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2182 · function

```
bool FD3D12DynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 2182–2213

```
2185 Объявляет — HRESULT HResult = S_OK;
2186 Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
2188 Записывает в HResult значение ChosenAdapter->EnumAdapters(Adapter.GetInitReference())
2190 Если (DXGI_ERROR_NOT_FOUND == HResult)
2192   Возвращает false
2194 Если (FAILED(HResult))
2196   Возвращает false
2200 Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
2201 Если (FAILED(Adapter->GetDesc(&AdapterDesc)))
2203   Возвращает false
2206 Объявляет — TRefCountPtr<IDXGIOutput> Output;
2207 Записывает в HResult значение Adapter->EnumOutputs(0, Output.GetInitReference())
2208 Если (SUCCEEDED(HResult))
2210   Вызывает GetAvailableResolutionsForOutput(Output, Resolutions, bIgnoreRefreshRate)
2212 Возвращает !Resolutions.IsEmpty()
```

<a id="sym-1269994"></a>

## FD3D12DynamicRHI::RHIGetAvailableResolutionsForDisplay

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2215 · function

```
bool FD3D12DynamicRHI::RHIGetAvailableResolutionsForDisplay(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate,void * NativeMonitorHandle)
```

AST · строки 2215–2281

```
2217 Объявляет — HMONITOR MonitorHandle = static_cast<HMONITOR>(NativeMonitorHandle);
2218 Если (MonitorHandle == NULL)
2220   Возвращает false
2223 Если (!DXGIFactoryForResolutions.IsValid() || !DXGIFactoryForResolutions->IsCurrent())
2225   Вызывает FD3D12Adapter::CreateDXGIFactory(DXGIFactoryForResolutions, false)
2228 Объявляет — HRESULT HResult;
2229 Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
2230 Цикл — for (int32 CurrentAdapter = 0; (HResult = DXGIFactoryForResolutions->EnumAdapters(CurrentAdapter, Adapter.GetInitReference())) != DXGI_ERROR_NOT_FOUND; ++CurrentAdapter)
2232   Если (FAILED(HResult))
2234     Возвращает false
2237   Объявляет — TRefCountPtr<IDXGIOutput> Output;
2238   Цикл — for (int32 CurrentOutput = 0; (HResult = Adapter->EnumOutputs(CurrentOutput, Output.GetInitReference())) != DXGI_ERROR_NOT_FOUND; ++CurrentOutput)
2240     Если (FAILED(HResult))
2242       Возвращает false
2245     Объявляет — DXGI_OUTPUT_DESC OutputDesc{};
2246     Объявляет — HRESULT OutputDescRes = Output->GetDesc(&OutputDesc);
2247     Вызывает check(SUCCEEDED(OutputDescRes))
2248     Если (MonitorHandle == OutputDesc.Monitor)
2250       Вызывает GetAvailableResolutionsForOutput(Output, Resolutions, bIgnoreRefreshRate)
2254       Если (OutputDesc.DesktopCoordinates.left != 0 || OutputDesc.DesktopCoordinates.top != 0)
2256         Если (ChosenAdapter.IsValid())
2258           Объявляет — const FD3D12AdapterDesc& ChosenDesc = ChosenAdapter->GetDesc();
2259           Если (ChosenDesc.IsValid())
2261             Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
2262             Если (SUCCEEDED(Adapter->GetDesc(&AdapterDesc)) && FMemory::Memcmp(&ChosenAdapter->GetDesc().Desc.AdapterLuid, &AdapterDesc.AdapterLuid, sizeof(LUID)))
2265               Вызывает Resolutions.Reset(1)
2266               Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions.Emplace_GetRef();
2267               Записывает в ScreenResolution.Width значение OutputDesc.DesktopCoordinates.right - OutputDesc.DesktopCoordinates.left
2268               Записывает в ScreenResolution.Height значение OutputDesc.DesktopCoordinates.bottom - OutputDesc.DesktopCoordinates.top
2269               Записывает в ScreenResolution.RefreshRate значение 0
2275       Возвращает !Resolutions.IsEmpty()
2280 Возвращает false
```

<a id="sym-1269995"></a>

## FWindowsD3D12Adapter::CreateCommandSignatures

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2283 · function

```
void FWindowsD3D12Adapter::CreateCommandSignatures()
```

AST · строки 2283–2348

```
2285 Объявляет — ID3D12Device* Device = GetD3DDevice();
2287 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
2289   Если (GRHISupportsRayTracing)
2291     Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS5 D3D12Caps5 = {};
2292     Если (SUCCEEDED(Device->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS5, &D3D12Caps5, sizeof(D3D12Caps5))))
2294       Если (D3D12Caps5.RaytracingTier >= D3D12_RAYTRACING_TIER_1_1)
2296         Записывает в GRHISupportsRayTracingDispatchIndirect значение true
2301   Если (GRHISupportsRayTracingDispatchIndirect)
2303     Объявляет — D3D12_COMMAND_SIGNATURE_DESC SignatureDesc = {};
2304     Записывает в SignatureDesc.NumArgumentDescs значение 1
2305     Записывает в SignatureDesc.ByteStride значение sizeof(D3D12_DISPATCH_RAYS_DESC)
2306     Записывает в SignatureDesc.NodeMask значение FRHIGPUMask::All().GetNative()
2308     Объявляет — D3D12_INDIRECT_ARGUMENT_DESC ArgumentDesc[1] = {};
2309     Записывает в ArgumentDesc[0].Type значение D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_RAYS
2310     Записывает в SignatureDesc.pArgumentDescs значение ArgumentDesc
2312     Вызывает checkf(DispatchRaysIndirectCommandSignature == nullptr, TEXT("Indirect ray tracing dispatch command signature is expected to be initialized by FWindowsD3D12Adapter."))
2313     Вызывает VERIFYD3D12RESULT(Device->CreateCommandSignature(&SignatureDesc, nullptr, IID_PPV_ARGS(DispatchRaysIndirectCommandSignature.GetInitReference())))
2320 Объявляет — D3D12_COMMAND_SIGNATURE_DESC CommandSignatureDesc = {};
2321 Записывает в CommandSignatureDesc.NumArgumentDescs значение 1
2322 Записывает в CommandSignatureDesc.ByteStride значение sizeof(D3D12_DISPATCH_ARGUMENTS)
2323 Записывает в CommandSignatureDesc.NodeMask значение FRHIGPUMask::All().GetNative()
2325 Объявляет — D3D12_INDIRECT_ARGUMENT_DESC IndirectParameterDesc[1] = {};
2326 Записывает в IndirectParameterDesc[0].Type значение D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH
2327 Записывает в CommandSignatureDesc.pArgumentDescs значение IndirectParameterDesc
2329 Вызывает checkf(DispatchIndirectGraphicsCommandSignature == nullptr, TEXT("Indirect graphics dispatch command signature is expected to be initialized by FWindowsD3D12Adapter."))
2330 Вызывает VERIFYD3D12RESULT(Device->CreateCommandSignature(&CommandSignatureDesc, nullptr, IID_PPV_ARGS(DispatchIndirectGraphicsCommandSignature.GetInitReference())))
2332 Вызывает checkf(DispatchIndirectComputeCommandSignature == nullptr, TEXT("Indirect compute dispatch command signature is expected to be initialized by FWindowsD3D12Adapter."))
2333 Вызывает VERIFYD3D12RESULT(Device->CreateCommandSignature(&CommandSignatureDesc, nullptr, IID_PPV_ARGS(DispatchIndirectComputeCommandSignature.GetInitReference())))
2335 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
2336   Если (GRHISupportsMeshShadersTier0)
2338     Записывает в IndirectParameterDesc[0].Type значение D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH
2339     Записывает в CommandSignatureDesc.ByteStride значение sizeof(D3D12_DISPATCH_ARGUMENTS)
2340     Вызывает VERIFYD3D12RESULT(Device->CreateCommandSignature(&CommandSignatureDesc, nullptr, IID_PPV_ARGS(DispatchIndirectMeshCommandSignature.GetInitReference())))
2347 Вызывает FD3D12Adapter::CreateCommandSignatures()
```

<a id="sym-1269996"></a>

## FD3D12DiagnosticBuffer::FD3D12DiagnosticBuffer

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2350 · function

```
FD3D12DiagnosticBuffer::FD3D12DiagnosticBuffer(FD3D12Queue & Queue)
```

AST · строки 2350–2428

```
2352 Объявляет — const static FLazyName D3D12DiagnosticBufferName(TEXT("FD3D12DiagnosticBuffer"));
2353 Объявляет — const static FLazyName CreateDiagnosticBufferName(TEXT("FD3D12Device::CreateDiagnosticBuffer"));
2354 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(D3D12DiagnosticBufferName, CreateDiagnosticBufferName, NAME_None)
2357 Объявляет — FString Name = FString::Printf(TEXT("DiagnosticBuffer (Queue: 0x%p)"), &Queue);
2359 Объявляет — extern TAutoConsoleVariable<int32> CVarD3D12ExtraDiagnosticBufferMemory;
2360 Объявляет — const D3D12_RESOURCE_DESC Desc = CD3DX12_RESOURCE_DESC::Buffer(SizeInBytes + FMath::Max(0, CVarD3D12ExtraDiagnosticBufferMemory.GetValueOnAnyThread()), D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER);
2362 Объявляет — ID3D12Device3* D3D12Device3 = Queue.Device->GetParentAdapter()->GetD3DDevice3();
2363 Если (!D3D12Device3)
2365   Вызывает UE_LOGF(LogD3D12RHI, Warning, "[GPUBreadCrumb] ID3D12Device3 not available (only available on Windows 10 1709+)")
2366   Завершает вызов без значения
2369 Объявляет — D3D12_FEATURE_DATA_EXISTING_HEAPS ExistingHeapSupport{};
2370 Если (FAILED(D3D12Device3->CheckFeatureSupport(D3D12_FEATURE_EXISTING_HEAPS, &ExistingHeapSupport, sizeof(ExistingHeapSupport))) || !ExistingHeapSupport.Supported)
2372   Вызывает UE_LOGF(LogD3D12RHI, Warning, "[GPUBreadCrumb] D3D12_FEATURE_EXISTING_HEAPS is not supported.")
2373   Завершает вызов без значения
2377 Записывает в Data значение static_cast<FQueue*>(VirtualAlloc(nullptr, Desc.Width, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE))
2378 Если (!Data)
2380   Вызывает UE_LOGF(LogD3D12RHI, Warning, "[GPUBreadCrumb] Failed to VirtualAlloc resource memory")
2381   Завершает вызов без значения
2384 Вызывает FMemory::Memzero(Data, Desc.Width)
2386 Объявляет — ID3D12Heap* D3D12Heap = nullptr;
2387 Объявляет — HRESULT hr = D3D12Device3->OpenExistingHeapFromAddress(Data, IID_PPV_ARGS(&D3D12Heap));
2388 Если (FAILED(hr))
2390   Вызывает VirtualFree(Data, 0, MEM_RELEASE)
2391   Записывает в Data значение nullptr
2393   Вызывает UE_LOGF(LogD3D12RHI, Warning, "[GPUBreadCrumb] Failed to OpenExistingHeapFromAddress, error: %x", hr)
2394   Завершает вызов без значения
2397 Записывает в Heap значение new FD3D12Heap(Queue.Device, Queue.Device->GetGPUMask())
2398 Вызывает Heap->SetHeap(D3D12Heap, TEXT("DiagnosticBuffer"))
2400 Записывает в hr значение Queue.Device->GetParentAdapter()->CreatePlacedResource( Desc, Heap.GetReference(), 0, ED3D12Access::CopyDest, nullptr, Resource.GetInitReference(), *Name, false)
2410 Если (FAILED(hr))
2412   Вызывает Heap.SafeRelease()
2413   Вызывает VirtualFree(Data, 0, MEM_RELEASE)
2414   Записывает в Data значение nullptr
2416   Вызывает UE_LOGF(LogD3D12RHI, Warning, "[GPUBreadCrumb] Failed to CreatePlacedResource, error: %x", hr)
2417   Завершает вызов без значения
2420 Вызывает UE_LOGF(LogD3D12RHI, Log, "[GPUBreadCrumb] Successfully setup breadcrumb resource for %ls", *Name)
2422 Записывает в GpuAddress значение Resource->GetGPUVirtualAddress()
2424 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
2425   Записывает в Data->MarkerIn значение 0
2426   Записывает в Data->MarkerOut значение 0
```

<a id="sym-1269997"></a>

## FD3D12DiagnosticBuffer::~FD3D12DiagnosticBuffer

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2430 · function

```
FD3D12DiagnosticBuffer::~FD3D12DiagnosticBuffer()
```

AST · строки 2430–2442

```
2432 Вызывает Resource.SafeRelease()
2433 Вызывает Heap.SafeRelease()
2435 Если (Data)
2437   Вызывает VirtualFree(Data, 0, MEM_RELEASE)
2438   Записывает в Data значение nullptr
2441 Записывает в GpuAddress значение 0
```

<a id="sym-1269998"></a>

## FD3D12DynamicRHI::ProcessDeferredDeletionQueue_Platform

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2444 · function

```
void FD3D12DynamicRHI::ProcessDeferredDeletionQueue_Platform()
```

AST · строки 2444–2447

```
2445 Пустое тело функции.
```

<a id="sym-1269999"></a>

## FD3D12Device::CreateCommandList

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2449 · function

```
HRESULT FD3D12Device::CreateCommandList(UINT nodeMask,D3D12_COMMAND_LIST_TYPE type,ID3D12CommandAllocator * pCommandAllocator,ID3D12PipelineState * pInitialState,REFIID riid,void ** ppCommandList)
```

AST · строки 2449–2466

```
2458 Возвращает GetDevice()->CreateCommandList( nodeMask, type, pCommandAllocator, pInitialState, riid, ppCommandList )
```

<a id="sym-1270000"></a>

## FD3D12Queue::ExecuteCommandLists

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Device.cpp, строка 2468 · function

```
void FD3D12Queue::ExecuteCommandLists(TArrayView<ID3D12CommandList * > D3DCommandLists,TArrayView<FD3D12ResidencySet * > ResidencySets)
```

AST с фрагментами · строки 2468–2496

```
2474 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12Queue::ExecuteCommandLists)
2476 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2477   Вызывает check(D3DCommandLists.Num() == ResidencySets.Num())
2479   Если (GEnableResidencyManagement)
2481     Вызывает VERIFYD3D12RESULT(Device->GetResidencyManager().ExecuteCommandLists( D3DCommandQueue, D3DCommandLists.GetData(), ResidencySets.GetData(), D3DCommandLists.Num() ))
2488   Фрагмент с неоднозначным синтаксисом — else
2491 Вызывает D3DCommandQueue->ExecuteCommandLists( D3DCommandLists.Num(), D3DCommandLists.GetData() )
```

