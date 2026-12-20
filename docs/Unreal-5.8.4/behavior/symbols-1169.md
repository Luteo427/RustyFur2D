# Записи 1168001–1169000

[По модулям](README.md) · [Предыдущий том](symbols-1168.md) · [Следующий том](symbols-1170.md)

<a id="sym-1168001"></a>

## FMetalCommandEncoder::EndCommandBuffer::__anon6018b66b0102

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 282 · function

```
FMetalCommandEncoder::EndCommandBuffer::__anon6018b66b0102()
```

Лямбда AST · строки 282–287

```
281 Захват лямбды — [&InDevice = Device, NewActiveBuffers]
283 Перебор — for (FMetalBufferPtr Buffer : NewActiveBuffers)
285   Вызывает InDevice.RemoveActiveBuffer(Buffer->GetMTLBuffer(), Buffer->GetRange())
```

<a id="sym-1168002"></a>

## FMetalCommandEncoder::IsAccelerationStructureCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 298 · function

```
bool FMetalCommandEncoder::IsAccelerationStructureCommandEncoderActive(void) const
```

AST · строки 298–301

```
300 Возвращает AccelerationStructureCommandEncoder.get() != nullptr
```

<a id="sym-1168003"></a>

## FMetalCommandEncoder::IsRenderPassDescriptorValid

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 304 · function

```
bool FMetalCommandEncoder::IsRenderPassDescriptorValid(void) const
```

AST · строки 304–307

```
306 Возвращает (RenderPassDesc != nullptr)
```

<a id="sym-1168004"></a>

## FMetalCommandEncoder::GetRenderPassDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 309 · function

```
const MTL::RenderPassDescriptor * FMetalCommandEncoder::GetRenderPassDescriptor(void) const
```

AST · строки 309–312

```
311 Возвращает RenderPassDesc
```

<a id="sym-1168005"></a>

## FMetalCommandEncoder::GetRenderCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 314 · function

```
MTL::RenderCommandEncoder * FMetalCommandEncoder::GetRenderCommandEncoder(void)
```

AST · строки 314–318

```
316 Вызывает check(IsRenderCommandEncoderActive() && RenderCommandEncoder)
317 Возвращает RenderCommandEncoder.get()
```

<a id="sym-1168006"></a>

## FMetalCommandEncoder::GetComputeCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 320 · function

```
MTL::ComputeCommandEncoder * FMetalCommandEncoder::GetComputeCommandEncoder(void)
```

AST · строки 320–324

```
322 Вызывает check(IsComputeCommandEncoderActive())
323 Возвращает ComputeCommandEncoder.get()
```

<a id="sym-1168007"></a>

## FMetalCommandEncoder::GetBlitCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 326 · function

```
MTL::BlitCommandEncoder * FMetalCommandEncoder::GetBlitCommandEncoder(void)
```

AST · строки 326–330

```
328 Вызывает check(IsBlitCommandEncoderActive())
329 Возвращает BlitCommandEncoder.get()
```

<a id="sym-1168008"></a>

## FMetalCommandEncoder::GetAccelerationStructureCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 333 · function

```
MTL::AccelerationStructureCommandEncoder * FMetalCommandEncoder::GetAccelerationStructureCommandEncoder(void)
```

AST · строки 333–337

```
335 Вызывает check(IsAccelerationStructureCommandEncoderActive())
336 Возвращает AccelerationStructureCommandEncoder.get()
```

<a id="sym-1168009"></a>

## FMetalCommandEncoder::GetEncoderFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 340 · function

```
TRefCountPtr<FMetalFence> const & FMetalCommandEncoder::GetEncoderFence(void) const
```

Границы Ctags · строки 340–343

```
342 Возвращает EncoderFence
```

<a id="sym-1168010"></a>

## FMetalCommandEncoder::BeginRenderCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 347 · function

```
void FMetalCommandEncoder::BeginRenderCommandEncoding(FMetalCounterSampler * Sampler)
```

AST с фрагментами · строки 347–404

```
349 Вызывает check(RenderPassDesc)
350 Вызывает check(CommandBuffer)
351 Вызывает check(!IsAnyCommandEncoderActive())
353 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
354 Фрагмент с неоднозначным синтаксисом — if (bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation))
356 Записывает в CommandEncoderFence.FenceResources значение MoveTemp(TransitionedResources)
359 Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* ColorAttachments = RenderPassDesc->colorAttachments();
360 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
362   Объявляет — MTL::RenderPassColorAttachmentDescriptor* ColorDesc = ColorAttachments->object(i);
363   Если (ColorDesc->texture())
365     Вызывает FenceResource(ColorDesc->texture(), MTL::FunctionTypeFragment, true)
368 Если (RenderPassDesc->depthAttachment()->texture())
370   Вызывает FenceResource(RenderPassDesc->depthAttachment()->texture(), MTL::FunctionTypeFragment, true)
372 Если (RenderPassDesc->stencilAttachment()->texture() && RenderPassDesc->stencilAttachment()->texture() != RenderPassDesc->depthAttachment()->texture())
374   Вызывает FenceResource(RenderPassDesc->stencilAttachment()->texture(), MTL::FunctionTypeFragment, true)
379 Вызывает ResourceUsage.Empty()
381 Если (Sampler)
383   Вызывает CommandBuffer->AddCounterSample(Sampler->SetupStageCounters(RenderPassDesc))
386 Записывает в RenderCommandEncoder значение NS::RetainPtr(CommandBuffer->GetMTLCmdBuffer()->renderCommandEncoder(RenderPassDesc))
387 Операция — EncoderNum++
389 Вызывает check(!EncoderFence)
390 Объявляет — NS::String* Label = nullptr;
392 Если (GetEmitDrawEvents())
394   Записывает в Label значение FStringToNSString(FString::Printf(TEXT("RenderEncoder: %s"), DebugGroups.Num() > 0 ? *NSStringToFString(DebugGroups.Last()) : TEXT("InitialPass")))
395   Вызывает RenderCommandEncoder->setLabel(Label)
397   Перебор — for (NS::String* Group : DebugGroups)
399     Вызывает RenderCommandEncoder->pushDebugGroup(Group)
403 Записывает в EncoderFence значение CommandQueue.CreateFence(Label)
```

<a id="sym-1168011"></a>

## FMetalCommandEncoder::BeginRenderCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 406 · function

```
void FMetalCommandEncoder::BeginRenderCommandEncoding(MTL::RenderPassDescriptor * InRenderPassDesc,MTLParallelRenderCommandEncoderPtr ParallelEncoder)
```

AST · строки 406–431

```
408 Вызывает ResourceUsage.Empty()
410 Записывает в RenderPassDesc значение InRenderPassDesc
411 Записывает в RenderCommandEncoder значение NS::RetainPtr(ParallelEncoder->renderCommandEncoder())
412 Записывает в bIsParallelEncoding значение true
414 Операция — EncoderNum++
416 Вызывает check(!EncoderFence)
417 Объявляет — NS::String* Label = nullptr;
419 Если (GetEmitDrawEvents())
421   Записывает в Label значение FStringToNSString(FString::Printf(TEXT("RenderEncoder: %s"), DebugGroups.Num() > 0 ? *NSStringToFString(DebugGroups.Last()) : TEXT("InitialPass")))
422   Вызывает RenderCommandEncoder->setLabel(Label)
424   Перебор — for (NS::String* Group : DebugGroups)
426     Вызывает RenderCommandEncoder->pushDebugGroup(Group)
```

<a id="sym-1168012"></a>

## FMetalCommandEncoder::BeginParallelRenderCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 433 · function

```
MTLParallelRenderCommandEncoderPtr FMetalCommandEncoder::BeginParallelRenderCommandEncoding(FMetalCounterSampler * Sampler)
```

AST с фрагментами · строки 433–492

```
435 Вызывает check(RenderPassDesc)
436 Вызывает check(CommandBuffer)
437 Вызывает check(!IsAnyCommandEncoderActive())
439 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
440 Фрагмент с неоднозначным синтаксисом — if (bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation))
442 Записывает в CommandEncoderFence.FenceResources значение MoveTemp(TransitionedResources)
445 Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* ColorAttachments = RenderPassDesc->colorAttachments();
446 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
448   Объявляет — MTL::RenderPassColorAttachmentDescriptor* ColorDesc = ColorAttachments->object(i);
449   Если (ColorDesc->texture())
451     Вызывает FenceResource(ColorDesc->texture(), MTL::FunctionTypeFragment, true)
454 Если (RenderPassDesc->depthAttachment()->texture())
456   Вызывает FenceResource(RenderPassDesc->depthAttachment()->texture(), MTL::FunctionTypeFragment, true)
458 Если (RenderPassDesc->stencilAttachment()->texture() && RenderPassDesc->stencilAttachment()->texture() != RenderPassDesc->depthAttachment()->texture())
460   Вызывает FenceResource(RenderPassDesc->stencilAttachment()->texture(), MTL::FunctionTypeFragment, true)
465 Вызывает ResourceUsage.Empty()
467 Если (Sampler)
469   Вызывает CommandBuffer->AddCounterSample(Sampler->SetupStageCounters(RenderPassDesc))
472 Записывает в ParallelRenderCommandEncoder значение NS::RetainPtr(CommandBuffer->GetMTLCmdBuffer()->parallelRenderCommandEncoder(RenderPassDesc))
473 Операция — EncoderNum++
475 Вызывает check(!EncoderFence)
476 Объявляет — NS::String* Label = nullptr;
478 Если (GetEmitDrawEvents())
480   Записывает в Label значение FStringToNSString(FString::Printf(TEXT("RenderEncoder: %s"), DebugGroups.Num() > 0 ? *NSStringToFString(DebugGroups.Last()) : TEXT("InitialPass")))
481   Вызывает RenderCommandEncoder->setLabel(Label)
483   Перебор — for (NS::String* Group : DebugGroups)
485     Вызывает RenderCommandEncoder->pushDebugGroup(Group)
489 Записывает в EncoderFence значение CommandQueue.CreateFence(Label)
491 Возвращает ParallelRenderCommandEncoder
```

<a id="sym-1168013"></a>

## FMetalCommandEncoder::BeginComputeCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 494 · function

```
void FMetalCommandEncoder::BeginComputeCommandEncoding(MTL::DispatchType DispatchType,FMetalCounterSampler * Sampler)
```

AST с фрагментами · строки 494–538

```
496 Операция — MTL_SCOPED_AUTORELEASE_POOL
498 Вызывает check(CommandBuffer)
500 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
501 Фрагмент с неоднозначным синтаксисом — if (bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation))
503 Записывает в CommandEncoderFence.FenceResources значение MoveTemp(TransitionedResources)
507 Вызывает ResourceUsage.Empty()
509 Объявляет — MTL::ComputePassDescriptor* ComputePassDesc = MTL::ComputePassDescriptor::alloc()->init();
510 Вызывает ComputePassDesc->setDispatchType(DispatchType)
512 Если (Sampler)
514   Вызывает CommandBuffer->AddCounterSample(Sampler->SetupStageCounters(ComputePassDesc))
517 Записывает в ComputeCommandEncoder значение NS::RetainPtr(CommandBuffer->GetMTLCmdBuffer()->computeCommandEncoder(ComputePassDesc))
519 Вызывает ComputePassDesc->release()
521 Операция — EncoderNum++
523 Вызывает check(!EncoderFence)
524 Объявляет — NS::String* Label = nullptr;
526 Если (GetEmitDrawEvents())
528   Записывает в Label значение FStringToNSString(FString::Printf(TEXT("ComputeEncoder: %s"), DebugGroups.Num() > 0 ? *NSStringToFString(DebugGroups.Last()) : TEXT("InitialPass")))
529   Вызывает ComputeCommandEncoder->setLabel(Label)
531   Перебор — for (NS::String* Group : DebugGroups)
533     Вызывает ComputeCommandEncoder->pushDebugGroup(Group)
537 Записывает в EncoderFence значение CommandQueue.CreateFence(Label)
```

<a id="sym-1168014"></a>

## FMetalCommandEncoder::BeginBlitCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 540 · function

```
void FMetalCommandEncoder::BeginBlitCommandEncoding(FMetalCounterSampler * Sampler)
```

AST с фрагментами · строки 540–581

```
542 Операция — MTL_SCOPED_AUTORELEASE_POOL
544 Вызывает check(CommandBuffer)
545 Вызывает check(!IsAnyCommandEncoderActive())
547 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
548 Фрагмент с неоднозначным синтаксисом — if (bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation))
550 Записывает в CommandEncoderFence.FenceResources значение MoveTemp(TransitionedResources)
553 Объявляет — MTL::BlitPassDescriptor* BlitPassDesc = MTL::BlitPassDescriptor::alloc()->init();
555 Если (Sampler)
557   Вызывает CommandBuffer->AddCounterSample(Sampler->SetupStageCounters(BlitPassDesc))
560 Записывает в BlitCommandEncoder значение NS::RetainPtr(CommandBuffer->GetMTLCmdBuffer()->blitCommandEncoder(BlitPassDesc))
562 Вызывает BlitPassDesc->release()
564 Операция — EncoderNum++
566 Вызывает check(!EncoderFence)
567 Объявляет — NS::String* Label = nullptr;
569 Если (GetEmitDrawEvents())
571   Записывает в Label значение FStringToNSString(FString::Printf(TEXT("BlitEncoder: %s"), DebugGroups.Num() > 0 ? *NSStringToFString(DebugGroups.Last()) : TEXT("InitialPass")))
572   Вызывает BlitCommandEncoder->setLabel(Label)
574   Перебор — for (NS::String* Group : DebugGroups)
576     Вызывает BlitCommandEncoder->pushDebugGroup(Group)
580 Записывает в EncoderFence значение CommandQueue.CreateFence(Label)
```

<a id="sym-1168015"></a>

## FMetalCommandEncoder::BeginAccelerationStructureCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 584 · function

```
void FMetalCommandEncoder::BeginAccelerationStructureCommandEncoding(void)
```

AST с фрагментами · строки 584–614

```
586 Вызывает check(CommandBuffer)
587 Вызывает check(!IsAnyCommandEncoderActive())
589 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
590 Фрагмент с неоднозначным синтаксисом — if (bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation))
592 Записывает в CommandEncoderFence.FenceResources значение MoveTemp(TransitionedResources)
595 Операция — EncoderNum++
597 Вызывает check(!EncoderFence)
598 Объявляет — NS::String* Label = nullptr;
600 Записывает в AccelerationStructureCommandEncoder значение NS::RetainPtr(CommandBuffer->GetMTLCmdBuffer()->accelerationStructureCommandEncoder())
602 Если (GetEmitDrawEvents())
604   Записывает в Label значение FStringToNSString(FString::Printf(TEXT("AccelerationStructureEncoder: %s"), DebugGroups.Num() > 0 ? *NSStringToFString(DebugGroups.Last()) : TEXT("InitialPass")))
605   Вызывает AccelerationStructureCommandEncoder->setLabel(Label)
607   Перебор — for (NS::String* Group : DebugGroups)
609     Вызывает AccelerationStructureCommandEncoder->pushDebugGroup(Group)
613 Записывает в EncoderFence значение CommandQueue.CreateFence(Label)
```

<a id="sym-1168016"></a>

## FMetalCommandEncoder::EndEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 617 · function

```
TRefCountPtr<FMetalFence> FMetalCommandEncoder::EndEncoding()
```

AST · строки 617–845

```
619 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
620 Объявляет — TRefCountPtr<FMetalFence> Fence = nullptr;
621 Операция — MTL_SCOPED_AUTORELEASE_POOL
623 Если (IsRenderCommandEncoderActive())
625   Если (RenderCommandEncoder)
627     Вызывает check(!bSupportsFences || EncoderFence)
628     Вызывает check(RenderPassDesc)
630     Если (!bIsParallelEncoding)
632       Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* ColorAttachments = RenderPassDesc->colorAttachments();
633       Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
635         Объявляет — MTL::RenderPassColorAttachmentDescriptor* ColorAttachment = ColorAttachments->object(i);
636         Если (ColorAttachment->texture())
638           Если (ColorAttachment->storeAction() == MTL::StoreActionUnknown)
640             Объявляет — MTL::StoreAction Action = ColorStoreActions[i];
641             Вызывает check(Action != MTL::StoreActionUnknown)
642             Вызывает RenderCommandEncoder->setColorStoreAction((MTL::StoreAction)Action, i)
645           Вызывает TransitionResources(ColorAttachment->texture())
649       Если (RenderPassDesc->depthAttachment()->texture())
651         Если (RenderPassDesc->depthAttachment()->storeAction() == MTL::StoreActionUnknown)
653           Объявляет — MTL::StoreAction Action = DepthStoreAction;
654           Вызывает check(Action != MTL::StoreActionUnknown)
655           Вызывает RenderCommandEncoder->setDepthStoreAction((MTL::StoreAction)Action)
658         Вызывает TransitionResources(RenderPassDesc->depthAttachment()->texture())
660       Если (RenderPassDesc->stencilAttachment()->texture())
662         Если (RenderPassDesc->stencilAttachment()->storeAction() == MTL::StoreActionUnknown)
664           Объявляет — MTL::StoreAction Action = StencilStoreAction;
665           Вызывает check(Action != MTL::StoreActionUnknown)
666           Вызывает RenderCommandEncoder->setStencilStoreAction((MTL::StoreAction)Action)
669         Если (RenderPassDesc->stencilAttachment()->texture() != RenderPassDesc->depthAttachment()->texture())
671           Вызывает TransitionResources(RenderPassDesc->stencilAttachment()->texture())
675     Иначе
677       Вызывает check(!CommandBuffer)
682     Объявляет — EMetalFenceWaitStage::Type FenceWaitStage = CommandEncoderFence.BarrierScope.GetFenceWaitStage();
683     Объявляет — FMetalFence* PrologueFence = CommandEncoderFence.Fence;
684     Если (PrologueFence)
686       Объявляет — MTL::RenderStages FenceStage = FenceWaitStage == EMetalFenceWaitStage::BeforeVertex ? MTL::RenderStageVertex : MTL::RenderStageFragment;
687       Объявляет — MTL::Fence* MTLFence = PrologueFence->Get();
688       Вызывает RenderCommandEncoder->waitForFence(MTLFence, FenceStage)
689       Вызывает PrologueFence->Wait()
691     Вызывает CommandEncoderFence.Reset()
694     Записывает в Fence значение EncoderFence
695     Вызывает UpdateFence(EncoderFence)
697     Вызывает RenderCommandEncoder->endEncoding()
698     Вызывает RenderCommandEncoder.reset()
699     Записывает в EncoderFence значение nullptr
700     Записывает в bIsParallelEncoding значение false
703 Иначе
703   Если (IsParallelRenderCommandEncoderActive())
705     Если (ParallelRenderCommandEncoder)
707       Вызывает check(!bSupportsFences || EncoderFence)
708       Вызывает check(RenderPassDesc)
710       Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* ColorAttachments = RenderPassDesc->colorAttachments();
711       Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
713         Объявляет — MTL::RenderPassColorAttachmentDescriptor* ColorAttachment = ColorAttachments->object(i);
714         Если (ColorAttachment->texture())
716           Если (ColorAttachment->storeAction() == MTL::StoreActionUnknown)
718             Объявляет — MTL::StoreAction Action = ColorStoreActions[i];
719             Вызывает check(Action != MTL::StoreActionUnknown)
720             Вызывает ParallelRenderCommandEncoder->setColorStoreAction((MTL::StoreAction)Action, i)
723           Вызывает TransitionResources(ColorAttachment->texture())
727       Если (RenderPassDesc->depthAttachment()->texture())
729         Если (RenderPassDesc->depthAttachment()->storeAction() == MTL::StoreActionUnknown)
731           Объявляет — MTL::StoreAction Action = DepthStoreAction;
732           Вызывает check(Action != MTL::StoreActionUnknown)
733           Вызывает ParallelRenderCommandEncoder->setDepthStoreAction((MTL::StoreAction)Action)
736         Вызывает TransitionResources(RenderPassDesc->depthAttachment()->texture())
738       Если (RenderPassDesc->stencilAttachment()->texture())
740         Если (RenderPassDesc->stencilAttachment()->storeAction() == MTL::StoreActionUnknown)
742           Объявляет — MTL::StoreAction Action = StencilStoreAction;
743           Вызывает check(Action != MTL::StoreActionUnknown)
744           Вызывает ParallelRenderCommandEncoder->setStencilStoreAction((MTL::StoreAction)Action)
747         Если (RenderPassDesc->stencilAttachment()->texture() != RenderPassDesc->depthAttachment()->texture())
749           Вызывает TransitionResources(RenderPassDesc->stencilAttachment()->texture())
754       Объявляет — EMetalFenceWaitStage::Type FenceWaitStage = CommandEncoderFence.BarrierScope.GetFenceWaitStage();
755       Вызывает check(!CommandEncoderFence.Fence)
756       Вызывает CommandEncoderFence.Reset()
759       Записывает в Fence значение EncoderFence
760       Вызывает UpdateFence(EncoderFence)
762       Вызывает ParallelRenderCommandEncoder->endEncoding()
763       Вызывает ParallelRenderCommandEncoder.reset()
764       Записывает в EncoderFence значение nullptr
767   Иначе
767     Если (IsComputeCommandEncoderActive())
769       Вызывает check(!bSupportsFences || EncoderFence)
773       Объявляет — EMetalFenceWaitStage::Type FenceWaitStage = CommandEncoderFence.BarrierScope.GetFenceWaitStage();
774       Объявляет — FMetalFence* PrologueFence = CommandEncoderFence.Fence;
775       Если (PrologueFence)
777         Объявляет — MTL::Fence* MTLFence = PrologueFence->Get();
778         Вызывает ComputeCommandEncoder->waitForFence(MTLFence)
779         Вызывает PrologueFence->Wait()
781       Вызывает CommandEncoderFence.Reset()
784       Записывает в Fence значение EncoderFence
785       Вызывает UpdateFence(EncoderFence)
787       Вызывает ComputeCommandEncoder->endEncoding()
788       Вызывает ComputeCommandEncoder.reset()
789       Записывает в EncoderFence значение nullptr
791     Иначе
791       Если (IsBlitCommandEncoderActive())
796         Объявляет — EMetalFenceWaitStage::Type FenceWaitStage = CommandEncoderFence.BarrierScope.GetFenceWaitStage();
797         Объявляет — FMetalFence* PrologueFence = CommandEncoderFence.Fence;
798         Если (PrologueFence)
800           Объявляет — MTL::Fence* MTLFence = PrologueFence->Get();
801           Вызывает BlitCommandEncoder->waitForFence(MTLFence)
802           Вызывает PrologueFence->Wait()
804         Вызывает CommandEncoderFence.Reset()
807         Записывает в Fence значение EncoderFence
808         Вызывает UpdateFence(EncoderFence)
810         Вызывает BlitCommandEncoder->endEncoding()
811         Вызывает BlitCommandEncoder.reset()
812         Записывает в EncoderFence значение nullptr
814 Ветка препроцессора — #if METAL_RHI_RAYTRACING
815   Вложенное определение — else if(IsAccelerationStructureCommandEncoderActive())
825 Цикл — for (uint32 Frequency = 0; Frequency < uint32(MTL::FunctionTypeObject)+1; Frequency++)
827   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
829     Записывает в ShaderBuffers[Frequency].Buffers[i] значение nullptr
831   Ветка препроцессора — #if METAL_RHI_RAYTRACING
832     Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
834       Записывает в ShaderBuffers[Frequency].AccelerationStructure[i] значение nullptr
837   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Bytes)
838   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Offsets)
839   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Lengths)
840   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Usage)
841   Записывает в ShaderBuffers[Frequency].Bound значение 0
844 Возвращает Fence
```

<a id="sym-1168017"></a>

## FMetalCommandEncoder::UpdateFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 847 · function

```
void FMetalCommandEncoder::UpdateFence(FMetalFence * Fence)
```

AST с фрагментами · строки 847–871

```
849 Вызывает check(IsAnyCommandEncoderActive())
851 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
852 Если ((bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)) && Fence)
854   Объявляет — MTL::Fence* MTLFence = Fence->Get();
855   Если (RenderCommandEncoder)
857     Вызывает RenderCommandEncoder->updateFence(MTLFence, MTL::RenderStageFragment)
858     Вызывает Fence->Write()
860   Иначе
860     Если (ComputeCommandEncoder)
862       Вызывает ComputeCommandEncoder->updateFence(MTLFence)
863       Вызывает Fence->Write()
865     Иначе
865       Если (BlitCommandEncoder)
867         Вызывает BlitCommandEncoder->updateFence(MTLFence)
868         Вызывает Fence->Write()
```

<a id="sym-1168018"></a>

## FMetalCommandEncoder::WaitForFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 873 · function

```
void FMetalCommandEncoder::WaitForFence(FMetalFence * Fence)
```

AST с фрагментами · строки 873–883

```
875 Вызывает check(IsAnyCommandEncoderActive())
877 Объявляет — static bool bSupportsFences = Device.SupportsFeature(EMetalFeaturesFences);
878 Если ((bSupportsFences METAL_DEBUG_OPTION(|| Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)) && Fence)
881   Записывает в CommandEncoderFence.Fence значение Fence
```

<a id="sym-1168019"></a>

## FMetalCommandEncoder::SignalEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 885 · function

```
void FMetalCommandEncoder::SignalEvent(MTLEventPtr Event,uint32_t SignalCount)
```

AST · строки 885–894

```
887 Вызывает check(CommandBuffer)
889 Если (IsAnyCommandEncoderActive())
891   Вызывает EndEncoding()
893 Вызывает CommandBuffer->GetMTLCmdBuffer()->encodeSignalEvent(Event.get(), SignalCount)
```

<a id="sym-1168020"></a>

## FMetalCommandEncoder::WaitForEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 896 · function

```
void FMetalCommandEncoder::WaitForEvent(MTLEventPtr Event,uint32_t SignalCount)
```

AST · строки 896–902

```
898 Вызывает check(!IsAnyCommandEncoderActive())
899 Вызывает check(CommandBuffer)
901 Вызывает CommandBuffer->GetMTLCmdBuffer()->encodeWait(Event.get(), SignalCount)
```

<a id="sym-1168021"></a>

## FMetalCommandEncoder::SignalSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 904 · function

```
void FMetalCommandEncoder::SignalSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

AST · строки 904–913

```
906 Вызывает check(CommandBuffer)
908 Если (IsAnyCommandEncoderActive())
910   Вызывает EndEncoding()
912 Вызывает CommandBuffer->GetMTLCmdBuffer()->encodeSignalEvent(Event.get(), SignalCount)
```

<a id="sym-1168022"></a>

## FMetalCommandEncoder::WaitForSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 915 · function

```
void FMetalCommandEncoder::WaitForSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

AST · строки 915–921

```
917 Вызывает check(!IsAnyCommandEncoderActive())
918 Вызывает check(CommandBuffer)
920 Вызывает CommandBuffer->GetMTLCmdBuffer()->encodeWait(Event.get(), SignalCount)
```

<a id="sym-1168023"></a>

## FMetalCommandEncoder::InsertDebugSignpost

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 925 · function

```
void FMetalCommandEncoder::InsertDebugSignpost(NS::String * String)
```

AST · строки 925–948

```
927 Если (String)
929   Если (RenderCommandEncoder)
931     Вызывает RenderCommandEncoder->insertDebugSignpost(String)
933   Иначе
933     Если (ComputeCommandEncoder)
935       Вызывает ComputeCommandEncoder->insertDebugSignpost(String)
937     Иначе
937       Если (BlitCommandEncoder)
939         Вызывает BlitCommandEncoder->insertDebugSignpost(String)
941   Ветка препроцессора — #if METAL_RHI_RAYTRACING
942     Вложенное определение — else if (AccelerationStructureCommandEncoder)
```

<a id="sym-1168024"></a>

## FMetalCommandEncoder::PushDebugGroup

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 950 · function

```
void FMetalCommandEncoder::PushDebugGroup(NS::String * String)
```

AST · строки 950–976

```
952 Если (String)
954   Вызывает String->retain()
955   Вызывает DebugGroups.Add(String)
957   Если (RenderCommandEncoder)
959     Вызывает RenderCommandEncoder->pushDebugGroup(String)
961   Иначе
961     Если (ComputeCommandEncoder)
963       Вызывает ComputeCommandEncoder->pushDebugGroup(String)
965     Иначе
965       Если (BlitCommandEncoder)
967         Вызывает BlitCommandEncoder->pushDebugGroup(String)
969   Ветка препроцессора — #if METAL_RHI_RAYTRACING
970     Вложенное определение — else if (AccelerationStructureCommandEncoder)
```

<a id="sym-1168025"></a>

## FMetalCommandEncoder::PopDebugGroup

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 978 · function

```
void FMetalCommandEncoder::PopDebugGroup(void)
```

AST · строки 978–1002

```
980 Если (DebugGroups.Num() > 0)
982   Вызывает DebugGroups.Pop()->release()
983   Если (RenderCommandEncoder)
985     Вызывает RenderCommandEncoder->popDebugGroup()
987   Иначе
987     Если (ComputeCommandEncoder)
989       Вызывает ComputeCommandEncoder->popDebugGroup()
991     Иначе
991       Если (BlitCommandEncoder)
993         Вызывает BlitCommandEncoder->popDebugGroup()
995   Ветка препроцессора — #if METAL_RHI_RAYTRACING
996     Вложенное определение — else if (AccelerationStructureCommandEncoder)
```

<a id="sym-1168026"></a>

## FMetalCommandEncoder::SetRenderPassDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1006 · function

```
void FMetalCommandEncoder::SetRenderPassDescriptor(MTL::RenderPassDescriptor * RenderPass)
```

AST · строки 1006–1042

```
1008 Вызывает check(RenderPass)
1010 Если (RenderPass != RenderPassDesc)
1012   Записывает в RenderPassDesc значение RenderPass
1014   Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
1016     Записывает в ColorStoreActions[i] значение MTL::StoreActionUnknown
1018   Записывает в DepthStoreAction значение MTL::StoreActionUnknown
1019   Записывает в StencilStoreAction значение MTL::StoreActionUnknown
1022 Вызывает check(RenderPassDesc)
1024 Цикл — for (uint32 Frequency = 0; Frequency < uint32(MTL::FunctionTypeObject)+1; Frequency++)
1026   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
1028     Записывает в ShaderBuffers[Frequency].Buffers[i] значение nullptr
1030   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1031     Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
1033       Записывает в ShaderBuffers[Frequency].AccelerationStructure[i] значение nullptr
1036   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Bytes)
1037   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Offsets)
1038   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Lengths)
1039   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Usage)
1040   Записывает в ShaderBuffers[Frequency].Bound значение 0
```

<a id="sym-1168027"></a>

## FMetalCommandEncoder::SetRenderPassStoreActions

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1044 · function

```
void FMetalCommandEncoder::SetRenderPassStoreActions(MTL::StoreAction const * const ColorStore,MTL::StoreAction const DepthStore,MTL::StoreAction const StencilStore)
```

AST · строки 1044–1055

```
1046 Вызывает check(RenderPassDesc)
1048 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
1050   Записывает в ColorStoreActions[i] значение ColorStore[i]
1052 Записывает в DepthStoreAction значение DepthStore
1053 Записывает в StencilStoreAction значение StencilStore
```

<a id="sym-1168028"></a>

## FMetalCommandEncoder::SetRenderPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1057 · function

```
void FMetalCommandEncoder::SetRenderPipelineState(FMetalShaderPipeline * PipelineState)
```

AST · строки 1057–1063

```
1059 Вызывает check (RenderCommandEncoder)
1061 Вызывает RenderCommandEncoder->setRenderPipelineState(PipelineState->RenderPipelineState.get())
```

<a id="sym-1168029"></a>

## FMetalCommandEncoder::SetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1065 · function

```
void FMetalCommandEncoder::SetViewport(MTL::Viewport const Viewport[],uint32 NumActive)
```

AST с фрагментами · строки 1065–1080

```
1067 Вызывает check(RenderCommandEncoder)
1068 Вызывает check(NumActive >= 1 && NumActive < ML_MaxViewports)
1069 Если (NumActive == 1)
1071   Вызывает RenderCommandEncoder->setViewport(Viewport[0])
1073 Ветка препроцессора — #if PLATFORM_MAC
1074   Операция — else { check(Device.SupportsFeature(EMetalFeaturesMultipleViewports))
1077   Вызывает RenderCommandEncoder->setViewports(Viewport, NumActive)
1078   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1168030"></a>

## FMetalCommandEncoder::SetFrontFacingWinding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1082 · function

```
void FMetalCommandEncoder::SetFrontFacingWinding(MTL::Winding const InFrontFacingWinding)
```

AST · строки 1082–1088

```
1084 Вызывает check (RenderCommandEncoder)
1086 Вызывает RenderCommandEncoder->setFrontFacingWinding(InFrontFacingWinding)
```

<a id="sym-1168031"></a>

## FMetalCommandEncoder::SetCullMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1090 · function

```
void FMetalCommandEncoder::SetCullMode(MTL::CullMode const InCullMode)
```

AST · строки 1090–1096

```
1092 Вызывает check (RenderCommandEncoder)
1094 Вызывает RenderCommandEncoder->setCullMode(InCullMode)
```

<a id="sym-1168032"></a>

## FMetalCommandEncoder::SetDepthBias

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1098 · function

```
void FMetalCommandEncoder::SetDepthBias(float const InDepthBias,float const InSlopeScale,float const InClamp)
```

AST · строки 1098–1104

```
1100 Вызывает check (RenderCommandEncoder)
1102 Вызывает RenderCommandEncoder->setDepthBias(InDepthBias, InSlopeScale, InClamp)
```

<a id="sym-1168033"></a>

## FMetalCommandEncoder::SetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1106 · function

```
void FMetalCommandEncoder::SetScissorRect(MTL::ScissorRect const Rect[],uint32 NumActive)
```

AST с фрагментами · строки 1106–1121

```
1108 Вызывает check(RenderCommandEncoder)
1109 Вызывает check(NumActive >= 1 && NumActive < ML_MaxViewports)
1110 Если (NumActive == 1)
1112   Вызывает RenderCommandEncoder->setScissorRect(Rect[0])
1114 Ветка препроцессора — #if PLATFORM_MAC
1115   Операция — else { check(Device.SupportsFeature(EMetalFeaturesMultipleViewports))
1118   Вызывает RenderCommandEncoder->setScissorRects(Rect, NumActive)
1119   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1168034"></a>

## FMetalCommandEncoder::SetTriangleFillMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1123 · function

```
void FMetalCommandEncoder::SetTriangleFillMode(MTL::TriangleFillMode const InFillMode)
```

AST · строки 1123–1129

```
1125 Вызывает check(RenderCommandEncoder)
1127 Вызывает RenderCommandEncoder->setTriangleFillMode(InFillMode)
```

<a id="sym-1168035"></a>

## FMetalCommandEncoder::SetDepthClipMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1131 · function

```
void FMetalCommandEncoder::SetDepthClipMode(MTL::DepthClipMode const InDepthClipMode)
```

AST · строки 1131–1137

```
1133 Вызывает check(RenderCommandEncoder)
1135 Вызывает RenderCommandEncoder->setDepthClipMode(InDepthClipMode)
```

<a id="sym-1168036"></a>

## FMetalCommandEncoder::SetBlendColor

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1139 · function

```
void FMetalCommandEncoder::SetBlendColor(float const Red,float const Green,float const Blue,float const Alpha)
```

AST · строки 1139–1145

```
1141 Вызывает check(RenderCommandEncoder)
1143 Вызывает RenderCommandEncoder->setBlendColor(Red, Green, Blue, Alpha)
```

<a id="sym-1168037"></a>

## FMetalCommandEncoder::SetDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1147 · function

```
void FMetalCommandEncoder::SetDepthStencilState(MTL::DepthStencilState * InDepthStencilState)
```

AST · строки 1147–1153

```
1149 Вызывает check (RenderCommandEncoder)
1151 Вызывает RenderCommandEncoder->setDepthStencilState(InDepthStencilState)
```

<a id="sym-1168038"></a>

## FMetalCommandEncoder::SetStencilReferenceValue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1155 · function

```
void FMetalCommandEncoder::SetStencilReferenceValue(uint32 const ReferenceValue)
```

AST · строки 1155–1161

```
1157 Вызывает check (RenderCommandEncoder)
1159 Вызывает RenderCommandEncoder->setStencilReferenceValue(ReferenceValue)
```

<a id="sym-1168039"></a>

## FMetalCommandEncoder::SetVisibilityResultMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1163 · function

```
void FMetalCommandEncoder::SetVisibilityResultMode(MTL::VisibilityResultMode const Mode,NS::UInteger const Offset)
```

AST · строки 1163–1170

```
1165 Вызывает check (RenderCommandEncoder)
1167 Вызывает check(Mode == MTL::VisibilityResultModeDisabled || RenderPassDesc->visibilityResultBuffer())
1168 Вызывает RenderCommandEncoder->setVisibilityResultMode(Mode, Offset)
```

<a id="sym-1168040"></a>

## FMetalCommandEncoder::SetShaderAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1174 · function

```
void FMetalCommandEncoder::SetShaderAccelerationStructure(MTL::FunctionType const FunctionType,MTLAccelerationStructurePtr AccelerationStructure,NS::UInteger const index)
```

AST · строки 1174–1192

```
1176 Если (AccelerationStructure)
1178   Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией |= с (1 << index)
1180 Иначе
1182   Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией &= с ~(1 << index)
1185 Записывает в ShaderBuffers[uint32(FunctionType)].AccelerationStructure[index] значение AccelerationStructure
1186 Записывает в ShaderBuffers[uint32(FunctionType)].Buffers[index] значение nullptr
1187 Записывает в ShaderBuffers[uint32(FunctionType)].Bytes[index] значение nullptr
1188 Записывает в ShaderBuffers[uint32(FunctionType)].Offsets[index] значение 0
1189 Записывает в ShaderBuffers[uint32(FunctionType)].Usage[index] значение MTL::ResourceUsage(0)
1191 Вызывает SetShaderBufferInternal(FunctionType, index)
```

<a id="sym-1168041"></a>

## FMetalCommandEncoder::SetShaderBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1195 · function

```
void FMetalCommandEncoder::SetShaderBuffer(MTL::FunctionType const FunctionType,FMetalBufferPtr Buffer,NS::UInteger const Offset,NS::UInteger const Length,NS::UInteger index,MTL::ResourceUsage const Usage,EPixelFormat const Format,NS::UInteger const ElementRowPitch,TArray<TTuple<MTL::Resource *,MTL::ResourceUsage>> ReferencedResources)
```

AST · строки 1195–1234

```
1197 Вызывает FenceResource(Buffer->GetMTLBuffer(), FunctionType)
1198 Вызывает check(index < ML_MaxBuffers)
1200 Если (Buffer && (ShaderBuffers[uint32(FunctionType)].Bound & (1 << index)) && ShaderBuffers[uint32(FunctionType)].Buffers[index] == Buffer)
1203   Если (ShaderBuffers[uint32(FunctionType)].Offsets[index] != Offset || ShaderBuffers[uint32(FunctionType)].Usage[index] != Usage)
1206     Вызывает SetShaderBufferOffset(FunctionType, Offset, Length, index)
1207     Записывает в ShaderBuffers[uint32(FunctionType)].Usage[index] значение Usage
1208     Записывает в ShaderBuffers[uint32(FunctionType)].ReferencedResources[index] значение ReferencedResources
1209     Вызывает ShaderBuffers[uint32(FunctionType)].SetBufferMetaData(index, Length, GMetalBufferFormats[Format].DataFormat, ElementRowPitch)
1212 Иначе
1214   Если (Buffer)
1216     Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией |= с (1 << index)
1218   Иначе
1220     Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией &= с ~(1 << index)
1222   Записывает в ShaderBuffers[uint32(FunctionType)].Buffers[index] значение Buffer
1223   Записывает в ShaderBuffers[uint32(FunctionType)].Bytes[index] значение nullptr
1224   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1225     Записывает в ShaderBuffers[uint32(FunctionType)].AccelerationStructure[index] значение nullptr
1227   Записывает в ShaderBuffers[uint32(FunctionType)].ReferencedResources[index] значение ReferencedResources
1228   Записывает в ShaderBuffers[uint32(FunctionType)].Offsets[index] значение Offset
1229   Записывает в ShaderBuffers[uint32(FunctionType)].Usage[index] значение Usage
1230   Вызывает ShaderBuffers[uint32(FunctionType)].SetBufferMetaData(index, Length, GMetalBufferFormats[Format].DataFormat, ElementRowPitch)
1232   Вызывает SetShaderBufferInternal(FunctionType, index)
```

<a id="sym-1168042"></a>

## FMetalCommandEncoder::SetShaderData

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1236 · function

```
void FMetalCommandEncoder::SetShaderData(MTL::FunctionType const FunctionType,FMetalBufferData * Data,NS::UInteger const Offset,NS::UInteger const Index,EPixelFormat const Format,NS::UInteger const ElementRowPitch)
```

AST · строки 1236–1259

```
1238 Вызывает check(Index < ML_MaxBuffers)
1240 Если (Data)
1242   Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией |= с (1 << Index)
1244 Иначе
1246   Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией &= с ~(1 << Index)
1249 Записывает в ShaderBuffers[uint32(FunctionType)].Buffers[Index] значение nullptr
1250 Ветка препроцессора — #if METAL_RHI_RAYTRACING
1251   Записывает в ShaderBuffers[uint32(FunctionType)].AccelerationStructure[Index] значение nullptr
1253 Вызывает ShaderBuffers[uint32(FunctionType)].ReferencedResources[Index].Empty()
1254 Записывает в ShaderBuffers[uint32(FunctionType)].Bytes[Index] значение Data
1255 Записывает в ShaderBuffers[uint32(FunctionType)].Offsets[Index] значение Offset
1256 Записывает в ShaderBuffers[uint32(FunctionType)].Usage[Index] значение MTL::ResourceUsageRead
1257 Вызывает ShaderBuffers[uint32(FunctionType)].SetBufferMetaData(Index, Data ? (Data->Len - Offset) : 0, GMetalBufferFormats[Format].DataFormat, ElementRowPitch)
1258 Вызывает SetShaderBufferInternal(FunctionType, Index)
```

<a id="sym-1168043"></a>

## FMetalCommandEncoder::SetShaderBytes

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1261 · function

```
void FMetalCommandEncoder::SetShaderBytes(MTL::FunctionType const FunctionType,uint8 const * Bytes,NS::UInteger const Length,NS::UInteger const Index)
```

AST · строки 1261–1325

```
1263 Вызывает check(Index < ML_MaxBuffers)
1265 Если (Bytes && Length)
1267   Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией |= с (1 << Index)
1269   Выбор ветви — switch (FunctionType)
1271     Ветка MTL::FunctionTypeVertex
1272       Вызывает check(RenderCommandEncoder)
1273       Вызывает RenderCommandEncoder->setVertexBytes(Bytes, Length, Index)
1274       Выходит из ближайшего цикла или switch — break;
1275     Ветка MTL::FunctionTypeFragment
1276       Вызывает check(RenderCommandEncoder)
1277       Вызывает RenderCommandEncoder->setFragmentBytes(Bytes, Length, Index)
1278       Выходит из ближайшего цикла или switch — break;
1279     Ветка MTL::FunctionTypeKernel
1280       Вызывает check(ComputeCommandEncoder)
1281       Вызывает ComputeCommandEncoder->setBytes(Bytes, Length, Index)
1282       Выходит из ближайшего цикла или switch — break;
1283     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1284       Ветка MTL::FunctionTypeMesh
1285         Вызывает check(RenderCommandEncoder)
1286         Вызывает RenderCommandEncoder->setMeshBytes(Bytes, Length, Index)
1287         Выходит из ближайшего цикла или switch — break;
1288       Ветка MTL::FunctionTypeObject
1289         Вызывает check(RenderCommandEncoder)
1290         Вызывает RenderCommandEncoder->setObjectBytes(Bytes, Length, Index)
1291         Выходит из ближайшего цикла или switch — break;
1293     Ветка default
1294       Вызывает check(false)
1295       Выходит из ближайшего цикла или switch — break;
1298   Записывает в ShaderBuffers[uint32(FunctionType)].Buffers[Index] значение nullptr
1300   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1301     Записывает в ShaderBuffers[uint32(FunctionType)].AccelerationStructure[Index] значение nullptr
1303   Вызывает ShaderBuffers[uint32(FunctionType)].ReferencedResources[Index].Empty()
1304   Записывает в ShaderBuffers[uint32(FunctionType)].Bytes[Index] значение nullptr
1305   Записывает в ShaderBuffers[uint32(FunctionType)].Offsets[Index] значение 0
1306   Записывает в ShaderBuffers[uint32(FunctionType)].Usage[Index] значение MTL::ResourceUsageRead
1307   Вызывает ShaderBuffers[uint32(FunctionType)].SetBufferMetaData(Index, Length, GMetalBufferFormats[PF_Unknown].DataFormat, 0)
1309 Иначе
1311   Обновляет ShaderBuffers[uint32(FunctionType)].Bound операцией &= с ~(1 << Index)
1313   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1314     Записывает в ShaderBuffers[uint32(FunctionType)].AccelerationStructure[Index] значение nullptr
1316   Вызывает ShaderBuffers[uint32(FunctionType)].ReferencedResources[Index].Empty()
1317   Записывает в ShaderBuffers[uint32(FunctionType)].Buffers[Index] значение nullptr
1318   Записывает в ShaderBuffers[uint32(FunctionType)].Bytes[Index] значение nullptr
1319   Записывает в ShaderBuffers[uint32(FunctionType)].Offsets[Index] значение 0
1320   Записывает в ShaderBuffers[uint32(FunctionType)].Usage[Index] значение MTL::ResourceUsage(0)
1321   Вызывает ShaderBuffers[uint32(FunctionType)].SetBufferMetaData(Index, 0, GMetalBufferFormats[PF_Unknown].DataFormat, 0)
1324 Вызывает SetShaderBufferInternal(FunctionType, Index)
```

<a id="sym-1168044"></a>

## FMetalCommandEncoder::SetShaderBufferOffset

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1327 · function

```
void FMetalCommandEncoder::SetShaderBufferOffset(MTL::FunctionType FunctionType,NS::UInteger const Offset,NS::UInteger const Length,NS::UInteger const index)
```

AST · строки 1327–1362

```
1329 Вызывает check(index < ML_MaxBuffers)
1330 Вызывает checkf(ShaderBuffers[uint32(FunctionType)].Buffers[index] && (ShaderBuffers[uint32(FunctionType)].Bound & (1 << index)), TEXT("Buffer must already be bound"))
1331 Записывает в ShaderBuffers[uint32(FunctionType)].Offsets[index] значение Offset
1332 Вызывает ShaderBuffers[uint32(FunctionType)].SetBufferMetaData(index, Length, GMetalBufferFormats[PF_Unknown].DataFormat, 0)
1334 Выбор ветви — switch (FunctionType)
1336   Ветка MTL::FunctionTypeVertex
1337     Вызывает check (RenderCommandEncoder)
1338     Вызывает RenderCommandEncoder->setVertexBufferOffset(Offset + ShaderBuffers[uint32(FunctionType)].Buffers[index]->GetOffset(), index)
1339     Выходит из ближайшего цикла или switch — break;
1340   Ветка MTL::FunctionTypeFragment
1341     Вызывает check(RenderCommandEncoder)
1342     Вызывает RenderCommandEncoder->setFragmentBufferOffset(Offset + ShaderBuffers[uint32(FunctionType)].Buffers[index]->GetOffset(), index)
1343     Выходит из ближайшего цикла или switch — break;
1344   Ветка MTL::FunctionTypeKernel
1345     Вызывает check (ComputeCommandEncoder)
1346     Вызывает ComputeCommandEncoder->setBufferOffset(Offset + ShaderBuffers[uint32(FunctionType)].Buffers[index]->GetOffset(), index)
1347     Выходит из ближайшего цикла или switch — break;
1348   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1349     Ветка MTL::FunctionTypeObject
1350       Вызывает check(RenderCommandEncoder)
1351       Вызывает RenderCommandEncoder->setObjectBufferOffset(Offset + ShaderBuffers[uint32(FunctionType)].Buffers[index]->GetOffset(), index)
1352       Выходит из ближайшего цикла или switch — break;
1353     Ветка MTL::FunctionTypeMesh
1354       Вызывает check(RenderCommandEncoder)
1355       Вызывает RenderCommandEncoder->setMeshBufferOffset(Offset + ShaderBuffers[uint32(FunctionType)].Buffers[index]->GetOffset(), index)
1356       Выходит из ближайшего цикла или switch — break;
1358   Ветка default
1359     Вызывает check(false)
1360     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168045"></a>

## FMetalCommandEncoder::SetShaderTexture

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1364 · function

```
void FMetalCommandEncoder::SetShaderTexture(MTL::FunctionType FunctionType,MTL::Texture * Texture,NS::UInteger index,MTL::ResourceUsage Usage)
```

AST · строки 1364–1398

```
1366 Вызывает FenceResource(Texture, FunctionType)
1367 Вызывает check(index < ML_MaxTextures)
1368 Выбор ветви — switch (FunctionType)
1370   Ветка MTL::FunctionTypeVertex
1371     Вызывает check (RenderCommandEncoder)
1372     Вызывает RenderCommandEncoder->setVertexTexture(Texture, index)
1373     Выходит из ближайшего цикла или switch — break;
1374   Ветка MTL::FunctionTypeFragment
1375     Вызывает check(RenderCommandEncoder)
1376     Вызывает RenderCommandEncoder->setFragmentTexture(Texture, index)
1377     Выходит из ближайшего цикла или switch — break;
1378   Ветка MTL::FunctionTypeKernel
1379     Вызывает check (ComputeCommandEncoder)
1380     Вызывает ComputeCommandEncoder->setTexture(Texture, index)
1381     Выходит из ближайшего цикла или switch — break;
1382   Ветка default
1383     Вызывает check(false)
1384     Выходит из ближайшего цикла или switch — break;
1387 Если (Texture)
1389   Объявляет — uint8 Swizzle[4] = {0,0,0,0};
1390   Вызывает assert(sizeof(Swizzle) == sizeof(uint32))
1391   Если (Texture->pixelFormat() == MTL::PixelFormatX32_Stencil8 || Texture->pixelFormat() == MTL::PixelFormatX24_Stencil8)
1393     Записывает в Swizzle[0] значение Swizzle[1] = Swizzle[2] = Swizzle[3] = 1
1396   Вызывает ShaderBuffers[uint32(FunctionType)].SetTextureSwizzle(index, Swizzle)
```

<a id="sym-1168046"></a>

## FMetalCommandEncoder::SetShaderSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1400 · function

```
void FMetalCommandEncoder::SetShaderSamplerState(MTL::FunctionType FunctionType,MTL::SamplerState * Sampler,NS::UInteger index)
```

AST · строки 1400–1421

```
1402 Вызывает check(index < ML_MaxSamplers)
1403 Выбор ветви — switch (FunctionType)
1405   Ветка MTL::FunctionTypeVertex
1406     Вызывает check (RenderCommandEncoder)
1407     Вызывает RenderCommandEncoder->setVertexSamplerState(Sampler, index)
1408     Выходит из ближайшего цикла или switch — break;
1409   Ветка MTL::FunctionTypeFragment
1410     Вызывает check (RenderCommandEncoder)
1411     Вызывает RenderCommandEncoder->setFragmentSamplerState(Sampler, index)
1412     Выходит из ближайшего цикла или switch — break;
1413   Ветка MTL::FunctionTypeKernel
1414     Вызывает check (ComputeCommandEncoder)
1415     Вызывает ComputeCommandEncoder->setSamplerState(Sampler, index)
1416     Выходит из ближайшего цикла или switch — break;
1417   Ветка default
1418     Вызывает check(false)
1419     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168047"></a>

## FMetalCommandEncoder::SetShaderSideTable

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1423 · function

```
void FMetalCommandEncoder::SetShaderSideTable(MTL::FunctionType const FunctionType,NS::UInteger const Index)
```

AST · строки 1423–1429

```
1425 Если (Index < ML_MaxBuffers)
1427   Вызывает SetShaderData(FunctionType, ShaderBuffers[uint32(FunctionType)].SideTable, 0, Index)
```

<a id="sym-1168048"></a>

## FMetalCommandEncoder::UseIndirectArgumentResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1431 · function

```
void FMetalCommandEncoder::UseIndirectArgumentResource(MTL::Texture * Texture,MTL::ResourceUsage const Usage)
```

AST · строки 1431–1435

```
1433 Вызывает FenceResource(Texture, MTL::FunctionTypeVertex)
1434 Вызывает UseResource(Texture, Usage)
```

<a id="sym-1168049"></a>

## FMetalCommandEncoder::UseIndirectArgumentResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1437 · function

```
void FMetalCommandEncoder::UseIndirectArgumentResource(FMetalBufferPtr Buffer,MTL::ResourceUsage const Usage)
```

AST · строки 1437–1442

```
1439 Объявляет — MTL::Buffer* MTLBuffer = Buffer->GetMTLBuffer();
1440 Вызывает FenceResource(MTLBuffer, MTL::FunctionTypeVertex)
1441 Вызывает UseResource(MTLBuffer, Usage)
```

<a id="sym-1168050"></a>

## FMetalCommandEncoder::TransitionResources

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1444 · function

```
void FMetalCommandEncoder::TransitionResources(MTL::Resource * Resource)
```

Передаёт управление TransitionedResources.Add с аргументами Resource. Сам вызов записан как отдельная инструкция.

AST · строки 1444–1447

```
1446 Вызывает TransitionedResources.Add(Resource)
```

<a id="sym-1168051"></a>

## FMetalCommandEncoder::SetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1451 · function

```
void FMetalCommandEncoder::SetComputePipelineState(FMetalShaderPipelinePtr State)
```

AST · строки 1451–1457

```
1453 Вызывает check (ComputeCommandEncoder)
1455 Вызывает ComputeCommandEncoder->setComputePipelineState(State->ComputePipelineState.get())
```

<a id="sym-1168052"></a>

## FMetalCommandEncoder::SetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1459 · function

```
void FMetalCommandEncoder::SetComputePipelineState(MTL::ComputePipelineState * State)
```

AST · строки 1459–1466

```
1461 Вызывает check (ComputeCommandEncoder)
1462 Вызывает check (State)
1464 Вызывает ComputeCommandEncoder->setComputePipelineState(State)
```

<a id="sym-1168053"></a>

## FMetalCommandEncoder::GetRingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1470 · function

```
FMetalSubBufferRing & FMetalCommandEncoder::GetRingBuffer(void)
```

Границы Ctags · строки 1470–1473

```
1472 Возвращает RingBuffer
```

<a id="sym-1168054"></a>

## FMetalCommandEncoder::FenceResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1479 · function

```
void FMetalCommandEncoder::FenceResource(MTL::Texture * Resource,const MTL::FunctionType Function,bool bIsRenderTarget)
```

AST · строки 1479–1519

```
1481 Объявляет — MTL::Resource* Res = Resource;
1482 Объявляет — MTL::Texture* Parent = Resource->parentTexture();
1483 Объявляет — MTL::Buffer* Buffer = Resource->buffer();
1484 Если (Parent)
1486   Записывает в Res значение Parent
1488 Иначе
1488   Если (Buffer)
1490     Записывает в Res значение Buffer
1493 Объявляет — FMetalBarrierScope& BarrierScope = CommandEncoderFence.BarrierScope;
1494 Если (CommandEncoderFence.FenceResources.Contains(Res))
1496   Выбор ветви — switch (Function)
1498     Ветка MTL::FunctionTypeKernel
1499       Записывает в BarrierScope.TexturesWaitStage значение EMetalFenceWaitStage::BeforeVertex
1500       Выходит из ближайшего цикла или switch — break;
1501     Ветка MTL::FunctionTypeVertex
1502       Записывает в BarrierScope.TexturesWaitStage значение EMetalFenceWaitStage::BeforeVertex
1503       Выходит из ближайшего цикла или switch — break;
1504     Ветка MTL::FunctionTypeFragment
1505       Если (bIsRenderTarget)
1507         Записывает в BarrierScope.RenderTargetsWaitStage значение EMetalFenceWaitStage::BeforeFragment
1509       Иначе
1509         Если (BarrierScope.TexturesWaitStage == EMetalFenceWaitStage::None)
1511           Записывает в BarrierScope.TexturesWaitStage значение EMetalFenceWaitStage::BeforeFragment
1513       Выходит из ближайшего цикла или switch — break;
1514     Ветка default
1515       Вызывает checkNoEntry()
1516       Выходит из ближайшего цикла или switch — break;
1517   Операция — ;
```

<a id="sym-1168055"></a>

## FMetalCommandEncoder::FenceResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1521 · function

```
void FMetalCommandEncoder::FenceResource(MTL::Buffer * Resource,const MTL::FunctionType Function)
```

AST · строки 1521–1546

```
1523 Объявляет — MTL::Resource* Res = Resource;
1524 Объявляет — FMetalBarrierScope& BarrierScope = CommandEncoderFence.BarrierScope;
1525 Если (CommandEncoderFence.FenceResources.Contains(Res))
1527   Выбор ветви — switch (Function)
1529     Ветка MTL::FunctionTypeKernel
1530       Записывает в BarrierScope.BuffersWaitStage значение EMetalFenceWaitStage::BeforeVertex
1531       Выходит из ближайшего цикла или switch — break;
1532     Ветка MTL::FunctionTypeVertex
1533       Записывает в BarrierScope.BuffersWaitStage значение EMetalFenceWaitStage::BeforeVertex
1534       Выходит из ближайшего цикла или switch — break;
1535     Ветка MTL::FunctionTypeFragment
1536       Если (BarrierScope.BuffersWaitStage == EMetalFenceWaitStage::None)
1538         Записывает в BarrierScope.BuffersWaitStage значение EMetalFenceWaitStage::BeforeFragment
1540       Выходит из ближайшего цикла или switch — break;
1541     Ветка default
1542       Вызывает checkNoEntry()
1543       Выходит из ближайшего цикла или switch — break;
1544   Операция — ;
```

<a id="sym-1168056"></a>

## FMetalCommandEncoder::UseHeaps

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1548 · function

```
void FMetalCommandEncoder::UseHeaps(TArray<MTL::Heap * > const & Heaps,const MTL::FunctionType Function)
```

AST · строки 1548–1580

```
1550 Если (RenderCommandEncoder)
1552   Объявляет — MTL::RenderStages RenderStage = (MTL::RenderStages)0;
1553   Выбор ветви — switch (Function)
1555     Ветка MTL::FunctionTypeVertex
1556       Обновляет RenderStage операцией |= с MTLRenderStageVertex
1557       Выходит из ближайшего цикла или switch — break;
1558     Ветка MTL::FunctionTypeFragment
1559       Обновляет RenderStage операцией |= с MTLRenderStageFragment
1560       Выходит из ближайшего цикла или switch — break;
1561     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1562       Ветка MTL::FunctionTypeMesh
1563         Обновляет RenderStage операцией |= с MTLRenderStageMesh
1564         Выходит из ближайшего цикла или switch — break;
1565       Ветка MTL::FunctionTypeObject
1566         Обновляет RenderStage операцией |= с MTLRenderStageObject
1567         Выходит из ближайшего цикла или switch — break;
1569     Ветка default
1570       Вызывает checkNoEntry()
1571       Выходит из ближайшего цикла или switch — break;
1574   Вызывает RenderCommandEncoder->useHeaps(Heaps.GetData(), Heaps.Num(), RenderStage)
1576 Иначе
1576   Если (ComputeCommandEncoder)
1578     Вызывает ComputeCommandEncoder->useHeaps(Heaps.GetData(), Heaps.Num())
```

<a id="sym-1168057"></a>

## FMetalCommandEncoder::UseResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1582 · function

```
void FMetalCommandEncoder::UseResource(MTL::Resource * Resource,MTL::ResourceUsage const Usage)
```

AST · строки 1582–1607

```
1585 Объявляет — auto IsAlreadyResident = ResourceUsage.Find(Resource);
1586 Если (!IsAlreadyResident)
1588   Вызывает ResourceUsage.Add(Resource, Usage)
1590 Иначе
1590   Если (Usage != *IsAlreadyResident)
1592     Записывает в ResourceUsage[Resource] значение Usage
1594   Иначе
1596     Завершает вызов без значения
1599 Если (RenderCommandEncoder)
1601   Вызывает RenderCommandEncoder->useResource(Resource, Usage)
1603 Иначе
1603   Если (ComputeCommandEncoder)
1605     Вызывает ComputeCommandEncoder->useResource(Resource, Usage)
```

<a id="sym-1168058"></a>

## FMetalCommandEncoder::UseResources

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1609 · function

```
void FMetalCommandEncoder::UseResources(TArray<MTL::Resource * > const & Resources,MTL::ResourceUsage const Usage,MTL::RenderStages RenderStages)
```

AST · строки 1609–1620

```
1611 Если (RenderCommandEncoder)
1613   Вызывает checkSlow(RenderStages != 0)
1614   Вызывает RenderCommandEncoder->useResources(Resources.GetData(), Resources.Num(), Usage, RenderStages)
1616 Иначе
1616   Если (ComputeCommandEncoder)
1618     Вызывает ComputeCommandEncoder->useResources(Resources.GetData(), Resources.Num(), Usage)
```

<a id="sym-1168059"></a>

## FMetalCommandEncoder::SetShaderBufferInternal

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 1622 · function

```
void FMetalCommandEncoder::SetShaderBufferInternal(MTL::FunctionType Function,uint32 Index)
```

AST с фрагментами · строки 1622–1802

```
1624 Объявляет — FMetalBufferBindings& Binding = ShaderBuffers[uint32(Function)];
1626 Объявляет — NS::UInteger Offset = Binding.Offsets[Index];
1628 Объявляет — bool bBufferHasBytes = Binding.Bytes[Index] != nullptr;
1630 Объявляет — TArray<TTuple<MTL::Resource*, MTL::ResourceUsage>> ReferencedResources = ShaderBuffers[uint32(Function)].ReferencedResources[Index];
1631 Выбор ветви — switch (Function)
1633   Ветка MTL::FunctionTypeKernel
1634     Перебор — for (TTuple<MTL::Resource*, MTL::ResourceUsage>& ReferencedResource : ReferencedResources)
1636       Вызывает ComputeCommandEncoder->useResource( ReferencedResource.Key, ReferencedResource.Value )
1641     Выходит из ближайшего цикла или switch — break;
1642   Ветка MTL::FunctionTypeVertex
1643     Перебор — for (TTuple<MTL::Resource*, MTL::ResourceUsage>& ReferencedResource : ReferencedResources)
1645       Вызывает RenderCommandEncoder->useResource( ReferencedResource.Key, ReferencedResource.Value, MTL::RenderStageVertex )
1651     Выходит из ближайшего цикла или switch — break;
1652   Ветка MTL::FunctionTypeFragment
1653     Перебор — for (TTuple<MTL::Resource*, MTL::ResourceUsage>& ReferencedResource : ReferencedResources)
1655       Вызывает RenderCommandEncoder->useResource( ReferencedResource.Key, ReferencedResource.Value, MTL::RenderStageFragment )
1661     Выходит из ближайшего цикла или switch — break;
1662   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1663     Ветка MTL::FunctionTypeObject
1664       Перебор — for (TTuple<MTL::Resource*, MTL::ResourceUsage>& ReferencedResource : ReferencedResources)
1666         Вызывает RenderCommandEncoder->useResource( ReferencedResource.Key, ReferencedResource.Value, MTL::RenderStageObject )
1672       Выходит из ближайшего цикла или switch — break;
1673     Ветка MTL::FunctionTypeMesh
1674       Перебор — for (TTuple<MTL::Resource*, MTL::ResourceUsage>& ReferencedResource : ReferencedResources)
1676         Вызывает RenderCommandEncoder->useResource( ReferencedResource.Key, ReferencedResource.Value, MTL::RenderStageMesh )
1682       Выходит из ближайшего цикла или switch — break;
1684   Ветка default
1685     Вызывает checkNoEntry()
1686     Выходит из ближайшего цикла или switch — break;
1687 Операция — ;
1689 Объявляет — FMetalBufferPtr Buffer = Binding.Buffers[Index];
1690 Ветка препроцессора — #if METAL_RHI_RAYTRACING
1691   Объявляет — MTLAccelerationStructurePtr AS = ShaderBuffers[uint32(Function)].AccelerationStructure[Index];
1692   Если (AS)
1694     Выбор ветви — switch (Function)
1696       Ветка MTL::FunctionTypeKernel
1697         Обновляет ShaderBuffers[uint32(Function)].Bound операцией |= с (1 << Index)
1698         Вызывает check(ComputeCommandEncoder)
1699         Вызывает ComputeCommandEncoder->useResource(AS.get(), MTL::ResourceUsageRead)
1700         Вызывает ComputeCommandEncoder->setAccelerationStructure(AS.get(), Index)
1701         Выходит из ближайшего цикла или switch — break;
1702       Ветка default
1703         Вызывает checkNoEntry()
1704         Выходит из ближайшего цикла или switch — break;
1707   Фрагмент с неоднозначным синтаксисом — else
1709 Если (Buffer)
1711   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
1712     Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)
1714       Вызывает ActiveBuffers.Add(Buffer)
1717   Объявляет — MTL::Buffer* MTLBuffer = Buffer->GetMTLBuffer();
1718   Вызывает FenceResource(MTLBuffer, Function)
1719   Выбор ветви — switch (Function)
1721     Ветка MTL::FunctionTypeVertex
1722       Обновляет Binding.Bound операцией |= с (1 << Index)
1723       Вызывает check(RenderCommandEncoder)
1724       Вызывает RenderCommandEncoder->setVertexBuffer(MTLBuffer, Offset + Buffer->GetOffset(), Index)
1725       Выходит из ближайшего цикла или switch — break;
1727     Ветка MTL::FunctionTypeFragment
1728       Обновляет Binding.Bound операцией |= с (1 << Index)
1729       Вызывает check(RenderCommandEncoder)
1730       Вызывает RenderCommandEncoder->setFragmentBuffer(MTLBuffer, Offset + Buffer->GetOffset(), Index)
1731       Выходит из ближайшего цикла или switch — break;
1733     Ветка MTL::FunctionTypeKernel
1734       Обновляет Binding.Bound операцией |= с (1 << Index)
1735       Вызывает check(ComputeCommandEncoder)
1736       Вызывает ComputeCommandEncoder->setBuffer(MTLBuffer, Offset + Buffer->GetOffset(), Index)
1737       Выходит из ближайшего цикла или switch — break;
1739     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1740       Ветка MTL::FunctionTypeObject
1741         Обновляет Binding.Bound операцией |= с (1 << Index)
1742         Вызывает check(RenderCommandEncoder)
1743         Вызывает RenderCommandEncoder->setObjectBuffer(MTLBuffer, Offset + Buffer->GetOffset(), Index)
1744         Выходит из ближайшего цикла или switch — break;
1746       Ветка MTL::FunctionTypeMesh
1747         Обновляет Binding.Bound операцией |= с (1 << Index)
1748         Вызывает check(RenderCommandEncoder)
1749         Вызывает RenderCommandEncoder->setMeshBuffer(MTLBuffer, Offset + Buffer->GetOffset(), Index)
1750         Выходит из ближайшего цикла или switch — break;
1753     Ветка default
1754       Вызывает check(false)
1755       Выходит из ближайшего цикла или switch — break;
1758 Иначе
1758   Если (bBufferHasBytes)
1760     Объявляет — uint8 const* Bytes = (((uint8 const*)Binding.Bytes[Index]->Data) + Binding.Offsets[Index]);
1761     Объявляет — uint32 Len = Binding.Bytes[Index]->Len - Binding.Offsets[Index];
1763     Выбор ветви — switch (Function)
1765       Ветка MTL::FunctionTypeVertex
1766         Обновляет Binding.Bound операцией |= с (1 << Index)
1767         Вызывает check(RenderCommandEncoder)
1768         Вызывает RenderCommandEncoder->setVertexBytes(Bytes, Len, Index)
1769         Выходит из ближайшего цикла или switch — break;
1771       Ветка MTL::FunctionTypeFragment
1772         Обновляет Binding.Bound операцией |= с (1 << Index)
1773         Вызывает check(RenderCommandEncoder)
1774         Вызывает RenderCommandEncoder->setFragmentBytes(Bytes, Len, Index)
1775         Выходит из ближайшего цикла или switch — break;
1777       Ветка MTL::FunctionTypeKernel
1778         Обновляет Binding.Bound операцией |= с (1 << Index)
1779         Вызывает check(ComputeCommandEncoder)
1780         Вызывает ComputeCommandEncoder->setBytes(Bytes, Len, Index)
1781         Выходит из ближайшего цикла или switch — break;
1783       Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1784         Ветка MTL::FunctionTypeObject
1785           Обновляет Binding.Bound операцией |= с (1 << Index)
1786           Вызывает check(RenderCommandEncoder)
1787           Вызывает RenderCommandEncoder->setObjectBytes(Bytes, Len, Index)
1788           Выходит из ближайшего цикла или switch — break;
1790         Ветка MTL::FunctionTypeMesh
1791           Обновляет Binding.Bound операцией |= с (1 << Index)
1792           Вызывает check(RenderCommandEncoder)
1793           Вызывает RenderCommandEncoder->setMeshBytes(Bytes, Len, Index)
1794           Выходит из ближайшего цикла или switch — break;
1797       Ветка default
1798         Вызывает check(false)
1799         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168060"></a>

## FMetalCommandData::ToString

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 48 · prototype

```
FString FMetalCommandData::ToString() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167994)

<a id="sym-1168061"></a>

## FMetalBarrierScope::FMetalBarrierScope

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 78 · function

```
FMetalBarrierScope::FMetalBarrierScope()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Reset()
```

<a id="sym-1168062"></a>

## FMetalBarrierScope::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 83 · function

```
void FMetalBarrierScope::Reset()
```

AST · строки 83–88

```
85 Записывает в BuffersWaitStage значение EMetalFenceWaitStage::None
86 Записывает в RenderTargetsWaitStage значение EMetalFenceWaitStage::None
87 Записывает в TexturesWaitStage значение EMetalFenceWaitStage::None
```

<a id="sym-1168063"></a>

## FMetalBarrierScope::GetFenceWaitStage

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 90 · function

```
EMetalFenceWaitStage::Type FMetalBarrierScope::GetFenceWaitStage()
```

AST · строки 90–101

```
92 Если (BuffersWaitStage == EMetalFenceWaitStage::BeforeVertex || TexturesWaitStage == EMetalFenceWaitStage::BeforeVertex)
95   Возвращает EMetalFenceWaitStage::BeforeVertex
97 Иначе
99   Возвращает EMetalFenceWaitStage::BeforeFragment
```

<a id="sym-1168064"></a>

## FMetalCommandEncoderFence::FMetalCommandEncoderFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 113 · prototype

```
FMetalCommandEncoderFence::FMetalCommandEncoderFence()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1168065"></a>

## FMetalCommandEncoderFence::FMetalCommandEncoderFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 115 · function

```
FMetalCommandEncoderFence::FMetalCommandEncoderFence(FMetalCommandEncoderFence && In)
```

AST · строки 115–119

```
117 Записывает в FenceResources значение MoveTemp(In.FenceResources)
118 Записывает в Fence значение In.Fence
```

<a id="sym-1168066"></a>

## FMetalCommandEncoderFence::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 121 · function

```
FMetalCommandEncoderFence & FMetalCommandEncoderFence::operator =(FMetalCommandEncoderFence && lhs)
```

Границы Ctags · строки 121–129

```
123 Если (this != &lhs)
125   Записывает в FenceResources значение MoveTemp(lhs.FenceResources)
126   Записывает в Fence значение lhs.Fence
128 Возвращает *this
```

<a id="sym-1168067"></a>

## FMetalCommandEncoderFence::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 131 · function

```
void FMetalCommandEncoderFence::Reset()
```

AST · строки 131–136

```
133 Вызывает FenceResources.Empty()
134 Записывает в Fence значение nullptr
135 Вызывает BarrierScope.Reset()
```

<a id="sym-1168068"></a>

## FMetalCommandEncoder::FMetalCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 152 · prototype

```
FMetalCommandEncoder::FMetalCommandEncoder(FMetalDevice & Device,FMetalCommandQueue & CommandQueue)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167995)

Комментарий исходника

```
Default constructor
```

<a id="sym-1168069"></a>

## FMetalCommandEncoder::Release

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 155 · prototype

```
void FMetalCommandEncoder::Release(void)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167996)

Комментарий исходника

```
Release Function
```

<a id="sym-1168070"></a>

## FMetalCommandEncoder::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 158 · prototype

```
void FMetalCommandEncoder::Reset(void)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167997)

Комментарий исходника

```
Reset cached state for reuse
```

<a id="sym-1168071"></a>

## FMetalCommandEncoder::ResetLive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 161 · prototype

```
void FMetalCommandEncoder::ResetLive(void)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167998)

Комментарий исходника

```
Reset cached state for reuse while in rendering
```

<a id="sym-1168072"></a>

## FMetalCommandEncoder::StartCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 169 · prototype

```
void FMetalCommandEncoder::StartCommandBuffer(void)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167999)

Комментарий исходника

```
Start encoding to CommandBuffer. It is an error to call this with any outstanding command encoders or current command buffer.
Instead call EndEncoding & CommitCommandBuffer before calling this.
```

<a id="sym-1168073"></a>

## FMetalCommandEncoder::EndCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 174 · prototype

```
void FMetalCommandEncoder::EndCommandBuffer(FMetalRHICommandContext * Context)
```

[Разбор связанной реализации](symbols-1168.md#sym-1168000)

Комментарий исходника

```
Will deprecate in 5.6, splits the command buffer into chunks, required for profiling until we switch to encoder counter buffers
```

<a id="sym-1168074"></a>

## FMetalCommandEncoder::GetCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 179 · function

```
FMetalCommandBuffer * FMetalCommandEncoder::GetCommandBuffer()
```

AST · строки 179–179

```
179 Возвращает CommandBuffer
```

<a id="sym-1168075"></a>

## FMetalCommandEncoder::GetCommandBufferIndex

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 182 · function

```
uint32 FMetalCommandEncoder::GetCommandBufferIndex() const
```

AST · строки 182–182

```
182 Возвращает CmdBufIndex
```

<a id="sym-1168076"></a>

## FMetalCommandEncoder::IsParallelRenderCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 187 · function

```
bool FMetalCommandEncoder::IsParallelRenderCommandEncoderActive(void) const
```

AST · строки 187–190

```
189 Возвращает ParallelRenderCommandEncoder.get() != nullptr
```

<a id="sym-1168077"></a>

## FMetalCommandEncoder::IsRenderCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 193 · function

```
bool FMetalCommandEncoder::IsRenderCommandEncoderActive(void) const
```

AST · строки 193–196

```
195 Возвращает RenderCommandEncoder.get() != nullptr
```

<a id="sym-1168078"></a>

## FMetalCommandEncoder::IsComputeCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 199 · function

```
bool FMetalCommandEncoder::IsComputeCommandEncoderActive(void) const
```

AST · строки 199–202

```
201 Возвращает ComputeCommandEncoder.get() != nullptr
```

<a id="sym-1168079"></a>

## FMetalCommandEncoder::IsBlitCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 205 · function

```
bool FMetalCommandEncoder::IsBlitCommandEncoderActive(void) const
```

AST · строки 205–208

```
207 Возвращает BlitCommandEncoder.get() != nullptr
```

<a id="sym-1168080"></a>

## FMetalCommandEncoder::IsAnyCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 211 · function

```
bool FMetalCommandEncoder::IsAnyCommandEncoderActive(void) const
```

AST с фрагментами · строки 211–220

```
213 Фрагмент с неоднозначным синтаксисом — return IsRenderCommandEncoderActive() || IsComputeCommandEncoderActive() ||
215 Ветка препроцессора — #if METAL_RHI_RAYTRACING
216   Операция — IsAccelerationStructureCommandEncoderActive() || #endif IsBlitCommandEncoderActive() || IsParallelRenderCommandEncoderActive()
```

<a id="sym-1168081"></a>

## FMetalCommandEncoder::IsParallelEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 222 · function

```
bool FMetalCommandEncoder::IsParallelEncoding()
```

AST · строки 222–225

```
224 Возвращает bIsParallelEncoding
```

<a id="sym-1168082"></a>

## FMetalCommandEncoder::IsAccelerationStructureCommandEncoderActive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 229 · prototype

```
bool FMetalCommandEncoder::IsAccelerationStructureCommandEncoderActive(void) const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168002)

Комментарий исходника

```
@returns True if and only if there is an active acceleration structure command encoder, otherwise false.
```

<a id="sym-1168083"></a>

## FMetalCommandEncoder::IsRenderPassDescriptorValid

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 233 · prototype

```
bool FMetalCommandEncoder::IsRenderPassDescriptorValid(void) const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168003)

Комментарий исходника

```
@returns True if and only if there is valid render pass descriptor set on the encoder, otherwise false.
```

<a id="sym-1168084"></a>

## FMetalCommandEncoder::GetRenderPassDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 236 · prototype

```
const MTL::RenderPassDescriptor * FMetalCommandEncoder::GetRenderPassDescriptor(void) const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168004)

Комментарий исходника

```
@returns The current render pass descriptor.
```

<a id="sym-1168085"></a>

## FMetalCommandEncoder::GetRenderCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 239 · prototype

```
MTL::RenderCommandEncoder * FMetalCommandEncoder::GetRenderCommandEncoder(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168005)

Комментарий исходника

```
@returns The active render command encoder or nullptr if there isn't one.
```

<a id="sym-1168086"></a>

## FMetalCommandEncoder::GetComputeCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 242 · prototype

```
MTL::ComputeCommandEncoder * FMetalCommandEncoder::GetComputeCommandEncoder(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168006)

Комментарий исходника

```
@returns The active compute command encoder or nullptr if there isn't one.
```

<a id="sym-1168087"></a>

## FMetalCommandEncoder::GetBlitCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 245 · prototype

```
MTL::BlitCommandEncoder * FMetalCommandEncoder::GetBlitCommandEncoder(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168007)

Комментарий исходника

```
@returns The active blit command encoder or nullptr if there isn't one.
```

<a id="sym-1168088"></a>

## FMetalCommandEncoder::GetAccelerationStructureCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 249 · prototype

```
MTL::AccelerationStructureCommandEncoder * FMetalCommandEncoder::GetAccelerationStructureCommandEncoder(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168008)

Комментарий исходника

```
@returns The active acceleration structure command encoder or nullptr if there isn't one.
```

<a id="sym-1168089"></a>

## FMetalCommandEncoder::GetEncoderFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 253 · prototype

```
TRefCountPtr<FMetalFence> const & FMetalCommandEncoder::GetEncoderFence(void) const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168009)

Комментарий исходника

```
@returns The MTLFence for the current encoder or nullptr if there isn't one.
```

<a id="sym-1168090"></a>

## FMetalCommandEncoder::NumEncodedPasses

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 256 · function

```
uint32 FMetalCommandEncoder::NumEncodedPasses(void) const
```

AST · строки 256–256

```
256 Возвращает EncoderNum
```

<a id="sym-1168091"></a>

## FMetalCommandEncoder::BeginParallelRenderCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 263 · prototype

```
MTLParallelRenderCommandEncoderPtr FMetalCommandEncoder::BeginParallelRenderCommandEncoding(FMetalCounterSampler * Sampler)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168012)

Комментарий исходника

```
Begins encoding for parallel rendering commands into the current command buffer. No other encoder may be active
```

<a id="sym-1168092"></a>

## FMetalCommandEncoder::BeginRenderCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 268 · prototype

```
void FMetalCommandEncoder::BeginRenderCommandEncoding(FMetalCounterSampler * Sampler)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168010)

Комментарий исходника

```
Begins encoding rendering commands into the current command buffer. No other encoder may be active
```

<a id="sym-1168093"></a>

## FMetalCommandEncoder::BeginRenderCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 273 · prototype

```
void FMetalCommandEncoder::BeginRenderCommandEncoding(MTL::RenderPassDescriptor * RenderPassDesc,MTLParallelRenderCommandEncoderPtr ParallelEncoder)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168011)

Комментарий исходника

```
Begins encoding rendering commands into the parallel render encoder (no command buffer required)
```

<a id="sym-1168094"></a>

## FMetalCommandEncoder::BeginComputeCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 276 · prototype

```
void FMetalCommandEncoder::BeginComputeCommandEncoding(MTL::DispatchType Type=MTL::DispatchTypeSerial,FMetalCounterSampler * Sampler=nullptr)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168013)

Комментарий исходника

```
Begins encoding compute commands into the current command buffer. No other encoder may be active.
```

<a id="sym-1168095"></a>

## FMetalCommandEncoder::BeginAccelerationStructureCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 280 · prototype

```
void FMetalCommandEncoder::BeginAccelerationStructureCommandEncoding(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168015)

Комментарий исходника

```
Begins encoding acceleration structure commands into the current command buffer. No other encoder may be active.
```

<a id="sym-1168096"></a>

## FMetalCommandEncoder::BeginBlitCommandEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 284 · prototype

```
void FMetalCommandEncoder::BeginBlitCommandEncoding(FMetalCounterSampler * Sampler)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168014)

Комментарий исходника

```
Begins encoding blit commands into the current command buffer. No other encoder may be active.
```

<a id="sym-1168097"></a>

## FMetalCommandEncoder::EndEncoding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 287 · prototype

```
TRefCountPtr<FMetalFence> FMetalCommandEncoder::EndEncoding()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168016)

Комментарий исходника

```
Declare that all command generation from this encoder is complete, and detach from the MTLCommandBuffer if there is an encoder active or does nothing if there isn't.
```

<a id="sym-1168098"></a>

## FMetalCommandEncoder::UpdateFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 290 · prototype

```
void FMetalCommandEncoder::UpdateFence(FMetalFence * Fence)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168017)

Комментарий исходника

```
Update the event to capture all GPU work so far enqueued by this encoder.
```

<a id="sym-1168099"></a>

## FMetalCommandEncoder::WaitForFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 293 · prototype

```
void FMetalCommandEncoder::WaitForFence(FMetalFence * Fence)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168018)

Комментарий исходника

```
Prevent further GPU work until the event is reached.
```

<a id="sym-1168100"></a>

## FMetalCommandEncoder::SignalEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 296 · prototype

```
void FMetalCommandEncoder::SignalEvent(MTLEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168019)

Комментарий исходника

```
Update the event to capture all GPU work so far enqueued by this encoder.
```

<a id="sym-1168101"></a>

## FMetalCommandEncoder::WaitForEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 299 · prototype

```
void FMetalCommandEncoder::WaitForEvent(MTLEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168020)

Комментарий исходника

```
Prevent further GPU work until the event is reached.
```

<a id="sym-1168102"></a>

## FMetalCommandEncoder::SignalSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 302 · prototype

```
void FMetalCommandEncoder::SignalSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168021)

Комментарий исходника

```
Update the event to capture all GPU work so far enqueued by this encoder.
```

<a id="sym-1168103"></a>

## FMetalCommandEncoder::WaitForSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 305 · prototype

```
void FMetalCommandEncoder::WaitForSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168022)

Комментарий исходника

```
Prevent further GPU work until the event is reached.
```

<a id="sym-1168104"></a>

## FMetalCommandEncoder::InsertDebugSignpost

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 313 · prototype

```
void FMetalCommandEncoder::InsertDebugSignpost(NS::String * String)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168023)

Комментарий исходника

```
Inserts a debug string into the command buffer.  This does not change any API behavior, but can be useful when debugging.
@param string The name of the signpost.
```

<a id="sym-1168105"></a>

## FMetalCommandEncoder::PushDebugGroup

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 319 · prototype

```
void FMetalCommandEncoder::PushDebugGroup(NS::String * String)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168024)

Комментарий исходника

```
Push a new named string onto a stack of string labels.
@param string The name of the debug group.
```

<a id="sym-1168106"></a>

## FMetalCommandEncoder::PopDebugGroup

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 322 · prototype

```
void FMetalCommandEncoder::PopDebugGroup(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168025)

Комментарий исходника

```
Pop the latest named string off of the stack.
```

<a id="sym-1168107"></a>

## FMetalCommandEncoder::SetRenderPassDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 330 · prototype

```
void FMetalCommandEncoder::SetRenderPassDescriptor(MTL::RenderPassDescriptor * RenderPass)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168026)

Комментарий исходника

```
Set the render pass descriptor - no encoder may be active when this function is called.
@param RenderPass The render pass descriptor to set. May be nullptr.
```

<a id="sym-1168108"></a>

## FMetalCommandEncoder::SetRenderPassStoreActions

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 338 · prototype

```
void FMetalCommandEncoder::SetRenderPassStoreActions(MTL::StoreAction const * const ColorStore,MTL::StoreAction const DepthStore,MTL::StoreAction const StencilStore)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168027)

Комментарий исходника

```
Set the render pass store actions, call after SetRenderPassDescriptor but before EndEncoding.
@param ColorStore The store actions for color targets.
@param DepthStore The store actions for the depth buffer - use MTL::StoreActionUnknown if no depth-buffer bound.
@param StencilStore The store actions for the stencil buffer - use MTL::StoreActionUnknown if no stencil-buffer bound.
```

<a id="sym-1168109"></a>

## FMetalCommandEncoder::SetRenderPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 344 · prototype

```
void FMetalCommandEncoder::SetRenderPipelineState(FMetalShaderPipeline * const PipelineState)
```

Комментарий исходника

```
Sets the current render pipeline state object.
@param PipelineState The pipeline state to set. Must not be null.
```

<a id="sym-1168110"></a>

## FMetalCommandEncoder::SetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 351 · prototype

```
void FMetalCommandEncoder::SetViewport(MTL::Viewport const Viewport[],uint32 NumActive)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168029)

Комментарий исходника

```
Set the viewport, which is used to transform vertexes from normalized device coordinates to window coordinates.  Fragments that lie outside of the viewport are clipped, and optionally clamped for fragments outside of znear/zfar.
@param Viewport The array of viewport dimensions to use.
@param NumActive The number of active viewport dimensions to use.
```

<a id="sym-1168111"></a>

## FMetalCommandEncoder::SetFrontFacingWinding

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 357 · prototype

```
void FMetalCommandEncoder::SetFrontFacingWinding(MTL::Winding const FrontFacingWinding)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168030)

Комментарий исходника

```
The winding order of front-facing primitives.
@param FrontFacingWinding The front face winding.
```

<a id="sym-1168112"></a>

## FMetalCommandEncoder::SetCullMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 363 · prototype

```
void FMetalCommandEncoder::SetCullMode(MTL::CullMode const CullMode)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168031)

Комментарий исходника

```
Controls if primitives are culled when front facing, back facing, or not culled at all.
@param CullMode The cull mode.
```

<a id="sym-1168113"></a>

## FMetalCommandEncoder::SetDepthBias

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 371 · prototype

```
void FMetalCommandEncoder::SetDepthBias(float const DepthBias,float const SlopeScale,float const Clamp)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168032)

Комментарий исходника

```
Depth Bias.
@param DepthBias The depth-bias value.
@param SlopeScale The slope-scale to apply.
@param Clamp The value to clamp to.
```

<a id="sym-1168114"></a>

## FMetalCommandEncoder::SetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 378 · prototype

```
void FMetalCommandEncoder::SetScissorRect(MTL::ScissorRect const Rect[],uint32 NumActive)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168033)

Комментарий исходника

```
Specifies a rectangle for a fragment scissor test.  All fragments outside of this rectangle are discarded.
@param Rect The array of scissor rect dimensions.
@param NumActive The number of active scissor rect dimensions.
```

<a id="sym-1168115"></a>

## FMetalCommandEncoder::SetTriangleFillMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 384 · prototype

```
void FMetalCommandEncoder::SetTriangleFillMode(MTL::TriangleFillMode const FillMode)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168034)

Комментарий исходника

```
Set how to rasterize triangle and triangle strip primitives.
@param FillMode The fill mode.
```

<a id="sym-1168116"></a>

## FMetalCommandEncoder::SetDepthClipMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 390 · prototype

```
void FMetalCommandEncoder::SetDepthClipMode(MTL::DepthClipMode DepthClipMode)
```

Комментарий исходника

```
Set wether to clip or clamp triangles based on depth.
@param FillMode The fill mode.
```

<a id="sym-1168117"></a>

## FMetalCommandEncoder::SetBlendColor

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 399 · prototype

```
void FMetalCommandEncoder::SetBlendColor(float const Red,float const Green,float const Blue,float const Alpha)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168036)

Комментарий исходника

```
Set the constant blend color used across all blending on all render targets
@param Red The value for the red channel in 0-1.
@param Green The value for the green channel in 0-1.
@param Blue The value for the blue channel in 0-1.
@param Alpha The value for the alpha channel in 0-1.
```

<a id="sym-1168118"></a>

## FMetalCommandEncoder::SetDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 405 · prototype

```
void FMetalCommandEncoder::SetDepthStencilState(MTL::DepthStencilState * DepthStencilState)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168037)

Комментарий исходника

```
Set the DepthStencil state object.
@param DepthStencilState The depth-stencil state, must not be null.
```

<a id="sym-1168119"></a>

## FMetalCommandEncoder::SetStencilReferenceValue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 411 · prototype

```
void FMetalCommandEncoder::SetStencilReferenceValue(uint32 const ReferenceValue)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168038)

Комментарий исходника

```
Set the stencil reference value for both the back and front stencil buffers.
@param ReferenceValue The stencil ref value to use.
```

<a id="sym-1168120"></a>

## FMetalCommandEncoder::SetVisibilityResultMode

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 418 · prototype

```
void FMetalCommandEncoder::SetVisibilityResultMode(MTL::VisibilityResultMode const Mode,NS::UInteger const Offset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168039)

Комментарий исходника

```
Monitor if samples pass the depth and stencil tests.
@param Mode Controls if the counter is disabled or moniters passing samples.
@param Offset The offset relative to the occlusion query buffer provided when the command encoder was created.  offset must be a multiple of 8.
```

<a id="sym-1168121"></a>

## FMetalCommandEncoder::SetShaderAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 428 · prototype

```
void FMetalCommandEncoder::SetShaderAccelerationStructure(MTL::FunctionType const FunctionType,MTLAccelerationStructurePtr AccelerationStructure,NS::UInteger const Index)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168040)

Комментарий исходника

```
Set a global acceleration structure for the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param AccelerationStructure The acceleration structure to bind or nullptr to clear.
@param Index The index to modify.
```

<a id="sym-1168122"></a>

## FMetalCommandEncoder::SetShaderBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 442 · prototype

```
void FMetalCommandEncoder::SetShaderBuffer(MTL::FunctionType const FunctionType,FMetalBufferPtr Buffer,NS::UInteger const Offset,NS::UInteger const Length,NS::UInteger const Index,MTL::ResourceUsage const Usage,EPixelFormat const Format=PF_Unknown,NS::UInteger const ElementRowPitch=0,TArray<TTuple<MTL::Resource *,MTL::ResourceUsage>> ReferencedResources={})
```

Комментарий исходника

```
Set a global buffer for the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param Buffer The buffer to bind or nullptr to clear.
@param Offset The offset in the buffer or 0 when Buffer is nullptr.
@param Length The data length - caller is responsible for accounting for non-zero Offset.
@param Index The index to modify.
@param Usage The resource usage mask.
@param Format The Pixel format to reinterpret the resource as.
@param ReferencedResources Resources indirectly used by the bound buffer.
```

<a id="sym-1168123"></a>

## FMetalCommandEncoder::SetShaderData

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 452 · prototype

```
void FMetalCommandEncoder::SetShaderData(MTL::FunctionType const FunctionType,FMetalBufferData * Data,NS::UInteger const Offset,NS::UInteger const Index,EPixelFormat const Format=PF_Unknown,NS::UInteger const ElementRowPitch=0)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168042)

Комментарий исходника

```
Set an FMetalBufferData to the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param Data The data to bind or nullptr to clear.
@param Offset The offset in the buffer or 0 when Buffer is nullptr.
@param Index The index to modify.
@param Format The pixel format to reinterpret the resource as.
```

<a id="sym-1168124"></a>

## FMetalCommandEncoder::SetShaderBytes

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 461 · prototype

```
void FMetalCommandEncoder::SetShaderBytes(MTL::FunctionType const FunctionType,uint8 const * Bytes,NS::UInteger const Length,NS::UInteger const Index)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168043)

Комментарий исходника

```
Set bytes to the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param Bytes The data to bind or nullptr to clear.
@param Length The length of the buffer or 0 when Bytes is nullptr.
@param Index The index to modify.
```

<a id="sym-1168125"></a>

## FMetalCommandEncoder::SetShaderTexture

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 470 · prototype

```
void FMetalCommandEncoder::SetShaderTexture(MTL::FunctionType const FunctionType,MTL::Texture * Texture,NS::UInteger const Index,MTL::ResourceUsage const Usage)
```

Комментарий исходника

```
Set a global texture for the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param Texture The texture to bind or nullptr to clear.
@param Index The index to modify.
@param Usage The resource usage mask.
```

<a id="sym-1168126"></a>

## FMetalCommandEncoder::SetShaderSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 478 · prototype

```
void FMetalCommandEncoder::SetShaderSamplerState(MTL::FunctionType const FunctionType,MTL::SamplerState * Sampler,NS::UInteger const Index)
```

Комментарий исходника

```
Set a global sampler for the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param Sampler The sampler state to bind or nullptr to clear.
@param Index The index to modify.
```

<a id="sym-1168127"></a>

## FMetalCommandEncoder::SetShaderSideTable

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 485 · prototype

```
void FMetalCommandEncoder::SetShaderSideTable(MTL::FunctionType const FunctionType,NS::UInteger const Index)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168047)

Комментарий исходника

```
Set the shader side-table data for FunctionType at Index.
@param FunctionType The shader function to modify.
@param Index The index to bind data to.
```

<a id="sym-1168128"></a>

## FMetalCommandEncoder::UseIndirectArgumentResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 492 · prototype

```
void FMetalCommandEncoder::UseIndirectArgumentResource(MTL::Texture * Texture,MTL::ResourceUsage const Usage)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168048)

Комментарий исходника

```
Inform the driver that an indirect argument resource will be used and what the usage mode will be.
@param Texture The texture that will be used as an indirect argument.
@param Usage The usage mode for the texture.
```

<a id="sym-1168129"></a>

## FMetalCommandEncoder::UseIndirectArgumentResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 499 · prototype

```
void FMetalCommandEncoder::UseIndirectArgumentResource(FMetalBufferPtr Buffer,MTL::ResourceUsage const Usage)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168049)

Комментарий исходника

```
Inform the driver that an indirect argument resource will be used and what the usage mode will be.
@param Buffer The buffer that will be used as an indirect argument.
@param Usage The usage mode for the texture.
```

<a id="sym-1168130"></a>

## FMetalCommandEncoder::TransitionResources

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 505 · prototype

```
void FMetalCommandEncoder::TransitionResources(MTL::Resource * Resource)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168050)

Комментарий исходника

```
Transition resource so that we can barrier fragment->vertex stages.
@param Resource The resource we are going to make readable having been written.
```

<a id="sym-1168131"></a>

## FMetalCommandEncoder::SetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 513 · prototype

```
void FMetalCommandEncoder::SetComputePipelineState(FMetalShaderPipelinePtr State)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168051)

Комментарий исходника

```
Set the compute pipeline state that will be used.
@param State The state to set - must not be nullptr.
```

<a id="sym-1168132"></a>

## FMetalCommandEncoder::SetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 515 · prototype

```
void FMetalCommandEncoder::SetComputePipelineState(MTL::ComputePipelineState * State)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168052)

<a id="sym-1168133"></a>

## FMetalCommandEncoder::GetRingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 522 · prototype

```
FMetalSubBufferRing & FMetalCommandEncoder::GetRingBuffer(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168053)

Комментарий исходника

```
Get the internal ring-buffer used for temporary allocations.
@returns The temporary allocation buffer for this command-encoder.
```

<a id="sym-1168134"></a>

## FMetalCommandEncoder::SetShaderBufferOffset

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 535 · prototype

```
void FMetalCommandEncoder::SetShaderBufferOffset(MTL::FunctionType const FunctionType,NS::UInteger const Offset,NS::UInteger const Length,NS::UInteger const Index)
```

Комментарий исходника

```
Set the offset for the buffer bound on the specified shader frequency at the given bind point index.
@param FunctionType The shader function to modify.
@param Offset The offset in the buffer or 0 when Buffer is nullptr.
@param Length The data length - caller is responsible for accounting for non-zero Offset.
@param Index The index to modify.
```

<a id="sym-1168135"></a>

## FMetalCommandEncoder::SetShaderBufferInternal

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 537 · prototype

```
void FMetalCommandEncoder::SetShaderBufferInternal(MTL::FunctionType Function,uint32 Index)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168059)

<a id="sym-1168136"></a>

## FMetalCommandEncoder::FenceResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 539 · prototype

```
void FMetalCommandEncoder::FenceResource(MTL::Texture * Resource,const MTL::FunctionType Function,bool bIsRenderTarget=false)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168054)

<a id="sym-1168137"></a>

## FMetalCommandEncoder::FenceResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 540 · prototype

```
void FMetalCommandEncoder::FenceResource(MTL::Buffer * Resource,const MTL::FunctionType Function)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168055)

<a id="sym-1168138"></a>

## FMetalCommandEncoder::UseResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 543 · prototype

```
void FMetalCommandEncoder::UseResource(MTL::Resource * Resource,MTL::ResourceUsage const Usage)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168057)

<a id="sym-1168139"></a>

## FMetalCommandEncoder::UseResources

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 544 · prototype

```
void FMetalCommandEncoder::UseResources(TArray<MTL::Resource * > const & Resources,MTL::ResourceUsage const Usage,MTL::RenderStages RenderStages=0)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168058)

<a id="sym-1168140"></a>

## FMetalCommandEncoder::UseHeaps

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 545 · prototype

```
void FMetalCommandEncoder::UseHeaps(TArray<MTL::Heap * > const & Heaps,const MTL::FunctionType Function)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168056)

<a id="sym-1168141"></a>

## FMetalCommandEncoder::FMetalBufferBindings::SetBufferMetaData

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 583 · function

```
void FMetalCommandEncoder::FMetalBufferBindings::SetBufferMetaData(NS::UInteger Index,NS::UInteger Length,NS::UInteger Format,NS::UInteger ElementRowPitch)
```

AST · строки 583–588

```
585 Записывает в Lengths[Index].Length значение Length
586 Записывает в Lengths[Index].Format значение Format
587 Записывает в Lengths[Index].ElementRowPitch значение ElementRowPitch
```

<a id="sym-1168142"></a>

## FMetalCommandEncoder::FMetalBufferBindings::SetTextureSwizzle

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.h, строка 589 · function

```
void FMetalCommandEncoder::FMetalBufferBindings::SetTextureSwizzle(NS::UInteger Index,uint8 (& Swizzle)[4])
```

AST · строки 589–594

```
591 Вызывает FMemory::Memcpy(&Lengths[ML_MaxBuffers + Index].Swizzle, Swizzle, sizeof(Swizzle))
592 Записывает в Lengths[ML_MaxBuffers + Index].Format значение 0
593 Записывает в Lengths[ML_MaxBuffers + Index].ElementRowPitch значение 0
```

<a id="sym-1168143"></a>

## StringFromCommandEncoderError

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 22 · function

```
const TCHAR * StringFromCommandEncoderError(MTL::CommandEncoderErrorState ErrorState)
```

AST · строки 22–33

```
24 Выбор ветви — switch (ErrorState)
26   Ветка MTL::CommandEncoderErrorStateUnknown
26     Возвращает TEXT("Unknown")
27   Ветка MTL::CommandEncoderErrorStateAffected
27     Возвращает TEXT("Affected")
28   Ветка MTL::CommandEncoderErrorStateCompleted
28     Возвращает TEXT("Completed")
29   Ветка MTL::CommandEncoderErrorStateFaulted
29     Возвращает TEXT("Faulted")
30   Ветка MTL::CommandEncoderErrorStatePending
30     Возвращает TEXT("Pending")
32 Возвращает TEXT("Unknown")
```

<a id="sym-1168144"></a>

## ReportMetalCommandBufferFailure

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 36 · function

```
void ReportMetalCommandBufferFailure(MTL::CommandBuffer * CompletedBuffer,TCHAR const * ErrorType,bool bDoCheck=true)
```

AST с фрагментами · строки 36–93

```
38 Записывает в GIsGPUCrashed значение true
40 Объявляет — NS::String* Label = CompletedBuffer->label();
41 Объявляет — int32 Code = CompletedBuffer->error()->code();
42 Объявляет — NS::String* Domain = CompletedBuffer->error()->domain();
43 Объявляет — NS::String* ErrorDesc = CompletedBuffer->error()->localizedDescription();
44 Объявляет — NS::String* FailureDesc = CompletedBuffer->error()->localizedFailureReason();
45 Объявляет — NS::String* RecoveryDesc = CompletedBuffer->error()->localizedRecoverySuggestion();
47 Объявляет — FString LabelString = Label ? FString(Label->cString(NS::UTF8StringEncoding)) : FString("Unknown");
48 Объявляет — FString DomainString = Domain ? FString(Domain->cString(NS::UTF8StringEncoding)) : FString("Unknown");
49 Объявляет — FString ErrorString = ErrorDesc ? FString(ErrorDesc->cString(NS::UTF8StringEncoding)) : FString("Unknown");
50 Объявляет — FString FailureString = FailureDesc ? FString(FailureDesc->cString(NS::UTF8StringEncoding)) : FString("Unknown");
51 Объявляет — FString RecoveryString = RecoveryDesc ? FString(RecoveryDesc->cString(NS::UTF8StringEncoding)) : FString("Unknown");
53 Объявляет — NS::String* Desc = CompletedBuffer->debugDescription();
54 Вызывает UE_LOGF(LogMetal, Warning, "Metal Command Buffer Failure: %ls, %ls", ErrorType, *FString(Desc->cString(NS::UTF8StringEncoding)))
56 Ветка препроцессора — #if PLATFORM_IOS
57   Если (bDoCheck && !GIsSuspended)
57     Операция — 
61 Если (&MTLCommandBufferEncoderInfoErrorKey != nullptr)
63   Объявляет — NS::Dictionary* ErrorDict = CompletedBuffer->error()->userInfo();
64   Объявляет — NS::Array* EncoderInfoArray = (NS::Array*)ErrorDict->object(MTL::CommandBufferEncoderInfoErrorKey);
65   Если (EncoderInfoArray)
67     Вызывает UE_LOGF(LogMetal, Warning, "GPU Encoder Crash Info:")
68     Цикл — for(uint32 Idx = 0; Idx < EncoderInfoArray->count(); ++Idx)
70       Объявляет — MTL::CommandBufferEncoderInfo* EncoderInfo = (MTL::CommandBufferEncoderInfo*)EncoderInfoArray->object(Idx);
71       Вызывает UE_LOGF(LogMetal, Warning, "MTLCommandBufferEncoder - Label: %ls, State: %ls", *NSStringToFString(EncoderInfo->label()), StringFromCommandEncoderError(EncoderInfo->errorState()))
72       Объявляет — NS::Array* SignPosts = EncoderInfo->debugSignposts();
73       Если (SignPosts->count() > 0)
75         Вызывает UE_LOGF(LogMetal, Warning, "    Signposts:")
76         Цикл — for (uint32_t SignPostIdx = 0; SignPostIdx < SignPosts->count(); ++SignPostIdx)
78           Объявляет — NS::String* Signpost = (NS::String*)SignPosts->object(SignPostIdx);
79           Вызывает UE_LOGF(LogMetal, Warning, "    - %ls", *NSStringToFString(Signpost))
86 Ветка препроцессора — #if PLATFORM_IOS
87   Вызывает UE_LOGF(LogMetal, Warning, "Command Buffer %ls Failed with %ls Error! Error Domain: %ls Code: %d Description %ls %ls %ls", *LabelString, ErrorType, *DomainString, Code, *ErrorString, *FailureString, *RecoveryString)
88   Вызывает FIOSPlatformMisc::GPUAssert()
89   Ветка препроцессора — #else
90     Вызывает UE_LOGF(LogMetal, Fatal, "Command Buffer %ls Failed with %ls Error! Error Domain: %ls Code: %d Description %ls %ls %ls", *LabelString, ErrorType, *DomainString, Code, *ErrorString, *FailureString, *RecoveryString)
```

<a id="sym-1168145"></a>

## MetalCommandBufferFailureInternal

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 95 · function

```
void MetalCommandBufferFailureInternal(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 95–98

```
97 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("Internal"))
```

<a id="sym-1168146"></a>

## MetalCommandBufferFailureTimeout

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 100 · function

```
void MetalCommandBufferFailureTimeout(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 100–103

```
102 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("Timeout"), PLATFORM_IOS)
```

<a id="sym-1168147"></a>

## MetalCommandBufferFailurePageFault

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 105 · function

```
void MetalCommandBufferFailurePageFault(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 105–108

```
107 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("PageFault"))
```

<a id="sym-1168148"></a>

## MetalCommandBufferFailureAccessRevoked

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 110 · function

```
void MetalCommandBufferFailureAccessRevoked(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 110–113

```
112 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("AccessRevoked"))
```

<a id="sym-1168149"></a>

## MetalCommandBufferFailureNotPermitted

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 115 · function

```
void MetalCommandBufferFailureNotPermitted(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 115–119

```
118 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("NotPermitted"), !PLATFORM_IOS)
```

<a id="sym-1168150"></a>

## MetalCommandBufferFailureOutOfMemory

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 121 · function

```
void MetalCommandBufferFailureOutOfMemory(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 121–124

```
123 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("OutOfMemory"))
```

<a id="sym-1168151"></a>

## MetalCommandBufferFailureInvalidResource

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 126 · function

```
void MetalCommandBufferFailureInvalidResource(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 126–129

```
128 Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("InvalidResource"))
```

<a id="sym-1168152"></a>

## HandleMetalCommandBufferError

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 131 · function

```
void HandleMetalCommandBufferError(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 131–164

```
133 Объявляет — MTL::CommandBufferError Code = (MTL::CommandBufferError)CompletedBuffer->error()->code();
134 Выбор ветви — switch(Code)
136   Ветка MTL::CommandBufferErrorInternal
137     Вызывает MetalCommandBufferFailureInternal(CompletedBuffer)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка MTL::CommandBufferErrorTimeout
140     Вызывает MetalCommandBufferFailureTimeout(CompletedBuffer)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка MTL::CommandBufferErrorPageFault
143     Вызывает MetalCommandBufferFailurePageFault(CompletedBuffer)
144     Выходит из ближайшего цикла или switch — break;
145   Ветка MTL::CommandBufferErrorAccessRevoked
146     Вызывает MetalCommandBufferFailureAccessRevoked(CompletedBuffer)
147     Выходит из ближайшего цикла или switch — break;
148   Ветка MTL::CommandBufferErrorNotPermitted
149     Вызывает MetalCommandBufferFailureNotPermitted(CompletedBuffer)
150     Выходит из ближайшего цикла или switch — break;
151   Ветка MTL::CommandBufferErrorOutOfMemory
152     Вызывает MetalCommandBufferFailureOutOfMemory(CompletedBuffer)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка MTL::CommandBufferErrorInvalidResource
155     Вызывает MetalCommandBufferFailureInvalidResource(CompletedBuffer)
156     Выходит из ближайшего цикла или switch — break;
157   Ветка MTL::CommandBufferErrorNone
159     Выходит из ближайшего цикла или switch — break;
160   Ветка default
161     Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("Unknown"))
162     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168153"></a>

## FMetalCommandQueue::HandleMetalCommandBufferFailure

Source/Runtime/Apple/MetalRHI/Private/MetalCommandList.cpp, строка 166 · function

```
void FMetalCommandQueue::HandleMetalCommandBufferFailure(MTL::CommandBuffer * CompletedBuffer)
```

AST · строки 166–176

```
168 Если (CompletedBuffer->error()->domain()->isEqualToString(NS::String::string("MTLCommandBufferErrorDomain", NS::UTF8StringEncoding)))
170   Вызывает HandleMetalCommandBufferError(CompletedBuffer)
172 Иначе
174   Вызывает ReportMetalCommandBufferFailure(CompletedBuffer, TEXT("Unknown"))
```

<a id="sym-1168154"></a>

## FMetalTiming::FMetalTiming

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 28 · function

```
FMetalTiming::FMetalTiming(FMetalCommandQueue & Queue)
```

AST · строки 28–32

```
29 Инициализирует — : Queue(Queue) , EventStream(Queue.GetProfilerQueue())
31 Пустое тело функции.
```

<a id="sym-1168155"></a>

## FMetalCommandQueue::FMetalCommandQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 34 · function

```
FMetalCommandQueue::FMetalCommandQueue(FMetalDevice & MetalDevice,uint32 const MaxNumCommandBuffers)
```

AST · строки 34–97

```
35 Инициализирует — : Device(MetalDevice) , RuntimeDebuggingLevel(EMetalDebugLevelOff)
38 Объявляет — int32 MetalShaderVersion = 0;
39 Ветка препроцессора — #if PLATFORM_MAC
40   Объявляет — const TCHAR* const Settings = TEXT("/Script/MacTargetPlatform.MacTargetSettings");
41   Ветка препроцессора — #else
42     Объявляет — const TCHAR* const Settings = TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings");
44 Вызывает GConfig->GetInt(Settings, TEXT("MetalLanguageVersion"), MetalShaderVersion, GEngineIni)
46 Объявляет — MTL::LanguageVersion ShaderVersion = ValidateVersion(MetalShaderVersion);
47 Если (Device.IsShaderValidationEnabled() && ShaderVersion < MTL::LanguageVersion3_0)
49   Вызывает UE_LOGF(LogMetal, Warning, "Shader validation is enabled, but ShaderVersion is less than 3.0, change MetalLanguageVersion to 3.0+ for Line/Trace info")
52 Если (MaxNumCommandBuffers == 0)
54   Записывает в CommandQueue значение Device.GetDevice()->newCommandQueue()
56 Иначе
58   Записывает в CommandQueue значение Device.GetDevice()->newCommandQueue(MaxNumCommandBuffers)
60 Вызывает check(CommandQueue)
62 Ветка препроцессора — #if PLATFORM_IOS
63   Ветка препроцессора — #if !PLATFORM_TVOS
64     Если (Device.GetDevice()->supportsFeatureSet(MTL::FeatureSet_iOS_GPUFamily4_v1))
67       Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
68         Записывает в GMetalCommandBufferDebuggingEnabled значение UE::RHI::UseGPUCrashDebugging() || FParse::Param(FCommandLine::Get(), TEXT("metalgpudebug"))
69         Ветка препроцессора — #else
70           Записывает в GMetalCommandBufferDebuggingEnabled значение true
74   Ветка препроцессора — #else // Assume that Mac & other platforms all support these from the start. They can diverge later.
76     Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
77       Записывает в GMetalCommandBufferDebuggingEnabled значение UE::RHI::UseGPUCrashDebugging() || FParse::Param(FCommandLine::Get(),TEXT("metalgpudebug"))
78       Ветка препроцессора — #else
79         Записывает в GMetalCommandBufferDebuggingEnabled значение true
83 Записывает в PermittedOptions значение 0
84 Обновляет PermittedOptions операцией |= с MTL::ResourceCPUCacheModeDefaultCache
85 Обновляет PermittedOptions операцией |= с MTL::ResourceCPUCacheModeWriteCombined
87 Обновляет PermittedOptions операцией |= с MTL::ResourceStorageModeShared
88 Обновляет PermittedOptions операцией |= с MTL::ResourceStorageModePrivate
89 Ветка препроцессора — #if PLATFORM_MAC
90   Обновляет PermittedOptions операцией |= с MTL::ResourceStorageModeManaged
91   Ветка препроцессора — #else
92     Обновляет PermittedOptions операцией |= с MTL::ResourceStorageModeMemoryless
94 Обновляет PermittedOptions операцией |= с MTL::ResourceHazardTrackingModeTracked
96 Записывает в SignalEvent.MetalEvent значение Device.GetDevice()->newEvent()
```

<a id="sym-1168156"></a>

## FMetalCommandQueue::~FMetalCommandQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 99 · function

```
FMetalCommandQueue::~FMetalCommandQueue(void)
```

Передаёт управление SignalEvent.MetalEvent->release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает SignalEvent.MetalEvent->release()
```

<a id="sym-1168157"></a>

## FMetalCommandQueue::CreateCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 106 · function

```
FMetalCommandBuffer * FMetalCommandQueue::CreateCommandBuffer(void)
```

AST · строки 106–130

```
108 Операция — MTL_SCOPED_AUTORELEASE_POOL
110 Ветка препроцессора — #if PLATFORM_MAC
111   Объявляет — static bool bUnretainedRefs = FParse::Param(FCommandLine::Get(),TEXT("metalunretained")) || !FParse::Param(FCommandLine::Get(),TEXT("metalretainrefs"));
113   Ветка препроцессора — #else
114     Объявляет — static bool bUnretainedRefs = !FParse::Param(FCommandLine::Get(),TEXT("metalretainrefs"));
117 Объявляет — MTL::CommandBufferDescriptor* CmdBufferDesc = MTL::CommandBufferDescriptor::alloc()->init();
118 Вызывает check(CmdBufferDesc)
120 Вызывает CmdBufferDesc->setRetainedReferences(!bUnretainedRefs)
121 Вызывает CmdBufferDesc->setErrorOptions(GMetalCommandBufferDebuggingEnabled ? MTL::CommandBufferErrorOptionEncoderExecutionStatus : MTL::CommandBufferErrorOptionNone)
123 Объявляет — MTL::CommandBuffer* CmdBuffer = CommandQueue->commandBuffer(CmdBufferDesc);
124 Объявляет — FMetalCommandBuffer* CommandBuffer = new FMetalCommandBuffer(CmdBuffer, *this);
126 Вызывает CmdBufferDesc->release()
128 Вызывает INC_DWORD_STAT(STAT_MetalCommandBufferCreatedPerFrame)
129 Возвращает CommandBuffer
```

<a id="sym-1168158"></a>

## FMetalCommandQueue::CommitCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 132 · function

```
void FMetalCommandQueue::CommitCommandBuffer(FMetalCommandBuffer * CommandBuffer)
```

AST · строки 132–144

```
134 Вызывает check(CommandBuffer)
135 Вызывает INC_DWORD_STAT(STAT_MetalCommandBufferCommittedPerFrame)
137 Вызывает CommandBuffer->GetMTLCmdBuffer()->commit()
140 Если (RuntimeDebuggingLevel >= EMetalDebugLevelWaitForComplete)
142   Вызывает CommandBuffer->GetMTLCmdBuffer()->waitUntilCompleted()
```

<a id="sym-1168159"></a>

## FMetalCommandQueue::CreateFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 146 · function

```
FMetalFence * FMetalCommandQueue::CreateFence(NS::String * Label) const
```

AST · строки 146–171

```
148 Если (Device.SupportsFeature(EMetalFeaturesFences))
150   Объявляет — FMetalFence* InternalFence = FMetalFencePool::Get().AllocateFence();
152   Объявляет — MTL::Fence* InnerFence = InternalFence->Get();
153   Объявляет — NS::String* String = nullptr;
154   Если (GetEmitDrawEvents())
156     Объявляет — NS::String* FenceString = FStringToNSString(FString::Printf(TEXT("%p"), InnerFence));
157     Записывает в String значение FenceString->stringByAppendingString(Label)
160   Если (InnerFence && String)
162     Вызывает InnerFence->setLabel(String)
165   Возвращает InternalFence
167 Иначе
169   Возвращает nullptr
```

<a id="sym-1168160"></a>

## FMetalCommandQueue::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 175 · function

```
FMetalDevice & FMetalCommandQueue::GetDevice(void)
```

Границы Ctags · строки 175–178

```
177 Возвращает Device
```

<a id="sym-1168161"></a>

## FMetalCommandQueue::GetCompatibleResourceOptions

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 180 · function

```
MTL::ResourceOptions FMetalCommandQueue::GetCompatibleResourceOptions(MTL::ResourceOptions Options)
```

AST · строки 180–194

```
182 Объявляет — NS::UInteger NewOptions = (Options & PermittedOptions);
183 Ветка препроцессора — #if PLATFORM_IOS // Swizzle Managed to Shared for iOS - we can do this as they are equivalent, unlike Shared -> Managed on Mac.
184   Если ((Options & (1 /*MTL::StorageModeManaged*/ << MTL::ResourceStorageModeShift)))
186     Ветка препроцессора — #if WITH_IOS_SIMULATOR
187       Обновляет NewOptions операцией |= с MTL::ResourceStorageModePrivate
188       Ветка препроцессора — #else
189         Обновляет NewOptions операцией |= с MTL::ResourceStorageModeShared
193 Возвращает (MTL::ResourceOptions)NewOptions
```

<a id="sym-1168162"></a>

## FMetalCommandQueue::InsertDebugCaptureBoundary

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 198 · function

```
void FMetalCommandQueue::InsertDebugCaptureBoundary(void)
```

Передаёт управление CommandQueue->insertDebugCaptureBoundary без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает CommandQueue->insertDebugCaptureBoundary()
```

<a id="sym-1168163"></a>

## FMetalCommandQueue::GetProfilerQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.cpp, строка 203 · function

```
UE::RHI::GPUProfiler::FQueue FMetalCommandQueue::GetProfilerQueue() const
```

AST · строки 203–213

```
205 Объявляет — UE::RHI::GPUProfiler::FQueue Queue;
206 Записывает в Queue.GPU значение 0
207 Записывает в Queue.Index значение 0
210 Записывает в Queue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Graphics
212 Возвращает Queue
```

<a id="sym-1168164"></a>

## FMetalTiming::FMetalTiming

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 26 · prototype

```
FMetalTiming::FMetalTiming(FMetalCommandQueue & Queue)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168154)

<a id="sym-1168165"></a>

## FMetalCommandQueue::FMetalCommandQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 42 · prototype

```
FMetalCommandQueue::FMetalCommandQueue(FMetalDevice & Device,uint32 const MaxNumCommandBuffers=0)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168155)

Комментарий исходника

```
Constructor
@param Device The Metal device to create on.
@param MaxNumCommandBuffers The maximum number of incomplete command-buffers, defaults to 0 which implies the system default.
```

<a id="sym-1168166"></a>

## FMetalCommandQueue::~FMetalCommandQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 45 · prototype

```
FMetalCommandQueue::~FMetalCommandQueue(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168156)

Комментарий исходника

```
Destructor
```

<a id="sym-1168167"></a>

## FMetalCommandQueue::CreateCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 54 · prototype

```
FMetalCommandBuffer * FMetalCommandQueue::CreateCommandBuffer(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168157)

Комментарий исходника

```
Start encoding to CommandBuffer. It is an error to call this with any outstanding command encoders or current command buffer.
Instead call EndEncoding & CommitCommandBuffer before calling this.
@param CommandBuffer The new command buffer to begin encoding to.
```

<a id="sym-1168168"></a>

## FMetalCommandQueue::CommitCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 60 · prototype

```
void FMetalCommandQueue::CommitCommandBuffer(FMetalCommandBuffer * CommandBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168158)

Комментарий исходника

```
Commit the supplied command buffer immediately.
@param CommandBuffer The command buffer to commit, must not be null
```

<a id="sym-1168169"></a>

## FMetalCommandQueue::CreateFence

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 63 · prototype

```
FMetalFence * FMetalCommandQueue::CreateFence(NS::String * Label) const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168159)

Комментарий исходника

```
@returns Creates a new MTLFence or nullptr if this is unsupported
```

<a id="sym-1168170"></a>

## FMetalCommandQueue::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 68 · prototype

```
FMetalDevice & FMetalCommandQueue::GetDevice(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168160)

Комментарий исходника

```
@returns The command queue's native device.
```

<a id="sym-1168171"></a>

## FMetalCommandQueue::GetQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 71 · function

```
MTL::CommandQueue * FMetalCommandQueue::GetQueue(void)
```

AST · строки 71–71

```
71 Возвращает CommandQueue
```

<a id="sym-1168172"></a>

## FMetalCommandQueue::GetCompatibleResourceOptions

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 74 · prototype

```
MTL::ResourceOptions FMetalCommandQueue::GetCompatibleResourceOptions(MTL::ResourceOptions Options)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168161)

Комментарий исходника

```
Converts a Metal v1.1+ resource option to something valid on the current version.
```

<a id="sym-1168173"></a>

## FMetalCommandQueue::SupportsSeparateMSAAAndResolveTarget

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 81 · function

```
bool FMetalCommandQueue::SupportsSeparateMSAAAndResolveTarget()
```

AST · строки 81–81

```
81 Возвращает (PLATFORM_MAC != 0 || GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
```

<a id="sym-1168174"></a>

## FMetalCommandQueue::IsUMASystem

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 84 · function

```
bool FMetalCommandQueue::IsUMASystem()
```

Возвращает результат IsRHIDeviceApple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает IsRHIDeviceApple()
```

<a id="sym-1168175"></a>

## FMetalCommandQueue::InsertDebugCaptureBoundary

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 89 · prototype

```
void FMetalCommandQueue::InsertDebugCaptureBoundary(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168162)

Комментарий исходника

```
Inserts a boundary that marks the end of a frame for the debug capture tool.
```

<a id="sym-1168176"></a>

## FMetalCommandQueue::__anon1dd2c9d50108::Peek

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 93 · function

```
FMetalPayload * FMetalCommandQueue::__anon1dd2c9d50108::Peek()
```

AST · строки 93–101

```
95 Если (FMetalPayload** Result = TQueue::Peek())
97   Возвращает *Result
100 Возвращает nullptr
```

<a id="sym-1168177"></a>

## FMetalCommandQueue::FinalizePayload

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 109 · prototype

```
uint64 FMetalCommandQueue::FinalizePayload(bool bRequiresSignal,FPayloadArray & PayloadsToHandDown)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169241)

Комментарий исходника

```
Batches the current payload's command lists, returning the latest fence value signaled for this queue.
```

<a id="sym-1168178"></a>

## FMetalCommandQueue::GetSignalEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 111 · function

```
FMetalSignalEvent & FMetalCommandQueue::GetSignalEvent()
```

Границы Ctags · строки 111–114

```
113 Возвращает SignalEvent
```

<a id="sym-1168179"></a>

## FMetalCommandQueue::GetProfilerQueue

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 120 · prototype

```
UE::RHI::GPUProfiler::FQueue FMetalCommandQueue::GetProfilerQueue() const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168163)

<a id="sym-1168180"></a>

## FMetalCommandQueue::HandleMetalCommandBufferFailure

Source/Runtime/Apple/MetalRHI/Private/MetalCommandQueue.h, строка 127 · prototype

```
void FMetalCommandQueue::HandleMetalCommandBufferFailure(MTL::CommandBuffer * CompletedBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168153)

Комментарий исходника

```
Command buffer failure reporting function.
@param CompletedBuffer The buffer to check for failure.
```

<a id="sym-1168181"></a>

## FVector4VertexDeclaration::InitRHI

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 39 · function

```
void FVector4VertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 39–44

```
41 Объявляет — FVertexDeclarationElementList Elements;
42 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float4, 0, sizeof(FVector4f)))
43 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1168182"></a>

## FVector4VertexDeclaration::ReleaseRHI

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 45 · function

```
void FVector4VertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1168183"></a>

## TranslatePrimitiveType

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 52 · function

```
MTL::PrimitiveType TranslatePrimitiveType(uint32 PrimitiveType)
```

AST · строки 52–64

```
54 Выбор ветви — switch (PrimitiveType)
56   Ветка PT_TriangleList
56     Возвращает MTL::PrimitiveTypeTriangle
57   Ветка PT_TriangleStrip
57     Возвращает MTL::PrimitiveTypeTriangleStrip
58   Ветка PT_LineList
58     Возвращает MTL::PrimitiveTypeLine
59   Ветка PT_PointList
59     Возвращает MTL::PrimitiveTypePoint
60   Ветка default
61     Вызывает METAL_FATAL_ERROR(TEXT("Unsupported primitive type %d"), (int32)PrimitiveType)
62     Возвращает MTL::PrimitiveTypeTriangle
```

<a id="sym-1168184"></a>

## GetShaderStage

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 66 · function

```
EMetalShaderStages GetShaderStage(EShaderFrequency ShaderFrequency)
```

AST · строки 66–88

```
68 Объявляет — EMetalShaderStages Stage = EMetalShaderStages::Num;
69 Выбор ветви — switch (ShaderFrequency)
71   Ветка SF_Vertex
71     Записывает в Stage значение EMetalShaderStages::Vertex
71     Выходит из ближайшего цикла или switch — break;
72   Ветка SF_Pixel
72     Записывает в Stage значение EMetalShaderStages::Pixel
72     Выходит из ближайшего цикла или switch — break;
73   Ветка SF_Compute
73     Записывает в Stage значение EMetalShaderStages::Compute
73     Выходит из ближайшего цикла или switch — break;
74   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
75     Ветка SF_Geometry
75       Записывает в Stage значение EMetalShaderStages::Geometry
75       Выходит из ближайшего цикла или switch — break;
77   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
78     Ветка SF_Mesh
78       Записывает в Stage значение EMetalShaderStages::Mesh
78       Выходит из ближайшего цикла или switch — break;
79     Ветка SF_Amplification
79       Записывает в Stage значение EMetalShaderStages::Amplification
79       Выходит из ближайшего цикла или switch — break;
81   Ветка default
82     Вызывает checkf(0, TEXT("FRHIShader Type %d is invalid or unsupported!"), (int32)ShaderFrequency)
83     Вызывает NOT_SUPPORTED("RHIShaderStage")
84     Выходит из ближайшего цикла или switch — break;
87 Возвращает Stage
```

<a id="sym-1168185"></a>

## GetShaderStage

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 90 · function

```
EMetalShaderStages GetShaderStage(FRHIGraphicsShader * ShaderRHI)
```

AST · строки 90–94

```
92 Объявляет — EMetalShaderStages Stage = EMetalShaderStages::Num;
93 Возвращает GetShaderStage(ShaderRHI->GetFrequency())
```

<a id="sym-1168186"></a>

## FMetalRHICommandContext::RHISetStreamSource

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 96 · function

```
void FMetalRHICommandContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBufferRHI,uint32 Offset)
```

AST · строки 96–109

```
98 Операция — MTL_SCOPED_AUTORELEASE_POOL
98 Операция — ;
100 Объявляет — FMetalRHIBuffer* VertexBuffer = ResourceCast(VertexBufferRHI);
102 Объявляет — FMetalBufferPtr TheBuffer = nullptr;
103 Если (VertexBuffer)
105   Записывает в TheBuffer значение VertexBuffer->GetCurrentBuffer()
108 Вызывает StateCache.SetVertexStream(StreamIndex, VertexBuffer ? TheBuffer : nullptr, nullptr, Offset, VertexBuffer ? VertexBuffer->GetSize() : 0)
```

<a id="sym-1168187"></a>

## SetUniformBufferInternal

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 111 · function

```
void SetUniformBufferInternal(FMetalStateCache & StateCache,FMetalShaderData * ShaderData,EMetalShaderStages Stage,uint32 BufferIndex,FRHIUniformBuffer * UBRHI)
```

AST с фрагментами · строки 111–132

```
113 Вызывает StateCache.BindUniformBuffer(Stage, BufferIndex, UBRHI)
115 Объявляет — FMetalShaderBindings& Bindings = ShaderData->Bindings;
116 Если ((Bindings.ConstantBuffers) & (1 << BufferIndex))
118   Объявляет — FMetalUniformBuffer* UB = ResourceCast(UBRHI);
119   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
120     Если (IsMetalBindlessEnabled())
122       Вызывает StateCache.IRBindUniformBuffer(Stage, BufferIndex, UB)
124     Фрагмент с неоднозначным синтаксисом — else
127   Вызывает StateCache.SetShaderBuffer(Stage, UB->BackingBuffer, nullptr, 0, UB->GetSize(), BufferIndex, MTL::ResourceUsageRead)
```

<a id="sym-1168188"></a>

## GetShaderData

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 134 · function

```
FMetalShaderData * GetShaderData(FRHIShader * InShaderRHI,EMetalShaderStages Stage)
```

AST · строки 134–154

```
136 Выбор ветви — switch (Stage)
138   Ветка EMetalShaderStages::Vertex
138     Возвращает ResourceCast(static_cast<FRHIVertexShader*>(InShaderRHI))
139   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
140     Ветка EMetalShaderStages::Mesh
140       Возвращает ResourceCast(static_cast<FRHIMeshShader*>(InShaderRHI))
141     Ветка EMetalShaderStages::Amplification
141       Возвращает ResourceCast(static_cast<FRHIAmplificationShader*>(InShaderRHI))
143   Ветка EMetalShaderStages::Pixel
143     Возвращает ResourceCast(static_cast<FRHIPixelShader*>(InShaderRHI))
144   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
145     Ветка EMetalShaderStages::Geometry
145       Возвращает ResourceCast(static_cast<FRHIGeometryShader*>(InShaderRHI))
147   Ветка EMetalShaderStages::Compute
147     Возвращает ResourceCast(static_cast<FRHIComputeShader*>(InShaderRHI))
149   Ветка default
150     Вызывает checkf(0, TEXT("FRHIShader Type %d is invalid or unsupported!"), (int32)InShaderRHI->GetFrequency())
151     Вызывает NOT_SUPPORTED("RHIShaderStage")
153 Возвращает nullptr
```

<a id="sym-1168189"></a>

## BindUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 156 · function

```
void BindUniformBuffer(FMetalStateCache & StateCache,FRHIShader * Shader,EMetalShaderStages Stage,uint32 BufferIndex,FRHIUniformBuffer * InBuffer)
```

AST · строки 156–162

```
158 Если (FMetalShaderData* ShaderData = GetShaderData(Shader, Stage))
160   Вызывает SetUniformBufferInternal(StateCache, ShaderData, Stage, BufferIndex, InBuffer)
```

<a id="sym-1168190"></a>

## ApplyStaticUniformBuffersOnContext

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 164 · function

```
void ApplyStaticUniformBuffersOnContext(FMetalRHICommandContext & Context,FMetalStateCache & StateCache,FRHIShader * Shader,FMetalShaderData * ShaderData)
```

AST · строки 164–184

```
169 Если (Shader)
171   Операция — MTL_SCOPED_AUTORELEASE_POOL
173   Объявляет — const EMetalShaderStages Stage = GetMetalShaderFrequency(Shader->GetFrequency());
175   Вызывает UE::RHICore::ApplyStaticUniformBuffers( Shader, Context.GetStaticUniformBuffers(), [&StateCache, ShaderData, Stage](int32 BufferIndex, FRHIUniformBuffer* Buffer) { SetUniformBufferInternal(StateCache, ShaderData, Stage, BufferIndex, ResourceCast(Buffer)); } )
```

<a id="sym-1168191"></a>

## ApplyStaticUniformBuffersOnContext::__anon693e20de0102

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 179 · function

```
ApplyStaticUniformBuffersOnContext::__anon693e20de0102(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [&StateCache, ShaderData, Stage]
180 Вызывает SetUniformBufferInternal(StateCache, ShaderData, Stage, BufferIndex, ResourceCast(Buffer))
```

<a id="sym-1168192"></a>

## ApplyStaticUniformBuffersOnContext

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 187 · function

```
void ApplyStaticUniformBuffersOnContext(FMetalRHICommandContext & Context,FMetalStateCache & StateCache,TRefCountPtr<TRHIShader> & Shader)
```

AST · строки 187–195

```
191 Если (IsValidRef(Shader))
193   Вызывает ApplyStaticUniformBuffersOnContext(Context, StateCache, Shader, static_cast<FMetalShaderData*>(Shader.GetReference()))
```

<a id="sym-1168193"></a>

## FMetalRHICommandContext::RHISetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 197 · function

```
void FMetalRHICommandContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

AST · строки 197–212

```
199 Операция — MTL_SCOPED_AUTORELEASE_POOL
201 Вызывает check(!bWithinRenderPass)
203 Вызывает PushDescriptorUpdates()
205 Объявляет — FMetalComputeShader* ComputeShader = ResourceCast(ComputePipelineState->GetComputeShader());
209 Вызывает StateCache.SetComputeShader(ComputeShader)
211 Вызывает ApplyStaticUniformBuffersOnContext(*this, StateCache, ComputeShader, static_cast<FMetalShaderData*>(ComputeShader))
```

<a id="sym-1168194"></a>

## IRBindIndirectMeshDrawArguments

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 218 · function

```
void IRBindIndirectMeshDrawArguments(MTL::RenderCommandEncoder * Encoder,MTL::PrimitiveType PrimitiveType,FMetalBufferPtr TheBackingBuffer,const uint32 ArgumentOffset,FMetalStateCache & State)
```

AST · строки 218–232

```
220 Объявляет — IRRuntimeDrawInfo DrawInfos = { 0 };
221 Записывает в DrawInfos.primitiveTopology значение static_cast<uint8_t>(PrimitiveType)
223 Вызывает Encoder->useResource(TheBackingBuffer->GetMTLBuffer(), MTL::ResourceUsageRead)
225 Вызывает Encoder->setMeshBuffer(TheBackingBuffer->GetMTLBuffer(), TheBackingBuffer->GetOffset() + ArgumentOffset, kIRArgumentBufferDrawArgumentsBindPoint)
226 Вызывает Encoder->setMeshBytes(&DrawInfos, sizeof(IRRuntimeDrawInfo), kIRArgumentBufferUniformsBindPoint)
228 Вызывает Encoder->setObjectBuffer(TheBackingBuffer->GetMTLBuffer(), TheBackingBuffer->GetOffset() + ArgumentOffset, kIRArgumentBufferDrawArgumentsBindPoint)
229 Вызывает Encoder->setObjectBytes(&DrawInfos, sizeof(IRRuntimeDrawInfo), kIRArgumentBufferUniformsBindPoint)
231 Вызывает State.IRMapVertexBuffers(Encoder, true)
```

<a id="sym-1168195"></a>

## IRRuntimeCalculateDrawInfoForGSEmulation

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 236 · function

```
IRRuntimeDrawInfo IRRuntimeCalculateDrawInfoForGSEmulation(IRRuntimePrimitiveType primitiveType,uint32 vertexSizeInBytes,uint32 maxInputPrimitivesPerMeshThreadgroup,uint32 instanceCount)
```

AST · строки 236–265

```
238 Объявляет — const uint32_t PrimitiveVertexCount = IRRuntimePrimitiveTypeVertexCount(primitiveType);
239 Объявляет — const uint32_t Alignment = PrimitiveVertexCount;
241 Объявляет — const uint32_t TotalPayloadBytes = 16384;
242 Объявляет — const uint32_t PayloadBytesForMetadata = 32;
243 Объявляет — const uint32_t PayloadBytesForVertexData = TotalPayloadBytes - PayloadBytesForMetadata;
245 Объявляет — const uint32_t MaxVertexCountLimitedByPayloadMemory = (((PayloadBytesForVertexData / vertexSizeInBytes)) / Alignment) * Alignment;
247 Объявляет — const uint32_t MaxMeshThreadgroupsPerObjectThreadgroup = 1024;
248 Объявляет — const uint32_t MaxPrimCountLimitedByAmplificationRate = MaxMeshThreadgroupsPerObjectThreadgroup * maxInputPrimitivesPerMeshThreadgroup;
249 Объявляет — uint32_t MaxPrimsPerObjectThreadgroup = FMath::Min(MaxVertexCountLimitedByPayloadMemory / PrimitiveVertexCount, MaxPrimCountLimitedByAmplificationRate);
251 Объявляет — const uint32_t MaxThreadsPerThreadgroup = 256;
252 Записывает в MaxPrimsPerObjectThreadgroup значение FMath::Min(MaxPrimsPerObjectThreadgroup, MaxThreadsPerThreadgroup / PrimitiveVertexCount)
254 Объявляет — IRRuntimeDrawInfo Infos = {0};
255 Записывает в Infos.primitiveTopology значение (uint8)primitiveType
256 Записывает в Infos.threadsPerPatch значение PrimitiveVertexCount
257 Записывает в Infos.maxInputPrimitivesPerMeshThreadgroup значение maxInputPrimitivesPerMeshThreadgroup
258 Записывает в Infos.objectThreadgroupVertexStride значение (uint16)(MaxPrimsPerObjectThreadgroup * PrimitiveVertexCount)
259 Записывает в Infos.meshThreadgroupPrimitiveStride значение (uint16)maxInputPrimitivesPerMeshThreadgroup
260 Записывает в Infos.gsInstanceCount значение (uint16)instanceCount
261 Записывает в Infos.patchesPerObjectThreadgroup значение (uint16)MaxPrimsPerObjectThreadgroup
262 Записывает в Infos.inputControlPointsPerPatch значение (uint8)PrimitiveVertexCount
264 Возвращает Infos
```

<a id="sym-1168196"></a>

## FMetalRHICommandContext::RHIDispatchComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 268 · function

```
void FMetalRHICommandContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 268–308

```
270 Вызывает RHI_DISPATCH_CALL_INC()
272 Операция — MTL_SCOPED_AUTORELEASE_POOL
274 Записывает в ThreadGroupCountX значение FMath::Max(ThreadGroupCountX, 1u)
275 Записывает в ThreadGroupCountY значение FMath::Max(ThreadGroupCountY, 1u)
276 Записывает в ThreadGroupCountZ значение FMath::Max(ThreadGroupCountZ, 1u)
278 Вызывает BeginComputeEncoder()
279 Вызывает check(CurrentEncoder.GetCommandBuffer())
280 Вызывает check(CurrentEncoder.IsComputeCommandEncoderActive())
282 Вызывает PrepareToDispatch()
285 Если (!IsMetalBindlessEnabled())
287   Вызывает StateCache.CommitResourceTable(EMetalShaderStages::Compute, MTL::FunctionTypeKernel, CurrentEncoder)
289   Объявляет — FMetalComputeShader const* ComputeShader = StateCache.GetComputeShader();
290   Если (ComputeShader->SideTableBinding >= 0)
292     Вызывает CurrentEncoder.SetShaderSideTable(MTL::FunctionTypeKernel, ComputeShader->SideTableBinding)
293     Вызывает StateCache.SetShaderBuffer(EMetalShaderStages::Compute, nullptr, nullptr, 0, 0, ComputeShader->SideTableBinding, MTL::ResourceUsage(0))
297 Вызывает StateCache.SetComputePipelineState(CurrentEncoder)
299 Объявляет — TRefCountPtr<FMetalComputeShader> ComputeShader = StateCache.GetComputeShader();
300 Вызывает check(ComputeShader)
302 Объявляет — MTL::Size ThreadgroupCounts = MTL::Size(ComputeShader->NumThreadsX, ComputeShader->NumThreadsY, ComputeShader->NumThreadsZ);
303 Вызывает check(ComputeShader->NumThreadsX > 0 && ComputeShader->NumThreadsY > 0 && ComputeShader->NumThreadsZ > 0)
304 Объявляет — MTL::Size Threadgroups = MTL::Size(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ);
305 Вызывает CurrentEncoder.GetComputeCommandEncoder()->dispatchThreadgroups(Threadgroups, ThreadgroupCounts)
307 Вызывает EndComputeEncoder()
```

<a id="sym-1168197"></a>

## FMetalRHICommandContext::RHIDispatchIndirectComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 310 · function

```
void FMetalRHICommandContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 310–360

```
312 Вызывает RHI_DISPATCH_CALL_INC()
314 Операция — MTL_SCOPED_AUTORELEASE_POOL
316 Если (Device.SupportsFeature(EMetalFeaturesIndirectBuffer))
318   Объявляет — FMetalRHIBuffer* VertexBuffer = ResourceCast(ArgumentBufferRHI);
320   Вызывает check(VertexBuffer)
322   Вызывает BeginComputeEncoder()
324   Вызывает check(CurrentEncoder.GetCommandBuffer())
325   Вызывает check(CurrentEncoder.IsComputeCommandEncoderActive())
327   Вызывает PrepareToDispatch()
330   Если (!IsMetalBindlessEnabled())
332     Вызывает StateCache.CommitResourceTable(EMetalShaderStages::Compute, MTL::FunctionTypeKernel, CurrentEncoder)
334     Объявляет — FMetalComputeShader const* ComputeShader = StateCache.GetComputeShader();
335     Если (ComputeShader->SideTableBinding >= 0)
337       Вызывает CurrentEncoder.SetShaderSideTable(MTL::FunctionTypeKernel, ComputeShader->SideTableBinding)
338       Вызывает StateCache.SetShaderBuffer(EMetalShaderStages::Compute, nullptr, nullptr, 0, 0, ComputeShader->SideTableBinding, MTL::ResourceUsage(0))
342   Вызывает StateCache.SetComputePipelineState(CurrentEncoder)
344   Объявляет — TRefCountPtr<FMetalComputeShader> ComputeShader = StateCache.GetComputeShader();
345   Вызывает check(ComputeShader)
347   Объявляет — MTL::Size ThreadgroupCounts = MTL::Size(ComputeShader->NumThreadsX, ComputeShader->NumThreadsY, ComputeShader->NumThreadsZ);
348   Вызывает check(ComputeShader->NumThreadsX > 0 && ComputeShader->NumThreadsY > 0 && ComputeShader->NumThreadsZ > 0)
350   Вызывает CurrentEncoder.GetComputeCommandEncoder()->dispatchThreadgroups(VertexBuffer->GetCurrentBuffer()->GetMTLBuffer(), VertexBuffer->GetCurrentBuffer()->GetOffset() + ArgumentOffset, ThreadgroupCounts)
353   Вызывает EndComputeEncoder()
356 Иначе
358   Вызывает NOT_SUPPORTED("RHIDispatchIndirectComputeShader")
```

<a id="sym-1168198"></a>

## FMetalRHICommandContext::RHISetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 362 · function

```
void FMetalRHICommandContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 362–375

```
364 Операция — MTL_SCOPED_AUTORELEASE_POOL
366 Объявляет — MTL::Viewport Viewport;
367 Записывает в Viewport.originX значение MinX
368 Записывает в Viewport.originY значение MinY
369 Записывает в Viewport.width значение MaxX - MinX
370 Записывает в Viewport.height значение MaxY - MinY
371 Записывает в Viewport.znear значение MinZ
372 Записывает в Viewport.zfar значение MaxZ
374 Вызывает StateCache.SetViewport(Viewport)
```

<a id="sym-1168199"></a>

## FMetalRHICommandContext::RHISetStereoViewport

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 377 · function

```
void FMetalRHICommandContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 377–405

```
379 Если (Device.SupportsFeature(EMetalFeaturesMultipleViewports))
381   Операция — MTL_SCOPED_AUTORELEASE_POOL
383   Объявляет — MTL::Viewport Viewport[2];
385   Записывает в Viewport[0].originX значение LeftMinX
386   Записывает в Viewport[0].originY значение LeftMinY
387   Записывает в Viewport[0].width значение LeftMaxX - LeftMinX
388   Записывает в Viewport[0].height значение LeftMaxY - LeftMinY
389   Записывает в Viewport[0].znear значение MinZ
390   Записывает в Viewport[0].zfar значение MaxZ
392   Записывает в Viewport[1].originX значение RightMinX
393   Записывает в Viewport[1].originY значение RightMinY
394   Записывает в Viewport[1].width значение RightMaxX - RightMinX
395   Записывает в Viewport[1].height значение RightMaxY - RightMinY
396   Записывает в Viewport[1].znear значение MinZ
397   Записывает в Viewport[1].zfar значение MaxZ
399   Вызывает StateCache.SetViewports(Viewport, 2)
401 Иначе
403   Вызывает NOT_SUPPORTED("RHISetStereoViewport")
```

<a id="sym-1168200"></a>

## FMetalRHICommandContext::RHISetMultipleViewports

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 407 · function

```
void FMetalRHICommandContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

Передаёт управление NOT_SUPPORTED с аргументами "RHISetMultipleViewports". Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает NOT_SUPPORTED("RHISetMultipleViewports")
```

<a id="sym-1168201"></a>

## FMetalRHICommandContext::RHISetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 412 · function

```
void FMetalRHICommandContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 412–434

```
414 Операция — MTL_SCOPED_AUTORELEASE_POOL
416 Объявляет — MTL::ScissorRect Scissor;
417 Записывает в Scissor.x значение MinX
418 Записывает в Scissor.y значение MinY
419 Записывает в Scissor.width значение MaxX - MinX
420 Записывает в Scissor.height значение MaxY - MinY
423 Если (bEnable == false || Scissor.width == 0 || Scissor.height == 0)
425   Объявляет — MTL::Viewport const& Viewport = StateCache.GetViewport(0);
426   Объявляет — CGSize FBSize = StateCache.GetFrameBufferSize();
428   Записывает в Scissor.x значение Viewport.originX
429   Записывает в Scissor.y значение Viewport.originY
430   Записывает в Scissor.width значение (Viewport.originX + Viewport.width <= FBSize.width) ? Viewport.width : FBSize.width - Viewport.originX
431   Записывает в Scissor.height значение (Viewport.originY + Viewport.height <= FBSize.height) ? Viewport.height : FBSize.height - Viewport.originY
433 Вызывает StateCache.SetScissorRect(bEnable, Scissor)
```

<a id="sym-1168202"></a>

## FMetalRHICommandContext::RHISetGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 436 · function

```
void FMetalRHICommandContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 436–462

```
438 Операция — MTL_SCOPED_AUTORELEASE_POOL
440 Объявляет — FMetalGraphicsPipelineState* PipelineState = ResourceCast(GraphicsState);
441 Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelResetOnBind && StateCache.GetGraphicsPSO() != PipelineState)
443   Вызывает CurrentEncoder.ResetLive()
445 Вызывает StateCache.SetGraphicsPipelineState(PipelineState)
447 Вызывает RHISetStencilRef(StencilRef)
448 Вызывает RHISetBlendFactor(FLinearColor(1.0f, 1.0f, 1.0f))
450 Если (bApplyAdditionalState)
452   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
453     Вызывает ApplyStaticUniformBuffersOnContext(*this, StateCache, PipelineState->MeshShader)
454     Вызывает ApplyStaticUniformBuffersOnContext(*this, StateCache, PipelineState->AmplificationShader)
456   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
457     Вызывает ApplyStaticUniformBuffersOnContext(*this, StateCache, PipelineState->GeometryShader)
459   Вызывает ApplyStaticUniformBuffersOnContext(*this, StateCache, PipelineState->VertexShader)
460   Вызывает ApplyStaticUniformBuffersOnContext(*this, StateCache, PipelineState->PixelShader)
```

<a id="sym-1168203"></a>

## FMetalRHICommandContext::RHISetStaticUniformBuffers

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 464 · function

```
void FMetalRHICommandContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 464–490

```
466 Вызывает FMemory::Memzero(StaticUniformBuffers.GetData(), StaticUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
468 Если (const FRHIShaderBindingLayout* Layout = InUniformBuffers.GetShaderBindingLayout())
470   Вызывает check(InUniformBuffers.GetUniformBufferCount() == Layout->GetNumUniformBufferEntries())
472   Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
474     Записывает в StaticUniformBuffers[Index] значение InUniformBuffers.GetUniformBuffer(Index)
475     Вызывает checkf(StaticUniformBuffers[Index], TEXT("Static uniform buffer at index %d is referenced in the shader binding layout but is not provided"), Index)
478   Записывает в ShaderBindingLayout значение Layout
480 Иначе
482   Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
484     Объявляет — FUniformBufferStaticSlot Slot = InUniformBuffers.GetSlot(Index);
485     Записывает в StaticUniformBuffers[Slot] значение InUniformBuffers.GetUniformBuffer(Index)
488   Записывает в ShaderBindingLayout значение nullptr
```

<a id="sym-1168204"></a>

## FMetalRHICommandContext::RHISetStaticUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 492 · function

```
void FMetalRHICommandContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot InSlot,FRHIUniformBuffer * InBuffer)
```

AST · строки 492–495

```
494 Записывает в StaticUniformBuffers[InSlot] значение InBuffer
```

<a id="sym-1168205"></a>

## FMetalShaderBinder::FMetalShaderBinder

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 507 · function

```
FMetalShaderBinder::FMetalShaderBinder(FMetalStateCache & InStateCache,EShaderFrequency ShaderFrequency)
```

AST · строки 507–516

```
508 Инициализирует — : StateCache(InStateCache) , Stage(GetMetalShaderFrequency(ShaderFrequency)) , ShaderParameters(StateCache.GetShaderParameters(Stage)) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , bBindlessResources(IsMetalBindlessEnabled()) , bBindlessSamplers(IsMetalBindlessEnabled())
515 Пустое тело функции.
```

<a id="sym-1168206"></a>

## FMetalShaderBinder::SetParameter

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 518 · function

```
void FMetalShaderBinder::SetParameter(uint32 BufferIndex,uint32 BaseIndex,uint32 NumBytes,const void * NewValue)
```

Передаёт управление ShaderParameters.Set с аргументами BufferIndex, BaseIndex, NumBytes, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает ShaderParameters.Set(BufferIndex, BaseIndex, NumBytes, NewValue)
```

<a id="sym-1168207"></a>

## FMetalShaderBinder::SetBindlessHandle

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 524 · function

```
void FMetalShaderBinder::SetBindlessHandle(const FRHIDescriptorHandle & Handle,uint32 Offset)
```

AST · строки 524–531

```
526 Если (Handle.IsValid())
528   Объявляет — const uint32 BindlessIndex = Handle.GetIndex();
529   Вызывает ShaderParameters.Set(0, Offset, 4, &BindlessIndex)
```

<a id="sym-1168208"></a>

## FMetalShaderBinder::SetUAV

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 534 · function

```
void FMetalShaderBinder::SetUAV(FRHIUnorderedAccessView * InUnorderedAccessView,uint32 Index,bool bClearResources=false)
```

AST с фрагментами · строки 534–547

```
536 Объявляет — FMetalUnorderedAccessView* UAV = ResourceCast(InUnorderedAccessView);
537 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
538   Если (bBindlessResources)
540     Вызывает StateCache.IRMakeUAVResident(Stage, UAV)
542   Фрагмент с неоднозначным синтаксисом — else
545 Вызывает StateCache.SetShaderUnorderedAccessView(Stage, Index, UAV)
```

<a id="sym-1168209"></a>

## FMetalShaderBinder::SetSRV

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 549 · function

```
void FMetalShaderBinder::SetSRV(FRHIShaderResourceView * InShaderResourceView,uint32 Index)
```

AST с фрагментами · строки 549–562

```
551 Объявляет — FMetalShaderResourceView* SRV = ResourceCast(InShaderResourceView);
552 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
553   Если (bBindlessResources)
555     Вызывает StateCache.IRMakeSRVResident(Stage, SRV)
557   Фрагмент с неоднозначным синтаксисом — else
560 Вызывает StateCache.SetShaderResourceView(Stage, Index, SRV)
```

<a id="sym-1168210"></a>

## FMetalShaderBinder::SetTexture

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 564 · function

```
void FMetalShaderBinder::SetTexture(FRHITexture * InTexture,uint32 Index)
```

AST с фрагментами · строки 564–592

```
566 Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(InTexture);
567 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
568   Если (bBindlessResources)
570     Вызывает StateCache.IRMakeTextureResident(Stage, Surface->Texture.get())
572   Фрагмент с неоднозначным синтаксисом — else
575 Если (Surface)
577   Если (Surface->Texture || !EnumHasAnyFlags(Surface->GetDesc().Flags, ETextureCreateFlags::Presentable))
579     Вызывает StateCache.SetShaderTexture(Stage, Surface->Texture.get(), Index, (MTL::ResourceUsage)(MTL::ResourceUsageRead | MTL::ResourceUsageSample))
581   Иначе
583     Объявляет — MTLTexturePtr Tex = Surface->GetCurrentTexture();
584     Вызывает StateCache.SetShaderTexture(Stage, Tex.get(), Index, (MTL::ResourceUsage)(MTL::ResourceUsageRead | MTL::ResourceUsageSample))
587 Иначе
589   Вызывает StateCache.SetShaderTexture(Stage, nullptr, Index, MTL::ResourceUsage(0))
```

<a id="sym-1168211"></a>

## FMetalShaderBinder::SetSampler

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 594 · function

```
void FMetalShaderBinder::SetSampler(FRHISamplerState * InSampler,uint32 Index)
```

AST с фрагментами · строки 594–606

```
596 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
597   Если (bBindlessSamplers)
600   Фрагмент с неоднозначным синтаксисом — else
603 Объявляет — FMetalSamplerState* Sampler = ResourceCast(InSampler);
604 Вызывает StateCache.SetShaderSamplerState(Stage, Sampler, Index)
```

<a id="sym-1168212"></a>

## FMetalShaderBinder::SetResourceCollection

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 609 · function

```
void FMetalShaderBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

AST · строки 609–613

```
611 Объявляет — FMetalResourceCollection* MetalResourceCollection = ResourceCast(ResourceCollection);
612 Вызывает SetSRV(MetalResourceCollection->GetShaderResourceView(), Index)
```

<a id="sym-1168213"></a>

## GetDescriptorHandleFromTexture

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 617 · function

```
FRHIDescriptorHandle GetDescriptorHandleFromTexture(FRHITexture * InTexture)
```

AST · строки 617–636

```
619 Если (FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(InTexture))
621   Объявляет — FRHIDescriptorHandle Handle = Surface->GetDefaultBindlessHandle();
622   Если (Handle.IsValid())
624     Возвращает Handle
627   Если (Surface->Viewport)
630     Вызывает Surface->GetDrawableTexture()
631     Возвращает Surface->GetDefaultBindlessHandle()
635 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1168214"></a>

## SetShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 638 · function

```
void SetShaderParameters(FMetalStateCache & StateCache,FRHIShader * Shader,EShaderFrequency ShaderFrequency,TArrayView<const uint8> InParametersData,TArrayView<const FRHIShaderParameter> InParameters,TArrayView<const FRHIShaderParameterResource> InResourceParameters,TArrayView<const FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 638–743

```
647 Операция — MTL_SCOPED_AUTORELEASE_POOL
649 Объявляет — FMetalShaderBinder Binder(StateCache, ShaderFrequency);
651 Перебор — for (const FRHIShaderParameter& Parameter : InParameters)
653   Вызывает Binder.SetParameter(Parameter.BufferIndex, Parameter.BaseIndex, Parameter.ByteSize, &InParametersData[Parameter.ByteOffset])
656 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
657   Перебор — for (const FRHIShaderParameterResource& Parameter : InBindlessParameters)
659     Если (FRHIResource* Resource = Parameter.Resource)
661       Если (Parameter.Type == FRHIShaderParameterResource::EType::UniformBuffer)
663         Вызывает UE::RHI::Private::SetAllUniformBufferResourcesForBindless(Binder, static_cast<FRHIUniformBuffer*>(Resource))
665       Иначе
667         Объявляет — FRHIDescriptorHandle Handle;
669         Выбор ветви — switch (Parameter.Type)
671           Ветка FRHIShaderParameterResource::EType::Texture
672             Записывает в Handle значение GetDescriptorHandleFromTexture(static_cast<FRHITexture*>(Resource))
673             Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Resource), Parameter.Index)
674             Выходит из ближайшего цикла или switch — break;
675           Ветка FRHIShaderParameterResource::EType::ResourceView
676             Записывает в Handle значение static_cast<FRHIShaderResourceView*>(Resource)->GetBindlessHandle()
677             Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Resource), Parameter.Index)
678             Выходит из ближайшего цикла или switch — break;
679           Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
680             Записывает в Handle значение static_cast<FRHIUnorderedAccessView*>(Resource)->GetBindlessHandle()
681             Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Resource), Parameter.Index, true)
682             Выходит из ближайшего цикла или switch — break;
683           Ветка FRHIShaderParameterResource::EType::Sampler
684             Записывает в Handle значение static_cast<FRHISamplerState*>(Resource)->GetBindlessHandle()
685             Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Resource), Parameter.Index)
686             Выходит из ближайшего цикла или switch — break;
687           Ветка FRHIShaderParameterResource::EType::ResourceCollection
688             Записывает в Handle значение static_cast<FRHIResourceCollection*>(Resource)->GetBindlessHandle()
689             Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Resource), Parameter.Index)
690             Выходит из ближайшего цикла или switch — break;
693         Вызывает checkf(Handle.IsValid(), TEXT("Metal resource did not provide a valid descriptor handle. Please validate that all D3D12 types can provide this or that the resource is still valid."))
694         Вызывает Binder.SetBindlessHandle(Handle, Parameter.Index)
700 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
702   Если (Parameter.Type == FRHIShaderParameterResource::EType::UnorderedAccessView)
704     Если (ShaderFrequency == SF_Pixel || ShaderFrequency == SF_Compute)
706       Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), Parameter.Index, true)
708     Иначе
710       Вызывает checkf(false, TEXT("TShaderRHI Can't have compute shader to be set. UAVs are not supported on vertex, tessellation and geometry shaders."))
715 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
717   Выбор ветви — switch (Parameter.Type)
719     Ветка FRHIShaderParameterResource::EType::Texture
720       Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Parameter.Resource), Parameter.Index)
721       Выходит из ближайшего цикла или switch — break;
722     Ветка FRHIShaderParameterResource::EType::ResourceView
723       Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Parameter.Resource), Parameter.Index)
724       Выходит из ближайшего цикла или switch — break;
725     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
726       Выходит из ближайшего цикла или switch — break;
727     Ветка FRHIShaderParameterResource::EType::Sampler
728       Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Parameter.Resource), Parameter.Index)
729       Выходит из ближайшего цикла или switch — break;
730     Ветка FRHIShaderParameterResource::EType::UniformBuffer
731       Вызывает BindUniformBuffer(Binder.StateCache, Shader, Binder.Stage, Parameter.Index, static_cast<FRHIUniformBuffer*>(Parameter.Resource))
732       Выходит из ближайшего цикла или switch — break;
733     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
734       Ветка FRHIShaderParameterResource::EType::ResourceCollection
735         Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Parameter.Resource), Parameter.Index)
736         Выходит из ближайшего цикла или switch — break;
738     Ветка default
739       Вызывает checkf(false, TEXT("Unhandled resource type?"))
740       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168215"></a>

## FMetalRHICommandContext::RHISetShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 745 · function

```
void FMetalRHICommandContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 745–764

```
747 Объявляет — const EShaderFrequency ShaderFrequency = Shader->GetFrequency();
748 Если (IsValidGraphicsFrequency(ShaderFrequency))
750   Вызывает SetShaderParameters( StateCache , Shader , ShaderFrequency , InParametersData , InParameters , InResourceParameters , InBindlessParameters )
760 Иначе
762   Вызывает checkf(0, TEXT("Unsupported FRHIGraphicsShader Type '%s'!"), GetShaderFrequencyString(ShaderFrequency, false))
```

<a id="sym-1168216"></a>

## FMetalRHICommandContext::RHISetShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 766 · function

```
void FMetalRHICommandContext::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

Передаёт управление SetShaderParameters с аргументами  StateCache , Shader , SF_Compute , InParametersData , InParameters , InResourceParameters , InBindlessParameters . Сам вызов записан как отдельная инструкция.

AST · строки 766–777

```
768 Вызывает SetShaderParameters( StateCache , Shader , SF_Compute , InParametersData , InParameters , InResourceParameters , InBindlessParameters )
```

<a id="sym-1168217"></a>

## FMetalRHICommandContext::RHISetStencilRef

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 779 · function

```
void FMetalRHICommandContext::RHISetStencilRef(uint32 StencilRef)
```

Передаёт управление StateCache.SetStencilRef с аргументами StencilRef. Сам вызов записан как отдельная инструкция.

AST · строки 779–782

```
781 Вызывает StateCache.SetStencilRef(StencilRef)
```

<a id="sym-1168218"></a>

## FMetalRHICommandContext::RHISetBlendFactor

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 784 · function

```
void FMetalRHICommandContext::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

Передаёт управление StateCache.SetBlendFactor с аргументами BlendFactor. Сам вызов записан как отдельная инструкция.

AST · строки 784–787

```
786 Вызывает StateCache.SetBlendFactor(BlendFactor)
```

<a id="sym-1168219"></a>

## FMetalRHICommandContext::SetRenderTargets

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 789 · function

```
void FMetalRHICommandContext::SetRenderTargets(uint32 NumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargets,const FRHIDepthRenderTargetView * NewDepthStencilTargetRHI)
```

AST · строки 789–806

```
792 Операция — MTL_SCOPED_AUTORELEASE_POOL
794 Объявляет — FRHIDepthRenderTargetView DepthView;
795 Если (NewDepthStencilTargetRHI)
797   Записывает в DepthView значение *NewDepthStencilTargetRHI
799 Иначе
801   Записывает в DepthView значение FRHIDepthRenderTargetView(nullptr, ERenderTargetLoadAction::EClear, ERenderTargetStoreAction::ENoAction)
804 Объявляет — FRHISetRenderTargetsInfo Info(NumSimultaneousRenderTargets, NewRenderTargets, DepthView);
805 Вызывает SetRenderTargetsAndClear(Info)
```

<a id="sym-1168220"></a>

## FMetalRHICommandContext::SetRenderTargetsAndClear

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 808 · function

```
void FMetalRHICommandContext::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

AST · строки 808–853

```
810 Операция — MTL_SCOPED_AUTORELEASE_POOL
812 Объявляет — FRHIRenderPassInfo PassInfo;
813 Объявляет — bool bHasTarget = (RenderTargetsInfo.DepthStencilRenderTarget.Texture != nullptr);
815 Цикл — for (uint32 i = 0; i < RenderTargetsInfo.NumColorRenderTargets; i++)
817   Если (RenderTargetsInfo.ColorRenderTarget[i].Texture)
819     Записывает в PassInfo.ColorRenderTargets[i].RenderTarget значение RenderTargetsInfo.ColorRenderTarget[i].Texture
820     Записывает в PassInfo.ColorRenderTargets[i].ArraySlice значение RenderTargetsInfo.ColorRenderTarget[i].ArraySliceIndex
821     Записывает в PassInfo.ColorRenderTargets[i].MipIndex значение RenderTargetsInfo.ColorRenderTarget[i].MipIndex
822     Записывает в PassInfo.ColorRenderTargets[i].Action значение MakeRenderTargetActions(RenderTargetsInfo.ColorRenderTarget[i].LoadAction, RenderTargetsInfo.ColorRenderTarget[i].StoreAction)
823     Записывает в bHasTarget значение (RenderTargetsInfo.ColorRenderTarget[i].Texture != nullptr)
827 Если (RenderTargetsInfo.DepthStencilRenderTarget.Texture)
829   Записывает в PassInfo.DepthStencilRenderTarget.DepthStencilTarget значение RenderTargetsInfo.DepthStencilRenderTarget.Texture
830   Записывает в PassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil значение RenderTargetsInfo.DepthStencilRenderTarget.GetDepthStencilAccess()
831   Записывает в PassInfo.DepthStencilRenderTarget.Action значение MakeDepthStencilTargetActions(MakeRenderTargetActions(RenderTargetsInfo.DepthStencilRenderTarget.DepthLoadAction, RenderTargetsInfo.DepthStencilRenderTarget.DepthStoreAction), MakeRenderTargetActions(RenderTargetsInfo.DepthStencilRenderTarget.StencilLoadAction, RenderTargetsInfo.DepthStencilRenderTarget.GetStencilStoreAction()))
834 Записывает в PassInfo.NumOcclusionQueries значение UINT16_MAX
835 Записывает в PassInfo.bOcclusionQueries значение true
837 Если (bHasTarget)
839   Вызывает StateCache.SetRenderPassInfo(PassInfo, QueryBuffer->GetCurrentQueryBuffer())
842   Если (RenderTargetsInfo.ColorRenderTarget[0].Texture)
844     Объявляет — const FRHIRenderTargetView& RenderTargetView = RenderTargetsInfo.ColorRenderTarget[0];
845     Объявляет — FMetalSurface* RenderTarget = GetMetalSurfaceFromRHITexture(RenderTargetView.Texture);
847     Объявляет — uint32 Width = FMath::Max((uint32)(RenderTarget->Texture->width() >> RenderTargetView.MipIndex), (uint32)1);
848     Объявляет — uint32 Height = FMath::Max((uint32)(RenderTarget->Texture->height() >> RenderTargetView.MipIndex), (uint32)1);
850     Вызывает RHISetViewport(0, 0, 0.0f, Width, Height, 1.0f)
```

<a id="sym-1168221"></a>

## FMetalRHICommandContext::CommitRenderResourceTables

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 855 · function

```
void FMetalRHICommandContext::CommitRenderResourceTables(void)
```

AST · строки 855–883

```
857 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalCommitRenderResourceTablesTime)
859 Вызывает StateCache.CommitRenderResources(&CurrentEncoder)
861 Если (!IsMetalBindlessEnabled())
863   Вызывает StateCache.CommitResourceTable(EMetalShaderStages::Vertex, MTL::FunctionTypeVertex, CurrentEncoder)
865   Объявляет — FMetalGraphicsPipelineState const* BoundShaderState = StateCache.GetGraphicsPSO();
867   Если (BoundShaderState->VertexShader->SideTableBinding >= 0)
869     Вызывает CurrentEncoder.SetShaderSideTable(MTL::FunctionTypeVertex, BoundShaderState->VertexShader->SideTableBinding)
870     Вызывает StateCache.SetShaderBuffer(EMetalShaderStages::Vertex, nullptr, nullptr, 0, 0, BoundShaderState->VertexShader->SideTableBinding, MTL::ResourceUsage(0))
873   Если (IsValidRef(BoundShaderState->PixelShader))
875     Вызывает StateCache.CommitResourceTable(EMetalShaderStages::Pixel, MTL::FunctionTypeFragment, CurrentEncoder)
876     Если (BoundShaderState->PixelShader->SideTableBinding >= 0)
878       Вызывает CurrentEncoder.SetShaderSideTable(MTL::FunctionTypeFragment, BoundShaderState->PixelShader->SideTableBinding)
879       Вызывает StateCache.SetShaderBuffer(EMetalShaderStages::Pixel, nullptr, nullptr, 0, 0, BoundShaderState->PixelShader->SideTableBinding, MTL::ResourceUsage(0))
```

<a id="sym-1168222"></a>

## FMetalRHICommandContext::PrepareToDraw

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 885 · function

```
bool FMetalRHICommandContext::PrepareToDraw(uint32 PrimitiveType)
```

AST · строки 885–930

```
887 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalPrepareDrawTime)
888 Объявляет — TRefCountPtr<FMetalGraphicsPipelineState> CurrentPSO = StateCache.GetGraphicsPSO();
889 Вызывает check(IsValidRef(CurrentPSO))
891 Объявляет — FMetalHashedVertexDescriptor const& VertexDesc = CurrentPSO->VertexDeclaration->Layout;
895 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
896   Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)
898     Объявляет — MTLVertexDescriptorPtr Layout = VertexDesc.VertexDesc;
900     Если (Layout && Layout->layouts())
902       Цикл — for (uint32 i = 0; i < MaxVertexElementCount; i++)
904         Объявляет — auto Attribute = Layout->attributes()->object(i);
905         Если (Attribute && Attribute->format() > MTL::VertexFormatInvalid)
907           Объявляет — auto BufferLayout = Layout->layouts()->object(Attribute->bufferIndex());
908           Объявляет — uint32 BufferLayoutStride = BufferLayout ? BufferLayout->stride() : 0;
910           Объявляет — uint32 BufferIndex = METAL_TO_UNREAL_BUFFER_INDEX(Attribute->bufferIndex());
912           Если (CurrentPSO->VertexShader->Bindings.InOutMask.IsFieldEnabled(BufferIndex))
914             Объявляет — uint64 MetalSize = StateCache.GetVertexBufferSize(BufferIndex);
917             Если (BufferLayoutStride > 0 && MetalSize < BufferLayoutStride)
919               Объявляет — FString Report = FString::Printf(TEXT("Vertex Layout Mismatch: Index: %lld, Len: %lld, Decl. Stride: %d"), Attribute->bufferIndex(), MetalSize, BufferLayoutStride);
920               Вызывает UE_LOGF(LogMetal, Warning, "%ls", *Report)
929 Возвращает true
```

<a id="sym-1168223"></a>

## FMetalRHICommandContext::PrepareToRender

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 932 · function

```
void FMetalRHICommandContext::PrepareToRender(uint32 PrimitiveType)
```

AST · строки 932–945

```
934 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalPrepareToRenderTime)
936 Вызывает check(CurrentEncoder.IsRenderCommandEncoderActive())
939 Вызывает StateCache.SetRenderState(CurrentEncoder)
942 Вызывает CommitRenderResourceTables()
944 Вызывает StateCache.SetRenderPipelineState(CurrentEncoder)
```

<a id="sym-1168224"></a>

## FMetalRHICommandContext::PrepareToDispatch

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 947 · function

```
void FMetalRHICommandContext::PrepareToDispatch()
```

AST · строки 947–970

```
949 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalPrepareToDispatchTime)
951 Вызывает check(CurrentEncoder.GetCommandBuffer())
952 Вызывает check(CurrentEncoder.IsComputeCommandEncoderActive())
955 Вызывает StateCache.CommitComputeResources(&CurrentEncoder)
957 Если (!IsMetalBindlessEnabled())
959   Вызывает StateCache.CommitResourceTable(EMetalShaderStages::Compute, MTL::FunctionTypeKernel, CurrentEncoder)
961   Объявляет — FMetalComputeShader const* ComputeShader = StateCache.GetComputeShader();
962   Если (ComputeShader->SideTableBinding >= 0)
964     Вызывает CurrentEncoder.SetShaderSideTable(MTL::FunctionTypeKernel, ComputeShader->SideTableBinding)
965     Вызывает StateCache.SetShaderBuffer(EMetalShaderStages::Compute, nullptr, nullptr, 0, 0, ComputeShader->SideTableBinding, MTL::ResourceUsage(0))
969 Вызывает StateCache.SetComputePipelineState(CurrentEncoder)
```

<a id="sym-1168225"></a>

## FMetalRHICommandContext::RHIDrawPrimitive

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 972 · function

```
void FMetalRHICommandContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST с фрагментами · строки 972–1053

```
974 Операция — MTL_SCOPED_AUTORELEASE_POOL
975 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalDrawCallTime)
977 Объявляет — EPrimitiveType PrimitiveType = StateCache.GetPrimitiveType();
980 Объявляет — uint32 NumVertices = GetVertexCountForPrimitiveCount(NumPrimitives, PrimitiveType);
982 Вызывает RHI_DRAW_CALL_STATS(PrimitiveType, NumVertices, NumPrimitives, NumInstances)
984 Записывает в NumInstances значение FMath::Max(NumInstances, 1u)
986 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
987   Если (IsValidRef(StateCache.GetGraphicsPSO()->GeometryShader))
989     Объявляет — FMetalVertexShader* VertexShader = (FMetalVertexShader*)StateCache.GetGraphicsPSO()->VertexShader.GetReference();
990     Объявляет — FMetalGeometryShader* GeometryShader = (FMetalGeometryShader*)StateCache.GetGraphicsPSO()->GeometryShader.GetReference();
991     Вызывает check(VertexShader)
992     Вызывает check(GeometryShader)
994     Вызывает PrepareToRender(PrimitiveType)
996     Объявляет — IRRuntimeDrawInfo DrawInfos = IRRuntimeCalculateDrawInfoForGSEmulation((IRRuntimePrimitiveType)TranslatePrimitiveType(PrimitiveType), VertexShader->Bindings.OutputSizeVS, GeometryShader->Bindings.MaxInputPrimitivesPerMeshThreadgroupGS, NumInstances);
1001     Объявляет — MTL::Size objectThreadgroupCountTemp = IRRuntimeCalculateObjectTgCountForTessellationAndGeometryEmulation(NumVertices, DrawInfos.objectThreadgroupVertexStride, (IRRuntimePrimitiveType)TranslatePrimitiveType(PrimitiveType), NumInstances);
1005     Объявляет — MTL::Size objectThreadgroupCount = MTL::Size::Make(objectThreadgroupCountTemp.width, objectThreadgroupCountTemp.height, objectThreadgroupCountTemp.depth);
1009     Объявляет — uint32 ObjectThreadgroupSize = 0;
1010     Объявляет — uint32 MeshThreadgroupSize = 0;
1012     Вызывает IRRuntimeCalculateThreadgroupSizeForGeometry((IRRuntimePrimitiveType)TranslatePrimitiveType(PrimitiveType), GeometryShader->Bindings.MaxInputPrimitivesPerMeshThreadgroupGS, DrawInfos.objectThreadgroupVertexStride, &ObjectThreadgroupSize, &MeshThreadgroupSize)
1018     Объявляет — IRRuntimeDrawParams DrawParams;
1019     Объявляет — IRRuntimeDrawArgument& DrawArgs = DrawParams.draw;
1020     Записывает в DrawArgs значение { 0 }
1021     Записывает в DrawArgs.instanceCount значение NumInstances
1022     Записывает в DrawArgs.startInstanceLocation значение 0
1023     Записывает в DrawArgs.vertexCountPerInstance значение NumVertices
1024     Записывает в DrawArgs.startVertexLocation значение BaseVertexIndex
1026     Вызывает CurrentEncoder.GetRenderCommandEncoder()->setMeshBytes(&DrawParams, sizeof(IRRuntimeDrawParams), kIRArgumentBufferDrawArgumentsBindPoint)
1027     Вызывает CurrentEncoder.GetRenderCommandEncoder()->setMeshBytes(&DrawInfos, sizeof(IRRuntimeDrawInfo), kIRArgumentBufferUniformsBindPoint)
1029     Вызывает CurrentEncoder.GetRenderCommandEncoder()->setObjectBytes(&DrawParams, sizeof(IRRuntimeDrawParams), kIRArgumentBufferDrawArgumentsBindPoint)
1030     Вызывает CurrentEncoder.GetRenderCommandEncoder()->setObjectBytes(&DrawInfos, sizeof(IRRuntimeDrawInfo), kIRArgumentBufferUniformsBindPoint)
1032     Вызывает StateCache.IRMapVertexBuffers(CurrentEncoder.GetRenderCommandEncoder(), true)
1034     Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawMeshThreadgroups(objectThreadgroupCount, MTL::Size::Make(ObjectThreadgroupSize, 1, 1), MTL::Size::Make(MeshThreadgroupSize, 1, 1))
1040 Вызывает PrepareToRender(PrimitiveType)
1042 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1043   Если (IsMetalBindlessEnabled())
1045     Вызывает StateCache.IRMapVertexBuffers(CurrentEncoder.GetRenderCommandEncoder())
1046     Вызывает IRRuntimeDrawPrimitives(CurrentEncoder.GetRenderCommandEncoder(), TranslatePrimitiveType(PrimitiveType), BaseVertexIndex, NumVertices, NumInstances, 0)
1048   Фрагмент с неоднозначным синтаксисом — else
1051 Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawPrimitives(TranslatePrimitiveType(PrimitiveType), BaseVertexIndex, NumVertices, NumInstances)
```

<a id="sym-1168226"></a>

## FMetalRHICommandContext::RHIDrawPrimitiveIndirect

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1055 · function

```
void FMetalRHICommandContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST с фрагментами · строки 1055–1095

```
1057 Операция — MTL_SCOPED_AUTORELEASE_POOL
1059 Если (Device.SupportsFeature(EMetalFeaturesIndirectBuffer))
1061   Вызывает check(CurrentEncoder.IsRenderCommandEncoderActive())
1063   Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalDrawCallTime)
1064   Объявляет — EPrimitiveType PrimitiveType = StateCache.GetPrimitiveType();
1066   Вызывает RHI_DRAW_CALL_INC()
1067   Объявляет — FMetalRHIBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
1069   Объявляет — FMetalBufferPtr TheBackingBuffer = ArgumentBuffer->GetCurrentBuffer();
1070   Вызывает check(TheBackingBuffer)
1072   Вызывает PrepareToRender(PrimitiveType)
1074   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1075     Если (IsMetalBindlessEnabled())
1077       Объявляет — uint32 NullBuffer = 0x0;
1078       Вызывает CurrentEncoder.GetRenderCommandEncoder()->setVertexBytes(&NullBuffer, sizeof(uint32), kIRArgumentBufferUniformsBindPoint)
1079       Вызывает CurrentEncoder.GetRenderCommandEncoder()->useResource(TheBackingBuffer->GetMTLBuffer(), MTL::ResourceUsageRead)
1081       Вызывает StateCache.IRMapVertexBuffers(CurrentEncoder.GetRenderCommandEncoder())
1082       Вызывает IRRuntimeDrawPrimitives(CurrentEncoder.GetRenderCommandEncoder(), TranslatePrimitiveType(PrimitiveType), TheBackingBuffer->GetMTLBuffer(), TheBackingBuffer->GetOffset() + ArgumentOffset)
1084     Фрагмент с неоднозначным синтаксисом — else
1087   Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawPrimitives(TranslatePrimitiveType(PrimitiveType), TheBackingBuffer->GetMTLBuffer(), TheBackingBuffer->GetOffset() + ArgumentOffset)
1091 Иначе
1093   Вызывает NOT_SUPPORTED("RHIDrawPrimitiveIndirect")
```

<a id="sym-1168227"></a>

## FMetalRHICommandContext::RHIDispatchMeshShader

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1098 · function

```
void FMetalRHICommandContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 1098–1109

```
1100 Операция — MTL_SCOPED_AUTORELEASE_POOL
1102 Вызывает RHI_DRAW_CALL_INC()
1104 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1105   Вызывает checkNoEntry()
1106   Ветка препроцессора — #else
1107     Вызывает NOT_SUPPORTED("RHIDispatchMeshShader")
```

<a id="sym-1168228"></a>

## FMetalRHICommandContext::RHIDispatchIndirectMeshShader

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1111 · function

```
void FMetalRHICommandContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 1111–1142

```
1113 Операция — MTL_SCOPED_AUTORELEASE_POOL
1115 Вызывает RHI_DRAW_CALL_INC()
1117 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1118   Объявляет — uint32 PrimitiveType = StateCache.GetPrimitiveType();
1119   Вызывает PrepareToRender(PrimitiveType)
1121   Объявляет — FMetalRHIBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
1123   Объявляет — FMetalBufferPtr TheBackingBuffer = ArgumentBuffer->GetCurrentBuffer();
1124   Вызывает check(TheBackingBuffer)
1126   Вызывает PrepareToRender(PrimitiveType)
1128   Если (IsMetalBindlessEnabled())
1130     Вызывает IRBindIndirectMeshDrawArguments(CurrentEncoder.GetRenderCommandEncoder(), TranslatePrimitiveType(PrimitiveType), TheBackingBuffer, ArgumentOffset, StateCache)
1134   Объявляет — const uint32 MSThreadGroupSize = FDataDrivenShaderPlatformInfo::GetMaxMeshShaderThreadGroupSize(GMaxRHIShaderPlatform);
1135   Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawMeshThreadgroups(TheBackingBuffer->GetMTLBuffer(), ArgumentOffset, MTL::Size::Make(MSThreadGroupSize, 1, 1), MTL::Size::Make(MSThreadGroupSize, 1, 1))
1139   Ветка препроцессора — #else
1140     Вызывает NOT_SUPPORTED("RHIDispatchIndirectMeshShader")
```

<a id="sym-1168229"></a>

## FMetalRHICommandContext::RHIDrawIndexedPrimitive

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1145 · function

```
void FMetalRHICommandContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBufferRHI,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST с фрагментами · строки 1145–1248

```
1148 Операция — MTL_SCOPED_AUTORELEASE_POOL
1150 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalDrawCallTime)
1151 Вызывает checkf(GRHISupportsBaseVertexIndex || BaseVertexIndex == 0, TEXT("BaseVertexIndex must be 0, see GRHISupportsBaseVertexIndex"))
1152 Вызывает checkf(GRHISupportsFirstInstance || FirstInstance == 0, TEXT("FirstInstance must be 0, see GRHISupportsFirstInstance"))
1153 Вызывает check(CurrentEncoder.IsRenderCommandEncoderActive())
1155 Объявляет — EPrimitiveType PrimitiveType = StateCache.GetPrimitiveType();
1157 Вызывает RHI_DRAW_CALL_STATS(PrimitiveType, NumVertices, NumPrimitives, NumInstances)
1159 Объявляет — FMetalRHIBuffer* IndexBuffer = ResourceCast(IndexBufferRHI);
1161 Если (!PrepareToDraw(PrimitiveType))
1163   Завершает вызов без значения
1167 Записывает в NumInstances значение FMath::Max(NumInstances,1u)
1169 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
1171   Объявляет — FMetalGraphicsPipelineState* PipelineState = StateCache.GetGraphicsPSO();
1172   Вызывает check(PipelineState != nullptr)
1173   Объявляет — FMetalVertexDeclaration* VertexDecl = PipelineState->VertexDeclaration;
1174   Вызывает check(VertexDecl != nullptr)
1177   Объявляет — uint32 ClampedNumInstances = NumInstances;
1178   Объявляет — const CrossCompiler::FShaderBindingInOutMask& InOutMask = PipelineState->VertexShader->Bindings.InOutMask;
1181   Цикл — for(int VertexElemIdx = 0;VertexElemIdx < VertexDecl->Elements.Num();++VertexElemIdx)
1183     Объявляет — FVertexElement const & VertexElem = VertexDecl->Elements[VertexElemIdx];
1184     Если (VertexElem.Stride > 0 && VertexElem.bUseInstanceIndex && InOutMask.IsFieldEnabled(VertexElem.AttributeIndex))
1186       Объявляет — uint32 AvailElementCount = 0;
1188       Объявляет — uint32 BufferSize = StateCache.GetVertexBufferSize(VertexElem.StreamIndex);
1189       Объявляет — uint32 ElementCount = (BufferSize / VertexElem.Stride);
1191       Если (ElementCount > FirstInstance)
1193         Записывает в AvailElementCount значение ElementCount - FirstInstance
1196       Записывает в ClampedNumInstances значение FMath::Clamp<uint32>(ClampedNumInstances, 0, AvailElementCount)
1198       Если (ClampedNumInstances < NumInstances)
1201         Вызывает UE_LOGF(LogMetal, Error, "Metal DrawIndexedPrimitive requested to draw %d Instances but vertex stream only has %d instance data available. ShaderName: %ls, Deficient Attribute Index: %u", NumInstances, ClampedNumInstances, PipelineState->PixelShader->GetShaderName(), VertexElem.AttributeIndex)
1209 Вызывает PrepareToRender(PrimitiveType)
1211 Объявляет — NS::UInteger NumIndices = GetVertexCountForPrimitiveCount(NumPrimitives, PrimitiveType);
1212 Объявляет — uint32 IndexStride = IndexBuffer->GetStride();
1214 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1215   Если (IsMetalBindlessEnabled())
1217     Объявляет — FMetalBufferPtr IndexBufferPtr = IndexBuffer->GetCurrentBuffer();
1218     Объявляет — uint32 BaseIndexLocation = IndexBufferPtr->GetOffset() + (StartIndex * IndexStride);
1219     Объявляет — MTL::IndexType IndexType = ((IndexStride == 2) ? MTL::IndexTypeUInt16 : MTL::IndexTypeUInt32);
1221     Вызывает StateCache.IRMapVertexBuffers(CurrentEncoder.GetRenderCommandEncoder())
1223     Вызывает CurrentEncoder.GetRenderCommandEncoder()->useResource(IndexBufferPtr->GetMTLBuffer(), MTL::ResourceUsageRead)
1225     Вызывает IRRuntimeDrawIndexedPrimitives(CurrentEncoder.GetRenderCommandEncoder(), TranslatePrimitiveType(PrimitiveType), NumIndices, IndexType, IndexBufferPtr->GetMTLBuffer(), BaseIndexLocation, NumInstances, BaseVertexIndex, FirstInstance)
1227   Фрагмент с неоднозначным синтаксисом — else
1230 Объявляет — FMetalBufferPtr IndexBufferPtr = IndexBuffer->GetCurrentBuffer();
1232 Если (GRHISupportsBaseVertexIndex && GRHISupportsFirstInstance)
1234   Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawIndexedPrimitives(TranslatePrimitiveType(PrimitiveType), NumIndices, ((IndexStride == 2) ? MTL::IndexTypeUInt16 : MTL::IndexTypeUInt32), IndexBufferPtr->GetMTLBuffer(), IndexBufferPtr->GetOffset() + (StartIndex * IndexStride), NumInstances, BaseVertexIndex, FirstInstance)
1239 Иначе
1241   Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawIndexedPrimitives(TranslatePrimitiveType(PrimitiveType), NumIndices, ((IndexStride == 2) ? MTL::IndexTypeUInt16 : MTL::IndexTypeUInt32), IndexBufferPtr->GetMTLBuffer(), IndexBufferPtr->GetOffset() + (StartIndex * IndexStride), NumInstances)
```

<a id="sym-1168230"></a>

## FMetalRHICommandContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1250 · function

```
void FMetalRHICommandContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBufferRHI,FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST с фрагментами · строки 1250–1310

```
1252 Операция — MTL_SCOPED_AUTORELEASE_POOL
1254 Если (Device.SupportsFeature(EMetalFeaturesIndirectBuffer))
1256   Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalDrawCallTime)
1257   Вызывает check(CurrentEncoder.IsRenderCommandEncoderActive())
1259   Объявляет — EPrimitiveType PrimitiveType = StateCache.GetPrimitiveType();
1261   Если (!PrepareToDraw(PrimitiveType))
1263     Завершает вызов без значения
1266   Вызывает RHI_DRAW_CALL_INC()
1267   Объявляет — FMetalRHIBuffer* IndexBuffer = ResourceCast(IndexBufferRHI);
1268   Объявляет — FMetalRHIBuffer* ArgumentsBuffer = ResourceCast(ArgumentBufferRHI);
1270   Объявляет — FMetalBufferPtr TheBackingIndexBuffer = IndexBuffer->GetCurrentBuffer();
1271   Объявляет — FMetalBufferPtr TheBackingBuffer = ArgumentsBuffer->GetCurrentBuffer();
1273   Вызывает check(TheBackingIndexBuffer)
1274   Вызывает check(TheBackingBuffer)
1276   Вызывает PrepareToRender(PrimitiveType)
1278   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1279     Если (IsMetalBindlessEnabled())
1283       Объявляет — uint32 NullBuffer = 0x0;
1284       Вызывает CurrentEncoder.GetRenderCommandEncoder()->setVertexBytes(&NullBuffer, sizeof(uint32), kIRArgumentBufferUniformsBindPoint)
1286       Вызывает StateCache.IRMapVertexBuffers(CurrentEncoder.GetRenderCommandEncoder())
1288       Вызывает CurrentEncoder.GetRenderCommandEncoder()->useResource(TheBackingBuffer->GetMTLBuffer(), MTL::ResourceUsageRead)
1289       Вызывает CurrentEncoder.GetRenderCommandEncoder()->useResource(TheBackingIndexBuffer->GetMTLBuffer(), MTL::ResourceUsageRead)
1291       Вызывает IRRuntimeDrawIndexedPrimitives(CurrentEncoder.GetRenderCommandEncoder(), TranslatePrimitiveType(PrimitiveType), IndexBuffer->GetIndexType(), TheBackingIndexBuffer->GetMTLBuffer(), TheBackingIndexBuffer->GetOffset(), TheBackingBuffer->GetMTLBuffer(), TheBackingBuffer->GetOffset() + ArgumentOffset)
1293     Фрагмент с неоднозначным синтаксисом — else
1296   Вызывает CurrentEncoder.GetRenderCommandEncoder()->drawIndexedPrimitives( TranslatePrimitiveType(PrimitiveType), IndexBuffer->GetIndexType(), TheBackingIndexBuffer->GetMTLBuffer(), TheBackingIndexBuffer->GetOffset(), TheBackingBuffer->GetMTLBuffer(), TheBackingBuffer->GetOffset() + ArgumentOffset )
1306 Иначе
1308   Вызывает NOT_SUPPORTED("RHIDrawIndexedPrimitiveIndirect")
```

<a id="sym-1168231"></a>

## FMetalRHICommandContext::RHIClearMRT

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1312 · function

```
void FMetalRHICommandContext::RHIClearMRT(bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

Передаёт управление NOT_SUPPORTED с аргументами "RHIClearMRT". Сам вызов записан как отдельная инструкция.

AST · строки 1312–1315

```
1314 Вызывает NOT_SUPPORTED("RHIClearMRT")
```

<a id="sym-1168232"></a>

## FMetalRHICommandContext::RHISetDepthBounds

Source/Runtime/Apple/MetalRHI/Private/MetalCommands.cpp, строка 1317 · function

```
void FMetalRHICommandContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

Передаёт управление METAL_IGNORED с аргументами FMetalRHICommandContextSetDepthBounds. Сам вызов записан как отдельная инструкция.

AST · строки 1317–1320

```
1319 Вызывает METAL_IGNORED(FMetalRHICommandContextSetDepthBounds)
```

<a id="sym-1168233"></a>

## FMetalCounterSample::ResolveStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 13 · function

```
void FMetalCounterSample::ResolveStageCounters(uint64_t & InStartTime,uint64_t & InEndTime)
```

AST · строки 13–74

```
15 Операция — MTL_SCOPED_AUTORELEASE_POOL
17 Если (!bResolved)
19   Объявляет — NS::Data* Data;
21   Если (SampleType == EMetalCounterSampleType::RenderStage)
23     Объявляет — NS::Range Range = NS::Range::Make(Offset, 2);
24     Записывает в Data значение SampleBuffer->resolveCounterRange(Range)
26   Иначе
28     Объявляет — NS::Range Range = NS::Range::Make(Offset, 2);
29     Записывает в Data значение SampleBuffer->resolveCounterRange(Range)
33   Вызывает check(Data)
34   Если (Data == nullptr)
36     Завершает вызов без значения
39   Объявляет — MTL::CounterResultTimestamp* Timestamps = (MTL::CounterResultTimestamp *)(Data->mutableBytes());
41   Если (SampleType == EMetalCounterSampleType::RenderStage)
43     Объявляет — uint64_t StartTimeVertex = Timestamps[0].timestamp;
44     Объявляет — uint64_t EndTimeFragment = Timestamps[1].timestamp;
46     Записывает в StartTime значение StartTimeVertex
47     Записывает в EndTime значение EndTimeFragment
49   Иначе
51     Записывает в StartTime значение Timestamps[0].timestamp
52     Записывает в EndTime значение Timestamps[1].timestamp
55   Если (StartTime == 0 || EndTime == 0)
57     Записывает в StartTime значение EndTime = FMath::Max(StartTime, EndTime)
59   Иначе
59     Если (StartTime > EndTime)
62       Записывает в StartTime значение EndTime
65   Объявляет — double OneOverNanosToCycles = 1.0 / 1000000000.0 / FPlatformTime::GetSecondsPerCycle64();
66   Записывает в StartTime значение FMath::TruncToInt64(StartTime * OneOverNanosToCycles)
67   Записывает в EndTime значение FMath::TruncToInt64(EndTime * OneOverNanosToCycles)
69   Записывает в bResolved значение true
72 Записывает в InStartTime значение StartTime
73 Записывает в InEndTime значение EndTime
```

<a id="sym-1168234"></a>

## FMetalCounterSample::ResolveBoundaryCounter

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 76 · function

```
void FMetalCounterSample::ResolveBoundaryCounter(uint64_t & Time)
```

AST · строки 76–98

```
78 Операция — MTL_SCOPED_AUTORELEASE_POOL
80 Если (!bResolved)
82   Объявляет — NS::Range Range = NS::Range::Make(Offset, 1);
85   Объявляет — NS::Data* Data = SampleBuffer->resolveCounterRange(Range);
86   Вызывает check(Data)
87   Если (Data == nullptr)
89     Завершает вызов без значения
92   Объявляет — MTL::CounterResultTimestamp* Timestamps = (MTL::CounterResultTimestamp *)(Data->mutableBytes());
93   Записывает в EndTime значение Timestamps->timestamp
95   Записывает в bResolved значение true
97 Записывает в Time значение EndTime
```

<a id="sym-1168235"></a>

## FMetalCounterSampler::FMetalCounterSampler

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 102 · function

```
FMetalCounterSampler::FMetalCounterSampler(FMetalDevice * InDevice,uint32_t SampleCount)
```

AST · строки 102–105

```
102 Инициализирует — : Device(InDevice)
104 Записывает в Size значение SampleCount
```

<a id="sym-1168236"></a>

## FMetalCounterSampler::~FMetalCounterSampler

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 107 · function

```
FMetalCounterSampler::~FMetalCounterSampler()
```

Передаёт управление SampleBuffer->release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает SampleBuffer->release()
```

<a id="sym-1168237"></a>

## FMetalCounterSampler::SwapOrAllocateBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 112 · function

```
MTL::CounterSampleBuffer * FMetalCounterSampler::SwapOrAllocateBuffer(uint32_t SampleSize,uint32_t & OutOffset)
```

AST · строки 112–172

```
114 Объявляет — FScopeLock Lock(&Mutex);
115 Записывает в OutOffset значение Offset
117 Обновляет Offset операцией += с SampleSize
118 Если (Offset > Size || !SampleBuffer)
121   Если (SampleBuffer)
123     Вызывает FMetalDynamicRHI::Get().DeferredDelete([this, InSampleBuffer=SampleBuffer](){ SampleBufferFreePool.Add(InSampleBuffer); })
128   Если (SampleBufferFreePool.Num() > 0)
130     Записывает в SampleBuffer значение SampleBufferFreePool.Pop()
131     Записывает в Offset значение 0
132     Записывает в OutOffset значение 0
133     Возвращает SampleBuffer
136   Объявляет — MTL::CounterSampleBufferDescriptor* BufferDesc;
137   Записывает в BufferDesc значение MTL::CounterSampleBufferDescriptor::alloc()->init()
139   Объявляет — NS::Array* CounterSets = Device->GetDevice()->counterSets();
140   Объявляет — const MTL::CounterSet* CounterSet = (MTL::CounterSet*)CounterSets->object(0);
141   Вызывает BufferDesc->setCounterSet(CounterSet)
142   Вызывает BufferDesc->setStorageMode(MTL::StorageModeShared)
144   Вызывает BufferDesc->setSampleCount(Size)
146   Объявляет — NS::Error* DeviceError;
147   Записывает в SampleBuffer значение Device->GetDevice()->newCounterSampleBuffer(BufferDesc, &DeviceError)
149   Вызывает BufferDesc->release()
151   Если (SampleBuffer)
153     Записывает в Offset значение 0
154     Записывает в OutOffset значение 0
156   Иначе
158     Объявляет — static bool bLoggedWarning = false;
159     Если (!bLoggedWarning)
161       Вызывает UE_LOGF(LogMetal, Warning, "We have run out of Metal counter samplers which will negatively affect the GPU stats, you can try disabling Blit counter samplers with rhi.Metal.SampleBlitEncoderTimings=0")
162       Записывает в bLoggedWarning значение true
166   Возвращает SampleBuffer
169 Вызывает check(Offset <= Size)
171 Возвращает SampleBuffer
```

<a id="sym-1168238"></a>

## FMetalCounterSampler::SwapOrAllocateBuffer::__anona53e0fc00102

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 123 · function

```
FMetalCounterSampler::SwapOrAllocateBuffer::__anona53e0fc00102()
```

Лямбда AST · строки 123–125

```
123 Захват лямбды — [this, InSampleBuffer=SampleBuffer]
124 Вызывает SampleBufferFreePool.Add(InSampleBuffer)
```

<a id="sym-1168239"></a>

## FMetalCounterSampler::SetupStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 174 · function

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupStageCounters(MTL::ComputePassDescriptor * ComputePassDesc)
```

AST · строки 174–191

```
176 Объявляет — uint32_t OutOffset;
177 Объявляет — MTL::CounterSampleBuffer* Buffer = SwapOrAllocateBuffer(2, OutOffset);
178 Если (!Buffer)
180   Возвращает nullptr
183 Объявляет — FMetalCounterSamplePtr Sample = FMetalCounterSamplePtr(new FMetalCounterSample(EMetalCounterSampleType::ComputeStage, Buffer, OutOffset));
184 Объявляет — MTL::ComputePassSampleBufferAttachmentDescriptor* SampleDesc = ComputePassDesc->sampleBufferAttachments()->object(0);
186 Вызывает SampleDesc->setSampleBuffer(Buffer)
187 Вызывает SampleDesc->setStartOfEncoderSampleIndex(OutOffset)
188 Вызывает SampleDesc->setEndOfEncoderSampleIndex(OutOffset+1)
190 Возвращает Sample
```

<a id="sym-1168240"></a>

## FMetalCounterSampler::SetupStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 193 · function

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupStageCounters(MTL::BlitPassDescriptor * BlitPassDesc)
```

AST · строки 193–210

```
195 Объявляет — uint32_t OutOffset;
196 Объявляет — MTL::CounterSampleBuffer* Buffer = SwapOrAllocateBuffer(2, OutOffset);
197 Если (!Buffer)
199   Возвращает nullptr
202 Объявляет — FMetalCounterSamplePtr Sample = FMetalCounterSamplePtr(new FMetalCounterSample(EMetalCounterSampleType::BlitStage, Buffer, OutOffset));
203 Объявляет — MTL::BlitPassSampleBufferAttachmentDescriptor* SampleDesc = BlitPassDesc->sampleBufferAttachments()->object(0);
205 Вызывает SampleDesc->setSampleBuffer(Buffer)
206 Вызывает SampleDesc->setStartOfEncoderSampleIndex(OutOffset)
207 Вызывает SampleDesc->setEndOfEncoderSampleIndex(OutOffset+1)
209 Возвращает Sample
```

<a id="sym-1168241"></a>

## FMetalCounterSampler::SetupStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 212 · function

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupStageCounters(MTL::RenderPassDescriptor * InRenderPassDesc)
```

AST · строки 212–229

```
214 Объявляет — uint32_t OutOffset;
215 Объявляет — MTL::CounterSampleBuffer* Buffer = SwapOrAllocateBuffer(2, OutOffset);
216 Если (!Buffer)
218   Возвращает nullptr
221 Объявляет — FMetalCounterSamplePtr Sample = FMetalCounterSamplePtr(new FMetalCounterSample(EMetalCounterSampleType::RenderStage, Buffer, OutOffset));
222 Объявляет — MTL::RenderPassSampleBufferAttachmentDescriptor* SampleDesc = InRenderPassDesc->sampleBufferAttachments()->object(0);
224 Вызывает SampleDesc->setSampleBuffer(Buffer)
225 Вызывает SampleDesc->setStartOfVertexSampleIndex(OutOffset)
226 Вызывает SampleDesc->setEndOfFragmentSampleIndex(OutOffset+1)
228 Возвращает Sample
```

<a id="sym-1168242"></a>

## FMetalCounterSampler::SetupBoundaryCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 231 · function

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupBoundaryCounters(MTL::RenderCommandEncoder * RenderCommandEncoder)
```

AST · строки 231–245

```
233 Объявляет — uint32_t OutOffset;
234 Объявляет — MTL::CounterSampleBuffer* Buffer = SwapOrAllocateBuffer(1, OutOffset);
235 Если (!Buffer)
237   Возвращает nullptr
240 Объявляет — FMetalCounterSamplePtr Sample = FMetalCounterSamplePtr(new FMetalCounterSample(EMetalCounterSampleType::DrawBoundary, Buffer, OutOffset));
242 Вызывает RenderCommandEncoder->sampleCountersInBuffer(Buffer, OutOffset++, CVarMetalRHIInsertCounterSampleBarrier.GetValueOnAnyThread())
244 Возвращает Sample
```

<a id="sym-1168243"></a>

## FMetalCounterSampler::SetupBoundaryCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 247 · function

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupBoundaryCounters(MTL::ComputeCommandEncoder * ComputeCommandEncoder)
```

AST · строки 247–261

```
249 Объявляет — uint32_t OutOffset;
250 Объявляет — MTL::CounterSampleBuffer* Buffer = SwapOrAllocateBuffer(1, OutOffset);
251 Если (!Buffer)
253   Возвращает nullptr
256 Объявляет — FMetalCounterSamplePtr Sample = FMetalCounterSamplePtr(new FMetalCounterSample(EMetalCounterSampleType::DispatchBoundary, Buffer, OutOffset));
258 Вызывает ComputeCommandEncoder->sampleCountersInBuffer(Buffer, OutOffset++, CVarMetalRHIInsertCounterSampleBarrier.GetValueOnAnyThread())
260 Возвращает Sample
```

<a id="sym-1168244"></a>

## FMetalCounterSampler::SetupBoundaryCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.cpp, строка 263 · function

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupBoundaryCounters(MTL::BlitCommandEncoder * BlitCommandEncoder)
```

AST · строки 263–277

```
265 Объявляет — uint32_t OutOffset;
266 Объявляет — MTL::CounterSampleBuffer* Buffer = SwapOrAllocateBuffer(1, OutOffset);
267 Если (!Buffer)
269   Возвращает nullptr
272 Объявляет — FMetalCounterSamplePtr Sample = FMetalCounterSamplePtr(new FMetalCounterSample(EMetalCounterSampleType::BlitBoundary, Buffer, OutOffset));
274 Вызывает BlitCommandEncoder->sampleCountersInBuffer(Buffer, OutOffset++, CVarMetalRHIInsertCounterSampleBarrier.GetValueOnAnyThread())
276 Возвращает Sample
```

<a id="sym-1168245"></a>

## FMetalCounterSample::FMetalCounterSample

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 21 · function

```
FMetalCounterSample::FMetalCounterSample(EMetalCounterSampleType Type,MTL::CounterSampleBuffer * Buffer,uint32_t InOffset)
```

AST · строки 21–25

```
22 Инициализирует — : SampleType(Type) , Offset(InOffset) , SampleBuffer(Buffer)
25 Пустое тело функции.
```

<a id="sym-1168246"></a>

## FMetalCounterSample::IsStageType

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 27 · function

```
bool FMetalCounterSample::IsStageType()
```

Результат определяет оператор <= для левого операнда SampleType и правого операнда EMetalCounterSampleType::BlitStage.

AST · строки 27–30

```
29 Возвращает SampleType <= EMetalCounterSampleType::BlitStage
```

<a id="sym-1168247"></a>

## FMetalCounterSample::ResolveStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 32 · prototype

```
void FMetalCounterSample::ResolveStageCounters(uint64_t & InStartTime,uint64_t & InEndTime)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168233)

<a id="sym-1168248"></a>

## FMetalCounterSample::ResolveBoundaryCounter

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 33 · prototype

```
void FMetalCounterSample::ResolveBoundaryCounter(uint64_t & Time)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168234)

<a id="sym-1168249"></a>

## FMetalCounterSample::operator new

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 35 · function

```
void * FMetalCounterSample::operator new(size_t Size)
```

AST · строки 35–46

```
37 Вызывает check(Size == sizeof(FMetalCounterSample))
39 Объявляет — void* Memory = MemoryPool.Pop();
40 Если (Memory == nullptr)
42   Записывает в Memory значение FMemory::Malloc(sizeof(FMetalCounterSample), alignof(FMetalCounterSample))
45 Возвращает Memory
```

<a id="sym-1168250"></a>

## FMetalCounterSample::operator delete

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 48 · function

```
void FMetalCounterSample::operator delete(void * Pointer)
```

Передаёт управление MemoryPool.Push с аргументами Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает MemoryPool.Push(Pointer)
```

<a id="sym-1168251"></a>

## FMetalCounterSampler::FMetalCounterSampler

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 67 · prototype

```
FMetalCounterSampler::FMetalCounterSampler(FMetalDevice * InDevice,uint32_t SampleCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168235)

<a id="sym-1168252"></a>

## FMetalCounterSampler::~FMetalCounterSampler

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 68 · prototype

```
FMetalCounterSampler::~FMetalCounterSampler()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168236)

<a id="sym-1168253"></a>

## FMetalCounterSampler::SetupStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 70 · prototype

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupStageCounters(MTL::ComputePassDescriptor * ComputePassDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168239)

<a id="sym-1168254"></a>

## FMetalCounterSampler::SetupStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 71 · prototype

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupStageCounters(MTL::BlitPassDescriptor * BlitPassDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168240)

<a id="sym-1168255"></a>

## FMetalCounterSampler::SetupStageCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 72 · prototype

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupStageCounters(MTL::RenderPassDescriptor * InRenderPassDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168241)

<a id="sym-1168256"></a>

## FMetalCounterSampler::SetupBoundaryCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 73 · prototype

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupBoundaryCounters(MTL::RenderCommandEncoder * RenderCommandEncoder)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168242)

<a id="sym-1168257"></a>

## FMetalCounterSampler::SetupBoundaryCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 74 · prototype

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupBoundaryCounters(MTL::ComputeCommandEncoder * ComputeCommandEncoder)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168243)

<a id="sym-1168258"></a>

## FMetalCounterSampler::SetupBoundaryCounters

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 75 · prototype

```
FMetalCounterSamplePtr FMetalCounterSampler::SetupBoundaryCounters(MTL::BlitCommandEncoder * BlitCommandEncoder)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168244)

<a id="sym-1168259"></a>

## FMetalCounterSampler::SwapOrAllocateBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCounterSampler.h, строка 77 · prototype

```
MTL::CounterSampleBuffer * FMetalCounterSampler::SwapOrAllocateBuffer(uint32_t SampleSize,uint32_t & OutOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168237)

<a id="sym-1168260"></a>

## TranslatePrimitiveTopology

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 169 · function

```
MTL::PrimitiveTopologyClass TranslatePrimitiveTopology(uint32 PrimitiveType)
```

AST · строки 169–184

```
171 Выбор ветви — switch (PrimitiveType)
173   Ветка PT_TriangleList
174   Ветка PT_TriangleStrip
175     Возвращает MTL::PrimitiveTopologyClassTriangle
176   Ветка PT_LineList
177     Возвращает MTL::PrimitiveTopologyClassLine
178   Ветка PT_PointList
179     Возвращает MTL::PrimitiveTopologyClassPoint
180   Ветка default
181     Вызывает UE_LOGF(LogMetal, Fatal, "Unsupported primitive topology %d", (int32)PrimitiveType)
182     Возвращает MTL::PrimitiveTopologyClassTriangle
```

<a id="sym-1168261"></a>

## FMetalDevice::CreateDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 186 · function

```
FMetalDevice * FMetalDevice::CreateDevice()
```

AST с фрагментами · строки 186–232

```
188 Ветка препроцессора — #if PLATFORM_VISIONOS && UE_USE_SWIFT_UI_MAIN
190   Объявляет — MTL::Device* Device = (__bridge MTL::Device*)cp_layer_renderer_get_device([IOSAppDelegate GetDelegate].SwiftLayer);
191   Ветка препроцессора — #elif PLATFORM_IOS
192     Объявляет — MTL::Device* Device = [IOSAppDelegate GetDelegate].IOSView->MetalDevice;
193     Ветка препроцессора — #else
194       Объявляет — MTL::Device* Device = MTL::CreateSystemDefaultDevice();
195       Если (!Device)
197         Объявляет — static const FText UnsupportedMetal = NSLOCTEXT("MetalRHI", "UnsupportedMetal", "The graphics card in this Mac doesn't support Metal graphics technology, which is required to run this application. The application will now exit.");
198         Вызывает UE_LOGF(LogMetal, Log, "%ls", *UnsupportedMetal.ToString())
199         Вызывает FMessageDialog::Open(EAppMsgType::Ok, UnsupportedMetal)
200         Вызывает FPlatformMisc::RequestExit(true, TEXT("FMetalDynamicRHI::FMetalDynamicRHI.UnsupportedMetal"))
203       Иначе
203         Если (!Device->supportsFamily(MTL::GPUFamilyApple7))
205           Объявляет — static const FText UnsupportedIntelMac = NSLOCTEXT("MetalRHI", "UnsupportedIntelMac", "Rendering support for Intel based Mac has been removed in this version of the engine.");
206           Вызывает UE_LOGF(LogMetal, Log, "%ls", *UnsupportedIntelMac.ToString())
207           Вызывает FMessageDialog::Open(EAppMsgType::Ok, UnsupportedIntelMac)
208           Вызывает FPlatformMisc::RequestExit(true, TEXT("FMetalDynamicRHI::FMetalDynamicRHI.UnsupportedIntelMac"))
212 Объявляет — uint32 MetalDebug = GMetalRuntimeDebugLevel;
213 Объявляет — const bool bOverridesMetalDebug = FParse::Value( FCommandLine::Get(), TEXT( "MetalRuntimeDebugLevel=" ), MetalDebug );
214 Если (bOverridesMetalDebug)
216   Записывает в GMetalRuntimeDebugLevel значение MetalDebug
219 Объявляет — FMetalDevice* MetalDevice = new FMetalDevice(Device);
221 Ветка препроцессора — #if !UE_BUILD_SHIPPING
222   Объявляет — bool bShaderValidationEnabled = FParse::Param(FCommandLine::Get(), TEXT("metalshadervalidation"));
223   Записывает в MetalDevice->bShaderValidationEnabled значение bShaderValidationEnabled
226 Если (MetalDevice->SupportsFeature(EMetalFeaturesFences))
228   Вызывает FMetalFencePool::Get().Initialise(Device)
231 Возвращает MetalDevice
```

<a id="sym-1168262"></a>

## FMetalDevice::FMetalDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 234 · function

```
FMetalDevice::FMetalDevice(MTL::Device * MetalDevice)
```

AST · строки 234–291

```
235 Инициализирует — : Device(MetalDevice) , Heap(*this) , FrameCounter(0) , PSOManager(0) , FrameNumberRHIThread(0)
241 Вызывает Device->retain()
243 Вызывает EnumerateFeatureSupport()
245 Цикл — for(uint32_t Idx = 0; Idx < (uint32_t)EMetalQueueType::Count; ++Idx)
247   Вызывает CommandQueues.Add(new FMetalCommandQueue(*this, GMetalCommandQueueSize))
248   Вызывает check(CommandQueues[Idx])
251 Записывает в RuntimeDebuggingLevel значение GMetalRuntimeDebugLevel
253 Записывает в CaptureManager значение new FMetalCaptureManager(MetalDevice, *CommandQueues[(uint32_t)EMetalQueueType::Direct])
256 Записывает в FrameReadyEvent значение NULL
257 Если ( FPlatformRHIFramePacer::IsEnabled() )
259   Записывает в FrameReadyEvent значение FPlatformProcess::GetSynchEventFromPool()
260   Вызывает FPlatformRHIFramePacer::InitWithEvent( FrameReadyEvent )
264   Если (GMetalPresentFramePacing <= 0.0f)
266     Объявляет — FString FrameRateLockAsEnum;
267     Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("FrameRateLock"), FrameRateLockAsEnum, GEngineIni)
269     Объявляет — uint32 FrameRateLock = 0;
270     Вызывает FParse::Value(*FrameRateLockAsEnum, TEXT("PUFRL_"), FrameRateLock)
271     Если (FrameRateLock > 0)
273       Записывает в GMetalPresentFramePacing значение (float)FrameRateLock
278 Объявляет — const bool bIsVisionOS = PLATFORM_VISIONOS;
279 Если (bIsVisionOS || FParse::Param(FCommandLine::Get(), TEXT("MetalIntermediateBackBuffer")) || FParse::Param(FCommandLine::Get(), TEXT("MetalOffscreenOnly")))
281   Записывает в GMetalSupportsIntermediateBackBuffer значение 1
285 Записывает в UniformBufferAllocator значение new FMetalTempAllocator(*this, GMetalDefaultUniformBufferAllocation, GMetalTargetUniformAllocationLimit, BufferOffsetAlignment)
286 Записывает в TransferBufferAllocator значение new FMetalTempAllocator(*this, GMetalDefaultTransferAllocation, GMetalTargetTransferAllocatorLimit, BufferBackedLinearTextureOffsetAlignment)
288 Записывает в PSOManager значение new FMetalPipelineStateCacheManager(*this)
290 Записывает в FrameSemaphore значение dispatch_semaphore_create(FParse::Param(FCommandLine::Get(),TEXT("gpulockstep")) ? 1 : 3)
```

<a id="sym-1168263"></a>

## FMetalDevice::~FMetalDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 293 · function

```
FMetalDevice::~FMetalDevice()
```

AST · строки 293–323

```
295 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
296 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
298 Цикл — for(uint32_t Idx = 0; Idx < (uint32_t)EMetalQueueType::Count; ++Idx)
300   Операция — delete CommandQueues[Idx]
303 Операция — delete PSOManager
304 Операция — delete UniformBufferAllocator
305 Операция — delete CaptureManager
306 Операция — delete CounterSampler
308 Вызывает ShutdownPipelineCache()
310 Ветка препроцессора — #if METAL_RHI_RAYTRACING
311   Вызывает CleanUpRayTracing()
313 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
314   Операция — delete BindlessDescriptorManager
315   Операция — delete StaticSamplers
318 Ветка препроцессора — #if PLATFORM_MAC
319   Вызывает MTL::RemoveDeviceObserver(GMetalDeviceObserver)
322 Вызывает Device->release()
```

<a id="sym-1168264"></a>

## FMetalDevice::PostInit

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 325 · function

```
void FMetalDevice::PostInit()
```

AST · строки 325–337

```
327 Ветка препроцессора — #if METAL_RHI_RAYTRACING
328   Вызывает InitializeRayTracing()
330 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
331   Записывает в BindlessDescriptorManager значение new FMetalBindlessDescriptorManager(*this)
332   Записывает в StaticSamplers значение new FMetalStaticSamplers(*this)
335 Записывает в CounterSampler значение new FMetalCounterSampler(this, 4096)
336 Вызывает Heap.Init(GetCommandQueue(EMetalQueueType::Direct))
```

<a id="sym-1168265"></a>

## FMetalDevice::EnumerateFeatureSupport

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 339 · function

```
void FMetalDevice::EnumerateFeatureSupport()
```

AST с фрагментами · строки 339–429

```
341 Объявляет — FString DeviceName(Device->name()->cString(NS::UTF8StringEncoding));
343 Если (!GForceNoMetalFence && FParse::Param(FCommandLine::Get(),TEXT("metalfence")))
345   Обновляет Features операцией |= с EMetalFeaturesFences
348 Ветка препроцессора — #if !PLATFORM_MAC
349   Если (!GForceNoMetalHeap && FParse::Param(FCommandLine::Get(),TEXT("metalheap")))
353     Обновляет Features операцией |= с EMetalFeaturesHeaps
356   Если (Device->supportsFamily(MTL::GPUFamilyApple3))
358     Обновляет Features операцией |= с EMetalFeaturesCountingQueries | EMetalFeaturesBaseVertexInstance | EMetalFeaturesIndirectBuffer | EMetalFeaturesMSAADepthResolve | EMetalFeaturesMSAAStoreAndResolve
361   Ветка препроцессора — #if PLATFORM_MAC // on iOS we use emulate_cube_array with SPIRV
362     Если ( Device->supportsFamily(MTL::GPUFamilyApple4))
364       Обновляет Features операцией |= с EMetalFeaturesCubemapArrays
368   Если (Device->supportsFamily(MTL::GPUFamilyApple5))
370     Обновляет Features операцией |= с EMetalFeaturesLayeredRendering
374   Если (Device->supportsRaytracing() #if PLATFORM_IOS && Device->supportsFamily(MTL::GPUFamilyApple9) #endif )
380     Обновляет Features операцией |= с EMetalFeaturesRayTracing
383   Ветка препроцессора — #if PLATFORM_IOS
384     Обновляет Features операцией |= с EMetalFeaturesPrivateBufferSubAllocation
385     Обновляет Features операцией |= с EMetalFeaturesBufferSubAllocation
387     Если (Device->supportsFamily(MTL::GPUFamilyApple4))
389       Обновляет Features операцией |= с EMetalFeaturesTileShaders
392     Ветка препроцессора — #if !PLATFORM_TVOS
393       Обновляет Features операцией |= с EMetalFeaturesPresentMinDuration
399     Ветка препроцессора — #else // Assume that Mac & other platforms all support these from the start. They can diverge later.
402       Обновляет Features операцией |= с EMetalFeaturesEfficientBufferBlits
403       Обновляет Features операцией |= с EMetalFeaturesBufferSubAllocation
406   Ветка препроцессора — #if !UE_BUILD_SHIPPING
407     Объявляет — Class MTLDebugDevice = NSClassFromString(@"MTLDebugDevice");
408     Объявляет — id<MTLDevice> ObjCDevice = (__bridge id<MTLDevice>)Device;
409     Фрагмент с неоднозначным синтаксисом — if ([ObjCDevice isKindOfClass:MTLDebugDevice]) { Features |= EMetalFeaturesValidation; }
415   Ветка препроцессора — #if WITH_PROFILEGPU
417     Если (Device->supportsCounterSampling(MTL::CounterSamplingPointAtStageBoundary))
419       Обновляет Features операцией |= с EMetalFeaturesStageCounterSampling
422     Если (Device->supportsCounterSampling(MTL::CounterSamplingPointAtDrawBoundary) && Device->supportsCounterSampling(MTL::CounterSamplingPointAtDispatchBoundary) && Device->supportsCounterSampling(MTL::CounterSamplingPointAtBlitBoundary))
426       Обновляет Features операцией |= с EMetalFeaturesBoundaryCounterSampling
```

<a id="sym-1168266"></a>

## FMetalDevice::EndDrawingViewport

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 431 · function

```
void FMetalDevice::EndDrawingViewport(const FRHIPresentArgs & InPresentArgs)
```

AST · строки 431–444

```
434 Если ( FrameReadyEvent != nullptr )
436   Объявляет — bool bIgnoreThreadIdleStats = true;
437   Вызывает FrameReadyEvent->Wait(MAX_uint32, bIgnoreThreadIdleStats)
440 Если (InPresentArgs.bPresent)
442   Вызывает CaptureManager->PresentFrame(FrameCounter++)
```

<a id="sym-1168267"></a>

## FMetalDevice::DrainHeap

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 446 · function

```
void FMetalDevice::DrainHeap()
```

Передаёт управление Heap.Compact с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает Heap.Compact(false)
```

<a id="sym-1168268"></a>

## FMetalDevice::GarbageCollect

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 451 · function

```
void FMetalDevice::GarbageCollect()
```

AST · строки 451–457

```
453 Вызывает DrainHeap()
455 Вызывает TransferBufferAllocator->Cleanup()
456 Вызывает UniformBufferAllocator->Cleanup()
```

<a id="sym-1168269"></a>

## FMetalDevice::CreateTexture

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 459 · function

```
MTLTexturePtr FMetalDevice::CreateTexture(FMetalSurface * Surface,MTL::TextureDescriptor * Descriptor)
```

AST · строки 459–468

```
461 Объявляет — MTLTexturePtr Tex = Heap.CreateTexture(Descriptor, Surface);
462 Если (GMetalResourcePurgeOnDelete && !Tex->heap())
464   Вызывает Tex->setPurgeableState(MTL::PurgeableStateNonVolatile)
467 Возвращает Tex
```

<a id="sym-1168270"></a>

## FMetalDevice::CreatePooledBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 470 · function

```
FMetalBufferPtr FMetalDevice::CreatePooledBuffer(FMetalPooledBufferArgs const & Args)
```

AST · строки 470–501

```
472 Объявляет — NS::UInteger CpuResourceOption = ((NS::UInteger)Args.CpuCacheMode) << MTL::ResourceCpuCacheModeShift;
474 Объявляет — uint32 RequestedBufferOffsetAlignment = BufferOffsetAlignment;
476 Если (EnumHasAnyFlags(Args.Flags, BUF_UnorderedAccess | BUF_ShaderResource))
480   Записывает в RequestedBufferOffsetAlignment значение BufferBackedLinearTextureOffsetAlignment
483 Объявляет — MTL::ResourceOptions HazardTrackingMode = MTL::ResourceHazardTrackingModeUntracked;
484 Объявляет — static bool bSupportsHeaps = SupportsFeature(EMetalFeaturesHeaps);
485 Если (bSupportsHeaps)
487   Записывает в HazardTrackingMode значение MTL::ResourceHazardTrackingModeTracked
490 Объявляет — FMetalBufferPtr Buffer = Heap.CreateBuffer(Args.Size, RequestedBufferOffsetAlignment, Args.Flags, FMetalCommandQueue::GetCompatibleResourceOptions((MTL::ResourceOptions)(CpuResourceOption | HazardTrackingMode | ((NS::UInteger)Args.Storage << MTL::ResourceStorageModeShift))));
492 Вызывает check(Buffer)
494 Объявляет — MTL::Buffer* MTLBuffer = Buffer->GetMTLBuffer();
495 Если (GMetalResourcePurgeOnDelete && !MTLBuffer->heap())
497   Вызывает MTLBuffer->setPurgeableState(MTL::PurgeableStateNonVolatile)
500 Возвращает Buffer
```

<a id="sym-1168271"></a>

## FMetalDevice::CreateEvent

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 503 · function

```
MTLEventPtr FMetalDevice::CreateEvent()
```

AST · строки 503–507

```
505 Объявляет — MTLEventPtr Event = NS::TransferPtr(Device->newEvent());
506 Возвращает Event
```

<a id="sym-1168272"></a>

## FMetalDevice::CreateSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 509 · function

```
MTLSharedEventPtr FMetalDevice::CreateSharedEvent()
```

AST · строки 509–513

```
511 Объявляет — MTLSharedEventPtr Event = NS::TransferPtr(Device->newSharedEvent());
512 Возвращает Event
```

<a id="sym-1168273"></a>

## FMetalDevice::AddActiveBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 516 · function

```
void FMetalDevice::AddActiveBuffer(MTL::Buffer * Buffer,const NS::Range & Range)
```

AST · строки 516–531

```
518 Если (GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)
520   Объявляет — FScopeLock Lock(&ActiveBuffersMutex);
522   Объявляет — NS::Range DestRange = NS::Range::Make(Range.location, Range.length);
523   Объявляет — TArray<NS::Range>* Ranges = ActiveBuffers.Find(Buffer);
524   Если (!Ranges)
526     Вызывает ActiveBuffers.Add(Buffer, TArray<NS::Range>())
527     Записывает в Ranges значение ActiveBuffers.Find(Buffer)
529   Вызывает Ranges->Add(DestRange)
```

<a id="sym-1168274"></a>

## operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 533 · function

```
bool operator ==(NSRange const & A,NSRange const & B)
```

Возвращает результат NSEqualRanges с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает NSEqualRanges(A, B)
```

<a id="sym-1168275"></a>

## FMetalDevice::RemoveActiveBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 538 · function

```
void FMetalDevice::RemoveActiveBuffer(MTL::Buffer * Buffer,const NS::Range & Range)
```

AST · строки 538–548

```
540 Если (GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)
542   Объявляет — FScopeLock Lock(&ActiveBuffersMutex);
544   Объявляет — TArray<NS::Range>& Ranges = ActiveBuffers.FindChecked(Buffer);
545   Объявляет — int32 i = Ranges.RemoveSingle(Range);
546   Вызывает check(i > 0)
```

<a id="sym-1168276"></a>

## FMetalDevice::ValidateIsInactiveBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.cpp, строка 550 · function

```
bool FMetalDevice::ValidateIsInactiveBuffer(MTL::Buffer * Buffer,const NS::Range & DestRange)
```

AST · строки 550–573

```
552 Если (GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)
554   Объявляет — FScopeLock Lock(&ActiveBuffersMutex);
556   Объявляет — TArray<NS::Range>* Ranges = ActiveBuffers.Find(Buffer);
557   Если (Ranges)
559     Перебор — for (NS::Range Range : *Ranges)
561       Если (DestRange.location < Range.location + Range.length || Range.location < DestRange.location + DestRange.length)
564         Переходит к следующей итерации — continue;
567       Вызывает UE_LOGF(LogMetal, Error, "ValidateIsInactiveBuffer failed on overlapping ranges ({%d, %d} vs {%d, %d}) of buffer %p.", (uint32)Range.location, (uint32)Range.length, (uint32)DestRange.location, (uint32)DestRange.length, Buffer)
568       Возвращает false
572 Возвращает true
```

<a id="sym-1168277"></a>

## FMetalDevice::CreateDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 105 · prototype

```
FMetalDevice * FMetalDevice::CreateDevice()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168261)

<a id="sym-1168278"></a>

## FMetalDevice::~FMetalDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 106 · prototype

```
FMetalDevice::~FMetalDevice()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168263)

<a id="sym-1168279"></a>

## FMetalDevice::PostInit

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 108 · prototype

```
void FMetalDevice::PostInit()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168264)

<a id="sym-1168280"></a>

## FMetalDevice::EnumerateFeatureSupport

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 110 · prototype

```
void FMetalDevice::EnumerateFeatureSupport()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168265)

<a id="sym-1168281"></a>

## FMetalDevice::SupportsFeature

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 111 · function

```
bool FMetalDevice::SupportsFeature(EMetalFeatures InFeature)
```

AST · строки 111–111

```
111 Возвращает ((Features & InFeature) != 0)
```

<a id="sym-1168282"></a>

## FMetalDevice::GetResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 113 · function

```
FMetalResourceHeap & FMetalDevice::GetResourceHeap(void)
```

Границы Ctags · строки 113–113

```
113 Возвращает Heap
```

<a id="sym-1168283"></a>

## FMetalDevice::EndDrawingViewport

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 115 · prototype

```
void FMetalDevice::EndDrawingViewport(const FRHIPresentArgs & InPresentArgs)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168266)

<a id="sym-1168284"></a>

## FMetalDevice::CreateTexture

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 117 · prototype

```
MTLTexturePtr FMetalDevice::CreateTexture(FMetalSurface * Surface,MTL::TextureDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168269)

<a id="sym-1168285"></a>

## FMetalDevice::CreatePooledBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 118 · prototype

```
FMetalBufferPtr FMetalDevice::CreatePooledBuffer(FMetalPooledBufferArgs const & Args)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168270)

<a id="sym-1168286"></a>

## FMetalDevice::CreateEvent

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 119 · prototype

```
MTLEventPtr FMetalDevice::CreateEvent()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168271)

<a id="sym-1168287"></a>

## FMetalDevice::CreateSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 120 · prototype

```
MTLSharedEventPtr FMetalDevice::CreateSharedEvent()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168272)

<a id="sym-1168288"></a>

## FMetalDevice::DrainHeap

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 122 · prototype

```
void FMetalDevice::DrainHeap()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168267)

<a id="sym-1168289"></a>

## FMetalDevice::GarbageCollect

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 123 · prototype

```
void FMetalDevice::GarbageCollect()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168268)

<a id="sym-1168290"></a>

## FMetalDevice::GetTransferAllocator

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 125 · function

```
FMetalTempAllocator * FMetalDevice::GetTransferAllocator()
```

AST · строки 125–128

```
127 Возвращает TransferBufferAllocator
```

<a id="sym-1168291"></a>

## FMetalDevice::GetUniformAllocator

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 130 · function

```
FMetalTempAllocator * FMetalDevice::GetUniformAllocator()
```

AST · строки 130–133

```
132 Возвращает UniformBufferAllocator
```

<a id="sym-1168292"></a>

## FMetalDevice::GetFrameNumberRHIThread

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 135 · function

```
uint32 FMetalDevice::GetFrameNumberRHIThread()
```

AST · строки 135–138

```
137 Возвращает FrameNumberRHIThread
```

<a id="sym-1168293"></a>

## FMetalDevice::GetCommandQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 140 · function

```
FMetalCommandQueue & FMetalDevice::GetCommandQueue(EMetalQueueType QueueType)
```

Границы Ctags · строки 140–144

```
142 Вызывает check(QueueType < EMetalQueueType::Count)
143 Возвращает *CommandQueues[(uint32_t)QueueType]
```

<a id="sym-1168294"></a>

## FMetalDevice::GetBindlessDescriptorManager

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 147 · function

```
FMetalBindlessDescriptorManager * FMetalDevice::GetBindlessDescriptorManager()
```

AST · строки 147–150

```
149 Возвращает BindlessDescriptorManager
```

<a id="sym-1168295"></a>

## FMetalDevice::GetStaticSamplers

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 152 · function

```
FMetalStaticSamplers * FMetalDevice::GetStaticSamplers()
```

AST · строки 152–155

```
154 Возвращает StaticSamplers
```

<a id="sym-1168296"></a>

## FMetalDevice::AddActiveBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 159 · prototype

```
void FMetalDevice::AddActiveBuffer(MTL::Buffer * Buffer,const NS::Range & Range)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168273)

<a id="sym-1168297"></a>

## FMetalDevice::RemoveActiveBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 160 · prototype

```
void FMetalDevice::RemoveActiveBuffer(MTL::Buffer * Buffer,const NS::Range & Range)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168275)

<a id="sym-1168298"></a>

## FMetalDevice::ValidateIsInactiveBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 161 · prototype

```
bool FMetalDevice::ValidateIsInactiveBuffer(MTL::Buffer * Buffer,const NS::Range & Range)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168276)

<a id="sym-1168299"></a>

## FMetalDevice::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 164 · function

```
MTL::Device * FMetalDevice::GetDevice()
```

AST · строки 164–167

```
166 Возвращает Device
```

<a id="sym-1168300"></a>

## FMetalDevice::GetRuntimeDebuggingLevel

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 169 · function

```
int32 FMetalDevice::GetRuntimeDebuggingLevel(void) const
```

AST · строки 169–172

```
171 Возвращает RuntimeDebuggingLevel
```

<a id="sym-1168301"></a>

## FMetalDevice::IncrementFrameRHIThread

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 174 · function

```
void FMetalDevice::IncrementFrameRHIThread()
```

AST · строки 174–177

```
176 Операция — FrameNumberRHIThread++
```

<a id="sym-1168302"></a>

## FMetalDevice::GetFrameSemaphore

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 179 · function

```
dispatch_semaphore_t & FMetalDevice::GetFrameSemaphore()
```

Границы Ctags · строки 179–182

```
181 Возвращает FrameSemaphore
```

<a id="sym-1168303"></a>

## FMetalDevice::GetCounterSampler

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 184 · function

```
FMetalCounterSampler * FMetalDevice::GetCounterSampler()
```

AST · строки 184–187

```
186 Возвращает CounterSampler
```

<a id="sym-1168304"></a>

## FMetalDevice::IsShaderValidationEnabled

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 189 · function

```
bool FMetalDevice::IsShaderValidationEnabled()
```

AST · строки 189–192

```
191 Возвращает bShaderValidationEnabled
```

<a id="sym-1168305"></a>

## FMetalDevice::ForceHeapSupport

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 194 · function

```
void FMetalDevice::ForceHeapSupport()
```

AST · строки 194–197

```
196 Обновляет Features операцией |= с EMetalFeaturesHeaps
```

<a id="sym-1168306"></a>

## FMetalDevice::FMetalDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 199 · prototype

```
FMetalDevice::FMetalDevice(MTL::Device * MetalDevices)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168262)

<a id="sym-1168307"></a>

## FMetalDevice::FlushFreeList

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 201 · prototype

```
void FMetalDevice::FlushFreeList(bool const bFlushFences=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1168308"></a>

## FMetalDevice::InitializeRayTracing

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 264 · prototype

```
void FMetalDevice::InitializeRayTracing()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168981)

<a id="sym-1168309"></a>

## FMetalDevice::CleanUpRayTracing

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 265 · prototype

```
void FMetalDevice::CleanUpRayTracing()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168983)

<a id="sym-1168310"></a>

## FMetalDevice::UpdateRayTracing

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 268 · prototype

```
void FMetalDevice::UpdateRayTracing(FMetalRHICommandContext & Context)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168982)

<a id="sym-1168311"></a>

## FMetalDevice::GetRayTracingCompactionRequestHandler

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 270 · function

```
FMetalRayTracingCompactionRequestHandler * FMetalDevice::GetRayTracingCompactionRequestHandler() const
```

AST · строки 270–270

```
270 Возвращает RayTracingCompactionRequestHandler
```

<a id="sym-1168312"></a>

## FMetalDevice::GetRayTracingPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalDevice.h, строка 271 · function

```
FMetalRayTracingPipelineCache * FMetalDevice::GetRayTracingPipelineCache() const
```

AST · строки 271–271

```
271 Возвращает RayTracingPipelineCache
```

<a id="sym-1168313"></a>

## FMetalDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 21 · function

```
FVertexDeclarationRHIRef FMetalDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 21–36

```
23 Операция — MTL_SCOPED_AUTORELEASE_POOL
25 Объявляет — uint32 Key = FCrc::MemCrc32(Elements.GetData(), Elements.Num() * sizeof(FVertexElement));
28 Объявляет — FVertexDeclarationRHIRef* VertexDeclarationRefPtr = VertexDeclarationCache.Find(Key);
29 Если (VertexDeclarationRefPtr == NULL)
32   Записывает в VertexDeclarationRefPtr значение &VertexDeclarationCache.Add(Key, new FMetalVertexDeclaration(Elements))
35 Возвращает *VertexDeclarationRefPtr
```

<a id="sym-1168314"></a>

## FMetalDynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 44 · function

```
FGraphicsPipelineStateRHIRef FMetalDynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST с фрагментами · строки 44–104

```
46 Операция — MTL_SCOPED_AUTORELEASE_POOL
48 Объявляет — TRefCountPtr<FMetalGraphicsPipelineState> State = new FMetalGraphicsPipelineState(Initializer);
50 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
52   Если (IsMetalBindlessEnabled())
54     Объявляет — FMetalVertexShader* VertexShader = ResourceCast(Initializer.BoundShaderState.VertexShaderRHI);
56     Если (VertexShader != nullptr)
58       Объявляет — FMetalVertexDeclaration* VertexDeclaration = ResourceCast(Initializer.BoundShaderState.VertexDeclarationRHI);
60       Объявляет — IRMetalLibBinary* StageInMetalLib = IRMetalLibBinaryCreate();
62       Объявляет — const FString& SerializedJSON = VertexShader->Bindings.IRConverterReflectionJSON;
63       Объявляет — IRShaderReflection* VertexReflection = IRShaderReflectionCreateFromJSON(TCHAR_TO_ANSI(*SerializedJSON));
65       Объявляет — bool bStageInCreationSuccessful = IRMetalLibSynthesizeStageInFunction(CompilerInstance, VertexReflection, &VertexDeclaration->InputDescriptor, StageInMetalLib);
69       Вызывает check(bStageInCreationSuccessful)
72       Объявляет — size_t MetallibSize = IRMetalLibGetBytecodeSize(StageInMetalLib);
73       Вызывает State->StageInFunctionBytecode.SetNum(MetallibSize)
74       Объявляет — size_t WrittenBytes = IRMetalLibGetBytecode(StageInMetalLib, reinterpret_cast<uint8_t*>(State->StageInFunctionBytecode.GetData()));
75       Вызывает check(MetallibSize == WrittenBytes)
77       Вызывает IRMetalLibBinaryDestroy(StageInMetalLib)
78       Вызывает IRShaderReflectionDestroy(VertexReflection)
83 Если (!State->Compile())
86   Возвращает nullptr
89 Записывает в State->VertexDeclaration значение ResourceCast(Initializer.BoundShaderState.VertexDeclarationRHI)
90 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
91   Записывает в State->MeshShader значение ResourceCast(Initializer.BoundShaderState.GetMeshShader())
92   Записывает в State->AmplificationShader значение ResourceCast(Initializer.BoundShaderState.GetAmplificationShader())
94 Записывает в State->VertexShader значение ResourceCast(Initializer.BoundShaderState.VertexShaderRHI)
95 Записывает в State->PixelShader значение ResourceCast(Initializer.BoundShaderState.PixelShaderRHI)
96 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
97   Записывает в State->GeometryShader значение ResourceCast(Initializer.BoundShaderState.GetGeometryShader())
100 Записывает в State->DepthStencilState значение ResourceCast(Initializer.DepthStencilState)
101 Записывает в State->RasterizerState значение ResourceCast(Initializer.RasterizerState)
103 Возвращает FGraphicsPipelineStateRHIRef(MoveTemp(State))
```

<a id="sym-1168315"></a>

## FMetalDynamicRHI::RHICreateComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 106 · function

```
TRefCountPtr<FRHIComputePipelineState> FMetalDynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 106–110

```
108 Операция — MTL_SCOPED_AUTORELEASE_POOL
109 Возвращает new FRHIComputePipelineState(Initializer.ComputeShader)
```

<a id="sym-1168316"></a>

## FMetalDynamicRHI::RHICreateStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 118 · function

```
FStagingBufferRHIRef FMetalDynamicRHI::RHICreateStagingBuffer()
```

AST · строки 118–121

```
120 Возвращает new FMetalRHIStagingBuffer(*Device)
```

<a id="sym-1168317"></a>

## FMetalDynamicRHI::RHILockStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 123 · function

```
void * FMetalDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 123–135

```
125 Если (Fence && !Fence->Poll())
127   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
128   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
130   Вызывает ResourceCast(Fence)->Wait(RHICmdList, FRHIGPUMask::All())
133 Объявляет — FMetalRHIStagingBuffer* Buffer = ResourceCast(StagingBuffer);
134 Возвращает Buffer->Lock(Offset, SizeRHI)
```

<a id="sym-1168318"></a>

## FMetalDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 137 · function

```
void FMetalDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

AST · строки 137–141

```
139 Объявляет — FMetalRHIStagingBuffer* Buffer = ResourceCast(StagingBuffer);
140 Вызывает Buffer->Unlock()
```

<a id="sym-1168319"></a>

## FMetalDynamicRHI::RHICreateTransition

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 149 · function

```
void FMetalDynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 149–153

```
152 Операция — new (Transition->GetPrivateData<FMetalTransitionData>()) FMetalTransitionData(CreateInfo.SrcPipelines, CreateInfo.DstPipelines, CreateInfo.Flags, CreateInfo.TransitionInfos)
```

<a id="sym-1168320"></a>

## FMetalDynamicRHI::RHIReleaseTransition

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 155 · function

```
void FMetalDynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

AST · строки 155–159

```
158 Вызывает Transition->GetPrivateData<FMetalTransitionData>()->~FMetalTransitionData()
```

<a id="sym-1168321"></a>

## FMetalDynamicRHI::RHICreateRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 167 · function

```
FRenderQueryRHIRef FMetalDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

AST · строки 167–173

```
169 Операция — MTL_SCOPED_AUTORELEASE_POOL
171 Объявляет — FRenderQueryRHIRef Query = new FMetalRHIRenderQuery(*Device, QueryType);
172 Возвращает Query
```

<a id="sym-1168322"></a>

## FMetalDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 175 · function

```
bool FMetalDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * QueryRHI,uint64 & OutNumPixels,bool bWait,uint32 GPUIndex)
```

AST · строки 175–181

```
177 Операция — MTL_SCOPED_AUTORELEASE_POOL
179 Объявляет — FMetalRHIRenderQuery* Query = ResourceCast(QueryRHI);
180 Возвращает Query->GetResult(OutNumPixels, bWait, GPUIndex)
```

<a id="sym-1168323"></a>

## FMetalDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 183 · function

```
uint64 FMetalDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 183–215

```
186 Объявляет — uint64 StatePrecachePSOHash = Initializer.StatePrecachePSOHash;
187 Если (StatePrecachePSOHash == 0)
189   Записывает в StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(Initializer)
193 Объявляет — struct FNonStateHashKey { uint64 StatePrecachePSOHash; uint32 RenderTargetsEnabled; FGraphicsPipelineStateInitializer::TRenderTargetFormats RenderTargetFormats; EPixelFormat DepthStencilTargetFormat; uint16 NumSamples; EConservativeRasterization ConservativeRasterization; } HashKey;
204 Вызывает FMemory::Memzero(&HashKey, sizeof(FNonStateHashKey))
206 Записывает в HashKey.StatePrecachePSOHash значение StatePrecachePSOHash
208 Записывает в HashKey.RenderTargetsEnabled значение Initializer.RenderTargetsEnabled
209 Записывает в HashKey.RenderTargetFormats значение Initializer.RenderTargetFormats
210 Записывает в HashKey.DepthStencilTargetFormat значение Initializer.DepthStencilTargetFormat
211 Записывает в HashKey.NumSamples значение Initializer.NumSamples
212 Записывает в HashKey.ConservativeRasterization значение Initializer.ConservativeRasterization
214 Возвращает CityHash64((const char*)&HashKey, sizeof(FNonStateHashKey))
```

<a id="sym-1168324"></a>

## FMetalDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 217 · function

```
bool FMetalDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

AST · строки 217–269

```
220 Если (LHS.PrimitiveType != RHS.PrimitiveType || LHS.bDepthBounds != RHS.bDepthBounds || LHS.MultiViewCount != RHS.MultiViewCount || LHS.ShadingRate != RHS.ShadingRate || LHS.bHasFragmentDensityAttachment != RHS.bHasFragmentDensityAttachment || LHS.RenderTargetsEnabled != RHS.RenderTargetsEnabled || LHS.RenderTargetFormats != RHS.RenderTargetFormats || LHS.DepthStencilTargetFormat != RHS.DepthStencilTargetFormat || LHS.NumSamples != RHS.NumSamples || LHS.ConservativeRasterization != RHS.ConservativeRasterization)
231   Возвращает false
235 Если (LHS.BoundShaderState.GetVertexShader() != RHS.BoundShaderState.GetVertexShader() || LHS.BoundShaderState.GetPixelShader() != RHS.BoundShaderState.GetPixelShader() || LHS.BoundShaderState.GetMeshShader() != RHS.BoundShaderState.GetMeshShader() || LHS.BoundShaderState.GetAmplificationShader() != RHS.BoundShaderState.GetAmplificationShader() || LHS.BoundShaderState.GetGeometryShader() != RHS.BoundShaderState.GetGeometryShader())
241   Возвращает false
245 Объявляет — FMetalHashedVertexDescriptor LHSVertexElements;
246 Если (LHS.BoundShaderState.VertexDeclarationRHI)
248   Записывает в LHSVertexElements значение ((FMetalVertexDeclaration*)LHS.BoundShaderState.VertexDeclarationRHI)->Layout
250 Объявляет — FMetalHashedVertexDescriptor RHSVertexElements;
251 Если (RHS.BoundShaderState.VertexDeclarationRHI)
253   Записывает в RHSVertexElements значение ((FMetalVertexDeclaration*)RHS.BoundShaderState.VertexDeclarationRHI)->Layout
255 Если (!(LHSVertexElements == RHSVertexElements))
257   Возвращает false
261 Если (!MatchRHIState<FRHIBlendState, FBlendStateInitializerRHI>(LHS.BlendState, RHS.BlendState) || !MatchRHIState<FRHIRasterizerState, FRasterizerStateInitializerRHI>(LHS.RasterizerState, RHS.RasterizerState) || !MatchRHIState<FRHIDepthStencilState, FDepthStencilStateInitializerRHI>(LHS.DepthStencilState, RHS.DepthStencilState))
265   Возвращает false
268 Возвращает true
```

<a id="sym-1168325"></a>

## FMetalDynamicRHI::RHIRunOnQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.cpp, строка 271 · function

```
void FMetalDynamicRHI::RHIRunOnQueue(TFunction<void (MTL::CommandQueue *)> && CodeToRun,bool bWaitForSubmission)
```

AST · строки 271–293

```
273 Объявляет — FGraphEventRef SubmissionEvent;
275 Объявляет — TArray<FMetalPayload*> Payloads;
276 Объявляет — FMetalPayload* Payload = new FMetalPayload(Device->GetCommandQueue(EMetalQueueType::Direct));
277 Вызывает Payloads.Add(Payload)
279 Записывает в Payload->PreExecuteCallback значение MoveTemp(CodeToRun)
281 Если (bWaitForSubmission)
283   Записывает в SubmissionEvent значение FGraphEvent::CreateGraphEvent()
284   Записывает в Payload->SubmissionEvent значение SubmissionEvent
287 Вызывает SubmitPayloads(MoveTemp(Payloads))
289 Если (SubmissionEvent && !SubmissionEvent->IsComplete())
291   Вызывает SubmissionEvent->Wait()
```

<a id="sym-1168326"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 42 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(FMetalBufferPtr InBuffer)
```

AST · строки 42–43

```
42 Инициализирует — : Storage(TInPlaceType<FMetalBufferPtr>(), InBuffer)
43 Пустое тело функции.
```

<a id="sym-1168327"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 45 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(MTLTexturePtr InTexture)
```

AST · строки 45–46

```
45 Инициализирует — : Storage(TInPlaceType<MTLTexturePtr>(), InTexture)
46 Пустое тело функции.
```

<a id="sym-1168328"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 48 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(NS::Object * InObject)
```

AST · строки 48–49

```
48 Инициализирует — : Storage(TInPlaceType<NS::Object*>(), InObject)
49 Пустое тело функции.
```

<a id="sym-1168329"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 52 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(FRHIDescriptorHandle InHandle)
```

AST · строки 52–53

```
52 Инициализирует — : Storage(TInPlaceType<FRHIDescriptorHandle>(), InHandle)
53 Пустое тело функции.
```

<a id="sym-1168330"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 56 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(FMetalFence * InFence)
```

AST · строки 56–57

```
56 Инициализирует — : Storage(TInPlaceType<FMetalFence*>(), InFence)
57 Пустое тело функции.
```

<a id="sym-1168331"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 60 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(FMetalAccelerationStructure * InAccelerationStructure)
```

AST · строки 60–61

```
60 Инициализирует — : Storage(TInPlaceType<FMetalAccelerationStructure*>(), InAccelerationStructure)
61 Пустое тело функции.
```

<a id="sym-1168332"></a>

## FMetalDeferredDeleteObject::FMetalDeferredDeleteObject

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 64 · function

```
FMetalDeferredDeleteObject::FMetalDeferredDeleteObject(TUniqueFunction<void ()> && Func)
```

AST · строки 64–66

```
64 Инициализирует — : Storage(TInPlaceType<TUniqueFunction<void()>*>(), new TUniqueFunction<void()>(MoveTemp(Func)))
66 Пустое тело функции.
```

<a id="sym-1168333"></a>

## FMetalDynamicRHI::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 87 · prototype

```
FMetalDynamicRHI::FRIEND_ENUM_CLASS_FLAGS(EQueueStatus)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1168334"></a>

## FMetalDynamicRHI::Get

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 94 · function

```
FMetalDynamicRHI & FMetalDynamicRHI::Get()
```

Границы Ctags · строки 94–94

```
94 Возвращает *Singleton
```

<a id="sym-1168335"></a>

## FMetalDynamicRHI::FMetalDynamicRHI

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 97 · prototype

```
FMetalDynamicRHI::FMetalDynamicRHI(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168642)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1168336"></a>

## FMetalDynamicRHI::~FMetalDynamicRHI

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 100 · prototype

```
FMetalDynamicRHI::~FMetalDynamicRHI()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168644)

Комментарий исходника

```
Destructor
```

<a id="sym-1168337"></a>

## FMetalDynamicRHI::Init

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 103 · prototype

```
void FMetalDynamicRHI::Init()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168647)

Комментарий исходника

```
FDynamicRHI interface.
```

<a id="sym-1168338"></a>

## FMetalDynamicRHI::Shutdown

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 104 · function

```
void FMetalDynamicRHI::Shutdown()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1168339"></a>

## FMetalDynamicRHI::GetName

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 105 · function

```
const TCHAR * FMetalDynamicRHI::GetName()
```

Возвращает результат TEXT с аргументами "Metal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает TEXT("Metal")
```

<a id="sym-1168340"></a>

## FMetalDynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 107 · prototype

```
void FMetalDynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168648)

<a id="sym-1168341"></a>

## FMetalDynamicRHI::RHIEndFrame

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 108 · prototype

```
void FMetalDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168650)

<a id="sym-1168342"></a>

## FMetalDynamicRHI::RHICreateShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 110 · prototype

```
FRHIShaderLibraryRef FMetalDynamicRHI::RHICreateShaderLibrary(EShaderPlatform Platform,FString const & FilePath,FString const & Name)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168467)

<a id="sym-1168343"></a>

## FMetalDynamicRHI::RHICreateSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 111 · prototype

```
FSamplerStateRHIRef FMetalDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169045)

<a id="sym-1168344"></a>

## FMetalDynamicRHI::RHICreateRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 112 · prototype

```
FRasterizerStateRHIRef FMetalDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169046)

<a id="sym-1168345"></a>

## FMetalDynamicRHI::RHICreateDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 113 · prototype

```
FDepthStencilStateRHIRef FMetalDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169047)

<a id="sym-1168346"></a>

## FMetalDynamicRHI::RHICreateBlendState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 114 · prototype

```
FBlendStateRHIRef FMetalDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169048)

<a id="sym-1168347"></a>

## FMetalDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 115 · prototype

```
FVertexDeclarationRHIRef FMetalDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168313)

<a id="sym-1168348"></a>

## FMetalDynamicRHI::RHICreatePixelShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 116 · prototype

```
FPixelShaderRHIRef FMetalDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168461)

<a id="sym-1168349"></a>

## FMetalDynamicRHI::RHICreateVertexShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 117 · prototype

```
FVertexShaderRHIRef FMetalDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168460)

<a id="sym-1168350"></a>

## FMetalDynamicRHI::RHICreateGeometryShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 118 · prototype

```
FGeometryShaderRHIRef FMetalDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168462)

<a id="sym-1168351"></a>

## FMetalDynamicRHI::RHICreateComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 119 · prototype

```
FComputeShaderRHIRef FMetalDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168463)

<a id="sym-1168352"></a>

## FMetalDynamicRHI::RHICreateMeshShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 121 · prototype

```
FMeshShaderRHIRef FMetalDynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168464)

<a id="sym-1168353"></a>

## FMetalDynamicRHI::RHICreateAmplificationShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 122 · prototype

```
FAmplificationShaderRHIRef FMetalDynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168465)

<a id="sym-1168354"></a>

## FMetalDynamicRHI::RHICreateBoundShaderState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 124 · prototype

```
FBoundShaderStateRHIRef FMetalDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168470)

<a id="sym-1168355"></a>

## FMetalDynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 125 · prototype

```
FGraphicsPipelineStateRHIRef FMetalDynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168314)

<a id="sym-1168356"></a>

## FMetalDynamicRHI::RHICreateComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 126 · prototype

```
TRefCountPtr<FRHIComputePipelineState> FMetalDynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168315)

<a id="sym-1168357"></a>

## FMetalDynamicRHI::RHICreateUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 127 · prototype

```
FUniformBufferRHIRef FMetalDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169424)

<a id="sym-1168358"></a>

## FMetalDynamicRHI::RHICreateBufferInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 129 · prototype

```
FRHIBufferInitializer FMetalDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168703)

<a id="sym-1168359"></a>

## FMetalDynamicRHI::RHIReplaceResources

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 131 · prototype

```
void FMetalDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168671)

<a id="sym-1168360"></a>

## FMetalDynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 132 · prototype

```
void FMetalDynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168673)

<a id="sym-1168361"></a>

## FMetalDynamicRHI::RHILockBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 134 · prototype

```
void * FMetalDynamicRHI::RHILockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168705)

<a id="sym-1168362"></a>

## FMetalDynamicRHI::RHIUnlockBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 135 · prototype

```
void FMetalDynamicRHI::RHIUnlockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168706)

<a id="sym-1168363"></a>

## FMetalDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 136 · prototype

```
void * FMetalDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168708)

<a id="sym-1168364"></a>

## FMetalDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 137 · prototype

```
void FMetalDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168709)

<a id="sym-1168365"></a>

## FMetalDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 140 · prototype

```
void FMetalDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168711)

<a id="sym-1168366"></a>

## FMetalDynamicRHI::RHICreateShaderResourceView

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 144 · prototype

```
FShaderResourceViewRHIRef FMetalDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169397)

Комментарий исходника

```
SRV / UAV creation functions
```

<a id="sym-1168367"></a>

## FMetalDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 145 · prototype

```
FUnorderedAccessViewRHIRef FMetalDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169398)

<a id="sym-1168368"></a>

## FMetalDynamicRHI::RHICreateResourceCollection

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 148 · prototype

```
FRHIResourceCollectionRef FMetalDynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168675)

<a id="sym-1168369"></a>

## FMetalDynamicRHI::RHIUpdateResourceCollection

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 149 · prototype

```
void FMetalDynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168676)

<a id="sym-1168370"></a>

## FMetalDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 152 · prototype

```
FRHICalcTextureSizeResult FMetalDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168645)

<a id="sym-1168371"></a>

## FMetalDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 153 · prototype

```
uint64 FMetalDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168646)

<a id="sym-1168372"></a>

## FMetalDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 154 · prototype

```
void FMetalDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169328)

<a id="sym-1168373"></a>

## FMetalDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 155 · prototype

```
bool FMetalDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169329)

<a id="sym-1168374"></a>

## FMetalDynamicRHI::RHICreateTextureInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 156 · prototype

```
FRHITextureInitializer FMetalDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169339)

<a id="sym-1168375"></a>

## FMetalDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 157 · prototype

```
FTextureRHIRef FMetalDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169341)

<a id="sym-1168376"></a>

## FMetalDynamicRHI::RHIComputeMemorySize

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 158 · prototype

```
uint32 FMetalDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169330)

<a id="sym-1168377"></a>

## FMetalDynamicRHI::RHILockTexture

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 160 · prototype

```
FRHILockTextureResult FMetalDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169342)

<a id="sym-1168378"></a>

## FMetalDynamicRHI::RHIUnlockTexture

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 161 · prototype

```
void FMetalDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169343)

<a id="sym-1168379"></a>

## FMetalDynamicRHI::RHIUpdateTexture2D

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 163 · prototype

```
void FMetalDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169348)

<a id="sym-1168380"></a>

## FMetalDynamicRHI::RHIUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 164 · prototype

```
void FMetalDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169354)

<a id="sym-1168381"></a>

## FMetalDynamicRHI::RHIBindDebugLabelName

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 165 · prototype

```
void FMetalDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169356)

<a id="sym-1168382"></a>

## FMetalDynamicRHI::RHIReadSurfaceData

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 166 · prototype

```
void FMetalDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169008)

<a id="sym-1168383"></a>

## FMetalDynamicRHI::RHIReadSurfaceData

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 167 · prototype

```
void FMetalDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169007)

<a id="sym-1168384"></a>

## FMetalDynamicRHI::RHIReadViewportDataDirect

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 169 · prototype

```
bool FMetalDynamicRHI::RHIReadViewportDataDirect(uint32 & OutWidth,uint32 & OutHeight,TArray<FColor> & OutData)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169009)

<a id="sym-1168385"></a>

## FMetalDynamicRHI::RHIMapStagingSurface

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 171 · prototype

```
void FMetalDynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169010)

<a id="sym-1168386"></a>

## FMetalDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 172 · prototype

```
void FMetalDynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169011)

<a id="sym-1168387"></a>

## FMetalDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 173 · prototype

```
void FMetalDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169012)

<a id="sym-1168388"></a>

## FMetalDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 174 · prototype

```
void FMetalDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169014)

<a id="sym-1168389"></a>

## FMetalDynamicRHI::RHICreateRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 175 · prototype

```
FRenderQueryRHIRef FMetalDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168321)

<a id="sym-1168390"></a>

## FMetalDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 176 · prototype

```
bool FMetalDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168322)

<a id="sym-1168391"></a>

## FMetalDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 177 · prototype

```
FTextureRHIRef FMetalDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169480)

<a id="sym-1168392"></a>

## FMetalDynamicRHI::RHIGetViewportBackBufferAtLayerIndex

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 178 · prototype

```
FTextureRHIRef FMetalDynamicRHI::RHIGetViewportBackBufferAtLayerIndex(FRHIViewport * Viewport,uint32 DrawLayerIndex)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169481)

<a id="sym-1168393"></a>

## FMetalDynamicRHI::RHICreateViewport

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 179 · prototype

```
FViewportRHIRef FMetalDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169473)

<a id="sym-1168394"></a>

## FMetalDynamicRHI::RHIResizeViewport

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 180 · prototype

```
void FMetalDynamicRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169474)

<a id="sym-1168395"></a>

## FMetalDynamicRHI::RHIEndDrawingViewport

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 181 · prototype

```
void FMetalDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169478)

<a id="sym-1168396"></a>

## FMetalDynamicRHI::RHITick

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 182 · prototype

```
void FMetalDynamicRHI::RHITick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169475)

<a id="sym-1168397"></a>

## FMetalDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 183 · prototype

```
void FMetalDynamicRHI::RHIBlockUntilGPUIdle()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168662)

<a id="sym-1168398"></a>

## FMetalDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 184 · prototype

```
bool FMetalDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168656)

<a id="sym-1168399"></a>

## FMetalDynamicRHI::RHIGetSupportedResolution

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 185 · prototype

```
void FMetalDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168655)

<a id="sym-1168400"></a>

## FMetalDynamicRHI::RHIGetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 186 · prototype

```
MTL::Device * FMetalDynamicRHI::RHIGetDevice()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168658)

<a id="sym-1168401"></a>

## FMetalDynamicRHI::RHIGetNativeDevice

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 187 · prototype

```
void * FMetalDynamicRHI::RHIGetNativeDevice()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168657)

<a id="sym-1168402"></a>

## FMetalDynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 188 · prototype

```
void * FMetalDynamicRHI::RHIGetNativeGraphicsQueue()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168659)

<a id="sym-1168403"></a>

## FMetalDynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 189 · prototype

```
void * FMetalDynamicRHI::RHIGetNativeComputeQueue()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168660)

<a id="sym-1168404"></a>

## FMetalDynamicRHI::RHIGetDefaultContext

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 191 · prototype

```
class:IRHICommandContext * FMetalDynamicRHI::RHIGetDefaultContext()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168663)

<a id="sym-1168405"></a>

## FMetalDynamicRHI::RHIGetUploadContext

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 192 · prototype

```
IRHIUploadContext * FMetalDynamicRHI::RHIGetUploadContext()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169232)

<a id="sym-1168406"></a>

## FMetalDynamicRHI::RHIGetCommandContext

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 194 · prototype

```
IRHIComputeContext * FMetalDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168664)

<a id="sym-1168407"></a>

## FMetalDynamicRHI::RHIGetParallelCommandContext

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 195 · prototype

```
IRHICommandContext * FMetalDynamicRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168665)

<a id="sym-1168408"></a>

## FMetalDynamicRHI::RHIFinalizeContexts

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 197 · prototype

```
FRHIFinalizeContextsResult FMetalDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169233)

<a id="sym-1168409"></a>

## FMetalDynamicRHI::RHISubmitCommandLists

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 198 · prototype

```
void FMetalDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169234)

<a id="sym-1168410"></a>

## FMetalDynamicRHI::RHIProcessDeleteQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 199 · prototype

```
void FMetalDynamicRHI::RHIProcessDeleteQueue()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168667)

<a id="sym-1168411"></a>

## FMetalDynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 201 · prototype

```
FUpdateTexture3DData FMetalDynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169352)

<a id="sym-1168412"></a>

## FMetalDynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 202 · prototype

```
void FMetalDynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169353)

<a id="sym-1168413"></a>

## FMetalDynamicRHI::RHICreateTransition

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 204 · prototype

```
void FMetalDynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168319)

<a id="sym-1168414"></a>

## FMetalDynamicRHI::RHIReleaseTransition

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 205 · prototype

```
void FMetalDynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168320)

<a id="sym-1168415"></a>

## FMetalDynamicRHI::RHICreateGPUFence

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 207 · prototype

```
FGPUFenceRHIRef FMetalDynamicRHI::RHICreateGPUFence(const FName & Name)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169416)

<a id="sym-1168416"></a>

## FMetalDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 208 · prototype

```
void FMetalDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169413)

<a id="sym-1168417"></a>

## FMetalDynamicRHI::RHICreateStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 210 · prototype

```
FStagingBufferRHIRef FMetalDynamicRHI::RHICreateStagingBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168316)

<a id="sym-1168418"></a>

## FMetalDynamicRHI::RHILockStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 211 · prototype

```
void * FMetalDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168317)

<a id="sym-1168419"></a>

## FMetalDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 212 · prototype

```
void FMetalDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168318)

<a id="sym-1168420"></a>

## FMetalDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 214 · prototype

```
void FMetalDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169425)

<a id="sym-1168421"></a>

## FMetalDynamicRHI::RHIGetPlatformTextureMaxSampleCount

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 216 · prototype

```
uint16 FMetalDynamicRHI::RHIGetPlatformTextureMaxSampleCount()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168661)

<a id="sym-1168422"></a>

## FMetalDynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 219 · prototype

```
FRayTracingAccelerationStructureSize FMetalDynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168944)

<a id="sym-1168423"></a>

## FMetalDynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 220 · prototype

```
FRayTracingAccelerationStructureSize FMetalDynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168943)

<a id="sym-1168424"></a>

## FMetalDynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 222 · prototype

```
FRayTracingGeometryRHIRef FMetalDynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168978)

<a id="sym-1168425"></a>

## FMetalDynamicRHI::RHICreateRayTracingScene

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 223 · prototype

```
FRayTracingSceneRHIRef FMetalDynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168977)

<a id="sym-1168426"></a>

## FMetalDynamicRHI::RHICreateRayTracingShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 224 · prototype

```
FRayTracingShaderRHIRef FMetalDynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168466)

<a id="sym-1168427"></a>

## FMetalDynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 225 · prototype

```
FRayTracingPipelineStateRHIRef FMetalDynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168979)

<a id="sym-1168428"></a>

## FMetalDynamicRHI::RHICreateShaderBindingTable

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 227 · prototype

```
FShaderBindingTableRHIRef FMetalDynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168980)

<a id="sym-1168429"></a>

## FMetalDynamicRHI::RHICreateTextureReference

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 230 · prototype

```
FTextureReferenceRHIRef FMetalDynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169362)

<a id="sym-1168430"></a>

## FMetalDynamicRHI::RHIUpdateTextureReference

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 231 · prototype

```
void FMetalDynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169363)

<a id="sym-1168431"></a>

## FMetalDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 234 · prototype

```
uint64 FMetalDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168323)

<a id="sym-1168432"></a>

## FMetalDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 235 · prototype

```
bool FMetalDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168324)

<a id="sym-1168433"></a>

## FMetalDynamicRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 237 · prototype

```
void FMetalDynamicRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168789)

<a id="sym-1168434"></a>

## FMetalDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 238 · prototype

```
void FMetalDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168790)

<a id="sym-1168435"></a>

## FMetalDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 240 · prototype

```
void FMetalDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168792)

<a id="sym-1168436"></a>

## FMetalDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 241 · prototype

```
void FMetalDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168793)

<a id="sym-1168437"></a>

## FMetalDynamicRHI::RHIRunOnQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 243 · prototype

```
void FMetalDynamicRHI::RHIRunOnQueue(TFunction<void (MTL::CommandQueue *)> && CodeToRun,bool bWaitForSubmission)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168325)

<a id="sym-1168438"></a>

## FMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 245 · prototype

```
FTextureRHIRef FMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,CVMetalTextureRef Resource)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169306)

<a id="sym-1168439"></a>

## FMetalDynamicRHI::DeferredDelete

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 248 · function

```
void FMetalDynamicRHI::DeferredDelete(Args &&...InArgs)
```

AST · строки 248–253

```
250 Вызывает check(!IsInGameThread() || !IsRunningRHIInSeparateThread())
251 Объявляет — FScopeLock Lock(&ObjectsToDeleteCS);
252 Вызывает ObjectsToDelete.Emplace(Forward<Args>(InArgs)...)
```

<a id="sym-1168440"></a>

## FMetalDynamicRHI::SubmitCommands

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 255 · prototype

```
void FMetalDynamicRHI::SubmitCommands(TConstArrayView<struct FMetalFinalizedCommands * > Commands)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169235)

<a id="sym-1168441"></a>

## FMetalDynamicRHI::SubmitPayloads

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 256 · prototype

```
void FMetalDynamicRHI::SubmitPayloads(TArray<FMetalPayload * > && Payloads)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169236)

<a id="sym-1168442"></a>

## FMetalDynamicRHI::FlushBatchedPayloads

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 259 · prototype

```
void FMetalDynamicRHI::FlushBatchedPayloads(FMetalCommandQueue::FPayloadArray & PayloadsToHandDown)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169242)

Комментарий исходника

```
Ensures all prior batched command lists have reached the MetalQueue
```

<a id="sym-1168443"></a>

## FMetalDynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 263 · prototype

```
void FMetalDynamicRHI::ProcessInterruptQueueUntil(FGraphEvent * GraphEvent)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169250)

Комментарий исходника

```
Processes the interrupt queue on the calling thread, until the specified GraphEvent is signaled.
If the GraphEvent is nullptr, processes the queue until no further progress is made.
```

<a id="sym-1168444"></a>

## FMetalDynamicRHI::ProcessPendingCommandBuffers

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 265 · prototype

```
void FMetalDynamicRHI::ProcessPendingCommandBuffers(TArrayView<FMetalCommandBuffer * > CommandBuffers)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169251)

<a id="sym-1168445"></a>

## FMetalDynamicRHI::ProcessInterruptQueueOnGPUCrash

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 268 · prototype

```
void FMetalDynamicRHI::ProcessInterruptQueueOnGPUCrash()
```

Комментарий исходника

```
Called when the GPU has crashed. This function will not return.
```

<a id="sym-1168446"></a>

## FMetalDynamicRHI::FMetalTimingArray::CreateNew

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 272 · function

```
FMetalTiming * FMetalDynamicRHI::FMetalTimingArray::CreateNew(FMetalCommandQueue & Queue)
```

AST · строки 272–275

```
274 Возвращает Emplace_GetRef(MakeUnique<FMetalTiming>(Queue)).Get()
```

<a id="sym-1168447"></a>

## FMetalDynamicRHI::InitializeSubmissionPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 280 · prototype

```
void FMetalDynamicRHI::InitializeSubmissionPipe()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169229)

<a id="sym-1168448"></a>

## FMetalDynamicRHI::ShutdownSubmissionPipe

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 281 · prototype

```
void FMetalDynamicRHI::ShutdownSubmissionPipe()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169231)

<a id="sym-1168449"></a>

## FMetalDynamicRHI::EnqueueEndOfPipeTask

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 284 · prototype

```
void FMetalDynamicRHI::EnqueueEndOfPipeTask(TUniqueFunction<void ()> TaskFunc,TUniqueFunction<void (FMetalPayload &)> ModifyPayloadCallback={})
```

[Разбор связанной реализации](symbols-1169.md#sym-1168669)

Комментарий исходника

```
Inserts a task graph task which is executed once all previously submitted GPU work has completed (across all queues, device and adapters).
```

<a id="sym-1168450"></a>

## FMetalDynamicRHI::ProcessSubmissionQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 290 · prototype

```
FProcessResult FMetalDynamicRHI::ProcessSubmissionQueue()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169238)

<a id="sym-1168451"></a>

## FMetalDynamicRHI::ProcessInterruptQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 291 · prototype

```
FProcessResult FMetalDynamicRHI::ProcessInterruptQueue()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169252)

<a id="sym-1168452"></a>

## FMetalDynamicRHI::ForEachQueue

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 294 · prototype

```
void FMetalDynamicRHI::ForEachQueue(TFunctionRef<void (FMetalCommandQueue &)> Callback)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168677)

Комментарий исходника

```
Enumerates all queues across all devices and active adapters
```

<a id="sym-1168453"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI.h, строка 316 · prototype

```
ENUM_CLASS_FLAGS(FMetalDynamicRHI::EQueueStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1168454"></a>

## IMPLEMENT_MODULE

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHIModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FMetalDynamicRHIModule,MetalRHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1168455"></a>

## FMetalDynamicRHIModule::IsSupported

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHIModule.cpp, строка 29 · function

```
bool FMetalDynamicRHIModule::IsSupported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-1168456"></a>

## FMetalDynamicRHIModule::CreateRHI

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHIModule.cpp, строка 34 · function

```
FDynamicRHI * FMetalDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST · строки 34–52

```
36 Вызывает FIoStoreShaderCodeArchive::RegisterIoStoreShaderCodeArchiveFactory([](EShaderPlatform Platform, const FString& Name, FIoDispatcher& IoDispatcher) { return static_cast<FIoStoreShaderCodeArchive*>(new FMetalIoStoreShaderCodeArchive(Platform, Name, IoDispatcher)); })
41 Вызывает LLM(MetalLLM::Initialise())
42 Объявляет — FDynamicRHI* FinalRHI = new FMetalDynamicRHI(RequestedFeatureLevel);
44 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
45   Если (FParse::Param(FCommandLine::Get(), TEXT("RHIValidation")))
47     Записывает в FinalRHI значение new FValidationRHI(FinalRHI)
51 Возвращает FinalRHI
```

<a id="sym-1168457"></a>

## FMetalDynamicRHIModule::CreateRHI::__anonec0e777a0102

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHIModule.cpp, строка 37 · function

```
FMetalDynamicRHIModule::CreateRHI::__anonec0e777a0102(EShaderPlatform Platform, const FString& Name, FIoDispatcher& IoDispatcher)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает static_cast<FIoStoreShaderCodeArchive*>(new FMetalIoStoreShaderCodeArchive(Platform, Name, IoDispatcher))
```

<a id="sym-1168458"></a>

## FMetalDynamicRHIModule::IsSupported

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHIModule.h, строка 19 · prototype

```
bool FMetalDynamicRHIModule::IsSupported()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168455)

<a id="sym-1168459"></a>

## FMetalDynamicRHIModule::CreateRHI

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHIModule.h, строка 21 · prototype

```
FDynamicRHI * FMetalDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168456)

<a id="sym-1168460"></a>

## FMetalDynamicRHI::RHICreateVertexShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 21 · function

```
FVertexShaderRHIRef FMetalDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 21–27

```
23 Операция — MTL_SCOPED_AUTORELEASE_POOL
25 Объявляет — FMetalVertexShader* Shader = new FMetalVertexShader(*Device, CreateShaderDesc);
26 Возвращает Shader
```

<a id="sym-1168461"></a>

## FMetalDynamicRHI::RHICreatePixelShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 29 · function

```
FPixelShaderRHIRef FMetalDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 29–35

```
31 Операция — MTL_SCOPED_AUTORELEASE_POOL
33 Объявляет — FMetalPixelShader* Shader = new FMetalPixelShader(*Device, CreateShaderDesc);
34 Возвращает Shader
```

<a id="sym-1168462"></a>

## FMetalDynamicRHI::RHICreateGeometryShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 37 · function

```
FGeometryShaderRHIRef FMetalDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 37–46

```
39 Операция — MTL_SCOPED_AUTORELEASE_POOL
40 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
41   Объявляет — FMetalGeometryShader* Shader = new FMetalGeometryShader(*Device, CreateShaderDesc);
42   Возвращает Shader
43   Ветка препроцессора — #else
44     Возвращает nullptr
```

<a id="sym-1168463"></a>

## FMetalDynamicRHI::RHICreateComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 48 · function

```
FComputeShaderRHIRef FMetalDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 48–52

```
50 Операция — MTL_SCOPED_AUTORELEASE_POOL
51 Возвращает new FMetalComputeShader(*Device, CreateShaderDesc, MTLLibraryPtr())
```

<a id="sym-1168464"></a>

## FMetalDynamicRHI::RHICreateMeshShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 55 · function

```
FMeshShaderRHIRef FMetalDynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 55–60

```
57 Операция — MTL_SCOPED_AUTORELEASE_POOL
59 Возвращает new FMetalMeshShader(*Device, CreateShaderDesc)
```

<a id="sym-1168465"></a>

## FMetalDynamicRHI::RHICreateAmplificationShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 62 · function

```
FAmplificationShaderRHIRef FMetalDynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 62–67

```
64 Операция — MTL_SCOPED_AUTORELEASE_POOL
66 Возвращает new FMetalAmplificationShader(*Device, CreateShaderDesc)
```

<a id="sym-1168466"></a>

## FMetalDynamicRHI::RHICreateRayTracingShader

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 71 · function

```
FRayTracingShaderRHIRef FMetalDynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

AST · строки 71–76

```
73 Операция — MTL_SCOPED_AUTORELEASE_POOL
75 Возвращает new FMetalRayShader(*Device, CreateShaderDesc, ShaderFrequency)
```

<a id="sym-1168467"></a>

## FMetalDynamicRHI::RHICreateShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 79 · function

```
FRHIShaderLibraryRef FMetalDynamicRHI::RHICreateShaderLibrary(EShaderPlatform Platform,FString const & FilePath,FString const & Name)
```

AST с фрагментами · строки 79–239

```
81 Объявляет — FString METAL_MAP_EXTENSION(".metalmap");
83 Операция — MTL_SCOPED_AUTORELEASE_POOL
85 Объявляет — FRHIShaderLibraryRef Result = nullptr;
87 Объявляет — const FName PlatformName = FDataDrivenShaderPlatformInfo::GetName(Platform);
88 Объявляет — const FName ShaderFormatName = LegacyShaderPlatformToShaderFormat(Platform);
89 Объявляет — FString ShaderFormatAndPlatform = ShaderFormatName.ToString() + TEXT("-") + PlatformName.ToString();
91 Объявляет — FString LibName = FString::Printf(TEXT("%s_%s"), *Name, *ShaderFormatAndPlatform);
92 Вызывает LibName.ToLowerInline()
94 Объявляет — FString BinaryShaderFile = FilePath / LibName + METAL_MAP_EXTENSION;
96 Если (IFileManager::Get().FileExists(*BinaryShaderFile) == false)
102   Записывает в BinaryShaderFile значение FPaths::ProjectContentDir() / LibName + METAL_MAP_EXTENSION
104   Если (IFileManager::Get().FileExists(*BinaryShaderFile) == false)
107     Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(*Name);
108     Если (Plugin != nullptr)
110       Записывает в BinaryShaderFile значение FPaths::Combine(Plugin->GetContentDir(), LibName + METAL_MAP_EXTENSION)
112     Иначе
115       Записывает в BinaryShaderFile значение FPaths::ProjectPluginsDir() / TEXT("GameFeatures") / Name / TEXT("Content") / LibName + METAL_MAP_EXTENSION
120 Объявляет — FScopeLock Lock(&FMetalShaderLibrary::LoadedShaderLibraryMutex);
122 Объявляет — FRHIShaderLibrary** FoundShaderLibrary = FMetalShaderLibrary::LoadedShaderLibraryMap.Find(BinaryShaderFile);
123 Если (FoundShaderLibrary)
125   Возвращает *FoundShaderLibrary
128 Объявляет — auto SerializeShaderCode = [](FMetalShaderLibrary::FShaderCodeArrayType& Array, FArchive& Ar) { #if !USE_MMAPPED_SHADERARCHIVE Ar << Array; #else if (Ar.GetArchiveName() == TEXT("FStaticMemoryReader")) { using ArrayType = std::remove_cvref_t <decltype(Array)>; FStaticMemoryReader* MemReader = static_cast<FStaticMemoryReader*>(&Ar); typename ArrayType::SizeType SerializeNum; Ar << SerializeNum; uint64 ArrayBytes = SerializeNum * sizeof(typename ArrayType::ElementType); uint64 Offset = Ar.Tell(); Array = FMetalShaderLibrary::FShaderCodeArrayType(MemReader->GetData() + Offset, SerializeNum); Ar.Seek(Offset + ArrayBytes); } else { UE_LOGF(LogMetal, Fatal, "mmapped array must be serialized via FStaticMemoryReader"); } #endif };
154 Объявляет — auto MapShaderLibraryFile = [](const FString& FilePath, FMetalShaderLibrary::FShaderLibDataOwner& MemOwner) { if (FPlatformProperties::SupportsMemoryMappedFiles()) { FOpenMappedResult Res = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(*FilePath); MemOwner.MappedCacheFile = Res.HasError() ? nullptr : Res.StealValue(); if (MemOwner.MappedCacheFile.IsValid()) { MemOwner.MappedRegion = TUniquePtr<IMappedFileRegion>(MemOwner.MappedCacheFile->MapRegion(0, MemOwner.MappedCacheFile->GetFileSize(), EMappedFileFlags::ENone)); } } };
167 Ветка препроцессора — #if !USE_MMAPPED_SHADERARCHIVE
168   Объявляет — FArchive* BinaryShaderAr = IFileManager::Get().CreateFileReader(*BinaryShaderFile);
169   Ветка препроцессора — #else
170     Объявляет — FStaticMemoryReader* BinaryShaderAr = nullptr;
171     Объявляет — TUniquePtr<FMetalShaderLibrary::FShaderLibDataOwner> MemOwner = MakeUnique<FMetalShaderLibrary::FShaderLibDataOwner>();
172     Вызывает MapShaderLibraryFile(BinaryShaderFile, *MemOwner)
173     Если (MemOwner->MappedRegion.IsValid())
175       Вызывает UE_LOGF(LogMetal, Display, "mmapping %ls, %d bytes", *BinaryShaderFile, MemOwner->MappedCacheFile->GetFileSize())
176       Записывает в BinaryShaderAr значение new FStaticMemoryReader(MemOwner->MappedRegion->GetMappedPtr(), MemOwner->MappedCacheFile->GetFileSize())
179     Если (BinaryShaderAr == nullptr)
181       Объявляет — TArray<uint8>& FileData = MemOwner->Mem;
182       Если (FFileHelper::LoadFileToArray(FileData, *BinaryShaderFile))
184         Вызывает UE_LOGF(LogMetal, Display, "emulating mmapping %ls, %d bytes!", *BinaryShaderFile, FileData.Num())
185         Записывает в BinaryShaderAr значение new FStaticMemoryReader(FileData.GetData(), FileData.Num())
189 Если ( BinaryShaderAr != NULL )
191   Объявляет — FMetalShaderLibraryHeader Header;
192   Объявляет — FSerializedShaderArchive SerializedShaders;
193   Объявляет — FMetalShaderLibrary::FShaderCodeArrayType ShaderCode;
195   Операция — *BinaryShaderAr << Header
196   Операция — *BinaryShaderAr << SerializedShaders
197   Вызывает SerializeShaderCode(ShaderCode,*BinaryShaderAr)
198   Вызывает BinaryShaderAr->Flush()
199   Операция — delete BinaryShaderAr
202   Если (Header.Format == ShaderFormatName.GetPlainNameString())
204     Объявляет — TArray<TUniquePtr<FMetalShaderLibrary::FLazyMetalLib>> LazyLibraries;
205     Вызывает LazyLibraries.Empty(Header.NumLibraries)
207     Цикл — for (uint32 i = 0; i < Header.NumLibraries; i++)
209       Объявляет — FString MetalLibraryFilePath = (FilePath / LibName) + FString::Printf(TEXT(".%d.metallib"), i);
211       Объявляет — TUniquePtr<FMetalShaderLibrary::FShaderLibDataOwner> Data = MakeUnique<FMetalShaderLibrary::FShaderLibDataOwner>();
212       Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
213         Вызывает MapShaderLibraryFile(MetalLibraryFilePath, *Data)
216       Объявляет — TUniquePtr<FMetalShaderLibrary::FLazyMetalLib> LazyLibrary = MakeUnique<FMetalShaderLibrary::FLazyMetalLib>(MetalLibraryFilePath, MoveTemp(Data));
217       Вызывает LazyLibraries.Add(MoveTemp(LazyLibrary))
220     Объявляет — FMetalShaderLibrary* MtlLib = new FMetalShaderLibrary(*Device, Platform, Name, BinaryShaderFile, Header, MoveTemp(SerializedShaders), MoveTemp(ShaderCode), MoveTemp(LazyLibraries) #if USE_MMAPPED_SHADERARCHIVE , MoveTemp(MemOwner) #endif );
225     Записывает в Result значение MtlLib
226     Вызывает FMetalShaderLibrary::LoadedShaderLibraryMap.Add(BinaryShaderFile, Result.GetReference())
228   Иначе
230     Вызывает UE_LOGF(LogMetal, Display, "Unknown shader format for %ls!", *LibName)
233 Иначе
235   Вызывает UE_LOGF(LogMetal, Display, "No .metalmap file found for %ls!", *LibName)
238 Возвращает Result
```

<a id="sym-1168468"></a>

## FMetalDynamicRHI::RHICreateShaderLibrary::__anon3881be7d0102

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 129 · function

```
FMetalDynamicRHI::RHICreateShaderLibrary::__anon3881be7d0102(FMetalShaderLibrary::FShaderCodeArrayType& Array, FArchive& Ar)
```

Лямбда AST · строки 129–152

```
128 Захват лямбды — []
130 Ветка препроцессора — #if !USE_MMAPPED_SHADERARCHIVE
131   Операция — Ar << Array
132   Ветка препроцессора — #else
133     Если (Ar.GetArchiveName() == TEXT("FStaticMemoryReader"))
135       Операция — using ArrayType = std::remove_cvref_t <decltype(Array)>;
136       Объявляет — FStaticMemoryReader* MemReader = static_cast<FStaticMemoryReader*>(&Ar);
138       Объявляет — typename ArrayType::SizeType SerializeNum;
139       Операция — Ar << SerializeNum
141       Объявляет — uint64 ArrayBytes = SerializeNum * sizeof(typename ArrayType::ElementType);
142       Объявляет — uint64 Offset = Ar.Tell();
144       Записывает в Array значение FMetalShaderLibrary::FShaderCodeArrayType(MemReader->GetData() + Offset, SerializeNum)
145       Вызывает Ar.Seek(Offset + ArrayBytes)
147     Иначе
149       Вызывает UE_LOGF(LogMetal, Fatal, "mmapped array must be serialized via FStaticMemoryReader")
```

<a id="sym-1168469"></a>

## FMetalDynamicRHI::RHICreateShaderLibrary::__anon3881be7d0202

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 155 · function

```
FMetalDynamicRHI::RHICreateShaderLibrary::__anon3881be7d0202(const FString& FilePath, FMetalShaderLibrary::FShaderLibDataOwner& MemOwner)
```

Лямбда AST · строки 155–165

```
154 Захват лямбды — []
156 Если (FPlatformProperties::SupportsMemoryMappedFiles())
158   Объявляет — FOpenMappedResult Res = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(*FilePath);
159   Записывает в MemOwner.MappedCacheFile значение Res.HasError() ? nullptr : Res.StealValue()
160   Если (MemOwner.MappedCacheFile.IsValid())
162     Записывает в MemOwner.MappedRegion значение TUniquePtr<IMappedFileRegion>(MemOwner.MappedCacheFile->MapRegion(0, MemOwner.MappedCacheFile->GetFileSize(), EMappedFileFlags::ENone))
```

<a id="sym-1168470"></a>

## FMetalDynamicRHI::RHICreateBoundShaderState

Source/Runtime/Apple/MetalRHI/Private/MetalDynamicRHI_Shaders.cpp, строка 241 · function

```
FBoundShaderStateRHIRef FMetalDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclarationRHI,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

AST · строки 241–249

```
247 Вызывает NOT_SUPPORTED("RHICreateBoundShaderState")
248 Возвращает nullptr
```

<a id="sym-1168471"></a>

## FMetalFence::Release

Source/Runtime/Apple/MetalRHI/Private/MetalFence.cpp, строка 9 · function

```
uint32 FMetalFence::Release() const
```

AST · строки 9–17

```
11 Объявляет — uint32 Refs = uint32(FPlatformAtomics::InterlockedDecrement(&NumRefs));
12 Если (Refs == 0)
14   Вызывает FMetalFencePool::Get().ReleaseFence(const_cast<FMetalFence*>(this))
16 Возвращает Refs
```

<a id="sym-1168472"></a>

## FMetalFencePool::Initialise

Source/Runtime/Apple/MetalRHI/Private/MetalFence.cpp, строка 19 · function

```
void FMetalFencePool::Initialise(MTL::Device * InDevice)
```

AST · строки 19–30

```
21 Записывает в Device значение InDevice
22 Цикл — for (int32 i = 0; i < FMetalFencePool::NumFences; i++)
24   Объявляет — FMetalFence* F = new FMetalFence;
25   Вызывает F->Set(Device->newFence())
26   Вызывает Lifo.Push(F)
28 Записывает в Count значение FMetalFencePool::NumFences
29 Записывает в Allocated значение 0
```

<a id="sym-1168473"></a>

## FMetalFencePool::AllocateFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.cpp, строка 32 · function

```
FMetalFence * FMetalFencePool::AllocateFence()
```

AST · строки 32–44

```
34 Объявляет — FMetalFence* Fence = Lifo.Pop();
35 Если (Fence)
37   Вызывает INC_DWORD_STAT(STAT_MetalFenceCount)
38   Вызывает FPlatformAtomics::InterlockedDecrement(&Count)
39   Вызывает FPlatformAtomics::InterlockedIncrement(&Allocated)
41 Вызывает check(Fence)
42 Вызывает Fence->Reset()
43 Возвращает Fence
```

<a id="sym-1168474"></a>

## FMetalFencePool::ReleaseFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.cpp, строка 46 · function

```
void FMetalFencePool::ReleaseFence(FMetalFence * const InFence)
```

AST · строки 46–56

```
48 Если (InFence)
50   Вызывает DEC_DWORD_STAT(STAT_MetalFenceCount)
51   Вызывает FPlatformAtomics::InterlockedDecrement(&Allocated)
52   Вызывает FPlatformAtomics::InterlockedIncrement(&Count)
53   Вызывает check(Count <= FMetalFencePool::NumFences)
54   Вызывает Lifo.Push(InFence)
```

<a id="sym-1168475"></a>

## FMetalFence::FMetalFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 14 · function

```
FMetalFence::FMetalFence()
```

AST · строки 14–18

```
15 Инициализирует — : NumRefs(0)
17 Вызывает Reset()
```

<a id="sym-1168476"></a>

## FMetalFence::FMetalFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 20 · function

```
FMetalFence::FMetalFence(FMetalFence const & Other)
```

AST с фрагментами · строки 20–24

```
21 Инициализирует — : NumRefs(0)
23 Фрагмент с неоднозначным синтаксисом — operator=(Other)
23 Операция — ;
```

<a id="sym-1168477"></a>

## FMetalFence::~FMetalFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 26 · function

```
FMetalFence::~FMetalFence()
```

Передаёт управление check с аргументами !NumRefs. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает check(!NumRefs)
```

<a id="sym-1168478"></a>

## FMetalFence::AddRef

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 31 · function

```
uint32 FMetalFence::AddRef() const
```

AST · строки 31–34

```
33 Возвращает uint32(FPlatformAtomics::InterlockedIncrement(&NumRefs))
```

<a id="sym-1168479"></a>

## FMetalFence::Release

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 35 · prototype

```
uint32 FMetalFence::Release() const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168471)

<a id="sym-1168480"></a>

## FMetalFence::GetRefCount

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 36 · function

```
uint32 FMetalFence::GetRefCount() const
```

AST · строки 36–39

```
38 Возвращает uint32(FPlatformAtomics::AtomicRead(&NumRefs))
```

<a id="sym-1168481"></a>

## FMetalFence::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 41 · function

```
FMetalFence & FMetalFence::operator =(FMetalFence const & Other)
```

Границы Ctags · строки 41–48

```
43 Если (&Other != this)
45   Записывает в Fence значение Other.Fence
47 Возвращает *this
```

<a id="sym-1168482"></a>

## FMetalFence::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 50 · function

```
void FMetalFence::Reset(void)
```

AST · строки 50–54

```
52 Записывает в WriteNum значение 0
53 Записывает в WaitNum значение 0
```

<a id="sym-1168483"></a>

## FMetalFence::Write

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 56 · function

```
void FMetalFence::Write()
```

AST · строки 56–59

```
58 Операция — WriteNum++
```

<a id="sym-1168484"></a>

## FMetalFence::Wait

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 61 · function

```
void FMetalFence::Wait()
```

AST · строки 61–64

```
63 Операция — WaitNum++
```

<a id="sym-1168485"></a>

## FMetalFence::NumWrite

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 66 · function

```
int8 FMetalFence::NumWrite() const
```

AST · строки 66–69

```
68 Возвращает WriteNum
```

<a id="sym-1168486"></a>

## FMetalFence::NumWait

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 71 · function

```
int8 FMetalFence::NumWait() const
```

AST · строки 71–74

```
73 Возвращает WaitNum
```

<a id="sym-1168487"></a>

## FMetalFence::Get

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 76 · function

```
MTL::Fence * FMetalFence::Get() const
```

AST · строки 76–79

```
78 Возвращает Fence
```

<a id="sym-1168488"></a>

## FMetalFence::Set

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 81 · function

```
void FMetalFence::Set(MTL::Fence * InFence)
```

Выполняет присваивание Fence из InFence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Fence значение InFence
```

<a id="sym-1168489"></a>

## FMetalFencePool::FMetalFencePool

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 100 · function

```
FMetalFencePool::FMetalFencePool()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1168490"></a>

## FMetalFencePool::Get

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 102 · function

```
FMetalFencePool & FMetalFencePool::Get()
```

Границы Ctags · строки 102–106

```
104 Объявляет — static FMetalFencePool sSelf;
105 Возвращает sSelf
```

<a id="sym-1168491"></a>

## FMetalFencePool::Initialise

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 108 · prototype

```
void FMetalFencePool::Initialise(MTL::Device * InDevice)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168472)

<a id="sym-1168492"></a>

## FMetalFencePool::AllocateFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 110 · prototype

```
FMetalFence * FMetalFencePool::AllocateFence()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168473)

<a id="sym-1168493"></a>

## FMetalFencePool::ReleaseFence

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 111 · prototype

```
void FMetalFencePool::ReleaseFence(FMetalFence * InFence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1168494"></a>

## FMetalFencePool::Max

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 113 · function

```
int32 FMetalFencePool::Max() const
```

AST · строки 113–113

```
113 Возвращает Count
```

<a id="sym-1168495"></a>

## FMetalFencePool::Num

Source/Runtime/Apple/MetalRHI/Private/MetalFence.h, строка 114 · function

```
int32 FMetalFencePool::Num() const
```

AST · строки 114–114

```
114 Возвращает Allocated
```

<a id="sym-1168496"></a>

## GetMTLRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.cpp, строка 20 · prototype

```
FMetalShaderPipelinePtr GetMTLRenderPipeline(bool const bSync,FMetalGraphicsPipelineState const * State,const FGraphicsPipelineStateInitializer & Init)
```

Комментарий исходника

```
From MetalPipeline.cpp:
```

<a id="sym-1168497"></a>

## ReleaseMTLRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.cpp, строка 22 · prototype

```
void ReleaseMTLRenderPipeline(FMetalShaderPipelinePtr Pipeline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1168498"></a>

## FMetalGraphicsPipelineState::FMetalGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.cpp, строка 29 · function

```
FMetalGraphicsPipelineState::FMetalGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 29–34

```
30 Инициализирует — : Initializer(Init) , PipelineState(nullptr)
32 Пустое тело функции.
```

<a id="sym-1168499"></a>

## FMetalGraphicsPipelineState::Compile

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.cpp, строка 36 · function

```
bool FMetalGraphicsPipelineState::Compile()
```

AST · строки 36–41

```
38 Вызывает check(PipelineState == nullptr)
39 Записывает в PipelineState значение GetMTLRenderPipeline(true, this, Initializer)
40 Возвращает (PipelineState != nullptr)
```

<a id="sym-1168500"></a>

## FMetalGraphicsPipelineState::~FMetalGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.cpp, строка 43 · function

```
FMetalGraphicsPipelineState::~FMetalGraphicsPipelineState()
```

AST · строки 43–50

```
45 Если (PipelineState != nullptr)
47   Вызывает ReleaseMTLRenderPipeline(PipelineState)
48   Записывает в PipelineState значение nullptr
```

<a id="sym-1168501"></a>

## FMetalGraphicsPipelineState::GetPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.cpp, строка 52 · function

```
FMetalShaderPipelinePtr FMetalGraphicsPipelineState::GetPipeline()
```

AST · строки 52–61

```
54 Если (PipelineState == nullptr)
56   Записывает в PipelineState значение GetMTLRenderPipeline(true, this, Initializer)
57   Вызывает check(PipelineState != nullptr)
60 Возвращает PipelineState
```

<a id="sym-1168502"></a>

## FMetalGraphicsPipelineState::~FMetalGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 22 · prototype

```
FMetalGraphicsPipelineState::~FMetalGraphicsPipelineState()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168500)

<a id="sym-1168503"></a>

## FMetalGraphicsPipelineState::GetShader

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 24 · function

```
FRHIGraphicsShader * FMetalGraphicsPipelineState::GetShader(EShaderFrequency Frequency) const
```

AST · строки 24–54

```
26 Выбор ветви — switch (Frequency)
28   Ветка SF_Vertex
28     Возвращает VertexShader
29   Ветка SF_Pixel
29     Возвращает PixelShader
31   Ветка SF_Geometry
32   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
33     Возвращает GeometryShader
34     Ветка препроцессора — #else
35       Возвращает nullptr
38   Ветка SF_Mesh
39   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
40     Возвращает MeshShader
41     Ветка препроцессора — #else
42       Возвращает nullptr
45   Ветка SF_Amplification
46   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
47     Возвращает AmplificationShader
48     Ветка препроцессора — #else
49       Возвращает nullptr
52   Ветка default
52     Возвращает nullptr
```

<a id="sym-1168504"></a>

## FMetalGraphicsPipelineState::GetPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 56 · prototype

```
FMetalShaderPipelinePtr FMetalGraphicsPipelineState::GetPipeline()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168501)

<a id="sym-1168505"></a>

## FMetalGraphicsPipelineState::GetPrimitiveType

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 76 · function

```
EPrimitiveType FMetalGraphicsPipelineState::GetPrimitiveType()
```

AST · строки 76–79

```
78 Возвращает Initializer.PrimitiveType
```

<a id="sym-1168506"></a>

## FMetalGraphicsPipelineState::GetDepthBounds

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 81 · function

```
bool FMetalGraphicsPipelineState::GetDepthBounds() const
```

AST · строки 81–84

```
83 Возвращает Initializer.bDepthBounds
```

<a id="sym-1168507"></a>

## FMetalGraphicsPipelineState::FMetalGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 92 · prototype

```
FMetalGraphicsPipelineState::FMetalGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Init)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168498)

Комментарий исходника

```
This can only be created through the RHI to make sure Compile() is called.
```

<a id="sym-1168508"></a>

## FMetalGraphicsPipelineState::Compile

Source/Runtime/Apple/MetalRHI/Private/MetalGraphicsPipelineState.h, строка 95 · prototype

```
bool FMetalGraphicsPipelineState::Compile()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168499)

Комментарий исходника

```
Compiles the underlying gpu pipeline objects. This must be called before usage.
```

<a id="sym-1168509"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 16 · function

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor()
```

AST · строки 16–20

```
17 Инициализирует — : VertexDescHash(0)
18 Пустое тело функции.
```

<a id="sym-1168510"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 23 · function

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor(IRVersionedInputLayoutDescriptor & Desc,uint32 Hash)
```

AST · строки 23–29

```
24 Инициализирует — : VertexDescHash(Hash) , IRVertexDesc(Desc) , bUsesIRVertexDesc(true)
27 Пустое тело функции.
```

<a id="sym-1168511"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 32 · function

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor(MTLVertexDescriptorPtr Desc,uint32 Hash)
```

AST · строки 32–37

```
33 Инициализирует — : VertexDescHash(Hash) , VertexDesc(Desc)
35 Пустое тело функции.
```

<a id="sym-1168512"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 39 · function

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor(FMetalHashedVertexDescriptor const & Other)
```

AST с фрагментами · строки 39–43

```
40 Инициализирует — : VertexDescHash(0)
42 Фрагмент с неоднозначным синтаксисом — operator=(Other)
42 Операция — ;
```

<a id="sym-1168513"></a>

## FMetalHashedVertexDescriptor::~FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 45 · function

```
FMetalHashedVertexDescriptor::~FMetalHashedVertexDescriptor()
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-1168514"></a>

## FMetalHashedVertexDescriptor::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 50 · function

```
FMetalHashedVertexDescriptor & FMetalHashedVertexDescriptor::operator =(FMetalHashedVertexDescriptor const & Other)
```

Границы Ctags · строки 50–61

```
52 Если (this != &Other)
54   Записывает в VertexDescHash значение Other.VertexDescHash
55   Записывает в VertexDesc значение Other.VertexDesc
56   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
57     Записывает в IRVertexDesc значение Other.IRVertexDesc
60 Возвращает *this
```

<a id="sym-1168515"></a>

## FMetalHashedVertexDescriptor::operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.cpp, строка 63 · function

```
bool FMetalHashedVertexDescriptor::operator ==(FMetalHashedVertexDescriptor const & Other) const
```

AST с фрагментами · строки 63–138

```
65 Объявляет — bool bEqual = false;
67 Если (this != &Other)
69   Если (VertexDescHash == Other.VertexDescHash)
71     Записывает в bEqual значение true
73     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
74       Если (bUsesIRVertexDesc)
76         Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.numElements == Other.IRVertexDesc.desc_1_0.numElements)
78         Если (bEqual)
80           Цикл — for (uint32 ElementIdx = 0; ElementIdx < IRVertexDesc.desc_1_0.numElements; ElementIdx++)
82             Обновляет bEqual операцией &= с (FCStringAnsi::Strcmp(IRVertexDesc.desc_1_0.semanticNames[ElementIdx], Other.IRVertexDesc.desc_1_0.semanticNames[ElementIdx]) == 0)
83             Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].format == Other.IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].format)
84             Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].alignedByteOffset == Other.IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].alignedByteOffset)
85             Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].inputSlot == Other.IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].inputSlot)
86             Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].inputSlotClass == Other.IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].inputSlotClass)
87             Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].instanceDataStepRate == Other.IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].instanceDataStepRate)
88             Обновляет bEqual операцией &= с (IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].semanticIndex == Other.IRVertexDesc.desc_1_0.inputElementDescs[ElementIdx].semanticIndex)
92       Фрагмент с неоднозначным синтаксисом — else
94     Если (VertexDesc != Other.VertexDesc)
96       Объявляет — MTL::VertexBufferLayoutDescriptorArray* Layouts = VertexDesc->layouts();
97       Объявляет — MTL::VertexAttributeDescriptorArray* Attributes = VertexDesc->attributes();
99       Объявляет — MTL::VertexBufferLayoutDescriptorArray* OtherLayouts = Other.VertexDesc->layouts();
100       Объявляет — MTL::VertexAttributeDescriptorArray* OtherAttributes = Other.VertexDesc->attributes();
101       Вызывает check(Layouts && Attributes && OtherLayouts && OtherAttributes)
103       Цикл — for (uint32 i = 0; bEqual && i < MaxVertexElementCount; i++)
105         Объявляет — MTL::VertexBufferLayoutDescriptor* LayoutDesc = Layouts->object(i);
106         Объявляет — MTL::VertexBufferLayoutDescriptor* OtherLayoutDesc = OtherLayouts->object(i);
108         Обновляет bEqual операцией &= с ((LayoutDesc != nullptr) == (OtherLayoutDesc != nullptr))
110         Если (LayoutDesc && OtherLayoutDesc)
112           Обновляет bEqual операцией &= с (LayoutDesc->stride() == OtherLayoutDesc->stride())
113           Обновляет bEqual операцией &= с (LayoutDesc->stepFunction() == OtherLayoutDesc->stepFunction())
114           Обновляет bEqual операцией &= с (LayoutDesc->stepRate() == OtherLayoutDesc->stepRate())
117         Объявляет — MTL::VertexAttributeDescriptor* AttrDesc = Attributes->object(i);
118         Объявляет — MTL::VertexAttributeDescriptor* OtherAttrDesc = OtherAttributes->object(i);
120         Обновляет bEqual операцией &= с ((AttrDesc != nullptr) == (OtherAttrDesc != nullptr))
122         Если (AttrDesc && OtherAttrDesc)
124           Обновляет bEqual операцией &= с (AttrDesc->format() == OtherAttrDesc->format())
125           Обновляет bEqual операцией &= с (AttrDesc->offset() == OtherAttrDesc->offset())
126           Обновляет bEqual операцией &= с (AttrDesc->bufferIndex() == OtherAttrDesc->bufferIndex())
132 Иначе
134   Записывает в bEqual значение true
137 Возвращает bEqual
```

<a id="sym-1168516"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 27 · prototype

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor(IRVersionedInputLayoutDescriptor & Desc,uint32 Hash)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168510)

<a id="sym-1168517"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 32 · prototype

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168509)

<a id="sym-1168518"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 34 · prototype

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor(MTLVertexDescriptorPtr Desc,uint32 Hash)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168511)

<a id="sym-1168519"></a>

## FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 35 · prototype

```
FMetalHashedVertexDescriptor::FMetalHashedVertexDescriptor(FMetalHashedVertexDescriptor const & Other)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168512)

<a id="sym-1168520"></a>

## FMetalHashedVertexDescriptor::~FMetalHashedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 36 · prototype

```
FMetalHashedVertexDescriptor::~FMetalHashedVertexDescriptor()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168513)

<a id="sym-1168521"></a>

## FMetalHashedVertexDescriptor::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 38 · prototype

```
FMetalHashedVertexDescriptor & FMetalHashedVertexDescriptor::operator =(FMetalHashedVertexDescriptor const & Other)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168514)

<a id="sym-1168522"></a>

## FMetalHashedVertexDescriptor::operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 39 · prototype

```
bool FMetalHashedVertexDescriptor::operator ==(FMetalHashedVertexDescriptor const & Other) const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168515)

<a id="sym-1168523"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Private/MetalHashedVertexDescriptor.h, строка 41 · function

```
uint32 GetTypeHash(FMetalHashedVertexDescriptor const & Hash)
```

AST · строки 41–44

```
43 Возвращает Hash.VertexDescHash
```

<a id="sym-1168524"></a>

## MetalLLM::Initialise

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 42 · function

```
void MetalLLM::Initialise()
```

AST · строки 42–53

```
44 Объявляет — int32 TagCount = sizeof(ELLMTagNamesMetal) / sizeof(FLLMTagInfoMetal);
46 Цикл — for (int32 Index = 0; Index < TagCount; ++Index)
48   Объявляет — int32 Tag = (int32)ELLMTagApple::AppleMetalTagsStart + Index;
49   Объявляет — const FLLMTagInfoMetal& TagInfo = ELLMTagNamesMetal[Index];
51   Вызывает FLowLevelMemTracker::Get().RegisterPlatformTag(Tag, TagInfo.Name, TagInfo.StatName, TagInfo.SummaryStatName)
```

<a id="sym-1168525"></a>

## FromSRGBFormat

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 78 · function

```
@end MTL::PixelFormat FromSRGBFormat(MTL::PixelFormat Format)
```

AST · строки 78–135

```
80 Объявляет — MTL::PixelFormat MTLFormat = Format;
82 Выбор ветви — switch (Format)
84   Ветка MTL::PixelFormatRGBA8Unorm_sRGB
85     Записывает в MTLFormat значение MTL::PixelFormatRGBA8Unorm
86     Выходит из ближайшего цикла или switch — break;
87   Ветка MTL::PixelFormatBGRA8Unorm_sRGB
88     Записывает в MTLFormat значение MTL::PixelFormatBGRA8Unorm
89     Выходит из ближайшего цикла или switch — break;
90   Ветка препроцессора — #if PLATFORM_MAC
91     Ветка MTL::PixelFormatBC1_RGBA_sRGB
92       Записывает в MTLFormat значение MTL::PixelFormatBC1_RGBA
93       Выходит из ближайшего цикла или switch — break;
94     Ветка MTL::PixelFormatBC2_RGBA_sRGB
95       Записывает в MTLFormat значение MTL::PixelFormatBC2_RGBA
96       Выходит из ближайшего цикла или switch — break;
97     Ветка MTL::PixelFormatBC3_RGBA_sRGB
98       Записывает в MTLFormat значение MTL::PixelFormatBC3_RGBA
99       Выходит из ближайшего цикла или switch — break;
100     Ветка MTL::PixelFormatBC7_RGBAUnorm_sRGB
101       Записывает в MTLFormat значение MTL::PixelFormatBC7_RGBAUnorm
102       Выходит из ближайшего цикла или switch — break;
104   Ветка препроцессора — #if PLATFORM_IOS
105     Ветка MTL::PixelFormatR8Unorm_sRGB
106       Записывает в MTLFormat значение MTL::PixelFormatR8Unorm
107       Выходит из ближайшего цикла или switch — break;
108     Ветка MTL::PixelFormatPVRTC_RGBA_2BPP_sRGB
109       Записывает в MTLFormat значение MTL::PixelFormatPVRTC_RGBA_2BPP
110       Выходит из ближайшего цикла или switch — break;
111     Ветка MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB
112       Записывает в MTLFormat значение MTL::PixelFormatPVRTC_RGBA_4BPP
113       Выходит из ближайшего цикла или switch — break;
114     Ветка MTL::PixelFormatASTC_4x4_sRGB
115       Записывает в MTLFormat значение MTL::PixelFormatASTC_4x4_LDR
116       Выходит из ближайшего цикла или switch — break;
117     Ветка MTL::PixelFormatASTC_6x6_sRGB
118       Записывает в MTLFormat значение MTL::PixelFormatASTC_6x6_LDR
119       Выходит из ближайшего цикла или switch — break;
120     Ветка MTL::PixelFormatASTC_8x8_sRGB
121       Записывает в MTLFormat значение MTL::PixelFormatASTC_8x8_LDR
122       Выходит из ближайшего цикла или switch — break;
123     Ветка MTL::PixelFormatASTC_10x10_sRGB
124       Записывает в MTLFormat значение MTL::PixelFormatASTC_10x10_LDR
125       Выходит из ближайшего цикла или switch — break;
126     Ветка MTL::PixelFormatASTC_12x12_sRGB
127       Записывает в MTLFormat значение MTL::PixelFormatASTC_12x12_LDR
128       Выходит из ближайшего цикла или switch — break;
130   Ветка default
131     Выходит из ближайшего цикла или switch — break;
134 Возвращает MTLFormat
```

<a id="sym-1168526"></a>

## MetalToRHIPixelFormat

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 137 · function

```
EPixelFormat MetalToRHIPixelFormat(MTL::PixelFormat Format)
```

AST · строки 137–149

```
139 Записывает в Format значение FromSRGBFormat(Format)
140 Цикл — for (uint32 i = 0; i < PF_MAX; i++)
142   Если ((MTL::PixelFormat)GPixelFormats[i].PlatformFormat == Format)
144     Возвращает (EPixelFormat)i
147 Вызывает check(false)
148 Возвращает PF_MAX
```

<a id="sym-1168527"></a>

## MetalLLM::LogAllocTexture

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 151 · function

```
void MetalLLM::LogAllocTexture(MTL::Texture * Texture)
```

AST с фрагментами · строки 151–175

```
153 Объявляет — uint64 Size = Texture->allocatedSize();
154 Объявляет — void* Ptr = (void*)Texture;
156 Ветка препроцессора — #if PLATFORM_IOS
157   Объявляет — bool bMemoryless = (Texture->storageMode() == MTL::StorageModeMemoryless);
158   Если (!bMemoryless)
158     Операция — 
161 Вызывает INC_MEMORY_STAT_BY(STAT_MetalTextureMemory, Size)
163 Вызывает INC_DWORD_STAT(STAT_MetalTextureCount)
165 Если (Texture->usage() & MTL::TextureUsageRenderTarget)
167   Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::RenderTargets)
168   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size, ELLMTag::Untagged, ELLMAllocType::System))
170 Иначе
172   Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::Textures)
173   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size, ELLMTag::Untagged, ELLMAllocType::System))
```

<a id="sym-1168528"></a>

## MetalLLM::LogFreeTexture

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 177 · function

```
void MetalLLM::LogFreeTexture(MTL::Texture * Texture)
```

AST с фрагментами · строки 177–201

```
179 Объявляет — uint64 Size = Texture->allocatedSize();
180 Объявляет — void* Ptr = (void*)Texture;
182 Ветка препроцессора — #if PLATFORM_IOS
183   Объявляет — bool bMemoryless = (Texture->storageMode() == MTL::StorageModeMemoryless);
184   Если (!bMemoryless)
184     Операция — 
187 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalTextureMemory, Size)
189 Вызывает DEC_DWORD_STAT(STAT_MetalTextureCount)
191 Если (Texture->usage() & MTL::TextureUsageRenderTarget)
193   Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::RenderTargets)
194   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr, ELLMAllocType::System))
196 Иначе
198   Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::Textures)
199   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr, ELLMAllocType::System))
```

<a id="sym-1168529"></a>

## MetalLLM::LogAllocBufferNative

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 203 · function

```
void MetalLLM::LogAllocBufferNative(MTL::Buffer * Buffer)
```

AST · строки 203–213

```
205 Объявляет — void* Ptr = (void*)Buffer;
206 Объявляет — uint64 Size = Buffer->length();
208 Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::Buffers)
209 Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferMemory, Size)
210 Вызывает INC_DWORD_STAT(STAT_MetalBufferCount)
212 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size, ELLMTag::Untagged, ELLMAllocType::System))
```

<a id="sym-1168530"></a>

## MetalLLM::LogFreeBufferNative

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 215 · function

```
void MetalLLM::LogFreeBufferNative(MTL::Buffer * Buffer)
```

AST · строки 215–225

```
217 Объявляет — void* Ptr = (void*)Buffer;
218 Объявляет — uint64 Size = Buffer->length();
220 Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::Buffers)
221 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferMemory, Size)
222 Вызывает DEC_DWORD_STAT(STAT_MetalBufferCount)
224 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr, ELLMAllocType::System))
```

<a id="sym-1168531"></a>

## MetalLLM::LogAllocHeap

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 227 · function

```
void MetalLLM::LogAllocHeap(MTL::Heap * Heap)
```

AST с фрагментами · строки 227–252

```
229 Объявляет — void* Ptr = (void*)Heap;
230 Объявляет — uint64 Size = Heap->size();
232 Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapMemory, Size)
233 Вызывает INC_DWORD_STAT(STAT_MetalHeapCount)
235 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size, ELLMTag::Untagged, ELLMAllocType::System))
238 Вызывает LLM_SCOPED_PAUSE_TRACKING(ELLMAllocType::System)
240 Вызывает objc_setAssociatedObject((__bridge id<MTLHeap>)Heap, (void*)&MetalLLM::LogAllocHeap, [[[FMetalDeallocHandler alloc] initWithBlock:^{ LLM_SCOPE_METAL(ELLMTagMetal::Heaps); LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::Heaps); LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr, ELLMAllocType::System)); DEC_MEMORY_STAT_BY(STAT_MetalHeapMemory, Size); DEC_DWORD_STAT(STAT_MetalHeapCount); }] autorelease], OBJC_ASSOCIATION_RETAIN)
```

<a id="sym-1168532"></a>

## MetalLLM::LogAliasTexture

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 254 · function

```
void MetalLLM::LogAliasTexture(MTL::Texture * Texture)
```

AST с фрагментами · строки 254–257

```
256 Вызывает objc_setAssociatedObject((__bridge id<MTLTexture>)Texture, (void*)&MetalLLM::LogAllocTexture, nullptr, OBJC_ASSOCIATION_RETAIN)
```

<a id="sym-1168533"></a>

## MetalBufferStats::UpdateBufferStats

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 259 · function

```
void MetalBufferStats::UpdateBufferStats(const FRHIBufferDesc & BufferDesc,int64 BufferSize,bool bAllocating)
```

Передаёт управление UE::RHICore::UpdateGlobalBufferStats с аргументами BufferDesc, BufferSize, bAllocating. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает UE::RHICore::UpdateGlobalBufferStats(BufferDesc, BufferSize, bAllocating)
```

<a id="sym-1168534"></a>

## MetalBufferStats::UpdateUniformBufferStats

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.cpp, строка 264 · function

```
void MetalBufferStats::UpdateUniformBufferStats(int64 BufferSize,bool bAllocating)
```

Передаёт управление UE::RHICore::UpdateGlobalUniformBufferStats с аргументами BufferSize, bAllocating. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает UE::RHICore::UpdateGlobalUniformBufferStats(BufferSize, bAllocating)
```

<a id="sym-1168535"></a>

## MetalLLM::Initialise

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 42 · prototype

```
void MetalLLM::Initialise()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168524)

<a id="sym-1168536"></a>

## MetalLLM::LogAllocTexture

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 56 · prototype

```
void MetalLLM::LogAllocTexture(MTL::Texture * Texture)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168527)

<a id="sym-1168537"></a>

## MetalLLM::LogFreeTexture

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 57 · prototype

```
void MetalLLM::LogFreeTexture(MTL::Texture * Texture)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168528)

<a id="sym-1168538"></a>

## MetalLLM::LogAllocBufferNative

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 58 · prototype

```
void MetalLLM::LogAllocBufferNative(MTL::Buffer * Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168529)

<a id="sym-1168539"></a>

## MetalLLM::LogFreeBufferNative

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 59 · prototype

```
void MetalLLM::LogFreeBufferNative(MTL::Buffer * Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168530)

<a id="sym-1168540"></a>

## MetalLLM::LogAllocHeap

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 60 · prototype

```
void MetalLLM::LogAllocHeap(MTL::Heap * Heap)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168531)

<a id="sym-1168541"></a>

## MetalLLM::LogAliasTexture

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 62 · prototype

```
void MetalLLM::LogAliasTexture(MTL::Texture * Texture)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168532)

<a id="sym-1168542"></a>

## MetalBufferStats::UpdateBufferStats

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 67 · prototype

```
void MetalBufferStats::UpdateBufferStats(const FRHIBufferDesc & BufferDesc,int64 BufferSize,bool bAllocating)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168533)

<a id="sym-1168543"></a>

## MetalBufferStats::UpdateUniformBufferStats

Source/Runtime/Apple/MetalRHI/Private/MetalLLM.h, строка 68 · prototype

```
void MetalBufferStats::UpdateUniformBufferStats(int64 BufferSize,bool bAllocating)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168534)

<a id="sym-1168544"></a>

## RoundUpNearestEven

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 57 · function

```
float RoundUpNearestEven(const float f)
```

AST · строки 57–62

```
59 Объявляет — const float ret = FMath::CeilToFloat(f);
60 Объявляет — const float isOdd = (float)(((int)ret) & 1);
61 Возвращает ret + isOdd
```

<a id="sym-1168545"></a>

## FMetalGraphicsPipelineKey::SetHashValue

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 76 · function

```
void FMetalGraphicsPipelineKey::SetHashValue(uint32 Offset,uint32 NumBits,Type Value)
```

AST · строки 76–89

```
78 Если (Offset < Offset_BlendStateEnd)
80   Объявляет — uint64 BitMask = ((((uint64)1ULL) << NumBits) - 1) << Offset;
81   Записывает в RenderPipelineHash.RasterBits значение (RenderPipelineHash.RasterBits & ~BitMask) | (((uint64)Value << Offset) & BitMask)
83 Иначе
85   Обновляет Offset операцией -= с Offset_RenderTargetFormat0
86   Объявляет — uint64 BitMask = ((((uint64)1ULL) << NumBits) - 1) << Offset;
87   Записывает в RenderPipelineHash.TargetBits значение (RenderPipelineHash.TargetBits & ~BitMask) | (((uint64)Value << Offset) & BitMask)
```

<a id="sym-1168546"></a>

## FMetalGraphicsPipelineKey::operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 91 · function

```
bool FMetalGraphicsPipelineKey::operator ==(FMetalGraphicsPipelineKey const & Other) const
```

AST с фрагментами · строки 91–101

```
93 Возвращает (RenderPipelineHash == Other.RenderPipelineHash && VertexDescriptorHash == Other.VertexDescriptorHash && VertexFunction == Other.VertexFunction #if PLATFORM_SUPPORTS_MESH_SHADERS && MeshFunction == Other.MeshFunction && AmplificationFunction == Other.AmplificationFunction #endif && PixelFunction == Other.PixelFunction)
```

<a id="sym-1168547"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 103 · function

```
uint32 GetTypeHash(FMetalGraphicsPipelineKey const & Key)
```

AST · строки 103–113

```
105 Объявляет — uint32 H = FCrc::MemCrc32(&Key.RenderPipelineHash, sizeof(Key.RenderPipelineHash), GetTypeHash(Key.VertexDescriptorHash));
106 Записывает в H значение FCrc::MemCrc32(&Key.VertexFunction.Hash, sizeof(Key.VertexFunction.Hash), H)
107 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
108   Записывает в H значение FCrc::MemCrc32(&Key.MeshFunction.Hash, sizeof(Key.MeshFunction.Hash), H)
109   Записывает в H значение FCrc::MemCrc32(&Key.AmplificationFunction.Hash, sizeof(Key.AmplificationFunction.Hash), H)
111 Записывает в H значение FCrc::MemCrc32(&Key.PixelFunction.Hash, sizeof(Key.PixelFunction.Hash), H)
112 Возвращает H
```

<a id="sym-1168548"></a>

## InitMetalGraphicsPipelineKey

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 115 · function

```
void InitMetalGraphicsPipelineKey(FMetalDevice & Device,FMetalGraphicsPipelineKey & Key,const FGraphicsPipelineStateInitializer & Init)
```

AST с фрагментами · строки 115–216

```
118 Объявляет — uint32 const NumActiveTargets = Init.ComputeNumValidRenderTargets();
119 Вызывает check(NumActiveTargets <= MaxSimultaneousRenderTargets)
121 Объявляет — FMetalBlendState* BlendState = (FMetalBlendState*)Init.BlendState;
123 Вызывает FMemory::Memzero(Key.RenderPipelineHash)
125 Объявляет — bool bHasActiveTargets = false;
126 Цикл — for (uint32 i = 0; i < NumActiveTargets; i++)
128   Объявляет — EPixelFormat TargetFormat = (EPixelFormat)Init.RenderTargetFormats[i];
130   Если (TargetFormat == PF_Unknown)
131     Переходит к следующей итерации — continue;
133   Объявляет — MTL::PixelFormat MetalFormat = UEToMetalFormat(Device, TargetFormat, EnumHasAnyFlags(Init.RenderTargetFlags[i], TexCreate_SRGB));
135   Объявляет — uint8 FormatKey = GetMetalPixelFormatKey(MetalFormat);
136   Вызывает Key.SetHashValue(RTBitOffsets[i], NumBits_RenderTargetFormat, FormatKey)
137   Вызывает Key.SetHashValue(BlendBitOffsets[i], NumBits_BlendState, BlendState->RenderTargetStates[i].BlendStateKey)
139   Обновляет bHasActiveTargets операцией |= с true
142 Объявляет — uint8 DepthFormatKey = 0;
143 Выбор ветви — switch(Init.DepthStencilTargetFormat)
145   Ветка PF_DepthStencil
147     Объявляет — MTL::PixelFormat MetalFormat = (MTL::PixelFormat)GPixelFormats[PF_DepthStencil].PlatformFormat;
148     Если (Init.DepthTargetLoadAction != ERenderTargetLoadAction::ENoAction || Init.DepthTargetStoreAction != ERenderTargetStoreAction::ENoAction)
150       Записывает в DepthFormatKey значение GetMetalPixelFormatKey(MetalFormat)
152     Обновляет bHasActiveTargets операцией |= с true
153     Выходит из ближайшего цикла или switch — break;
155   Ветка PF_ShadowDepth
157     Записывает в DepthFormatKey значение GetMetalPixelFormatKey((MTL::PixelFormat)GPixelFormats[PF_ShadowDepth].PlatformFormat)
158     Обновляет bHasActiveTargets операцией |= с true
159     Выходит из ближайшего цикла или switch — break;
161   Ветка default
163     Выходит из ближайшего цикла или switch — break;
169 Объявляет — FMetalPixelShader* PixelShader = (FMetalPixelShader*)Init.BoundShaderState.PixelShaderRHI;
170 Если ( PixelShader && ( ( PixelShader->Bindings.InOutMask.IsFieldEnabled(CrossCompiler::FShaderBindingInOutMask::DepthStencilMaskIndex) && DepthFormatKey == 0 ) || (bHasActiveTargets == false && PixelShader->Bindings.NumUAVs > 0) ) )
172   Объявляет — MTL::PixelFormat MetalFormat = (MTL::PixelFormat)GPixelFormats[PF_DepthStencil].PlatformFormat;
173   Записывает в DepthFormatKey значение GetMetalPixelFormatKey(MetalFormat)
176 Вызывает Key.SetHashValue(Offset_DepthFormat, NumBits_DepthFormat, DepthFormatKey)
178 Вызывает Key.SetHashValue(Offset_SampleCount, NumBits_SampleCount, Init.NumSamples)
180 Вызывает Key.SetHashValue(Offset_AlphaToCoverage, NumBits_AlphaToCoverage, Init.NumSamples > 1 && BlendState->bUseAlphaToCoverage ? 1 : 0)
182 Вызывает Key.SetHashValue(Offset_PrimitiveTopology, NumBits_PrimitiveTopology, TranslatePrimitiveTopology(Init.PrimitiveType))
184 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
185   Объявляет — FMetalMeshShader* MeshShader = (FMetalMeshShader*)Init.BoundShaderState.GetMeshShader();
186   Объявляет — FMetalGeometryShader* GeometryShader = (FMetalGeometryShader*)Init.BoundShaderState.GetGeometryShader();
187   Если (MeshShader)
189     Записывает в Key.MeshFunction значение MeshShader->GetHash()
190     Объявляет — FMetalAmplificationShader* AmplificationShader = (FMetalAmplificationShader*)Init.BoundShaderState.GetAmplificationShader();
191     Если (AmplificationShader)
193       Записывает в Key.AmplificationFunction значение AmplificationShader->GetHash()
196   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
197     Вложенное определение — else if (GeometryShader)
202   Операция — else
205 Объявляет — FMetalVertexDeclaration* VertexDecl = (FMetalVertexDeclaration*)Init.BoundShaderState.VertexDeclarationRHI;
206 Записывает в Key.VertexDescriptorHash значение VertexDecl->Layout
208 Объявляет — FMetalVertexShader* VertexShader = (FMetalVertexShader*)Init.BoundShaderState.VertexShaderRHI;
209 Записывает в Key.VertexFunction значение VertexShader->GetHash()
212 Если (PixelShader)
214   Записывает в Key.PixelFunction значение PixelShader->GetHash()
```

<a id="sym-1168549"></a>

## CreateMTLRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 219 · prototype

```
FMetalShaderPipelinePtr CreateMTLRenderPipeline(FMetalDevice & Device,bool const bSync,FMetalGraphicsPipelineKey const & Key,const FGraphicsPipelineStateInitializer & Init,FMetalGraphicsPipelineState const * State)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168569)

<a id="sym-1168550"></a>

## FMetalShaderPipelineCache::FMetalShaderPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 225 · function

```
FMetalShaderPipelineCache::FMetalShaderPipelineCache(FMetalDevice & InDevice)
```

AST · строки 225–226

```
225 Инициализирует — : Device(InDevice)
226 Пустое тело функции.
```

<a id="sym-1168551"></a>

## FMetalShaderPipelineCache::Create

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 228 · function

```
void FMetalShaderPipelineCache::Create(FMetalDevice & Device)
```

AST · строки 228–231

```
230 Записывает в Self значение new FMetalShaderPipelineCache(Device)
```

<a id="sym-1168552"></a>

## FMetalShaderPipelineCache::Get

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 233 · function

```
FMetalShaderPipelineCache & FMetalShaderPipelineCache::Get()
```

Границы Ctags · строки 233–237

```
235 Вызывает check(Self)
236 Возвращает *Self
```

<a id="sym-1168553"></a>

## FMetalShaderPipelineCache::GetRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 239 · function

```
FMetalShaderPipelinePtr FMetalShaderPipelineCache::GetRenderPipeline(bool const bSync,FMetalGraphicsPipelineState const * State,const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 239–329

```
241 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalPipelineStateTime)
243 Объявляет — FMetalGraphicsPipelineKey Key;
244 Вызывает InitMetalGraphicsPipelineKey(Device, Key, Init)
246 Объявляет — FMetalShaderPipelinePtr Desc = nullptr;
248 Если (GMetalCacheShaderPipelines != 2)
251   Вызывает PipelineMutex.ReadLock()
254   Записывает в Desc значение Pipelines.FindRef(Key)
256   Вызывает PipelineMutex.ReadUnlock()
258   Если (Desc == nullptr)
261     Вызывает EventsMutex.ReadLock()
264     Объявляет — TSharedPtr<FPThreadEvent, ESPMode::ThreadSafe> Event = PipelineEvents.FindRef(Key);
266     Вызывает EventsMutex.ReadUnlock()
268     Объявляет — bool bCompile = false;
269     Если (!Event.IsValid())
272       Вызывает EventsMutex.WriteLock()
274       Записывает в Event значение PipelineEvents.FindRef(Key)
275       Если (!Event.IsValid())
277         Записывает в Event значение PipelineEvents.Add(Key, MakeShareable(new FPThreadEvent()))
278         Вызывает Event->Create(true)
279         Записывает в bCompile значение true
281       Вызывает check(Event.IsValid())
283       Вызывает EventsMutex.WriteUnlock()
286     Если (bCompile)
288       Объявляет — const double CompilationStartTime = FPlatformTime::Seconds();
289       Записывает в Desc значение CreateMTLRenderPipeline(Device, bSync, Key, Init, State)
290       Объявляет — const float CompilationDuration = static_cast<float>(FPlatformTime::Seconds() - CompilationStartTime);
292       Вызывает AccumulatePSOMetrics(CompilationDuration)
295       Если (Desc != nullptr)
297         Вызывает PipelineMutex.WriteLock()
299         Вызывает Pipelines.Add(Key, Desc)
300         Вызывает ReverseLookup.Add(Desc, Key)
302         Вызывает PipelineMutex.WriteUnlock()
305       Вызывает EventsMutex.WriteLock()
307       Вызывает Event->Trigger()
308       Вызывает PipelineEvents.Remove(Key)
310       Вызывает EventsMutex.WriteUnlock()
312     Иначе
314       Вызывает check(Event.IsValid())
315       Вызывает Event->Wait()
317       Вызывает PipelineMutex.ReadLock()
318       Записывает в Desc значение Pipelines.FindRef(Key)
319       Вызывает PipelineMutex.ReadUnlock()
320       Вызывает check(Desc)
324 Иначе
326   Записывает в Desc значение CreateMTLRenderPipeline(Device, bSync, Key, Init, State)
328 Возвращает Desc
```

<a id="sym-1168554"></a>

## FMetalShaderPipelineCache::ReleaseRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 331 · function

```
void FMetalShaderPipelineCache::ReleaseRenderPipeline(FMetalShaderPipelinePtr Pipeline)
```

AST · строки 331–338

```
334 Если (GMetalCacheShaderPipelines == 0)
336   Вызывает FMetalShaderPipelineCache::Get().RemoveRenderPipeline(Pipeline)
```

<a id="sym-1168555"></a>

## FMetalShaderPipelineCache::RemoveRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 340 · function

```
void FMetalShaderPipelineCache::RemoveRenderPipeline(FMetalShaderPipelinePtr Pipeline)
```

AST · строки 340–353

```
342 Вызывает check (GMetalCacheShaderPipelines == 0)
344 Объявляет — FRWScopeLock Lock(PipelineMutex, SLT_Write);
345 Объявляет — FMetalGraphicsPipelineKey* Desc = ReverseLookup.Find(Pipeline);
347 Если (Desc)
349   Вызывает Pipelines.Remove(*Desc)
350   Вызывает ReverseLookup.Remove(Pipeline)
```

<a id="sym-1168556"></a>

## FMetalShaderPipelineCache::Destroy

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 355 · function

```
void FMetalShaderPipelineCache::Destroy()
```

AST · строки 355–362

```
357 Объявляет — FRWScopeLock Lock(PipelineMutex, SLT_Write);
359 Вызывает Pipelines.Empty()
360 Вызывает ReverseLookup.Empty()
361 Вызывает PipelineEvents.Empty()
```

<a id="sym-1168557"></a>

## ShutdownPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 377 · function

```
void ShutdownPipelineCache()
```

AST · строки 377–381

```
379 Вызывает FMetalShaderPipelineCache::Get().Destroy()
380 Операция — delete &FMetalShaderPipelineCache::Get()
```

<a id="sym-1168558"></a>

## FMetalShaderPipeline::~FMetalShaderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 383 · function

```
FMetalShaderPipeline::~FMetalShaderPipeline()
```

AST · строки 383–405

```
385 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
386   Если (VertexSource)
388     Вызывает VertexSource->release()
389     Записывает в VertexSource значение nullptr
392   Если (FragmentSource)
394     Вызывает FragmentSource->release()
395     Записывает в FragmentSource значение nullptr
398   Если (ComputeSource)
400     Вызывает ComputeSource->release()
401     Записывает в ComputeSource значение nullptr
```

<a id="sym-1168559"></a>

## FMetalShaderPipeline::InitResourceMask

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 407 · function

```
void FMetalShaderPipeline::InitResourceMask(const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 407–419

```
409 Если (RenderPipelineReflection)
411   Вызывает InitResourceMask(EMetalShaderVertex, ResourceCast(Init.BoundShaderState.GetVertexShader())->SideTableBinding)
412   Вызывает InitResourceMask(EMetalShaderFragment, Init.BoundShaderState.GetPixelShader() ? ResourceCast(Init.BoundShaderState.GetPixelShader())->SideTableBinding : -1)
414   Если (Device.GetRuntimeDebuggingLevel() < EMetalDebugLevelValidation)
416     Вызывает RenderPipelineReflection.reset()
```

<a id="sym-1168560"></a>

## FMetalShaderPipeline::InitResourceMask

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 421 · function

```
void FMetalShaderPipeline::InitResourceMask(const FComputePipelineStateInitializer & Init)
```

AST · строки 421–432

```
423 Если (ComputePipelineReflection)
425   Вызывает InitResourceMask(EMetalShaderCompute, ResourceCast(Init.ComputeShader)->SideTableBinding)
427   Если (Device.GetRuntimeDebuggingLevel() < EMetalDebugLevelValidation)
429     Вызывает ComputePipelineReflection.reset()
```

<a id="sym-1168561"></a>

## FMetalShaderPipeline::InitResourceMask

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 434 · function

```
void FMetalShaderPipeline::InitResourceMask(EMetalShaderFrequency Frequency,uint8 SideTableBinding)
```

AST с фрагментами · строки 434–592

```
436 Если (@available(macOS 13.0, iOS 16.0, *))
438   Объявляет — NS::Array* Bindings = nullptr;
439   Выбор ветви — switch(Frequency)
441     Ветка EMetalShaderVertex
443       Вызывает check(RenderPipelineReflection)
444       Записывает в Bindings значение RenderPipelineReflection->vertexBindings()
445       Выходит из ближайшего цикла или switch — break;
447     Ветка EMetalShaderFragment
449       Вызывает check(RenderPipelineReflection)
450       Записывает в Bindings значение RenderPipelineReflection->fragmentBindings()
451       Выходит из ближайшего цикла или switch — break;
453     Ветка EMetalShaderCompute
455       Вызывает check(ComputePipelineReflection)
456       Записывает в Bindings значение ComputePipelineReflection->bindings()
457       Выходит из ближайшего цикла или switch — break;
459     Ветка default
460       Вызывает check(false)
461       Выходит из ближайшего цикла или switch — break;
464   Цикл — for (uint32 i = 0; i < Bindings->count(); i++)
466     Объявляет — MTL::Binding* Binding = (MTL::Binding*)Bindings->object(i);
467     Вызывает check(Binding)
469     Если (!Binding->used())
471       Переходит к следующей итерации — continue;
474     Выбор ветви — switch(Binding->type())
476       Ветка MTL::BindingTypeBuffer
478         Объявляет — MTL::BufferBinding* BufferBinding = (MTL::BufferBinding*)Binding;
479         Вызывает checkf(Binding->index() < ML_MaxBuffers, TEXT("Metal buffer index exceeded!"))
480         Если (NSStringToFString(Binding->name()) != TEXT("BufferSizes") && SideTableBinding != Binding->index())
482           Обновляет ResourceMask[Frequency].BufferMask операцией |= с (1 << Binding->index())
484           Если (BufferDataSizes[Frequency].Num() < 31)
485             Вызывает BufferDataSizes[Frequency].SetNumZeroed(31)
487           Записывает в BufferDataSizes[Frequency][Binding->index()] значение BufferBinding->bufferDataSize()
489         Выходит из ближайшего цикла или switch — break;
491       Ветка MTL::BindingTypeThreadgroupMemory
493         Выходит из ближайшего цикла или switch — break;
495       Ветка MTL::BindingTypeTexture
497         Объявляет — MTL::TextureBinding* TextureBinding = (MTL::TextureBinding*)Bindings->object(i);
498         Вызывает checkf(Binding->index() < ML_MaxTextures, TEXT("Metal texture index exceeded!"))
499         Обновляет ResourceMask[Frequency].TextureMask операцией |= с (FMetalTextureMask(1) << Binding->index())
500         Вызывает TextureTypes[Frequency].Add(Binding->index(), (uint8)TextureBinding->textureType())
501         Выходит из ближайшего цикла или switch — break;
503       Ветка MTL::BindingTypeSampler
505         Вызывает checkf(Binding->index() < ML_MaxSamplers, TEXT("Metal sampler index exceeded!"))
506         Обновляет ResourceMask[Frequency].SamplerMask операцией |= с (1 << Binding->index())
507         Выходит из ближайшего цикла или switch — break;
509       Ветка default
510         Вызывает check(false)
511         Выходит из ближайшего цикла или switch — break;
515 Иначе
517   Объявляет — NS::Array* Arguments = nullptr;
518   Выбор ветви — switch(Frequency)
520     Ветка EMetalShaderVertex
522       Вызывает check(RenderPipelineReflection)
523       Записывает в Arguments значение RenderPipelineReflection->vertexArguments()
524       Выходит из ближайшего цикла или switch — break;
526     Ветка EMetalShaderFragment
528       Вызывает check(RenderPipelineReflection)
529       Записывает в Arguments значение RenderPipelineReflection->fragmentArguments()
530       Выходит из ближайшего цикла или switch — break;
532     Ветка EMetalShaderCompute
534       Вызывает check(ComputePipelineReflection)
535       Записывает в Arguments значение ComputePipelineReflection->arguments()
536       Выходит из ближайшего цикла или switch — break;
538     Ветка default
539       Вызывает check(false)
540       Выходит из ближайшего цикла или switch — break;
543   Цикл — for (uint32 i = 0; i < Arguments->count(); i++)
545     Объявляет — MTL::Argument* Argument = (MTL::Argument*)Arguments->object(i);
546     Вызывает check(Argument)
548     Если (!Argument->active())
550       Переходит к следующей итерации — continue;
553     Выбор ветви — switch(Argument->type())
555       Ветка MTL::ArgumentTypeBuffer
557         Вызывает checkf(Argument->index() < ML_MaxBuffers, TEXT("Metal buffer index exceeded!"))
558         Если (NSStringToFString(Argument->name()) != TEXT("BufferSizes") && SideTableBinding != Argument->index())
560           Обновляет ResourceMask[Frequency].BufferMask операцией |= с (1 << Argument->index())
562           Если (BufferDataSizes[Frequency].Num() < 31)
563             Вызывает BufferDataSizes[Frequency].SetNumZeroed(31)
565           Записывает в BufferDataSizes[Frequency][Argument->index()] значение Argument->bufferDataSize()
567         Выходит из ближайшего цикла или switch — break;
569       Ветка MTL::ArgumentTypeThreadgroupMemory
571         Выходит из ближайшего цикла или switch — break;
573       Ветка MTL::ArgumentTypeTexture
575         Вызывает checkf(Argument->index() < ML_MaxTextures, TEXT("Metal texture index exceeded!"))
576         Обновляет ResourceMask[Frequency].TextureMask операцией |= с (FMetalTextureMask(1) << Argument->index())
577         Вызывает TextureTypes[Frequency].Add(Argument->index(), (uint8)Argument->textureType())
578         Выходит из ближайшего цикла или switch — break;
580       Ветка MTL::ArgumentTypeSampler
582         Вызывает checkf(Argument->index() < ML_MaxSamplers, TEXT("Metal sampler index exceeded!"))
583         Обновляет ResourceMask[Frequency].SamplerMask операцией |= с (1 << Argument->index())
584         Выходит из ближайшего цикла или switch — break;
586       Ветка default
587         Вызывает check(false)
588         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168562"></a>

## GetMaskedVertexDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 594 · function

```
MTLVertexDescriptorPtr GetMaskedVertexDescriptor(MTLVertexDescriptorPtr InputDesc,const CrossCompiler::FShaderBindingInOutMask & InOutMask)
```

AST · строки 594–625

```
596 Цикл — for (uint32 Attr = 0; Attr < MaxMetalStreams; Attr++)
598   Если (!InOutMask.IsFieldEnabled((int32)Attr) && InputDesc->attributes()->object(Attr) != nullptr)
600     Объявляет — MTLVertexDescriptorPtr Desc = NS::TransferPtr(InputDesc->copy());
601     Объявляет — CrossCompiler::FShaderBindingInOutMask BuffersUsed;
602     Цикл — for (int32 MetalStreamIndex = 0; MetalStreamIndex < MaxMetalStreams; ++MetalStreamIndex)
604       Если (!InOutMask.IsFieldEnabled(MetalStreamIndex))
606         Вызывает Desc->attributes()->setObject(nullptr, MetalStreamIndex)
608       Иначе
610         Вызывает BuffersUsed.EnableField(Desc->attributes()->object(MetalStreamIndex)->bufferIndex())
613     Цикл — for (int32 BufferIndex = 0; BufferIndex < ML_MaxBuffers; ++BufferIndex)
615       Если (!BuffersUsed.IsFieldEnabled(BufferIndex))
617         Вызывает Desc->layouts()->setObject(nullptr, BufferIndex)
620     Возвращает Desc
624 Возвращает InputDesc
```

<a id="sym-1168563"></a>

## ConfigureRenderPipelineDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 628 · function

```
bool ConfigureRenderPipelineDescriptor(FMetalDevice & Device,TDescriptorType * RenderPipelineDesc,FMetalGraphicsPipelineKey const & Key,const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 628–826

```
632 Объявляет — constexpr bool bIsRenderPipelineDesc = std::is_same_v<TDescriptorType, MTL::RenderPipelineDescriptor>;
634 Объявляет — FMetalPixelShader* PixelShader = (FMetalPixelShader*)Init.BoundShaderState.PixelShaderRHI;
635 Объявляет — FMetalVertexShader* VertexShader = Init.BoundShaderState.VertexShaderRHI ? (FMetalVertexShader*)Init.BoundShaderState.VertexShaderRHI : nullptr;
637 Объявляет — uint32 const NumActiveTargets = Init.ComputeNumValidRenderTargets();
638 Вызывает check(NumActiveTargets <= MaxSimultaneousRenderTargets)
639 Если (PixelShader)
641   Объявляет — const uint32 MaxNumActiveTargets = __builtin_popcount(PixelShader->Bindings.InOutMask.Bitmask & ((1u << CrossCompiler::FShaderBindingInOutMask::MaxIndex) - 1));
642   Вызывает UE_CLOG((NumActiveTargets < MaxNumActiveTargets), LogMetal, Verbose, TEXT("NumActiveTargets doesn't match pipeline's pixel shader output mask: %u, %hx"), NumActiveTargets, PixelShader->Bindings.InOutMask.Bitmask)
645 Ветка препроцессора — #if !UE_BUILD_SHIPPING
646   Объявляет — bool bEnableValidation = false;
647   Если (Device.IsShaderValidationEnabled())
649     Выбор ветви — switch((EMetalShaderValidationType)GMetalShaderValidationType)
651       Ветка EMetalShaderValidationType::All
652       Ветка EMetalShaderValidationType::RenderPipelineOnly
653         Записывает в bEnableValidation значение true
654         Выходит из ближайшего цикла или switch — break;
655       Ветка EMetalShaderValidationType::ShaderName
657         Если (PixelShader && FString(PixelShader->GetShaderName()).Contains(GMetalShaderValidationShaderName) || VertexShader && FString(VertexShader->GetShaderName()).Contains(GMetalShaderValidationShaderName))
660           Записывает в bEnableValidation значение true
663       Ветка EMetalShaderValidationType::ComputeOnly
664       Ветка default
665         Выходит из ближайшего цикла или switch — break;
668     Если (bEnableValidation)
670       Вызывает RenderPipelineDesc->setShaderValidation(MTL::ShaderValidationEnabled)
675 Объявляет — FMetalBlendState* BlendState = (FMetalBlendState*)Init.BlendState;
677 Объявляет — MTL::RenderPipelineColorAttachmentDescriptorArray* ColorAttachments = RenderPipelineDesc->colorAttachments();
679 Объявляет — uint32 TargetWidth = 0;
680 Цикл — for (uint32 ActiveTargetIndex = 0; ActiveTargetIndex < NumActiveTargets; ActiveTargetIndex++)
682   Объявляет — EPixelFormat TargetFormat = (EPixelFormat)Init.RenderTargetFormats[ActiveTargetIndex];
684   Объявляет — const bool bIsActiveTargetBound = (PixelShader && PixelShader->Bindings.InOutMask.IsFieldEnabled(ActiveTargetIndex));
685   Вызывает METAL_FATAL_ASSERT(!(TargetFormat == PF_Unknown && bIsActiveTargetBound), TEXT("Pipeline pixel shader expects target %u to be bound but it isn't: %s."), ActiveTargetIndex, *NSStringToFString(PixelShader->GetSourceCode()))
687   Обновляет TargetWidth операцией += с GPixelFormats[TargetFormat].BlockBytes
689   Объявляет — MTL::PixelFormat MetalFormat = UEToMetalFormat(Device, TargetFormat, EnumHasAnyFlags(Init.RenderTargetFlags[ActiveTargetIndex], TexCreate_SRGB));
691   Объявляет — MTL::RenderPipelineColorAttachmentDescriptor* Attachment = ColorAttachments->object(ActiveTargetIndex);
692   Вызывает Attachment->setPixelFormat(MetalFormat)
694   Объявляет — MTL::RenderPipelineColorAttachmentDescriptor* Blend = BlendState->RenderTargetStates[ActiveTargetIndex].BlendState;
695   Если (TargetFormat != PF_Unknown)
698     Вызывает Attachment->setBlendingEnabled(Blend->blendingEnabled())
699     Вызывает Attachment->setSourceRGBBlendFactor(Blend->sourceRGBBlendFactor())
700     Вызывает Attachment->setDestinationRGBBlendFactor(Blend->destinationRGBBlendFactor())
701     Вызывает Attachment->setRgbBlendOperation(Blend->rgbBlendOperation())
702     Вызывает Attachment->setSourceAlphaBlendFactor(Blend->sourceAlphaBlendFactor())
703     Вызывает Attachment->setDestinationAlphaBlendFactor(Blend->destinationAlphaBlendFactor())
704     Вызывает Attachment->setAlphaBlendOperation(Blend->alphaBlendOperation())
705     Вызывает Attachment->setWriteMask(Blend->writeMask())
707   Иначе
709     Вызывает Attachment->setBlendingEnabled(NO)
710     Вызывает Attachment->setWriteMask(MTL::ColorWriteMaskNone)
715 Если (!GSupportsWideMRT && TargetWidth > 16)
717   Возвращает false
720 Выбор ветви — switch(Init.DepthStencilTargetFormat)
722   Ветка PF_X24_G8
723   Ветка PF_DepthStencil
725     Объявляет — MTL::PixelFormat MetalFormat = (MTL::PixelFormat)GPixelFormats[Init.DepthStencilTargetFormat].PlatformFormat;
726     Вызывает RenderPipelineDesc->setDepthAttachmentPixelFormat(MetalFormat)
727     Вызывает RenderPipelineDesc->setStencilAttachmentPixelFormat(MetalFormat)
728     Выходит из ближайшего цикла или switch — break;
730   Ветка PF_ShadowDepth
731   Ветка PF_D24
733     Вызывает RenderPipelineDesc->setDepthAttachmentPixelFormat((MTL::PixelFormat)GPixelFormats[Init.DepthStencilTargetFormat].PlatformFormat)
734     Выходит из ближайшего цикла или switch — break;
736   Ветка PF_Unknown
738     Вызывает RenderPipelineDesc->setDepthAttachmentPixelFormat(MTL::PixelFormatInvalid)
739     Вызывает RenderPipelineDesc->setStencilAttachmentPixelFormat(MTL::PixelFormatInvalid)
740     Выходит из ближайшего цикла или switch — break;
742   Ветка default
744     Выходит из ближайшего цикла или switch — break;
748 Если (bIsRenderPipelineDesc)
750   Вызывает check(Init.BoundShaderState.VertexShaderRHI != nullptr)
751   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
752     Вызывает check(Init.BoundShaderState.GetGeometryShader() == nullptr)
756 Объявляет — static bool bAllowMSAA = AllowMSAA();
757 Объявляет — uint16 NumSamples = bAllowMSAA ? FMath::Max(Init.NumSamples, (uint16)1u) : (uint16)1u;
758 Если (bIsRenderPipelineDesc)
760   Вызывает RenderPipelineDesc->setSampleCount(NumSamples)
762 Иначе
764   Вызывает RenderPipelineDesc->setRasterSampleCount(NumSamples)
767 Вызывает RenderPipelineDesc->setAlphaToCoverageEnabled(NumSamples > 1 && BlendState->bUseAlphaToCoverage)
769 Если (bIsRenderPipelineDesc)
771   Если (Device.SupportsFeature(EMetalFeaturesLayeredRendering))
773     Вызывает RenderPipelineDesc->setInputPrimitiveTopology(TranslatePrimitiveTopology(Init.PrimitiveType))
777 Если (bIsRenderPipelineDesc)
779   Объявляет — MTL::PipelineBufferDescriptorArray* VertexPipelineBuffers = RenderPipelineDesc->vertexBuffers();
780   Объявляет — FMetalShaderBindings& VertexBindings = VertexShader->Bindings;
781   Объявляет — int8 VertexSideTable = VertexShader->SideTableBinding;
783   Объявляет — uint32 ImmutableBuffers = VertexBindings.ConstantBuffers | VertexBindings.ArgumentBuffers;
784   Цикл с условием — while(ImmutableBuffers)
786     Объявляет — uint32 Index = __builtin_ctz(ImmutableBuffers);
787     Обновляет ImmutableBuffers операцией &= с ~(1 << Index)
789     Если (Index < ML_MaxBuffers)
791       Объявляет — MTL::PipelineBufferDescriptor* PipelineBuffer = VertexPipelineBuffers->object(Index);
792       Вызывает PipelineBuffer->setMutability(MTL::MutabilityImmutable)
795   Если (VertexSideTable > 0)
797     Объявляет — MTL::PipelineBufferDescriptor* PipelineBuffer = VertexPipelineBuffers->object(VertexSideTable);
798     Вызывает PipelineBuffer->setMutability(MTL::MutabilityImmutable)
803 Если (PixelShader)
805   Объявляет — MTL::PipelineBufferDescriptorArray* FragmentPipelineBuffers = RenderPipelineDesc->fragmentBuffers();
806   Объявляет — uint32 ImmutableBuffers = PixelShader->Bindings.ConstantBuffers | PixelShader->Bindings.ArgumentBuffers;
807   Цикл с условием — while(ImmutableBuffers)
809     Объявляет — uint32 Index = __builtin_ctz(ImmutableBuffers);
810     Обновляет ImmutableBuffers операцией &= с ~(1 << Index)
812     Если (Index < ML_MaxBuffers)
814       Объявляет — MTL::PipelineBufferDescriptor* PipelineBuffer = FragmentPipelineBuffers->object(Index);
815       Вызывает PipelineBuffer->setMutability(MTL::MutabilityImmutable)
818   Если (PixelShader->SideTableBinding > 0)
820     Объявляет — MTL::PipelineBufferDescriptor* PipelineBuffer = FragmentPipelineBuffers->object(PixelShader->SideTableBinding);
821     Вызывает PipelineBuffer->setMutability(MTL::MutabilityImmutable)
825 Возвращает true
```

<a id="sym-1168564"></a>

## PipelineCacheSaveLocation

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 858 · function

```
NS::URL * PipelineCacheSaveLocation()
```

AST с фрагментами · строки 858–868

```
860 Объявляет — NSString* dir = NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES)[0];
861 Если (!dir)
863   Вызывает UE_LOGF(LogMetal, Error, "Metal Pipeline Cache: Unable to find Documents folder")
865 Объявляет — NSString* path = [dir stringByAppendingString : @"/mtlarchive.bin"];
866 Объявляет — NS::URL* NativeURL = NS::URL::fileURLWithPath(NS::String::string(path.UTF8String, NS::UTF8StringEncoding));
867 Возвращает NativeURL
```

<a id="sym-1168565"></a>

## InitializeMetalPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 870 · function

```
void InitializeMetalPipelineCache(FMetalDevice & Device)
```

AST · строки 870–914

```
872 Объявляет — FString strCacheMode;
873 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MetalPSOCache="), strCacheMode)
875 Если (strCacheMode.Compare(TEXT("recreate"), ESearchCase::IgnoreCase) == 0)
877   Записывает в GPSOCacheMode значение CacheMode::Recreate
878   Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: recreate PSO cache")
880 Иначе
880   Если (strCacheMode.Compare(TEXT("append"), ESearchCase::IgnoreCase) == 0)
882     Записывает в GPSOCacheMode значение CacheMode::Append
883     Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: append to PSO cache")
885   Иначе
885     Если (strCacheMode.Compare(TEXT("use"), ESearchCase::IgnoreCase) == 0)
887       Записывает в GPSOCacheMode значение CacheMode::Use
888       Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: use PSO cache")
890     Иначе
892       Записывает в GPSOCacheMode значение CacheMode::Ignore
893       Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: ignore PSO cache")
896 Если (GPSOCacheMode != CacheMode::Ignore)
898   Объявляет — NS::URL* url = PipelineCacheSaveLocation();
899   Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: pso cache save location will be: %ls", *FString(url->fileSystemRepresentation()))
901   Объявляет — MTL::BinaryArchiveDescriptor* archDesc = MTL::BinaryArchiveDescriptor::alloc()->init();
902   Вызывает check(archDesc)
904   Вызывает archDesc->setUrl(((GPSOCacheMode == CacheMode::Append) || (GPSOCacheMode == CacheMode::Use)) ? url : nullptr)
905   Объявляет — MTL::Device* MTLDevice = Device.GetDevice();
906   Объявляет — NS::Error * err = nullptr;
907   Записывает в GPSOBinaryArchive значение MTLDevice->newBinaryArchive(archDesc, &err)
908   Если (err)
910     Вызывает UE_LOGF(LogMetal, Error, "Error adding Pipeline Functions to Binary Archive: %ls", *FString(url->fileSystemRepresentation()))
912   Вызывает archDesc->release()
```

<a id="sym-1168566"></a>

## RelatePipelineStateToCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 916 · function

```
void RelatePipelineStateToCache(const MTL::RenderPipelineDescriptor * PipelineDesc,NS::UInteger * outPipelineOpts)
```

AST · строки 916–938

```
918 Если (GPSOBinaryArchive && (GPSOCacheMode != CacheMode::Ignore))
920   Если (GPSOCacheMode == CacheMode::Recreate || GPSOCacheMode == CacheMode::Append)
922     Объявляет — NS::Error * err = nullptr;
923     Объявляет — bool bAddedBinaryPSO = GPSOBinaryArchive->addRenderPipelineFunctions(PipelineDesc, &err);
924     Если (err)
926       Вызывает UE_LOGF(LogMetal, Warning, "Metal Pipeline Cache: Error adding Pipeline Functions to Binary Archive: %ls", *NSStringToFString(err->localizedDescription()))
928     Иначе
928       Если (bAddedBinaryPSO)
930         Операция — GPSOHarvestCount++
931         Если (GMetalBinaryCacheDebugOutput && GPSOHarvestCount % 100)
933           Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: Harvested PSO count: %d", GPSOHarvestCount)
```

<a id="sym-1168567"></a>

## RelatePipelineStateToCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 940 · function

```
void RelatePipelineStateToCache(const MTL::ComputePipelineDescriptor * PipelineDesc,NS::UInteger * outPipelineOpts)
```

AST · строки 940–962

```
942 Если (GPSOBinaryArchive && (GPSOCacheMode != CacheMode::Ignore))
944   Если (GPSOCacheMode == CacheMode::Recreate || GPSOCacheMode == CacheMode::Append)
946     Объявляет — NS::Error* err = nullptr;
947     Объявляет — bool bAddedBinaryPSO = GPSOBinaryArchive->addComputePipelineFunctions(PipelineDesc, &err);
948     Если (err)
950       Вызывает UE_LOGF(LogMetal, Warning, "Metal Pipeline Cache: Error adding Pipeline Functions to Binary Archive: %ls", *NSStringToFString(err->localizedDescription()))
952     Иначе
952       Если (bAddedBinaryPSO)
954         Операция — GPSOHarvestCount++
955         Если (GMetalBinaryCacheDebugOutput && GPSOHarvestCount % 100)
957           Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: Harvested PSO count: %d", GPSOHarvestCount)
```

<a id="sym-1168568"></a>

## MetalConsoleCommandSavePipelineFileCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 964 · function

```
void MetalConsoleCommandSavePipelineFileCache()
```

AST · строки 964–982

```
966 Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: requesting PSO save...")
968 Если (GPSOBinaryArchive && (GPSOCacheMode == CacheMode::Recreate || GPSOCacheMode == CacheMode::Append))
970   Объявляет — NS::URL* url = PipelineCacheSaveLocation();
971   Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: Serialize harvested PSOs to: %ls", *FString(url->fileSystemRepresentation()))
972   Вызывает UE_LOGF(LogMetal, Log, "Metal Pipeline Cache: Serialized PSO Count: %d", GPSOHarvestCount)
974   Объявляет — NS::Error* err = nullptr;
975   Вызывает GPSOBinaryArchive->serializeToURL(url, &err)
976   Если (err)
978     Вызывает UE_LOGF(LogMetal, Error, "Metal Pipeline Cache: Error Serializing binary archive: %ls", *NSStringToFString(err->localizedDescription()))
```

<a id="sym-1168569"></a>

## CreateMTLRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 989 · function

```
FMetalShaderPipelinePtr CreateMTLRenderPipeline(FMetalDevice & Device,bool const bSync,FMetalGraphicsPipelineKey const & Key,const FGraphicsPipelineStateInitializer & Init,FMetalGraphicsPipelineState const * State)
```

AST с фрагментами · строки 989–1330

```
991 Если (GPSOCacheMode == CacheMode::Uninitialized)
993   Вызывает InitializeMetalPipelineCache(Device)
996 Объявляет — FMetalVertexShader* VertexShader = (FMetalVertexShader*)Init.BoundShaderState.VertexShaderRHI;
997 Объявляет — FMetalPixelShader* PixelShader = (FMetalPixelShader*)Init.BoundShaderState.PixelShaderRHI;
999 Объявляет — MTLFunctionPtr vertexFunction = VertexShader ? VertexShader->GetFunction() : MTLFunctionPtr();
1000 Объявляет — MTLFunctionPtr fragmentFunction = PixelShader ? PixelShader->GetFunction() : MTLFunctionPtr();
1002 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1003   Объявляет — FMetalMeshShader* MeshShader = (FMetalMeshShader*)Init.BoundShaderState.GetMeshShader();
1004   Объявляет — FMetalAmplificationShader* AmplificationShader = (FMetalAmplificationShader*)Init.BoundShaderState.GetAmplificationShader();
1006   Объявляет — MTLFunctionPtr meshFunction = MeshShader ? MeshShader->GetFunction() : MTLFunctionPtr();
1007   Объявляет — MTLFunctionPtr amplificationFunction = AmplificationShader ? AmplificationShader->GetFunction() : MTLFunctionPtr();
1010 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1011   Объявляет — FMetalGeometryShader* GeometryShader = (FMetalGeometryShader*)Init.BoundShaderState.GetGeometryShader();
1012   Объявляет — MTLFunctionPtr geometryFunction = GeometryShader ? GeometryShader->GetFunction() : MTLFunctionPtr();
1014   Если (geometryFunction)
1016     Записывает в vertexFunction значение VertexShader->GetObjectFunctionForGeometryEmulation()
1020 Объявляет — FMetalShaderPipeline* Pipeline = nullptr;
1021 Если (vertexFunction && ((PixelShader != nullptr) == (fragmentFunction.get() != nullptr)) #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS && geometryFunction == MTLFunctionPtr() #endif )
1027   Объявляет — NS::Error* Error = nullptr;
1028   Объявляет — MTL::Device* MetalDevice = Device.GetDevice();
1030   Объявляет — uint32 const NumActiveTargets = Init.ComputeNumValidRenderTargets();
1031   Вызывает check(NumActiveTargets <= MaxSimultaneousRenderTargets)
1033   Записывает в Pipeline значение new FMetalShaderPipeline(Device)
1034   Вызывает METAL_DEBUG_OPTION(FMemory::Memzero(Pipeline->ResourceMask, sizeof(Pipeline->ResourceMask)))
1036   Объявляет — MTLRenderPipelineDescriptorPtr RenderPipelineDesc = NS::TransferPtr(MTL::RenderPipelineDescriptor::alloc()->init());
1037   Вызывает check(RenderPipelineDesc)
1039   Если ((GPSOCacheMode == CacheMode::Append) || (GPSOCacheMode == CacheMode::Use))
1041     Вызывает RenderPipelineDesc->setBinaryArchives(NS::Array::array(GPSOBinaryArchive))
1044   Объявляет — MTLComputePipelineDescriptorPtr ComputePipelineDesc;
1046   Если (!ConfigureRenderPipelineDescriptor(Device, RenderPipelineDesc.get(), Key, Init))
1048     Возвращает nullptr
1051   Объявляет — FMetalVertexDeclaration* VertexDecl = (FMetalVertexDeclaration*)Init.BoundShaderState.VertexDeclarationRHI;
1053   Объявляет — MTLVertexDescriptorPtr MaskedVertexDesc = GetMaskedVertexDescriptor(VertexDecl->Layout.VertexDesc, VertexShader->Bindings.InOutMask);
1055   Если (!IsMetalBindlessEnabled())
1057     Вызывает RenderPipelineDesc->setVertexDescriptor(MaskedVertexDesc.get())
1059   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1060     Операция — else { // Create and link stagein function. if (State->StageInFunctionBytecode.Num() > 0) { dispatch_data_t LibraryData = dispatch_data_create(State->StageInFunctionBytecode.GetData(), State->StageInFunctionBytecode.Num(), nil, DISPATCH_DATA_DESTRUCTOR_DEFAULT); NS::Error* error = nullptr; MTLLibraryPtr StageInLib = NS::RetainPtr(MetalDevice->newLibrary(LibraryData, &error)); MTL::LinkedFunctions* StageInFunction = MTL::LinkedFunctions::alloc()->init(); StageInFunction->setFunctions(NS::Array::array( StageInLib->newFunction(NS::String::string("irconverter_stage_in_shader", NS::UTF8StringEncoding)) )); RenderPipelineDesc->setVertexLinkedFunctions(StageInFunction); } }
1079   Вызывает RenderPipelineDesc->setVertexFunction(vertexFunction.get())
1080   Вызывает RenderPipelineDesc->setFragmentFunction(fragmentFunction.get())
1081   Ветка препроцессора — #if ENABLE_METAL_GPUPROFILE
1082     Объявляет — NS::String* VertexName = vertexFunction->name();
1083     Объявляет — NS::String* FragmentName = fragmentFunction ? fragmentFunction->name() : NS::String::string("", NS::UTF8StringEncoding);
1084     Объявляет — FString Label = FString::Printf(TEXT("%s+%s"), *NSStringToFString(VertexName), *NSStringToFString(FragmentName));
1085     Вызывает RenderPipelineDesc->setLabel(FStringToNSString(Label))
1087   Объявляет — NS::UInteger RenderOption = MTL::PipelineOptionNone;
1088   Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelFastValidation)
1090     Записывает в RenderOption значение MTL::PipelineOptionArgumentInfo | MTL::PipelineOptionBufferTypeInfo
1094   Вызывает RelatePipelineStateToCache(RenderPipelineDesc.get(), &RenderOption)
1096   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
1097     Записывает в Pipeline->RenderDesc значение RenderPipelineDesc
1099   Объявляет — MTL::RenderPipelineReflection* Reflection = nullptr;
1100   Записывает в Pipeline->RenderPipelineState значение NS::TransferPtr(MetalDevice->newRenderPipelineState(RenderPipelineDesc.get(), (MTL::PipelineOption)RenderOption, &Reflection, &Error))
1101   Если (Reflection)
1103     Записывает в Pipeline->RenderPipelineReflection значение NS::RetainPtr(Reflection)
1107   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Failed to generate a pipeline state object: %ls", *NSStringToFString(Error->description()))
1108   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Vertex shader: %ls", *NSStringToFString(VertexShader->GetSourceCode()))
1109   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Pixel shader: %ls", PixelShader ? *NSStringToFString(PixelShader->GetSourceCode()) : TEXT("NULL"))
1110   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Descriptor: %ls", *NSStringToFString(RenderPipelineDesc->description()))
1111   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Vertex Descriptor: %ls", *NSStringToFString(VertexDecl->Layout.VertexDesc->description()))
1112   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Masked Vertex Descriptor: %ls", *NSStringToFString(MaskedVertexDesc->description()))
1113   Вызывает UE_CLOGF((Pipeline->RenderPipelineState.get() == nullptr), LogMetal, Error, "Failed to generate a render pipeline state object:\n\n %ls\n\n", *NSStringToFString(Error->localizedDescription()))
1116   Если (Pipeline->RenderPipelineState.get() == nullptr)
1118     Операция — delete Pipeline
1119     Возвращает nullptr
1122   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
1124     Вызывает Pipeline->RenderDesc.reset()
1126     Записывает в Pipeline->VertexSource значение VertexShader->GetSourceCode()
1127     Вызывает Pipeline->VertexSource->retain()
1129     Записывает в Pipeline->FragmentSource значение PixelShader ? PixelShader->GetSourceCode() : nullptr
1130     Если (Pipeline->FragmentSource)
1132       Вызывает Pipeline->FragmentSource->retain()
1136   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
1137     Если (GFrameCounter > 3)
1139       Вызывает UE_LOGF(LogMetal, Verbose, "Created a hitchy pipeline state for hash %llx %llx %llx", (uint64)Key.RenderPipelineHash.RasterBits, (uint64)(Key.RenderPipelineHash.TargetBits), (uint64)Key.VertexDescriptorHash.VertexDescHash)
1143 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS // TODO: Merge Geometry Emulation/Mesh Shader paths
1144   Вложенное определение — else if (vertexFunction && geometryFunction)
1238 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1239   Вложенное определение — else if (meshFunction)
1319 Операция — else { checkNoEntry()
```

<a id="sym-1168570"></a>

## GetMTLRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1332 · function

```
FMetalShaderPipelinePtr GetMTLRenderPipeline(bool const bSync,FMetalGraphicsPipelineState const * State,const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 1332–1335

```
1334 Возвращает FMetalShaderPipelineCache::Get().GetRenderPipeline(bSync, State, Init)
```

<a id="sym-1168571"></a>

## ReleaseMTLRenderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1337 · function

```
void ReleaseMTLRenderPipeline(FMetalShaderPipelinePtr Pipeline)
```

AST · строки 1337–1340

```
1339 Вызывает FMetalShaderPipelineCache::Get().ReleaseRenderPipeline(Pipeline)
```

<a id="sym-1168572"></a>

## FMetalPipelineStateCacheManager::FMetalPipelineStateCacheManager

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1342 · function

```
FMetalPipelineStateCacheManager::FMetalPipelineStateCacheManager(FMetalDevice & Device)
```

AST · строки 1342–1354

```
1344 Вызывает FMetalShaderPipelineCache::Create(Device)
1346 Ветка препроцессора — #if PLATFORM_IOS
1347   Записывает в ApplicationWillDeactivateDelegateHandle значение FCoreDelegates::ApplicationWillDeactivateDelegate.AddStatic(&FShaderPipelineCache::PauseBatching)
1348   Записывает в ApplicationHasReactivatedDelegateHandle значение FCoreDelegates::ApplicationHasReactivatedDelegate.AddStatic(&FShaderPipelineCache::ResumeBatching)
1350   Записывает в OnShaderPipelineCachePreOpenDelegate значение FShaderPipelineCache::GetCachePreOpenDelegate().AddRaw(this, &FMetalPipelineStateCacheManager::OnShaderPipelineCachePreOpen)
1351   Записывает в OnShaderPipelineCacheOpenedDelegate значение FShaderPipelineCache::GetCacheOpenedDelegate().AddRaw(this, &FMetalPipelineStateCacheManager::OnShaderPipelineCacheOpened)
1352   Записывает в OnShaderPipelineCachePrecompilationCompleteDelegate значение FShaderPipelineCache::GetPrecompilationCompleteDelegate().AddRaw(this, &FMetalPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete)
```

<a id="sym-1168573"></a>

## FMetalPipelineStateCacheManager::~FMetalPipelineStateCacheManager

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1356 · function

```
FMetalPipelineStateCacheManager::~FMetalPipelineStateCacheManager()
```

AST · строки 1356–1370

```
1358 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.Remove(ApplicationWillDeactivateDelegateHandle)
1359 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.Remove(ApplicationHasReactivatedDelegateHandle)
1361 Если (OnShaderPipelineCacheOpenedDelegate.IsValid())
1363   Вызывает FShaderPipelineCache::GetCacheOpenedDelegate().Remove(OnShaderPipelineCacheOpenedDelegate)
1366 Если (OnShaderPipelineCachePrecompilationCompleteDelegate.IsValid())
1368   Вызывает FShaderPipelineCache::GetPrecompilationCompleteDelegate().Remove(OnShaderPipelineCachePrecompilationCompleteDelegate)
```

<a id="sym-1168574"></a>

## FMetalPipelineStateCacheManager::OnShaderPipelineCachePreOpen

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1372 · function

```
void FMetalPipelineStateCacheManager::OnShaderPipelineCachePreOpen(FString const & Name,EShaderPlatform Platform,bool & bReady)
```

AST с фрагментами · строки 1372–1389

```
1375 Объявляет — struct stat FileInfo;
1376 Объявляет — static FString PrivateWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
1377 Объявляет — FString Result = PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/functions.data", [NSBundle mainBundle].bundleIdentifier]);
1378 Объявляет — FString Result2 = PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/usecache.txt", [NSBundle mainBundle].bundleIdentifier]);
1379 Если (stat(TCHAR_TO_UTF8(*Result), &FileInfo) != -1 && ((FileInfo.st_size / 1024 / 1024) > GMetalCacheMinSize) && stat(TCHAR_TO_UTF8(*Result2), &FileInfo) != -1)
1381   Записывает в bReady значение false
1382   Вызывает FShaderPipelineCache::SetBatchMode(FShaderPipelineCache::BatchMode::Background)
1384 Иначе
1386   Записывает в bReady значение true
1387   Вызывает FShaderPipelineCache::SetBatchMode(FShaderPipelineCache::BatchMode::Precompile)
```

<a id="sym-1168575"></a>

## FMetalPipelineStateCacheManager::OnShaderPipelineCacheOpened

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1391 · function

```
void FMetalPipelineStateCacheManager::OnShaderPipelineCacheOpened(FString const & Name,EShaderPlatform Platform,uint32 Count,const FGuid & VersionGuid,FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

Передаёт управление ShaderCachePrecompileContext.SetPrecompilationIsSlowTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1391–1394

```
1393 Вызывает ShaderCachePrecompileContext.SetPrecompilationIsSlowTask()
```

<a id="sym-1168576"></a>

## FMetalPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.cpp, строка 1396 · function

```
void FMetalPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete(uint32 Count,double Seconds,const FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

AST · строки 1396–1405

```
1399 Вызывает FShaderPipelineCache::GetCachePreOpenDelegate().Remove(OnShaderPipelineCachePreOpenDelegate)
1400 Вызывает FShaderPipelineCache::GetCacheOpenedDelegate().Remove(OnShaderPipelineCacheOpenedDelegate)
1401 Вызывает FShaderPipelineCache::GetPrecompilationCompleteDelegate().Remove(OnShaderPipelineCachePrecompilationCompleteDelegate)
1402 Вызывает OnShaderPipelineCachePreOpenDelegate.Reset()
1403 Вызывает OnShaderPipelineCacheOpenedDelegate.Reset()
1404 Вызывает OnShaderPipelineCachePrecompilationCompleteDelegate.Reset()
```

<a id="sym-1168577"></a>

## FMetalPipelineStateCacheManager::FMetalPipelineStateCacheManager

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 97 · prototype

```
FMetalPipelineStateCacheManager::FMetalPipelineStateCacheManager(FMetalDevice & Device)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168572)

<a id="sym-1168578"></a>

## FMetalPipelineStateCacheManager::~FMetalPipelineStateCacheManager

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 98 · prototype

```
FMetalPipelineStateCacheManager::~FMetalPipelineStateCacheManager()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168573)

<a id="sym-1168579"></a>

## FMetalPipelineStateCacheManager::OnShaderPipelineCachePreOpen

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 108 · prototype

```
void FMetalPipelineStateCacheManager::OnShaderPipelineCachePreOpen(FString const & Name,EShaderPlatform Platform,bool & bReady)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168574)

Комментарий исходника

```
Delegate handlers to track the ShaderPipelineCache precompile.
```

<a id="sym-1168580"></a>

## FMetalPipelineStateCacheManager::OnShaderPipelineCacheOpened

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 109 · prototype

```
void FMetalPipelineStateCacheManager::OnShaderPipelineCacheOpened(FString const & Name,EShaderPlatform Platform,uint32 Count,const FGuid & VersionGuid,FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168575)

<a id="sym-1168581"></a>

## FMetalPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 110 · prototype

```
void FMetalPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete(uint32 Count,double Seconds,const FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168576)

<a id="sym-1168582"></a>

## FMetalShaderPipeline::FMetalShaderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 116 · function

```
FMetalShaderPipeline::FMetalShaderPipeline(FMetalDevice & MetalDevice)
```

AST · строки 116–117

```
117 Инициализирует — : Device(MetalDevice)
117 Пустое тело функции.
```

<a id="sym-1168583"></a>

## FMetalShaderPipeline::~FMetalShaderPipeline

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 118 · prototype

```
FMetalShaderPipeline::~FMetalShaderPipeline()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168558)

<a id="sym-1168584"></a>

## FMetalShaderPipeline::Init

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 120 · prototype

```
void FMetalShaderPipeline::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1168585"></a>

## FMetalShaderPipeline::InitResourceMask

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 121 · prototype

```
void FMetalShaderPipeline::InitResourceMask(const FGraphicsPipelineStateInitializer & Init)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168559)

<a id="sym-1168586"></a>

## FMetalShaderPipeline::InitResourceMask

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 122 · prototype

```
void FMetalShaderPipeline::InitResourceMask(const FComputePipelineStateInitializer & Init)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168560)

<a id="sym-1168587"></a>

## FMetalShaderPipeline::InitResourceMask

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 123 · prototype

```
void FMetalShaderPipeline::InitResourceMask(EMetalShaderFrequency Frequency,uint8 SideTableBinding)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168561)

<a id="sym-1168588"></a>

## ShutdownPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalPipeline.h, строка 148 · prototype

```
void ShutdownPipelineCache()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168557)

<a id="sym-1168589"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 13 · prototype

```
DEFINE_STAT(STAT_MetalUniformMemAlloc)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168590"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 14 · prototype

```
DEFINE_STAT(STAT_MetalUniformMemFreed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168591"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_MetalVertexMemAlloc)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168592"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_MetalVertexMemFreed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168593"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_MetalIndexMemAlloc)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168594"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_MetalIndexMemFreed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168595"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_MetalTextureMemUpdate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168596"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 21 · prototype

```
DEFINE_STAT(STAT_MetalDrawCallTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168597"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 22 · prototype

```
DEFINE_STAT(STAT_MetalPipelineStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168598"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_MetalPrepareDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168599"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_MetalSwitchToNoneTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168600"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_MetalSwitchToRenderTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168601"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_MetalSwitchToComputeTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168602"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_MetalSwitchToBlitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168603"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_MetalPrepareToRenderTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168604"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_MetalPrepareToDispatchTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168605"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_MetalCommitRenderResourceTablesTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168606"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_MetalSetRenderStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168607"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_MetalSetRenderPipelineStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168608"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_MetalMakeDrawableTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168609"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_MetalBufferPageOffTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168610"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_MetalTexturePageOnTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168611"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_MetalTexturePageOffTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168612"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_MetalCustomPresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168613"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_MetalCommandBufferCreatedPerFrame)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168614"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_MetalCommandBufferCommittedPerFrame)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168615"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_MetalBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168616"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_MetalTextureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168617"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_MetalHeapMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168618"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_MetalBufferUnusedMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168619"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_MetalTextureUnusedMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168620"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_MetalBufferCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168621"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 47 · prototype

```
DEFINE_STAT(STAT_MetalTextureCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168622"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 48 · prototype

```
DEFINE_STAT(STAT_MetalHeapCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168623"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 49 · prototype

```
DEFINE_STAT(STAT_MetalFenceCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168624"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 51 · prototype

```
DEFINE_STAT(STAT_MetalUniformMemoryInFlight)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168625"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 52 · prototype

```
DEFINE_STAT(STAT_MetalUniformAllocatedMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168626"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 53 · prototype

```
DEFINE_STAT(STAT_MetalUniformBytesPerFrame)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168627"></a>

## DEFINE_STAT

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 55 · prototype

```
DEFINE_STAT(STAT_MetalTempAllocatorAllocatedMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1168628"></a>

## WriteString

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 61 · function

```
void WriteString(FArchive * OutputFile,const char * String)
```

AST · строки 61–64

```
63 Вызывает OutputFile->Serialize((void*)String, sizeof(ANSICHAR)*FCStringAnsi::Strlen(String))
```

<a id="sym-1168629"></a>

## FMetalBreadcrumbProfiler::ResolveBreadcrumbTrackerStream

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.cpp, строка 68 · function

```
void FMetalBreadcrumbProfiler::ResolveBreadcrumbTrackerStream(FMetalCommandBuffer * CmdBuffer)
```

AST · строки 68–100

```
70 Объявляет — FScopeLock Lock(&Mutex);
72 Перебор — for(FMetalBreadcrumbTrackerObject& Tracker : CmdBuffer->BreadcrumbTrackerStream)
74   Выбор ветви — switch(Tracker.Type)
76     Ветка EMetalBreadcrumbTrackerType::Begin
78       Вызывает OnBreadcrumbBegin(Tracker.Instance)
79       Выходит из ближайшего цикла или switch — break;
81     Ветка EMetalBreadcrumbTrackerType::End
83       Вызывает OnBreadcrumbEnd(Tracker.Instance)
84       Выходит из ближайшего цикла или switch — break;
86     Ветка EMetalBreadcrumbTrackerType::Encode
88       Вызывает AddSample(Tracker.CounterSample)
89       Выходит из ближайшего цикла или switch — break;
91     Ветка EMetalBreadcrumbTrackerType::Invalid
92     Ветка default
94       Вызывает checkf(false, TEXT("FMetalBreadcrumbTrackerObject has invalid Type %u"), uint8(Tracker.Type))
95       Выходит из ближайшего цикла или switch — break;
99 Вызывает ResolveTopForCmdBuffer(CmdBuffer)
```

<a id="sym-1168630"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FMetalCommandBufferCompletionHandler,MTL::CommandBuffer *)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetalCommandBufferCompletionHandler,MTL::CommandBuffer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1168631"></a>

## FMetalBreadcrumbProfiler::GetInstance

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 97 · function

```
FMetalBreadcrumbProfiler * FMetalBreadcrumbProfiler::GetInstance()
```

AST · строки 97–104

```
99 Если (!Instance)
101   Записывает в Instance значение new FMetalBreadcrumbProfiler
103 Возвращает Instance
```

<a id="sym-1168632"></a>

## FMetalBreadcrumbProfiler::~FMetalBreadcrumbProfiler

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 106 · function

```
FMetalBreadcrumbProfiler::~FMetalBreadcrumbProfiler()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1168633"></a>

## FMetalBreadcrumbProfiler::GetBreadcrumbEvent

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 110 · function

```
TRefCountPtr<FMetalBreadcrumbInstance> FMetalBreadcrumbProfiler::GetBreadcrumbEvent(FRHIBreadcrumbNode * Node,bool bWithinRenderPass)
```

AST · строки 110–121

```
112 Объявляет — FScopeLock Lock(&Mutex);
113 Объявляет — TRefCountPtr<FMetalBreadcrumbInstance>& InstanceRef = CreatedBreadcrumbs.FindOrAdd(Node);
114 Если (!InstanceRef.IsValid())
116   Записывает в InstanceRef значение new FMetalBreadcrumbInstance
117   Записывает в InstanceRef->Node значение Node
119 Обновляет InstanceRef->bWithinRenderPass операцией |= с bWithinRenderPass
120 Возвращает InstanceRef
```

<a id="sym-1168634"></a>

## FMetalBreadcrumbProfiler::AddSample

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 123 · function

```
void FMetalBreadcrumbProfiler::AddSample(FMetalCounterSamplePtr Sample)
```

AST · строки 123–129

```
125 Перебор — for (const TRefCountPtr<FMetalBreadcrumbInstance>& ActiveInstance : ActiveBreadcrumbs)
127   Вызывает ActiveInstance->Samples.Add(Sample)
```

<a id="sym-1168635"></a>

## FMetalBreadcrumbProfiler::OnBreadcrumbBegin

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 131 · function

```
void FMetalBreadcrumbProfiler::OnBreadcrumbBegin(FMetalBreadcrumbInstance * InInstance)
```

Передаёт управление ActiveBreadcrumbs.Add с аргументами InInstance. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает ActiveBreadcrumbs.Add(InInstance)
```

<a id="sym-1168636"></a>

## FMetalBreadcrumbProfiler::ResolveTopForCmdBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 136 · function

```
void FMetalBreadcrumbProfiler::ResolveTopForCmdBuffer(FMetalCommandBuffer * CmdBuffer)
```

AST · строки 136–166

```
138 Перебор — for (const TRefCountPtr<FMetalBreadcrumbInstance>& ActiveInstance : ActiveBreadcrumbs)
140   Если (ActiveInstance->BeginCmdBuffer != CmdBuffer || ActiveInstance->bTopResolved)
142     Переходит к следующей итерации — continue;
145   Если (uint64_t* Start = ActiveInstance->TimestampTOP)
147     Если (ActiveInstance->bWithinRenderPass || ActiveInstance->Samples.Num() == 0)
149       Записывает в *Start значение 0
151     Иначе
153       Объявляет — uint64_t MinStart = 0;
154       Перебор — for (const FMetalCounterSamplePtr& Sample : ActiveInstance->Samples)
156         Объявляет — uint64_t StartTime, EndTime;
157         Вызывает Sample->ResolveStageCounters(StartTime, EndTime)
159         Записывает в MinStart значение MinStart > 0 ? FMath::Min(StartTime, MinStart) : StartTime
161       Записывает в *Start значение MinStart
164   Записывает в ActiveInstance->bTopResolved значение true
```

<a id="sym-1168637"></a>

## FMetalBreadcrumbProfiler::OnBreadcrumbEnd

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 168 · function

```
void FMetalBreadcrumbProfiler::OnBreadcrumbEnd(FMetalBreadcrumbInstance * InInstance)
```

AST · строки 168–204

```
170 Объявляет — uint64_t* Start = InInstance->bTopResolved ? nullptr : InInstance->TimestampTOP;
171 Объявляет — uint64_t* End = InInstance->TimestampBOP;
173 Если (InInstance->bWithinRenderPass || InInstance->Samples.Num() == 0)
175   Если (Start)
177     Записывает в *Start значение 0
179   Если (End)
181     Записывает в *End значение 0
184 Иначе
186   Перебор — for (const FMetalCounterSamplePtr& Sample : InInstance->Samples)
188     Объявляет — uint64_t StartTime, EndTime;
189     Вызывает Sample->ResolveStageCounters(StartTime, EndTime)
190     Если (Start)
192       Записывает в *Start значение *Start > 0 ? FMath::Min(StartTime, *Start) : StartTime
194     Если (End)
196       Записывает в *End значение *End > 0 ? FMath::Max(EndTime, *End) : EndTime
200 Записывает в InInstance->bTopResolved значение true
202 Вызывает ActiveBreadcrumbs.Remove(InInstance)
203 Вызывает CreatedBreadcrumbs.Remove(InInstance->Node)
```

<a id="sym-1168638"></a>

## FMetalBreadcrumbProfiler::ResolveBreadcrumbTrackerStream

Source/Runtime/Apple/MetalRHI/Private/MetalProfiler.h, строка 207 · prototype

```
void FMetalBreadcrumbProfiler::ResolveBreadcrumbTrackerStream(FMetalCommandBuffer * CmdBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168629)

Комментарий исходника

```
Resolves all the breadcrumbs added to the command buffer
```

<a id="sym-1168639"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY(LogMetal)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1168640"></a>

## ValidateTargetedRHIFeatureLevelExists

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 96 · function

```
void ValidateTargetedRHIFeatureLevelExists(EShaderPlatform Platform)
```

AST · строки 96–139

```
98 Объявляет — bool bSupportsShaderPlatform = false;
99 Ветка препроцессора — #if PLATFORM_MAC
100   Объявляет — TArray<FString> TargetedShaderFormats;
101   Вызывает GConfig->GetArray(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("TargetedRHIs"), TargetedShaderFormats, GEngineIni)
103   Перебор — for (FString Name : TargetedShaderFormats)
105     Объявляет — FName ShaderFormatName(*Name);
106     Если (ShaderFormatToLegacyShaderPlatform(ShaderFormatName) == Platform)
108       Записывает в bSupportsShaderPlatform значение true
109       Выходит из ближайшего цикла или switch — break;
112   Ветка препроцессора — #else
113     Если (Platform == SP_METAL_ES3_1_IOS || Platform == SP_METAL_ES3_1_TVOS || Platform == SP_METAL_SIM)
115       Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetal"), bSupportsShaderPlatform, GEngineIni)
117     Иначе
117       Если (Platform == SP_METAL_SM5_IOS || Platform == SP_METAL_SM5_TVOS)
119         Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM5"), bSupportsShaderPlatform, GEngineIni)
121       Иначе
121         Если (Platform == SP_METAL_SM6_IOS)
123           Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM6"), bSupportsShaderPlatform, GEngineIni)
127 Если (!bSupportsShaderPlatform && !WITH_EDITOR)
129   Объявляет — FFormatNamedArguments Args;
130   Вызывает Args.Add(TEXT("ShaderPlatform"), FText::FromString(LegacyShaderPlatformToShaderFormat(Platform).ToString()))
131   Объявляет — FText LocalizedMsg = FText::Format(NSLOCTEXT("MetalRHI", "ShaderPlatformUnavailable","Shader platform: {ShaderPlatform} was not cooked! Please enable this shader platform in the project's target settings."),Args);
133   Объявляет — FText Title = NSLOCTEXT("MetalRHI", "ShaderPlatformUnavailableTitle","Shader Platform Unavailable");
134   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LocalizedMsg, Title)
135   Вызывает FPlatformMisc::RequestExit(true)
137   Вызывает METAL_FATAL_ERROR(TEXT("Shader platform: %s was not cooked! Please enable this shader platform in the project's target settings."), *LegacyShaderPlatformToShaderFormat(Platform).ToString())
```

<a id="sym-1168641"></a>

## VerifyMetalCompiler

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 142 · function

```
void VerifyMetalCompiler()
```

AST с фрагментами · строки 142–209

```
144 Объявляет — FString OutStdOut;
145 Объявляет — FString OutStdErr;
154 Объявляет — int32 ReturnCode = -1;
155 Объявляет — bool bFoundXCode = false;
157 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcode-select"), TEXT("--print-path"), &ReturnCode, &OutStdOut, &OutStdErr)
158 Если (ReturnCode == 0 && OutStdOut.Len() > 0)
160   Вызывает OutStdOut.RemoveAt(OutStdOut.Len() - 1)
161   Если (IFileManager::Get().DirectoryExists(*OutStdOut))
163     Объявляет — FString XcodeAppPath = OutStdOut.Left(OutStdOut.Find(TEXT(".app/")) + 4);
164     Объявляет — NSBundle* XcodeBundle = [NSBundle bundleWithPath:XcodeAppPath.GetNSString()]; if (XcodeBundle) { bFoundXCode = true; }
172 Если (!bFoundXCode)
174   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("MetalRHI", "XCodeMissingInstall", "Unreal Engine requires Xcode to compile shaders for Metal. To continue, install Xcode and open it to accept the license agreement. If you install Xcode to any location other than Applications/Xcode, also run the xcode-select command-line tool to specify its location."), NSLOCTEXT("MetalRHI", "XCodeMissingInstallTitle", "Xcode Not Found"))
177   Вызывает FPlatformMisc::RequestExit(true)
178   Завершает вызов без значения
186 Объявляет — int ReturnCode = -1;
187 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcodebuild"), TEXT("-license check"), &ReturnCode, &OutStdOut, &OutStdErr)
188 Если (ReturnCode != 0)
190   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("MetalRHI", "XCodeLicenseAgreement", "Xcode license agreement error: {0}"), FText::FromString(OutStdErr)))
191   Вызывает FPlatformMisc::RequestExit(true)
192   Завершает вызов без значения
200 Объявляет — int ReturnCode = -1;
201 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcrun"), TEXT("-sdk macosx metal -v"), &ReturnCode, &OutStdOut, &OutStdErr)
202 Если (ReturnCode != 0)
204   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("MetalRHI", "XCodeMetalCompiler", "Xcode Metal Compiler error: {0}"), FText::FromString(OutStdErr)))
205   Вызывает FPlatformMisc::RequestExit(true)
206   Завершает вызов без значения
```

<a id="sym-1168642"></a>

## FMetalDynamicRHI::FMetalDynamicRHI

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 212 · function

```
FMetalDynamicRHI::FMetalDynamicRHI(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

AST с фрагментами · строки 212–1172

```
213 Инициализирует — : Device(FMetalDevice::CreateDevice())
215 Вызывает check(Singleton == nullptr)
216 Записывает в Singleton значение this
218 Операция — MTL_SCOPED_AUTORELEASE_POOL
221 Вызывает check( IsInGameThread() )
222 Вызывает check( !GIsThreadedRendering )
224 Ветка препроцессора — #if PLATFORM_MAC && WITH_EDITOR
225   Вызывает VerifyMetalCompiler()
228 Записывает в GRHISupportsMultithreading значение true
229 Записывает в GRHISupportsMultithreadedResources значение true
230 Записывает в GRHISupportsAsyncGetRenderQueryResult значение true
231 Записывает в GRHISupportsGPUTimestampBubblesRemoval значение true
234 Записывает в GSupportsVolumeTextureRendering значение false
237 Записывает в GRHIRequiresRenderTargetForPixelShaderUAVs значение true
239 Записывает в GRHIAdapterName значение NSStringToFString(Device->GetDevice()->name())
240 Записывает в GRHIVendorId значение 1
242 Объявляет — bool const bRequestedFeatureLevel = (RequestedFeatureLevel != ERHIFeatureLevel::Num);
243 Объявляет — bool bSupportsPointLights = false;
246 Объявляет — MTL::Device* MTLDevice = Device->GetDevice();
249 Объявляет — bool bSupportsD24S8 = false;
251 Ветка препроцессора — #if PLATFORM_MAC
252   Записывает в bSupportsD24S8 значение MTLDevice->depth24Stencil8PixelFormatSupported()
255 Объявляет — bool bSupportsSM6 = false;
256 Объявляет — bool bSupportsBindless = false;
259 Если (@available(macOS 15.0, iOS 18.0, *))
262   Ветка препроцессора — #if PLATFORM_MAC
263     Записывает в bSupportsSM6 значение MTLDevice->supportsFamily(MTL::GPUFamilyApple8)
264     Ветка препроцессора — #else
265       Записывает в bSupportsSM6 значение MTLDevice->supportsFamily(MTL::GPUFamilyApple9)
267   Записывает в bSupportsBindless значение MTLDevice->supportsFamily(MTL::GPUFamilyApple7)
270 Ветка препроцессора — #if PLATFORM_IOS
271   Если (!MTLDevice->supportsFamily(MTL::GPUFamilyApple3))
273     Объявляет — static const FText UnsupportedGPUFamilyApple9 = NSLOCTEXT("MetalRHI", "UnsupportedA8FeatureSet", "This device does not support the Apple family 3 GPU features (Apple A9+), which is required as the minimum for this engine version.");
274     Вызывает UE_LOGF(LogMetal, Log, "%ls", *UnsupportedGPUFamilyApple9.ToString())
275     Вызывает FMessageDialog::Open(EAppMsgType::Ok, UnsupportedGPUFamilyApple9)
276     Вызывает FPlatformMisc::RequestExit(true, TEXT("FMetalDynamicRHI::FMetalDynamicRHI.UnsupportedA8FeatureSet"))
279   Записывает в GRHISupportsDrawIndirect значение true
280   Записывает в GRHISupportsPixelShaderUAVs значение true
281   Записывает в GRHISupportsRWTextureBuffers значение MTLDevice->supportsFamily(MTL::GPUFamilyApple4)
283   Объявляет — const MTL::FeatureSet FeatureSets[] = { MTL::FeatureSet_iOS_GPUFamily1_v1, MTL::FeatureSet_iOS_GPUFamily2_v1, MTL::FeatureSet_iOS_GPUFamily3_v1, MTL::FeatureSet_iOS_GPUFamily4_v1 };
290   Объявляет — const uint8 FeatureSetVersions[][3] = { {8, 0, 0}, {8, 3, 0}, {10, 0, 0}, {11, 0, 0} };
297   Записывает в GRHIDeviceId значение 0
298   Цикл — for (uint32 i = 0; i < 4; i++)
300     Если (FPlatformMisc::IOSVersionCompare(FeatureSetVersions[i][0],FeatureSetVersions[i][1],FeatureSetVersions[i][2]) >= 0 && MTLDevice->supportsFeatureSet(FeatureSets[i]))
302       Операция — GRHIDeviceId++
306   Записывает в GSupportsVolumeTextureRendering значение Device->SupportsFeature(EMetalFeaturesLayeredRendering)
307   Записывает в bSupportsPointLights значение GSupportsVolumeTextureRendering
309   Объявляет — bool bProjectSupportsMetalMobileSM5 = false;
310   Объявляет — bool bProjectSupportsMetalMobileSM6 = false;
311   Объявляет — bool bProjectSupportsMetal = false;
313   Объявляет — static const TCHAR* const IOSSettingsSection = TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings");
314   Вызывает GConfig->GetBool(IOSSettingsSection, TEXT("bSupportsMetalMobileSM5"), bProjectSupportsMetalMobileSM5, GEngineIni)
315   Вызывает GConfig->GetBool(IOSSettingsSection, TEXT("bSupportsMetalMobileSM6"), bProjectSupportsMetalMobileSM6, GEngineIni)
316   Вызывает GConfig->GetBool(IOSSettingsSection, TEXT("bSupportsMetal"), bProjectSupportsMetal, GEngineIni)
318   Объявляет — const bool bRequestedSM6 = (RequestedFeatureLevel == ERHIFeatureLevel::SM6) || (!bRequestedFeatureLevel && FParse::Param(FCommandLine::Get(), TEXT("metalmobilesm6")));
319   Объявляет — const bool bRequestedSM5 = (RequestedFeatureLevel == ERHIFeatureLevel::SM5) || (!bRequestedFeatureLevel && FParse::Param(FCommandLine::Get(), TEXT("metalmobilesm5")));
320   Объявляет — const bool bForceES3_1 = FParse::Param(FCommandLine::Get(), TEXT("es31"));
323   Ветка препроцессора — #if PLATFORM_TVOS
324     Объявляет — constexpr EShaderPlatform SM6Platform = SP_NumPlatforms;
325     Объявляет — constexpr EShaderPlatform SM5Platform = SP_METAL_SM5_TVOS;
326     Объявляет — constexpr EShaderPlatform ES31Platform = SP_METAL_ES3_1_TVOS;
327     Ветка препроцессора — #elif WITH_IOS_SIMULATOR
328       Объявляет — constexpr EShaderPlatform SM6Platform = SP_NumPlatforms;
329       Объявляет — constexpr EShaderPlatform SM5Platform = SP_NumPlatforms;
330       Объявляет — constexpr EShaderPlatform ES31Platform = SP_METAL_SIM;
331       Ветка препроцессора — #else
332         Объявляет — constexpr EShaderPlatform SM6Platform = SP_METAL_SM6_IOS;
333         Объявляет — constexpr EShaderPlatform SM5Platform = SP_METAL_SM5_IOS;
334         Объявляет — constexpr EShaderPlatform ES31Platform = SP_METAL_ES3_1_IOS;
338   Если (SM6Platform != SP_NumPlatforms && bProjectSupportsMetalMobileSM6 && bRequestedSM6 && !bForceES3_1 && bSupportsSM6)
340     Вызывает ValidateTargetedRHIFeatureLevelExists(SM6Platform)
341     Записывает в GMaxRHIShaderPlatform значение SM6Platform
342     Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM6
344   Иначе
344     Если (SM5Platform != SP_NumPlatforms && bProjectSupportsMetalMobileSM5 && bRequestedSM5 && !bForceES3_1 && (UE::RHICore::GetBindlessConfigurationOnStartup(SM5Platform) == ERHIBindlessConfiguration::Disabled || bSupportsBindless))
347       Вызывает ValidateTargetedRHIFeatureLevelExists(SM5Platform)
348       Записывает в GMaxRHIShaderPlatform значение SM5Platform
349       Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM5
351     Иначе
351       Если (bProjectSupportsMetal && (UE::RHICore::GetBindlessConfigurationOnStartup(ES31Platform) == ERHIBindlessConfiguration::Disabled || bSupportsBindless))
354         Вызывает ValidateTargetedRHIFeatureLevelExists(ES31Platform)
355         Записывает в GMaxRHIShaderPlatform значение ES31Platform
356         Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::ES3_1
358       Иначе
360         Объявляет — static const FText NoCompatibleMetalFormats = NSLOCTEXT("MetalRHI", "NoCompatibleMetalFormats", "This project has been built with project settings that are unsupported by this device");
361         Вызывает UE_LOGF(LogMetal, Log, "%ls", *NoCompatibleMetalFormats.ToString())
362         Вызывает FMessageDialog::Open(EAppMsgType::Ok, NoCompatibleMetalFormats)
363         Вызывает FPlatformMisc::RequestExit(true, TEXT("FMetalDynamicRHI::FMetalDynamicRHI.NoCompatibleMetalFormats"))
366   Ветка препроцессора — #if USE_STATIC_SHADER_PLATFORM_ENUMS
367     Записывает в GMaxRHIShaderPlatform значение UE_IOS_STATIC_SHADER_PLATFORM
369   Ветка препроцессора — #if USE_STATIC_FEATURE_LEVEL_ENUMS
370     Записывает в GMaxRHIFeatureLevel значение UE_IOS_STATIC_FEATURE_LEVEL
373   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
375   Записывает в MemoryStats.DedicatedVideoMemory значение 0
376   Записывает в MemoryStats.TotalGraphicsMemory значение Stats.AvailablePhysical
377   Записывает в MemoryStats.DedicatedSystemMemory значение 0
378   Записывает в MemoryStats.SharedSystemMemory значение Stats.AvailablePhysical
380   Ветка препроцессора — #if PLATFORM_TVOS
381     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
382     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_METAL_ES3_1_TVOS
383     Ветка препроцессора — #else
384       Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
385       Ветка препроцессора — #if WITH_IOS_SIMULATOR
386         Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_METAL_SIM
387         Ветка препроцессора — #else
388           Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_METAL_ES3_1_IOS
391   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
392   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5) ? GMaxRHIShaderPlatform : SP_NumPlatforms
393   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6) ? GMaxRHIShaderPlatform : SP_NumPlatforms
395   Ветка препроцессора — #else // PLATFORM_IOS
397     Объявляет — TArray<FMacPlatformMisc::FGPUDescriptor> const& GPUs = FPlatformMisc::GetGPUDescriptors();
398     Вызывает check(GPUs.Num())
399     Объявляет — FMacPlatformMisc::FGPUDescriptor const& GPUDesc = GPUs[0];
401     Объявляет — bool bSupportsD16 = false;
403     Записывает в GRHIAdapterName значение NSStringToFString(MTLDevice->name())
405     Записывает в GSupportsTimestampRenderQueries значение true
408     Вызывает check(MTLDevice->supportsFamily(MTL::GPUFamilyApple7))
410     Записывает в bSupportsPointLights значение true
411     Записывает в GRHIVendorId значение (uint32)EGpuVendorId::Apple
412     Записывает в GSupportsTimestampRenderQueries значение true
413     Записывает в GSupportsParallelOcclusionQueries значение true
415     Объявляет — bool const bRequestedSM6 = RequestedFeatureLevel == ERHIFeatureLevel::SM6 || (!bRequestedFeatureLevel && (FParse::Param(FCommandLine::Get(),TEXT("metalsm6"))));
418     Объявляет — bool const bRequestedSM5 = RequestedFeatureLevel == ERHIFeatureLevel::SM5 || (!bRequestedFeatureLevel && FParse::Param(FCommandLine::Get(),TEXT("metalsm5")));
421     Если (bRequestedSM6 && !bSupportsSM6)
423       Если (!GRHIAdapterName.Contains("M1"))
425         Вызывает UE_LOGF(LogMetal, Warning, "SM6 is enabled but is not supported on this system, falling back to SM5")
427       Иначе
429         Вызывает UE_LOGF(LogMetal, Warning, "To use SM6 on this system, please ensure you are running Mac OS 15. Falling back to SM5")
433     Если (bSupportsSM6 && bRequestedSM6)
435       Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM6
436       Записывает в GMaxRHIShaderPlatform значение SP_METAL_SM6
438       Записывает в GRHIGlobals.SupportsNative16BitOps значение true
440     Иначе
442       Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::SM5
443       Записывает в GMaxRHIShaderPlatform значение SP_METAL_SM5
447     Записывает в GRHIGlobals.PreferredPreviewShaderCodeFormat значение TEXT("AIR")
449     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
450       Записывает в GRHISupportsMeshShadersTier0 значение RHISupportsMeshShadersTier0(GMaxRHIShaderPlatform)
451       Записывает в GRHISupportsMeshShadersTier1 значение RHISupportsMeshShadersTier1(GMaxRHIShaderPlatform)
454     Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel;
455     Если (RHIGetPreviewFeatureLevel(PreviewFeatureLevel))
457       Вызывает check(PreviewFeatureLevel == ERHIFeatureLevel::ES3_1)
460       Записывает в GMaxRHIFeatureLevel значение PreviewFeatureLevel
461       Если (GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1)
463         Записывает в GMaxRHIShaderPlatform значение SP_METAL_ES3_1
467     Вызывает ValidateTargetedRHIFeatureLevelExists(GMaxRHIShaderPlatform)
469     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
470     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение (GMaxRHIFeatureLevel >= ERHIFeatureLevel::ES3_1) ? SP_METAL_ES3_1 : SP_NumPlatforms
471     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
472     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5) ? GMaxRHIShaderPlatform : SP_NumPlatforms
473     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6) ? GMaxRHIShaderPlatform : SP_NumPlatforms
476     Записывает в GSupportsVolumeTextureRendering значение true
477     Записывает в bSupportsPointLights значение true
480     Если (GPUDesc.GPUVendorId == GRHIVendorId)
482       Записывает в GRHIDeviceId значение GPUDesc.GPUDeviceId
483       Записывает в MemoryStats.DedicatedVideoMemory значение (int64)GPUDesc.GPUMemoryMB * 1024 * 1024
484       Записывает в MemoryStats.TotalGraphicsMemory значение (int64)GPUDesc.GPUMemoryMB * 1024 * 1024
485       Записывает в MemoryStats.DedicatedSystemMemory значение 0
486       Записывает в MemoryStats.SharedSystemMemory значение 0
490 Записывает в GRHIGlobals.bSupportsBindless значение UE::RHICore::GetBindlessConfigurationOnStartup(GMaxRHIShaderPlatform) != ERHIBindlessConfiguration::Disabled
491 Записывает в GRHIGlobals.MaxSimultaneousUAVs значение FMath::Min(METAL_MAX_TEXTURES, METAL_MAX_BUFFERS)
492 Записывает в GRHIGlobals.MaxTextureSamplers значение GRHIGlobals.bSupportsBindless ? MTLDevice->maxArgumentBufferSamplerCount() : 16
494 Записывает в GRHIMinimumWaveSize значение 32
495 Записывает в GRHIMaximumWaveSize значение 32
497 Если (GRHIGlobals.bSupportsBindless)
499   Записывает в GRHISupportsWaveOperations значение true
500   Вызывает Device->ForceHeapSupport()
504 Вызывает Device->PostInit()
506 Если (bSupportsSM6)
509   Записывает в GRHISupportsAtomicUInt64 значение true
510   Записывает в GRHIPersistentThreadGroupCount значение 1024
512   Записывает в bSupportsPointLights значение true
515   Объявляет — IConsoleVariable* NanitePersistentThreadCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite.PersistentThreadsCulling"));
516   Если (NanitePersistentThreadCVar != nullptr && NanitePersistentThreadCVar->GetInt() == 1)
518     Вызывает NanitePersistentThreadCVar->Set(0)
521 Иначе
523   Объявляет — IConsoleVariable* LumenLightingFormatCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Lumen.LightingDataFormat"));
524   Если (LumenLightingFormatCVar != nullptr)
527     Вызывает LumenLightingFormatCVar->Set(1)
531 Записывает в GRHISupportsDynamicResolution значение true
532 Записывает в GRHISupportsFrameCyclesBubblesRemoval значение true
534 Записывает в GPoolSizeVRAMPercentage значение 0
535 Записывает в GTexturePoolSize значение 0
536 Вызывает GConfig->GetInt(TEXT("TextureStreaming"), TEXT("PoolSizeVRAMPercentage"), GPoolSizeVRAMPercentage, GEngineIni)
537 Если ( GPoolSizeVRAMPercentage > 0 && MemoryStats.TotalGraphicsMemory > 0 )
539   Объявляет — float PoolSize = float(GPoolSizeVRAMPercentage) * 0.01f * float(MemoryStats.TotalGraphicsMemory);
542   Записывает в GTexturePoolSize значение int64(FGenericPlatformMath::TruncToFloat(PoolSize / 1024.0f / 1024.0f)) * 1024 * 1024
544   Вызывает UE_LOGF(LogRHI,Log,"Texture pool is %llu MB (%d%% of %llu MB)", GTexturePoolSize / 1024 / 1024, GPoolSizeVRAMPercentage, MemoryStats.TotalGraphicsMemory / 1024 / 1024)
549 Иначе
551   Объявляет — static const auto CVarStreamingTexturePoolSize = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Streaming.PoolSize"));
552   Записывает в GTexturePoolSize значение (int64)CVarStreamingTexturePoolSize->GetValueOnAnyThread() * 1024 * 1024
554   Вызывает UE_LOGF(LogRHI,Log,"Texture pool is %llu MB (of %llu MB total graphics mem)", GTexturePoolSize / 1024 / 1024, MemoryStats.TotalGraphicsMemory / 1024 / 1024)
559 Записывает в GRHITransitionPrivateData_SizeInBytes значение sizeof(FMetalTransitionData)
560 Записывает в GRHITransitionPrivateData_AlignInBytes значение alignof(FMetalTransitionData)
562 Записывает в GRHISupportsRHIThread значение false
563 Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
565   Записывает в GRHISupportsRHIThread значение true
567 Иначе
569   Записывает в GRHISupportsRHIThread значение FParse::Param(FCommandLine::Get(),TEXT("rhithread")) || (CVarUseIOSRHIThread.GetValueOnAnyThread() > 0)
572 Объявляет — bool bSupportsParallel = CVarMetalParallel.GetValueOnAnyThread() || FParse::Param(FCommandLine::Get(),TEXT("rhiparallel"));
574 Записывает в GRHISupportsParallelRHIExecute значение bSupportsParallel
575 Записывает в GRHIGlobals.ParallelRenderPasses.Supported значение bSupportsParallel
576 Записывает в GRHIGlobals.ParallelRenderPasses.ParentWaitForChildTranslate значение true
577 Записывает в GRHIGlobals.ParallelRenderPasses.ChildWaitForParentBegin значение true
578 Записывает в GRHIGlobals.ParallelRenderPasses.UsesCustomContexts значение true
580 Если (FPlatformMisc::IsDebuggerPresent() && UE_BUILD_DEBUG)
582   Ветка препроцессора — #if PLATFORM_IOS // @todo zebra : needs a RENDER_API or whatever
584     Объявляет — extern int32 GEmitMeshDrawEvent;
585     Записывает в GEmitMeshDrawEvent значение 1
587   Вызывает SetEmitDrawEvents(true)
591 Если (!bSupportsPointLights && !FParse::Param(FCommandLine::Get(),TEXT("metalpointlights")))
594   Объявляет — static auto CVarCubemapShadows = IConsoleManager::Get().FindConsoleVariable(TEXT("r.AllowPointLightCubemapShadows"));
595   Если (CVarCubemapShadows && CVarCubemapShadows->GetInt() != 0)
597     Вызывает CVarCubemapShadows->Set(0)
601 Если (!GSupportsVolumeTextureRendering && !FParse::Param(FCommandLine::Get(),TEXT("metaltlv")))
604   Объявляет — static auto CVarTranslucencyLightingVolume = IConsoleManager::Get().FindConsoleVariable(TEXT("r.TranslucencyLightingVolume"));
605   Если (CVarTranslucencyLightingVolume && CVarTranslucencyLightingVolume->GetInt() != 0)
607     Вызывает CVarTranslucencyLightingVolume->Set(0)
611 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
613   Вызывает SetEmitDrawEvents(GetEmitDrawEvents() | ENABLE_METAL_GPUEVENTS)
616 Записывает в GSupportsShaderFramebufferFetch значение !PLATFORM_MAC && GMaxRHIShaderPlatform != SP_METAL_SM5_IOS && GMaxRHIShaderPlatform != SP_METAL_SM6_IOS && GMaxRHIShaderPlatform != SP_METAL_SM5_TVOS
617 Записывает в GSupportsShaderMRTFramebufferFetch значение GSupportsShaderFramebufferFetch
618 Записывает в GHardwareHiddenSurfaceRemoval значение true
619 Записывает в GSupportsRenderTargetFormat_PF_G8 значение false
620 Записывает в GRHISupportsTextureStreaming значение true
621 Записывает в GSupportsWideMRT значение true
622 Записывает в GSupportsSeparateRenderTargetBlendState значение (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
624 Записывает в GRHISupportsPSOPrecaching значение true
625 Записывает в GRHISupportsPipelineFileCache значение !GRHISupportsPSOPrecaching || CVarEnableMetalPSOFileCacheWhenPrecachingActive.GetValueOnAnyThread()
626 Записывает в GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer значение MTLDevice->maxBufferLength()
627 Записывает в GRHIGlobals.MaxViewDimensionForTypedBuffer значение 1 << 28
629 Ветка препроцессора — #if PLATFORM_MAC
630   Записывает в GRHISupportsBaseVertexIndex значение true
631   Записывает в GRHISupportsFirstInstance значение true
632   Записывает в GMaxTextureDimensions значение 16384
633   Записывает в GMaxCubeTextureDimensions значение 16384
634   Записывает в GMaxTextureArrayLayers значение 2048
635   Записывает в GMaxShadowDepthBufferSizeX значение GMaxTextureDimensions
636   Записывает в GMaxShadowDepthBufferSizeY значение GMaxTextureDimensions
637   Записывает в bSupportsD16 значение true
638   Записывает в GRHISupportsHDROutput значение true
639   Записывает в GRHIHDRDisplayOutputFormat значение (GRHISupportsHDROutput) ? PF_PLATFORM_HDR_0 : PF_B8G8R8A8
643   Записывает в GMaxWorkGroupInvocations значение 512
644   Ветка препроцессора — #else
646     Записывает в GMaxComputeSharedMemory значение 1 << 14
647     Ветка препроцессора — #if PLATFORM_TVOS
648       Записывает в GRHISupportsBaseVertexIndex значение false
649       Записывает в GRHISupportsFirstInstance значение false
650       Записывает в GRHISupportsHDROutput значение false
651       Записывает в GRHIHDRDisplayOutputFormat значение PF_B8G8R8A8
652       Ветка препроцессора — #elif PLATFORM_VISIONOS
653         Записывает в GRHISupportsBaseVertexIndex значение true
654         Записывает в GRHISupportsFirstInstance значение GRHISupportsBaseVertexIndex
655         Записывает в GRHISupportsHDROutput значение true
656         Записывает в GRHIHDRDisplayOutputFormat значение (GRHISupportsHDROutput) ? PF_PLATFORM_HDR_0 : PF_B8G8R8A8
657         Записывает в GMaxWorkGroupInvocations значение 512
658         Ветка препроцессора — #else
659           Записывает в GRHISupportsBaseVertexIndex значение true
660           Записывает в GRHISupportsFirstInstance значение true
664           Операция — MTL_SCOPED_AUTORELEASE_POOL
665           Объявляет — UIScreen* mainScreen = [UIScreen mainScreen];
666           Объявляет — UIDisplayGamut gamut = mainScreen.traitCollection.displayGamut;
667           Записывает в GRHISupportsHDROutput значение FPlatformMisc::IOSVersionCompare(10, 0, 0) && gamut == UIDisplayGamutP3
670           Записывает в GRHIHDRDisplayOutputFormat значение (GRHISupportsHDROutput) ? PF_PLATFORM_HDR_0 : PF_B8G8R8A8
674           Записывает в GMaxWorkGroupInvocations значение MTLDevice->supportsFeatureSet(MTL::FeatureSet_iOS_GPUFamily4_v1) ? 512 : 256
676     Записывает в GMaxTextureDimensions значение 8192
677     Записывает в GMaxCubeTextureDimensions значение 8192
678     Записывает в GMaxTextureArrayLayers значение 2048
679     Записывает в GMaxShadowDepthBufferSizeX значение GMaxTextureDimensions
680     Записывает в GMaxShadowDepthBufferSizeY значение GMaxTextureDimensions
683 Если (MTLDevice->supportsFamily(MTL::GPUFamilyApple6) || MTLDevice->supportsFamily(MTL::GPUFamilyMac2))
686   Записывает в GRHISupportsArrayIndexFromAnyShader значение true
689 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.X значение MAX_int32
690 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Y значение MAX_int32
691 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Z значение MAX_int32
693 Записывает в GMaxTextureMipCount значение FPlatformMath::CeilLogTwo( GMaxTextureDimensions ) + 1
694 Записывает в GMaxTextureMipCount значение FPlatformMath::Min<int32>( MAX_TEXTURE_MIP_COUNT, GMaxTextureMipCount )
697 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
698   Вызывает FMemory::Memset(GMetalBufferFormats, 255)
700 Записывает в GMetalBufferFormats[PF_Unknown ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
701 Записывает в GMetalBufferFormats[PF_A32B32G32R32F ] значение { MTL::PixelFormatRGBA32Float, (uint8)EMetalBufferFormat::RGBA32Float }
702 Записывает в GMetalBufferFormats[PF_B8G8R8A8 ] значение { MTL::PixelFormatRGBA8Unorm, (uint8)EMetalBufferFormat::RGBA8Unorm }
703 Записывает в GMetalBufferFormats[PF_G8 ] значение { MTL::PixelFormatR8Unorm, (uint8)EMetalBufferFormat::R8Unorm }
704 Записывает в GMetalBufferFormats[PF_G16 ] значение { MTL::PixelFormatR16Unorm, (uint8)EMetalBufferFormat::R16Unorm }
705 Записывает в GMetalBufferFormats[PF_DXT1 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
706 Записывает в GMetalBufferFormats[PF_DXT3 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
707 Записывает в GMetalBufferFormats[PF_DXT5 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
708 Записывает в GMetalBufferFormats[PF_UYVY ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
709 Записывает в GMetalBufferFormats[PF_FloatRGB ] значение { MTL::PixelFormatRG11B10Float, (uint8)EMetalBufferFormat::RG11B10Half }
710 Записывает в GMetalBufferFormats[PF_FloatRGBA ] значение { MTL::PixelFormatRGBA16Float, (uint8)EMetalBufferFormat::RGBA16Half }
711 Записывает в GMetalBufferFormats[PF_DepthStencil ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
712 Записывает в GMetalBufferFormats[PF_ShadowDepth ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
713 Записывает в GMetalBufferFormats[PF_R32_FLOAT ] значение { MTL::PixelFormatR32Float, (uint8)EMetalBufferFormat::R32Float }
714 Записывает в GMetalBufferFormats[PF_G16R16 ] значение { MTL::PixelFormatRG16Unorm, (uint8)EMetalBufferFormat::RG16Unorm }
715 Записывает в GMetalBufferFormats[PF_G16R16F ] значение { MTL::PixelFormatRG16Float, (uint8)EMetalBufferFormat::RG16Half }
716 Записывает в GMetalBufferFormats[PF_G16R16F_FILTER ] значение { MTL::PixelFormatRG16Float, (uint8)EMetalBufferFormat::RG16Half }
717 Записывает в GMetalBufferFormats[PF_G32R32F ] значение { MTL::PixelFormatRG32Float, (uint8)EMetalBufferFormat::RG32Float }
718 Записывает в GMetalBufferFormats[PF_A2B10G10R10 ] значение { MTL::PixelFormatRGB10A2Unorm, (uint8)EMetalBufferFormat::RGB10A2Unorm }
719 Записывает в GMetalBufferFormats[PF_A16B16G16R16 ] значение { MTL::PixelFormatRGBA16Unorm, (uint8)EMetalBufferFormat::RGBA16Half }
720 Записывает в GMetalBufferFormats[PF_D24 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
721 Записывает в GMetalBufferFormats[PF_R16F ] значение { MTL::PixelFormatR16Float, (uint8)EMetalBufferFormat::RG16Half }
722 Записывает в GMetalBufferFormats[PF_R16F_FILTER ] значение { MTL::PixelFormatR16Float, (uint8)EMetalBufferFormat::RG16Half }
723 Записывает в GMetalBufferFormats[PF_BC5 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
724 Записывает в GMetalBufferFormats[PF_V8U8 ] значение { MTL::PixelFormatRG8Snorm, (uint8)EMetalBufferFormat::RG8Unorm }
725 Записывает в GMetalBufferFormats[PF_A1 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
726 Записывает в GMetalBufferFormats[PF_FloatR11G11B10 ] значение { MTL::PixelFormatRG11B10Float, (uint8)EMetalBufferFormat::RG11B10Half }
727 Записывает в GMetalBufferFormats[PF_A8 ] значение { MTL::PixelFormatA8Unorm, (uint8)EMetalBufferFormat::R8Unorm }
728 Записывает в GMetalBufferFormats[PF_R32_UINT ] значение { MTL::PixelFormatR32Uint, (uint8)EMetalBufferFormat::R32Uint }
729 Записывает в GMetalBufferFormats[PF_R32_SINT ] значение { MTL::PixelFormatR32Sint, (uint8)EMetalBufferFormat::R32Sint }
730 Записывает в GMetalBufferFormats[PF_PVRTC2 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
731 Записывает в GMetalBufferFormats[PF_PVRTC4 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
732 Записывает в GMetalBufferFormats[PF_R16_UINT ] значение { MTL::PixelFormatR16Uint, (uint8)EMetalBufferFormat::R16Uint }
733 Записывает в GMetalBufferFormats[PF_R16_SINT ] значение { MTL::PixelFormatR16Sint, (uint8)EMetalBufferFormat::R16Sint }
734 Записывает в GMetalBufferFormats[PF_R16G16B16A16_UINT ] значение { MTL::PixelFormatRGBA16Uint, (uint8)EMetalBufferFormat::RGBA16Uint }
735 Записывает в GMetalBufferFormats[PF_R16G16B16A16_SINT ] значение { MTL::PixelFormatRGBA16Sint, (uint8)EMetalBufferFormat::RGBA16Sint }
736 Записывает в GMetalBufferFormats[PF_R5G6B5_UNORM ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::R5G6B5Unorm }
737 Записывает в GMetalBufferFormats[PF_B5G5R5A1_UNORM ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::B5G5R5A1Unorm }
738 Записывает в GMetalBufferFormats[PF_R8G8B8A8 ] значение { MTL::PixelFormatRGBA8Unorm, (uint8)EMetalBufferFormat::RGBA8Unorm }
739 Записывает в GMetalBufferFormats[PF_A8R8G8B8 ] значение { MTL::PixelFormatRGBA8Unorm, (uint8)EMetalBufferFormat::RGBA8Unorm }
740 Записывает в GMetalBufferFormats[PF_BC4 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
741 Записывает в GMetalBufferFormats[PF_R8G8 ] значение { MTL::PixelFormatRG8Unorm, (uint8)EMetalBufferFormat::RG8Unorm }
742 Записывает в GMetalBufferFormats[PF_ATC_RGB ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
743 Записывает в GMetalBufferFormats[PF_ATC_RGBA_E ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
744 Записывает в GMetalBufferFormats[PF_ATC_RGBA_I ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
745 Записывает в GMetalBufferFormats[PF_X24_G8 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
746 Записывает в GMetalBufferFormats[PF_ETC1 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
747 Записывает в GMetalBufferFormats[PF_ETC2_RGB ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
748 Записывает в GMetalBufferFormats[PF_ETC2_RGBA ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
749 Записывает в GMetalBufferFormats[PF_R32G32B32A32_UINT ] значение { MTL::PixelFormatRGBA32Uint, (uint8)EMetalBufferFormat::RGBA32Uint }
750 Записывает в GMetalBufferFormats[PF_R16G16_UINT ] значение { MTL::PixelFormatRG16Uint, (uint8)EMetalBufferFormat::RG16Uint }
751 Записывает в GMetalBufferFormats[PF_R16G16_SINT ] значение { MTL::PixelFormatRG16Sint, (uint8)EMetalBufferFormat::RG16Sint }
752 Записывает в GMetalBufferFormats[PF_R32G32_UINT ] значение { MTL::PixelFormatRG32Uint, (uint8)EMetalBufferFormat::RG32Uint }
753 Записывает в GMetalBufferFormats[PF_ASTC_4x4 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
754 Записывает в GMetalBufferFormats[PF_ASTC_6x6 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
755 Записывает в GMetalBufferFormats[PF_ASTC_8x8 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
756 Записывает в GMetalBufferFormats[PF_ASTC_10x10 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
757 Записывает в GMetalBufferFormats[PF_ASTC_12x12 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
758 Записывает в GMetalBufferFormats[PF_ASTC_4x4_HDR ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
759 Записывает в GMetalBufferFormats[PF_ASTC_6x6_HDR ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
760 Записывает в GMetalBufferFormats[PF_ASTC_8x8_HDR ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
761 Записывает в GMetalBufferFormats[PF_ASTC_10x10_HDR ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
762 Записывает в GMetalBufferFormats[PF_ASTC_12x12_HDR ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
763 Записывает в GMetalBufferFormats[PF_BC6H ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
764 Записывает в GMetalBufferFormats[PF_BC7 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
765 Записывает в GMetalBufferFormats[PF_R8_UINT ] значение { MTL::PixelFormatR8Uint, (uint8)EMetalBufferFormat::R8Uint }
766 Записывает в GMetalBufferFormats[PF_R8 ] значение { MTL::PixelFormatR8Unorm, (uint8)EMetalBufferFormat::R8Unorm }
767 Записывает в GMetalBufferFormats[PF_L8 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::R8Unorm }
768 Записывает в GMetalBufferFormats[PF_XGXR8 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
769 Записывает в GMetalBufferFormats[PF_R8G8B8A8_UINT ] значение { MTL::PixelFormatRGBA8Uint, (uint8)EMetalBufferFormat::RGBA8Uint }
770 Записывает в GMetalBufferFormats[PF_R8G8B8A8_SNORM ] значение { MTL::PixelFormatRGBA8Snorm, (uint8)EMetalBufferFormat::RGBA8Snorm }
771 Записывает в GMetalBufferFormats[PF_R16G16B16A16_UNORM ] значение { MTL::PixelFormatRGBA16Unorm, (uint8)EMetalBufferFormat::RGBA16Unorm }
772 Записывает в GMetalBufferFormats[PF_R16G16B16A16_SNORM ] значение { MTL::PixelFormatRGBA16Snorm, (uint8)EMetalBufferFormat::RGBA16Snorm }
773 Записывает в GMetalBufferFormats[PF_PLATFORM_HDR_0 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
774 Записывает в GMetalBufferFormats[PF_PLATFORM_HDR_1 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
775 Записывает в GMetalBufferFormats[PF_PLATFORM_HDR_2 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
776 Записывает в GMetalBufferFormats[PF_NV12 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
778 Записывает в GMetalBufferFormats[PF_ETC2_R11_EAC ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
779 Записывает в GMetalBufferFormats[PF_ETC2_RG11_EAC ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
781 Записывает в GMetalBufferFormats[PF_G16R16_SNORM ] значение { MTL::PixelFormatRG16Snorm, (uint8)EMetalBufferFormat::RG16Snorm }
782 Записывает в GMetalBufferFormats[PF_R8G8_UINT ] значение { MTL::PixelFormatRG8Uint, (uint8)EMetalBufferFormat::RG8Uint }
783 Записывает в GMetalBufferFormats[PF_R32G32B32_UINT ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
784 Записывает в GMetalBufferFormats[PF_R32G32B32_SINT ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
785 Записывает в GMetalBufferFormats[PF_R32G32B32F ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
786 Записывает в GMetalBufferFormats[PF_R8_SINT ] значение { MTL::PixelFormatR8Sint, (uint8)EMetalBufferFormat::R8Sint }
787 Записывает в GMetalBufferFormats[PF_R64_UINT ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
788 Записывает в GMetalBufferFormats[PF_R9G9B9EXP5 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
789 Записывает в GMetalBufferFormats[PF_P010 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
790 Записывает в GMetalBufferFormats[PF_ASTC_4x4_NORM_RG ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
791 Записывает в GMetalBufferFormats[PF_ASTC_6x6_NORM_RG ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
792 Записывает в GMetalBufferFormats[PF_ASTC_8x8_NORM_RG ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
793 Записывает в GMetalBufferFormats[PF_ASTC_10x10_NORM_RG ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
794 Записывает в GMetalBufferFormats[PF_ASTC_12x12_NORM_RG ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
795 Записывает в GMetalBufferFormats[PF_R8G8B8 ] значение { MTL::PixelFormatInvalid, (uint8)EMetalBufferFormat::Unknown }
796 Операция — static_assert(PF_MAX == 94, "Please setup GMetalBufferFormats properly for the new pixel format");
799 Записывает в GPixelFormats[PF_Unknown ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
800 Записывает в GPixelFormats[PF_A32B32G32R32F ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA32Float
801 Записывает в GPixelFormats[PF_B8G8R8A8 ].PlatformFormat значение (uint32)MTL::PixelFormatBGRA8Unorm
802 Записывает в GPixelFormats[PF_G8 ].PlatformFormat значение (uint32)MTL::PixelFormatR8Unorm
803 Записывает в GPixelFormats[PF_G16 ].PlatformFormat значение (uint32)MTL::PixelFormatR16Unorm
804 Записывает в GPixelFormats[PF_R32G32B32A32_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA32Uint
805 Записывает в GPixelFormats[PF_R16G16_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatRG16Uint
806 Записывает в GPixelFormats[PF_R16G16_SINT ].PlatformFormat значение (uint32)MTL::PixelFormatRG16Sint
807 Записывает в GPixelFormats[PF_R32G32_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatRG32Uint
810 Если (bSupportsD24S8)
812   Записывает в GPixelFormats[PF_DepthStencil].PlatformFormat значение (uint32)MTL::PixelFormatDepth24Unorm_Stencil8
813   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение true
814   Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 4
815   Записывает в GPixelFormats[PF_X24_G8].PlatformFormat значение (uint32)MTL::PixelFormatX24_Stencil8
816   Записывает в GPixelFormats[PF_X24_G8].BlockBytes значение 4
818 Иначе
820   Записывает в GPixelFormats[PF_DepthStencil].PlatformFormat значение (uint32)MTL::PixelFormatDepth32Float_Stencil8
821   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение true
822   Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 5
823   Записывает в GPixelFormats[PF_X24_G8].PlatformFormat значение (uint32)MTL::PixelFormatX32_Stencil8
824   Записывает в GPixelFormats[PF_X24_G8].BlockBytes значение 5
827 Записывает в GPixelFormats[PF_DepthStencil].Supported значение true
828 Записывает в GPixelFormats[PF_X24_G8].Supported значение true
830 Ветка препроцессора — #if PLATFORM_IOS
831   Записывает в GPixelFormats[PF_DXT1 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
832   Записывает в GPixelFormats[PF_DXT1 ].Supported значение false
833   Записывает в GPixelFormats[PF_DXT3 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
834   Записывает в GPixelFormats[PF_DXT3 ].Supported значение false
835   Записывает в GPixelFormats[PF_DXT5 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
836   Записывает в GPixelFormats[PF_DXT5 ].Supported значение false
837   Записывает в GPixelFormats[PF_BC4 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
838   Записывает в GPixelFormats[PF_BC4 ].Supported значение false
839   Записывает в GPixelFormats[PF_BC5 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
840   Записывает в GPixelFormats[PF_BC5 ].Supported значение false
841   Записывает в GPixelFormats[PF_BC6H ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
842   Записывает в GPixelFormats[PF_BC6H ].Supported значение false
843   Записывает в GPixelFormats[PF_BC7 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
844   Записывает в GPixelFormats[PF_BC7 ].Supported значение false
845   Записывает в GPixelFormats[PF_PVRTC2 ].PlatformFormat значение (uint32)MTL::PixelFormatPVRTC_RGBA_2BPP
846   Записывает в GPixelFormats[PF_PVRTC2 ].Supported значение true
847   Записывает в GPixelFormats[PF_PVRTC4 ].PlatformFormat значение (uint32)MTL::PixelFormatPVRTC_RGBA_4BPP
848   Записывает в GPixelFormats[PF_PVRTC4 ].Supported значение true
849   Записывает в GPixelFormats[PF_PVRTC4 ].PlatformFormat значение (uint32)MTL::PixelFormatPVRTC_RGBA_4BPP
850   Записывает в GPixelFormats[PF_PVRTC4 ].Supported значение true
851   Записывает в GPixelFormats[PF_ASTC_4x4 ].PlatformFormat значение (uint32)MTL::PixelFormatASTC_4x4_LDR
852   Записывает в GPixelFormats[PF_ASTC_4x4 ].Supported значение true
853   Записывает в GPixelFormats[PF_ASTC_6x6 ].PlatformFormat значение (uint32)MTL::PixelFormatASTC_6x6_LDR
854   Записывает в GPixelFormats[PF_ASTC_6x6 ].Supported значение true
855   Записывает в GPixelFormats[PF_ASTC_8x8 ].PlatformFormat значение (uint32)MTL::PixelFormatASTC_8x8_LDR
856   Записывает в GPixelFormats[PF_ASTC_8x8 ].Supported значение true
857   Записывает в GPixelFormats[PF_ASTC_10x10 ].PlatformFormat значение (uint32)MTL::PixelFormatASTC_10x10_LDR
858   Записывает в GPixelFormats[PF_ASTC_10x10 ].Supported значение true
859   Записывает в GPixelFormats[PF_ASTC_12x12 ].PlatformFormat значение (uint32)MTL::PixelFormatASTC_12x12_LDR
860   Записывает в GPixelFormats[PF_ASTC_12x12 ].Supported значение true
862   Ветка препроцессора — #if !PLATFORM_TVOS
863     Если (MTLDevice->supportsFamily(MTL::GPUFamilyApple6))
865       Записывает в GPixelFormats[PF_ASTC_4x4_HDR].PlatformFormat значение (uint32)MTL::PixelFormatASTC_4x4_HDR
866       Записывает в GPixelFormats[PF_ASTC_4x4_HDR].Supported значение true
867       Записывает в GPixelFormats[PF_ASTC_6x6_HDR].PlatformFormat значение (uint32)MTL::PixelFormatASTC_6x6_HDR
868       Записывает в GPixelFormats[PF_ASTC_6x6_HDR].Supported значение true
869       Записывает в GPixelFormats[PF_ASTC_8x8_HDR].PlatformFormat значение (uint32)MTL::PixelFormatASTC_8x8_HDR
870       Записывает в GPixelFormats[PF_ASTC_8x8_HDR].Supported значение true
871       Записывает в GPixelFormats[PF_ASTC_10x10_HDR].PlatformFormat значение (uint32)MTL::PixelFormatASTC_10x10_HDR
872       Записывает в GPixelFormats[PF_ASTC_10x10_HDR].Supported значение true
873       Записывает в GPixelFormats[PF_ASTC_12x12_HDR].PlatformFormat значение (uint32)MTL::PixelFormatASTC_12x12_HDR
874       Записывает в GPixelFormats[PF_ASTC_12x12_HDR].Supported значение true
878   Записывает в GPixelFormats[PF_ETC2_RGB ].PlatformFormat значение (uint32)MTL::PixelFormatETC2_RGB8
879   Записывает в GPixelFormats[PF_ETC2_RGB ].Supported значение true
880   Записывает в GPixelFormats[PF_ETC2_RGBA ].PlatformFormat значение (uint32)MTL::PixelFormatEAC_RGBA8
881   Записывает в GPixelFormats[PF_ETC2_RGBA ].Supported значение true
882   Записывает в GPixelFormats[PF_ETC2_R11_EAC ].PlatformFormat значение (uint32)MTL::PixelFormatEAC_R11Unorm
883   Записывает в GPixelFormats[PF_ETC2_R11_EAC ].Supported значение true
884   Записывает в GPixelFormats[PF_ETC2_RG11_EAC ].PlatformFormat значение (uint32)MTL::PixelFormatEAC_RG11Unorm
885   Записывает в GPixelFormats[PF_ETC2_RG11_EAC ].Supported значение true
888   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeX значение 1
889   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeY значение 1
890   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeZ значение 1
891   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockBytes значение 4
892   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].NumComponents значение 3
893   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].PlatformFormat значение (uint32)MTL::PixelFormatBGR10_XR_sRGB
894   Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].Supported значение GRHISupportsHDROutput
896   Записывает в GPixelFormats[PF_FloatRGB ].PlatformFormat значение (uint32)MTL::PixelFormatRG11B10Float
897   Записывает в GPixelFormats[PF_FloatRGB ].BlockBytes значение 4
898   Записывает в GPixelFormats[PF_FloatR11G11B10 ].PlatformFormat значение (uint32)MTL::PixelFormatRG11B10Float
899   Записывает в GPixelFormats[PF_FloatR11G11B10 ].BlockBytes значение 4
900   Записывает в GPixelFormats[PF_FloatR11G11B10 ].Supported значение true
902   Записывает в GPixelFormats[PF_ShadowDepth ].PlatformFormat значение (uint32)MTL::PixelFormatDepth16Unorm
903   Записывает в GPixelFormats[PF_ShadowDepth ].BlockBytes значение 2
904   Записывает в GPixelFormats[PF_ShadowDepth ].Supported значение true
905   Записывает в GPixelFormats[PF_D24 ].PlatformFormat значение (uint32)MTL::PixelFormatDepth32Float
906   Записывает в GPixelFormats[PF_D24 ].Supported значение true
908   Записывает в GPixelFormats[PF_BC5 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
909   Записывает в GPixelFormats[PF_R5G6B5_UNORM ].PlatformFormat значение (uint32)MTL::PixelFormatB5G6R5Unorm
910   Записывает в GPixelFormats[PF_R5G6B5_UNORM ].Supported значение true
911   Записывает в GPixelFormats[PF_B5G5R5A1_UNORM ].PlatformFormat значение (uint32)MTL::PixelFormatBGR5A1Unorm
912   Записывает в GPixelFormats[PF_B5G5R5A1_UNORM ].Supported значение true
913   Ветка препроцессора — #else
914     Записывает в GPixelFormats[PF_DXT1 ].PlatformFormat значение (uint32)MTL::PixelFormatBC1_RGBA
915     Записывает в GPixelFormats[PF_DXT3 ].PlatformFormat значение (uint32)MTL::PixelFormatBC2_RGBA
916     Записывает в GPixelFormats[PF_DXT5 ].PlatformFormat значение (uint32)MTL::PixelFormatBC3_RGBA
918     Записывает в GPixelFormats[PF_FloatRGB ].PlatformFormat значение (uint32)MTL::PixelFormatRG11B10Float
919     Записывает в GPixelFormats[PF_FloatRGB ].BlockBytes значение 4
922     Записывает в GPixelFormats[PF_FloatR11G11B10 ].PlatformFormat значение (uint32)MTL::PixelFormatRG11B10Float
923     Записывает в GPixelFormats[PF_FloatR11G11B10 ].BlockBytes значение 4
924     Записывает в GPixelFormats[PF_FloatR11G11B10 ].Supported значение true
926     Если (GRHIVendorId == (uint32)EGpuVendorId::Apple)
928       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeX значение 1
929       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeY значение 1
930       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeZ значение 1
931       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockBytes значение 4
932       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].NumComponents значение 3
933       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].PlatformFormat значение (uint32)MTL::PixelFormatBGR10_XR_sRGB
934       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].Supported значение GRHISupportsHDROutput
936     Иначе
938       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeX значение 1
939       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeY значение 1
940       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockSizeZ значение 1
941       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].BlockBytes значение 8
942       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].NumComponents значение 4
943       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Float
944       Записывает в GPixelFormats[PF_PLATFORM_HDR_0 ].Supported значение GRHISupportsHDROutput
947     Если (bSupportsD16)
949       Записывает в GPixelFormats[PF_ShadowDepth ].PlatformFormat значение (uint32)MTL::PixelFormatDepth16Unorm
950       Записывает в GPixelFormats[PF_ShadowDepth ].BlockBytes значение 2
952     Иначе
954       Записывает в GPixelFormats[PF_ShadowDepth ].PlatformFormat значение (uint32)MTL::PixelFormatDepth32Float
955       Записывает в GPixelFormats[PF_ShadowDepth ].BlockBytes значение 4
957     Записывает в GPixelFormats[PF_ShadowDepth ].Supported значение true
958     Если (bSupportsD24S8)
960       Записывает в GPixelFormats[PF_D24 ].PlatformFormat значение (uint32)MTL::PixelFormatDepth24Unorm_Stencil8
962     Иначе
964       Записывает в GPixelFormats[PF_D24 ].PlatformFormat значение (uint32)MTL::PixelFormatDepth32Float
966     Записывает в GPixelFormats[PF_D24 ].Supported значение true
967     Записывает в GPixelFormats[PF_BC4 ].Supported значение true
968     Записывает в GPixelFormats[PF_BC4 ].PlatformFormat значение (uint32)MTL::PixelFormatBC4_RUnorm
969     Записывает в GPixelFormats[PF_BC5 ].Supported значение true
970     Записывает в GPixelFormats[PF_BC5 ].PlatformFormat значение (uint32)MTL::PixelFormatBC5_RGUnorm
971     Записывает в GPixelFormats[PF_BC6H ].Supported значение true
972     Записывает в GPixelFormats[PF_BC6H ].PlatformFormat значение (uint32)MTL::PixelFormatBC6H_RGBUfloat
973     Записывает в GPixelFormats[PF_BC7 ].Supported значение true
974     Записывает в GPixelFormats[PF_BC7 ].PlatformFormat значение (uint32)MTL::PixelFormatBC7_RGBAUnorm
975     Записывает в GPixelFormats[PF_R5G6B5_UNORM ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
976     Записывает в GPixelFormats[PF_B5G5R5A1_UNORM ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
978 Записывает в GPixelFormats[PF_UYVY ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
979 Записывает в GPixelFormats[PF_FloatRGBA ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Float
980 Записывает в GPixelFormats[PF_FloatRGBA ].BlockBytes значение 8
982 Записывает в GPixelFormats[PF_R32_FLOAT ].PlatformFormat значение (uint32)MTL::PixelFormatR32Float
984 Если (MTLDevice->supportsFamily(MTL::GPUFamilyApple9))
986   Вызывает EnumAddFlags(GPixelFormats[PF_R32_FLOAT].Capabilities, EPixelFormatCapabilities::TextureFilterable)
989 Записывает в GPixelFormats[PF_G16R16 ].PlatformFormat значение (uint32)MTL::PixelFormatRG16Unorm
990 Записывает в GPixelFormats[PF_G16R16 ].Supported значение true
992 Вызывает EnumAddFlags(GPixelFormats[PF_G16R16].Capabilities, EPixelFormatCapabilities::TextureFilterable)
994 Записывает в GPixelFormats[PF_G16R16F ].PlatformFormat значение (uint32)MTL::PixelFormatRG16Float
995 Записывает в GPixelFormats[PF_G16R16F_FILTER ].PlatformFormat значение (uint32)MTL::PixelFormatRG16Float
996 Записывает в GPixelFormats[PF_G32R32F ].PlatformFormat значение (uint32)MTL::PixelFormatRG32Float
997 Записывает в GPixelFormats[PF_A2B10G10R10 ].PlatformFormat значение (uint32)MTL::PixelFormatRGB10A2Unorm
998 Записывает в GPixelFormats[PF_A16B16G16R16 ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Unorm
999 Записывает в GPixelFormats[PF_R16F ].PlatformFormat значение (uint32)MTL::PixelFormatR16Float
1000 Записывает в GPixelFormats[PF_R16F_FILTER ].PlatformFormat значение (uint32)MTL::PixelFormatR16Float
1001 Записывает в GPixelFormats[PF_V8U8 ].PlatformFormat значение (uint32)MTL::PixelFormatRG8Snorm
1002 Записывает в GPixelFormats[PF_A1 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1006 Записывает в GPixelFormats[PF_A8 ].PlatformFormat значение (uint32)MTL::PixelFormatR8Unorm
1007 Записывает в GPixelFormats[PF_R32_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatR32Uint
1008 Записывает в GPixelFormats[PF_R32_SINT ].PlatformFormat значение (uint32)MTL::PixelFormatR32Sint
1009 Записывает в GPixelFormats[PF_R16G16B16A16_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Uint
1010 Записывает в GPixelFormats[PF_R16G16B16A16_SINT ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Sint
1011 Записывает в GPixelFormats[PF_R8G8B8A8 ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA8Unorm
1012 Записывает в GPixelFormats[PF_A8R8G8B8 ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA8Unorm
1013 Записывает в GPixelFormats[PF_R8G8B8A8_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA8Uint
1014 Записывает в GPixelFormats[PF_R8G8B8A8_SNORM ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA8Snorm
1015 Записывает в GPixelFormats[PF_R8G8 ].PlatformFormat значение (uint32)MTL::PixelFormatRG8Unorm
1016 Записывает в GPixelFormats[PF_R16_SINT ].PlatformFormat значение (uint32)MTL::PixelFormatR16Sint
1017 Записывает в GPixelFormats[PF_R16_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatR16Uint
1018 Записывает в GPixelFormats[PF_R8_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatR8Uint
1019 Записывает в GPixelFormats[PF_R8 ].PlatformFormat значение (uint32)MTL::PixelFormatR8Unorm
1021 Записывает в GPixelFormats[PF_R16G16B16A16_UNORM ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Unorm
1022 Записывает в GPixelFormats[PF_R16G16B16A16_SNORM ].PlatformFormat значение (uint32)MTL::PixelFormatRGBA16Snorm
1024 Записывает в GPixelFormats[PF_NV12 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1025 Записывает в GPixelFormats[PF_NV12 ].Supported значение false
1027 Записывает в GPixelFormats[PF_G16R16_SNORM ].PlatformFormat значение (uint32)MTL::PixelFormatRG16Snorm
1028 Записывает в GPixelFormats[PF_R8G8_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatRG8Uint
1029 Записывает в GPixelFormats[PF_R32G32B32_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1030 Записывает в GPixelFormats[PF_R32G32B32_UINT ].Supported значение false
1031 Записывает в GPixelFormats[PF_R32G32B32_SINT ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1032 Записывает в GPixelFormats[PF_R32G32B32_SINT ].Supported значение false
1033 Записывает в GPixelFormats[PF_R32G32B32F ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1034 Записывает в GPixelFormats[PF_R32G32B32F ].Supported значение false
1035 Записывает в GPixelFormats[PF_R8_SINT ].PlatformFormat значение (uint32)MTL::PixelFormatR8Sint
1036 Записывает в GPixelFormats[PF_R64_UINT ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1037 Записывает в GPixelFormats[PF_R64_UINT ].Supported значение false
1038 Записывает в GPixelFormats[PF_R9G9B9EXP5 ].PlatformFormat значение (uint32)MTL::PixelFormatInvalid
1039 Записывает в GPixelFormats[PF_R9G9B9EXP5 ].Supported значение false
1041 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
1042   Цикл — for (uint32 i = 0; i < PF_MAX; i++)
1044     Вызывает checkf((NS::UInteger)GMetalBufferFormats[i].LinearTextureFormat != NS::UIntegerMax, TEXT("Metal linear texture format for pixel-format %s (%d) is not configured!"), GPixelFormats[i].Name, i)
1045     Вызывает checkf(GMetalBufferFormats[i].DataFormat != 255, TEXT("Metal data buffer format for pixel-format %s (%d) is not configured!"), GPixelFormats[i].Name, i)
1049 Вызывает RHIInitDefaultPixelFormatCapabilities()
1051 Если (MTLDevice->supportsFamily(MTL::GPUFamilyApple2) && !MTLDevice->supportsFamily(MTL::GPUFamilyApple3))
1053   Вызывает UE_LOGF(LogMetal, Display, "Detected GPUFamilyApple2 device.")
1054   Вызывает EnumRemoveFlags(GPixelFormats[PF_A2B10G10R10].Capabilities, EPixelFormatCapabilities::UAV)
1055   Вызывает EnumRemoveFlags(GPixelFormats[PF_FloatRGB].Capabilities, EPixelFormatCapabilities::UAV)
1056   Вызывает EnumRemoveFlags(GPixelFormats[PF_FloatR11G11B10].Capabilities, EPixelFormatCapabilities::UAV)
1057   Вызывает EnumRemoveFlags(GPixelFormats[PF_R9G9B9EXP5].Capabilities, EPixelFormatCapabilities::UAV)
1060 Объявляет — auto AddTypedUAVSupport = [](EPixelFormat InPixelFormat) { EnumAddFlags(GPixelFormats[InPixelFormat].Capabilities, EPixelFormatCapabilities::TypedUAVLoad | EPixelFormatCapabilities::TypedUAVStore); };
1065 Выбор ветви — switch (MTLDevice->readWriteTextureSupport())
1067   Ветка MTL::ReadWriteTextureTier2
1068     Вызывает AddTypedUAVSupport(PF_A32B32G32R32F)
1069     Вызывает AddTypedUAVSupport(PF_R32G32B32A32_UINT)
1070     Вызывает AddTypedUAVSupport(PF_FloatRGBA)
1071     Вызывает AddTypedUAVSupport(PF_R16G16B16A16_UINT)
1072     Вызывает AddTypedUAVSupport(PF_R16G16B16A16_SINT)
1073     Вызывает AddTypedUAVSupport(PF_R8G8B8A8)
1074     Вызывает AddTypedUAVSupport(PF_R8G8B8A8_UINT)
1075     Вызывает AddTypedUAVSupport(PF_R16F)
1076     Вызывает AddTypedUAVSupport(PF_R16_UINT)
1077     Вызывает AddTypedUAVSupport(PF_R16_SINT)
1078     Вызывает AddTypedUAVSupport(PF_R8)
1079     Вызывает AddTypedUAVSupport(PF_R8_UINT)
1082     Если (GRHISupportsAtomicUInt64)
1084       Вызывает AddTypedUAVSupport(PF_FloatR11G11B10)
1088   Ветка MTL::ReadWriteTextureTier1
1089     Вызывает AddTypedUAVSupport(PF_R32_FLOAT)
1090     Вызывает AddTypedUAVSupport(PF_R32_UINT)
1091     Вызывает AddTypedUAVSupport(PF_R32_SINT)
1094   Ветка MTL::ReadWriteTextureTierNone
1095     Выходит из ближайшего цикла или switch — break;
1096 Операция — ;
1098 Ветка препроцессора — #if PLATFORM_MAC
1099   Если (GPUDesc.GPUVendorId == GRHIVendorId)
1101     Вызывает UE_LOGF(LogMetal, Display, "      Vendor ID: %d", GPUDesc.GPUVendorId)
1102     Вызывает UE_LOGF(LogMetal, Display, "      Device ID: %d", GPUDesc.GPUDeviceId)
1103     Вызывает UE_LOGF(LogMetal, Display, "      VRAM (MB): %d", GPUDesc.GPUMemoryMB)
1105   Иначе
1107     Вызывает UE_LOGF(LogMetal, Warning, "GPU descriptor (%ls) from IORegistry failed to match Metal (%ls)", *FString(GPUDesc.GPUName), *GRHIAdapterName)
1111 Ветка препроцессора — #if PLATFORM_MAC
1112   Если (!FPlatformProcess::IsSandboxedApplication())
1115     Объявляет — const FString BinaryPSOsDir = FPaths::ProjectSavedDir() / TEXT("BinaryPSOs");
1116     Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*BinaryPSOsDir)
1120 Ветка препроцессора — #if METAL_RHI_RAYTRACING
1121   Если (Device->SupportsFeature(EMetalFeaturesRayTracing))
1123     Если (!FParse::Param(FCommandLine::Get(), TEXT("noraytracing")))
1125       Записывает в GRHISupportsRayTracing значение RHISupportsRayTracing(GMaxRHIShaderPlatform)
1126       Записывает в GRHISupportsRayTracingShaders значение RHISupportsRayTracingShaders(GMaxRHIShaderPlatform) && UE::RHICore::AreRayTracingShadersEnabled()
1128       Записывает в GRHISupportsRayTracingPSOAdditions значение false
1129       Записывает в GRHISupportsRayTracingAMDHitToken значение false
1131       Записывает в GRHISupportsInlineRayTracing значение GRHISupportsRayTracing && RHISupportsInlineRayTracing(GMaxRHIShaderPlatform)
1133     Иначе
1135       Записывает в GRHISupportsRayTracing значение false
1138     Записывает в GRHISupportsInlineRayTracing значение GRHISupportsRayTracing && RHISupportsInlineRayTracing(GMaxRHIShaderPlatform)
1139     Записывает в GRHISupportsRayTracingDispatchIndirect значение true
1141     Записывает в GRHIRayTracingAccelerationStructureAlignment значение Device->GetDevice()->heapAccelerationStructureSizeAndAlign(NS::UInteger(0)).align
1142     Записывает в GRHIRayTracingScratchBufferAlignment значение 256
1143     Записывает в GRHIRayTracingInstanceDescriptorSize значение uint32(sizeof(MTL::IndirectAccelerationStructureInstanceDescriptor))
1144     Записывает в GRHIGlobals.RayTracing.RequiresSeparateHitGroupContributionsBuffer значение true
1146     Вызывает check(sizeof(MTLIndirectAccelerationStructureInstanceDescriptor) == sizeof(MTL::IndirectAccelerationStructureInstanceDescriptor))
1148     Объявляет — static auto CVarRayTracingAllowCompaction = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Metal.RayTracing.AllowCompaction"));
1149     Записывает в GRHIGlobals.RayTracing.SupportsAccelerationStructureCompaction значение CVarRayTracingAllowCompaction->GetInt() != 0
1150     Записывает в GRHIGlobals.RayTracing.RequiresInlineRayTracingSBT значение true
1154 Записывает в GDynamicRHI значение this
1157 Вызывает InitializeSubmissionPipe()
1159 Записывает в GIsMetalInitialized значение true
1161 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1162   Записывает в CompilerInstance значение IRCompilerCreate()
1165 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1166   Если (GRHIGlobals.bSupportsBindless)
1168     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device->GetBindlessDescriptorManager();
1169     Вызывает BindlessDescriptorManager->Init()
```

<a id="sym-1168643"></a>

## FMetalDynamicRHI::FMetalDynamicRHI::__anon642746cf0102

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1061 · function

```
FMetalDynamicRHI::FMetalDynamicRHI::__anon642746cf0102(EPixelFormat InPixelFormat)
```

Лямбда AST · строки 1061–1063

```
1060 Захват лямбды — []
1062 Вызывает EnumAddFlags(GPixelFormats[InPixelFormat].Capabilities, EPixelFormatCapabilities::TypedUAVLoad | EPixelFormatCapabilities::TypedUAVStore)
```

<a id="sym-1168644"></a>

## FMetalDynamicRHI::~FMetalDynamicRHI

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1174 · function

```
FMetalDynamicRHI::~FMetalDynamicRHI()
```

AST · строки 1174–1190

```
1176 Вызывает check(IsInGameThread() && IsInRenderingThread())
1178 Вызывает RHIBlockUntilGPUIdle()
1179 Вызывает ShutdownSubmissionPipe()
1181 Записывает в GIsMetalInitialized значение false
1182 Записывает в GIsRHIInitialized значение false
1185 Вызывает FRenderResource::ReleaseRHIForAllResources()
1187 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1188   Вызывает IRCompilerDestroy(CompilerInstance)
```

<a id="sym-1168645"></a>

## FMetalDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1192 · function

```
FDynamicRHI::FRHICalcTextureSizeResult FMetalDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

AST · строки 1192–1198

```
1194 Объявляет — FDynamicRHI::FRHICalcTextureSizeResult Result;
1195 Записывает в Result.Size значение Desc.CalcMemorySizeEstimate(FirstMipIndex)
1196 Записывает в Result.Align значение 0
1197 Возвращает Result
```

<a id="sym-1168646"></a>

## FMetalDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1200 · function

```
uint64 FMetalDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

AST · строки 1200–1203

```
1202 Возвращает Device->GetDevice()->minimumLinearTextureAlignmentForPixelFormat((MTL::PixelFormat)GMetalBufferFormats[Format].LinearTextureFormat)
```

<a id="sym-1168647"></a>

## FMetalDynamicRHI::Init

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1205 · function

```
void FMetalDynamicRHI::Init()
```

AST · строки 1205–1209

```
1207 Вызывает FRenderResource::InitPreRHIResources()
1208 Записывает в GIsRHIInitialized значение true
```

<a id="sym-1168648"></a>

## FMetalDynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1211 · function

```
void FMetalDynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1211–1224

```
1213 Вызывает RHICmdList.EnqueueLambdaMultiPipe(ERHIPipeline::Graphics, FRHICommandListBase::EThreadFence::Enabled, TEXT("Metal EndFrame"), [this](FMetalContextArray const& Contexts) { MTL_SCOPED_AUTORELEASE_POOL; #if METAL_RHI_RAYTRACING Device->UpdateRayTracing(*Contexts[ERHIPipeline::Graphics]); #endif // METAL_RHI_RAYTRACING })
1223 Вызывает FDynamicRHI::RHIEndFrame_RenderThread(RHICmdList)
```

<a id="sym-1168649"></a>

## FMetalDynamicRHI::RHIEndFrame_RenderThread::__anon642746cf0202

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1215 · function

```
FMetalDynamicRHI::RHIEndFrame_RenderThread::__anon642746cf0202(FMetalContextArray const& Contexts)
```

Лямбда AST · строки 1215–1221

```
1214 Захват лямбды — [this]
1216 Операция — MTL_SCOPED_AUTORELEASE_POOL
1218 Ветка препроцессора — #if METAL_RHI_RAYTRACING
1219   Вызывает Device->UpdateRayTracing(*Contexts[ERHIPipeline::Graphics])
```

<a id="sym-1168650"></a>

## FMetalDynamicRHI::RHIEndFrame

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1226 · function

```
void FMetalDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 1226–1258

```
1229 Вызывает Device->IncrementFrameRHIThread()
1230 Вызывает Device->GarbageCollect()
1233 Объявляет — auto Lambda = [this, OldTiming = MoveTemp(CurrentTimingPerQueue)]() { TArray<UE::RHI::GPUProfiler::FEventStream, TInlineAllocator<GMetalMaxNumQueues>> Streams; for (auto const& Timing : OldTiming) { Streams.Add(MoveTemp(Timing->EventStream)); } UE::RHI::GPUProfiler::ProcessEvents(Streams); };
1244 Вызывает EnqueueEndOfPipeTask(MoveTemp(Lambda), [&](FMetalPayload& Payload) { // Modify the payloads the EOP task will submit to include // a new timing struct and a frame boundary event. Payload.Timing = CurrentTimingPerQueue.CreateNew(Payload.Queue); ERHIPipeline Pipeline = ERHIPipeline::Graphics; Payload.EndFrameEvent = UE::RHI::GPUProfiler::FEvent::FFrameBoundary(Pipeline, Args, 0); })
1257 Вызывает ProcessInterruptQueueUntil(nullptr)
```

<a id="sym-1168651"></a>

## FMetalDynamicRHI::RHIEndFrame::__anon642746cf0302

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1234 · function

```
FMetalDynamicRHI::RHIEndFrame::__anon642746cf0302()
```

Лямбда AST · строки 1234–1242

```
1233 Захват лямбды — [this, OldTiming = MoveTemp(CurrentTimingPerQueue)]
1235 Объявляет — TArray<UE::RHI::GPUProfiler::FEventStream, TInlineAllocator<GMetalMaxNumQueues>> Streams;
1236 Перебор — for (auto const& Timing : OldTiming)
1238   Вызывает Streams.Add(MoveTemp(Timing->EventStream))
1241 Вызывает UE::RHI::GPUProfiler::ProcessEvents(Streams)
```

<a id="sym-1168652"></a>

## FMetalDynamicRHI::RHIEndFrame::__anon642746cf0402

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1245 · function

```
FMetalDynamicRHI::RHIEndFrame::__anon642746cf0402(FMetalPayload& Payload)
```

Лямбда AST · строки 1245–1253

```
1244 Захват лямбды — [&]
1248 Записывает в Payload.Timing значение CurrentTimingPerQueue.CreateNew(Payload.Queue)
1250 Объявляет — ERHIPipeline Pipeline = ERHIPipeline::Graphics;
1252 Записывает в Payload.EndFrameEvent значение UE::RHI::GPUProfiler::FEvent::FFrameBoundary(Pipeline, Args, 0)
```

<a id="sym-1168653"></a>

## FMetalRHICommandContext::RHIBeginBreadcrumbGPU

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1261 · function

```
void FMetalRHICommandContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1261–1298

```
1263 Ветка препроцессора — #if ENABLE_METAL_GPUEVENTS
1264   Если (ShouldEmitBreadcrumbs())
1266     Операция — MTL_SCOPED_AUTORELEASE_POOL
1269     Объявляет — FRHIBreadcrumb::FBuffer Buffer;
1270     Объявляет — TCHAR const* Name = Breadcrumb->GetTCHAR(Buffer);
1272     Вызывает CurrentEncoder.PushDebugGroup(NS::String::string(TCHAR_TO_UTF8(Name), NS::UTF8StringEncoding))
1277 Ветка препроцессора — #if ENABLE_METAL_GPUPROFILE
1278   Если (!CurrentEncoder.IsParallelEncoding())
1280     Если (!CurrentEncoder.GetCommandBuffer())
1282       Вызывает StartCommandBuffer()
1285     Объявляет — FMetalCommandBuffer* CmdBuffer = CurrentEncoder.GetCommandBuffer();
1288     Если (Device.SupportsFeature(EMetalFeaturesStageCounterSampling))
1290       Объявляет — TRefCountPtr<FMetalBreadcrumbInstance> Instance = FMetalBreadcrumbProfiler::GetInstance()->GetBreadcrumbEvent(Breadcrumb, bWithinRenderPass);
1291       Записывает в Instance->TimestampTOP значение &CmdBuffer->EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb>(Breadcrumb).GPUTimestampTOP
1292       Записывает в *Instance->TimestampTOP значение 0
1293       Записывает в Instance->BeginCmdBuffer значение CmdBuffer
1294       Вызывает CmdBuffer->BeginBreadcrumb(Instance)
```

<a id="sym-1168654"></a>

## FMetalRHICommandContext::RHIEndBreadcrumbGPU

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1300 · function

```
void FMetalRHICommandContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1300–1331

```
1302 Ветка препроцессора — #if ENABLE_METAL_GPUPROFILE
1303   Если (!CurrentEncoder.IsParallelEncoding())
1305     Если (!CurrentEncoder.GetCommandBuffer())
1307       Вызывает StartCommandBuffer()
1310     Объявляет — FMetalCommandBuffer* CmdBuffer = CurrentEncoder.GetCommandBuffer();
1312     Если (Device.SupportsFeature(EMetalFeaturesStageCounterSampling))
1314       Объявляет — TRefCountPtr<FMetalBreadcrumbInstance> Instance = FMetalBreadcrumbProfiler::GetInstance()->GetBreadcrumbEvent(Breadcrumb, bWithinRenderPass);
1315       Записывает в Instance->TimestampBOP значение &CmdBuffer->EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb>(Breadcrumb).GPUTimestampBOP
1316       Записывает в *Instance->TimestampBOP значение 0
1317       Вызывает CmdBuffer->EndBreadcrumb(Instance)
1322 Ветка препроцессора — #if ENABLE_METAL_GPUEVENTS
1323   Если (ShouldEmitBreadcrumbs())
1325     Операция — MTL_SCOPED_AUTORELEASE_POOL
1327     Вызывает CurrentEncoder.PopDebugGroup()
```

<a id="sym-1168655"></a>

## FMetalDynamicRHI::RHIGetSupportedResolution

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1334 · function

```
void FMetalDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 1334–1347

```
1336 Ветка препроцессора — #if PLATFORM_MAC
1337   Объявляет — CGDisplayModeRef DisplayMode = FMacPlatformMiscEx::GetSupportedDisplayMode(kCGDirectMainDisplay, Width, Height);
1338   Если (DisplayMode)
1340     Записывает в Width значение CGDisplayModeGetWidth(DisplayMode)
1341     Записывает в Height значение CGDisplayModeGetHeight(DisplayMode)
1342     Вызывает CGDisplayModeRelease(DisplayMode)
1344   Ветка препроцессора — #else
1345     Вызывает UE_LOGF(LogMetal, Warning, "RHIGetSupportedResolution unimplemented!")
```

<a id="sym-1168656"></a>

## FMetalDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1349 · function

```
bool FMetalDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 1349–1431

```
1351 Ветка препроцессора — #if PLATFORM_MAC
1352   Объявляет — const int32 MinAllowableResolutionX = 0;
1353   Объявляет — const int32 MinAllowableResolutionY = 0;
1354   Объявляет — const int32 MaxAllowableResolutionX = 10480;
1355   Объявляет — const int32 MaxAllowableResolutionY = 10480;
1356   Объявляет — const int32 MinAllowableRefreshRate = 0;
1357   Объявляет — const int32 MaxAllowableRefreshRate = 10480;
1359   Объявляет — CFArrayRef AllModes = CGDisplayCopyAllDisplayModes(kCGDirectMainDisplay, NULL);
1360   Если (AllModes)
1362     Объявляет — const int32 NumModes = CFArrayGetCount(AllModes);
1363     Объявляет — const int32 Scale = (int32)FMacApplication::GetPrimaryScreenBackingScaleFactor();
1365     Цикл — for (int32 Index = 0; Index < NumModes; Index++)
1367       Объявляет — const CGDisplayModeRef Mode = (const CGDisplayModeRef)CFArrayGetValueAtIndex(AllModes, Index);
1368       Объявляет — const int32 Width = (int32)CGDisplayModeGetWidth(Mode) / Scale;
1369       Объявляет — const int32 Height = (int32)CGDisplayModeGetHeight(Mode) / Scale;
1370       Объявляет — const int32 RefreshRate = (int32)CGDisplayModeGetRefreshRate(Mode);
1372       Если (Width >= MinAllowableResolutionX && Width <= MaxAllowableResolutionX && Height >= MinAllowableResolutionY && Height <= MaxAllowableResolutionY)
1374         Объявляет — bool bAddIt = true;
1375         Если (bIgnoreRefreshRate == false)
1377           Если (RefreshRate < MinAllowableRefreshRate || RefreshRate > MaxAllowableRefreshRate)
1379             Переходит к следующей итерации — continue;
1382         Иначе
1385           Цикл — for (int32 CheckIndex = 0; CheckIndex < Resolutions.Num(); CheckIndex++)
1387             Объявляет — FScreenResolutionRHI& CheckResolution = Resolutions[CheckIndex];
1388             Если ((CheckResolution.Width == Width) && (CheckResolution.Height == Height))
1392               Записывает в bAddIt значение false
1393               Выходит из ближайшего цикла или switch — break;
1396             Иначе
1396               Если ((CheckResolution.Width == Width) && (CheckResolution.Height != Height))
1399                 Записывает в bAddIt значение false
1400                 Если (Height < CheckResolution.Height)
1403                   Записывает в CheckResolution.Height значение Height
1405                 Выходит из ближайшего цикла или switch — break;
1410         Если (bAddIt)
1413           Объявляет — const int32 Temp2Index = Resolutions.AddZeroed();
1414           Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions[Temp2Index];
1416           Записывает в ScreenResolution.Width значение Width
1417           Записывает в ScreenResolution.Height значение Height
1418           Записывает в ScreenResolution.RefreshRate значение RefreshRate
1423     Вызывает CFRelease(AllModes)
1426   Возвращает true
1427   Ветка препроцессора — #else
1428     Вызывает UE_LOGF(LogMetal, Warning, "RHIGetAvailableResolutions unimplemented!")
1429     Возвращает false
```

<a id="sym-1168657"></a>

## FMetalDynamicRHI::RHIGetNativeDevice

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1433 · function

```
void * FMetalDynamicRHI::RHIGetNativeDevice()
```

AST · строки 1433–1436

```
1435 Возвращает (void*)Device->GetDevice()
```

<a id="sym-1168658"></a>

## FMetalDynamicRHI::RHIGetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1438 · function

```
MTL::Device * FMetalDynamicRHI::RHIGetDevice()
```

Возвращает результат Device->GetDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1438–1441

```
1440 Возвращает Device->GetDevice()
```

<a id="sym-1168659"></a>

## FMetalDynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1443 · function

```
void * FMetalDynamicRHI::RHIGetNativeGraphicsQueue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1443–1446

```
1445 Возвращает nullptr
```

<a id="sym-1168660"></a>

## FMetalDynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1448 · function

```
void * FMetalDynamicRHI::RHIGetNativeComputeQueue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1448–1451

```
1450 Возвращает nullptr
```

<a id="sym-1168661"></a>

## FMetalDynamicRHI::RHIGetPlatformTextureMaxSampleCount

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1453 · function

```
uint16 FMetalDynamicRHI::RHIGetPlatformTextureMaxSampleCount()
```

AST · строки 1453–1471

```
1455 Объявляет — TArray<ECompositingSampleCount::Type> SamplesArray{ ECompositingSampleCount::Type::One, ECompositingSampleCount::Type::Two, ECompositingSampleCount::Type::Four, ECompositingSampleCount::Type::Eight };
1457 Объявляет — uint16 PlatformMaxSampleCount = ECompositingSampleCount::Type::One;
1458 Цикл — for (auto sampleIt = SamplesArray.CreateConstIterator(); sampleIt; ++sampleIt)
1460   Объявляет — int sample = *sampleIt;
1462   Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_MAC
1463     Если (!Device->GetDevice()->supportsTextureSampleCount(sample))
1465       Выходит из ближайшего цикла или switch — break;
1467     Записывает в PlatformMaxSampleCount значение sample
1470 Возвращает PlatformMaxSampleCount
```

<a id="sym-1168662"></a>

## FMetalDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1473 · function

```
void FMetalDynamicRHI::RHIBlockUntilGPUIdle()
```

AST · строки 1473–1500

```
1476 Объявляет — TArray<FMetalPayload*> Payloads;
1477 Вызывает Payloads.Reserve(int32(EMetalQueueType::Count))
1479 Объявляет — TArray<FMetalSyncPointRef, TInlineAllocator<(uint32)EMetalQueueType::Count>> SyncPoints;
1481 Цикл — for (uint32 QueueTypeIndex = 0; QueueTypeIndex < (uint32)EMetalQueueType::Count; ++QueueTypeIndex)
1483   Объявляет — FMetalSyncPointRef SyncPoint = FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU);
1485   Объявляет — FMetalPayload* Payload = new FMetalPayload(Device->GetCommandQueue((EMetalQueueType)QueueTypeIndex));
1486   Вызывает Payload->SyncPointsToSignal.Add(SyncPoint)
1487   Записывает в Payload->bAlwaysSignal значение true
1489   Вызывает Payloads.Add(Payload)
1490   Вызывает SyncPoints.Add(SyncPoint)
1493 Вызывает SubmitPayloads(MoveTemp(Payloads))
1496 Перебор — for (FMetalSyncPointRef& SyncPoint : SyncPoints)
1498   Вызывает SyncPoint->Wait()
```

<a id="sym-1168663"></a>

## FMetalDynamicRHI::RHIGetDefaultContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1502 · function

```
IRHICommandContext * FMetalDynamicRHI::RHIGetDefaultContext()
```

AST · строки 1502–1507

```
1506 Возвращает static_cast<IRHICommandContext*>(&GDynamicRHI->RHIGetCommandContext(ERHIPipeline::Graphics)->GetLowestLevelContext())
```

<a id="sym-1168664"></a>

## FMetalDynamicRHI::RHIGetCommandContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1509 · function

```
IRHIComputeContext * FMetalDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

AST · строки 1509–1520

```
1511 Объявляет — FMetalRHICommandContext* Context = MetalCommandContextPool.Pop();
1512 Если (!Context)
1514   Записывает в Context значение new FMetalRHICommandContext(*Device)
1517 Вызывает Context->ResetContext()
1519 Возвращает static_cast<IRHIComputeContext*>(Context)
```

<a id="sym-1168665"></a>

## FMetalDynamicRHI::RHIGetParallelCommandContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1522 · function

```
IRHICommandContext * FMetalDynamicRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

AST · строки 1522–1536

```
1524 Вызывает check(GRHISupportsParallelRHIExecute)
1526 Объявляет — FMetalRHICommandContext* Context = MetalCommandContextPool.Pop();
1527 Если (!Context)
1529   Записывает в Context значение new FMetalRHICommandContext(*Device)
1532 Вызывает Context->ResetContext()
1533 Вызывает Context->SetupParallelContext(&ParallelRenderPass)
1535 Возвращает Context
```

<a id="sym-1168666"></a>

## FMetalPlatformCommandList::~FMetalPlatformCommandList

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1541 · function

```
FMetalPlatformCommandList::~FMetalPlatformCommandList()
```

AST · строки 1541–1541

```
1541 Пустое тело функции.
```

<a id="sym-1168667"></a>

## FMetalDynamicRHI::RHIProcessDeleteQueue

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1545 · function

```
void FMetalDynamicRHI::RHIProcessDeleteQueue()
```

AST · строки 1545–1629

```
1547 Объявляет — FScopeLock Lock(&ObjectsToDeleteCS);
1548 Объявляет — TArray<FMetalDeferredDeleteObject> Objects = MoveTemp(ObjectsToDelete);
1550 Если (!Objects.Num())
1552   Завершает вызов без значения
1555 Вызывает EnqueueEndOfPipeTask([this, LocalDeleteObjects = MoveTemp(Objects)]() mutable { for(FMetalDeferredDeleteObject& Object : LocalDeleteObjects) { switch (Object.Storage.GetIndex()) { case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<NS::Object*>(): { Object.Storage.Get<NS::Object*>()->release(); break; } case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FMetalBufferPtr>(): { FMetalBufferPtr Buffer = Object.Storage.Get<FMetalBufferPtr>(); Buffer->MarkDeleted(); break; } case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<MTLTexturePtr>(): { MTLTexturePtr Texture = Object.Storage.Get<MTLTexturePtr>(); if (!Texture->buffer() && !Texture->parentTexture()) { Device->GetResourceHeap().ReleaseTexture(nullptr, Texture); } break; } #if METAL_RHI_RAYTRACING case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FMetalAccelerationStructure*>(): { FMetalAccelerationStructure* AS = Object.Storage.Get<FMetalAccelerationStructure*>(); Device->GetResourceHeap().ReleaseAccelerationStructure(AS); break; } #endif #if PLATFORM_SUPPORTS_BINDLESS_RENDERING case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FRHIDescriptorHandle>(): { FRHIDescriptorHandle Handle = Object.Storage.Get<FRHIDescriptorHandle>(); FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device->GetBindlessDescriptorManager(); check(BindlessDescriptorManager); BindlessDescriptorManager->FreeDescriptor(Handle); break; } #endif case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FMetalFence*>(): { FMetalFence* Fence = Object.Storage.Get<FMetalFence*>(); FMetalFencePool::Get().ReleaseFence(Fence); break; } case FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<TUniqueFunction<void()>*>(): { TUniqueFunction<void()>* Func = Object.Storage.Get<TUniqueFunction<void()>*>(); (*Func)(); delete Func; break; } default: { checkNoEntry(); } } } Device->DrainHeap(); })
```

<a id="sym-1168668"></a>

## FMetalDynamicRHI::RHIProcessDeleteQueue::__anon642746cf0502

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1556 · function

```
FMetalDynamicRHI::RHIProcessDeleteQueue::__anon642746cf0502()
```

Лямбда AST · строки 1556–1628

```
1555 Захват лямбды — [this, LocalDeleteObjects = MoveTemp(Objects)]
1557 Перебор — for(FMetalDeferredDeleteObject& Object : LocalDeleteObjects)
1559   Выбор ветви — switch (Object.Storage.GetIndex())
1561     Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<NS::Object*>()
1563       Вызывает Object.Storage.Get<NS::Object*>()->release()
1564       Выходит из ближайшего цикла или switch — break;
1566     Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FMetalBufferPtr>()
1568       Объявляет — FMetalBufferPtr Buffer = Object.Storage.Get<FMetalBufferPtr>();
1569       Вызывает Buffer->MarkDeleted()
1571       Выходит из ближайшего цикла или switch — break;
1573     Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<MTLTexturePtr>()
1575       Объявляет — MTLTexturePtr Texture = Object.Storage.Get<MTLTexturePtr>();
1577       Если (!Texture->buffer() && !Texture->parentTexture())
1579         Вызывает Device->GetResourceHeap().ReleaseTexture(nullptr, Texture)
1581       Выходит из ближайшего цикла или switch — break;
1583     Ветка препроцессора — #if METAL_RHI_RAYTRACING
1584       Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FMetalAccelerationStructure*>()
1586         Объявляет — FMetalAccelerationStructure* AS = Object.Storage.Get<FMetalAccelerationStructure*>();
1587         Вызывает Device->GetResourceHeap().ReleaseAccelerationStructure(AS)
1589         Выходит из ближайшего цикла или switch — break;
1592     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1593       Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FRHIDescriptorHandle>()
1595         Объявляет — FRHIDescriptorHandle Handle = Object.Storage.Get<FRHIDescriptorHandle>();
1597         Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device->GetBindlessDescriptorManager();
1598         Вызывает check(BindlessDescriptorManager)
1600         Вызывает BindlessDescriptorManager->FreeDescriptor(Handle)
1602         Выходит из ближайшего цикла или switch — break;
1605     Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<FMetalFence*>()
1607       Объявляет — FMetalFence* Fence = Object.Storage.Get<FMetalFence*>();
1608       Вызывает FMetalFencePool::Get().ReleaseFence(Fence)
1610       Выходит из ближайшего цикла или switch — break;
1612     Ветка FMetalDeferredDeleteObject::TObjectStorage::IndexOfType<TUniqueFunction<void()>*>()
1614       Объявляет — TUniqueFunction<void()>* Func = Object.Storage.Get<TUniqueFunction<void()>*>();
1615       Вызывает (*Func)()
1616       Операция — delete Func
1618       Выходит из ближайшего цикла или switch — break;
1620     Ветка default
1622       Вызывает checkNoEntry()
1627 Вызывает Device->DrainHeap()
```

<a id="sym-1168669"></a>

## FMetalDynamicRHI::EnqueueEndOfPipeTask

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1631 · function

```
void FMetalDynamicRHI::EnqueueEndOfPipeTask(TUniqueFunction<void ()> TaskFunc,TUniqueFunction<void (FMetalPayload &)> ModifyPayloadCallback)
```

AST · строки 1631–1664

```
1633 Объявляет — FGraphEventArray Prereqs;
1634 Вызывает Prereqs.Reserve(GMetalMaxNumQueues + 1)
1635 Если (EopTask)
1637   Вызывает Prereqs.Add(EopTask)
1640 Объявляет — TArray<FMetalPayload*> Payloads;
1641 Вызывает Payloads.Reserve(GMetalMaxNumQueues)
1643 Вызывает ForEachQueue([&](FMetalCommandQueue& Queue) { FMetalPayload* Payload = new FMetalPayload(Queue); FMetalSyncPointRef SyncPoint = FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU); Payload->SyncPointsToSignal.Emplace(SyncPoint); Prereqs.Add(SyncPoint->GetGraphEvent()); if (ModifyPayloadCallback) ModifyPayloadCallback(*Payload); Payloads.Add(Payload); })
1657 Вызывает SubmitPayloads(MoveTemp(Payloads))
1659 Записывает в EopTask значение FFunctionGraphTask::CreateAndDispatchWhenReady( MoveTemp(TaskFunc), QUICK_USE_CYCLE_STAT(FExecuteRHIThreadTask, STATGROUP_TaskGraphTasks), &Prereqs )
```

<a id="sym-1168670"></a>

## FMetalDynamicRHI::EnqueueEndOfPipeTask::__anon642746cf0602

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1644 · function

```
FMetalDynamicRHI::EnqueueEndOfPipeTask::__anon642746cf0602(FMetalCommandQueue& Queue)
```

Лямбда AST · строки 1644–1655

```
1643 Захват лямбды — [&]
1645 Объявляет — FMetalPayload* Payload = new FMetalPayload(Queue);
1647 Объявляет — FMetalSyncPointRef SyncPoint = FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU);
1648 Вызывает Payload->SyncPointsToSignal.Emplace(SyncPoint)
1649 Вызывает Prereqs.Add(SyncPoint->GetGraphEvent())
1651 Если (ModifyPayloadCallback)
1652   Вызывает ModifyPayloadCallback(*Payload)
1654 Вызывает Payloads.Add(Payload)
```

<a id="sym-1168671"></a>

## FMetalDynamicRHI::RHIReplaceResources

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1666 · function

```
void FMetalDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 1666–1725

```
1668 Вызывает RHICmdList.EnqueueLambda(TEXT("FMetalDynamicRHI::RHIReplaceResources"), [ReplaceInfos = MoveTemp(ReplaceInfos)](FRHICommandListBase& InRHICmdList) { MTL_SCOPED_AUTORELEASE_POOL; for (FRHIResourceReplaceInfo const& Info : ReplaceInfos) { switch (Info.GetType()) { default: checkNoEntry(); break; case FRHIResourceReplaceInfo::EType::Buffer: { FMetalRHIBuffer* Dst = ResourceCast(Info.GetBuffer().Dst); FMetalRHIBuffer* Src = ResourceCast(Info.GetBuffer().Src); if (Src) { // The source buffer should not have any associated views. check(!Src->HasLinkedViews()); Dst->TakeOwnership(*Src); } else { Dst->ReleaseOwnership(); } Dst->UpdateLinkedViews(&FMetalRHICommandContext::Get(InRHICmdList)); } break; #if METAL_RHI_RAYTRACING case FRHIResourceReplaceInfo::EType::RTGeometry: { FMetalRayTracingGeometry* Dst = ResourceCast(Info.GetRTGeometry().Dst); FMetalRayTracingGeometry* Src = ResourceCast(Info.GetRTGeometry().Src); if (!Src) { Dst->ReleaseUnderlyingResource(); } else { Dst->Swap(*Src); } } break; #endif // METAL_RHI_RAYTRACING } } } )
1724 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1168672"></a>

## FMetalDynamicRHI::RHIReplaceResources::__anon642746cf0702

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1670 · function

```
FMetalDynamicRHI::RHIReplaceResources::__anon642746cf0702(FRHICommandListBase& InRHICmdList)
```

Лямбда AST · строки 1670–1721

```
1669 Захват лямбды — [ReplaceInfos = MoveTemp(ReplaceInfos)]
1671 Операция — MTL_SCOPED_AUTORELEASE_POOL
1673 Перебор — for (FRHIResourceReplaceInfo const& Info : ReplaceInfos)
1675   Выбор ветви — switch (Info.GetType())
1677     Ветка default
1678       Вызывает checkNoEntry()
1679       Выходит из ближайшего цикла или switch — break;
1681     Ветка FRHIResourceReplaceInfo::EType::Buffer
1683       Объявляет — FMetalRHIBuffer* Dst = ResourceCast(Info.GetBuffer().Dst);
1684       Объявляет — FMetalRHIBuffer* Src = ResourceCast(Info.GetBuffer().Src);
1686       Если (Src)
1689         Вызывает check(!Src->HasLinkedViews())
1691         Вызывает Dst->TakeOwnership(*Src)
1693       Иначе
1695         Вызывает Dst->ReleaseOwnership()
1698       Вызывает Dst->UpdateLinkedViews(&FMetalRHICommandContext::Get(InRHICmdList))
1700       Выходит из ближайшего цикла или switch — break;
1702     Ветка препроцессора — #if METAL_RHI_RAYTRACING
1703       Ветка FRHIResourceReplaceInfo::EType::RTGeometry
1705         Объявляет — FMetalRayTracingGeometry* Dst = ResourceCast(Info.GetRTGeometry().Dst);
1706         Объявляет — FMetalRayTracingGeometry* Src = ResourceCast(Info.GetRTGeometry().Src);
1708         Если (!Src)
1710           Вызывает Dst->ReleaseUnderlyingResource()
1712         Иначе
1714           Вызывает Dst->Swap(*Src)
1717         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168673"></a>

## FMetalDynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1727 · function

```
void FMetalDynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

AST с фрагментами · строки 1727–1759

```
1729 Вызывает RHICmdList.EnqueueLambda([AddressesPtr, Resources](FRHICommandListBase&) { TRACE_CPUPROFILER_EVENT_SCOPE(RHIWriteResourceGPUAddresses); for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex) { const FRHIResource* Resource = Resources[ResourceIndex]; if (Resource->GetType() == RRT_Buffer) { const FMetalRHIBuffer* Buffer = ResourceCast(static_cast<const FRHIBuffer*>(Resource)); AddressesPtr[ResourceIndex] = Buffer->GetCurrentBufferOrNull()->GetGPUAddress(); } else if (Resource->GetType() == RRT_Texture) { unimplemented(); } #if METAL_RHI_RAYTRACING else if (Resource->GetType() == RRT_RayTracingGeometry) { const FMetalRayTracingGeometry* RayTracingGeometry = ResourceCast(static_cast<const FRHIRayTracingGeometry*>(Resource)); AddressesPtr[ResourceIndex] = RayTracingGeometry->GetGPUAddress(); } #endif else { checkNoEntry(); } } })
```

<a id="sym-1168674"></a>

## FMetalDynamicRHI::RHIWriteResourceGPUAddresses::__anon642746cf0802

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1730 · function

```
FMetalDynamicRHI::RHIWriteResourceGPUAddresses::__anon642746cf0802(FRHICommandListBase&)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1168674)

<a id="sym-1168675"></a>

## FMetalDynamicRHI::RHICreateResourceCollection

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1762 · function

```
FRHIResourceCollectionRef FMetalDynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

Возвращает результат UE::RHICore::CreateGenericResourceCollection с аргументами RHICmdList, InMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1762–1765

```
1764 Возвращает UE::RHICore::CreateGenericResourceCollection(RHICmdList, InMembers)
```

<a id="sym-1168676"></a>

## FMetalDynamicRHI::RHIUpdateResourceCollection

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1767 · function

```
void FMetalDynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

AST · строки 1767–1770

```
1769 Вызывает UE::RHICore::UpdateGenericResourceCollection(RHICmdList, ResourceCast(InResourceCollection), InStartIndex, InMemberUpdates)
```

<a id="sym-1168677"></a>

## FMetalDynamicRHI::ForEachQueue

Source/Runtime/Apple/MetalRHI/Private/MetalRHI.cpp, строка 1773 · function

```
void FMetalDynamicRHI::ForEachQueue(TFunctionRef<void (FMetalCommandQueue &)> Callback)
```

AST · строки 1773–1777

```
1776 Вызывает Callback(Device->GetCommandQueue(EMetalQueueType::Direct))
```

<a id="sym-1168678"></a>

## FMetalBufferData::~FMetalBufferData

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 29 · function

```
FMetalBufferData::~FMetalBufferData()
```

AST · строки 29–37

```
31 Если (Data)
33   Вызывает FMemory::Free(Data)
34   Записывает в Data значение nullptr
35   Записывает в Len значение 0
```

<a id="sym-1168679"></a>

## FMetalBufferData::InitWithSize

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 39 · function

```
void FMetalBufferData::InitWithSize(uint32 Size)
```

AST · строки 39–44

```
41 Записывает в Data значение (uint8*)FMemory::Malloc(Size)
42 Записывает в Len значение Size
43 Вызывает check(Data)
```

<a id="sym-1168680"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 52 · prototype

```
ENUM_CLASS_FLAGS(EMetalBufferUsage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1168681"></a>

## GetMetalBufferUsage

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 54 · function

```
EMetalBufferUsage GetMetalBufferUsage(EBufferUsageFlags InUsage)
```

AST · строки 54–74

```
56 Объявляет — EMetalBufferUsage Usage = EMetalBufferUsage::None;
58 Если (EnumHasAnyFlags(InUsage, BUF_VertexBuffer))
60   Обновляет Usage операцией |= с EMetalBufferUsage::LinearTex
63 Если (EnumHasAnyFlags(InUsage, BUF_IndexBuffer))
65   Обновляет Usage операцией |= с (EMetalBufferUsage::GPUOnly | EMetalBufferUsage::LinearTex)
68 Если (EnumHasAnyFlags(InUsage, BUF_StructuredBuffer))
70   Обновляет Usage операцией |= с EMetalBufferUsage::GPUOnly
73 Возвращает Usage
```

<a id="sym-1168682"></a>

## FMetalRHIBuffer::UsePrivateMemory

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 76 · function

```
bool FMetalRHIBuffer::UsePrivateMemory() const
```

AST · строки 76–84

```
78 Если (EnumHasAnyFlags(GetUsage(), BUF_KeepCPUAccessible) && FMetalCommandQueue::IsUMASystem())
80   Возвращает false
83 Возвращает Device.SupportsFeature(EMetalFeaturesEfficientBufferBlits)
```

<a id="sym-1168683"></a>

## FMetalRHIBuffer::FMetalRHIBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 86 · function

```
FMetalRHIBuffer::FMetalRHIBuffer(FRHICommandListBase & RHICmdList,FMetalDevice & MetalDevice,const FRHIBufferCreateDesc & CreateDesc,FResourceArrayUploadInterface * InResourceArray)
```

AST · строки 86–172

```
87 Инициализирует — : FRHIBuffer(CreateDesc) , Device(MetalDevice) , Size(CreateDesc.Size) , Mode(BUFFER_STORAGE_MODE)
92 Ветка препроцессора — #if METAL_RHI_RAYTRACING
93   Если (EnumHasAnyFlags(CreateDesc.Usage, BUF_AccelerationStructure))
95     Записывает в AccelerationStructure значение Device.GetResourceHeap().CreateAccelerationStructure(Size)
96     Завершает вызов без значения
100 Объявляет — const EMetalBufferUsage MetalUsage = GetMetalBufferUsage(CreateDesc.Usage);
102 Объявляет — const bool bIsStatic = EnumHasAnyFlags(CreateDesc.Usage, BUF_Static);
103 Объявляет — const bool bIsDynamic = EnumHasAnyFlags(CreateDesc.Usage, BUF_Dynamic);
104 Объявляет — const bool bIsVolatile = EnumHasAnyFlags(CreateDesc.Usage, BUF_Volatile);
105 Объявляет — const bool bIsNull = EnumHasAnyFlags(CreateDesc.Usage, BUF_NullResource);
106 Объявляет — const bool bWantsView = EnumHasAnyFlags(CreateDesc.Usage, BUF_ShaderResource | BUF_UnorderedAccess);
108 Объявляет — uint32_t ValidateTypeCount = (uint32_t)bIsStatic + (uint32_t)bIsDynamic + (uint32_t)bIsVolatile + (uint32_t)bIsNull;
111 Вызывает check(ValidateTypeCount == 1)
113 Записывает в Mode значение UsePrivateMemory() ? MTL::StorageModePrivate : BUFFER_STORAGE_MODE
115 Если (CreateDesc.Size)
117   Вызывает checkf(CreateDesc.Size <= Device.GetDevice()->maxBufferLength(), TEXT("Requested buffer size larger than supported by device."))
119   Ветка препроцессора — #if PLATFORM_MAC
122     Записывает в Size значение Align(CreateDesc.Size, 4)
125   Вызывает AllocateBuffer()
128 Если (InResourceArray && CreateDesc.Size > 0)
130   Вызывает check(CreateDesc.Size == InResourceArray->GetResourceDataSize())
132   Если (Mode == MTL::StorageModePrivate)
134     Если (RHICmdList.IsBottomOfPipe())
136       Объявляет — void* Backing = this->Lock(RHICmdList, RLM_WriteOnly, 0, CreateDesc.Size);
137       Вызывает FMemory::Memcpy(Backing, InResourceArray->GetResourceData(), CreateDesc.Size)
138       Вызывает this->Unlock(RHICmdList)
140     Иначе
142       Объявляет — void* Result = FMemory::Malloc(CreateDesc.Size, 16);
143       Вызывает FMemory::Memcpy(Result, InResourceArray->GetResourceData(), CreateDesc.Size)
145       Вызывает RHICmdList.EnqueueLambda( [this, Result, InSize = CreateDesc.Size](FRHICommandListBase& RHICmdList) { void* Backing = this->Lock(RHICmdList, RLM_WriteOnly, 0, InSize); FMemory::Memcpy(Backing, Result, InSize); this->Unlock(RHICmdList); FMemory::Free(Result); })
155   Иначе
157     Объявляет — FMetalBufferPtr TheBuffer = GetCurrentBuffer();
158     Объявляет — MTL::Buffer* MTLBuffer = TheBuffer->GetMTLBuffer();
159     Вызывает FMemory::Memcpy(TheBuffer->Contents(), InResourceArray->GetResourceData(), CreateDesc.Size)
160     Ветка препроцессора — #if PLATFORM_MAC
161       Если (Mode == MTL::StorageModeManaged)
163         Объявляет — NS::Range ModifyRange = NS::Range(TheBuffer->GetOffset(), TheBuffer->GetLength());
164         Вызывает MTLBuffer->didModifyRange(ModifyRange)
170   Вызывает InResourceArray->Discard()
```

<a id="sym-1168684"></a>

## FMetalRHIBuffer::FMetalRHIBuffer::__anon89585cc90102

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 147 · function

```
FMetalRHIBuffer::FMetalRHIBuffer::__anon89585cc90102(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — [this, Result, InSize = CreateDesc.Size]
148 Объявляет — void* Backing = this->Lock(RHICmdList, RLM_WriteOnly, 0, InSize);
149 Вызывает FMemory::Memcpy(Backing, Result, InSize)
150 Вызывает this->Unlock(RHICmdList)
151 Вызывает FMemory::Free(Result)
```

<a id="sym-1168685"></a>

## FMetalRHIBuffer::~FMetalRHIBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 174 · function

```
FMetalRHIBuffer::~FMetalRHIBuffer()
```

Передаёт управление ReleaseOwnership без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает ReleaseOwnership()
```

<a id="sym-1168686"></a>

## FMetalRHIBuffer::SwitchBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 179 · function

```
void FMetalRHIBuffer::SwitchBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 179–183

```
181 Вызывает AllocateBuffer()
182 Вызывает UpdateLinkedViews(&FMetalRHICommandContext::Get(RHICmdList))
```

<a id="sym-1168687"></a>

## FMetalRHIBuffer::AllocateBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 185 · function

```
void FMetalRHIBuffer::AllocateBuffer()
```

AST · строки 185–288

```
187 Если (CurrentBuffer)
189   Вызывает ReleaseBuffer()
192 Объявляет — uint32 AllocSize = Size;
194 Объявляет — const bool bWantsView = EnumHasAnyFlags(GetDesc().Usage, BUF_ShaderResource | BUF_UnorderedAccess);
197 Объявляет — uint32 RequestedBufferOffsetAlignment = BufferOffsetAlignment;
198 Если (bWantsView)
202   Записывает в RequestedBufferOffsetAlignment значение BufferBackedLinearTextureOffsetAlignment
205 Объявляет — const EMetalBufferUsage MetalUsage = GetMetalBufferUsage(GetDesc().Usage);
207 Если (EnumHasAnyFlags(MetalUsage, EMetalBufferUsage::LinearTex))
209   Если (EnumHasAnyFlags(GetDesc().Usage, BUF_UnorderedAccess))
212     Записывает в AllocSize значение Align(AllocSize + 512, 1024)
215   Если (bWantsView)
217     Объявляет — uint32 NumElements = AllocSize;
218     Объявляет — uint32 SizeX = NumElements;
219     Объявляет — uint32 SizeY = 1;
220     Объявляет — uint32 Dimension = GMaxTextureDimensions;
221     Цикл с условием — while (SizeX > GMaxTextureDimensions)
223       Цикл с условием — while((NumElements % Dimension) != 0)
225         Вызывает check(Dimension >= 1)
226         Записывает в Dimension значение (Dimension >> 1)
228       Записывает в SizeX значение Dimension
229       Записывает в SizeY значение NumElements / Dimension
230       Если (SizeY > GMaxTextureDimensions)
232         Обновляет Dimension операцией <<= с 1
233         Вызывает checkf(SizeX <= GMaxTextureDimensions, TEXT("Calculated width %u is greater than maximum permitted %d when converting buffer of size %u to a 2D texture."), Dimension, (int32)GMaxTextureDimensions, AllocSize)
234         Если (Dimension <= GMaxTextureDimensions)
236           Записывает в AllocSize значение Align(Size, Dimension)
237           Записывает в NumElements значение AllocSize
238           Записывает в SizeX значение NumElements
240         Иначе
244           Записывает в AllocSize значение Align(Size, GMaxTextureDimensions)
245           Выходит из ближайшего цикла или switch — break;
250     Записывает в AllocSize значение Align(AllocSize, 1024)
253 Записывает в AllocSize значение Align(AllocSize, RequestedBufferOffsetAlignment)
255 Объявляет — FMetalBufferPtr Buffer = nullptr;
257 Ветка препроцессора — #if METAL_POOL_BUFFER_BACKING
258   Объявляет — FMetalPooledBufferArgs ArgsCPU(&Device, AllocSize, GetDesc().Usage, Mode);
259   Записывает в Buffer значение Device.CreatePooledBuffer(ArgsCPU)
260   Ветка препроцессора — #else
261     Объявляет — NS::UInteger Options = (((NS::UInteger) Mode) << MTL::ResourceStorageModeShift);
264     Объявляет — MTL::Buffer* BufferPtr = Device.GetDevice()->newBuffer(AllocSize, (MTL::ResourceOptions) Options);
265     Записывает в Buffer значение FMetalBufferPtr(new FMetalBuffer(BufferPtr, FMetalBuffer::FreePolicy::Owner))
267     Вызывает METAL_FATAL_ASSERT(Buffer, TEXT("Failed to create buffer of size %u and resource options %u"), Size, (uint32)Options)
269     Объявляет — const bool bIsStatic = EnumHasAnyFlags(GetDesc().Usage, BUF_Static);
270     Если (bIsStatic)
272       Объявляет — FString Label = FString::Printf(TEXT("Static on frame %u"), Device.GetFrameNumberRHIThread());
273       Вызывает BufferPtr->setLabel(FStringToNSString(Label))
275     Иначе
277       Объявляет — FString Label = FString::Printf(TEXT("Buffer on frame %u"), Device.GetFrameNumberRHIThread());
278       Вызывает BufferPtr->setLabel(FStringToNSString(Label))
282 Вызывает MetalBufferStats::UpdateBufferStats(GetDesc(), Buffer->GetLength(), true)
283 Записывает в CurrentBuffer значение Buffer
285 Вызывает check(Buffer)
286 Вызывает check(AllocSize <= Buffer->GetLength())
287 Вызывает check(Buffer->GetMTLBuffer()->storageMode() == Mode)
```

<a id="sym-1168688"></a>

## FMetalRHIBuffer::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 290 · function

```
void FMetalRHIBuffer::ReleaseBuffer()
```

AST · строки 290–299

```
292 Если (CurrentBuffer)
294   Вызывает MetalBufferStats::UpdateBufferStats(GetDesc(), CurrentBuffer->GetLength(), false)
295   Вызывает METAL_INC_DWORD_STAT_BY(MemFreed, CurrentBuffer->GetLength(), GetUsage())
296   Вызывает FMetalDynamicRHI::Get().DeferredDelete(CurrentBuffer)
297   Вызывает CurrentBuffer.Reset()
```

<a id="sym-1168689"></a>

## FMetalRHIBuffer::AllocTransferBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 301 · function

```
void FMetalRHIBuffer::AllocTransferBuffer(bool bOnRHIThread,uint32 InSize,EResourceLockMode LockMode)
```

AST · строки 301–309

```
303 Вызывает check(!TransferBuffer)
304 Объявляет — FMetalPooledBufferArgs ArgsCPU(&Device, InSize, BUF_Dynamic, MTL::StorageModeShared);
305 Записывает в TransferBuffer значение Device.CreatePooledBuffer(ArgsCPU)
306 Вызывает check(TransferBuffer)
307 Вызывает METAL_INC_DWORD_STAT_BY(MemAlloc, InSize, GetUsage())
308 Вызывает METAL_FATAL_ASSERT(TransferBuffer, TEXT("Failed to create buffer of size %u and storage mode %u"), InSize, (uint32)MTL::StorageModeShared)
```

<a id="sym-1168690"></a>

## FMetalRHIBuffer::RequiresTransferBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 311 · function

```
bool FMetalRHIBuffer::RequiresTransferBuffer()
```

AST · строки 311–315

```
313 Объявляет — const bool bIsStatic = EnumHasAnyFlags(GetUsage(), BUF_Static);
314 Возвращает (Mode == MTL::StorageModePrivate || (Mode == MTL::StorageModeShared && bIsStatic))
```

<a id="sym-1168691"></a>

## AdjustLockSize

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 317 · function

```
uint32 AdjustLockSize(uint32 Size,uint32 Offset)
```

AST · строки 317–325

```
319 Ветка препроцессора — #if PLATFORM_MAC
321   Возвращает FMath::Min(Align(Size, 4), Size - Offset)
322   Ветка препроцессора — #else
323     Возвращает Size
```

<a id="sym-1168692"></a>

## FMetalRHIBuffer::Lock

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 327 · function

```
void * FMetalRHIBuffer::Lock(FRHICommandListBase & RHICmdList,EResourceLockMode InLockMode,uint32 Offset,uint32 InSize)
```

AST с фрагментами · строки 327–439

```
329 Вызывает check(CurrentLockMode == RLM_Num)
330 Вызывает check(LockSize == 0 && LockOffset == 0)
331 Вызывает check(!TransferBuffer)
333 Записывает в InSize значение AdjustLockSize(InSize, Offset)
335 Объявляет — const bool bWriteLock = InLockMode == RLM_WriteOnly;
336 Объявляет — const bool bIsStatic = EnumHasAnyFlags(GetUsage(), EBufferUsageFlags::Static);
338 Объявляет — void* ReturnPointer = nullptr;
340 Объявляет — uint32 Len = GetCurrentBuffer()->GetLength();
341 Вызывает check(Len >= InSize)
343 Если (bWriteLock)
345   Объявляет — const bool bUseTransferBuffer = RequiresTransferBuffer();
348   Объявляет — bool bValidFirstLock = bIsFirstLock && CurrentBuffer;
350   Если (!bValidFirstLock && (!bIsStatic || bUseTransferBuffer))
352     Вызывает SwitchBuffer(RHICmdList)
355   Записывает в bIsFirstLock значение false
357   Если (bUseTransferBuffer)
359     Записывает в TransferBuffer значение Device.GetTransferAllocator()->Allocate(Len)
360     Записывает в ReturnPointer значение TransferBuffer->Contents()
361     Вызывает check(ReturnPointer != nullptr)
363   Иначе
365     Вызывает check(GetCurrentBuffer())
366     Записывает в ReturnPointer значение GetCurrentBuffer()->Contents()
367     Вызывает check(ReturnPointer != nullptr)
370 Иначе
372   Вызывает check(InLockMode == EResourceLockMode::RLM_ReadOnly)
374   Вызывает check(Offset == 0)
376   Если (Mode == MTL::StorageModePrivate)
378     Вызывает check(!TransferBuffer)
379     Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalBufferPageOffTime)
380     Вызывает AllocTransferBuffer(true, Len, RLM_WriteOnly)
381     Вызывает check(TransferBuffer->GetLength() >= InSize)
383     Объявляет — FRHICommandListImmediate& ImmediateCmdList = RHICmdList.GetAsImmediate();
385     Вызывает ImmediateCmdList.EnqueueLambda([this, InTransferBuffer=TransferBuffer](FRHICommandListBase& ExecutingCmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList); Context.CopyFromBufferToBuffer(GetCurrentBuffer(), 0, InTransferBuffer, 0, GetCurrentBuffer()->GetLength()); })
392     Вызывает ImmediateCmdList.SubmitAndBlockUntilGPUIdle()
394     Записывает в ReturnPointer значение TransferBuffer->Contents()
396   Ветка препроцессора — #if PLATFORM_MAC
397     Объявляет — else if(Mode == MTL::StorageModeManaged)
399     Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalBufferPageOffTime)
401     Объявляет — FRHICommandListImmediate& ImmediateCmdList = RHICmdList.GetAsImmediate();
403     Вызывает ImmediateCmdList.EnqueueLambda([this](FRHICommandListBase& ExecutingCmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList); // Synchronise the buffer with the CPU Context.SynchronizeResource(GetCurrentBuffer()->GetMTLBuffer()); })
411     Вызывает ImmediateCmdList.SubmitAndBlockUntilGPUIdle()
413     Записывает в ReturnPointer значение GetCurrentBuffer()->Contents()
416   Операция — else { // Shared ReturnPointer = GetCurrentBuffer()->Contents()
422 Вызывает check(ReturnPointer)
```

<a id="sym-1168693"></a>

## FMetalRHIBuffer::Lock::__anon89585cc90202

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 386 · function

```
FMetalRHIBuffer::Lock::__anon89585cc90202(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 386–389

```
385 Захват лямбды — [this, InTransferBuffer=TransferBuffer]
387 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList);
388 Вызывает Context.CopyFromBufferToBuffer(GetCurrentBuffer(), 0, InTransferBuffer, 0, GetCurrentBuffer()->GetLength())
```

<a id="sym-1168694"></a>

## FMetalRHIBuffer::Lock::__anon89585cc90302

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 404 · function

```
FMetalRHIBuffer::Lock::__anon89585cc90302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 404–408

```
403 Захват лямбды — [this]
405 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList);
407 Вызывает Context.SynchronizeResource(GetCurrentBuffer()->GetMTLBuffer())
```

<a id="sym-1168695"></a>

## FMetalRHIBuffer::Unlock

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 441 · function

```
void FMetalRHIBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

AST с фрагментами · строки 441–498

```
443 Объявляет — FMetalBufferPtr CurrentBufferToUnlock = GetCurrentBuffer();
445 Вызывает check(CurrentBufferToUnlock)
446 Вызывает check(LockSize > 0)
447 Объявляет — const bool bWriteLock = CurrentLockMode == RLM_WriteOnly;
448 Объявляет — const bool bIsStatic = EnumHasAnyFlags(GetUsage(), BUF_Static);
450 Если (bWriteLock)
452   Вызывает check(LockOffset == 0)
453   Вызывает check(LockSize <= CurrentBufferToUnlock->GetLength())
457   Объявляет — const bool bUseTransferBuffer = RequiresTransferBuffer();
459   Если (bUseTransferBuffer)
461     Объявляет — FMetalRHIUploadContext& UploadContext = static_cast<FMetalRHIUploadContext&>(RHICmdList.GetUploadContext());
463     Вызывает UploadContext.EnqueueFunction([&InDevice=Device, Size=LockSize, Dest=CurrentBufferToUnlock, InTransferBuffer=TransferBuffer](FMetalRHICommandContext* Context) { Context->CopyFromBufferToBuffer(InTransferBuffer, 0, Dest, 0, Size); FMetalDynamicRHI::Get().DeferredDelete(InTransferBuffer); })
469     Записывает в TransferBuffer значение nullptr
471   Ветка препроцессора — #if PLATFORM_MAC
472     Объявляет — else if (Mode == MTL::StorageModeManaged)
474     Вызывает CurrentBufferToUnlock->GetMTLBuffer()->didModifyRange(NS::Range(LockOffset + CurrentBufferToUnlock->GetOffset(), LockSize))
477   Операция — else { // shared buffers are always mapped so nothing happens check(Mode == MTL::StorageModeShared)
```

<a id="sym-1168696"></a>

## FMetalRHIBuffer::Unlock::__anon89585cc90402

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 464 · function

```
FMetalRHIBuffer::Unlock::__anon89585cc90402(FMetalRHICommandContext* Context)
```

Лямбда AST · строки 464–467

```
463 Захват лямбды — [&InDevice=Device, Size=LockSize, Dest=CurrentBufferToUnlock, InTransferBuffer=TransferBuffer]
465 Вызывает Context->CopyFromBufferToBuffer(InTransferBuffer, 0, Dest, 0, Size)
466 Вызывает FMetalDynamicRHI::Get().DeferredDelete(InTransferBuffer)
```

<a id="sym-1168697"></a>

## FMetalRHIBuffer::UploadTransferBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 500 · function

```
void FMetalRHIBuffer::UploadTransferBuffer(FRHICommandListBase & RHICmdList,FMetalBufferPtr && InTransferBuffer,uint32 UploadSize)
```

AST · строки 500–526

```
502 Вызывает check(InTransferBuffer)
503 Вызывает check(UploadSize)
505 Вызывает RHICmdList.EnqueueLambda( [this, InTransferBuffer = MoveTemp(InTransferBuffer), UploadSize](FRHICommandListBase& RHICmdList) mutable { if (!(bIsFirstLock && CurrentBuffer)) { SwitchBuffer(RHICmdList); } bIsFirstLock = false; FMetalRHIUploadContext& UploadContext = static_cast<FMetalRHIUploadContext&>(RHICmdList.GetUploadContext()); UploadContext.EnqueueFunction( [InTransferBuffer = MoveTemp(InTransferBuffer), CurrentBuffer=CurrentBuffer, UploadSize](FMetalRHICommandContext* Context) { Context->CopyFromBufferToBuffer(InTransferBuffer, 0, CurrentBuffer, 0, UploadSize); FMetalDynamicRHI::Get().DeferredDelete(InTransferBuffer); }); })
525 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1168698"></a>

## FMetalRHIBuffer::UploadTransferBuffer::__anon89585cc90502

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 507 · function

```
FMetalRHIBuffer::UploadTransferBuffer::__anon89585cc90502(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 507–523

```
506 Захват лямбды — [this, InTransferBuffer = MoveTemp(InTransferBuffer), UploadSize]
508 Если (!(bIsFirstLock && CurrentBuffer))
510   Вызывает SwitchBuffer(RHICmdList)
513 Записывает в bIsFirstLock значение false
515 Объявляет — FMetalRHIUploadContext& UploadContext = static_cast<FMetalRHIUploadContext&>(RHICmdList.GetUploadContext());
517 Вызывает UploadContext.EnqueueFunction( [InTransferBuffer = MoveTemp(InTransferBuffer), CurrentBuffer=CurrentBuffer, UploadSize](FMetalRHICommandContext* Context) { Context->CopyFromBufferToBuffer(InTransferBuffer, 0, CurrentBuffer, 0, UploadSize); FMetalDynamicRHI::Get().DeferredDelete(InTransferBuffer); })
```

<a id="sym-1168699"></a>

## FMetalRHIBuffer::UploadTransferBuffer::__anon89585cc90502::__anon89585cc90602

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 519 · function

```
FMetalRHIBuffer::UploadTransferBuffer::__anon89585cc90502::__anon89585cc90602(FMetalRHICommandContext* Context)
```

Лямбда AST · строки 519–522

```
518 Захват лямбды — [InTransferBuffer = MoveTemp(InTransferBuffer), CurrentBuffer=CurrentBuffer, UploadSize]
520 Вызывает Context->CopyFromBufferToBuffer(InTransferBuffer, 0, CurrentBuffer, 0, UploadSize)
521 Вызывает FMetalDynamicRHI::Get().DeferredDelete(InTransferBuffer)
```

<a id="sym-1168700"></a>

## FMetalRHIBuffer::TakeOwnership

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 528 · function

```
void FMetalRHIBuffer::TakeOwnership(FMetalRHIBuffer & Other)
```

AST · строки 528–552

```
530 Вызывает check(Other.CurrentLockMode == RLM_Num)
533 Вызывает ReleaseOwnership()
536 Вызывает FRHIBuffer::TakeOwnership(Other)
538 Записывает в CurrentBuffer значение Other.CurrentBuffer
539 Записывает в TransferBuffer значение Other.TransferBuffer
540 Записывает в CurrentLockMode значение Other.CurrentLockMode
541 Записывает в LockOffset значение Other.LockOffset
542 Записывает в LockSize значение Other.LockSize
543 Записывает в Size значение Other.Size
544 Записывает в Mode значение Other.Mode
546 Вызывает Other.CurrentBuffer.Reset()
547 Записывает в Other.TransferBuffer значение nullptr
548 Записывает в Other.CurrentLockMode значение RLM_Num
549 Записывает в Other.LockOffset значение 0
550 Записывает в Other.LockSize значение 0
551 Записывает в Other.Size значение 0
```

<a id="sym-1168701"></a>

## FMetalRHIBuffer::ReleaseOwnership

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 554 · function

```
void FMetalRHIBuffer::ReleaseOwnership()
```

AST · строки 554–573

```
556 Если (TransferBuffer)
558   Вызывает METAL_INC_DWORD_STAT_BY(MemFreed, TransferBuffer->GetLength(), GetUsage())
559   Вызывает FMetalDynamicRHI::Get().DeferredDelete(TransferBuffer)
562 Вызывает ReleaseBuffer()
564 Ветка препроцессора — #if METAL_RHI_RAYTRACING
565   Если (EnumHasAnyFlags(GetUsage(), BUF_AccelerationStructure))
567     Вызывает FMetalDynamicRHI::Get().DeferredDelete(AccelerationStructure)
568     Записывает в AccelerationStructure значение nullptr
572 Вызывает FRHIBuffer::ReleaseOwnership()
```

<a id="sym-1168702"></a>

## MetalModifyBufferCreateDesc

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 575 · function

```
FRHIBufferCreateDesc MetalModifyBufferCreateDesc(const FRHIBufferCreateDesc & InCreateDesc)
```

AST · строки 575–586

```
577 Объявляет — FRHIBufferCreateDesc CreateDesc(InCreateDesc);
580 Если (!EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::Static | EBufferUsageFlags::Dynamic | EBufferUsageFlags::Volatile | EBufferUsageFlags::NullResource))
582   Вызывает CreateDesc.AddUsage(EBufferUsageFlags::Dynamic)
585 Возвращает CreateDesc
```

<a id="sym-1168703"></a>

## FMetalDynamicRHI::RHICreateBufferInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 588 · function

```
FRHIBufferInitializer FMetalDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & InCreateDesc)
```

AST · строки 588–622

```
590 Операция — MTL_SCOPED_AUTORELEASE_POOL
592 Объявляет — const FRHIBufferCreateDesc CreateDesc = MetalModifyBufferCreateDesc(InCreateDesc);
593 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
594 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
595 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
599 Объявляет — FMetalRHIBuffer* Buffer = new FMetalRHIBuffer(RHICmdList, *Device, CreateDesc, CreateDesc.InitialData);
601 Если (CreateDesc.IsNull() || CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray || CreateDesc.InitAction == ERHIBufferInitAction::Default)
603   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
606 Если (CreateDesc.InitAction == ERHIBufferInitAction::Zeroed)
608   Объявляет — void* WritableData = RHICmdList.LockBuffer(Buffer, 0, CreateDesc.Size, RLM_WriteOnly);
609   Вызывает FMemory::Memzero(WritableData, CreateDesc.Size)
610   Вызывает RHICmdList.UnlockBuffer(Buffer)
612   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
615 Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
618   Возвращает UE::RHICore::FLockBufferInitializer(RHICmdList, Buffer)
621 Возвращает UE::RHICore::HandleUnknownBufferInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1168704"></a>

## FMetalRHILockBuffer::FMetalRHILockBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 626 · function

```
FMetalRHILockBuffer::FMetalRHILockBuffer(FMetalBufferPtr && InBuffer)
```

AST · строки 626–629

```
627 Инициализирует — : Buffer(MoveTemp(InBuffer))
628 Пустое тело функции.
```

<a id="sym-1168705"></a>

## FMetalDynamicRHI::RHILockBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 636 · function

```
void * FMetalDynamicRHI::RHILockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 636–675

```
638 Операция — MTL_SCOPED_AUTORELEASE_POOL
640 Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(BufferRHI);
642 Если (RHICmdList.IsTopOfPipe())
644   Объявляет — void* Result = nullptr;
645   Если (LockMode != RLM_WriteOnly)
647     Записывает в Result значение Buffer->Lock(RHICmdList, LockMode, Offset, SizeRHI)
649     Вызывает GBufferLockTracker.Lock(Buffer, nullptr, Offset, SizeRHI, LockMode)
651   Иначе
653     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_LockBuffer_Malloc)
655     Если (Buffer->RequiresTransferBuffer())
657       Объявляет — FMetalBufferPtr TempBuffer = Device->GetResourceHeap().CreateBuffer(SizeRHI, BufferBackedLinearTextureOffsetAlignment, BUF_Dynamic, MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared, true);
659       Записывает в Result значение TempBuffer->Contents()
661       Вызывает GBufferLockTracker.Lock(Buffer, new FMetalRHILockBuffer(MoveTemp(TempBuffer)), Offset, SizeRHI, LockMode)
663     Иначе
665       Записывает в Result значение FMemory::Malloc(SizeRHI, 16)
667       Вызывает GBufferLockTracker.Lock(Buffer, Result, Offset, SizeRHI, LockMode)
671   Возвращает Result
674 Возвращает Buffer->Lock(RHICmdList, LockMode, Offset, SizeRHI)
```

<a id="sym-1168706"></a>

## FMetalDynamicRHI::RHIUnlockBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 677 · function

```
void FMetalDynamicRHI::RHIUnlockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 677–727

```
679 Операция — MTL_SCOPED_AUTORELEASE_POOL
680 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_UnlockBuffer_RenderThread)
682 Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(BufferRHI);
684 Если (RHICmdList.IsTopOfPipe())
686   Объявляет — FLockTracker::FLockParams Params = GBufferLockTracker.Unlock(Buffer);
688   Если (Params.LockMode != RLM_WriteOnly)
690     Вызывает Buffer->Unlock(RHICmdList)
692   Иначе
694     Если (Buffer->RequiresTransferBuffer())
696       Объявляет — FMetalRHILockBuffer* LockBuffer = reinterpret_cast<FMetalRHILockBuffer*>(Params.Buffer);
698       Объявляет — const uint32 UploadSize = AdjustLockSize(Params.BufferSize, Params.Offset);
699       Вызывает Buffer->UploadTransferBuffer(RHICmdList, MoveTemp(LockBuffer->Buffer), UploadSize)
701       Операция — delete LockBuffer
703     Иначе
705       Вызывает check(Params.Buffer)
707       Вызывает RHICmdList.EnqueueLambda([Buffer, Params](FRHICommandListBase& RHICmdList) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateBuffer_Execute); void* LockData = Buffer->Lock(RHICmdList, Params.LockMode, Params.Offset, Params.BufferSize); FMemory::Memcpy(LockData, Params.Buffer, Params.BufferSize); Buffer->Unlock(RHICmdList); FMemory::Free(Params.Buffer); })
719       Вызывает RHICmdList.RHIThreadFence(true)
723 Иначе
725   Вызывает Buffer->Unlock(RHICmdList)
```

<a id="sym-1168707"></a>

## FMetalDynamicRHI::RHIUnlockBuffer::__anon89585cc90702

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 708 · function

```
FMetalDynamicRHI::RHIUnlockBuffer::__anon89585cc90702(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 708–718

```
707 Захват лямбды — [Buffer, Params]
709 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateBuffer_Execute)
711 Объявляет — void* LockData = Buffer->Lock(RHICmdList, Params.LockMode, Params.Offset, Params.BufferSize);
713 Вызывает FMemory::Memcpy(LockData, Params.Buffer, Params.BufferSize)
715 Вызывает Buffer->Unlock(RHICmdList)
717 Вызывает FMemory::Free(Params.Buffer)
```

<a id="sym-1168708"></a>

## FMetalDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 729 · function

```
void * FMetalDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 729–737

```
731 Операция — MTL_SCOPED_AUTORELEASE_POOL
733 Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(BufferRHI);
736 Возвращает Buffer->Lock(RHICmdList, LockMode, Offset, Size)
```

<a id="sym-1168709"></a>

## FMetalDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 739 · function

```
void FMetalDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 739–745

```
741 Операция — MTL_SCOPED_AUTORELEASE_POOL
743 Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(BufferRHI);
744 Вызывает Buffer->Unlock(RHICmdList)
```

<a id="sym-1168710"></a>

## FMetalRHIBuffer::UpdateAllocationTags

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 748 · function

```
void FMetalRHIBuffer::UpdateAllocationTags()
```

AST · строки 748–755

```
750 Если (CurrentBuffer)
752   Вызывает MetalLLM::LogFreeBufferNative(CurrentBuffer->GetMTLBuffer())
753   Вызывает MetalLLM::LogAllocBufferNative(CurrentBuffer->GetMTLBuffer())
```

<a id="sym-1168711"></a>

## FMetalDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/Apple/MetalRHI/Private/MetalRHIBuffer.cpp, строка 757 · function

```
void FMetalDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 757–761

```
759 Вызывает check(RHICmdList.IsBottomOfPipe())
760 Вызывает ResourceCast(Buffer)->UpdateAllocationTags()
```

<a id="sym-1168712"></a>

## SafeReleaseMetalObject

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 35 · function

```
void SafeReleaseMetalObject(NS::Object * Object)
```

AST · строки 35–56

```
37 Если (GIsMetalInitialized && GDynamicRHI && Object)
39   Если (!IsRunningRHIInSeparateThread())
41     Вызывает FMetalDynamicRHI::Get().DeferredDelete(Object)
43   Иначе
45     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Object]() { FMetalDynamicRHI::Get().DeferredDelete(Object); }, QUICK_USE_CYCLE_STAT(FExecuteRHIThreadTask, STATGROUP_TaskGraphTasks), nullptr, ENamedThreads::RHIThread)
53   Завершает вызов без значения
55 Вызывает Object->release()
```

<a id="sym-1168713"></a>

## SafeReleaseMetalObject::__anonc3d2d0d40102

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 47 · function

```
SafeReleaseMetalObject::__anonc3d2d0d40102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [Object]
48 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Object)
```

<a id="sym-1168714"></a>

## FMetalRHICommandContext::FMetalRHICommandContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 58 · function

```
FMetalRHICommandContext::FMetalRHICommandContext(FMetalDevice & MetalDevice)
```

AST · строки 58–68

```
59 Инициализирует — : Device(MetalDevice) , CommandQueue(Device.GetCommandQueue(EMetalQueueType::Direct)) , CurrentEncoder(MetalDevice, CommandQueue) , StateCache(MetalDevice) , QueryBuffer(new FMetalQueryBufferPool(MetalDevice)) , RenderPassDesc(nullptr) , bWithinRenderPass(false)
67 Вызывает StaticUniformBuffers.AddZeroed(FUniformBufferStaticSlotRegistry::Get().GetSlotCount())
```

<a id="sym-1168715"></a>

## FMetalRHICommandContext::~FMetalRHICommandContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 70 · function

```
FMetalRHICommandContext::~FMetalRHICommandContext()
```

Передаёт управление CurrentEncoder.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает CurrentEncoder.Release()
```

<a id="sym-1168716"></a>

## FMetalRHICommandContext::ResetContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 75 · function

```
void FMetalRHICommandContext::ResetContext()
```

AST · строки 75–97

```
77 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
78   Вызывает check(!PendingDescriptorUpdates.Num())
82 Вызывает StateCache.Reset()
85 Вызывает CurrentEncoder.Reset()
88 Вызывает CurrentEncoder.GetRingBuffer().Shrink()
91 Вызывает StateCache.InvalidateRenderTargets()
93 Записывает в ShaderBindingLayout значение nullptr
94 Вызывает FMemory::Memzero(StaticUniformBuffers.GetData(), StaticUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
96 Записывает в bIsParallelContext значение false
```

<a id="sym-1168717"></a>

## FMetalRHICommandContext::SetupParallelContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 99 · function

```
void FMetalRHICommandContext::SetupParallelContext(const FRHIParallelRenderPassInfo * InRenderPassInfo)
```

AST · строки 99–129

```
101 Операция — MTL_SCOPED_AUTORELEASE_POOL
103 Объявляет — FMetalParallelRenderPassInfo* ParallelInfo = static_cast<FMetalParallelRenderPassInfo*>(InRenderPassInfo->RHIPlatformData);
105 Вызывает CurrentEncoder.BeginRenderCommandEncoding(ParallelInfo->RenderPassDesc, ParallelInfo->ParallelEncoder)
107 Записывает в RenderPassInfo значение *static_cast<const FRHIRenderPassInfo*>(InRenderPassInfo)
108 Записывает в RenderPassDesc значение ParallelInfo->RenderPassDesc
110 Вызывает StateCache.StartRenderPass(RenderPassInfo, nullptr, RenderPassDesc, true)
112 Вызывает StateCache.SetRenderTargetsActive(true)
113 Вызывает StateCache.SetRenderStoreActions(CurrentEncoder, false)
115 Записывает в bWithinRenderPass значение true
116 Записывает в bIsParallelContext значение true
119 Если (RenderPassInfo.ColorRenderTargets[0].RenderTarget)
121   Объявляет — const FRHIRenderPassInfo::FColorEntry& RenderTargetView = RenderPassInfo.ColorRenderTargets[0];
122   Объявляет — FMetalSurface* RenderTarget = GetMetalSurfaceFromRHITexture(RenderTargetView.RenderTarget);
124   Объявляет — uint32 Width = FMath::Max((uint32)(RenderTarget->Texture->width() >> RenderTargetView.MipIndex), (uint32)1);
125   Объявляет — uint32 Height = FMath::Max((uint32)(RenderTarget->Texture->height() >> RenderTargetView.MipIndex), (uint32)1);
127   Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)Width, (float)Height, 1.0f)
```

<a id="sym-1168718"></a>

## FMetalRHICommandContext::BeginComputeEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 133 · function

```
void FMetalRHICommandContext::BeginComputeEncoder()
```

AST · строки 133–172

```
135 Операция — MTL_SCOPED_AUTORELEASE_POOL
137 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalSwitchToComputeTime)
139 Вызывает check(!bWithinRenderPass)
140 Вызывает check(IsInParallelRenderingThread())
142 Если (!CurrentEncoder.GetCommandBuffer())
144   Вызывает StartCommandBuffer()
145   Вызывает check(CurrentEncoder.GetCommandBuffer())
148 Вызывает StateCache.SetStateDirty()
150 Если (!CurrentEncoder.IsComputeCommandEncoderActive())
152   Вызывает StateCache.ClearPreviousComputeState()
153   Если (CurrentEncoder.IsAnyCommandEncoderActive())
155     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
156     Вызывает StateCache.ResetBindings()
158   Объявляет — bool bUseStageCounterSamples = Device.SupportsFeature(EMetalFeaturesStageCounterSampling);
160   Объявляет — MTL::DispatchType DispatchType = GMetalConcurrentDispatch ? MTL::DispatchTypeConcurrent : MTL::DispatchTypeSerial;
161   Вызывает CurrentEncoder.BeginComputeCommandEncoding(DispatchType, bUseStageCounterSamples ? Device.GetCounterSampler() : nullptr)
165 Если (CurrentEncoderFence)
167   Вызывает CurrentEncoder.WaitForFence(CurrentEncoderFence)
168   Записывает в CurrentEncoderFence значение nullptr
171 Вызывает check(CurrentEncoder.IsComputeCommandEncoderActive())
```

<a id="sym-1168719"></a>

## FMetalRHICommandContext::EndComputeEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 174 · function

```
void FMetalRHICommandContext::EndComputeEncoder()
```

AST · строки 174–186

```
176 Вызывает check(CurrentEncoder.IsComputeCommandEncoderActive())
179 Ветка препроцессора — #if WITH_PROFILEGPU
180   Если (Device.SupportsFeature(EMetalFeaturesStageCounterSampling) && GMetalSampleComputeEncoderTimings)
182     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
183     Вызывает StateCache.ResetBindings()
```

<a id="sym-1168720"></a>

## FMetalRHICommandContext::BeginBlitEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 189 · function

```
void FMetalRHICommandContext::BeginBlitEncoder()
```

AST · строки 189–221

```
191 Операция — MTL_SCOPED_AUTORELEASE_POOL
193 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalSwitchToBlitTime)
194 Вызывает check(!bWithinRenderPass)
196 Если (!CurrentEncoder.GetCommandBuffer())
198   Вызывает StartCommandBuffer()
199   Вызывает check(CurrentEncoder.GetCommandBuffer())
202 Если (!CurrentEncoder.IsBlitCommandEncoderActive())
204   Если (CurrentEncoder.IsAnyCommandEncoderActive())
206     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
207     Вызывает StateCache.ResetBindings()
210   Объявляет — bool bUseStageCounterSamples = Device.SupportsFeature(EMetalFeaturesStageCounterSampling);
211   Вызывает CurrentEncoder.BeginBlitCommandEncoding(bUseStageCounterSamples ? Device.GetCounterSampler() : nullptr)
214 Если (CurrentEncoderFence)
216   Вызывает CurrentEncoder.WaitForFence(CurrentEncoderFence)
217   Записывает в CurrentEncoderFence значение nullptr
220 Вызывает check(CurrentEncoder.IsBlitCommandEncoderActive())
```

<a id="sym-1168721"></a>

## FMetalRHICommandContext::EndBlitEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 223 · function

```
void FMetalRHICommandContext::EndBlitEncoder()
```

AST · строки 223–234

```
225 Вызывает check(CurrentEncoder.IsBlitCommandEncoderActive())
227 Ветка препроцессора — #if WITH_PROFILEGPU
228   Если (Device.SupportsFeature(EMetalFeaturesStageCounterSampling) && GMetalSampleBlitEncoderTimings)
230     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
231     Вызывает StateCache.ResetBindings()
```

<a id="sym-1168722"></a>

## FMetalRHICommandContext::PushDescriptorUpdates

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 236 · function

```
void FMetalRHICommandContext::PushDescriptorUpdates()
```

AST · строки 236–249

```
238 Операция — MTL_SCOPED_AUTORELEASE_POOL
240 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
241   Если (PendingDescriptorUpdates.Num())
243     Вызывает check(!bWithinRenderPass)
245     Вызывает Device.GetBindlessDescriptorManager()->FlushPendingDescriptorUpdates(*this, PendingDescriptorUpdates)
246     Вызывает PendingDescriptorUpdates.Empty()
```

<a id="sym-1168723"></a>

## FMetalRHICommandContext::RHIBeginParallelRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 251 · function

```
void FMetalRHICommandContext::RHIBeginParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> InInfo,const TCHAR * InName)
```

AST · строки 251–317

```
253 Операция — MTL_SCOPED_AUTORELEASE_POOL
255 Вызывает PushDescriptorUpdates()
257 Записывает в RenderPassInfo значение *StaticCastSharedPtr<FRHIRenderPassInfo>(InInfo)
259 Записывает в ParallelRenderPassInfo значение new FMetalParallelRenderPassInfo
260 Записывает в InInfo->RHIPlatformData значение ParallelRenderPassInfo
262 Если (!CurrentEncoder.GetCommandBuffer())
264   Вызывает StartCommandBuffer()
265   Вызывает check(CurrentEncoder.GetCommandBuffer())
268 Вызывает check(CurrentEncoder.GetCommandBuffer())
270 Вызывает StateCache.SetStateDirty()
271 Вызывает StateCache.SetRenderTargetsActive(true)
273 Объявляет — FMetalQueryBufferRef VisBuffer = nullptr;
274 Если (RenderPassInfo.NumOcclusionQueries > 0)
276   Записывает в VisBuffer значение QueryBuffer->AcquireQueryBuffer(RenderPassInfo.NumOcclusionQueries)
279 Вызывает StateCache.StartRenderPass(RenderPassInfo, VisBuffer, nullptr, false)
280 Записывает в RenderPassDesc значение StateCache.GetRenderPassDescriptor()
282 Если (CurrentEncoder.IsAnyCommandEncoderActive())
284   Вызывает CurrentEncoder.EndEncoding()
287 Вызывает check(IsInParallelRenderingThread())
289 Вызывает CurrentEncoder.SetRenderPassDescriptor(RenderPassDesc)
290 Объявляет — bool bUseStageCounterSamples = Device.SupportsFeature(EMetalFeaturesStageCounterSampling);
291 Объявляет — MTLParallelRenderCommandEncoderPtr Encoder = CurrentEncoder.BeginParallelRenderCommandEncoding(bUseStageCounterSamples ? Device.GetCounterSampler() : nullptr);
293 Записывает в ParallelRenderPassInfo->ParallelEncoder значение Encoder
294 Записывает в ParallelRenderPassInfo->RenderPassDesc значение RenderPassDesc
296 Если (CurrentEncoderFence)
298   Вызывает CurrentEncoder.WaitForFence(CurrentEncoderFence)
299   Записывает в CurrentEncoderFence значение nullptr
302 Вызывает StateCache.SetRenderStoreActions(CurrentEncoder)
304 Записывает в bWithinRenderPass значение true
307 Если (RenderPassInfo.ColorRenderTargets[0].RenderTarget)
309   Объявляет — const FRHIRenderPassInfo::FColorEntry& RenderTargetView = RenderPassInfo.ColorRenderTargets[0];
310   Объявляет — FMetalSurface* RenderTarget = GetMetalSurfaceFromRHITexture(RenderTargetView.RenderTarget);
312   Объявляет — uint32 Width = FMath::Max((uint32)(RenderTarget->Texture->width() >> RenderTargetView.MipIndex), (uint32)1);
313   Объявляет — uint32 Height = FMath::Max((uint32)(RenderTarget->Texture->height() >> RenderTargetView.MipIndex), (uint32)1);
315   Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)Width, (float)Height, 1.0f)
```

<a id="sym-1168724"></a>

## FMetalRHICommandContext::RHIEndParallelRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 319 · function

```
void FMetalRHICommandContext::RHIEndParallelRenderPass()
```

AST · строки 319–339

```
321 Вызывает check(bWithinRenderPass)
323 Вызывает StateCache.FlushVisibilityResults(CurrentEncoder)
325 Вызывает CurrentEncoder.EndEncoding()
326 Вызывает StateCache.ResetBindings()
328 Записывает в bWithinRenderPass значение false
331 Вызывает UE::RHICore::ResolveRenderPassTargets(RenderPassInfo, [this](UE::RHICore::FResolveTextureInfo Info) { ResolveTexture(Info); })
336 Записывает в RenderPassDesc значение nullptr
338 Операция — delete ParallelRenderPassInfo
```

<a id="sym-1168725"></a>

## FMetalRHICommandContext::RHIEndParallelRenderPass::__anonc3d2d0d40202

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 332 · function

```
FMetalRHICommandContext::RHIEndParallelRenderPass::__anonc3d2d0d40202(UE::RHICore::FResolveTextureInfo Info)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [this]
333 Вызывает ResolveTexture(Info)
```

<a id="sym-1168726"></a>

## FMetalRHICommandContext::RHIBeginRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 341 · function

```
void FMetalRHICommandContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 341–401

```
343 Операция — MTL_SCOPED_AUTORELEASE_POOL
345 Вызывает PushDescriptorUpdates()
347 Записывает в RenderPassInfo значение InInfo
349 Если (!CurrentEncoder.GetCommandBuffer())
351   Вызывает StartCommandBuffer()
352   Вызывает check(CurrentEncoder.GetCommandBuffer())
355 Вызывает StateCache.SetStateDirty()
356 Вызывает StateCache.SetRenderTargetsActive(true)
358 Объявляет — FMetalQueryBufferRef VisBuffer = nullptr;
359 Если (InInfo.NumOcclusionQueries > 0)
361   Записывает в VisBuffer значение QueryBuffer->AcquireQueryBuffer(InInfo.NumOcclusionQueries)
364 Вызывает StateCache.StartRenderPass(InInfo, VisBuffer, nullptr, false)
366 Записывает в RenderPassDesc значение StateCache.GetRenderPassDescriptor()
368 Если (!CurrentEncoder.IsRenderCommandEncoderActive())
370   Если (CurrentEncoder.IsAnyCommandEncoderActive())
372     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
373     Вызывает StateCache.ResetBindings()
375   Вызывает CurrentEncoder.SetRenderPassDescriptor(RenderPassDesc)
376   Объявляет — bool bUseStageCounterSamples = Device.SupportsFeature(EMetalFeaturesStageCounterSampling);
377   Вызывает CurrentEncoder.BeginRenderCommandEncoding(bUseStageCounterSamples ? Device.GetCounterSampler() : nullptr)
380 Если (CurrentEncoderFence)
382   Вызывает CurrentEncoder.WaitForFence(CurrentEncoderFence)
383   Записывает в CurrentEncoderFence значение nullptr
385 Вызывает StateCache.SetRenderStoreActions(CurrentEncoder, false)
386 Вызывает check(CurrentEncoder.IsRenderCommandEncoderActive())
388 Записывает в bWithinRenderPass значение true
391 Если (InInfo.ColorRenderTargets[0].RenderTarget)
393   Объявляет — const FRHIRenderPassInfo::FColorEntry& RenderTargetView = InInfo.ColorRenderTargets[0];
394   Объявляет — FMetalSurface* RenderTarget = GetMetalSurfaceFromRHITexture(RenderTargetView.RenderTarget);
396   Объявляет — uint32 Width = FMath::Max((uint32)(RenderTarget->Texture->width() >> RenderTargetView.MipIndex), (uint32)1);
397   Объявляет — uint32 Height = FMath::Max((uint32)(RenderTarget->Texture->height() >> RenderTargetView.MipIndex), (uint32)1);
399   Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)Width, (float)Height, 1.0f)
```

<a id="sym-1168727"></a>

## FMetalRHICommandContext::RHIEndRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 403 · function

```
void FMetalRHICommandContext::RHIEndRenderPass()
```

AST · строки 403–423

```
405 Вызывает check(bWithinRenderPass)
406 Вызывает check(CurrentEncoder.IsRenderCommandEncoderActive())
408 Вызывает StateCache.FlushVisibilityResults(CurrentEncoder)
410 Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
412 Записывает в bWithinRenderPass значение false
415 Вызывает UE::RHICore::ResolveRenderPassTargets(RenderPassInfo, [this](UE::RHICore::FResolveTextureInfo Info) { ResolveTexture(Info); })
420 Вызывает StateCache.EndRenderPass()
421 Вызывает StateCache.ResetBindings()
422 Записывает в RenderPassDesc значение nullptr
```

<a id="sym-1168728"></a>

## FMetalRHICommandContext::RHIEndRenderPass::__anonc3d2d0d40302

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 416 · function

```
FMetalRHICommandContext::RHIEndRenderPass::__anonc3d2d0d40302(UE::RHICore::FResolveTextureInfo Info)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [this]
417 Вызывает ResolveTexture(Info)
```

<a id="sym-1168729"></a>

## FMetalRHICommandContext::ResolveTexture

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 425 · function

```
void FMetalRHICommandContext::ResolveTexture(UE::RHICore::FResolveTextureInfo Info)
```

AST · строки 425–478

```
427 Операция — MTL_SCOPED_AUTORELEASE_POOL
429 Объявляет — FMetalSurface* Source = GetMetalSurfaceFromRHITexture(Info.SourceTexture);
430 Объявляет — FMetalSurface* Destination = GetMetalSurfaceFromRHITexture(Info.DestTexture);
432 Объявляет — const FRHITextureDesc& SourceDesc = Source->GetDesc();
433 Объявляет — const FRHITextureDesc& DestinationDesc = Destination->GetDesc();
435 Объявляет — const bool bDepthStencil = SourceDesc.Format == PF_DepthStencil;
436 Объявляет — const bool bSupportsMSAADepthResolve = Device.SupportsFeature(EMetalFeaturesMSAADepthResolve);
437 Объявляет — const bool bSupportsMSAAStoreAndResolve = Device.SupportsFeature(EMetalFeaturesMSAAStoreAndResolve);
439 Вызывает check((!bDepthStencil && bSupportsMSAAStoreAndResolve) || (bDepthStencil && bSupportsMSAADepthResolve))
441 Объявляет — MTL::Origin Origin(0, 0, 0);
442 Объявляет — MTL::Size Size(0, 0, 1);
444 Если (Info.ResolveRect.IsValid())
446   Записывает в Origin.x значение Info.ResolveRect.X1
447   Записывает в Origin.y значение Info.ResolveRect.Y1
448   Записывает в Size.width значение Info.ResolveRect.X2 - Info.ResolveRect.X1
449   Записывает в Size.height значение Info.ResolveRect.Y2 - Info.ResolveRect.Y1
451 Иначе
453   Записывает в Size.width значение FMath::Max<uint32>(1, SourceDesc.Extent.X >> Info.MipLevel)
454   Записывает в Size.height значение FMath::Max<uint32>(1, SourceDesc.Extent.Y >> Info.MipLevel)
457 Объявляет — int32 ArraySliceBegin = Info.ArraySlice;
458 Объявляет — int32 ArraySliceEnd = Info.ArraySlice + 1;
460 Если (Info.ArraySlice < 0)
462   Записывает в ArraySliceBegin значение 0
463   Записывает в ArraySliceEnd значение SourceDesc.ArraySize
466 Вызывает BeginBlitEncoder()
468 Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
470 Вызывает check(Encoder)
472 Цикл — for (int32 ArraySlice = ArraySliceBegin; ArraySlice < ArraySliceEnd; ArraySlice++)
474   Вызывает Encoder->copyFromTexture(Source->MSAAResolveTexture.get(), ArraySlice, Info.MipLevel, Origin, Size, Destination->Texture.get(), ArraySlice, Info.MipLevel, Origin)
477 Вызывает EndBlitEncoder()
```

<a id="sym-1168730"></a>

## FMetalRHICommandContext::RHINextSubpass

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 480 · function

```
void FMetalRHICommandContext::RHINextSubpass()
```

AST · строки 480–493

```
482 Ветка препроцессора — #if PLATFORM_MAC
483   Если (RenderPassInfo.SubpassHint == ESubpassHint::DepthReadSubpass)
485     Если (CurrentEncoder.IsRenderCommandEncoderActive())
487       Объявляет — MTL::RenderCommandEncoder* RenderEncoder = CurrentEncoder.GetRenderCommandEncoder();
488       Вызывает check(RenderEncoder)
489       Вызывает RenderEncoder->memoryBarrier(MTL::BarrierScopeRenderTargets, MTL::RenderStageFragment, MTL::RenderStageVertex)
```

<a id="sym-1168731"></a>

## FMetalRHICommandContext::FillBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 495 · function

```
void FMetalRHICommandContext::FillBuffer(MTL::Buffer * Buffer,NS::Range Range,uint8 Value)
```

AST · строки 495–506

```
497 Вызывает check(Buffer)
498 Вызывает BeginBlitEncoder()
500 Объявляет — MTL::BlitCommandEncoder* TargetEncoder = CurrentEncoder.GetBlitCommandEncoder();
501 Вызывает check(TargetEncoder)
503 Вызывает TargetEncoder->fillBuffer(Buffer, Range, Value)
505 Вызывает EndBlitEncoder()
```

<a id="sym-1168732"></a>

## FMetalRHICommandContext::CopyFromTextureToBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 508 · function

```
void FMetalRHICommandContext::CopyFromTextureToBuffer(MTL::Texture * Texture,uint32 sourceSlice,uint32 sourceLevel,MTL::Origin sourceOrigin,MTL::Size sourceSize,FMetalBufferPtr toBuffer,uint32 destinationOffset,uint32 destinationBytesPerRow,uint32 destinationBytesPerImage,MTL::BlitOption options)
```

AST · строки 508–531

```
510 Вызывает BeginBlitEncoder()
511 Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
512 Вызывает check(Encoder)
514 Если (Texture)
516   Вызывает Encoder->copyFromTexture( Texture, sourceSlice, sourceLevel, sourceOrigin, sourceSize, toBuffer->GetMTLBuffer(), destinationOffset + toBuffer->GetOffset(), destinationBytesPerRow, destinationBytesPerImage, options )
530 Вызывает EndBlitEncoder()
```

<a id="sym-1168733"></a>

## FMetalRHICommandContext::CopyFromBufferToTexture

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 533 · function

```
void FMetalRHICommandContext::CopyFromBufferToTexture(FMetalBufferPtr Buffer,uint32 sourceOffset,uint32 sourceBytesPerRow,uint32 sourceBytesPerImage,MTL::Size sourceSize,MTL::Texture * toTexture,uint32 destinationSlice,uint32 destinationLevel,MTL::Origin destinationOrigin,MTL::BlitOption options)
```

AST · строки 533–551

```
535 Вызывает BeginBlitEncoder()
536 Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
537 Вызывает check(Encoder)
539 Если (options == MTL::BlitOptionNone)
541   Вызывает Encoder->copyFromBuffer(Buffer->GetMTLBuffer(), sourceOffset + Buffer->GetOffset(), sourceBytesPerRow, sourceBytesPerImage, sourceSize, toTexture, destinationSlice, destinationLevel, destinationOrigin)
544 Иначе
546   Вызывает Encoder->copyFromBuffer(Buffer->GetMTLBuffer(), sourceOffset + Buffer->GetOffset(), sourceBytesPerRow, sourceBytesPerImage, sourceSize, toTexture, destinationSlice, destinationLevel, destinationOrigin, options)
550 Вызывает EndBlitEncoder()
```

<a id="sym-1168734"></a>

## FMetalRHICommandContext::CopyFromTextureToTexture

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 553 · function

```
void FMetalRHICommandContext::CopyFromTextureToTexture(MTL::Texture * Texture,uint32 sourceSlice,uint32 sourceLevel,MTL::Origin sourceOrigin,MTL::Size sourceSize,MTL::Texture * toTexture,uint32 destinationSlice,uint32 destinationLevel,MTL::Origin destinationOrigin)
```

AST · строки 553–563

```
555 Вызывает BeginBlitEncoder()
557 Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
558 Вызывает check(Encoder)
560 Вызывает Encoder->copyFromTexture(Texture, sourceSlice, sourceLevel, sourceOrigin, sourceSize, toTexture, destinationSlice, destinationLevel, destinationOrigin)
562 Вызывает EndBlitEncoder()
```

<a id="sym-1168735"></a>

## FMetalRHICommandContext::CopyFromBufferToBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 565 · function

```
void FMetalRHICommandContext::CopyFromBufferToBuffer(FMetalBufferPtr SourceBuffer,NS::UInteger SourceOffset,FMetalBufferPtr DestinationBuffer,NS::UInteger DestinationOffset,NS::UInteger Size)
```

AST · строки 565–581

```
567 Вызывает BeginBlitEncoder()
569 Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
570 Вызывает check(Encoder)
572 Вызывает Encoder->copyFromBuffer( SourceBuffer->GetMTLBuffer(), SourceOffset + SourceBuffer->GetOffset(), DestinationBuffer->GetMTLBuffer(), DestinationOffset + DestinationBuffer->GetOffset(), Size )
580 Вызывает EndBlitEncoder()
```

<a id="sym-1168736"></a>

## FMetalRHICommandContext::Finalize

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 583 · function

```
void FMetalRHICommandContext::Finalize(TArray<FMetalPayload * > & OutPayloads)
```

AST · строки 583–628

```
585 Операция — MTL_SCOPED_AUTORELEASE_POOL
587 Если (CurrentEncoder.IsAnyCommandEncoderActive())
589   Если (CurrentEncoder.IsRenderCommandEncoderActive())
591     Вызывает RHIEndRenderPass()
593   Иначе
595     Вызывает CurrentEncoder.EndEncoding()
599 Вызывает PushDescriptorUpdates()
602 Если (CurrentEncoder.GetCommandBuffer())
604   Вызывает check(!bIsParallelContext)
605   Вызывает EndCommandBuffer()
609 Если (BatchedSyncPoints.ToWait.Num())
611   Объявляет — FMetalPayload* Payload = Payloads.Num() ? Payloads[0] : GetPayload(EPhase::Wait);
615   Вызывает Payload->SyncPointsToWait.Append(BatchedSyncPoints.ToWait)
616   Вызывает BatchedSyncPoints.ToWait.Reset()
619 Если (BatchedSyncPoints.ToSignal.Num())
621   Вызывает GetPayload(EPhase::Signal)->SyncPointsToSignal.Append(BatchedSyncPoints.ToSignal)
622   Вызывает BatchedSyncPoints.ToSignal.Reset()
625 Записывает в ContextSyncPoint значение nullptr
627 Вызывает OutPayloads.Append(MoveTemp(Payloads))
```

<a id="sym-1168737"></a>

## FMetalRHICommandContext::SignalSyncPoint

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 630 · function

```
void FMetalRHICommandContext::SignalSyncPoint(FMetalSyncPoint * SyncPoint)
```

AST · строки 630–638

```
632 Если (CurrentEncoder.GetCommandBuffer())
634   Вызывает EndCommandBuffer()
637 Вызывает GetPayload(EPhase::Signal)->SyncPointsToSignal.Add(SyncPoint)
```

<a id="sym-1168738"></a>

## FMetalRHICommandContext::WaitSyncPoint

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 640 · function

```
void FMetalRHICommandContext::WaitSyncPoint(FMetalSyncPoint * SyncPoint)
```

AST · строки 640–648

```
642 Если (CurrentEncoder.GetCommandBuffer())
644   Вызывает EndCommandBuffer()
647 Вызывает GetPayload(EPhase::Wait)->SyncPointsToWait.Add(SyncPoint)
```

<a id="sym-1168739"></a>

## FMetalRHICommandContext::SignalEvent

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 650 · function

```
void FMetalRHICommandContext::SignalEvent(MTLEventPtr Event,uint32_t SignalCount)
```

AST · строки 650–657

```
652 Если (!CurrentEncoder.GetCommandBuffer())
654   Вызывает StartCommandBuffer()
656 Вызывает CurrentEncoder.SignalEvent(Event, SignalCount)
```

<a id="sym-1168740"></a>

## FMetalRHICommandContext::WaitForEvent

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 659 · function

```
void FMetalRHICommandContext::WaitForEvent(MTLEventPtr Event,uint32_t SignalCount)
```

AST · строки 659–666

```
661 Если (!CurrentEncoder.GetCommandBuffer())
663   Вызывает StartCommandBuffer()
665 Вызывает CurrentEncoder.WaitForEvent(Event, SignalCount)
```

<a id="sym-1168741"></a>

## FMetalRHICommandContext::SignalSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 668 · function

```
void FMetalRHICommandContext::SignalSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

AST · строки 668–675

```
670 Если (!CurrentEncoder.GetCommandBuffer())
672   Вызывает StartCommandBuffer()
674 Вызывает CurrentEncoder.SignalEvent(Event, SignalCount)
```

<a id="sym-1168742"></a>

## FMetalRHICommandContext::WaitForSharedEvent

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 677 · function

```
void FMetalRHICommandContext::WaitForSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

AST · строки 677–684

```
679 Если (!CurrentEncoder.GetCommandBuffer())
681   Вызывает StartCommandBuffer()
683 Вызывает CurrentEncoder.WaitForEvent(Event, SignalCount)
```

<a id="sym-1168743"></a>

## FMetalRHICommandContext::StartCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 686 · function

```
void FMetalRHICommandContext::StartCommandBuffer()
```

AST · строки 686–698

```
688 Вызывает check(!CurrentEncoder.GetCommandBuffer())
690 Вызывает CurrentEncoder.StartCommandBuffer()
692 Объявляет — auto& Event = CurrentEncoder.GetCommandBuffer()->EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0);
693 Записывает в Event.GPUTimestampTOP значение 0
694 Вызывает CurrentEncoder.GetCommandBuffer()->SetBeginWorkTimestamp(&Event.GPUTimestampTOP)
697 Вызывает GetPayload(EPhase::Execute)->CommandBuffersToExecute.Add(CurrentEncoder.GetCommandBuffer())
```

<a id="sym-1168744"></a>

## FMetalRHICommandContext::EndCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 700 · function

```
void FMetalRHICommandContext::EndCommandBuffer()
```

AST · строки 700–714

```
702 Вызывает check(CurrentEncoder.GetCommandBuffer())
703 Вызывает check(!bWithinRenderPass)
705 Объявляет — auto& Event = CurrentEncoder.GetCommandBuffer()->EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>();
706 Записывает в Event.GPUTimestampBOP значение 0
707 Вызывает CurrentEncoder.GetCommandBuffer()->SetEndWorkTimestamp(&Event.GPUTimestampBOP)
709 Если (CurrentEncoder.IsAnyCommandEncoderActive())
711   Вызывает CurrentEncoder.EndEncoding()
713 Вызывает CurrentEncoder.EndCommandBuffer(this)
```

<a id="sym-1168745"></a>

## FMetalRHICommandContext::SynchronizeResource

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 716 · function

```
void FMetalRHICommandContext::SynchronizeResource(MTL::Resource * Resource)
```

AST · строки 716–727

```
718 Вызывает check(Resource)
719 Ветка препроцессора — #if PLATFORM_MAC
720   Вызывает BeginBlitEncoder()
721   Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
722   Вызывает check(Encoder)
724   Вызывает Encoder->synchronizeResource(Resource)
725   Вызывает EndBlitEncoder()
```

<a id="sym-1168746"></a>

## FMetalRHICommandContext::SynchronizeTexture

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 729 · function

```
void FMetalRHICommandContext::SynchronizeTexture(MTL::Texture * Texture,uint32 Slice,uint32 Level)
```

AST · строки 729–740

```
731 Вызывает check(Texture)
732 Ветка препроцессора — #if PLATFORM_MAC
733   Вызывает BeginBlitEncoder()
734   Объявляет — MTL::BlitCommandEncoder* Encoder = CurrentEncoder.GetBlitCommandEncoder();
735   Вызывает check(Encoder)
737   Вызывает Encoder->synchronizeTexture(Texture, Slice, Level)
738   Вызывает EndBlitEncoder()
```

<a id="sym-1168747"></a>

## FMetalRHICommandContext::GetCurrentCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 742 · function

```
FMetalCommandBuffer * FMetalRHICommandContext::GetCurrentCommandBuffer()
```

AST · строки 742–750

```
744 Объявляет — FMetalCommandBuffer* CommandBuffer = CurrentEncoder.GetCommandBuffer();
745 Если (!CommandBuffer)
747   Вызывает StartCommandBuffer()
749 Возвращает CurrentEncoder.GetCommandBuffer()
```

<a id="sym-1168748"></a>

## FMetalRHICommandContext::FlushProfilerStats

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 752 · function

```
void FMetalRHICommandContext::FlushProfilerStats()
```

AST · строки 752–760

```
755 Если (StatEvent)
757   Записывает в CurrentEncoder.GetCommandBuffer()->EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FStats>() значение StatEvent
758   Записывает в StatEvent значение {}
```

<a id="sym-1168749"></a>

## FMetalRHICommandContext::FlushCommands

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 762 · function

```
void FMetalRHICommandContext::FlushCommands(EMetalFlushFlags FlushFlags)
```

AST · строки 762–795

```
764 Объявляет — FMetalSyncPointRef SyncPoint;
765 Если (EnumHasAnyFlags(FlushFlags, EMetalFlushFlags::WaitForCompletion))
767   Записывает в SyncPoint значение FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU)
768   Вызывает SignalSyncPoint(SyncPoint)
771 Объявляет — FGraphEventRef SubmissionEvent;
772 Если (EnumHasAnyFlags(FlushFlags, EMetalFlushFlags::WaitForSubmission))
774   Записывает в SubmissionEvent значение FGraphEvent::CreateGraphEvent()
775   Записывает в GetPayload(EPhase::Signal)->SubmissionEvent значение SubmissionEvent
778 Объявляет — FMetalFinalizedCommands* FinalizedPayloads = new FMetalFinalizedCommands;
779 Вызывает Finalize(*FinalizedPayloads)
781 Объявляет — FDynamicRHI::FRHISubmitCommandListsArgs Args;
782 Вызывает Args.CommandLists.Add(FinalizedPayloads)
783 Вызывает FMetalDynamicRHI::Get().RHISubmitCommandLists(MoveTemp(Args))
785 Если (SyncPoint)
787   Вызывает SyncPoint->Wait()
790 Если (SubmissionEvent && !SubmissionEvent->IsComplete())
792   Вызывает SCOPED_NAMED_EVENT_TEXT("Submission_Wait", FColor::Turquoise)
793   Вызывает SubmissionEvent->Wait()
```

<a id="sym-1168750"></a>

## FMetalRHIUploadContext::FMetalRHIUploadContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 797 · function

```
FMetalRHIUploadContext::FMetalRHIUploadContext(FMetalDevice & Device)
```

AST · строки 797–801

```
799 Записывает в UploadContext значение new FMetalRHICommandContext(Device)
800 Вызывает UploadContext->ResetContext()
```

<a id="sym-1168751"></a>

## FMetalRHIUploadContext::~FMetalRHIUploadContext

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 803 · function

```
FMetalRHIUploadContext::~FMetalRHIUploadContext()
```

AST · строки 803–806

```
805 Операция — delete UploadContext
```

<a id="sym-1168752"></a>

## FMetalRHIUploadContext::Finalize

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 808 · function

```
void FMetalRHIUploadContext::Finalize(TArray<FMetalPayload * > & OutPayloads)
```

AST · строки 808–819

```
810 Перебор — for(auto& Function : UploadFunctions)
812   Вызывает Function(UploadContext)
815 Вызывает UploadContext->Finalize(OutPayloads)
817 Вызывает UploadFunctions.Reset()
818 Вызывает UploadContext->ResetContext()
```

<a id="sym-1168753"></a>

## FMetalContextArray::FMetalContextArray

Source/Runtime/Apple/MetalRHI/Private/MetalRHIContext.cpp, строка 821 · function

```
FMetalContextArray::FMetalContextArray(FRHIContextArray const & Contexts)
```

AST · строки 821–843

```
822 Инициализирует — : TRHIPipelineArray(InPlace, nullptr)
824 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
826   Объявляет — IRHIComputeContext* Context = Contexts[Pipeline];
828   Выбор ветви — switch (Pipeline)
830     Ветка default
831       Вызывает checkNoEntry()
832       Выходит из ближайшего цикла или switch — break;
834     Ветка ERHIPipeline::Graphics
835       Записывает в (*this)[Pipeline] значение Context ? static_cast<FMetalRHICommandContext*>(&Context->GetLowestLevelContext()) : nullptr
836       Выходит из ближайшего цикла или switch — break;
838     Ветка ERHIPipeline::AsyncCompute
839       Записывает в (*this)[Pipeline] значение Context ? static_cast<FMetalRHICommandContext*>(&Context->GetLowestLevelContext()) : nullptr
840       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168754"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetal,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1168755"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FMetalCommandBufferCompletionHandler,MTL::CommandBuffer *)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetalCommandBufferCompletionHandler,MTL::CommandBuffer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1168756"></a>

## IsMetalBindlessEnabled

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 143 · function

```
bool IsMetalBindlessEnabled()
```

AST · строки 143–146

```
145 Возвращает GRHIGlobals.bSupportsBindless
```

<a id="sym-1168757"></a>

## GetMetalSurfaceFromRHITexture

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 149 · prototype

```
FMetalSurface * GetMetalSurfaceFromRHITexture(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169287)

Комментарий исходника

```
Access the underlying surface object from any kind of texture
```

<a id="sym-1168758"></a>

## MetalIsSafeToUseRHIThreadResources

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 153 · function

```
bool MetalIsSafeToUseRHIThreadResources()
```

AST · строки 153–159

```
156 Возвращает (GIsMetalInitialized && !GIsRHIInitialized) || IsInRHIThread() || (IsInRenderingThread() && (!IsRunningRHIInSeparateThread() || !FRHICommandListExecutor::AreRHITasksActive() || FRHICommandListImmediate::IsStalled()))
```

<a id="sym-1168759"></a>

## GetMetalCubeFace

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 161 · function

```
int32 GetMetalCubeFace(ECubeFace Face)
```

AST · строки 161–174

```
164 Выбор ветви — switch (Face)
166   Ветка CubeFace_PosX
166     Операция — ;
167   Ветка default
167     Возвращает 0
168   Ветка CubeFace_NegX
168     Возвращает 1
169   Ветка CubeFace_PosY
169     Возвращает 2
170   Ветка CubeFace_NegY
170     Возвращает 3
171   Ветка CubeFace_PosZ
171     Возвращает 4
172   Ветка CubeFace_NegZ
172     Возвращает 5
```

<a id="sym-1168760"></a>

## GetMetalRTLoadAction

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 176 · function

```
MTL::LoadAction GetMetalRTLoadAction(ERenderTargetLoadAction LoadAction)
```

Границы Ctags · строки 176–185

```
178 Выбор ветви — switch(LoadAction)
180   Ветка ERenderTargetLoadAction::ENoAction
180     Возвращает MTL::LoadActionDontCare
181   Ветка ERenderTargetLoadAction::ELoad
181     Возвращает MTL::LoadActionLoad
182   Ветка ERenderTargetLoadAction::EClear
182     Возвращает MTL::LoadActionClear
183   Ветка default
183     Возвращает MTL::LoadActionDontCare
```

<a id="sym-1168761"></a>

## TranslatePrimitiveType

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 187 · prototype

```
MTL::PrimitiveType TranslatePrimitiveType(uint32 PrimitiveType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168183)

<a id="sym-1168762"></a>

## TranslatePrimitiveTopology

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 188 · prototype

```
MTL::PrimitiveTopologyClass TranslatePrimitiveTopology(uint32 PrimitiveType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168260)

<a id="sym-1168763"></a>

## UEToMetalFormat

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 190 · prototype

```
MTL::PixelFormat UEToMetalFormat(FMetalDevice & Device,EPixelFormat UEFormat,bool bSRGB)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169293)

<a id="sym-1168764"></a>

## GetMetalPixelFormatKey

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 192 · prototype

```
uint8 GetMetalPixelFormatKey(MTL::PixelFormat Format)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169296)

<a id="sym-1168765"></a>

## ResourceCast

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 200 · function

```
TMetalResourceTraits<TRHIType>::TConcreteType * ResourceCast(TRHIType * Resource)
```

AST · строки 200–203

```
202 Возвращает static_cast<typename TMetalResourceTraits<TRHIType>::TConcreteType*>(Resource)
```

<a id="sym-1168766"></a>

## ResourceCast

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 206 · function

```
const typename TMetalResourceTraits<TRHIType>::TConcreteType * ResourceCast(const TRHIType * Resource)
```

AST · строки 206–209

```
208 Возвращает static_cast<const typename TMetalResourceTraits<TRHIType>::TConcreteType*>(Resource)
```

<a id="sym-1168767"></a>

## ResourceCast

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 211 · function

```
FMetalSurface * ResourceCast(FRHITexture * Texture)
```

Возвращает результат GetMetalSurfaceFromRHITexture с аргументами Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–214

```
213 Возвращает GetMetalSurfaceFromRHITexture(Texture)
```

<a id="sym-1168768"></a>

## ResourceCast

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 216 · function

```
const FMetalSurface * ResourceCast(const FRHITexture * Texture)
```

Границы Ctags · строки 216–220

```
218 Вызывает unimplemented()
219 Возвращает nullptr
```

<a id="sym-1168769"></a>

## ValidateVersion

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 222 · prototype

```
MTL::LanguageVersion ValidateVersion(uint32 Version)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169016)

<a id="sym-1168770"></a>

## GetRHIShaderFrequency

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 241 · function

```
EShaderFrequency GetRHIShaderFrequency(EMetalShaderStages Stage)
```

AST · строки 241–264

```
243 Выбор ветви — switch (Stage)
245   Ветка EMetalShaderStages::Vertex
246     Возвращает SF_Vertex
247   Ветка EMetalShaderStages::Pixel
248     Возвращает SF_Pixel
249   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
250     Ветка EMetalShaderStages::Geometry
251       Возвращает SF_Geometry
253   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
254     Ветка EMetalShaderStages::Mesh
255       Возвращает SF_Mesh
256     Ветка EMetalShaderStages::Amplification
257       Возвращает SF_Amplification
259   Ветка EMetalShaderStages::Compute
260     Возвращает SF_Compute
261   Ветка default
262     Возвращает SF_NumFrequencies
```

<a id="sym-1168771"></a>

## GetMetalShaderFrequency

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 266 · function

```
EMetalShaderStages GetMetalShaderFrequency(EShaderFrequency Stage)
```

AST · строки 266–289

```
268 Выбор ветви — switch (Stage)
270   Ветка SF_Vertex
271     Возвращает EMetalShaderStages::Vertex
272   Ветка SF_Pixel
273     Возвращает EMetalShaderStages::Pixel
274   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
275     Ветка SF_Geometry
276       Возвращает EMetalShaderStages::Geometry
278   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
279     Ветка SF_Mesh
280       Возвращает EMetalShaderStages::Mesh
281     Ветка SF_Amplification
282       Возвращает EMetalShaderStages::Amplification
284   Ветка SF_Compute
285     Возвращает EMetalShaderStages::Compute
286   Ветка default
287     Возвращает EMetalShaderStages::Num
```

<a id="sym-1168772"></a>

## NSStringToFString

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 291 · function

```
FString NSStringToFString(NS::String * InputString)
```

AST с фрагментами · строки 291–294

```
293 Возвращает FString((__bridge CFStringRef)InputString)
```

<a id="sym-1168773"></a>

## FStringToNSString

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 296 · function

```
NS::String * FStringToNSString(const FString & InputString)
```

AST · строки 296–299

```
298 Возвращает ((NS::String*)InputString.GetCFString())->autorelease()
```

<a id="sym-1168774"></a>

## ShouldUseMemoryless

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 302 · prototype

```
bool ShouldUseMemoryless(ETextureCreateFlags Flags)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169285)

Комментарий исходника

```
helper functions to reduce copy and pasted checks all around
```

<a id="sym-1168775"></a>

## AllowMSAA

Source/Runtime/Apple/MetalRHI/Private/MetalRHIPrivate.h, строка 303 · prototype

```
bool AllowMSAA()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169286)

<a id="sym-1168776"></a>

## FMetalQueryBuffer::FMetalQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 38 · function

```
FMetalQueryBuffer::FMetalQueryBuffer(FMetalQueryBufferPool * InPool,FMetalBufferPtr InBuffer)
```

AST · строки 38–44

```
39 Инициализирует — : Pool(InPool) , Buffer(InBuffer) , WriteOffset(0)
42 Пустое тело функции.
```

<a id="sym-1168777"></a>

## FMetalQueryBuffer::~FMetalQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 46 · function

```
FMetalQueryBuffer::~FMetalQueryBuffer()
```

AST · строки 46–52

```
48 Если (GIsMetalInitialized && Buffer && Pool)
50   Вызывает Pool->ReleaseQueryBuffer(Buffer)
```

<a id="sym-1168778"></a>

## FMetalQueryBuffer::GetResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 54 · function

```
uint64 FMetalQueryBuffer::GetResult(uint32 Offset)
```

AST · строки 54–68

```
56 Объявляет — uint64 Result = 0;
58 Вызывает check(Buffer.IsValid())
59 Если (Buffer.IsValid())
61   Операция — MTL_SCOPED_AUTORELEASE_POOL
63   Записывает в Result значение *((uint64 const*)(((uint8*)Buffer->Contents()) + Offset))
67 Возвращает Result
```

<a id="sym-1168779"></a>

## FMetalQueryBufferPool::FMetalQueryBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 76 · function

```
FMetalQueryBufferPool::FMetalQueryBufferPool(FMetalDevice & InDevice)
```

AST · строки 76–87

```
77 Инициализирует — : CurrentBuffer{nullptr} , Buffers{} , Device{InDevice}
81 Записывает в BufferSize значение GMetalMaxQueryBufferSize
82 Если (!Device.GetDevice()->supportsFamily(MTL::GPUFamilyApple7))
85   Записывает в BufferSize значение FMath::Min(65528, GMetalMaxQueryBufferSize)
```

<a id="sym-1168780"></a>

## FMetalQueryBufferPool::~FMetalQueryBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 89 · function

```
FMetalQueryBufferPool::~FMetalQueryBufferPool()
```

AST · строки 89–92

```
90 Пустое тело функции.
```

<a id="sym-1168781"></a>

## FMetalQueryBufferPool::Allocate

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 94 · function

```
void FMetalQueryBufferPool::Allocate(FMetalQueryResult & NewQuery)
```

AST · строки 94–108

```
96 Вызывает check(IsValidRef(CurrentBuffer))
97 Объявляет — FMetalQueryBufferRef QB = CurrentBuffer;
99 Объявляет — uint32 Offset = Align(QB->WriteOffset, EQueryBufferAlignment);
100 Объявляет — uint32 End = Align(Offset + EQueryResultMaxSize, EQueryBufferAlignment);
102 Если (Align(QB->WriteOffset, EQueryBufferAlignment) + EQueryResultMaxSize <= BufferSize)
104   Записывает в NewQuery.SourceBuffer значение QB
105   Записывает в NewQuery.Offset значение Align(QB->WriteOffset, EQueryBufferAlignment)
106   Записывает в QB->WriteOffset значение Align(QB->WriteOffset, EQueryBufferAlignment) + EQueryResultMaxSize
```

<a id="sym-1168782"></a>

## FMetalQueryBufferPool::AcquireQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 110 · function

```
FMetalQueryBufferRef FMetalQueryBufferPool::AcquireQueryBuffer(uint32_t NumOcclusionQueries)
```

AST · строки 110–164

```
112 Объявляет — uint32_t RequiredSize = NumOcclusionQueries * EQueryResultMaxSize;
114 Если (CurrentBuffer)
117   Если (Align(CurrentBuffer->WriteOffset, EQueryBufferAlignment) + RequiredSize <= BufferSize)
119     Возвращает CurrentBuffer
121   Иначе
123     Вызывает ReleaseCurrentQueryBuffer()
128 Если (RequiredSize > BufferSize)
130   Записывает в BufferSize значение FMath::RoundUpToPowerOfTwo(RequiredSize)
132   Перебор — for(FMetalBufferPtr Buffer : Buffers)
134     Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
137   Вызывает Buffers.Empty()
140 Объявляет — FMetalBufferPtr Buffer;
142 Если (Buffers.Num())
144   Записывает в Buffer значение Buffers.Pop()
146 Иначе
148   Объявляет — MTL::ResourceOptions HazardTrackingMode = MTL::ResourceHazardTrackingModeUntracked;
149   Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
150   Если (bSupportsHeaps)
152     Записывает в HazardTrackingMode значение MTL::ResourceHazardTrackingModeTracked
155   Записывает в Buffer значение Device.GetResourceHeap().CreateBuffer(BufferSize, 16, BUF_Dynamic, FMetalCommandQueue::GetCompatibleResourceOptions((MTL::ResourceOptions)(BUFFER_CACHE_MODE | HazardTrackingMode | MTL::ResourceStorageModeShared)), true)
157   Вызывает FMemory::Memzero((((uint8*)Buffer->Contents())), BufferSize)
160 Вызывает check(Buffer)
162 Записывает в CurrentBuffer значение new FMetalQueryBuffer(this, MoveTemp(Buffer))
163 Возвращает CurrentBuffer
```

<a id="sym-1168783"></a>

## FMetalQueryBufferPool::GetCurrentQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 166 · function

```
FMetalQueryBufferRef FMetalQueryBufferPool::GetCurrentQueryBuffer()
```

AST · строки 166–169

```
168 Возвращает CurrentBuffer
```

<a id="sym-1168784"></a>

## FMetalQueryBufferPool::ReleaseCurrentQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 171 · function

```
void FMetalQueryBufferPool::ReleaseCurrentQueryBuffer()
```

AST · строки 171–181

```
173 Если (IsValidRef(CurrentBuffer) && (CurrentBuffer->WriteOffset > 0))
176   Вызывает FMetalDynamicRHI::Get().DeferredDelete([InBuffer = MoveTemp(CurrentBuffer)]() mutable { InBuffer = nullptr; })
```

<a id="sym-1168785"></a>

## FMetalQueryBufferPool::ReleaseCurrentQueryBuffer::__anon718a38050102

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 177 · function

```
FMetalQueryBufferPool::ReleaseCurrentQueryBuffer::__anon718a38050102()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [InBuffer = MoveTemp(CurrentBuffer)]
178 Записывает в InBuffer значение nullptr
```

<a id="sym-1168786"></a>

## FMetalQueryBufferPool::ReleaseQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 183 · function

```
void FMetalQueryBufferPool::ReleaseQueryBuffer(FMetalBufferPtr Buffer)
```

AST · строки 183–193

```
185 Если (Buffer->GetLength() >= BufferSize)
187   Вызывает Buffers.Add(Buffer)
189 Иначе
191   Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1168787"></a>

## FMetalQueryResult::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 200 · function

```
void FMetalQueryResult::Reset()
```

Выполняет присваивание bCompleted из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в bCompleted значение false
```

<a id="sym-1168788"></a>

## FMetalQueryResult::GetResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 205 · function

```
uint64 FMetalQueryResult::GetResult()
```

AST · строки 205–212

```
207 Если (IsValidRef(SourceBuffer))
209   Возвращает SourceBuffer->GetResult(Offset)
211 Возвращает 0
```

<a id="sym-1168789"></a>

## FMetalDynamicRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 218 · function

```
void FMetalDynamicRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 218–224

```
220 Объявляет — FMetalRHIRenderQuery* Query = ResourceCast(RenderQuery);
221 Вызывает Query->Begin_TopOfPipe()
223 Вызывает FDynamicRHI::RHIBeginRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1168790"></a>

## FMetalDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 226 · function

```
void FMetalDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 226–249

```
228 Объявляет — FMetalRHIRenderQuery* Query = ResourceCast(RenderQuery);
229 Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(Query->Type);
231 Если (QueryBatchData[0])
234   Записывает в Query->SyncPoint значение static_cast<FMetalSyncPoint*>(QueryBatchData[0])
236 Иначе
239   Записывает в Query->SyncPoint значение FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU)
241   Вызывает RHICmdList.EnqueueLambda([SyncPoint = Query->SyncPoint](FRHICommandListBase& RHICmdList) mutable { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); Context.BatchedSyncPoints.ToSignal.Emplace(MoveTemp(SyncPoint)); })
248 Вызывает FDynamicRHI::RHIEndRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1168791"></a>

## FMetalDynamicRHI::RHIEndRenderQuery_TopOfPipe::__anon718a38050202

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 242 · function

```
FMetalDynamicRHI::RHIEndRenderQuery_TopOfPipe::__anon718a38050202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [SyncPoint = Query->SyncPoint]
243 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
244 Вызывает Context.BatchedSyncPoints.ToSignal.Emplace(MoveTemp(SyncPoint))
```

<a id="sym-1168792"></a>

## FMetalDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 251 · function

```
void FMetalDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 251–258

```
253 Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(QueryType);
254 Объявляет — FMetalSyncPointRef QuerySyncPoint = FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU);
256 Записывает в QueryBatchData[0] значение QuerySyncPoint.GetReference()
257 Вызывает QuerySyncPoint->AddRef()
```

<a id="sym-1168793"></a>

## FMetalDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 260 · function

```
void FMetalDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 260–276

```
262 Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(QueryType);
263 Вызывает checkf(QueryBatchData[0], TEXT("A query batch for this type is not open on this command list."))
265 Объявляет — FMetalSyncPointRef SyncPoint = static_cast<FMetalSyncPoint*>(QueryBatchData[0]);
268 Вызывает SyncPoint->Release()
269 Записывает в QueryBatchData[0] значение nullptr
271 Вызывает RHICmdList.EnqueueLambda([SyncPoint = MoveTemp(SyncPoint), QueryType](FRHICommandListBase& ExecutingCmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList); Context.BatchedSyncPoints.ToSignal.Add(SyncPoint); })
```

<a id="sym-1168794"></a>

## FMetalDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe::__anon718a38050302

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 272 · function

```
FMetalDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe::__anon718a38050302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 272–275

```
271 Захват лямбды — [SyncPoint = MoveTemp(SyncPoint), QueryType]
273 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList);
274 Вызывает Context.BatchedSyncPoints.ToSignal.Add(SyncPoint)
```

<a id="sym-1168795"></a>

## FMetalRHICommandContext::RHIBeginRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 278 · function

```
void FMetalRHICommandContext::RHIBeginRenderQuery(FRHIRenderQuery * QueryRHI)
```

AST · строки 278–283

```
280 Операция — MTL_SCOPED_AUTORELEASE_POOL
281 Объявляет — FMetalRHIRenderQuery* Query = ResourceCast(QueryRHI);
282 Вызывает Query->Begin(this)
```

<a id="sym-1168796"></a>

## FMetalRHICommandContext::RHIEndRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 285 · function

```
void FMetalRHICommandContext::RHIEndRenderQuery(FRHIRenderQuery * QueryRHI)
```

AST · строки 285–290

```
287 Операция — MTL_SCOPED_AUTORELEASE_POOL
288 Объявляет — FMetalRHIRenderQuery* Query = ResourceCast(QueryRHI);
289 Вызывает Query->End(this)
```

<a id="sym-1168797"></a>

## FMetalRHIRenderQuery::FMetalRHIRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 297 · function

```
FMetalRHIRenderQuery::FMetalRHIRenderQuery(FMetalDevice & MetalDevice,ERenderQueryType InQueryType)
```

AST · строки 297–305

```
298 Инициализирует — : Device(MetalDevice) , Type{InQueryType} , Buffer{} , Result{0} , bAvailable{false}
303 Пустое тело функции.
```

<a id="sym-1168798"></a>

## FMetalRHIRenderQuery::~FMetalRHIRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 307 · function

```
FMetalRHIRenderQuery::~FMetalRHIRenderQuery()
```

Выполняет присваивание Buffer.Offset из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–310

```
309 Записывает в Buffer.Offset значение 0
```

<a id="sym-1168799"></a>

## FMetalRHIRenderQuery::Begin_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 312 · function

```
void FMetalRHIRenderQuery::Begin_TopOfPipe()
```

AST · строки 312–316

```
314 Вызывает Buffer.Reset()
315 Записывает в bAvailable значение false
```

<a id="sym-1168800"></a>

## FMetalRHIRenderQuery::End_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 318 · function

```
void FMetalRHIRenderQuery::End_TopOfPipe()
```

AST · строки 318–325

```
320 Если (Type == RQT_AbsoluteTime)
322   Вызывает Buffer.Reset()
324 Записывает в bAvailable значение false
```

<a id="sym-1168801"></a>

## FMetalRHIRenderQuery::Begin

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 327 · function

```
void FMetalRHIRenderQuery::Begin(FMetalRHICommandContext * Context)
```

AST · строки 327–367

```
329 Записывает в Buffer.SourceBuffer значение nullptr
330 Записывает в Buffer.Offset значение 0
332 Записывает в Result значение 0
333 Записывает в bAvailable значение false
335 Выбор ветви — switch (Type)
337   Ветка RQT_Occlusion
340     Вызывает Context->GetQueryBufferPool()->Allocate(Buffer)
343     Вызывает AddRef()
345     Записывает в Buffer.bCompleted значение false
347     Если (Device.SupportsFeature(EMetalFeaturesCountingQueries) && (GQueryUseControlPrecisionBit > 0))
349       Вызывает Context->GetStateCache().SetVisibilityResultMode(MTL::VisibilityResultModeCounting, Buffer.Offset)
351     Иначе
353       Вызывает Context->GetStateCache().SetVisibilityResultMode(MTL::VisibilityResultModeBoolean, Buffer.Offset)
355     Выходит из ближайшего цикла или switch — break;
357   Ветка RQT_AbsoluteTime
359     Выходит из ближайшего цикла или switch — break;
361   Ветка default
363     Вызывает check(0)
364     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168802"></a>

## FMetalRHIRenderQuery::End

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 369 · function

```
void FMetalRHIRenderQuery::End(FMetalRHICommandContext * Context)
```

AST · строки 369–402

```
371 Выбор ветви — switch (Type)
373   Ветка RQT_Occlusion
376     Вызывает Context->GetStateCache().SetVisibilityResultMode(MTL::VisibilityResultModeDisabled, 0)
377     Вызывает Context->GetCurrentCommandBuffer()->OcclusionQueries.Add(this)
378     Выходит из ближайшего цикла или switch — break;
380   Ветка RQT_AbsoluteTime
382     Вызывает AddRef()
385     Записывает в Buffer.SourceBuffer значение nullptr
386     Записывает в Buffer.Offset значение 0
387     Записывает в Buffer.bCompleted значение false
388     Записывает в Result значение 0
389     Записывает в bAvailable значение false
391     Записывает в CommandBuffer значение Context->GetCurrentCommandBuffer()
392     Вызывает CommandBuffer->TimestampQueries.Add(this)
394     Выходит из ближайшего цикла или switch — break;
396   Ветка default
398     Вызывает check(0)
399     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168803"></a>

## FMetalRHIRenderQuery::SampleOcclusionResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 404 · function

```
void FMetalRHIRenderQuery::SampleOcclusionResult()
```

AST · строки 404–411

```
406 Вызывает checkSlow(Type == RQT_Occlusion)
407 Записывает в Result значение Buffer.GetResult()
410 Вызывает Release()
```

<a id="sym-1168804"></a>

## FMetalRHIRenderQuery::GetResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.cpp, строка 413 · function

```
bool FMetalRHIRenderQuery::GetResult(uint64 & OutNumPixels,bool bWait,uint32 GPUIndex)
```

AST · строки 413–432

```
415 Если (!bAvailable)
417   Если (!SyncPoint->IsComplete())
419     Если (bWait)
421       Вызывает SyncPoint->Wait()
423     Иначе
425       Возвращает false
430 Записывает в OutNumPixels значение Result
431 Возвращает true
```

<a id="sym-1168805"></a>

## FMetalQueryBuffer::FMetalQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 33 · prototype

```
FMetalQueryBuffer::FMetalQueryBuffer(FMetalQueryBufferPool * Pool,FMetalBufferPtr InBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168776)

<a id="sym-1168806"></a>

## FMetalQueryBuffer::~FMetalQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 34 · prototype

```
FMetalQueryBuffer::~FMetalQueryBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168777)

<a id="sym-1168807"></a>

## FMetalQueryBuffer::GetResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 36 · prototype

```
uint64 FMetalQueryBuffer::GetResult(uint32 Offset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168778)

<a id="sym-1168808"></a>

## FMetalQueryBufferPool::FMetalQueryBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 60 · prototype

```
FMetalQueryBufferPool::FMetalQueryBufferPool()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1168809"></a>

## FMetalQueryBufferPool::FMetalQueryBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 62 · prototype

```
FMetalQueryBufferPool::FMetalQueryBufferPool(FMetalDevice & InDevice)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168779)

<a id="sym-1168810"></a>

## FMetalQueryBufferPool::~FMetalQueryBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 63 · prototype

```
FMetalQueryBufferPool::~FMetalQueryBufferPool()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168780)

<a id="sym-1168811"></a>

## FMetalQueryBufferPool::Allocate

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 65 · prototype

```
void FMetalQueryBufferPool::Allocate(FMetalQueryResult & NewQuery)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168781)

<a id="sym-1168812"></a>

## FMetalQueryBufferPool::AcquireQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 67 · prototype

```
FMetalQueryBufferRef FMetalQueryBufferPool::AcquireQueryBuffer(uint32_t NumOcclusionQueries)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168782)

<a id="sym-1168813"></a>

## FMetalQueryBufferPool::GetCurrentQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 68 · prototype

```
FMetalQueryBufferRef FMetalQueryBufferPool::GetCurrentQueryBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168783)

<a id="sym-1168814"></a>

## FMetalQueryBufferPool::ReleaseCurrentQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 69 · prototype

```
void FMetalQueryBufferPool::ReleaseCurrentQueryBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168784)

<a id="sym-1168815"></a>

## FMetalQueryBufferPool::ReleaseQueryBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 70 · prototype

```
void FMetalQueryBufferPool::ReleaseQueryBuffer(FMetalBufferPtr Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168786)

<a id="sym-1168816"></a>

## FMetalQueryResult::FMetalQueryResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 88 · prototype

```
FMetalQueryResult::FMetalQueryResult()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1168817"></a>

## FMetalQueryResult::~FMetalQueryResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 89 · prototype

```
FMetalQueryResult::~FMetalQueryResult()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1168818"></a>

## FMetalQueryResult::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 91 · prototype

```
void FMetalQueryResult::Reset()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168787)

<a id="sym-1168819"></a>

## FMetalQueryResult::GetResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 92 · prototype

```
uint64 FMetalQueryResult::GetResult()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168788)

<a id="sym-1168820"></a>

## FMetalRHIRenderQuery::FMetalRHIRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 109 · prototype

```
FMetalRHIRenderQuery::FMetalRHIRenderQuery(FMetalDevice & MetalDevice,ERenderQueryType InQueryType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168797)

<a id="sym-1168821"></a>

## FMetalRHIRenderQuery::~FMetalRHIRenderQuery

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 110 · prototype

```
FMetalRHIRenderQuery::~FMetalRHIRenderQuery()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168798)

<a id="sym-1168822"></a>

## FMetalRHIRenderQuery::Begin_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 112 · prototype

```
void FMetalRHIRenderQuery::Begin_TopOfPipe()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168799)

<a id="sym-1168823"></a>

## FMetalRHIRenderQuery::End_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 113 · prototype

```
void FMetalRHIRenderQuery::End_TopOfPipe()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168800)

<a id="sym-1168824"></a>

## FMetalRHIRenderQuery::Begin

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 118 · prototype

```
void FMetalRHIRenderQuery::Begin(FMetalRHICommandContext * Context)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168801)

Комментарий исходника

```
Kick off an occlusion test
```

<a id="sym-1168825"></a>

## FMetalRHIRenderQuery::End

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 123 · prototype

```
void FMetalRHIRenderQuery::End(FMetalRHICommandContext * Context)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168802)

Комментарий исходника

```
Finish up an occlusion test
```

<a id="sym-1168826"></a>

## FMetalRHIRenderQuery::SampleOcclusionResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 128 · prototype

```
void FMetalRHIRenderQuery::SampleOcclusionResult()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168803)

Комментарий исходника

```
Samples the occlusion result on the submission thread
```

<a id="sym-1168827"></a>

## FMetalRHIRenderQuery::GetResult

Source/Runtime/Apple/MetalRHI/Private/MetalRHIRenderQuery.h, строка 133 · prototype

```
bool FMetalRHIRenderQuery::GetResult(uint64 & OutNumPixels,bool bWait,uint32 GPUIndex)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168804)

Комментарий исходника

```
Get the query result
```

<a id="sym-1168828"></a>

## FMetalRHIStagingBuffer::FMetalRHIStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.cpp, строка 19 · function

```
FMetalRHIStagingBuffer::FMetalRHIStagingBuffer(FMetalDevice & InDevice)
```

AST · строки 19–24

```
20 Инициализирует — : FRHIStagingBuffer() , Device(InDevice)
22 Пустое тело функции.
```

<a id="sym-1168829"></a>

## FMetalRHIStagingBuffer::~FMetalRHIStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.cpp, строка 26 · function

```
FMetalRHIStagingBuffer::~FMetalRHIStagingBuffer()
```

AST · строки 26–33

```
28 Если (ShadowBuffer)
30   Вызывает FMetalDynamicRHI::Get().DeferredDelete(ShadowBuffer)
31   Записывает в ShadowBuffer значение nullptr
```

<a id="sym-1168830"></a>

## FMetalRHIStagingBuffer::Lock

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.cpp, строка 35 · function

```
void * FMetalRHIStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

AST · строки 35–42

```
37 Вызывает check(ShadowBuffer)
38 Вызывает check(!bIsLocked)
39 Записывает в bIsLocked значение true
40 Объявляет — uint8* BackingPtr = (uint8*)ShadowBuffer->Contents();
41 Возвращает BackingPtr + Offset
```

<a id="sym-1168831"></a>

## FMetalRHIStagingBuffer::Unlock

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.cpp, строка 44 · function

```
void FMetalRHIStagingBuffer::Unlock()
```

AST · строки 44–49

```
47 Вызывает check(bIsLocked)
48 Записывает в bIsLocked значение false
```

<a id="sym-1168832"></a>

## FMetalRHIStagingBuffer::GetGPUSizeBytes

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.cpp, строка 51 · function

```
uint64 FMetalRHIStagingBuffer::GetGPUSizeBytes() const
```

AST · строки 51–54

```
53 Возвращает ShadowBuffer ? ShadowBuffer->GetLength() : 0
```

<a id="sym-1168833"></a>

## FMetalRHIStagingBuffer::FMetalRHIStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.h, строка 20 · prototype

```
FMetalRHIStagingBuffer::FMetalRHIStagingBuffer(FMetalDevice & Device)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168828)

<a id="sym-1168834"></a>

## FMetalRHIStagingBuffer::~FMetalRHIStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.h, строка 21 · prototype

```
FMetalRHIStagingBuffer::~FMetalRHIStagingBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168829)

<a id="sym-1168835"></a>

## FMetalRHIStagingBuffer::Lock

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.h, строка 29 · prototype

```
void * FMetalRHIStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168830)

Комментарий исходника

```
Returns the pointer to read the buffer.

There is no actual locking, the buffer is always shared.  If this is not
fenced correctly, it will not have the expected data.
```

<a id="sym-1168836"></a>

## FMetalRHIStagingBuffer::Unlock

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.h, строка 31 · prototype

```
void FMetalRHIStagingBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168831)

<a id="sym-1168837"></a>

## FMetalRHIStagingBuffer::GetGPUSizeBytes

Source/Runtime/Apple/MetalRHI/Private/MetalRHIStagingBuffer.h, строка 33 · prototype

```
uint64 FMetalRHIStagingBuffer::GetGPUSizeBytes() const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168832)

<a id="sym-1168838"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Apple/MetalRHI/Private/MetalRHIVisionOSBridge.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogMetalVisionOS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1168839"></a>

## MetalRHIVisionOS::PresentImmersive

Source/Runtime/Apple/MetalRHI/Private/MetalRHIVisionOSBridge.cpp, строка 12 · function

```
void MetalRHIVisionOS::PresentImmersive(const MetalRHIVisionOS::PresentImmersiveParams & Params)
```

AST · строки 12–22

```
14 Объявляет — FMetalRHICommandContext* RHICommandContext = static_cast<FMetalRHICommandContext*>(Params.RHICommandContext);
15 Вызывает check(RHICommandContext)
16 Вызывает check(RHICommandContext->CustomPresentViewport)
18 Объявляет — FMetalViewport* Viewport = ResourceCast(RHICommandContext->CustomPresentViewport);
19 Вызывает check(Viewport)
21 Вызывает Viewport->PresentImmersive(Params)
```

<a id="sym-1168840"></a>

## FMetalShaderIdentifier::FMetalShaderIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 64 · function

```
FMetalShaderIdentifier::FMetalShaderIdentifier()
```

AST · строки 64–66

```
65 Инициализирует — : FMetalShaderIdentifier(0, 0, 0)
66 Пустое тело функции.
```

<a id="sym-1168841"></a>

## FMetalShaderIdentifier::FMetalShaderIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 68 · function

```
FMetalShaderIdentifier::FMetalShaderIdentifier(uint64_t IntersectionShaderHandle,uint64_t ShaderHandle,uint64 StaticSamplerTableVA)
```

AST · строки 68–75

```
69 Инициализирует — : ShaderIdentifier()
71 Записывает в ShaderIdentifier.intersectionShaderHandle значение IntersectionShaderHandle
72 Записывает в ShaderIdentifier.shaderHandle значение ShaderHandle
73 Записывает в ShaderIdentifier.localRootSignatureSamplersBuffer значение StaticSamplerTableVA
74 Записывает в ShaderIdentifier.pad0 значение ~0ull
```

<a id="sym-1168842"></a>

## FMetalShaderIdentifier::operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 80 · function

```
bool FMetalShaderIdentifier::operator ==(const FMetalShaderIdentifier & Other) const
```

AST · строки 80–87

```
82 Возвращает Data[0] == Other.Data[0] && Data[1] == Other.Data[1] && Data[2] == Other.Data[2] && Data[3] == Other.Data[3] && Shader == Other.Shader
```

<a id="sym-1168843"></a>

## FMetalShaderIdentifier::operator !=

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 89 · function

```
bool FMetalShaderIdentifier::operator !=(const FMetalShaderIdentifier & Other) const
```

AST · строки 89–92

```
91 Возвращает !(*this == Other)
```

<a id="sym-1168844"></a>

## FMetalShaderIdentifier::IsValid

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 94 · function

```
bool FMetalShaderIdentifier::IsValid() const
```

AST · строки 94–97

```
96 Возвращает *this != FMetalShaderIdentifier()
```

<a id="sym-1168845"></a>

## FMetalShaderIdentifier::SetData

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 99 · function

```
void FMetalShaderIdentifier::SetData(const void * InData)
```

AST · строки 99–102

```
101 Вызывает FMemory::Memcpy(Data, InData, sizeof(Data))
```

<a id="sym-1168846"></a>

## FMetalRayShaderLibrary::Reserve

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 109 · function

```
void FMetalRayShaderLibrary::Reserve(uint32 NumShaders)
```

AST · строки 109–113

```
111 Вызывает Shaders.Reserve(NumShaders)
112 Вызывает Identifiers.Reserve(NumShaders)
```

<a id="sym-1168847"></a>

## FMetalRayShaderLibrary::Find

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 115 · function

```
int32 FMetalRayShaderLibrary::Find(FShaderHash Hash) const
```

AST · строки 115–126

```
117 Цикл — for (int32 Index = 0; Index < Shaders.Num(); ++Index)
119   Если (Hash == Shaders[Index]->GetHash())
121     Возвращает Index
125 Возвращает INDEX_NONE
```

<a id="sym-1168848"></a>

## GetShaderHash64

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 132 · function

```
uint64 GetShaderHash64(FRHIRayTracingShader * ShaderRHI)
```

AST · строки 132–135

```
134 Возвращает ShaderRHI->GetHash().Hash
```

<a id="sym-1168849"></a>

## GenerateShaderName

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 137 · function

```
FString GenerateShaderName(const TCHAR * Prefix,uint64 Hash)
```

AST · строки 137–140

```
139 Возвращает FString::Printf(TEXT("%s_%016llx"), Prefix, Hash)
```

<a id="sym-1168850"></a>

## GenerateShaderName

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 142 · function

```
FString GenerateShaderName(FRHIRayTracingShader * ShaderRHI)
```

AST · строки 142–147

```
144 Объявляет — const FMetalRayShader* Shader = ResourceCast(ShaderRHI);
145 Объявляет — uint64 ShaderHash = GetShaderHash64(ShaderRHI);
146 Возвращает GenerateShaderName(*(Shader->EntryPoint), ShaderHash)
```

<a id="sym-1168851"></a>

## FMetalRayTracingPipelineCache::FMetalRayTracingPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 157 · function

```
FMetalRayTracingPipelineCache FMetalRayTracingPipelineCache::FMetalRayTracingPipelineCache()
```

AST · строки 157–175

```
160 Вызывает LLM_SCOPE_BYNAME(TEXT("FMetalRayTracing/PipelineCache"))
162 Объявляет — IRVersionedRootSignatureDescriptor LocalRootSignatureDesc;
163 Записывает в LocalRootSignatureDesc.version значение IRRootSignatureVersion_1_1
164 Записывает в LocalRootSignatureDesc.desc_1_1.Flags значение IRRootSignatureFlagNone
165 Записывает в LocalRootSignatureDesc.desc_1_1.pStaticSamplers значение nullptr
166 Записывает в LocalRootSignatureDesc.desc_1_1.NumStaticSamplers значение 0
167 Записывает в LocalRootSignatureDesc.desc_1_1.pParameters значение nullptr
168 Записывает в LocalRootSignatureDesc.desc_1_1.NumParameters значение 0
170 Объявляет — IRError *RootSignatureCreationError = nullptr;
171 Записывает в DefaultLocalRootSignature значение IRRootSignatureCreateFromDescriptor(&LocalRootSignatureDesc, &RootSignatureCreationError)
172 Вызывает checkf(DefaultLocalRootSignature && !RootSignatureCreationError, TEXT("Error: Failed to create default local root signature descriptor, error code %u"), RootSignatureCreationError ? IRErrorGetCode(RootSignatureCreationError) : IRErrorCodeNoError)
174 Записывает в CurrentShaderIdentifier значение 0ull
```

<a id="sym-1168852"></a>

## FMetalRayTracingPipelineCache::~FMetalRayTracingPipelineCache

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 177 · function

```
FMetalRayTracingPipelineCache::~FMetalRayTracingPipelineCache()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает Reset()
```

<a id="sym-1168853"></a>

## FMetalRayTracingPipelineCache::FKey::operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 190 · function

```
bool FMetalRayTracingPipelineCache::FKey::operator ==(const FKey & Other) const
```

AST · строки 190–197

```
192 Возвращает ShaderHash == Other.ShaderHash && MaxAttributeSizeInBytes == Other.MaxAttributeSizeInBytes && MaxPayloadSizeInBytes == Other.MaxPayloadSizeInBytes && GlobalRootSignature == Other.GlobalRootSignature && LocalRootSignature == Other.LocalRootSignature
```

<a id="sym-1168854"></a>

## FMetalRayTracingPipelineCache::GetTypeHash

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 199 · function

```
uint32 FMetalRayTracingPipelineCache::GetTypeHash(const FKey & Key)
```

AST · строки 199–202

```
201 Возвращает Key.ShaderHash
```

<a id="sym-1168855"></a>

## FMetalRayTracingPipelineCache::FEntry::FEntry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 217 · prototype

```
FMetalRayTracingPipelineCache::FEntry::FEntry()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1168856"></a>

## FMetalRayTracingPipelineCache::FEntry::FEntry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 218 · prototype

```
FMetalRayTracingPipelineCache::FEntry::FEntry(FEntry && Other)
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1168857"></a>

## FMetalRayTracingPipelineCache::FEntry::FEntry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 220 · prototype

```
FMetalRayTracingPipelineCache::FEntry::FEntry(const FEntry &)
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1168858"></a>

## FMetalRayTracingPipelineCache::FEntry::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 221 · prototype

```
FEntry & FMetalRayTracingPipelineCache::FEntry::operator =(const FEntry &)
```

Явное объявление · строки 221–221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1168859"></a>

## FMetalRayTracingPipelineCache::FEntry::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 222 · prototype

```
FEntry & FMetalRayTracingPipelineCache::FEntry::operator =(FEntry && Other)
```

Явное объявление · строки 222–222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1168860"></a>

## FMetalRayTracingPipelineCache::FEntry::GetPrimaryExportNameChars

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 224 · function

```
const TCHAR * FMetalRayTracingPipelineCache::FEntry::GetPrimaryExportNameChars()
```

AST · строки 224–228

```
226 Вызывает checkf(ExportNames.Num()!=0, TEXT("This ray tracing shader collection does not export any symbols."))
227 Возвращает *(ExportNames[0])
```

<a id="sym-1168861"></a>

## FMetalRayTracingPipelineCache::GetCollectionTypeName

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 242 · function

```
const TCHAR * FMetalRayTracingPipelineCache::GetCollectionTypeName(ECollectionType Type)
```

AST · строки 242–259

```
244 Выбор ветви — switch (Type)
246   Ветка ECollectionType::Unknown
247     Возвращает TEXT("Unknown")
248   Ветка ECollectionType::RayGen
249     Возвращает TEXT("RayGen")
250   Ветка ECollectionType::Miss
251     Возвращает TEXT("Miss")
252   Ветка ECollectionType::HitGroup
253     Возвращает TEXT("HitGroup")
254   Ветка ECollectionType::Callable
255     Возвращает TEXT("Callable")
256   Ветка default
257     Возвращает TEXT("")
```

<a id="sym-1168862"></a>

## FMetalRayTracingPipelineCache::GetOrCompileShader

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 261 · function

```
FEntry * FMetalRayTracingPipelineCache::GetOrCompileShader(FMetalDevice & Device,FMetalRayShader * Shader,IRRootSignature * GlobalRootSignature,uint32 MaxAttributeSizeInBytes,uint32 MaxPayloadSizeInBytes,ECollectionType CollectionType,FGraphEventArray & CompletionList,bool * bOutCacheHit=nullptr)
```

AST · строки 261–324

```
271 Объявляет — FScopeLock Lock(&CriticalSection);
273 Объявляет — const uint64 ShaderHash = GetShaderHash64(Shader);
275 Объявляет — IRRootSignature* LocalRootSignature = nullptr;
276 Если (CollectionType == ECollectionType::RayGen)
279   Записывает в LocalRootSignature значение DefaultLocalRootSignature
281 Иначе
284   Записывает в LocalRootSignature значение Shader->GetLocalRootSignature()
287 Вызывает check(GlobalRootSignature || LocalRootSignature)
289 Объявляет — FKey CacheKey;
290 Записывает в CacheKey.ShaderHash значение ShaderHash
291 Записывает в CacheKey.MaxAttributeSizeInBytes значение MaxAttributeSizeInBytes
292 Записывает в CacheKey.MaxPayloadSizeInBytes значение MaxPayloadSizeInBytes
293 Записывает в CacheKey.GlobalRootSignature значение GlobalRootSignature
294 Записывает в CacheKey.LocalRootSignature значение LocalRootSignature
296 Объявляет — FEntry*& FindResult = Cache.FindOrAdd(CacheKey);
298 Если (FindResult)
300   Если (bOutCacheHit)
300     Записывает в *bOutCacheHit значение true
302 Иначе
304   Если (bOutCacheHit)
304     Записывает в *bOutCacheHit значение false
306   Если (FindResult == nullptr)
308     Записывает в FindResult значение new FEntry
311   Объявляет — FEntry& Entry = *FindResult;
313   Записывает в Entry.CollectionType значение CollectionType
314   Записывает в Entry.Shader значение Shader
318   Вызывает Entry.ExportNames.Add(GenerateShaderName(GetCollectionTypeName(CollectionType), ShaderHash))
319   Вызывает checkf(Entry.ExportNames.Num() == 1, TEXT("Primary export name must always be first."))
323 Возвращает FindResult
```

<a id="sym-1168863"></a>

## FMetalRayTracingPipelineCache::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 326 · function

```
void FMetalRayTracingPipelineCache::Reset()
```

AST · строки 326–338

```
328 Объявляет — FScopeLock Lock(&CriticalSection);
330 Перебор — for (auto It : Cache)
332   Операция — delete It.Value
335 Вызывает Cache.Reset()
337 Вызывает IRRootSignatureDestroy(DefaultLocalRootSignature)
```

<a id="sym-1168864"></a>

## FMetalRayTracingPipelineCache::GetCurrentShaderIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 341 · function

```
uint64_t FMetalRayTracingPipelineCache::GetCurrentShaderIdentifier()
```

AST · строки 341–344

```
343 Возвращает CurrentShaderIdentifier
```

<a id="sym-1168865"></a>

## FMetalRayTracingPipelineCache::NextShaderIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 346 · function

```
uint64_t FMetalRayTracingPipelineCache::NextShaderIdentifier()
```

AST · строки 346–349

```
348 Возвращает ++CurrentShaderIdentifier
```

<a id="sym-1168866"></a>

## RoundUpToNextMultiple

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 363 · function

```
t_A RoundUpToNextMultiple(const t_A & a,const t_B & b)
```

AST · строки 363–366

```
365 Возвращает ((a - 1) / b + 1) * b
```

<a id="sym-1168867"></a>

## ProcessUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 370 · function

```
void ProcessUniformBuffer(FMetalBufferPtr BackingBuffer,const TArray<TRefCountPtr<FRHIResource>> & CapturedResourceTable,FMetalStateCache & StateCache)
```

AST · строки 370–418

```
372 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(BackingBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
374 Перебор — for(const TRefCountPtr<FRHIResource>& RHIResourceRef : CapturedResourceTable)
376   Объявляет — FRHIResource* Resource = RHIResourceRef.GetReference();
378   Если (!Resource)
380     Переходит к следующей итерации — continue;
383   Выбор ветви — switch(Resource->GetType())
385     Ветка RRT_Texture
387       Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(static_cast<FRHITexture*>(Resource));
388       Вызывает StateCache.IRMakeTextureResident(EMetalShaderStages::Compute, Surface->Texture.get())
389       Выходит из ближайшего цикла или switch — break;
391     Ветка RRT_TextureReference
393       Объявляет — FRHITexture* TextureRHI = ((FRHITextureReference*)Resource)->GetReferencedTexture();
394       Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
395       Вызывает StateCache.IRMakeTextureResident(EMetalShaderStages::Compute, Surface->Texture.get())
396       Выходит из ближайшего цикла или switch — break;
398     Ветка RRT_UnorderedAccessView
400       Если (FRHIUnorderedAccessView* UAV = static_cast<FRHIUnorderedAccessView*>(Resource))
402         Вызывает StateCache.IRMakeUAVResident(EMetalShaderStages::Compute, static_cast<FMetalUnorderedAccessView*>(UAV))
404       Выходит из ближайшего цикла или switch — break;
406     Ветка RRT_ShaderResourceView
408       Если (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Resource))
410         Вызывает StateCache.IRMakeSRVResident(EMetalShaderStages::Compute, static_cast<FMetalShaderResourceView*>(SRV))
412       Выходит из ближайшего цикла или switch — break;
414     Ветка default
415       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1168868"></a>

## ProcessUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 420 · function

```
void ProcessUniformBuffer(FRHIUniformBuffer * UniformBuffer,FMetalStateCache & StateCache)
```

AST · строки 420–425

```
422 Объявляет — FMetalUniformBuffer* UB = ResourceCast(UniformBuffer);
423 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(UB->BackingBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
424 Вызывает ProcessUniformBuffer(UB->BackingBuffer, UniformBuffer->GetResourceTable(), StateCache)
```

<a id="sym-1168869"></a>

## FMetalRayTracingShaderBindingTable::WriteData

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 430 · function

```
void FMetalRayTracingShaderBindingTable::WriteData(uint32 WriteOffset,const void * InData,uint32 InDataSize)
```

AST · строки 430–443

```
432 Ветка препроцессора — #if DO_CHECK && DO_GUARD_SLOW
433   Вызывает Data.RangeCheck(WriteOffset)
434   Вызывает Data.RangeCheck(WriteOffset + InDataSize - 1)
437 Объявляет — void* DataOutOffset = Data.GetData() + WriteOffset;
438 Если (FMemory::Memcmp(DataOutOffset, InData, InDataSize) != 0)
440   Вызывает MarkBufferDirty()
441   Вызывает FMemory::Memcpy(DataOutOffset, InData, InDataSize)
```

<a id="sym-1168870"></a>

## FMetalRayTracingShaderBindingTable::CompareData

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 445 · function

```
void FMetalRayTracingShaderBindingTable::CompareData(uint32 Offset,const void * InData,uint32 InDataSize)
```

AST · строки 445–474

```
447 Ветка препроцессора — #if DO_CHECK
448   Объявляет — const uint8* CurrentData = Data.GetData() + Offset;
449   Объявляет — const uint8* InBytes = static_cast<const uint8*>(InData);
451   Если (FMemory::Memcmp(CurrentData, InBytes, InDataSize) != 0)
454     Объявляет — uint32 FirstDiff = 0;
455     Цикл — for (uint32 i = 0; i < InDataSize; ++i)
457       Если (CurrentData[i] != InBytes[i])
459         Записывает в FirstDiff значение i
460         Выходит из ближайшего цикла или switch — break;
464     Объявляет — const int32 BytesToDump = FMath::Min<int32>(64, InDataSize - FirstDiff);
466     Вызывает UE_LOGF(LogMetal, Error, "CompareData mismatch at buffer offset %u + %u (absolute byte %u), comparing %u bytes. Dumping %d bytes from first diff:", Offset, FirstDiff, Offset + FirstDiff, InDataSize, BytesToDump)
468     Вызывает UE_LOGF(LogMetal, Error, "  Current:  %ls", *BytesToHex(CurrentData + FirstDiff, BytesToDump))
469     Вызывает UE_LOGF(LogMetal, Error, "  Expected: %ls", *BytesToHex(InBytes + FirstDiff, BytesToDump))
471     Вызывает ensureMsgf(false, TEXT("SBT CompareData mismatch detected. See above log messages for byte offset and hex dump details."))
```

<a id="sym-1168871"></a>

## FMetalRayTracingShaderBindingTable::WriteLocalShaderRecord

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 476 · function

```
void FMetalRayTracingShaderBindingTable::WriteLocalShaderRecord(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 OffsetWithinRecord,const void * InData,uint32 InDataSize)
```

AST · строки 476–484

```
477 Вызывает checkfSlow(OffsetWithinRecord % 4 == 0, TEXT("SBT record parameters must be written on DWORD-aligned boundary"))
478 Вызывает checkfSlow(InDataSize % 4 == 0, TEXT("SBT record parameters must be DWORD-aligned"))
479 Вызывает checkfSlow(OffsetWithinRecord + InDataSize <= LocalRecordSizeUnaligned, TEXT("SBT record write request is out of bounds"))
481 Объявляет — const uint32 WriteOffset = ShaderTableOffset + LocalRecordStride * RecordIndex + OffsetWithinRecord;
483 Вызывает WriteData(WriteOffset, InData, InDataSize)
```

<a id="sym-1168872"></a>

## FMetalRayTracingShaderBindingTable::CompareLocalShaderRecord

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 486 · function

```
void FMetalRayTracingShaderBindingTable::CompareLocalShaderRecord(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 OffsetWithinRecord,const void * InData,uint32 InDataSize)
```

AST · строки 486–490

```
488 Объявляет — const uint32 Offset = ShaderTableOffset + LocalRecordStride * RecordIndex + OffsetWithinRecord;
489 Вызывает CompareData(Offset, InData, InDataSize)
```

<a id="sym-1168873"></a>

## FMetalRayTracingShaderBindingTable::FMetalRayTracingShaderBindingTable

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 493 · function

```
FMetalRayTracingShaderBindingTable::FMetalRayTracingShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer,FMetalDevice & InDevice)
```

AST · строки 493–552

```
494 Инициализирует — : FRHIShaderBindingTable(Initializer), Device(InDevice)
497 Вызывает checkf(Initializer.LocalBindingDataSize <= 4096, TEXT("The maximum size of a local root signature is 4KB."))
498 Вызывает check(Initializer.ShaderBindingMode != ERayTracingShaderBindingMode::Disabled)
500 Записывает в Lifetime значение Initializer.Lifetime
501 Записывает в HitGroupIndexingMode значение Initializer.HitGroupIndexingMode
502 Записывает в ShaderBindingMode значение Initializer.ShaderBindingMode
503 Записывает в NumShaderSlotsPerGeometrySegment значение Initializer.NumShaderSlotsPerGeometrySegment
505 Объявляет — const uint32 NumHitGroupSlots = Initializer.HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow ? Initializer.NumGeometrySegments * Initializer.NumShaderSlotsPerGeometrySegment : 1;
508 Записывает в NumMissRecords значение Initializer.NumMissShaderSlots
509 Записывает в NumHitRecords значение NumHitGroupSlots
510 Записывает в NumCallableRecords значение Initializer.NumCallableShaderSlots
512 Записывает в LocalRecordSizeUnaligned значение ShaderIdentifierSize + Initializer.LocalBindingDataSize
513 Записывает в LocalRecordStride значение RoundUpToNextMultiple(LocalRecordSizeUnaligned, METAL_RAYTRACING_SHADER_RECORD_BYTE_ALIGNMENT)
515 Объявляет — uint32 TotalDataSize = 0;
517 Записывает в HitGroupShaderTableOffset значение TotalDataSize
518 Обновляет TotalDataSize операцией += с NumHitGroupSlots * LocalRecordStride
519 Записывает в TotalDataSize значение RoundUpToNextMultiple(TotalDataSize, METAL_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
521 Записывает в CallableShaderTableOffset значение TotalDataSize
522 Обновляет TotalDataSize операцией += с Initializer.NumCallableShaderSlots * LocalRecordStride
523 Записывает в TotalDataSize значение RoundUpToNextMultiple(TotalDataSize, METAL_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
525 Записывает в MissShaderTableOffset значение TotalDataSize
526 Обновляет TotalDataSize операцией += с Initializer.NumMissShaderSlots * LocalRecordStride
527 Записывает в TotalDataSize значение RoundUpToNextMultiple(TotalDataSize, METAL_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
529 Вызывает Data.SetNumZeroed(TotalDataSize)
531 Ветка препроцессора — #if DO_CHECK
532   Записывает в bWasDefaultMissShaderSet значение false
535 Вызывает SetDefaultHitGroupIdentifier(FMetalShaderIdentifier::Null)
536 Вызывает SetDefaultMissShaderIdentifier(FMetalShaderIdentifier::Null)
537 Вызывает SetDefaultCallableShaderIdentifier(FMetalShaderIdentifier::Null)
540 Вызывает Data.SetAllowCPUAccess(true)
542 Если (Initializer.NumGeometrySegments > 0)
544   Объявляет — const uint32 RecordBufferSize = FMath::Max(1u, Initializer.NumGeometrySegments) * sizeof(FMetalHitGroupSystemParameters);
545   Вызывает InlineGeometryParameterData.SetNumUninitialized(RecordBufferSize)
548 Записывает в Lifetime значение Initializer.Lifetime
549 Записывает в HitGroupIndexingMode значение Initializer.HitGroupIndexingMode
550 Записывает в ShaderBindingMode значение Initializer.ShaderBindingMode
551 Записывает в NumShaderSlotsPerGeometrySegment значение Initializer.NumShaderSlotsPerGeometrySegment
```

<a id="sym-1168874"></a>

## FMetalRayTracingShaderBindingTable::~FMetalRayTracingShaderBindingTable

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 554 · function

```
FMetalRayTracingShaderBindingTable::~FMetalRayTracingShaderBindingTable()
```

AST · строки 554–562

```
556 Если (Buffer)
558   Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
561 Записывает в bWasDeleted значение true
```

<a id="sym-1168875"></a>

## FMetalRayTracingShaderBindingTable::SetLocalShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 565 · function

```
void FMetalRayTracingShaderBindingTable::SetLocalShaderParameters(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 565–568

```
567 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1168876"></a>

## FMetalRayTracingShaderBindingTable::SetLocalShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 570 · function

```
void FMetalRayTracingShaderBindingTable::SetLocalShaderParameters(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const void * InData,uint32 InDataSize)
```

Передаёт управление WriteLocalShaderRecord с аргументами ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, InData, InDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, InData, InDataSize)
```

<a id="sym-1168877"></a>

## FMetalRayTracingShaderBindingTable::SetMissShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 576 · function

```
void FMetalRayTracingShaderBindingTable::SetMissShaderParameters(uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 576–580

```
578 Объявляет — const uint32 ShaderTableOffset = MissShaderTableOffset;
579 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1168878"></a>

## FMetalRayTracingShaderBindingTable::SetCallableShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 583 · function

```
void FMetalRayTracingShaderBindingTable::SetCallableShaderParameters(uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 583–587

```
585 Объявляет — const uint32 ShaderTableOffset = CallableShaderTableOffset;
586 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1168879"></a>

## FMetalRayTracingShaderBindingTable::CopyLocalShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 589 · function

```
void FMetalRayTracingShaderBindingTable::CopyLocalShaderParameters(uint32 InShaderTableOffset,uint32 InDestRecordIndex,uint32 InSourceRecordIndex,uint32 InOffsetWithinRootSignature)
```

AST · строки 589–601

```
591 Объявляет — const uint32 BaseOffset = InShaderTableOffset + ShaderIdentifierSize + InOffsetWithinRootSignature;
592 Объявляет — const uint32 DestOffset = BaseOffset + LocalRecordStride * InDestRecordIndex;
593 Объявляет — const uint32 SourceOffset = BaseOffset + LocalRecordStride * InSourceRecordIndex;
594 Объявляет — const uint32 CopySize = LocalRecordStride - ShaderIdentifierSize - InOffsetWithinRootSignature;
595 Вызывает checkSlow(CopySize <= LocalRecordStride)
597 Вызывает FMemory::Memcpy( Data.GetData() + DestOffset, Data.GetData() + SourceOffset, CopySize)
```

<a id="sym-1168880"></a>

## FMetalRayTracingShaderBindingTable::CopyHitGroupParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 603 · function

```
void FMetalRayTracingShaderBindingTable::CopyHitGroupParameters(uint32 InDestRecordIndex,uint32 InSourceRecordIndex,uint32 InOffsetWithinRootSignature)
```

AST · строки 603–607

```
605 Объявляет — const uint32 ShaderTableOffset = HitGroupShaderTableOffset;
606 Вызывает CopyLocalShaderParameters(ShaderTableOffset, InDestRecordIndex, InSourceRecordIndex, InOffsetWithinRootSignature)
```

<a id="sym-1168881"></a>

## FMetalRayTracingShaderBindingTable::SetMissIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 609 · function

```
void FMetalRayTracingShaderBindingTable::SetMissIdentifier(uint32 RecordIndex,const FMetalShaderIdentifier & ShaderIdentifier)
```

AST · строки 609–619

```
611 Объявляет — const uint32 WriteOffset = MissShaderTableOffset + RecordIndex * LocalRecordStride;
612 Ветка препроцессора — #if DO_CHECK
613   Если (RecordIndex == 0)
615     Записывает в bWasDefaultMissShaderSet значение true
618 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1168882"></a>

## FMetalRayTracingShaderBindingTable::SetCallableIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 621 · function

```
void FMetalRayTracingShaderBindingTable::SetCallableIdentifier(uint32 RecordIndex,const FMetalShaderIdentifier & ShaderIdentifier)
```

AST · строки 621–625

```
623 Объявляет — const uint32 WriteOffset = CallableShaderTableOffset + RecordIndex * LocalRecordStride;
624 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1168883"></a>

## FMetalRayTracingShaderBindingTable::SetDefaultHitGroupIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 627 · function

```
void FMetalRayTracingShaderBindingTable::SetDefaultHitGroupIdentifier(const FMetalShaderIdentifier & ShaderIdentifier)
```

AST · строки 627–631

```
629 Объявляет — const uint32 WriteOffset = HitGroupShaderTableOffset;
630 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1168884"></a>

## FMetalRayTracingShaderBindingTable::SetHitGroupSystemParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 633 · function

```
void FMetalRayTracingShaderBindingTable::SetHitGroupSystemParameters(uint32 RecordIndex,const FMetalHitGroupSystemParameters & SystemParameters)
```

AST · строки 633–637

```
635 Объявляет — const uint32 ShaderTableOffset = HitGroupShaderTableOffset + RecordIndex * LocalRecordStride;
636 Вызывает WriteData(ShaderTableOffset + sizeof(IRShaderIdentifier), &SystemParameters, sizeof(SystemParameters))
```

<a id="sym-1168885"></a>

## FMetalRayTracingShaderBindingTable::SetHitGroupIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 639 · function

```
void FMetalRayTracingShaderBindingTable::SetHitGroupIdentifier(uint32 RecordIndex,const FMetalShaderIdentifier & ShaderIdentifier)
```

AST · строки 639–643

```
641 Объявляет — const uint32 WriteOffset = HitGroupShaderTableOffset + RecordIndex * LocalRecordStride;
642 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1168886"></a>

## FMetalRayTracingShaderBindingTable::SetDefaultMissShaderIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 645 · function

```
void FMetalRayTracingShaderBindingTable::SetDefaultMissShaderIdentifier(const FMetalShaderIdentifier & ShaderIdentifier)
```

AST · строки 645–656

```
648 Цикл — for (uint32 Index = 0; Index < NumMissRecords; ++Index)
650   Вызывает SetMissIdentifier(Index, ShaderIdentifier)
653 Ветка препроцессора — #if DO_CHECK
654   Записывает в bWasDefaultMissShaderSet значение false
```

<a id="sym-1168887"></a>

## FMetalRayTracingShaderBindingTable::SetDefaultCallableShaderIdentifier

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 658 · function

```
void FMetalRayTracingShaderBindingTable::SetDefaultCallableShaderIdentifier(const FMetalShaderIdentifier & ShaderIdentifier)
```

AST · строки 658–664

```
660 Цикл — for (uint32 Index = 0; Index < NumCallableRecords; ++Index)
662   Вызывает SetCallableIdentifier(Index, ShaderIdentifier)
```

<a id="sym-1168888"></a>

## FMetalRayTracingShaderBindingTable::Commit

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 666 · function

```
void FMetalRayTracingShaderBindingTable::Commit(FMetalRHICommandContext * Context,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 666–694

```
668 Вызывает check(Context)
670 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline))
672   Если (InlineBindingDataBuffer)
674     Объявляет — TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> RHICmdList(Context);
676     Объявляет — const uint32 ParameterBufferSize = InlineGeometryParameterData.Num();
677     Объявляет — FMetalRHIBuffer* InlineBuffer = (FMetalRHIBuffer*)InlineBindingDataBuffer;
679     Объявляет — FMetalBufferPtr TempBuffer = Device.GetResourceHeap().CreateBuffer(ParameterBufferSize, BufferBackedLinearTextureOffsetAlignment, BUF_Dynamic, MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared, true);
681     Объявляет — void* Result = TempBuffer->Contents();
682     Вызывает FMemory::Memcpy(Result, InlineGeometryParameterData.GetData(), ParameterBufferSize)
684     Вызывает Context->CopyFromBufferToBuffer(TempBuffer, 0, InlineBuffer->GetCurrentBuffer(), 0, ParameterBufferSize)
686     Вызывает FMetalDynamicRHI::Get().DeferredDelete(TempBuffer)
690 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
692   Вызывает CopyToGPU(*Context)
```

<a id="sym-1168889"></a>

## FMetalRayTracingShaderBindingTable::SetUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 696 · prototype

```
void FMetalRayTracingShaderBindingTable::SetUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 Offset,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168920)

<a id="sym-1168890"></a>

## FMetalRayTracingShaderBindingTable::SetHitGroupUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 699 · prototype

```
void FMetalRayTracingShaderBindingTable::SetHitGroupUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168921)

<a id="sym-1168891"></a>

## FMetalRayTracingShaderBindingTable::SetMissUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 702 · prototype

```
void FMetalRayTracingShaderBindingTable::SetMissUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168922)

<a id="sym-1168892"></a>

## FMetalRayTracingShaderBindingTable::SetCallableUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 705 · prototype

```
void FMetalRayTracingShaderBindingTable::SetCallableUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168923)

<a id="sym-1168893"></a>

## FMetalRayTracingShaderBindingTable::ResetResourceBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 708 · function

```
void FMetalRayTracingShaderBindingTable::ResetResourceBindings()
```

AST · строки 708–714

```
710 Цикл — for (uint32 i = 0; i < MaxBindingWorkers; ++i)
712   Вызывает ResourceBindings[i].Reset()
```

<a id="sym-1168894"></a>

## FMetalRayTracingShaderBindingTable::ShaderIdentifierAtOffset

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 716 · function

```
const IRShaderIdentifier & FMetalRayTracingShaderBindingTable::ShaderIdentifierAtOffset(uint32 Offset) const
```

Границы Ctags · строки 716–719

```
718 Возвращает *reinterpret_cast<const IRShaderIdentifier *>(Data.GetData() + Offset)
```

<a id="sym-1168895"></a>

## FMetalRayTracingShaderBindingTable::SetInlineGeometryParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 721 · function

```
void FMetalRayTracingShaderBindingTable::SetInlineGeometryParameters(uint32 SegmentIndex,const void * InData,uint32 InDataSize)
```

AST · строки 721–725

```
723 Объявляет — const uint32 WriteOffset = InDataSize * SegmentIndex;
724 Вызывает FMemory::Memcpy(&InlineGeometryParameterData[WriteOffset], InData, InDataSize)
```

<a id="sym-1168896"></a>

## FMetalRayTracingShaderBindingTable::GetInlineBindingDataSizeAndStride

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 727 · function

```
FRHISizeAndStride FMetalRayTracingShaderBindingTable::GetInlineBindingDataSizeAndStride() const
```

AST · строки 727–730

```
729 Возвращает FRHISizeAndStride { (uint64)InlineGeometryParameterData.Num(), sizeof(FMetalHitGroupSystemParameters) }
```

<a id="sym-1168897"></a>

## FMetalRayTracingShaderBindingTable::GetInlineRecordIndex

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 732 · function

```
uint32 FMetalRayTracingShaderBindingTable::GetInlineRecordIndex(uint32 RecordIndex) const
```

AST · строки 732–736

```
735 Возвращает (RecordIndex % NumShaderSlotsPerGeometrySegment == 0) ? RecordIndex / NumShaderSlotsPerGeometrySegment : INDEX_NONE
```

<a id="sym-1168898"></a>

## FMetalRayTracingShaderBindingTable::GetNumShaderSlotsPerGeometrySegment

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 738 · function

```
uint32 FMetalRayTracingShaderBindingTable::GetNumShaderSlotsPerGeometrySegment()
```

AST · строки 738–738

```
738 Возвращает NumShaderSlotsPerGeometrySegment
```

<a id="sym-1168899"></a>

## FMetalRayTracingShaderBindingTable::GetLifetime

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 739 · function

```
ERayTracingShaderBindingTableLifetime FMetalRayTracingShaderBindingTable::GetLifetime()
```

AST · строки 739–739

```
739 Возвращает Lifetime
```

<a id="sym-1168900"></a>

## FMetalRayTracingShaderBindingTable::CopyToGPU

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 741 · prototype

```
void FMetalRayTracingShaderBindingTable::CopyToGPU(FMetalRHICommandContext & Context)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168919)

<a id="sym-1168901"></a>

## FMetalRayTracingShaderBindingTable::MakeResident

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 743 · function

```
void FMetalRayTracingShaderBindingTable::MakeResident(FMetalStateCache & StateCache)
```

AST · строки 743–758

```
745 Цикл — for (uint32_t WorkerIdx = 0; WorkerIdx < MaxBindingWorkers; WorkerIdx++)
747   Перебор — for(MTL::Heap* Heap : BindingTableHeaps[WorkerIdx])
749     Вызывает StateCache.CacheHeapResidency(Heap, EMetalShaderStages::Compute)
752 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(Buffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
754 Перебор — for (const FBoundUniformBuffer& BoundUB : BoundUniformBuffers)
756   Вызывает ProcessUniformBuffer(BoundUB.BackingBuffer, BoundUB.CapturedResourceTable, StateCache)
```

<a id="sym-1168902"></a>

## FMetalRayTracingShaderBindingTable::GetShaderTableAddress

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 760 · function

```
uint64 FMetalRayTracingShaderBindingTable::GetShaderTableAddress() const
```

Возвращает результат Buffer->GetGPUAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает Buffer->GetGPUAddress()
```

<a id="sym-1168903"></a>

## FMetalRayTracingShaderBindingTable::GetDispatchRaysDesc

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 765 · function

```
IRDispatchRaysDescriptor FMetalRayTracingShaderBindingTable::GetDispatchRaysDesc(const FMetalShaderIdentifier & RayGenShaderIdentifier) const
```

AST · строки 765–802

```
767 Объявляет — const uint64 ShaderTableAddress = GetShaderTableAddress();
769 Объявляет — IRDispatchRaysDescriptor Desc = {};
771 Объявляет — FMetalBufferPtr RayGenRecords = Device.GetUniformAllocator()->Allocate(ShaderIdentifierSize);
772 Вызывает FMemory::Memcpy(RayGenRecords->Contents(), &RayGenShaderIdentifier, ShaderIdentifierSize)
774 Записывает в Desc.RayGenerationShaderRecord.StartAddress значение RayGenRecords->GetGPUAddress()
775 Записывает в Desc.RayGenerationShaderRecord.SizeInBytes значение METAL_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT
777 Записывает в Desc.MissShaderTable.StartAddress значение ShaderTableAddress + MissShaderTableOffset
778 Записывает в Desc.MissShaderTable.StrideInBytes значение LocalRecordStride
779 Записывает в Desc.MissShaderTable.SizeInBytes значение LocalRecordStride * NumMissRecords
781 Если (NumCallableRecords)
783   Записывает в Desc.CallableShaderTable.StartAddress значение ShaderTableAddress + CallableShaderTableOffset
784   Записывает в Desc.CallableShaderTable.StrideInBytes значение LocalRecordStride
785   Записывает в Desc.CallableShaderTable.SizeInBytes значение NumCallableRecords * LocalRecordStride
788 Если (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow)
790   Записывает в Desc.HitGroupTable.StartAddress значение ShaderTableAddress + HitGroupShaderTableOffset
791   Записывает в Desc.HitGroupTable.StrideInBytes значение LocalRecordStride
792   Записывает в Desc.HitGroupTable.SizeInBytes значение NumHitRecords * LocalRecordStride
794 Иначе
796   Записывает в Desc.HitGroupTable.StartAddress значение ShaderTableAddress + HitGroupShaderTableOffset
797   Записывает в Desc.HitGroupTable.StrideInBytes значение 0
798   Записывает в Desc.HitGroupTable.SizeInBytes значение METAL_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT
801 Возвращает Desc
```

<a id="sym-1168904"></a>

## FMetalRayTracingShaderBindingTable::GetShaderBindingMode

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 809 · function

```
ERayTracingShaderBindingMode FMetalRayTracingShaderBindingTable::GetShaderBindingMode() const
```

AST · строки 809–809

```
809 Возвращает ShaderBindingMode
```

<a id="sym-1168905"></a>

## FMetalRayTracingShaderBindingTable::GetHitGroupIndexingMode

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 810 · function

```
ERayTracingHitGroupIndexingMode FMetalRayTracingShaderBindingTable::GetHitGroupIndexingMode() const
```

AST · строки 810–810

```
810 Возвращает HitGroupIndexingMode
```

<a id="sym-1168906"></a>

## FMetalRayTracingShaderBindingTable::ResetBindingTableHeaps

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 812 · function

```
void FMetalRayTracingShaderBindingTable::ResetBindingTableHeaps()
```

AST · строки 812–818

```
814 Цикл — for (uint32 WorkerIdx = 0; WorkerIdx < MaxBindingWorkers; WorkerIdx++)
816   Вызывает BindingTableHeaps[WorkerIdx].Reset()
```

<a id="sym-1168907"></a>

## FMetalRayTracingShaderBindingTable::AddBindingTableHeaps

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 820 · function

```
void FMetalRayTracingShaderBindingTable::AddBindingTableHeaps(uint32 WorkerIndex,TSet<MTL::Heap * > & InHeaps)
```

AST · строки 820–823

```
822 Вызывает BindingTableHeaps[WorkerIndex].Append(InHeaps)
```

<a id="sym-1168908"></a>

## FMetalRayTracingShaderBindingTable::MarkBufferDirty

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 825 · function

```
void FMetalRayTracingShaderBindingTable::MarkBufferDirty()
```

Выполняет присваивание bBufferDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 825–825

```
825 Записывает в bBufferDirty значение true
```

<a id="sym-1168909"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 889 · function

```
FMetalRayTracingPipelineState FMetalRayTracingPipelineState::FMetalRayTracingPipelineState(FMetalDevice & Device,const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 889–1290

```
890 Инициализирует — : FRHIRayTracingPipelineState(Initializer)
892 Вызывает SCOPE_CYCLE_COUNTER(STAT_RTPSO_CreatePipeline)
894 Вызывает checkf(Initializer.GetRayGenTable().Num() > 0 || Initializer.bPartial, TEXT("Ray tracing pipelines must have at leat one ray generation shader."))
896 Объявляет — uint64 TotalCreationTime = 0;
897 Объявляет — uint64 CompileTime = 0;
898 Объявляет — uint64 LinkTime = 0;
899 Объявляет — uint32 NumCacheHits = 0;
901 Обновляет TotalCreationTime операцией -= с FPlatformTime::Cycles64()
903 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerHitGroups = Initializer.GetHitGroupTable();
904 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerMissShaders = Initializer.GetMissTable();
905 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerRayGenShaders = Initializer.GetRayGenTable();
906 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerCallableShaders = Initializer.GetCallableTable();
908 Объявляет — const uint32 MaxTotalShaders = InitializerRayGenShaders.Num() + InitializerMissShaders.Num() + InitializerHitGroups.Num() + InitializerCallableShaders.Num();
909 Вызывает checkf(MaxTotalShaders >= 1, TEXT("Ray tracing pipelines are expected to contain at least one shader"))
911 Объявляет — FMetalRayTracingPipelineCache* PipelineCache = Device.GetRayTracingPipelineCache();
913 Вызывает check(!GRHISupportsRayTracingPSOAdditions)
915 Объявляет — TArray<FMetalRayTracingPipelineCache::FEntry*> UniqueShaderCollections;
916 Вызывает UniqueShaderCollections.Reserve(MaxTotalShaders)
918 Объявляет — FGraphEventArray CompileCompletionList;
919 Вызывает CompileCompletionList.Reserve(MaxTotalShaders)
921 Объявляет — uint32 ShaderIdentifierIndex = 0;
922 Объявляет — const uint64 StaticSamplersTableVA = Device.GetStaticSamplers()->GetGPUAddress();
924 Объявляет — auto AddShaderCollection = [&Device, PipelineCache, &UniqueShaderHashes = this->PipelineShaderHashes, &UniqueShaderCollections, &Initializer, &NumCacheHits, &CompileTime, &CompileCompletionList, &ShaderIdentifierIndex, StaticSamplersTableVA] (FMetalRayShader* Shader, FMetalRayTracingPipelineCache::ECollectionType CollectionType) -> const FMetalShaderIdentifier* { const uint64 ShaderHash = GetShaderHash64(Shader); bool bCacheHit = false; CompileTime -= FPlatformTime::Cycles64(); FMetalRayTracingPipelineCache::FEntry* ShaderCacheEntry = PipelineCache->GetOrCompileShader(Device, Shader, Shader->GetGlobalRootSignature(), Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes, CollectionType, CompileCompletionList, &bCacheHit); if (FMetalShaderIdentifier** Info = UniqueShaderHashes.Find(ShaderHash)) { return *Info; } FMetalShaderIdentifier* Identifier = UniqueShaderHashes.Add(ShaderHash, new FMetalShaderIdentifier); if (Shader->HasVisibleFunctionEntryPoint()) { Identifier->ShaderIdentifier.shaderHandle = ++ShaderIdentifierIndex; } if (Shader->HasIntersectionFunctionEntryPoint()) { Identifier->ShaderIdentifier.intersectionShaderHandle = ++ShaderIdentifierIndex; } Identifier->ShaderIdentifier.localRootSignatureSamplersBuffer = StaticSamplersTableVA; Identifier->Shader = Shader; CompileTime += FPlatformTime::Cycles64(); UniqueShaderCollections.Add(ShaderCacheEntry); if (bCacheHit) { NumCacheHits++; } return Identifier; };
971 Записывает в MaxLocalRootSignatureSize значение 0
973 Объявляет — auto CollectShaders = [&](TArrayView<FRHIRayTracingShader*>& InitializerShaders, TArray<const FMetalShaderIdentifier*>& Entries, FMetalRayShaderLibrary& Library, TMap<FShaderHash, int32>* ShaderIndexByHash, EShaderFrequency Frequency, FMetalRayTracingPipelineCache::ECollectionType Type) { Entries.Reserve(InitializerShaders.Num()); Library.Reserve(InitializerShaders.Num()); for (FRHIRayTracingShader* ShaderRHI : InitializerShaders) { FMetalRayShader* Shader = ResourceCast(ShaderRHI); checkf(Shader, TEXT("A valid ray tracing shader must be provided for all elements in the FRayTracingPipelineStateInitializer shader table.")); check(Shader->GetShaderFrequency() == Frequency); if(Frequency != SF_RayGen) { MaxLocalRootSignatureSize = FMath::Max(MaxLocalRootSignatureSize, Shader->GetLocalRootSignatureSize()); } else { if(ShaderIndexByHash) { ShaderIndexByHash->Add(Shader->GetHash(), Library.Shaders.Num()); } } const FMetalShaderIdentifier* ShaderCacheEntry = AddShaderCollection(Shader, Type); Entries.Add(ShaderCacheEntry); Library.Shaders.Add(Shader); } };
1005 Объявляет — TArray<const FMetalShaderIdentifier*> RayGenShaderEntries;
1006 Объявляет — TMap<FShaderHash, int32> RayGenShaderIndexByHash;
1007 Вызывает CollectShaders(InitializerRayGenShaders, RayGenShaderEntries, RayGenShaders, &RayGenShaderIndexByHash, SF_RayGen, FMetalRayTracingPipelineCache::ECollectionType::RayGen)
1009 Объявляет — TArray<const FMetalShaderIdentifier*> MissShaderEntries;
1010 Вызывает CollectShaders(InitializerMissShaders, MissShaderEntries, MissShaders, nullptr, SF_RayMiss, FMetalRayTracingPipelineCache::ECollectionType::Miss)
1012 Объявляет — TArray<const FMetalShaderIdentifier*> HitGroupEntries;
1013 Вызывает CollectShaders(InitializerHitGroups, HitGroupEntries, HitGroupShaders, nullptr, SF_RayHitGroup, FMetalRayTracingPipelineCache::ECollectionType::HitGroup)
1015 Объявляет — TArray<const FMetalShaderIdentifier*> CallableShaderEntries;
1016 Вызывает CollectShaders(InitializerCallableShaders, CallableShaderEntries, CallableShaders, nullptr, SF_RayCallable, FMetalRayTracingPipelineCache::ECollectionType::Callable)
1019 Обновляет CompileTime операцией -= с FPlatformTime::Cycles64()
1021 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(CompileCompletionList)
1023 Обновляет CompileTime операцией += с FPlatformTime::Cycles64()
1025 Если (Initializer.bPartial)
1028   Завершает вызов без значения
1031 Объявляет — MTL::Device* MTLDevice = Device.GetDevice();
1033 Объявляет — MTL::ComputePipelineDescriptor* ComputePSODescriptor = MTL::ComputePipelineDescriptor::alloc()->init();
1035 Объявляет — TArray<MTL::Function*> NonBinaryFunctions;
1036 Объявляет — TArray<MTL::Function*> BinaryFunctions;
1038 Объявляет — auto AddFunction = [&NonBinaryFunctions, &BinaryFunctions](MTLFunctionPtr Function) { if (Function->options() & MTLFunctionOptionCompileToBinary) { if(!BinaryFunctions.Contains(Function.get())) { BinaryFunctions.Add(Function.get()); } } else { if(!NonBinaryFunctions.Contains(Function.get())) { NonBinaryFunctions.Add(Function.get()); } } };
1056 Объявляет — auto UpdateRayTracingLibrary = [&AddFunction, PipelineCache](FMetalRayShaderLibrary &Library, TArray<const FMetalShaderIdentifier*> &Entries, EShaderFrequency ExpectedFrequency) { Library.Identifiers.SetNumUninitialized(Entries.Num()); for (int32 Index = 0; Index < Entries.Num(); ++Index) { FMetalRayShader &Shader = *Entries[Index]->Shader; check(Shader.GetShaderFrequency() == ExpectedFrequency); const FMetalShaderIdentifier *ShaderIdentifier = Entries[Index]; if (Shader.HasVisibleFunctionEntryPoint()) { // RayGen, ClosestHit, Miss, Callable AddFunction(Shader.GetEntryPointFunction()); } if (Shader.HasIntersectionFunctionEntryPoint()) { // AnyHit/Intersection AddFunction(Shader.GetAnyHitAndIntersectionFunction()); } Library.Identifiers[Index] = ShaderIdentifier; } };
1083 Объявляет — IRCompiler* CompilerInstance = IRCompilerCreate();
1085 Объявляет — IRRayTracingPipelineConfiguration* PipelineConfig = IRRayTracingPipelineConfigurationCreate();
1086 Вызывает IRRayTracingPipelineConfigurationSetPipelineFlags(PipelineConfig, IRRaytracingPipelineFlagNone)
1087 Вызывает IRRayTracingPipelineConfigurationSetIntrinsicMasks(PipelineConfig, IRIntrinsicMaskClosestHitAll, IRIntrinsicMaskMissShaderAll, IRIntrinsicMaskAnyHitShaderAll, IRIntrinsicMaskCallableShaderAll)
1088 Вызывает IRRayTracingPipelineConfigurationSetMaxRecursiveDepth(PipelineConfig, RAY_TRACING_MAX_ALLOWED_RECURSION_DEPTH)
1089 Вызывает IRRayTracingPipelineConfigurationSetRayGenerationCompilationMode(PipelineConfig, IRRayGenerationCompilationVisibleFunction)
1090 Вызывает IRRayTracingPipelineConfigurationSetIntersectionFunctionCompilationMode(PipelineConfig, IRIntersectionFunctionCompilationVisibleFunction)
1091 Вызывает IRRayTracingPipelineConfigurationSetMaxAttributeSizeInBytes(PipelineConfig, RAY_TRACING_MAX_ALLOWED_ATTRIBUTE_SIZE)
1093 Вызывает IRCompilerSetRayTracingPipelineConfiguration(CompilerInstance, PipelineConfig)
1095 Объявляет — auto CreateIndirectIntersectionFunction = [&](IRHitGroupType HitGroupType) -> MTLFunctionPtr { IRCompilerSetHitgroupType(CompilerInstance, HitGroupType); IRMetalLibBinary *Binary = IRMetalLibBinaryCreate(); const bool bIntersectionWrapperCreated = IRMetalLibSynthesizeIndirectIntersectionFunction(CompilerInstance, Binary); check(bIntersectionWrapperCreated); NS::Error* Error = nullptr; MTLLibraryPtr Library = NS::TransferPtr(MTLDevice->newLibrary(IRMetalLibGetBytecodeData(Binary), &Error)); NS::Array* FunctionNames = Library->functionNames(); check(FunctionNames->count() == 1); MTL::FunctionDescriptor* Descriptor = MTL::FunctionDescriptor::alloc()->init(); Descriptor->setName((NS::String*)FunctionNames->object(0)); MTLFunctionPtr IntersectionWrapperFunction = NS::TransferPtr(Library->newFunction(Descriptor, &Error)); Descriptor->release(); checkf(IntersectionWrapperFunction && !Error, TEXT("%s"), *NSStringToFString(Error->description())); AddFunction(IntersectionWrapperFunction); IRMetalLibBinaryDestroy(Binary); return IntersectionWrapperFunction; };
1123 Записывает в TriangleIntersectionFunction значение CreateIndirectIntersectionFunction(IRHitGroupTypeTriangles)
1124 Записывает в ProceduralIntersectionFunction значение CreateIndirectIntersectionFunction(IRHitGroupTypeProceduralPrimitive)
1128 Объявляет — IRMetalLibBinary* pMetalLibBin = IRMetalLibBinaryCreate();
1129 Объявляет — bool Result = IRMetalLibSynthesizeIndirectRayDispatchFunction(CompilerInstance, pMetalLibBin);
1130 Вызывает check(Result)
1132 Объявляет — NS::Error* Error = nullptr;
1134 Объявляет — MTLLibraryPtr Library = NS::TransferPtr(MTLDevice->newLibrary(IRMetalLibGetBytecodeData(pMetalLibBin), &Error));
1135 Вызывает check(Library)
1137 Объявляет — MTLFunctionPtr RaygenIndirection = NS::TransferPtr(Library->newFunction(NS::String::string(kIRRayDispatchIndirectionKernelName, NS::UTF8StringEncoding)));
1138 Вызывает check(RaygenIndirection)
1140 Вызывает ComputePSODescriptor->setComputeFunction(RaygenIndirection.get())
1142 Вызывает IRMetalLibBinaryDestroy(pMetalLibBin)
1145 Вызывает IRRayTracingPipelineConfigurationDestroy(PipelineConfig)
1146 Вызывает IRCompilerDestroy(CompilerInstance)
1149 Вызывает UpdateRayTracingLibrary(RayGenShaders, RayGenShaderEntries, SF_RayGen)
1150 Вызывает UpdateRayTracingLibrary(HitGroupShaders, HitGroupEntries, SF_RayHitGroup)
1151 Вызывает UpdateRayTracingLibrary(MissShaders, MissShaderEntries, SF_RayMiss)
1152 Вызывает UpdateRayTracingLibrary(CallableShaders, CallableShaderEntries, SF_RayCallable)
1154 Вызывает AllShaders.Reset()
1155 Вызывает AllShaders.SetNumUninitialized(ShaderIdentifierIndex + 1)
1157 Вызывает AllShaderFunctions.Reset()
1158 Вызывает AllShaderFunctions.SetNumZeroed(ShaderIdentifierIndex + 1)
1160 Объявляет — auto MapShaderIdentifiersToShaders = [this](TArray<const FMetalShaderIdentifier*> &Entries) { for (int32 Index = 0; Index < Entries.Num(); ++Index) { FMetalRayShader* Shader = Entries[Index]->Shader; const IRShaderIdentifier ShaderIdentifier = Entries[Index]->ShaderIdentifier; if (ShaderIdentifier.shaderHandle) { AllShaders[ShaderIdentifier.shaderHandle] = Shader; AllShaderFunctions[ShaderIdentifier.shaderHandle] = Shader->GetEntryPointFunction(); } if (ShaderIdentifier.intersectionShaderHandle) { AllShaders[ShaderIdentifier.intersectionShaderHandle] = Shader; AllShaderFunctions[ShaderIdentifier.intersectionShaderHandle] = Shader->GetAnyHitAndIntersectionFunction(); } } };
1179 Вызывает MapShaderIdentifiersToShaders(RayGenShaderEntries)
1180 Вызывает MapShaderIdentifiersToShaders(HitGroupEntries)
1181 Вызывает MapShaderIdentifiersToShaders(MissShaderEntries)
1182 Вызывает MapShaderIdentifiersToShaders(CallableShaderEntries)
1184 Объявляет — MTL::LinkedFunctions *LinkedFunctions = MTL::LinkedFunctions::alloc()->init();
1185 Объявляет — auto SortFunctionsByName = [](TArray<MTL::Function*>& InArray) -> NS::Array* { InArray.Sort([](const MTL::Function& A, const MTL::Function& B) { return NSStringToFString(A.name()) < NSStringToFString(B.name()); }); NS::Array* OutArray = NS::Array::alloc()->init((const NS::Object* const*)InArray.GetData(), InArray.Num())->autorelease(); return OutArray; };
1196 Вызывает LinkedFunctions->setFunctions(SortFunctionsByName(NonBinaryFunctions))
1197 Вызывает LinkedFunctions->setBinaryFunctions(SortFunctionsByName(BinaryFunctions))
1199 Вызывает ComputePSODescriptor->setSupportAddingBinaryFunctions(true)
1201 Вызывает ComputePSODescriptor->setLinkedFunctions(LinkedFunctions)
1202 Вызывает ComputePSODescriptor->setMaxCallStackDepth(RAY_TRACING_MAX_ALLOWED_RECURSION_DEPTH + 1)
1204 Объявляет — NS::Error *Error = nullptr;
1206 Записывает в PipelineStateObject значение FMetalShaderPipelinePtr(new FMetalShaderPipeline(Device))
1207 Записывает в PipelineStateObject->ComputePipelineState значение NS::TransferPtr(MTLDevice->newComputePipelineState(ComputePSODescriptor, 0, nullptr, &Error))
1209 Вызывает UE_CLOGF((PipelineStateObject->ComputePipelineState.get() == nullptr), LogMetal, Error, "Invalid Compute Pipeline State, Descriptor: %ls", *NSStringToFString(ComputePSODescriptor->description()))
1211 Вызывает LinkedFunctions->release()
1213 Если (!PipelineStateObject || Error)
1215   Вызывает UE_LOGF(LogMetal, Error, "Cannot create pipeline state with error: %ls", *NSStringToFString(Error->description()))
1217 Иначе
1219   Вызывает UE_LOGF(LogMetal, Log, "Created a PSO with %llu non-binary and %llu binary functions", (uint64)NonBinaryFunctions.Num(), (uint64)BinaryFunctions.Num())
1221 Вызывает check(PipelineStateObject)
1223 Вызывает ComputePSODescriptor->release()
1224 Вызывает BinaryFunctions.Empty()
1225 Вызывает NonBinaryFunctions.Empty()
1228 Объявляет — MTL::VisibleFunctionTableDescriptor* Desc = MTL::VisibleFunctionTableDescriptor::alloc()->init();
1229 Вызывает Desc->setFunctionCount(AllShaders.Num()+1)
1230 Записывает в VisibleFunctionTable значение PipelineStateObject->ComputePipelineState->newVisibleFunctionTable(Desc)
1232 Вызывает check(AllShaders.Num())
1233 Вызывает check(VisibleFunctionTable)
1236 Цикл — for (uint64 Index = 1; Index < AllShaderFunctions.Num(); ++Index)
1238   Объявляет — MTLFunctionPtr Function = AllShaderFunctions[Index];
1239   Если (Function)
1241     Объявляет — MTL::FunctionHandle* Handle = PipelineStateObject->ComputePipelineState->functionHandle(Function.get());
1242     Вызывает checkf(Handle, TEXT("Failed to find function '%s' in the PSO"), ANSI_TO_TCHAR(Function->name()->utf8String()))
1243     Вызывает VisibleFunctionTable->setFunction(Handle, Index)
1246 Вызывает Desc->release()
1250 Объявляет — MTL::IntersectionFunctionTableDescriptor* Desc = MTL::IntersectionFunctionTableDescriptor::alloc()->init();
1251 Вызывает Desc->setFunctionCount(2)
1252 Записывает в IntersectionFunctionTable значение PipelineStateObject->ComputePipelineState->newIntersectionFunctionTable(Desc)
1255 Объявляет — MTL::FunctionHandle* TriangleIntersectionHandle = PipelineStateObject->ComputePipelineState->functionHandle(TriangleIntersectionFunction.get());
1256 Вызывает check(TriangleIntersectionHandle)
1258 Вызывает IntersectionFunctionTable->setFunction(TriangleIntersectionHandle, 0)
1261 Объявляет — MTL::FunctionHandle* ProceduralIntersectionHandle = PipelineStateObject->ComputePipelineState->functionHandle(ProceduralIntersectionFunction.get());
1262 Вызывает check(ProceduralIntersectionHandle)
1264 Вызывает IntersectionFunctionTable->setFunction(ProceduralIntersectionHandle, 1)
1266 Вызывает Desc->release()
1269 Вызывает check(PipelineStateObject)
1271 Обновляет LinkTime операцией += с FPlatformTime::Cycles64()
1273 Обновляет TotalCreationTime операцией += с FPlatformTime::Cycles64()
1276 Ветка препроцессора — #if !NO_LOGGING
1277   Объявляет — const double TotalCreationTimeMS = 1000.0 * FPlatformTime::ToSeconds64(TotalCreationTime);
1278   Объявляет — const float CreationTimeWarningThresholdMS = 10.0f;
1279   Объявляет — const bool bAllowLogSlowCreation = !Initializer.bBackgroundCompilation;
1280   Если (bAllowLogSlowCreation && TotalCreationTimeMS > CreationTimeWarningThresholdMS)
1282     Объявляет — const double CompileTimeMS = 1000.0 * FPlatformTime::ToSeconds64(CompileTime);
1283     Объявляет — const double LinkTimeMS = 1000.0 * FPlatformTime::ToSeconds64(LinkTime);
1284     Объявляет — const uint32 NumUniqueShaders = UniqueShaderCollections.Num();
1285     Вызывает UE_LOGF(LogMetal, Log, "Creating RTPSO with %d shaders (%d cached, %d new) took %.2f ms. Compile time %.2f ms, link time %.2f ms.", PipelineShaderHashes.Num(), NumCacheHits, NumUniqueShaders - NumCacheHits, (float)TotalCreationTimeMS, (float)CompileTimeMS, (float)LinkTimeMS)
```

<a id="sym-1168910"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800202

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 928 · function

```
const FMetalShaderIdentifier * FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800202(FMetalRayShader* Shader, FMetalRayTracingPipelineCache::ECollectionType CollectionType)
```

Лямбда AST · строки 928–969

```
924 Захват лямбды — [&Device, PipelineCache, &UniqueShaderHashes = this->PipelineShaderHashes, &UniqueShaderCollections, &Initializer, &NumCacheHits, &CompileTime, &CompileCompletionList, &ShaderIdentifierIndex, StaticSamplersTableVA]
929 Объявляет — const uint64 ShaderHash = GetShaderHash64(Shader);
930 Объявляет — bool bCacheHit = false;
932 Обновляет CompileTime операцией -= с FPlatformTime::Cycles64()
934 Объявляет — FMetalRayTracingPipelineCache::FEntry* ShaderCacheEntry = PipelineCache->GetOrCompileShader(Device, Shader, Shader->GetGlobalRootSignature(), Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes, CollectionType, CompileCompletionList, &bCacheHit);
940 Если (FMetalShaderIdentifier** Info = UniqueShaderHashes.Find(ShaderHash))
942   Возвращает *Info
945 Объявляет — FMetalShaderIdentifier* Identifier = UniqueShaderHashes.Add(ShaderHash, new FMetalShaderIdentifier);
947 Если (Shader->HasVisibleFunctionEntryPoint())
949   Записывает в Identifier->ShaderIdentifier.shaderHandle значение ++ShaderIdentifierIndex
951 Если (Shader->HasIntersectionFunctionEntryPoint())
953   Записывает в Identifier->ShaderIdentifier.intersectionShaderHandle значение ++ShaderIdentifierIndex
956 Записывает в Identifier->ShaderIdentifier.localRootSignatureSamplersBuffer значение StaticSamplersTableVA
958 Записывает в Identifier->Shader значение Shader
960 Обновляет CompileTime операцией += с FPlatformTime::Cycles64()
962 Вызывает UniqueShaderCollections.Add(ShaderCacheEntry)
963 Если (bCacheHit)
965   Операция — NumCacheHits++
968 Возвращает Identifier
```

<a id="sym-1168911"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800302

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 975 · function

```
FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800302(TArrayView<FRHIRayTracingShader*>& InitializerShaders, TArray<const FMetalShaderIdentifier*>& Entries, FMetalRayShaderLibrary& Library, TMap<FShaderHash, int32>* ShaderIndexByHash, EShaderFrequency Frequency, FMetalRayTracingPipelineCache::ECollectionType Type)
```

Лямбда AST · строки 975–1003

```
973 Захват лямбды — [&]
976 Вызывает Entries.Reserve(InitializerShaders.Num())
977 Вызывает Library.Reserve(InitializerShaders.Num())
979 Перебор — for (FRHIRayTracingShader* ShaderRHI : InitializerShaders)
981   Объявляет — FMetalRayShader* Shader = ResourceCast(ShaderRHI);
983   Вызывает checkf(Shader, TEXT("A valid ray tracing shader must be provided for all elements in the FRayTracingPipelineStateInitializer shader table."))
984   Вызывает check(Shader->GetShaderFrequency() == Frequency)
986   Если (Frequency != SF_RayGen)
988     Записывает в MaxLocalRootSignatureSize значение FMath::Max(MaxLocalRootSignatureSize, Shader->GetLocalRootSignatureSize())
990   Иначе
992     Если (ShaderIndexByHash)
994       Вызывает ShaderIndexByHash->Add(Shader->GetHash(), Library.Shaders.Num())
998   Объявляет — const FMetalShaderIdentifier* ShaderCacheEntry = AddShaderCollection(Shader, Type);
1000   Вызывает Entries.Add(ShaderCacheEntry)
1001   Вызывает Library.Shaders.Add(Shader)
```

<a id="sym-1168912"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800402

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1039 · function

```
FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800402(MTLFunctionPtr Function)
```

Лямбда AST · строки 1039–1054

```
1038 Захват лямбды — [&NonBinaryFunctions, &BinaryFunctions]
1040 Если (Function->options() & MTLFunctionOptionCompileToBinary)
1042   Если (!BinaryFunctions.Contains(Function.get()))
1044     Вызывает BinaryFunctions.Add(Function.get())
1047 Иначе
1049   Если (!NonBinaryFunctions.Contains(Function.get()))
1051     Вызывает NonBinaryFunctions.Add(Function.get())
```

<a id="sym-1168913"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800502

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1057 · function

```
FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800502(FMetalRayShaderLibrary &Library, TArray<const FMetalShaderIdentifier*> &Entries, EShaderFrequency ExpectedFrequency)
```

Лямбда AST · строки 1057–1079

```
1056 Захват лямбды — [&AddFunction, PipelineCache]
1058 Вызывает Library.Identifiers.SetNumUninitialized(Entries.Num())
1059 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
1061   Объявляет — FMetalRayShader &Shader = *Entries[Index]->Shader;
1062   Вызывает check(Shader.GetShaderFrequency() == ExpectedFrequency)
1064   Объявляет — const FMetalShaderIdentifier *ShaderIdentifier = Entries[Index];
1066   Если (Shader.HasVisibleFunctionEntryPoint())
1069     Вызывает AddFunction(Shader.GetEntryPointFunction())
1071   Если (Shader.HasIntersectionFunctionEntryPoint())
1074     Вызывает AddFunction(Shader.GetAnyHitAndIntersectionFunction())
1077   Записывает в Library.Identifiers[Index] значение ShaderIdentifier
```

<a id="sym-1168914"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800602

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1096 · function

```
MTLFunctionPtr FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800602(IRHitGroupType HitGroupType)
```

Лямбда AST · строки 1096–1120

```
1095 Захват лямбды — [&]
1097 Вызывает IRCompilerSetHitgroupType(CompilerInstance, HitGroupType)
1098 Объявляет — IRMetalLibBinary *Binary = IRMetalLibBinaryCreate();
1099 Объявляет — const bool bIntersectionWrapperCreated = IRMetalLibSynthesizeIndirectIntersectionFunction(CompilerInstance, Binary);
1100 Вызывает check(bIntersectionWrapperCreated)
1102 Объявляет — NS::Error* Error = nullptr;
1103 Объявляет — MTLLibraryPtr Library = NS::TransferPtr(MTLDevice->newLibrary(IRMetalLibGetBytecodeData(Binary), &Error));
1105 Объявляет — NS::Array* FunctionNames = Library->functionNames();
1106 Вызывает check(FunctionNames->count() == 1)
1108 Объявляет — MTL::FunctionDescriptor* Descriptor = MTL::FunctionDescriptor::alloc()->init();
1109 Вызывает Descriptor->setName((NS::String*)FunctionNames->object(0))
1111 Объявляет — MTLFunctionPtr IntersectionWrapperFunction = NS::TransferPtr(Library->newFunction(Descriptor, &Error));
1112 Вызывает Descriptor->release()
1114 Вызывает checkf(IntersectionWrapperFunction && !Error, TEXT("%s"), *NSStringToFString(Error->description()))
1115 Вызывает AddFunction(IntersectionWrapperFunction)
1117 Вызывает IRMetalLibBinaryDestroy(Binary)
1119 Возвращает IntersectionWrapperFunction
```

<a id="sym-1168915"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800702

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1161 · function

```
FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800702(TArray<const FMetalShaderIdentifier*> &Entries)
```

Лямбда AST · строки 1161–1177

```
1160 Захват лямбды — [this]
1162 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
1164   Объявляет — FMetalRayShader* Shader = Entries[Index]->Shader;
1165   Объявляет — const IRShaderIdentifier ShaderIdentifier = Entries[Index]->ShaderIdentifier;
1166   Если (ShaderIdentifier.shaderHandle)
1168     Записывает в AllShaders[ShaderIdentifier.shaderHandle] значение Shader
1169     Записывает в AllShaderFunctions[ShaderIdentifier.shaderHandle] значение Shader->GetEntryPointFunction()
1171   Если (ShaderIdentifier.intersectionShaderHandle)
1173     Записывает в AllShaders[ShaderIdentifier.intersectionShaderHandle] значение Shader
1174     Записывает в AllShaderFunctions[ShaderIdentifier.intersectionShaderHandle] значение Shader->GetAnyHitAndIntersectionFunction()
```

<a id="sym-1168916"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800802

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1186 · function

```
NS::Array * FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800802(TArray<MTL::Function*>& InArray)
```

Лямбда AST · строки 1186–1194

```
1185 Захват лямбды — []
1187 Вызывает InArray.Sort([](const MTL::Function& A, const MTL::Function& B) { return NSStringToFString(A.name()) < NSStringToFString(B.name()); })
1192 Объявляет — NS::Array* OutArray = NS::Array::alloc()->init((const NS::Object* const*)InArray.GetData(), InArray.Num())->autorelease();
1193 Возвращает OutArray
```

<a id="sym-1168917"></a>

## FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800802::__anon19fd3b800902

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1188 · function

```
FMetalRayTracingPipelineState::FMetalRayTracingPipelineState::__anon19fd3b800802::__anon19fd3b800902(const MTL::Function& A, const MTL::Function& B)
```

Лямбда AST · строки 1188–1190

```
1187 Захват лямбды — []
1189 Возвращает NSStringToFString(A.name()) < NSStringToFString(B.name())
```

<a id="sym-1168918"></a>

## FMetalRayTracingPipelineState::~FMetalRayTracingPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1292 · function

```
FMetalRayTracingPipelineState::~FMetalRayTracingPipelineState()
```

AST · строки 1292–1301

```
1294 Перебор — for (auto & Pair : PipelineShaderHashes)
1296   Операция — delete Pair.Value
1299 Вызывает VisibleFunctionTable->release()
1300 Вызывает IntersectionFunctionTable->release()
```

<a id="sym-1168919"></a>

## FMetalRayTracingShaderBindingTable::CopyToGPU

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1337 · function

```
void FMetalRayTracingShaderBindingTable::CopyToGPU(FMetalRHICommandContext & Context)
```

AST · строки 1337–1416

```
1339 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShaderTableCopyToGPU)
1341 Ветка препроцессора — #if DO_CHECK
1342   Вызывает checkf(bWasDefaultMissShaderSet, TEXT("At least the first miss shader must have been set before copying to GPU."))
1345 Объявляет — FMetalStateCache& StateCache = Context.GetStateCache();
1347 Вызывает checkf(Data.Num(), TEXT("Shader table is expected to be initialized before copying to GPU."))
1350 Объявляет — FScopeLock Lock(&ResourceCS);
1352 Вызывает BoundUniformBuffers.Empty()
1354 Цикл — for (uint32 WorkerIdx = 0; WorkerIdx < MaxBindingWorkers; ++WorkerIdx)
1356   Перебор — for (FResourceBinder& Binder : ResourceBindings[WorkerIdx])
1358     Объявляет — const bool bHasLooseParameters = (Binder.LooseParametersVA != 0);
1361     Объявляет — uint64 Entries[FResourceBinder::MaxUniformBuffers + 1];
1362     Объявляет — uint32 EntryCount = Binder.NumUniformBuffers;
1363     Объявляет — uint32 CurEntryIdx = 0;
1364     Если (bHasLooseParameters)
1366       Операция — EntryCount++
1367       Операция — CurEntryIdx++
1370     Вызывает FMemory::Memset(&Entries[0], 0, sizeof(Entries[0]) * EntryCount)
1371     Если (bHasLooseParameters)
1373       Записывает в Entries[0] значение Binder.LooseParametersVA
1376     Цикл — for (uint32 i = 0; i < Binder.NumUniformBuffers; ++i)
1378       Объявляет — FMetalBufferPtr BackingBuffer = Binder.BackingBuffers[i];
1379       Если (BackingBuffer)
1381         Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(BackingBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
1383         Записывает в Entries[CurEntryIdx] значение BackingBuffer->GetGPUAddress()
1384         Вызывает BoundUniformBuffers.Add({Binder.UniformBuffers[i], BackingBuffer, MoveTemp(Binder.CapturedResourceTables[i])})
1386         Операция — CurEntryIdx++
1389     Вызывает WriteData(Binder.BindingOffset, &Entries[0], sizeof(Entries[0]) * EntryCount)
1394 Вызывает ResetResourceBindings()
1397 Если (bBufferDirty)
1399   Если (Buffer)
1401     Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
1404   Записывает в Buffer значение Device.GetResourceHeap().CreateBuffer(Data.GetResourceDataSize(), 16, BUF_Static, MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared)
1409   Объявляет — uint32* DataBuffer = (uint32*)Data.GetResourceData();
1410   Вызывает FMemory::Memcpy(Buffer->Contents(), (void*)DataBuffer, Data.GetResourceDataSize())
1412   Записывает в bBufferDirty значение false
1415 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(Buffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
```

<a id="sym-1168920"></a>

## FMetalRayTracingShaderBindingTable::SetUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1418 · function

```
void FMetalRayTracingShaderBindingTable::SetUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 TableOffset,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

AST с фрагментами · строки 1418–1478

```
1427 Объявляет — const uint32 ShaderTableOffset = TableOffset + RecordIndex * LocalRecordStride;
1429 Объявляет — const IRShaderIdentifier &ShaderIdentifier = ShaderIdentifierAtOffset(ShaderTableOffset);
1430 Вызывает check(ShaderIdentifier.shaderHandle || ShaderIdentifier.intersectionShaderHandle)
1432 Объявляет — const FMetalRayShader *Shader = Pipeline->AllShaders[ShaderIdentifier.shaderHandle ?: ShaderIdentifier.intersectionShaderHandle];
1433 Объявляет — const TArray<IRRootParameter1> &LocalRootParams = Shader->GetLocalRootParams();
1435 Объявляет — const uint32 NumCBs = (LocalRootParams.Num() >= 1) ? (LocalRootParams.Num() - 1) : LocalRootParams.Num();
1438 Если (NumCBs == 0)
1440   Завершает вызов без значения
1443 Объявляет — FResourceBinder ResourceBinder;
1444 Вызывает check(sizeof(IRShaderIdentifier) + sizeof(FMetalHitGroupSystemParameters) + sizeof(uint64) * NumUniformBuffers <= LocalRecordStride)
1446 Вызывает checkf(NumUniformBuffers >= (NumCBs), TEXT("Shader expects %d constant buffers, but provided only %d"), NumCBs, NumUniformBuffers)
1448 Если (LooseParameterData != nullptr)
1450   Вызывает checkf(UniformBuffers[0] == nullptr, TEXT("Uniform buffer in slot 0 is reserved for loose parameters (global constant buffer) and must not be set by user code."))
1452   Объявляет — FMetalBufferPtr LooseParams = Device.GetUniformAllocator()->Allocate(LooseParameterDataSize);
1453   Записывает в ResourceBinder.LooseParametersVA значение LooseParams->GetGPUAddress()
1454   Вызывает FMemory::Memcpy(LooseParams->Contents(), LooseParameterData, LooseParameterDataSize)
1457 Цикл — for (uint32 i = 0; i < NumUniformBuffers; ++i)
1459   Записывает в ResourceBinder.UniformBuffers[i] значение UniformBuffers[i]
1460   Вызывает checkf(UniformBuffers[i] == nullptr || (uint64_t)UniformBuffers[i] >= 1000, TEXT("UniformBuffer %u of %u is %p"), i, NumUniformBuffers, UniformBuffers[i])
1462   Если (UniformBuffers[i])
1464     Объявляет — FMetalUniformBuffer* UB = ResourceCast(UniformBuffers[i]);
1466     Записывает в ResourceBinder.BackingBuffers[i] значение UB->BackingBuffer
1467     Записывает в ResourceBinder.CapturedResourceTables[i] значение UniformBuffers[i]->GetResourceTable()
1470 Записывает в ResourceBinder.NumUniformBuffers значение NumUniformBuffers
1472 Записывает в ResourceBinder.BindingOffset значение ShaderTableOffset + sizeof(IRShaderIdentifier) + sizeof(FMetalHitGroupSystemParameters)
1474 Вызывает checkf(WorkerIndex < MaxBindingWorkers, TEXT("WorkerIndex %u exceeds MaxBindingWorkers %u"), WorkerIndex, MaxBindingWorkers)
1475 Вызывает ResourceBindings[WorkerIndex].Add(MoveTemp(ResourceBinder))
1477 Вызывает check(ShaderTableOffset + sizeof(IRShaderIdentifier) + sizeof(FMetalHitGroupSystemParameters) + NumUniformBuffers * sizeof(uint64 /*IRDescriptorTableEntry*/) <= ShaderTableOffset + LocalRecordStride)
```

<a id="sym-1168921"></a>

## FMetalRayTracingShaderBindingTable::SetHitGroupUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1480 · function

```
void FMetalRayTracingShaderBindingTable::SetHitGroupUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

Передаёт управление SetUniformBindings с аргументами Pipeline, WorkerIndex, HitGroupShaderTableOffset, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 1480–1484

```
1483 Вызывает SetUniformBindings(Pipeline, WorkerIndex, HitGroupShaderTableOffset, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize)
```

<a id="sym-1168922"></a>

## FMetalRayTracingShaderBindingTable::SetMissUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1486 · function

```
void FMetalRayTracingShaderBindingTable::SetMissUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

Передаёт управление SetUniformBindings с аргументами Pipeline, WorkerIndex, MissShaderTableOffset, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 1486–1490

```
1489 Вызывает SetUniformBindings(Pipeline, WorkerIndex, MissShaderTableOffset, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize)
```

<a id="sym-1168923"></a>

## FMetalRayTracingShaderBindingTable::SetCallableUniformBindings

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1492 · function

```
void FMetalRayTracingShaderBindingTable::SetCallableUniformBindings(FMetalRayTracingPipelineState * Pipeline,uint32 WorkerIndex,uint32 RecordIndex,const uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,const void * LooseParameterData,uint32 LooseParameterDataSize)
```

Передаёт управление SetUniformBindings с аргументами Pipeline, WorkerIndex, CallableShaderTableOffset, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1496

```
1495 Вызывает SetUniformBindings(Pipeline, WorkerIndex, CallableShaderTableOffset, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize)
```

<a id="sym-1168924"></a>

## FMetalAccelerationStructure::~FMetalAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1498 · function

```
FMetalAccelerationStructure::~FMetalAccelerationStructure()
```

AST · строки 1498–1505

```
1500 Если (IndirectArgumentBuffer)
1502   Вызывает FMetalDynamicRHI::Get().DeferredDelete(IndirectArgumentBuffer)
1504 Вызывает AccelerationStructure.reset()
```

<a id="sym-1168925"></a>

## FMetalAccelerationStructure::SetIndirectArgumentBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1507 · function

```
void FMetalAccelerationStructure::SetIndirectArgumentBuffer(FMetalBufferPtr IndirectArgs)
```

AST · строки 1507–1514

```
1509 Если (IndirectArgumentBuffer)
1511   Вызывает FMetalDynamicRHI::Get().DeferredDelete(IndirectArgumentBuffer)
1513 Записывает в IndirectArgumentBuffer значение IndirectArgs
```

<a id="sym-1168926"></a>

## GetRayTracingAccelerationStructureBuildFlags

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1516 · function

```
ERayTracingAccelerationStructureFlags GetRayTracingAccelerationStructureBuildFlags(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 1516–1551

```
1518 Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = ERayTracingAccelerationStructureFlags::None;
1520 Если (Initializer.bFastBuild)
1522   Записывает в BuildFlags значение ERayTracingAccelerationStructureFlags::FastBuild
1524 Иначе
1526   Записывает в BuildFlags значение ERayTracingAccelerationStructureFlags::FastTrace
1529 Если (Initializer.bAllowUpdate)
1531   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate)
1534 Если (!Initializer.bFastBuild && !Initializer.bAllowUpdate && Initializer.bAllowCompaction && GMetalRayTracingAllowCompaction)
1536   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction)
1539 Если (GRayTracingDebugForceBuildMode == 1)
1541   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastBuild)
1542   Вызывает EnumRemoveFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastTrace)
1544 Иначе
1544   Если (GRayTracingDebugForceBuildMode == 2)
1546     Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastTrace)
1547     Вызывает EnumRemoveFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastBuild)
1550 Возвращает BuildFlags
```

<a id="sym-1168927"></a>

## ShouldCompactAfterBuild

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1553 · function

```
bool ShouldCompactAfterBuild(ERayTracingAccelerationStructureFlags BuildFlags)
```

AST · строки 1553–1557

```
1555 Возвращает EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction | ERayTracingAccelerationStructureFlags::FastTrace) && !EnumHasAnyFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate)
```

<a id="sym-1168928"></a>

## FMetalRayTracingCompactionRequestHandler::FMetalRayTracingCompactionRequestHandler

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1565 · prototype

```
FMetalRayTracingCompactionRequestHandler FMetalRayTracingCompactionRequestHandler::FMetalRayTracingCompactionRequestHandler(FMetalDevice & DeviceContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1168929"></a>

## FMetalRayTracingCompactionRequestHandler::~FMetalRayTracingCompactionRequestHandler

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1566 · prototype

```
FMetalRayTracingCompactionRequestHandler::~FMetalRayTracingCompactionRequestHandler()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168934)

<a id="sym-1168930"></a>

## FMetalRayTracingCompactionRequestHandler::RequestCompact

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1568 · prototype

```
void FMetalRayTracingCompactionRequestHandler::RequestCompact(FMetalRayTracingGeometry * InRTGeometry)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168935)

<a id="sym-1168931"></a>

## FMetalRayTracingCompactionRequestHandler::ReleaseRequest

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1569 · prototype

```
bool FMetalRayTracingCompactionRequestHandler::ReleaseRequest(FMetalRayTracingGeometry * InRTGeometry)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168936)

<a id="sym-1168932"></a>

## FMetalRayTracingCompactionRequestHandler::Update

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1571 · prototype

```
void FMetalRayTracingCompactionRequestHandler::Update(FMetalRHICommandContext & Context)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168939)

<a id="sym-1168933"></a>

## FMetalRayTracingCompactionRequestHandler::FMetalRayTracingCompactionRequestHandler

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1590 · function

```
FMetalRayTracingCompactionRequestHandler::FMetalRayTracingCompactionRequestHandler(FMetalDevice & Device)
```

AST · строки 1590–1597

```
1591 Инициализирует — : SizeBufferMaxCapacity(GMetalRayTracingMaxBatchedCompaction)
1593 Объявляет — MTL::Buffer* BufferPtr = Device.GetDevice()->newBuffer(GMetalRayTracingMaxBatchedCompaction * sizeof(uint32), MTL::ResourceStorageModeShared);
1594 Записывает в CompactedStructureSizeBuffer значение FMetalBufferPtr(new FMetalBuffer(BufferPtr, FMetalBuffer::FreePolicy::Owner))
1596 Вызывает check(CompactedStructureSizeBuffer)
```

<a id="sym-1168934"></a>

## FMetalRayTracingCompactionRequestHandler::~FMetalRayTracingCompactionRequestHandler

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1599 · function

```
FMetalRayTracingCompactionRequestHandler::~FMetalRayTracingCompactionRequestHandler()
```

AST · строки 1599–1610

```
1601 Вызывает check(PendingRequests.IsEmpty())
1603 Вызывает FMetalDynamicRHI::Get().DeferredDelete(CompactedStructureSizeBuffer)
1605 Если (CompactionQuerySyncPoint)
1607   Вызывает CompactionQuerySyncPoint->Release()
1608   Записывает в CompactionQuerySyncPoint значение nullptr
```

<a id="sym-1168935"></a>

## FMetalRayTracingCompactionRequestHandler::RequestCompact

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1612 · function

```
void FMetalRayTracingCompactionRequestHandler::RequestCompact(FMetalRayTracingGeometry * InRTGeometry)
```

AST · строки 1612–1623

```
1614 Объявляет — FScopeLock Lock(&CS);
1616 Вызывает check(InRTGeometry->GetAccelerationStructure())
1617 Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(InRTGeometry->Initializer);
1618 Вызывает check(EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction) && EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::FastTrace) && !EnumHasAnyFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
1622 Вызывает PendingRequests.Add(InRTGeometry)
```

<a id="sym-1168936"></a>

## FMetalRayTracingCompactionRequestHandler::ReleaseRequest

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1625 · function

```
bool FMetalRayTracingCompactionRequestHandler::ReleaseRequest(FMetalRayTracingGeometry * InRTGeometry)
```

AST · строки 1625–1646

```
1627 Объявляет — FScopeLock Lock(&CS);
1630 Если (PendingRequests.Remove(InRTGeometry) <= 0)
1633   Цикл — for (int32 BLASIndex = 0; BLASIndex < ActiveRequests.Num(); ++BLASIndex)
1635     Если (ActiveRequests[BLASIndex] == InRTGeometry)
1637       Записывает в ActiveRequests[BLASIndex] значение nullptr
1638       Возвращает true
1642   Возвращает false
1645 Возвращает true
```

<a id="sym-1168937"></a>

## FMetalRHICommandContext::WriteCompactedAccelerationStructureSize

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1648 · function

```
void FMetalRHICommandContext::WriteCompactedAccelerationStructureSize(MTLAccelerationStructurePtr AccelerationStructure,FMetalBufferPtr CompactedStructureSizeBuffer,uint32 Offset)
```

AST · строки 1648–1670

```
1650 Если (!CurrentEncoder.GetCommandBuffer())
1652   Вызывает StartCommandBuffer()
1653   Вызывает check(CurrentEncoder.GetCommandBuffer())
1656 Если (!CurrentEncoder.IsAccelerationStructureCommandEncoderActive())
1658   Вызывает StateCache.ClearPreviousComputeState()
1659   Если (CurrentEncoder.IsAnyCommandEncoderActive())
1661     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
1665   Вызывает CurrentEncoder.BeginAccelerationStructureCommandEncoding()
1668 Объявляет — MTL::AccelerationStructureCommandEncoder* CommandEncoder = CurrentEncoder.GetAccelerationStructureCommandEncoder();
1669 Вызывает CommandEncoder->writeCompactedAccelerationStructureSize(AccelerationStructure.get(), CompactedStructureSizeBuffer->GetMTLBuffer(), Offset)
```

<a id="sym-1168938"></a>

## FMetalRHICommandContext::CopyAndCompactAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1672 · function

```
void FMetalRHICommandContext::CopyAndCompactAccelerationStructure(MTLAccelerationStructurePtr AccelerationStructureSrc,MTLAccelerationStructurePtr AccelerationStructureDest)
```

AST · строки 1672–1694

```
1674 Если (!CurrentEncoder.GetCommandBuffer())
1676   Вызывает StartCommandBuffer()
1677   Вызывает check(CurrentEncoder.GetCommandBuffer())
1680 Если (!CurrentEncoder.IsAccelerationStructureCommandEncoderActive())
1682   Вызывает StateCache.ClearPreviousComputeState()
1683   Если (CurrentEncoder.IsAnyCommandEncoderActive())
1685     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
1689   Вызывает CurrentEncoder.BeginAccelerationStructureCommandEncoding()
1692 Объявляет — MTL::AccelerationStructureCommandEncoder* CommandEncoder = CurrentEncoder.GetAccelerationStructureCommandEncoder();
1693 Вызывает CommandEncoder->copyAndCompactAccelerationStructure(AccelerationStructureSrc.get(), AccelerationStructureDest.get())
```

<a id="sym-1168939"></a>

## FMetalRayTracingCompactionRequestHandler::Update

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1696 · function

```
void FMetalRayTracingCompactionRequestHandler::Update(FMetalRHICommandContext & Context)
```

AST · строки 1696–1777

```
1698 Объявляет — FScopeLock Lock(&CS);
1701 Если (PendingRequests.IsEmpty() && ActiveRequests.IsEmpty())
1703   Завершает вызов без значения
1707 Если (CompactionQuerySyncPoint && CompactionQuerySyncPoint->IsComplete())
1710   Объявляет — uint32* CompactedSizes = (uint32*)CompactedStructureSizeBuffer->Contents();
1712   Перебор — for (FMetalRayTracingGeometry* ActiveRequestsTail : ActiveRequests)
1714     Если (!ActiveRequestsTail)
1716       Переходит к следующей итерации — continue;
1719     Объявляет — uint32 CompactedSize = CompactedSizes[ActiveRequestsTail->CompactionSizeIndex];
1720     Вызывает check(CompactedSize != 0)
1722     Объявляет — FMetalAccelerationStructure* SrcBuffer = ActiveRequestsTail->GetAccelerationStructure();
1723     Объявляет — MTLAccelerationStructurePtr SrcBLAS = SrcBuffer->GetAccelerationStructure();
1726     Объявляет — FMetalAccelerationStructure* DestAccelerationStructure = Context.GetDevice().GetResourceHeap().CreateAccelerationStructure(CompactedSize);
1728     Если (GetEmitDrawEvents())
1730       Объявляет — FString DebugNameString = ActiveRequestsTail->Initializer.DebugName.ToString();
1731       Вызывает DestAccelerationStructure->GetAccelerationStructure()->setLabel(FStringToNSString(DebugNameString))
1733     Вызывает check(DestAccelerationStructure)
1735     Объявляет — MTLAccelerationStructurePtr DestBLAS = DestAccelerationStructure->GetAccelerationStructure();
1736     Вызывает Context.CopyAndCompactAccelerationStructure(SrcBLAS, DestBLAS)
1739     Вызывает ActiveRequestsTail->SetAccelerationStructure(DestAccelerationStructure)
1742   Вызывает ActiveRequests.Empty(ActiveRequests.Num())
1744   Вызывает CompactionQuerySyncPoint->Release()
1745   Записывает в CompactionQuerySyncPoint значение nullptr
1749 Если (ActiveRequests.IsEmpty())
1751   Объявляет — uint32* CompactedSizes = (uint32*)CompactedStructureSizeBuffer->Contents();
1752   Объявляет — uint32 CompactionIndex = 0;
1754   Цикл с условием — while (!PendingRequests.IsEmpty())
1756     Объявляет — FMetalRayTracingGeometry* Geometry = PendingRequests[0];
1758     Записывает в Geometry->CompactionSizeIndex значение CompactionIndex++
1759     Записывает в CompactedSizes[Geometry->CompactionSizeIndex] значение 0
1761     Объявляет — FMetalAccelerationStructure* AccelerationStructure = Geometry->GetAccelerationStructure();
1762     Вызывает Context.WriteCompactedAccelerationStructureSize(AccelerationStructure->GetAccelerationStructure(), CompactedStructureSizeBuffer, Geometry->CompactionSizeIndex * sizeof(uint32))
1764     Вызывает ActiveRequests.Add(Geometry)
1765     Вызывает PendingRequests.Remove(Geometry)
1768     Если (ActiveRequests.Num() >= GMetalRayTracingMaxBatchedCompaction)
1770       Выходит из ближайшего цикла или switch — break;
1774   Записывает в CompactionQuerySyncPoint значение Context.GetContextSyncPoint()
1775   Вызывает CompactionQuerySyncPoint->AddRef()
```

<a id="sym-1168940"></a>

## FillPrimitiveAccelerationStructureDesc

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1782 · function

```
void FillPrimitiveAccelerationStructureDesc(FMetalDevice & Device,MTL::PrimitiveAccelerationStructureDescriptor * AccelerationStructureDescriptor,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 1782–1889

```
1784 Операция — MTL_SCOPED_AUTORELEASE_POOL
1786 Объявляет — TArray<MTL::AccelerationStructureGeometryDescriptor*> GeometryDescriptors;
1789 Объявляет — FMetalRHIBuffer* IndexBuffer = ResourceCast(Initializer.IndexBuffer.GetReference());
1791 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
1794   Объявляет — FMetalRHIBuffer* VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference());
1795   Вызывает check(VertexBuffer)
1797   Объявляет — const FMetalBufferPtr VertexBufferRes = VertexBuffer->GetCurrentBufferOrNull();
1799   Если (Initializer.GeometryType == RTGT_Triangles)
1801     Объявляет — MTL::AccelerationStructureTriangleGeometryDescriptor* GeometryDescriptor = MTL::AccelerationStructureTriangleGeometryDescriptor::alloc()->init();
1803     Выбор ветви — switch (Segment.VertexBufferElementType)
1805       Ветка VET_Float4
1806         Вызывает GeometryDescriptor->setVertexFormat(MTL::AttributeFormatFloat4)
1807         Выходит из ближайшего цикла или switch — break;
1808       Ветка VET_Float3
1809         Вызывает GeometryDescriptor->setVertexFormat(MTL::AttributeFormatFloat3)
1810         Выходит из ближайшего цикла или switch — break;
1811       Ветка VET_Float2
1812         Вызывает GeometryDescriptor->setVertexFormat(MTL::AttributeFormatFloat2)
1813         Выходит из ближайшего цикла или switch — break;
1814       Ветка VET_Half2
1815         Вызывает GeometryDescriptor->setVertexFormat(MTL::AttributeFormatHalf2)
1816         Выходит из ближайшего цикла или switch — break;
1817       Ветка default
1818         Вызывает checkNoEntry()
1819         Выходит из ближайшего цикла или switch — break;
1822     Вызывает GeometryDescriptor->setOpaque(Segment.bForceOpaque)
1823     Вызывает GeometryDescriptor->setTriangleCount((Segment.bEnabled) ? Segment.NumPrimitives : 0)
1824     Вызывает GeometryDescriptor->setAllowDuplicateIntersectionFunctionInvocation(Segment.bAllowDuplicateAnyHitShaderInvocation)
1827     Если (IndexBuffer != nullptr)
1829       Объявляет — FMetalBufferPtr IndexBufferRes = IndexBuffer->GetCurrentBufferOrNull();
1832       Если (!IndexBufferRes)
1834         Записывает в IndexBufferRes значение Device.DummyIndexBuffer
1837       Вызывает GeometryDescriptor->setIndexType(IndexBuffer->GetIndexType())
1838       Вызывает GeometryDescriptor->setIndexBuffer(IndexBufferRes ? IndexBufferRes->GetMTLBuffer() : nullptr)
1840       Объявляет — const uint32 IndexStride = IndexBuffer ? IndexBuffer->GetStride() : 0;
1841       Объявляет — uint32 IndexBufferOffset = Initializer.IndexBufferOffset + IndexStride * Segment.FirstPrimitive * FMetalRayTracingGeometry::IndicesPerPrimitive;
1842       Вызывает GeometryDescriptor->setIndexBufferOffset(IndexBufferRes ? IndexBufferRes->GetOffset() + IndexBufferOffset : 0)
1845     Вызывает GeometryDescriptor->setVertexBuffer(VertexBufferRes ? VertexBufferRes->GetMTLBuffer() : nullptr)
1846     Вызывает GeometryDescriptor->setVertexBufferOffset(VertexBufferRes ? VertexBufferRes->GetOffset() + Segment.VertexBufferOffset : 0)
1847     Вызывает GeometryDescriptor->setVertexStride(Segment.VertexBufferStride)
1849     Вызывает GeometryDescriptor->setIntersectionFunctionTableOffset(0)
1851     Вызывает GeometryDescriptors.Add(GeometryDescriptor)
1853   Иначе
1853     Если (Initializer.GeometryType == RTGT_Procedural)
1855       Объявляет — MTL::AccelerationStructureBoundingBoxGeometryDescriptor* GeometryDescriptor = MTL::AccelerationStructureBoundingBoxGeometryDescriptor::alloc()->init();
1857       Вызывает GeometryDescriptor->setOpaque(Segment.bForceOpaque)
1858       Вызывает GeometryDescriptor->setAllowDuplicateIntersectionFunctionInvocation(Segment.bAllowDuplicateAnyHitShaderInvocation)
1860       Вызывает GeometryDescriptor->setBoundingBoxStride(Segment.VertexBufferStride)
1861       Вызывает GeometryDescriptor->setBoundingBoxBuffer(VertexBufferRes ? VertexBufferRes->GetMTLBuffer() : nullptr)
1862       Вызывает GeometryDescriptor->setBoundingBoxBufferOffset(VertexBufferRes ? VertexBufferRes->GetOffset() + Segment.VertexBufferOffset : 0)
1863       Вызывает GeometryDescriptor->setBoundingBoxCount(Segment.NumPrimitives)
1865       Вызывает GeometryDescriptor->setIntersectionFunctionTableOffset(1)
1867       Вызывает GeometryDescriptors.Add(GeometryDescriptor)
1869     Иначе
1871       Вызывает check(0)
1876 Объявляет — uint32 Usage = MTLAccelerationStructureUsageNone;
1878 Если (Initializer.bAllowUpdate)
1880   Записывает в Usage значение MTL::AccelerationStructureUsageRefit
1882 Иначе
1882   Если (Initializer.bFastBuild)
1884     Записывает в Usage значение MTL::AccelerationStructureUsagePreferFastBuild
1887 Вызывает AccelerationStructureDescriptor->setUsage(Usage)
1888 Вызывает AccelerationStructureDescriptor->setGeometryDescriptors(NS::Array::alloc()->init((const NS::Object* const*)GeometryDescriptors.GetData(), GeometryDescriptors.Num()))
```

<a id="sym-1168941"></a>

## ReleasePrimitiveAccelerationStructureGeometryDescriptors

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1891 · function

```
void ReleasePrimitiveAccelerationStructureGeometryDescriptors(MTL::PrimitiveAccelerationStructureDescriptor * Desc)
```

AST · строки 1891–1903

```
1895 Объявляет — NS::Array* GeometryDescriptors = Desc->geometryDescriptors();
1897 Цикл — for(uint32 Idx = 0; Idx < GeometryDescriptors->count(); Idx++)
1899   Вызывает GeometryDescriptors->object(Idx)->release()
1902 Вызывает GeometryDescriptors->release()
```

<a id="sym-1168942"></a>

## CalcRayTracingGeometrySize

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1905 · function

```
FRayTracingAccelerationStructureSize CalcRayTracingGeometrySize(FMetalDevice & Device,MTL::AccelerationStructureDescriptor * AccelerationStructureDescriptor)
```

AST · строки 1905–1915

```
1907 Объявляет — MTL::AccelerationStructureSizes DescriptorSize = Device.GetDevice()->accelerationStructureSizes(AccelerationStructureDescriptor);
1909 Объявляет — FRayTracingAccelerationStructureSize SizeInfo = {};
1910 Записывает в SizeInfo.ResultSize значение Align(DescriptorSize.accelerationStructureSize, GRHIRayTracingAccelerationStructureAlignment)
1911 Записывает в SizeInfo.BuildScratchSize значение Align(DescriptorSize.buildScratchBufferSize, GRHIRayTracingScratchBufferAlignment)
1912 Записывает в SizeInfo.UpdateScratchSize значение Align(FMath::Max(1u, (uint32)DescriptorSize.refitScratchBufferSize), GRHIRayTracingScratchBufferAlignment)
1914 Возвращает SizeInfo
```

<a id="sym-1168943"></a>

## FMetalDynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1917 · function

```
FRayTracingAccelerationStructureSize FMetalDynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 1917–1928

```
1919 Операция — MTL_SCOPED_AUTORELEASE_POOL
1921 Объявляет — MTL::PrimitiveAccelerationStructureDescriptor* AccelerationStructureDescriptor = MTL::PrimitiveAccelerationStructureDescriptor::descriptor();
1922 Вызывает FillPrimitiveAccelerationStructureDesc(*Device, AccelerationStructureDescriptor, Initializer)
1924 Объявляет — FRayTracingAccelerationStructureSize Ret = CalcRayTracingGeometrySize(*Device, AccelerationStructureDescriptor);
1926 Вызывает ReleasePrimitiveAccelerationStructureGeometryDescriptors(AccelerationStructureDescriptor)
1927 Возвращает Ret
```

<a id="sym-1168944"></a>

## FMetalDynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1930 · function

```
FRayTracingAccelerationStructureSize FMetalDynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

AST · строки 1930–1938

```
1932 Операция — MTL_SCOPED_AUTORELEASE_POOL
1934 Объявляет — MTL::InstanceAccelerationStructureDescriptor* InstanceDescriptor = MTL::InstanceAccelerationStructureDescriptor::descriptor();
1935 Вызывает InstanceDescriptor->setInstanceCount(Initializer.MaxNumInstances)
1937 Возвращает CalcRayTracingGeometrySize(*Device, InstanceDescriptor)
```

<a id="sym-1168945"></a>

## FMetalRayTracingGeometry::FMetalRayTracingGeometry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1940 · function

```
FMetalRayTracingGeometry::FMetalRayTracingGeometry(FMetalDevice & InDevice,FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & InInitializer)
```

AST · строки 1940–1979

```
1941 Инициализирует — : FRHIRayTracingGeometry(InInitializer), bHasPendingCompactionRequests(false), Device(InDevice)
1945 Объявляет — uint32 IndexBufferStride = 0;
1947 Если (Initializer.IndexBuffer)
1950   Записывает в IndexBufferStride значение Initializer.IndexBuffer->GetSize() > 0 ? Initializer.IndexBuffer->GetStride() : 4
1954 Вызывает checkf(!Initializer.IndexBuffer || (IndexBufferStride == 2 || IndexBufferStride == 4), TEXT("Index buffer must be 16 or 32 bit if in use."))
1956 Вызывает RebuildDescriptors()
1959 Записывает в SizeInfo значение CalcRayTracingGeometrySize(Device, AccelerationStructureDescriptor)
1961 Записывает в AccelerationStructureIndex значение 0
1966 Если (Initializer.Type == ERayTracingGeometryInitializerType::StreamingDestination)
1968   Завершает вызов без значения
1971 Объявляет — FString DebugNameString = Initializer.DebugName.ToString();
1973 Записывает в AccelerationStructure значение Device.GetResourceHeap().CreateAccelerationStructure(SizeInfo.ResultSize)
1974 Если (GetEmitDrawEvents())
1976   Вызывает AccelerationStructure->GetAccelerationStructure()->setLabel(FStringToNSString(DebugNameString))
1978 Вызывает check(AccelerationStructure)
```

<a id="sym-1168946"></a>

## FMetalRayTracingGeometry::~FMetalRayTracingGeometry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1981 · function

```
FMetalRayTracingGeometry::~FMetalRayTracingGeometry()
```

AST · строки 1981–1985

```
1983 Вызывает ReleaseUnderlyingResource()
1984 Вызывает ReleaseBindlessHandles()
```

<a id="sym-1168947"></a>

## FMetalRayTracingGeometry::ReleaseUnderlyingResource

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 1987 · function

```
void FMetalRayTracingGeometry::ReleaseUnderlyingResource()
```

AST · строки 1987–1998

```
1989 Вызывает RemoveCompactionRequest()
1991 Если (AccelerationStructure)
1993   Вызывает FMetalDynamicRHI::Get().DeferredDelete(AccelerationStructure)
1995 Записывает в AccelerationStructure значение nullptr
1997 Вызывает ReleaseDescriptors()
```

<a id="sym-1168948"></a>

## FMetalRayTracingGeometry::ReleaseDescriptors

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2000 · function

```
void FMetalRayTracingGeometry::ReleaseDescriptors()
```

AST · строки 2000–2008

```
2002 Если (AccelerationStructureDescriptor)
2004   Вызывает ReleasePrimitiveAccelerationStructureGeometryDescriptors(AccelerationStructureDescriptor)
2005   Вызывает AccelerationStructureDescriptor->release()
2006   Записывает в AccelerationStructureDescriptor значение nullptr
```

<a id="sym-1168949"></a>

## FMetalRayTracingGeometry::Swap

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2010 · function

```
void FMetalRayTracingGeometry::Swap(FMetalRayTracingGeometry & Other)
```

AST · строки 2010–2023

```
2012 Вызывает ::Swap(AccelerationStructureDescriptor, Other.AccelerationStructureDescriptor)
2014 Вызывает ::Swap(AccelerationStructure, Other.AccelerationStructure)
2015 Вызывает ::Swap(AccelerationStructureIndex, Other.AccelerationStructureIndex)
2017 Записывает в Initializer значение Other.Initializer
2019 Вызывает SetupHitGroupSystemParameters()
2020 Вызывает RebuildDescriptors()
2022 Записывает в SizeInfo значение CalcRayTracingGeometrySize(Device, AccelerationStructureDescriptor)
```

<a id="sym-1168950"></a>

## FMetalRayTracingGeometry::RemoveCompactionRequest

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2025 · function

```
void FMetalRayTracingGeometry::RemoveCompactionRequest()
```

AST · строки 2025–2033

```
2027 Если (bHasPendingCompactionRequests)
2029   Вызывает check(GetAccelerationStructure())
2030   Объявляет — bool bRequestFound = Device.GetRayTracingCompactionRequestHandler()->ReleaseRequest(this);
2031   Записывает в bHasPendingCompactionRequests значение false
```

<a id="sym-1168951"></a>

## FMetalRayTracingGeometry::RebuildDescriptors

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2035 · function

```
void FMetalRayTracingGeometry::RebuildDescriptors()
```

AST · строки 2035–2044

```
2037 Если (AccelerationStructureDescriptor)
2039   Вызывает ReleaseDescriptors()
2042 Записывает в AccelerationStructureDescriptor значение MTL::PrimitiveAccelerationStructureDescriptor::alloc()->init()
2043 Вызывает FillPrimitiveAccelerationStructureDesc(Device, AccelerationStructureDescriptor, Initializer)
```

<a id="sym-1168952"></a>

## SetRayTracingHitGroup

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2046 · function

```
void SetRayTracingHitGroup(FMetalRayTracingShaderBindingTable * ShaderTable,uint32 WorkerIndex,uint32 RecordIndex,FMetalRayTracingPipelineState * Pipeline,const FMetalRayTracingGeometry * Geometry,uint32 GeometrySegmentIndex,uint32 HitGroupIndex,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData)
```

AST · строки 2046–2101

```
2060 Объявляет — ERayTracingShaderBindingMode ShaderBindingMode = ShaderTable->GetShaderBindingMode();
2061 Объявляет — ERayTracingHitGroupIndexingMode HitGroupIndexingMode = ShaderTable->GetHitGroupIndexingMode();
2064 Если (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Disallow && EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2067   Вызывает check(RecordIndex == 0 && Pipeline)
2068   Если (Pipeline)
2070     Вызывает ShaderTable->SetHitGroupIdentifier(RecordIndex, *Pipeline->HitGroupShaders.Identifiers[HitGroupIndex])
2072   Завершает вызов без значения
2075 Вызывает checkf(RecordIndex < ShaderTable->NumHitRecords, TEXT("Hit group record index is invalid. Make sure that NumGeometrySegments and NumShaderSlotsPerGeometrySegment is correct in FRayTracingShaderBindingTableInitializer."))
2077 Если (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow && Geometry)
2079   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2081     Вызывает ShaderTable->SetHitGroupIdentifier(RecordIndex, *Pipeline->HitGroupShaders.Identifiers[HitGroupIndex])
2083     Объявляет — FMetalHitGroupSystemParameters GeometryParameters = Geometry->HitGroupSystemParameters[GeometrySegmentIndex];
2085     Записывает в GeometryParameters.RootConstants.UserData значение UserData
2086     Вызывает ShaderTable->SetHitGroupSystemParameters(RecordIndex, GeometryParameters)
2087     Вызывает ShaderTable->SetHitGroupUniformBindings(Pipeline, WorkerIndex, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize)
2090   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline))
2093     Объявляет — uint32 InlineRecordIndex = ShaderTable->GetInlineRecordIndex(RecordIndex);
2095     Если (InlineRecordIndex != INDEX_NONE)
2097       Вызывает ShaderTable->SetInlineGeometryParameters(InlineRecordIndex, &Geometry->HitGroupSystemParameters[GeometrySegmentIndex], sizeof(FMetalHitGroupSystemParameters))
```

<a id="sym-1168953"></a>

## SetRayTracingCallableShader

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2103 · function

```
void SetRayTracingCallableShader(FMetalRayTracingShaderBindingTable * ShaderTable,uint32 WorkerIndex,FMetalRayTracingPipelineState * Pipeline,uint32 RecordIndex,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData)
```

AST · строки 2103–2129

```
2115 Вызывает check(LooseParameterDataSize == 0 && LooseParameterData == nullptr)
2117 Объявляет — const uint32 UserDataOffset = offsetof(FMetalHitGroupSystemParameters, RootConstants) + offsetof(FHitGroupSystemRootConstants, UserData);
2118 Вызывает ShaderTable->SetCallableShaderParameters(RecordIndex, UserDataOffset, UserData)
2120 Вызывает check(ShaderIndexInPipeline < Pipeline->CallableShaders.Shaders.Num())
2121 Вызывает check(ShaderIndexInPipeline < Pipeline->CallableShaders.Identifiers.Num())
2123 Вызывает ShaderTable->SetCallableIdentifier(RecordIndex, *Pipeline->CallableShaders.Identifiers[ShaderIndexInPipeline])
2124 Вызывает ShaderTable->SetCallableUniformBindings(Pipeline, WorkerIndex, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize)
2126 Вызывает UE_LOGF(LogMetal, Log, "Binding callable shader: RecordIndex=%u, ShaderIndex=%u, Handle=%llu", RecordIndex, ShaderIndexInPipeline, Pipeline->CallableShaders.Identifiers[ShaderIndexInPipeline]->ShaderIdentifier.shaderHandle)
```

<a id="sym-1168954"></a>

## SetRayTracingMissShader

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2131 · function

```
void SetRayTracingMissShader(FMetalRayTracingShaderBindingTable * ShaderTable,uint32 WorkerIndex,FMetalRayTracingPipelineState * Pipeline,uint32 RecordIndex,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData)
```

AST · строки 2131–2153

```
2143 Вызывает check(LooseParameterDataSize == 0 && LooseParameterData == nullptr)
2145 Объявляет — const uint32 UserDataOffset = offsetof(FMetalHitGroupSystemParameters, RootConstants) + offsetof(FHitGroupSystemRootConstants, UserData);
2146 Вызывает ShaderTable->SetMissShaderParameters(RecordIndex, UserDataOffset, UserData)
2148 Вызывает check(ShaderIndexInPipeline < Pipeline->MissShaders.Shaders.Num())
2149 Вызывает check(ShaderIndexInPipeline < Pipeline->MissShaders.Identifiers.Num())
2151 Вызывает ShaderTable->SetMissIdentifier(RecordIndex, *Pipeline->MissShaders.Identifiers[ShaderIndexInPipeline])
2152 Вызывает ShaderTable->SetMissUniformBindings(Pipeline, WorkerIndex, RecordIndex, NumUniformBuffers, UniformBuffers, LooseParameterData, LooseParameterDataSize)
```

<a id="sym-1168955"></a>

## FMetalRHICommandContext::RHICommitShaderBindingTable

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2155 · function

```
void FMetalRHICommandContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 2155–2160

```
2157 Объявляет — FMetalRayTracingShaderBindingTable* SBT = ResourceCast(InSBT);
2159 Вызывает SBT->Commit(this, InlineBindingDataBuffer)
```

<a id="sym-1168956"></a>

## FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2162 · function

```
void FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIRayTracingPipelineState * InPipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

AST · строки 2162–2300

```
2169 Объявляет — FMetalRayTracingShaderBindingTable* ShaderTable = ResourceCast(InSBT);
2170 Объявляет — FMetalRayTracingPipelineState* Pipeline = (FMetalRayTracingPipelineState*)InPipeline;
2172 Объявляет — FGraphEventArray TaskList;
2174 Объявляет — const uint32 NumWorkerThreads = FTaskGraphInterface::Get().GetNumWorkerThreads();
2175 Объявляет — const uint32 MaxTasks = FApp::ShouldUseThreadingForPerformance() ? FMath::Min<uint32>(NumWorkerThreads, FMetalRayTracingShaderBindingTable::MaxBindingWorkers) : 1;
2177 Операция — struct FTaskContext { uint32 WorkerIndex = 0; }
2182 Объявляет — TArray<FTaskContext, TInlineAllocator<FMetalRayTracingShaderBindingTable::MaxBindingWorkers>> TaskContexts;
2183 Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxTasks; ++WorkerIndex)
2185   Вызывает TaskContexts.Add(FTaskContext{ WorkerIndex })
2188 Объявляет — FCriticalSection CacheLock;
2190 Объявляет — TLockFreePointerListUnordered<MTL::Resource, PLATFORM_CACHE_LINE_SIZE> UsedResources;
2192 Если (BindingType == ERayTracingBindingType::HitGroup)
2194   Вызывает ShaderTable->ResetBindingTableHeaps()
2197 Объявляет — auto BindingTask = [this, Pipeline, Bindings, ShaderTable, BindingType, &CacheLock, &UsedResources](const FTaskContext& Context, int32 CurrentIndex) { TSet<MTL::Heap*> Heaps; const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex]; if (BindingType == ERayTracingBindingType::HitGroup) { const FMetalRayTracingGeometry* Geometry = static_cast<const FMetalRayTracingGeometry*>(Binding.Geometry); if (Binding.BindingType != ERayTracingLocalShaderBindingType::Clear) { SetRayTracingHitGroup(ShaderTable, Context.WorkerIndex, Binding.RecordIndex, Pipeline, Geometry, Binding.SegmentIndex, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData); if(Geometry) { auto AddHeapFromResource = [&Heaps](MTL::Resource* Resource) { if(Resource->heap()) { Heaps.Add(Resource->heap()); } }; AddHeapFromResource(Geometry->GetAccelerationStructure()->GetAccelerationStructure().get()); if(Geometry->GetAccelerationStructure()->GetHitContributionsBuffer()) { AddHeapFromResource(Geometry->GetAccelerationStructure()->GetHitContributionsBuffer()->GetMTLBuffer()); } FMetalRHIBuffer* IndexBuffer = ResourceCast(Geometry->Initializer.IndexBuffer.GetReference()); if(IndexBuffer) { AddHeapFromResource(IndexBuffer->GetCurrentBuffer()->GetMTLBuffer()); } for (const FRayTracingGeometrySegment& Segment : Geometry->Initializer.Segments) { FMetalRHIBuffer* VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference()); AddHeapFromResource(VertexBuffer->GetCurrentBuffer()->GetMTLBuffer()); } } ShaderTable->AddBindingTableHeaps(Context.WorkerIndex, Heaps); } else { check(ShaderTable->GetLifetime() == ERayTracingShaderBindingTableLifetime::Transient); } } else if (BindingType == ERayTracingBindingType::CallableShader) { SetRayTracingCallableShader( ShaderTable, Context.WorkerIndex, Pipeline, Binding.RecordIndex, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData); } else if (BindingType == ERayTracingBindingType::MissShader) { SetRayTracingMissShader( ShaderTable, Context.WorkerIndex, Pipeline, Binding.RecordIndex, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData); } else { checkNoEntry(); } };
2295 Объявляет — const int32 ItemsPerTask = 1024;
2297 Вызывает ParallelForWithExistingTaskContext(TEXT("SetRayTracingBindings"), MakeArrayView(TaskContexts), NumBindings, ItemsPerTask, BindingTask)
2299 Вызывает ShaderTable->MarkBufferDirty()
```

<a id="sym-1168957"></a>

## FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable::__anon19fd3b800a02

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2198 · function

```
FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable::__anon19fd3b800a02(const FTaskContext& Context, int32 CurrentIndex)
```

Лямбда AST · строки 2198–2290

```
2197 Захват лямбды — [this, Pipeline, Bindings, ShaderTable, BindingType, &CacheLock, &UsedResources]
2199 Объявляет — TSet<MTL::Heap*> Heaps;
2200 Объявляет — const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex];
2202 Если (BindingType == ERayTracingBindingType::HitGroup)
2204   Объявляет — const FMetalRayTracingGeometry* Geometry = static_cast<const FMetalRayTracingGeometry*>(Binding.Geometry);
2206   Если (Binding.BindingType != ERayTracingLocalShaderBindingType::Clear)
2208     Вызывает SetRayTracingHitGroup(ShaderTable, Context.WorkerIndex, Binding.RecordIndex, Pipeline, Geometry, Binding.SegmentIndex, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData)
2221     Если (Geometry)
2223       Объявляет — auto AddHeapFromResource = [&Heaps](MTL::Resource* Resource) { if(Resource->heap()) { Heaps.Add(Resource->heap()); } };
2231       Вызывает AddHeapFromResource(Geometry->GetAccelerationStructure()->GetAccelerationStructure().get())
2233       Если (Geometry->GetAccelerationStructure()->GetHitContributionsBuffer())
2235         Вызывает AddHeapFromResource(Geometry->GetAccelerationStructure()->GetHitContributionsBuffer()->GetMTLBuffer())
2238       Объявляет — FMetalRHIBuffer* IndexBuffer = ResourceCast(Geometry->Initializer.IndexBuffer.GetReference());
2239       Если (IndexBuffer)
2241         Вызывает AddHeapFromResource(IndexBuffer->GetCurrentBuffer()->GetMTLBuffer())
2244       Перебор — for (const FRayTracingGeometrySegment& Segment : Geometry->Initializer.Segments)
2246         Объявляет — FMetalRHIBuffer* VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference());
2247         Вызывает AddHeapFromResource(VertexBuffer->GetCurrentBuffer()->GetMTLBuffer())
2251     Вызывает ShaderTable->AddBindingTableHeaps(Context.WorkerIndex, Heaps)
2253   Иначе
2255     Вызывает check(ShaderTable->GetLifetime() == ERayTracingShaderBindingTableLifetime::Transient)
2258 Иначе
2258   Если (BindingType == ERayTracingBindingType::CallableShader)
2260     Вызывает SetRayTracingCallableShader( ShaderTable, Context.WorkerIndex, Pipeline, Binding.RecordIndex, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData)
2272   Иначе
2272     Если (BindingType == ERayTracingBindingType::MissShader)
2274       Вызывает SetRayTracingMissShader( ShaderTable, Context.WorkerIndex, Pipeline, Binding.RecordIndex, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData)
2286     Иначе
2288       Вызывает checkNoEntry()
```

<a id="sym-1168958"></a>

## FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable::__anon19fd3b800a02::__anon19fd3b800b02

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2224 · function

```
FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable::__anon19fd3b800a02::__anon19fd3b800b02(MTL::Resource* Resource)
```

Лямбда AST · строки 2224–2229

```
2223 Захват лямбды — [&Heaps]
2225 Если (Resource->heap())
2227   Вызывает Heaps.Add(Resource->heap())
```

<a id="sym-1168959"></a>

## FMetalRayTracingGeometry::SetAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2302 · function

```
void FMetalRayTracingGeometry::SetAccelerationStructure(FMetalAccelerationStructure * InBuffer)
```

AST · строки 2302–2309

```
2304 Если (AccelerationStructure)
2306   Вызывает FMetalDynamicRHI::Get().DeferredDelete(AccelerationStructure)
2308 Записывает в AccelerationStructure значение InBuffer
```

<a id="sym-1168960"></a>

## FMetalRayTracingGeometry::SetupHitGroupSystemParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2311 · function

```
void FMetalRayTracingGeometry::SetupHitGroupSystemParameters()
```

AST · строки 2311–2358

```
2313 Объявляет — const bool bIsTriangles = (Initializer.GeometryType == RTGT_Triangles);
2315 Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
2316 Объявляет — auto GetBindlessHandle = [BindlessDescriptorManager](FMetalRHIBuffer* Buffer, uint32 ExtraOffset) { if (Buffer) { FRHIDescriptorHandle BindlessHandle = BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::BufferSRV, Buffer->GetCurrentBuffer().Get(), ExtraOffset); return BindlessHandle; } return FRHIDescriptorHandle(); };
2326 Вызывает ReleaseBindlessHandles()
2328 Вызывает HitGroupSystemParameters.Reset(Initializer.Segments.Num())
2330 Объявляет — FMetalRHIBuffer* IndexBuffer = ResourceCast(Initializer.IndexBuffer.GetReference());
2331 Объявляет — const uint32 IndexStride = IndexBuffer ? IndexBuffer->GetStride() : 0;
2333 Если (IndexBuffer)
2335   Записывает в HitGroupSystemIndexView значение GetBindlessHandle(IndexBuffer, 0)
2336   Вызывает check(HitGroupSystemIndexView.GetIndex())
2339 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
2341   Объявляет — FMetalRHIBuffer* VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference());
2342   Объявляет — const FRHIDescriptorHandle VBHandle = GetBindlessHandle(VertexBuffer, Segment.VertexBufferOffset);
2343   Вызывает HitGroupSystemVertexViews.Add(VBHandle)
2345   Объявляет — FMetalHitGroupSystemParameters& SystemParameters = HitGroupSystemParameters.AddZeroed_GetRef();
2346   Вызывает SystemParameters.RootConstants.SetVertexAndIndexStride(Segment.VertexBufferStride, IndexStride)
2348   Записывает в SystemParameters.BindlessHitGroupSystemVertexBuffer значение VBHandle.GetIndex()
2349   Вызывает check(SystemParameters.BindlessHitGroupSystemVertexBuffer)
2351   Если (bIsTriangles && (IndexBuffer != nullptr))
2353     Записывает в SystemParameters.BindlessHitGroupSystemIndexBuffer значение HitGroupSystemIndexView.GetIndex()
2354     Записывает в SystemParameters.RootConstants.IndexBufferOffsetInBytes значение Initializer.IndexBufferOffset + IndexStride * Segment.FirstPrimitive * FMetalRayTracingGeometry::IndicesPerPrimitive
2355     Записывает в SystemParameters.RootConstants.FirstPrimitive значение Segment.FirstPrimitive
```

<a id="sym-1168961"></a>

## FMetalRayTracingGeometry::SetupHitGroupSystemParameters::__anon19fd3b800c02

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2317 · function

```
FMetalRayTracingGeometry::SetupHitGroupSystemParameters::__anon19fd3b800c02(FMetalRHIBuffer* Buffer, uint32 ExtraOffset)
```

Лямбда AST · строки 2317–2324

```
2316 Захват лямбды — [BindlessDescriptorManager]
2318 Если (Buffer)
2320   Объявляет — FRHIDescriptorHandle BindlessHandle = BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::BufferSRV, Buffer->GetCurrentBuffer().Get(), ExtraOffset);
2321   Возвращает BindlessHandle
2323 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1168962"></a>

## FMetalRayTracingGeometry::ReleaseBindlessHandles

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2360 · function

```
void FMetalRayTracingGeometry::ReleaseBindlessHandles()
```

AST · строки 2360–2375

```
2362 Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
2364 Перебор — for (FRHIDescriptorHandle BindlesHandle : HitGroupSystemVertexViews)
2366   Вызывает FMetalDynamicRHI::Get().DeferredDelete(BindlesHandle)
2368 Вызывает HitGroupSystemVertexViews.Reset(Initializer.Segments.Num())
2370 Если (HitGroupSystemIndexView.IsValid())
2372   Вызывает FMetalDynamicRHI::Get().DeferredDelete(HitGroupSystemIndexView)
2373   Записывает в HitGroupSystemIndexView значение {}
```

<a id="sym-1168963"></a>

## FMetalRayTracingScene::FMetalRayTracingScene

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2377 · function

```
FMetalRayTracingScene::FMetalRayTracingScene(FMetalDevice & InDevice,FRayTracingSceneInitializer InInitializer)
```

AST · строки 2377–2387

```
2378 Инициализирует — : Device(InDevice), Initializer(MoveTemp(InInitializer))
2381 Объявляет — MTL::InstanceAccelerationStructureDescriptor* InstanceDescriptor = MTL::InstanceAccelerationStructureDescriptor::alloc()->init();
2382 Вызывает InstanceDescriptor->setInstanceCount(Initializer.MaxNumInstances)
2384 Записывает в SizeInfo значение CalcRayTracingGeometrySize(Device, InstanceDescriptor)
2386 Вызывает InstanceDescriptor->release()
```

<a id="sym-1168964"></a>

## FMetalRayTracingScene::~FMetalRayTracingScene

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2389 · function

```
FMetalRayTracingScene::~FMetalRayTracingScene()
```

AST · строки 2389–2391

```
2390 Пустое тело функции.
```

<a id="sym-1168965"></a>

## FMetalRayTracingScene::BindBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2393 · function

```
void FMetalRayTracingScene::BindBuffer(FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

AST · строки 2393–2408

```
2395 Вызывает check(IsInRHIThread() || !IsRunningRHIInSeparateThread())
2396 Вызывает check(SizeInfo.ResultSize + InBufferOffset <= InBuffer->GetSize())
2398 Записывает в AccelerationStructureBuffer значение ResourceCast(InBuffer)
2400 Вызывает check(AccelerationStructureBuffer->IsAccelerationStructure())
2402 Вызывает check(InBufferOffset % GRHIRayTracingAccelerationStructureAlignment == 0)
2404 Если (GetEmitDrawEvents())
2406   Вызывает GetAccelerationStructure()->GetAccelerationStructure()->setLabel(FStringToNSString(Initializer.DebugName.ToString()))
```

<a id="sym-1168966"></a>

## FMetalRayTracingGeometry::GetGPUAddress

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2410 · function

```
uint64 FMetalRayTracingGeometry::GetGPUAddress() const
```

AST · строки 2410–2413

```
2412 Возвращает AccelerationStructure->GetAccelerationStructure()->gpuResourceID()._impl
```

<a id="sym-1168967"></a>

## FMetalRHICommandContext::BuildAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2415 · function

```
void FMetalRHICommandContext::BuildAccelerationStructure(FMetalBufferPtr CurInstanceBuffer,uint32 InstanceBufferOffset,FMetalBufferPtr ScratchBuffer,uint32 ScratchBufferOffset,FMetalBufferPtr HitGroupContributionsBuffer,uint32 HitGroupContributionsBufferOffset,uint32 MaxNumInstances,FMetalAccelerationStructure * AS)
```

AST · строки 2415–2460

```
2420 Если (!CurrentEncoder.GetCommandBuffer())
2422   Вызывает StartCommandBuffer()
2423   Вызывает check(CurrentEncoder.GetCommandBuffer())
2426 Если (!CurrentEncoder.IsAccelerationStructureCommandEncoderActive())
2428   Вызывает StateCache.ClearPreviousComputeState()
2429   Если (CurrentEncoder.IsAnyCommandEncoderActive())
2431     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
2435   Вызывает CurrentEncoder.BeginAccelerationStructureCommandEncoding()
2438 Объявляет — MTL::AccelerationStructureCommandEncoder* CommandEncoder = CurrentEncoder.GetAccelerationStructureCommandEncoder();
2440 Объявляет — MTL::InstanceAccelerationStructureDescriptor* InstanceDescriptor = MTL::InstanceAccelerationStructureDescriptor::descriptor();
2441 Вызывает InstanceDescriptor->setInstanceCount(MaxNumInstances)
2442 Вызывает InstanceDescriptor->setInstanceDescriptorBuffer(CurInstanceBuffer->GetMTLBuffer())
2443 Вызывает InstanceDescriptor->setInstanceDescriptorBufferOffset(InstanceBufferOffset)
2444 Вызывает InstanceDescriptor->setInstanceDescriptorStride(GRHIRayTracingInstanceDescriptorSize)
2445 Вызывает InstanceDescriptor->setInstanceDescriptorType(MTL::AccelerationStructureInstanceDescriptorTypeIndirect)
2447 Вызывает AS->SetHitContributionsBuffer(HitGroupContributionsBuffer)
2449 Объявляет — FMetalBufferPtr IndirectArgs = AS->GetIndirectArgumentBuffer();
2450 Объявляет — MTLAccelerationStructurePtr NativeAS = AS->GetAccelerationStructure();
2452 Объявляет — IRRaytracingAccelerationStructureGPUHeader* Header = (IRRaytracingAccelerationStructureGPUHeader*)IndirectArgs->Contents();
2453 Вызывает memset(Header, 0, sizeof(IRRaytracingAccelerationStructureGPUHeader))
2455 Записывает в Header->accelerationStructureID значение NativeAS->gpuResourceID()._impl
2456 Записывает в Header->addressOfInstanceContributions значение (uint64_t)HitGroupContributionsBuffer->GetGPUAddress() + HitGroupContributionsBufferOffset
2458 Вызывает check(Header->addressOfInstanceContributions)
2459 Вызывает CommandEncoder->buildAccelerationStructure(NativeAS.get(), InstanceDescriptor, ScratchBuffer->GetMTLBuffer(), ScratchBufferOffset)
```

<a id="sym-1168968"></a>

## FMetalRHICommandContext::BuildAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2462 · function

```
void FMetalRHICommandContext::BuildAccelerationStructure(MTLAccelerationStructurePtr AS,MTL::AccelerationStructureDescriptor * Descriptor,FMetalBufferPtr ScratchBuffer,uint32 ScratchBufferOffset)
```

AST · строки 2462–2486

```
2465 Если (!CurrentEncoder.GetCommandBuffer())
2467   Вызывает StartCommandBuffer()
2468   Вызывает check(CurrentEncoder.GetCommandBuffer())
2471 Если (!CurrentEncoder.IsAccelerationStructureCommandEncoderActive())
2473   Вызывает StateCache.ClearPreviousComputeState()
2474   Если (CurrentEncoder.IsAnyCommandEncoderActive())
2476     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
2480   Вызывает CurrentEncoder.BeginAccelerationStructureCommandEncoding()
2483 Объявляет — MTL::AccelerationStructureCommandEncoder* CommandEncoder = CurrentEncoder.GetAccelerationStructureCommandEncoder();
2485 Вызывает CommandEncoder->buildAccelerationStructure(AS.get(), Descriptor, ScratchBuffer->GetMTLBuffer(), ScratchBufferOffset)
```

<a id="sym-1168969"></a>

## FMetalRHICommandContext::RefitAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2488 · function

```
void FMetalRHICommandContext::RefitAccelerationStructure(MTLAccelerationStructurePtr SrcBLAS,MTLAccelerationStructurePtr DestBLAS,MTL::PrimitiveAccelerationStructureDescriptor * Descriptor,MTL::Buffer * ScratchBuffer,uint32 ScratchOffset)
```

AST · строки 2488–2510

```
2490 Если (!CurrentEncoder.GetCommandBuffer())
2492   Вызывает StartCommandBuffer()
2493   Вызывает check(CurrentEncoder.GetCommandBuffer())
2496 Если (!CurrentEncoder.IsAccelerationStructureCommandEncoderActive())
2498   Вызывает StateCache.ClearPreviousComputeState()
2499   Если (CurrentEncoder.IsAnyCommandEncoderActive())
2501     Записывает в CurrentEncoderFence значение CurrentEncoder.EndEncoding()
2505   Вызывает CurrentEncoder.BeginAccelerationStructureCommandEncoding()
2508 Объявляет — MTL::AccelerationStructureCommandEncoder* CommandEncoder = CurrentEncoder.GetAccelerationStructureCommandEncoder();
2509 Вызывает CommandEncoder->refitAccelerationStructure(SrcBLAS.get(), Descriptor, DestBLAS.get(), ScratchBuffer, ScratchOffset)
```

<a id="sym-1168970"></a>

## FMetalRayTracingScene::BuildAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2512 · function

```
void FMetalRayTracingScene::BuildAccelerationStructure(FMetalRHICommandContext & CommandContext,FMetalRHIBuffer * InScratchBuffer,uint32 ScratchOffset,FMetalRHIBuffer * InstanceBuffer,uint32 InstanceOffset,FMetalRHIBuffer * HitGroupContributionsBuffer,uint32 HitGroupContributionOffset,uint32 NumInstances)
```

AST · строки 2512–2559

```
2518 Вызывает check(InstanceBuffer != nullptr)
2519 Вызывает check(HitGroupContributionsBuffer != nullptr)
2521 Объявляет — FMetalBufferPtr CurInstanceBuffer = InstanceBuffer->GetCurrentBuffer();
2522 Объявляет — FMetalBufferPtr CurHitGroupContributionsBuffer = HitGroupContributionsBuffer->GetCurrentBuffer();
2523 Вызывает check(CurInstanceBuffer)
2525 Объявляет — uint32 InstanceBufferOffset = InstanceOffset + static_cast<uint32>(CurInstanceBuffer->GetOffset());
2527 Объявляет — TRefCountPtr<FMetalRHIBuffer> ScratchBuffer;
2528 Если (InScratchBuffer == nullptr)
2531   Объявляет — TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> RHICmdList(&CommandContext);
2533   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("BuildScratchTLAS"), SizeInfo.BuildScratchSize, 0) .AddUsage(EBufferUsageFlags::UnorderedAccess) .SetInitialState(ERHIAccess::UAVCompute);
2537   Записывает в ScratchBuffer значение ResourceCast(RHICmdList.CreateBuffer(CreateDesc).GetReference())
2538   Записывает в InScratchBuffer значение ScratchBuffer.GetReference()
2539   Записывает в ScratchOffset значение 0
2544 Объявляет — FMetalBufferPtr IndirectArgumentBuffer = Device.GetResourceHeap().CreateBuffer(sizeof(IRRaytracingAccelerationStructureGPUHeader), sizeof(IRRaytracingAccelerationStructureGPUHeader), BUF_Dynamic, MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared, true);
2551 Вызывает GetAccelerationStructure()->SetIndirectArgumentBuffer(IndirectArgumentBuffer)
2552 Вызывает AccelerationStructureBuffer->UpdateLinkedViews(&CommandContext)
2554 Объявляет — FMetalBufferPtr CurScratchBuffer = InScratchBuffer->GetCurrentBuffer();
2555 Вызывает check(CurScratchBuffer)
2557 Вызывает CommandContext.BuildAccelerationStructure(CurInstanceBuffer, InstanceBufferOffset, CurScratchBuffer, CurScratchBuffer->GetOffset() + ScratchOffset, CurHitGroupContributionsBuffer, HitGroupContributionOffset, NumInstances, GetAccelerationStructure())
```

<a id="sym-1168971"></a>

## FMetalRHICommandContext::RHIBuildAccelerationStructures

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2561 · function

```
void FMetalRHICommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 2561–2579

```
2563 Перебор — for (const FRayTracingSceneBuildParams& SceneBuildParams : Params)
2565   Объявляет — FMetalRayTracingScene* const Scene = ResourceCast(SceneBuildParams.Scene);
2566   Объявляет — FMetalRHIBuffer* const ScratchBuffer = ResourceCast(SceneBuildParams.ScratchBuffer);
2567   Объявляет — FMetalRHIBuffer* const InstanceBuffer = ResourceCast(SceneBuildParams.InstanceBuffer);
2568   Объявляет — FMetalRHIBuffer* const HitGroupContributionsBuffer = ResourceCast(SceneBuildParams.HitGroupContributionsBuffer);
2570   Вызывает Scene->SetReferencedResources(SceneBuildParams.ReferencedGeometries, SceneBuildParams.ReferencedBuffers)
2572   Вызывает Scene->BuildAccelerationStructure( *this, ScratchBuffer, SceneBuildParams.ScratchBufferOffset, InstanceBuffer, SceneBuildParams.InstanceBufferOffset, HitGroupContributionsBuffer, SceneBuildParams.HitGroupContributionsBufferOffset, SceneBuildParams.NumInstances)
```

<a id="sym-1168972"></a>

## FMetalRHICommandContext::RHIBuildAccelerationStructures

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2581 · function

```
void FMetalRHICommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST · строки 2581–2706

```
2583 Вызывает checkf(ScratchBufferRange.Buffer != nullptr, TEXT("BuildAccelerationStructures requires valid scratch buffer"))
2586 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
2588   Объявляет — FMetalRayTracingGeometry* const Geometry = ResourceCast(P.Geometry.GetReference());
2590   Если (P.Segments.Num())
2592     Вызывает checkf(P.Segments.Num() == Geometry->Initializer.Segments.Num(), TEXT("If updated segments are provided, they must exactly match existing geometry segments. Only vertex buffer bindings may change."))
2595     Цикл — for (int32 i = 0; i < P.Segments.Num(); ++i)
2597       Вызывает checkf(P.Segments[i].VertexBuffer != nullptr, TEXT("Segments used to build/update ray tracing geometry must have a valid VertexBuffer."))
2599       Вызывает checkf(P.Segments[i].MaxVertices <= Geometry->Initializer.Segments[i].MaxVertices, TEXT("Maximum number of vertices in a segment (%u) must not be smaller than what was declared during FRHIRayTracingGeometry creation (%u), as this controls BLAS memory allocation."), P.Segments[i].MaxVertices, Geometry->Initializer.Segments[i].MaxVertices )
2604       Записывает в Geometry->Initializer.Segments[i].VertexBuffer значение P.Segments[i].VertexBuffer
2605       Записывает в Geometry->Initializer.Segments[i].VertexBufferElementType значение P.Segments[i].VertexBufferElementType
2606       Записывает в Geometry->Initializer.Segments[i].VertexBufferStride значение P.Segments[i].VertexBufferStride
2607       Записывает в Geometry->Initializer.Segments[i].VertexBufferOffset значение P.Segments[i].VertexBufferOffset
2612 Объявляет — uint32 ScratchBufferSize = ScratchBufferRange.Size ? ScratchBufferRange.Size : ScratchBufferRange.Buffer->GetSize();
2614 Вызывает checkf(ScratchBufferSize + ScratchBufferRange.Offset <= ScratchBufferRange.Buffer->GetSize(), TEXT("BLAS scratch buffer range size is %lld bytes with offset %lld, but the buffer only has %d bytes. "), ScratchBufferRange.Size, ScratchBufferRange.Offset, ScratchBufferRange.Buffer->GetSize())
2618 Объявляет — const uint64 ScratchAlignment = GRHIRayTracingScratchBufferAlignment;
2619 Объявляет — FMetalRHIBuffer* ScratchBuffer = ResourceCast(ScratchBufferRange.Buffer);
2620 Объявляет — uint32 ScratchBufferOffset = static_cast<uint32>(ScratchBufferRange.Offset);
2622 Операция — struct FGeometryBuildData { FMetalRayTracingGeometry* Geometry; uint32 Offset; }
2628 Объявляет — TArray<FGeometryBuildData, TInlineAllocator<32>> GeometryToBuild;
2629 Объявляет — TArray<FGeometryBuildData, TInlineAllocator<32>> GeometryToRefit;
2630 Вызывает GeometryToBuild.Reserve(Params.Num())
2631 Вызывает GeometryToRefit.Reserve(Params.Num())
2633 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
2635   Объявляет — FMetalRayTracingGeometry* const Geometry = ResourceCast(P.Geometry.GetReference());
2636   Объявляет — const bool bIsUpdate = P.BuildMode == EAccelerationStructureBuildMode::Update;
2638   Вызывает Geometry->RebuildDescriptors()
2639   Записывает в Geometry->SizeInfo значение CalcRayTracingGeometrySize(Device, Geometry->AccelerationStructureDescriptor)
2641   Объявляет — uint64 ScratchBufferRequiredSize = bIsUpdate ? Geometry->SizeInfo.UpdateScratchSize : Geometry->SizeInfo.BuildScratchSize;
2643   Вызывает checkf(ScratchBufferRequiredSize + ScratchBufferOffset <= ScratchBufferSize, TEXT("BLAS scratch buffer size is %ld bytes with offset %ld (%ld bytes available), but the build requires %lld bytes. "), ScratchBufferSize, ScratchBufferOffset, ScratchBufferSize - ScratchBufferOffset, ScratchBufferRequiredSize)
2647   Если (!bIsUpdate)
2649     Вызывает GeometryToBuild.Add({Geometry, ScratchBufferOffset})
2651   Иначе
2653     Вызывает GeometryToRefit.Add({Geometry, ScratchBufferOffset})
2656   Записывает в ScratchBufferOffset значение Align(ScratchBufferOffset + ScratchBufferRequiredSize, ScratchAlignment)
2659 Объявляет — FMetalBufferPtr ScratchBufferRes = ScratchBuffer->GetCurrentBuffer();
2660 Вызывает check(ScratchBufferRes)
2662 Перебор — for (FGeometryBuildData& BuildRequest : GeometryToBuild)
2664   Объявляет — FMetalRayTracingGeometry* Geometry = BuildRequest.Geometry;
2666   Вызывает BuildAccelerationStructure(Geometry->GetAccelerationStructure()->GetAccelerationStructure(), Geometry->AccelerationStructureDescriptor, ScratchBufferRes, BuildRequest.Offset)
2670 Перебор — for (FGeometryBuildData& RefitRequest : GeometryToRefit)
2672   Объявляет — FMetalRayTracingGeometry* Geometry = RefitRequest.Geometry;
2673   Объявляет — uint32 ScratchOffset = RefitRequest.Offset;
2675   Объявляет — FMetalAccelerationStructure* ReadStruct = Geometry->GetAccelerationStructure();
2677   Объявляет — MTLAccelerationStructurePtr SrcBLAS = ReadStruct->GetAccelerationStructure();
2678   Объявляет — MTLAccelerationStructurePtr DstBLAS = {};
2680   Вызывает RefitAccelerationStructure( SrcBLAS, DstBLAS, Geometry->AccelerationStructureDescriptor, ScratchBufferRes->GetMTLBuffer(), ScratchOffset )
2689 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
2691   Объявляет — FMetalRayTracingGeometry* const Geometry = ResourceCast(P.Geometry.GetReference());
2692   Объявляет — const bool bIsUpdate = P.BuildMode == EAccelerationStructureBuildMode::Update;
2694   Если (!bIsUpdate)
2696     Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(Geometry->Initializer);
2697     Если (ShouldCompactAfterBuild(GeometryBuildFlags))
2699       Вызывает Device.GetRayTracingCompactionRequestHandler()->RequestCompact(Geometry)
2700       Записывает в Geometry->bHasPendingCompactionRequests значение true
2704   Вызывает Geometry->SetupHitGroupSystemParameters()
```

<a id="sym-1168973"></a>

## FMetalRHICommandContext::RHIBindAccelerationStructureMemory

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2708 · function

```
void FMetalRHICommandContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * InScene,FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

AST · строки 2708–2712

```
2710 Объявляет — FMetalRayTracingScene* MetalScene = ResourceCast(InScene);
2711 Вызывает MetalScene->BindBuffer(InBuffer, InBufferOffset)
```

<a id="sym-1168974"></a>

## DispatchRays

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2714 · function

```
void DispatchRays(FMetalRHICommandContext & Context,FMetalCommandEncoder & Encoder,FMetalDevice & Device,FMetalStateCache & StateCache,const FRayTracingShaderBindings & GlobalResourceBindings,FMetalRayShader * RayGenShader,const FMetalRayTracingPipelineState * Pipeline,const IRDispatchRaysDescriptor & RaysDescriptor,FMetalBufferPtr ArgBuffer=FMetalBufferPtr (),uint32 ArgumentOffset=0)
```

AST · строки 2714–2945

```
2725 Объявляет — FMetalBufferPtr DispatchRayArgs = Device.GetUniformAllocator()->Allocate(sizeof(IRDispatchRaysArgument));
2726 Вызывает check(DispatchRayArgs)
2728 Объявляет — IRDispatchRaysArgument* DispatchRaysArgument = (IRDispatchRaysArgument*)DispatchRayArgs->Contents();
2729 Вызывает check(DispatchRaysArgument)
2730 Вызывает memset(DispatchRaysArgument, 0, sizeof(IRDispatchRaysArgument))
2732 Записывает в DispatchRaysArgument->DispatchRaysDesc значение RaysDescriptor
2734 Объявляет — uint32 IndirectDimensionSize = 0;
2735 Объявляет — uint32 IndirectArgsOffset = 0;
2738 Если (ArgBuffer)
2740   Вызывает Context.BeginBlitEncoder()
2742   Вызывает Encoder.PushDebugGroup(FStringToNSString(FString(TEXT("DispatchRays: Upload ArgBuffer"))))
2744   Объявляет — uint32 DispatchRayDescSize = sizeof(IRDispatchRaysDescriptor);
2745   Записывает в IndirectArgsOffset значение offsetof(IRDispatchRaysDescriptor, Width)
2748   Вызывает Context.CopyFromBufferToBuffer(ArgBuffer, ArgumentOffset, DispatchRayArgs, IndirectArgsOffset, 12)
2750   Вызывает Encoder.PopDebugGroup()
2752   Вызывает Context.EndBlitEncoder()
2754 Иначе
2756   Вызывает check(RaysDescriptor.Width != 0 && RaysDescriptor.Height != 0)
2759 Вызывает Context.PushDescriptorUpdates()
2761 Вызывает Context.BeginComputeEncoder()
2763 Вызывает Encoder.PushDebugGroup(FStringToNSString(FString(TEXT("DispatchRays: Compute"))))
2765 Вызывает Encoder.SetComputePipelineState(Pipeline->PipelineStateObject)
2767 Объявляет — const uint64 GRSSize = RayGenShader->GetGlobalRootSignatureSize();
2768 Вызывает check(GRSSize % sizeof(uint64) == 0)
2769 Объявляет — const uint64 GRSEntryCount = GRSSize / sizeof(uint64);
2771 Объявляет — FMetalBufferPtr GRSBuffer = Device.GetUniformAllocator()->Allocate(GRSSize);
2772 Объявляет — uint64* GRSData = (uint64*)GRSBuffer->Contents();
2775 Цикл — for (uint64 Index = 0; Index < 16; ++Index)
2777   Если (GlobalResourceBindings.UniformBuffers[Index])
2779     Объявляет — FMetalUniformBuffer* UB = ResourceCast(GlobalResourceBindings.UniformBuffers[Index]);
2780     Объявляет — FMetalBufferPtr Buffer = UB->BackingBuffer;
2782     Записывает в GRSData[Index+RayGenShader->GetGlobalRootSignatureStartIdx()] значение Buffer->GetGPUAddress()
2783     Вызывает ProcessUniformBuffer(GlobalResourceBindings.UniformBuffers[Index], StateCache)
2788 Цикл — for(int i = 0; i < UE_ARRAY_COUNT(GlobalResourceBindings.Textures); i++)
2790   Если (GlobalResourceBindings.Textures[i])
2792     Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(GlobalResourceBindings.Textures[i]);
2793     Вызывает StateCache.IRMakeTextureResident(EMetalShaderStages::Compute, Surface->Texture.get())
2797 Цикл — for(int i = 0; i < UE_ARRAY_COUNT(GlobalResourceBindings.SRVs); i++)
2799   Если (GlobalResourceBindings.SRVs[i])
2801     Вызывает StateCache.IRMakeSRVResident(EMetalShaderStages::Compute, static_cast<FMetalShaderResourceView*>(GlobalResourceBindings.SRVs[i]))
2805 Цикл — for(int i = 0; i < UE_ARRAY_COUNT(GlobalResourceBindings.UAVs); i++)
2807   Если (GlobalResourceBindings.UAVs[i])
2809     Вызывает StateCache.IRMakeUAVResident(EMetalShaderStages::Compute, static_cast<FMetalUnorderedAccessView*>(GlobalResourceBindings.UAVs[i]))
2813 Перебор — for(const FRHIShaderParameterResource& Parameter : GlobalResourceBindings.BindlessParameters)
2815   Выбор ветви — switch(Parameter.Type)
2817     Ветка FRHIShaderParameterResource::EType::ResourceView
2819       Если (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Parameter.Resource))
2821         Вызывает StateCache.IRMakeSRVResident(EMetalShaderStages::Compute, static_cast<FMetalShaderResourceView*>(SRV))
2823       Выходит из ближайшего цикла или switch — break;
2825     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
2827       Если (FRHIUnorderedAccessView* UAV = static_cast<FRHIUnorderedAccessView*>(Parameter.Resource))
2829         Вызывает StateCache.IRMakeUAVResident(EMetalShaderStages::Compute, static_cast<FMetalUnorderedAccessView*>(UAV))
2831       Выходит из ближайшего цикла или switch — break;
2833     Ветка FRHIShaderParameterResource::EType::Sampler
2835       Выходит из ближайшего цикла или switch — break;
2837     Ветка FRHIShaderParameterResource::EType::UniformBuffer
2839       Объявляет — FRHIUniformBuffer* RHIUniformBuffer = static_cast<FRHIUniformBuffer*>(Parameter.Resource);
2840       Вызывает ProcessUniformBuffer(RHIUniformBuffer, StateCache)
2842       Выходит из ближайшего цикла или switch — break;
2844     Ветка FRHIShaderParameterResource::EType::Texture
2846       Если (FRHITexture* Texture = static_cast<FRHITexture*>(Parameter.Resource))
2848         Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(Texture);
2849         Вызывает StateCache.IRMakeTextureResident(EMetalShaderStages::Compute, Surface->Texture.get())
2851       Выходит из ближайшего цикла или switch — break;
2853     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
2854       Ветка FRHIShaderParameterResource::EType::ResourceCollection
2856         Если (FMetalResourceCollection* MetalResourceCollection = ResourceCast(static_cast<FRHIResourceCollection*>(Parameter.Resource)))
2858           Если (FRHIShaderResourceView* SRV = MetalResourceCollection->GetShaderResourceView())
2860             Вызывает StateCache.IRMakeSRVResident(EMetalShaderStages::Compute, static_cast<FMetalShaderResourceView*>(SRV))
2863         Выходит из ближайшего цикла или switch — break;
2866     Ветка default
2868       Выходит из ближайшего цикла или switch — break;
2873 Объявляет — const FRHIShaderBindingLayout& ShaderBindingLayout = Context.GetShaderBindingLayout();
2874 Объявляет — const TArray<FRHIUniformBuffer*>& StaticUniformBuffers = Context.GetStaticUniformBuffers();
2876 Цикл — for (uint32 Index = 0; Index < ShaderBindingLayout.GetNumUniformBufferEntries(); ++Index)
2878   Объявляет — const FRHIUniformBufferShaderBindingLayout& LayoutEntry = ShaderBindingLayout.GetUniformBufferEntry(Index);
2879   Объявляет — const uint32 RootParameterSlotIndex = LayoutEntry.CBVResourceIndex;
2881   Объявляет — FRHIUniformBuffer* UniformBuffer = StaticUniformBuffers[Index];
2882   Вызывает checkf(UniformBuffer, TEXT("Static uniform buffer at index %d is referenced in the shader binding layout but not provided in the last RHISetStaticUniformBuffers() command"), Index)
2884   Объявляет — FMetalUniformBuffer *UB = ResourceCast(UniformBuffer);
2885   Объявляет — FMetalBufferPtr BackingBuffer = UB->BackingBuffer;
2887   Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(BackingBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
2888   Вызывает ProcessUniformBuffer(UniformBuffer, StateCache)
2890   Вызывает check(GRSEntryCount >= RootParameterSlotIndex + 1)
2891   Записывает в GRSData[RootParameterSlotIndex] значение BackingBuffer->GetGPUAddress()
2895 Записывает в GRSData[GRSEntryCount - 1] значение Device.GetStaticSamplers()->GetGPUAddress()
2897 Объявляет — FMetalBindlessDescriptorManager* DescriptorManager = Device.GetBindlessDescriptorManager();
2899 Записывает в DispatchRaysArgument->GRS значение GRSBuffer->GetGPUAddress()
2901 Объявляет — FMetalBufferPtr StandardResourceHeap = DescriptorManager->GetStandardResourceHeap()->GetCurrentBuffer();
2902 Объявляет — FMetalBufferPtr SamplerResourceHeap = DescriptorManager->GetSamplerResourceHeap()->GetCurrentBuffer();
2904 Записывает в DispatchRaysArgument->ResDescHeap значение StandardResourceHeap->GetGPUAddress()
2905 Записывает в DispatchRaysArgument->SmpDescHeap значение SamplerResourceHeap->GetGPUAddress()
2906 Записывает в DispatchRaysArgument->VisibleFunctionTable значение Pipeline->VisibleFunctionTable->gpuResourceID()
2907 Записывает в DispatchRaysArgument->IntersectionFunctionTable значение Pipeline->IntersectionFunctionTable->gpuResourceID()
2909 Объявляет — TArray<MTL::Resource*> UseResources;
2910 Вызывает UseResources.Reserve(2)
2911 Вызывает UseResources.Add(Pipeline->VisibleFunctionTable)
2912 Вызывает UseResources.Add(Pipeline->IntersectionFunctionTable)
2914 Вызывает Encoder.UseResources(UseResources, MTL::ResourceUsageRead)
2916 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(StandardResourceHeap->GetMTLBuffer(), EMetalShaderStages::Compute, true)
2917 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(SamplerResourceHeap->GetMTLBuffer(), EMetalShaderStages::Compute, true)
2918 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(DispatchRayArgs->GetMTLBuffer(), EMetalShaderStages::Compute, true)
2919 Вызывает StateCache.CacheOrSkipResourceResidencyUpdate(GRSBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true)
2921 Объявляет — MTL::ComputeCommandEncoder* ComputeCommandEncoder = Encoder.GetComputeCommandEncoder();
2923 Вызывает ComputeCommandEncoder->setBuffer(DispatchRayArgs->GetMTLBuffer(), DispatchRayArgs->GetOffset(), kIRRayDispatchArgumentsBindPoint)
2925 Вызывает StateCache.FlushUsedResources<EMetalShaderStages::Compute, MTL::FunctionTypeKernel>(&Encoder)
2927 Если (ArgBuffer != nullptr)
2929   Вызывает ComputeCommandEncoder->dispatchThreadgroups(ArgBuffer->GetMTLBuffer(), ArgBuffer->GetOffset() + ArgumentOffset, MTL::Size::Make(32, 1, 1))
2932 Иначе
2934   Объявляет — const uint32 Width = RaysDescriptor.Width;
2935   Объявляет — const uint32 Height = RaysDescriptor.Height;
2937   Объявляет — const MTL::Size ThreadgroupSize = Height > 1 ? MTL::Size::Make(8, 4, 1) : MTL::Size::Make(32, 1, 1);
2938   Вызывает ComputeCommandEncoder->dispatchThreads(MTL::Size::Make(Width, Height, 1), ThreadgroupSize)
2941 Вызывает StateCache.Reset()
2943 Вызывает Encoder.PopDebugGroup()
2944 Вызывает Context.EndComputeEncoder()
```

<a id="sym-1168975"></a>

## FMetalRHICommandContext::RHIRayTraceDispatch

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2947 · function

```
void FMetalRHICommandContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * InRayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST с фрагментами · строки 2947–2976

```
2951 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalRayDispatchTime)
2952 Объявляет — const FMetalRayTracingPipelineState* Pipeline = ResourceCast(RayTracingPipelineState);
2953 Объявляет — FMetalRayShader* RayGenShader = ResourceCast(InRayGenShader);
2955 Вызывает check(Pipeline)
2956 Вызывает check(RayGenShader)
2958 Объявляет — const int32 RayGenShaderIndex = Pipeline->RayGenShaders.Find(RayGenShader->GetHash());
2959 Вызывает checkf(RayGenShaderIndex != INDEX_NONE, TEXT("RayGen shader '%s' is not present in the given ray tracing pipeline. ") TEXT("All RayGen shaders must be declared when creating RTPSO."), *(RayGenShader->EntryPoint))
2964 Объявляет — FMetalRayTracingShaderBindingTable *SBT = ResourceCast(InSBT);
2965 Вызывает check(SBT)
2967 Объявляет — const FMetalShaderIdentifier& RayGenShaderIdentifier = *Pipeline->RayGenShaders.Identifiers[RayGenShaderIndex];
2968 Объявляет — IRDispatchRaysDescriptor RaysDescriptor = SBT->GetDispatchRaysDesc(RayGenShaderIdentifier);
2969 Записывает в RaysDescriptor.Width значение Width
2970 Записывает в RaysDescriptor.Height значение Height
2971 Записывает в RaysDescriptor.Depth значение 1
2973 Вызывает SBT->MakeResident(StateCache)
2975 Вызывает DispatchRays(*this, CurrentEncoder, Device, StateCache, GlobalResourceBindings, RayGenShader, Pipeline, RaysDescriptor)
```

<a id="sym-1168976"></a>

## FMetalRHICommandContext::RHIRayTraceDispatchIndirect

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 2978 · function

```
void FMetalRHICommandContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * InRayTracingPipelineState,FRHIRayTracingShader * InRayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST с фрагментами · строки 2978–3009

```
2982 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalRayDispatchTime)
2983 Объявляет — const FMetalRayTracingPipelineState* Pipeline = ResourceCast(InRayTracingPipelineState);
2984 Объявляет — FMetalRayShader* RayGenShader = ResourceCast(InRayGenShader);
2986 Объявляет — FMetalRHIBuffer* MetalArgumentBuffer = ResourceCast(ArgumentBuffer);
2987 Объявляет — FMetalBufferPtr ArgBuffer = MetalArgumentBuffer->GetCurrentBufferOrNull();
2989 Вызывает check(Pipeline)
2990 Вызывает check(RayGenShader)
2992 Вызывает check(ArgBuffer)
2994 Объявляет — const int32 RayGenShaderIndex = Pipeline->RayGenShaders.Find(RayGenShader->GetHash());
2995 Вызывает checkf(RayGenShaderIndex != INDEX_NONE, TEXT("RayGen shader '%s' is not present in the given ray tracing pipeline. ") TEXT("All RayGen shaders must be declared when creating RTPSO."), *(RayGenShader->EntryPoint))
3000 Объявляет — FMetalRayTracingShaderBindingTable *SBT = ResourceCast(InSBT);
3001 Вызывает check(SBT)
3003 Объявляет — const FMetalShaderIdentifier& RayGenShaderIdentifier = *Pipeline->RayGenShaders.Identifiers[RayGenShaderIndex];
3004 Объявляет — IRDispatchRaysDescriptor RaysDescriptor = SBT->GetDispatchRaysDesc(RayGenShaderIdentifier);
3006 Вызывает SBT->MakeResident(StateCache)
3008 Вызывает DispatchRays(*this, CurrentEncoder, Device, StateCache, GlobalResourceBindings, RayGenShader, Pipeline, RaysDescriptor, ArgBuffer, ArgumentOffset)
```

<a id="sym-1168977"></a>

## FMetalDynamicRHI::RHICreateRayTracingScene

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3011 · function

```
FRayTracingSceneRHIRef FMetalDynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

AST · строки 3011–3015

```
3013 Операция — MTL_SCOPED_AUTORELEASE_POOL
3014 Возвращает new FMetalRayTracingScene(*Device, MoveTemp(Initializer))
```

<a id="sym-1168978"></a>

## FMetalDynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3017 · function

```
FRayTracingGeometryRHIRef FMetalDynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 3017–3021

```
3019 Операция — MTL_SCOPED_AUTORELEASE_POOL
3020 Возвращает new FMetalRayTracingGeometry(*Device, RHICmdList, Initializer)
```

<a id="sym-1168979"></a>

## FMetalDynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3023 · function

```
FRayTracingPipelineStateRHIRef FMetalDynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 3023–3027

```
3025 Операция — MTL_SCOPED_AUTORELEASE_POOL
3026 Возвращает new FMetalRayTracingPipelineState(*Device, Initializer)
```

<a id="sym-1168980"></a>

## FMetalDynamicRHI::RHICreateShaderBindingTable

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3029 · function

```
FShaderBindingTableRHIRef FMetalDynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

AST · строки 3029–3032

```
3031 Возвращает new FMetalRayTracingShaderBindingTable(RHICmdList, Initializer, *Device)
```

<a id="sym-1168981"></a>

## FMetalDevice::InitializeRayTracing

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3034 · function

```
void FMetalDevice::InitializeRayTracing()
```

AST · строки 3034–3042

```
3038 Записывает в RayTracingCompactionRequestHandler значение new FMetalRayTracingCompactionRequestHandler(*this)
3039 Записывает в DummyIndexBuffer значение GetResourceHeap().CreateBuffer(64, 16, BUF_Static, MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared, true)
3041 Записывает в RayTracingPipelineCache значение new FMetalRayTracingPipelineCache()
```

<a id="sym-1168982"></a>

## FMetalDevice::UpdateRayTracing

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3044 · function

```
void FMetalDevice::UpdateRayTracing(FMetalRHICommandContext & Context)
```

Передаёт управление RayTracingCompactionRequestHandler->Update с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 3044–3047

```
3046 Вызывает RayTracingCompactionRequestHandler->Update(Context)
```

<a id="sym-1168983"></a>

## FMetalDevice::CleanUpRayTracing

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.cpp, строка 3049 · function

```
void FMetalDevice::CleanUpRayTracing()
```

AST · строки 3049–3053

```
3051 Операция — delete RayTracingCompactionRequestHandler
3052 Операция — delete RayTracingPipelineCache
```

<a id="sym-1168984"></a>

## FMetalRayTracingGeometry::FMetalRayTracingGeometry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 26 · prototype

```
FMetalRayTracingGeometry::FMetalRayTracingGeometry(FMetalDevice & InDevice,FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & InInitializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168945)

<a id="sym-1168985"></a>

## FMetalRayTracingGeometry::~FMetalRayTracingGeometry

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 27 · prototype

```
FMetalRayTracingGeometry::~FMetalRayTracingGeometry()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168946)

<a id="sym-1168986"></a>

## FMetalRayTracingGeometry::ReleaseUnderlyingResource

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 29 · prototype

```
void FMetalRayTracingGeometry::ReleaseUnderlyingResource()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168947)

<a id="sym-1168987"></a>

## FMetalRayTracingGeometry::ReleaseDescriptors

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 30 · prototype

```
void FMetalRayTracingGeometry::ReleaseDescriptors()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168948)

<a id="sym-1168988"></a>

## FMetalRayTracingGeometry::GetGPUAddress

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 32 · prototype

```
uint64 FMetalRayTracingGeometry::GetGPUAddress() const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168966)

<a id="sym-1168989"></a>

## FMetalRayTracingGeometry::GetAccelerationStructureAddress

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 36 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingAccelerationStructureAddress FMetalRayTracingGeometry::GetAccelerationStructureAddress(uint64 GPUIndex) const
```

Возвращает результат GetGPUAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает GetGPUAddress()
```

<a id="sym-1168990"></a>

## FMetalRayTracingGeometry::Swap

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 40 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMetalRayTracingGeometry::Swap(FMetalRayTracingGeometry & Other)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168949)

<a id="sym-1168991"></a>

## FMetalRayTracingGeometry::RebuildDescriptors

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 41 · prototype

```
void FMetalRayTracingGeometry::RebuildDescriptors()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168951)

<a id="sym-1168992"></a>

## FMetalRayTracingGeometry::RemoveCompactionRequest

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 43 · prototype

```
void FMetalRayTracingGeometry::RemoveCompactionRequest()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168950)

<a id="sym-1168993"></a>

## FMetalRayTracingGeometry::GetAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 55 · function

```
FMetalAccelerationStructure * FMetalRayTracingGeometry::GetAccelerationStructure() const
```

AST · строки 55–58

```
57 Возвращает AccelerationStructure
```

<a id="sym-1168994"></a>

## FMetalRayTracingGeometry::SetAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 60 · prototype

```
void FMetalRayTracingGeometry::SetAccelerationStructure(FMetalAccelerationStructure * InBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168959)

<a id="sym-1168995"></a>

## FMetalRayTracingGeometry::SetupHitGroupSystemParameters

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 61 · prototype

```
void FMetalRayTracingGeometry::SetupHitGroupSystemParameters()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168960)

<a id="sym-1168996"></a>

## FMetalRayTracingGeometry::ReleaseBindlessHandles

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 62 · prototype

```
void FMetalRayTracingGeometry::ReleaseBindlessHandles()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168962)

<a id="sym-1168997"></a>

## FMetalRayTracingScene::FMetalRayTracingScene

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 83 · prototype

```
FMetalRayTracingScene::FMetalRayTracingScene(FMetalDevice & InDevice,FRayTracingSceneInitializer InInitializer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168963)

<a id="sym-1168998"></a>

## FMetalRayTracingScene::~FMetalRayTracingScene

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 84 · prototype

```
FMetalRayTracingScene::~FMetalRayTracingScene()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168964)

<a id="sym-1168999"></a>

## FMetalRayTracingScene::BindBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 86 · prototype

```
void FMetalRayTracingScene::BindBuffer(FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168965)

<a id="sym-1169000"></a>

## FMetalRayTracingScene::BuildAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 87 · prototype

```
void FMetalRayTracingScene::BuildAccelerationStructure(FMetalRHICommandContext & CommandContext,FMetalRHIBuffer * ScratchBuffer,uint32 ScratchOffset,FMetalRHIBuffer * InstanceBuffer,uint32 InstanceOffset,FMetalRHIBuffer * HitGroupContributionsBuffer,uint32 HitGroupContributionsBufferOffset,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168970)

