# Записи 1843001–1844000

[По модулям](README.md) · [Предыдущий том](symbols-1843.md) · [Следующий том](symbols-1845.md)

<a id="sym-1843001"></a>

## MTL::RenderPassDepthAttachmentDescriptor::depthResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 456 · function

```
_MTL_INLINE MTL::MultisampleDepthResolveFilter MTL::RenderPassDepthAttachmentDescriptor::depthResolveFilter() const
```

Границы Ctags · строки 456–459

```
458 Возвращает Object::sendMessage<MTL::MultisampleDepthResolveFilter>(this, _MTL_PRIVATE_SEL(depthResolveFilter))
```

<a id="sym-1843002"></a>

## MTL::RenderPassDepthAttachmentDescriptor::setDepthResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 461 · function

```
_MTL_INLINE void MTL::RenderPassDepthAttachmentDescriptor::setDepthResolveFilter(MTL::MultisampleDepthResolveFilter depthResolveFilter)
```

Границы Ctags · строки 461–464

```
463 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthResolveFilter_), depthResolveFilter)
```

<a id="sym-1843003"></a>

## MTL::RenderPassStencilAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 467 · function

```
_MTL_INLINE MTL::RenderPassStencilAttachmentDescriptor * MTL::RenderPassStencilAttachmentDescriptor::alloc()
```

Границы Ctags · строки 467–470

```
469 Возвращает NS::Object::alloc<MTL::RenderPassStencilAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPassStencilAttachmentDescriptor))
```

<a id="sym-1843004"></a>

## MTL::RenderPassStencilAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 473 · function

```
_MTL_INLINE MTL::RenderPassStencilAttachmentDescriptor * MTL::RenderPassStencilAttachmentDescriptor::init()
```

Границы Ctags · строки 473–476

```
475 Возвращает NS::Object::init<MTL::RenderPassStencilAttachmentDescriptor>()
```

<a id="sym-1843005"></a>

## MTL::RenderPassStencilAttachmentDescriptor::clearStencil

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 479 · function

```
_MTL_INLINE uint32_t MTL::RenderPassStencilAttachmentDescriptor::clearStencil() const
```

Границы Ctags · строки 479–482

```
481 Возвращает Object::sendMessage<uint32_t>(this, _MTL_PRIVATE_SEL(clearStencil))
```

<a id="sym-1843006"></a>

## MTL::RenderPassStencilAttachmentDescriptor::setClearStencil

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 484 · function

```
_MTL_INLINE void MTL::RenderPassStencilAttachmentDescriptor::setClearStencil(uint32_t clearStencil)
```

Границы Ctags · строки 484–487

```
486 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setClearStencil_), clearStencil)
```

<a id="sym-1843007"></a>

## MTL::RenderPassStencilAttachmentDescriptor::stencilResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 490 · function

```
_MTL_INLINE MTL::MultisampleStencilResolveFilter MTL::RenderPassStencilAttachmentDescriptor::stencilResolveFilter() const
```

Границы Ctags · строки 490–493

```
492 Возвращает Object::sendMessage<MTL::MultisampleStencilResolveFilter>(this, _MTL_PRIVATE_SEL(stencilResolveFilter))
```

<a id="sym-1843008"></a>

## MTL::RenderPassStencilAttachmentDescriptor::setStencilResolveFilter

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 495 · function

```
_MTL_INLINE void MTL::RenderPassStencilAttachmentDescriptor::setStencilResolveFilter(MTL::MultisampleStencilResolveFilter stencilResolveFilter)
```

Границы Ctags · строки 495–498

```
497 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilResolveFilter_), stencilResolveFilter)
```

<a id="sym-1843009"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 501 · function

```
_MTL_INLINE MTL::RenderPassColorAttachmentDescriptorArray * MTL::RenderPassColorAttachmentDescriptorArray::alloc()
```

Границы Ctags · строки 501–504

```
503 Возвращает NS::Object::alloc<MTL::RenderPassColorAttachmentDescriptorArray>(_MTL_PRIVATE_CLS(MTLRenderPassColorAttachmentDescriptorArray))
```

<a id="sym-1843010"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 507 · function

```
_MTL_INLINE MTL::RenderPassColorAttachmentDescriptorArray * MTL::RenderPassColorAttachmentDescriptorArray::init()
```

Границы Ctags · строки 507–510

```
509 Возвращает NS::Object::init<MTL::RenderPassColorAttachmentDescriptorArray>()
```

<a id="sym-1843011"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 513 · function

```
_MTL_INLINE MTL::RenderPassColorAttachmentDescriptor * MTL::RenderPassColorAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

Границы Ctags · строки 513–516

```
515 Возвращает Object::sendMessage<MTL::RenderPassColorAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), attachmentIndex)
```

<a id="sym-1843012"></a>

## MTL::RenderPassColorAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 519 · function

```
_MTL_INLINE void MTL::RenderPassColorAttachmentDescriptorArray::setObject(const MTL::RenderPassColorAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Границы Ctags · строки 519–522

```
521 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attachment, attachmentIndex)
```

<a id="sym-1843013"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 525 · function

```
_MTL_INLINE MTL::RenderPassSampleBufferAttachmentDescriptor * MTL::RenderPassSampleBufferAttachmentDescriptor::alloc()
```

Границы Ctags · строки 525–528

```
527 Возвращает NS::Object::alloc<MTL::RenderPassSampleBufferAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPassSampleBufferAttachmentDescriptor))
```

<a id="sym-1843014"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 531 · function

```
_MTL_INLINE MTL::RenderPassSampleBufferAttachmentDescriptor * MTL::RenderPassSampleBufferAttachmentDescriptor::init()
```

Границы Ctags · строки 531–534

```
533 Возвращает NS::Object::init<MTL::RenderPassSampleBufferAttachmentDescriptor>()
```

<a id="sym-1843015"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::sampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 537 · function

```
_MTL_INLINE MTL::CounterSampleBuffer * MTL::RenderPassSampleBufferAttachmentDescriptor::sampleBuffer() const
```

Границы Ctags · строки 537–540

```
539 Возвращает Object::sendMessage<MTL::CounterSampleBuffer*>(this, _MTL_PRIVATE_SEL(sampleBuffer))
```

<a id="sym-1843016"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 542 · function

```
_MTL_INLINE void MTL::RenderPassSampleBufferAttachmentDescriptor::setSampleBuffer(const MTL::CounterSampleBuffer * sampleBuffer)
```

Границы Ctags · строки 542–545

```
544 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleBuffer_), sampleBuffer)
```

<a id="sym-1843017"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::startOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 548 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::startOfVertexSampleIndex() const
```

Границы Ctags · строки 548–551

```
550 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(startOfVertexSampleIndex))
```

<a id="sym-1843018"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 553 · function

```
_MTL_INLINE void MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfVertexSampleIndex(NS::UInteger startOfVertexSampleIndex)
```

Границы Ctags · строки 553–556

```
555 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStartOfVertexSampleIndex_), startOfVertexSampleIndex)
```

<a id="sym-1843019"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::endOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 559 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::endOfVertexSampleIndex() const
```

Границы Ctags · строки 559–562

```
561 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(endOfVertexSampleIndex))
```

<a id="sym-1843020"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfVertexSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 564 · function

```
_MTL_INLINE void MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfVertexSampleIndex(NS::UInteger endOfVertexSampleIndex)
```

Границы Ctags · строки 564–567

```
566 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setEndOfVertexSampleIndex_), endOfVertexSampleIndex)
```

<a id="sym-1843021"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::startOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 570 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::startOfFragmentSampleIndex() const
```

Границы Ctags · строки 570–573

```
572 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(startOfFragmentSampleIndex))
```

<a id="sym-1843022"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 575 · function

```
_MTL_INLINE void MTL::RenderPassSampleBufferAttachmentDescriptor::setStartOfFragmentSampleIndex(NS::UInteger startOfFragmentSampleIndex)
```

Границы Ctags · строки 575–578

```
577 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStartOfFragmentSampleIndex_), startOfFragmentSampleIndex)
```

<a id="sym-1843023"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::endOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 581 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassSampleBufferAttachmentDescriptor::endOfFragmentSampleIndex() const
```

Границы Ctags · строки 581–584

```
583 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(endOfFragmentSampleIndex))
```

<a id="sym-1843024"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfFragmentSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 586 · function

```
_MTL_INLINE void MTL::RenderPassSampleBufferAttachmentDescriptor::setEndOfFragmentSampleIndex(NS::UInteger endOfFragmentSampleIndex)
```

Границы Ctags · строки 586–589

```
588 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setEndOfFragmentSampleIndex_), endOfFragmentSampleIndex)
```

<a id="sym-1843025"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 592 · function

```
_MTL_INLINE MTL::RenderPassSampleBufferAttachmentDescriptorArray * MTL::RenderPassSampleBufferAttachmentDescriptorArray::alloc()
```

Границы Ctags · строки 592–595

```
594 Возвращает NS::Object::alloc<MTL::RenderPassSampleBufferAttachmentDescriptorArray>(_MTL_PRIVATE_CLS(MTLRenderPassSampleBufferAttachmentDescriptorArray))
```

<a id="sym-1843026"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 598 · function

```
_MTL_INLINE MTL::RenderPassSampleBufferAttachmentDescriptorArray * MTL::RenderPassSampleBufferAttachmentDescriptorArray::init()
```

Границы Ctags · строки 598–601

```
600 Возвращает NS::Object::init<MTL::RenderPassSampleBufferAttachmentDescriptorArray>()
```

<a id="sym-1843027"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 604 · function

```
_MTL_INLINE MTL::RenderPassSampleBufferAttachmentDescriptor * MTL::RenderPassSampleBufferAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

Границы Ctags · строки 604–607

```
606 Возвращает Object::sendMessage<MTL::RenderPassSampleBufferAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), attachmentIndex)
```

<a id="sym-1843028"></a>

## MTL::RenderPassSampleBufferAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 610 · function

```
_MTL_INLINE void MTL::RenderPassSampleBufferAttachmentDescriptorArray::setObject(const MTL::RenderPassSampleBufferAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Границы Ctags · строки 610–613

```
612 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attachment, attachmentIndex)
```

<a id="sym-1843029"></a>

## MTL::RenderPassDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 616 · function

```
_MTL_INLINE MTL::RenderPassDescriptor * MTL::RenderPassDescriptor::alloc()
```

Границы Ctags · строки 616–619

```
618 Возвращает NS::Object::alloc<MTL::RenderPassDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPassDescriptor))
```

<a id="sym-1843030"></a>

## MTL::RenderPassDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 622 · function

```
_MTL_INLINE MTL::RenderPassDescriptor * MTL::RenderPassDescriptor::init()
```

Границы Ctags · строки 622–625

```
624 Возвращает NS::Object::init<MTL::RenderPassDescriptor>()
```

<a id="sym-1843031"></a>

## MTL::RenderPassDescriptor::renderPassDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 628 · function

```
_MTL_INLINE MTL::RenderPassDescriptor * MTL::RenderPassDescriptor::renderPassDescriptor()
```

Границы Ctags · строки 628–631

```
630 Возвращает Object::sendMessage<MTL::RenderPassDescriptor*>(_MTL_PRIVATE_CLS(MTLRenderPassDescriptor), _MTL_PRIVATE_SEL(renderPassDescriptor))
```

<a id="sym-1843032"></a>

## MTL::RenderPassDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 634 · function

```
_MTL_INLINE MTL::RenderPassColorAttachmentDescriptorArray * MTL::RenderPassDescriptor::colorAttachments() const
```

Границы Ctags · строки 634–637

```
636 Возвращает Object::sendMessage<MTL::RenderPassColorAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(colorAttachments))
```

<a id="sym-1843033"></a>

## MTL::RenderPassDescriptor::depthAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 640 · function

```
_MTL_INLINE MTL::RenderPassDepthAttachmentDescriptor * MTL::RenderPassDescriptor::depthAttachment() const
```

Границы Ctags · строки 640–643

```
642 Возвращает Object::sendMessage<MTL::RenderPassDepthAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(depthAttachment))
```

<a id="sym-1843034"></a>

## MTL::RenderPassDescriptor::setDepthAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 645 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setDepthAttachment(const MTL::RenderPassDepthAttachmentDescriptor * depthAttachment)
```

Границы Ctags · строки 645–648

```
647 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthAttachment_), depthAttachment)
```

<a id="sym-1843035"></a>

## MTL::RenderPassDescriptor::stencilAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 651 · function

```
_MTL_INLINE MTL::RenderPassStencilAttachmentDescriptor * MTL::RenderPassDescriptor::stencilAttachment() const
```

Границы Ctags · строки 651–654

```
653 Возвращает Object::sendMessage<MTL::RenderPassStencilAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(stencilAttachment))
```

<a id="sym-1843036"></a>

## MTL::RenderPassDescriptor::setStencilAttachment

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 656 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setStencilAttachment(const MTL::RenderPassStencilAttachmentDescriptor * stencilAttachment)
```

Границы Ctags · строки 656–659

```
658 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilAttachment_), stencilAttachment)
```

<a id="sym-1843037"></a>

## MTL::RenderPassDescriptor::visibilityResultBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 662 · function

```
_MTL_INLINE MTL::Buffer * MTL::RenderPassDescriptor::visibilityResultBuffer() const
```

Границы Ctags · строки 662–665

```
664 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(visibilityResultBuffer))
```

<a id="sym-1843038"></a>

## MTL::RenderPassDescriptor::setVisibilityResultBuffer

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 667 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setVisibilityResultBuffer(const MTL::Buffer * visibilityResultBuffer)
```

Границы Ctags · строки 667–670

```
669 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVisibilityResultBuffer_), visibilityResultBuffer)
```

<a id="sym-1843039"></a>

## MTL::RenderPassDescriptor::renderTargetArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 673 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::renderTargetArrayLength() const
```

Границы Ctags · строки 673–676

```
675 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(renderTargetArrayLength))
```

<a id="sym-1843040"></a>

## MTL::RenderPassDescriptor::setRenderTargetArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 678 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setRenderTargetArrayLength(NS::UInteger renderTargetArrayLength)
```

Границы Ctags · строки 678–681

```
680 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRenderTargetArrayLength_), renderTargetArrayLength)
```

<a id="sym-1843041"></a>

## MTL::RenderPassDescriptor::imageblockSampleLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 684 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::imageblockSampleLength() const
```

Границы Ctags · строки 684–687

```
686 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(imageblockSampleLength))
```

<a id="sym-1843042"></a>

## MTL::RenderPassDescriptor::setImageblockSampleLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 689 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setImageblockSampleLength(NS::UInteger imageblockSampleLength)
```

Границы Ctags · строки 689–692

```
691 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setImageblockSampleLength_), imageblockSampleLength)
```

<a id="sym-1843043"></a>

## MTL::RenderPassDescriptor::threadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 695 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::threadgroupMemoryLength() const
```

Границы Ctags · строки 695–698

```
697 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(threadgroupMemoryLength))
```

<a id="sym-1843044"></a>

## MTL::RenderPassDescriptor::setThreadgroupMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 700 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setThreadgroupMemoryLength(NS::UInteger threadgroupMemoryLength)
```

Границы Ctags · строки 700–703

```
702 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setThreadgroupMemoryLength_), threadgroupMemoryLength)
```

<a id="sym-1843045"></a>

## MTL::RenderPassDescriptor::tileWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 706 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::tileWidth() const
```

Границы Ctags · строки 706–709

```
708 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(tileWidth))
```

<a id="sym-1843046"></a>

## MTL::RenderPassDescriptor::setTileWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 711 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setTileWidth(NS::UInteger tileWidth)
```

Границы Ctags · строки 711–714

```
713 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileWidth_), tileWidth)
```

<a id="sym-1843047"></a>

## MTL::RenderPassDescriptor::tileHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 717 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::tileHeight() const
```

Границы Ctags · строки 717–720

```
719 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(tileHeight))
```

<a id="sym-1843048"></a>

## MTL::RenderPassDescriptor::setTileHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 722 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setTileHeight(NS::UInteger tileHeight)
```

Границы Ctags · строки 722–725

```
724 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileHeight_), tileHeight)
```

<a id="sym-1843049"></a>

## MTL::RenderPassDescriptor::defaultRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 728 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::defaultRasterSampleCount() const
```

Границы Ctags · строки 728–731

```
730 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(defaultRasterSampleCount))
```

<a id="sym-1843050"></a>

## MTL::RenderPassDescriptor::setDefaultRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 733 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setDefaultRasterSampleCount(NS::UInteger defaultRasterSampleCount)
```

Границы Ctags · строки 733–736

```
735 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDefaultRasterSampleCount_), defaultRasterSampleCount)
```

<a id="sym-1843051"></a>

## MTL::RenderPassDescriptor::renderTargetWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 739 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::renderTargetWidth() const
```

Границы Ctags · строки 739–742

```
741 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(renderTargetWidth))
```

<a id="sym-1843052"></a>

## MTL::RenderPassDescriptor::setRenderTargetWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 744 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setRenderTargetWidth(NS::UInteger renderTargetWidth)
```

Границы Ctags · строки 744–747

```
746 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRenderTargetWidth_), renderTargetWidth)
```

<a id="sym-1843053"></a>

## MTL::RenderPassDescriptor::renderTargetHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 750 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::renderTargetHeight() const
```

Границы Ctags · строки 750–753

```
752 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(renderTargetHeight))
```

<a id="sym-1843054"></a>

## MTL::RenderPassDescriptor::setRenderTargetHeight

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 755 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setRenderTargetHeight(NS::UInteger renderTargetHeight)
```

Границы Ctags · строки 755–758

```
757 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRenderTargetHeight_), renderTargetHeight)
```

<a id="sym-1843055"></a>

## MTL::RenderPassDescriptor::setSamplePositions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 761 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setSamplePositions(const MTL::SamplePosition * positions,NS::UInteger count)
```

Границы Ctags · строки 761–764

```
763 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSamplePositions_count_), positions, count)
```

<a id="sym-1843056"></a>

## MTL::RenderPassDescriptor::getSamplePositions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 767 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPassDescriptor::getSamplePositions(MTL::SamplePosition * positions,NS::UInteger count)
```

Границы Ctags · строки 767–770

```
769 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(getSamplePositions_count_), positions, count)
```

<a id="sym-1843057"></a>

## MTL::RenderPassDescriptor::rasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 773 · function

```
_MTL_INLINE MTL::RasterizationRateMap * MTL::RenderPassDescriptor::rasterizationRateMap() const
```

Границы Ctags · строки 773–776

```
775 Возвращает Object::sendMessage<MTL::RasterizationRateMap*>(this, _MTL_PRIVATE_SEL(rasterizationRateMap))
```

<a id="sym-1843058"></a>

## MTL::RenderPassDescriptor::setRasterizationRateMap

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 778 · function

```
_MTL_INLINE void MTL::RenderPassDescriptor::setRasterizationRateMap(const MTL::RasterizationRateMap * rasterizationRateMap)
```

Границы Ctags · строки 778–781

```
780 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRasterizationRateMap_), rasterizationRateMap)
```

<a id="sym-1843059"></a>

## MTL::RenderPassDescriptor::sampleBufferAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPass.hpp, строка 784 · function

```
_MTL_INLINE MTL::RenderPassSampleBufferAttachmentDescriptorArray * MTL::RenderPassDescriptor::sampleBufferAttachments() const
```

Границы Ctags · строки 784–787

```
786 Возвращает Object::sendMessage<MTL::RenderPassSampleBufferAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(sampleBufferAttachments))
```

<a id="sym-1843060"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 37 · function

```
MTL::_MTL_ENUM(NS::UInteger,BlendFactor)
```

AST с фрагментами · строки 37–57

```
38 Операция — BlendFactorZero = 0, BlendFactorOne = 1, BlendFactorSourceColor = 2, BlendFactorOneMinusSourceColor = 3, BlendFactorSourceAlpha = 4, BlendFactorOneMinusSourceAlpha = 5, BlendFactorDestinationColor = 6, BlendFactorOneMinusDestinationColor = 7, BlendFactorDestinationAlpha = 8, BlendFactorOneMinusDestinationAlpha = 9, BlendFactorSourceAlphaSaturated = 10, BlendFactorBlendColor = 11, BlendFactorOneMinusBlendColor = 12, BlendFactorBlendAlpha = 13, BlendFactorOneMinusBlendAlpha = 14, BlendFactorSource1Color = 15, BlendFactorOneMinusSource1Color = 16, BlendFactorSource1Alpha = 17, BlendFactorOneMinusSource1Alpha = 18
```

<a id="sym-1843061"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 59 · function

```
MTL::_MTL_ENUM(NS::UInteger,BlendOperation)
```

AST с фрагментами · строки 59–65

```
60 Операция — BlendOperationAdd = 0, BlendOperationSubtract = 1, BlendOperationReverseSubtract = 2, BlendOperationMin = 3, BlendOperationMax = 4
```

<a id="sym-1843062"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 67 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,ColorWriteMask)
```

AST с фрагментами · строки 67–74

```
68 Операция — ColorWriteMaskNone = 0, ColorWriteMaskRed = 8, ColorWriteMaskGreen = 4, ColorWriteMaskBlue = 2, ColorWriteMaskAlpha = 1, ColorWriteMaskAll = 15
```

<a id="sym-1843063"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 76 · function

```
MTL::_MTL_ENUM(NS::UInteger,PrimitiveTopologyClass)
```

AST с фрагментами · строки 76–81

```
77 Операция — PrimitiveTopologyClassUnspecified = 0, PrimitiveTopologyClassPoint = 1, PrimitiveTopologyClassLine = 2, PrimitiveTopologyClassTriangle = 3
```

<a id="sym-1843064"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 83 · function

```
MTL::_MTL_ENUM(NS::UInteger,TessellationPartitionMode)
```

AST с фрагментами · строки 83–88

```
84 Операция — TessellationPartitionModePow2 = 0, TessellationPartitionModeInteger = 1, TessellationPartitionModeFractionalOdd = 2, TessellationPartitionModeFractionalEven = 3
```

<a id="sym-1843065"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 90 · function

```
MTL::_MTL_ENUM(NS::UInteger,TessellationFactorStepFunction)
```

AST с фрагментами · строки 90–95

```
91 Операция — TessellationFactorStepFunctionConstant = 0, TessellationFactorStepFunctionPerPatch = 1, TessellationFactorStepFunctionPerInstance = 2, TessellationFactorStepFunctionPerPatchAndPerInstance = 3
```

<a id="sym-1843066"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 97 · function

```
MTL::_MTL_ENUM(NS::UInteger,TessellationFactorFormat)
```

AST с фрагментами · строки 97–99

```
98 Фрагмент с неоднозначным синтаксисом — TessellationFactorFormatHalf = 0,
```

<a id="sym-1843067"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 101 · function

```
MTL::_MTL_ENUM(NS::UInteger,TessellationControlPointIndexType)
```

AST с фрагментами · строки 101–105

```
102 Операция — TessellationControlPointIndexTypeNone = 0, TessellationControlPointIndexTypeUInt16 = 1, TessellationControlPointIndexTypeUInt32 = 2
```

<a id="sym-1843068"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 110 · prototype

```
class:RenderPipelineColorAttachmentDescriptor * MTL::RenderPipelineColorAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843284)

<a id="sym-1843069"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 112 · prototype

```
class:RenderPipelineColorAttachmentDescriptor * MTL::RenderPipelineColorAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843285)

<a id="sym-1843070"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 114 · prototype

```
MTL::PixelFormat MTL::RenderPipelineColorAttachmentDescriptor::pixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843071"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 115 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setPixelFormat(MTL::PixelFormat pixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843072"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::blendingEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 117 · prototype

```
bool MTL::RenderPipelineColorAttachmentDescriptor::blendingEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843073"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setBlendingEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 118 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setBlendingEnabled(bool blendingEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843074"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::sourceRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 120 · prototype

```
MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::sourceRGBBlendFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843075"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setSourceRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 121 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setSourceRGBBlendFactor(MTL::BlendFactor sourceRGBBlendFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843076"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::destinationRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 123 · prototype

```
MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::destinationRGBBlendFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843077"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setDestinationRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 124 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setDestinationRGBBlendFactor(MTL::BlendFactor destinationRGBBlendFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843078"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::rgbBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 126 · prototype

```
MTL::BlendOperation MTL::RenderPipelineColorAttachmentDescriptor::rgbBlendOperation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843079"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setRgbBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 127 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setRgbBlendOperation(MTL::BlendOperation rgbBlendOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843080"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::sourceAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 129 · prototype

```
MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::sourceAlphaBlendFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843081"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setSourceAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 130 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setSourceAlphaBlendFactor(MTL::BlendFactor sourceAlphaBlendFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843082"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::destinationAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 132 · prototype

```
MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::destinationAlphaBlendFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843083"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setDestinationAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 133 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setDestinationAlphaBlendFactor(MTL::BlendFactor destinationAlphaBlendFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843084"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::alphaBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 135 · prototype

```
MTL::BlendOperation MTL::RenderPipelineColorAttachmentDescriptor::alphaBlendOperation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843085"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setAlphaBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 136 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setAlphaBlendOperation(MTL::BlendOperation alphaBlendOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843086"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::writeMask

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 138 · prototype

```
MTL::ColorWriteMask MTL::RenderPipelineColorAttachmentDescriptor::writeMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843087"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setWriteMask

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 139 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptor::setWriteMask(MTL::ColorWriteMask writeMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843088"></a>

## MTL::RenderPipelineReflection::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 145 · prototype

```
class:RenderPipelineReflection * MTL::RenderPipelineReflection::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843304)

<a id="sym-1843089"></a>

## MTL::RenderPipelineReflection::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 147 · prototype

```
class:RenderPipelineReflection * MTL::RenderPipelineReflection::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843305)

<a id="sym-1843090"></a>

## MTL::RenderPipelineReflection::vertexBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 149 · prototype

```
NS::Array * MTL::RenderPipelineReflection::vertexBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843091"></a>

## MTL::RenderPipelineReflection::fragmentBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 151 · prototype

```
NS::Array * MTL::RenderPipelineReflection::fragmentBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843092"></a>

## MTL::RenderPipelineReflection::tileBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 153 · prototype

```
NS::Array * MTL::RenderPipelineReflection::tileBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843093"></a>

## MTL::RenderPipelineReflection::objectBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 155 · prototype

```
NS::Array * MTL::RenderPipelineReflection::objectBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843094"></a>

## MTL::RenderPipelineReflection::meshBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 157 · prototype

```
NS::Array * MTL::RenderPipelineReflection::meshBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843095"></a>

## MTL::RenderPipelineReflection::vertexArguments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 159 · prototype

```
NS::Array * MTL::RenderPipelineReflection::vertexArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843096"></a>

## MTL::RenderPipelineReflection::fragmentArguments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 161 · prototype

```
NS::Array * MTL::RenderPipelineReflection::fragmentArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843097"></a>

## MTL::RenderPipelineReflection::tileArguments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 163 · prototype

```
NS::Array * MTL::RenderPipelineReflection::tileArguments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843098"></a>

## MTL::RenderPipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 169 · prototype

```
class:RenderPipelineDescriptor * MTL::RenderPipelineDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843314)

<a id="sym-1843099"></a>

## MTL::RenderPipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 171 · prototype

```
class:RenderPipelineDescriptor * MTL::RenderPipelineDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843315)

<a id="sym-1843100"></a>

## MTL::RenderPipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 173 · prototype

```
NS::String * MTL::RenderPipelineDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843101"></a>

## MTL::RenderPipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 174 · prototype

```
void MTL::RenderPipelineDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843102"></a>

## MTL::RenderPipelineDescriptor::vertexFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 176 · prototype

```
class:Function * MTL::RenderPipelineDescriptor::vertexFunction() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843318)

<a id="sym-1843103"></a>

## MTL::RenderPipelineDescriptor::setVertexFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 177 · prototype

```
void MTL::RenderPipelineDescriptor::setVertexFunction(const class Function * vertexFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843104"></a>

## MTL::RenderPipelineDescriptor::fragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 179 · prototype

```
class:Function * MTL::RenderPipelineDescriptor::fragmentFunction() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843320)

<a id="sym-1843105"></a>

## MTL::RenderPipelineDescriptor::setFragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 180 · prototype

```
void MTL::RenderPipelineDescriptor::setFragmentFunction(const class Function * fragmentFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843106"></a>

## MTL::RenderPipelineDescriptor::vertexDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 182 · prototype

```
class:VertexDescriptor * MTL::RenderPipelineDescriptor::vertexDescriptor() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843322)

<a id="sym-1843107"></a>

## MTL::RenderPipelineDescriptor::setVertexDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 183 · prototype

```
void MTL::RenderPipelineDescriptor::setVertexDescriptor(const class VertexDescriptor * vertexDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843108"></a>

## MTL::RenderPipelineDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 185 · prototype

```
NS::UInteger MTL::RenderPipelineDescriptor::sampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843109"></a>

## MTL::RenderPipelineDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 186 · prototype

```
void MTL::RenderPipelineDescriptor::setSampleCount(NS::UInteger sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843110"></a>

## MTL::RenderPipelineDescriptor::rasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 188 · prototype

```
NS::UInteger MTL::RenderPipelineDescriptor::rasterSampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843111"></a>

## MTL::RenderPipelineDescriptor::setRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 189 · prototype

```
void MTL::RenderPipelineDescriptor::setRasterSampleCount(NS::UInteger rasterSampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843112"></a>

## MTL::RenderPipelineDescriptor::alphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 191 · prototype

```
bool MTL::RenderPipelineDescriptor::alphaToCoverageEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843113"></a>

## MTL::RenderPipelineDescriptor::setAlphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 192 · prototype

```
void MTL::RenderPipelineDescriptor::setAlphaToCoverageEnabled(bool alphaToCoverageEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843114"></a>

## MTL::RenderPipelineDescriptor::alphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 194 · prototype

```
bool MTL::RenderPipelineDescriptor::alphaToOneEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843115"></a>

## MTL::RenderPipelineDescriptor::setAlphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 195 · prototype

```
void MTL::RenderPipelineDescriptor::setAlphaToOneEnabled(bool alphaToOneEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843116"></a>

## MTL::RenderPipelineDescriptor::rasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 197 · prototype

```
bool MTL::RenderPipelineDescriptor::rasterizationEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843117"></a>

## MTL::RenderPipelineDescriptor::setRasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 198 · prototype

```
void MTL::RenderPipelineDescriptor::setRasterizationEnabled(bool rasterizationEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843118"></a>

## MTL::RenderPipelineDescriptor::maxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 200 · prototype

```
NS::UInteger MTL::RenderPipelineDescriptor::maxVertexAmplificationCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843119"></a>

## MTL::RenderPipelineDescriptor::setMaxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 201 · prototype

```
void MTL::RenderPipelineDescriptor::setMaxVertexAmplificationCount(NS::UInteger maxVertexAmplificationCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843120"></a>

## MTL::RenderPipelineDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 203 · prototype

```
class:RenderPipelineColorAttachmentDescriptorArray * MTL::RenderPipelineDescriptor::colorAttachments() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843336)

<a id="sym-1843121"></a>

## MTL::RenderPipelineDescriptor::depthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 205 · prototype

```
MTL::PixelFormat MTL::RenderPipelineDescriptor::depthAttachmentPixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843122"></a>

## MTL::RenderPipelineDescriptor::setDepthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 206 · prototype

```
void MTL::RenderPipelineDescriptor::setDepthAttachmentPixelFormat(MTL::PixelFormat depthAttachmentPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843123"></a>

## MTL::RenderPipelineDescriptor::stencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 208 · prototype

```
MTL::PixelFormat MTL::RenderPipelineDescriptor::stencilAttachmentPixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843124"></a>

## MTL::RenderPipelineDescriptor::setStencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 209 · prototype

```
void MTL::RenderPipelineDescriptor::setStencilAttachmentPixelFormat(MTL::PixelFormat stencilAttachmentPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843125"></a>

## MTL::RenderPipelineDescriptor::inputPrimitiveTopology

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 211 · prototype

```
MTL::PrimitiveTopologyClass MTL::RenderPipelineDescriptor::inputPrimitiveTopology() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843126"></a>

## MTL::RenderPipelineDescriptor::setInputPrimitiveTopology

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 212 · prototype

```
void MTL::RenderPipelineDescriptor::setInputPrimitiveTopology(MTL::PrimitiveTopologyClass inputPrimitiveTopology)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843127"></a>

## MTL::RenderPipelineDescriptor::tessellationPartitionMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 214 · prototype

```
MTL::TessellationPartitionMode MTL::RenderPipelineDescriptor::tessellationPartitionMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843128"></a>

## MTL::RenderPipelineDescriptor::setTessellationPartitionMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 215 · prototype

```
void MTL::RenderPipelineDescriptor::setTessellationPartitionMode(MTL::TessellationPartitionMode tessellationPartitionMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843129"></a>

## MTL::RenderPipelineDescriptor::maxTessellationFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 217 · prototype

```
NS::UInteger MTL::RenderPipelineDescriptor::maxTessellationFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843130"></a>

## MTL::RenderPipelineDescriptor::setMaxTessellationFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 218 · prototype

```
void MTL::RenderPipelineDescriptor::setMaxTessellationFactor(NS::UInteger maxTessellationFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843131"></a>

## MTL::RenderPipelineDescriptor::tessellationFactorScaleEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 220 · prototype

```
bool MTL::RenderPipelineDescriptor::tessellationFactorScaleEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843132"></a>

## MTL::RenderPipelineDescriptor::setTessellationFactorScaleEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 221 · prototype

```
void MTL::RenderPipelineDescriptor::setTessellationFactorScaleEnabled(bool tessellationFactorScaleEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843133"></a>

## MTL::RenderPipelineDescriptor::tessellationFactorFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 223 · prototype

```
MTL::TessellationFactorFormat MTL::RenderPipelineDescriptor::tessellationFactorFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843134"></a>

## MTL::RenderPipelineDescriptor::setTessellationFactorFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 224 · prototype

```
void MTL::RenderPipelineDescriptor::setTessellationFactorFormat(MTL::TessellationFactorFormat tessellationFactorFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843135"></a>

## MTL::RenderPipelineDescriptor::tessellationControlPointIndexType

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 226 · prototype

```
MTL::TessellationControlPointIndexType MTL::RenderPipelineDescriptor::tessellationControlPointIndexType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843136"></a>

## MTL::RenderPipelineDescriptor::setTessellationControlPointIndexType

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 227 · prototype

```
void MTL::RenderPipelineDescriptor::setTessellationControlPointIndexType(MTL::TessellationControlPointIndexType tessellationControlPointIndexType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843137"></a>

## MTL::RenderPipelineDescriptor::tessellationFactorStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 229 · prototype

```
MTL::TessellationFactorStepFunction MTL::RenderPipelineDescriptor::tessellationFactorStepFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843138"></a>

## MTL::RenderPipelineDescriptor::setTessellationFactorStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 230 · prototype

```
void MTL::RenderPipelineDescriptor::setTessellationFactorStepFunction(MTL::TessellationFactorStepFunction tessellationFactorStepFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843139"></a>

## MTL::RenderPipelineDescriptor::tessellationOutputWindingOrder

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 232 · prototype

```
MTL::Winding MTL::RenderPipelineDescriptor::tessellationOutputWindingOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843140"></a>

## MTL::RenderPipelineDescriptor::setTessellationOutputWindingOrder

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 233 · prototype

```
void MTL::RenderPipelineDescriptor::setTessellationOutputWindingOrder(MTL::Winding tessellationOutputWindingOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843141"></a>

## MTL::RenderPipelineDescriptor::vertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 235 · prototype

```
class:PipelineBufferDescriptorArray * MTL::RenderPipelineDescriptor::vertexBuffers() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843357)

<a id="sym-1843142"></a>

## MTL::RenderPipelineDescriptor::fragmentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 237 · prototype

```
class:PipelineBufferDescriptorArray * MTL::RenderPipelineDescriptor::fragmentBuffers() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843358)

<a id="sym-1843143"></a>

## MTL::RenderPipelineDescriptor::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 239 · prototype

```
bool MTL::RenderPipelineDescriptor::supportIndirectCommandBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843144"></a>

## MTL::RenderPipelineDescriptor::setSupportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 240 · prototype

```
void MTL::RenderPipelineDescriptor::setSupportIndirectCommandBuffers(bool supportIndirectCommandBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843145"></a>

## MTL::RenderPipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 242 · prototype

```
NS::Array * MTL::RenderPipelineDescriptor::binaryArchives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843146"></a>

## MTL::RenderPipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 243 · prototype

```
void MTL::RenderPipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843147"></a>

## MTL::RenderPipelineDescriptor::vertexPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 245 · prototype

```
NS::Array * MTL::RenderPipelineDescriptor::vertexPreloadedLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843148"></a>

## MTL::RenderPipelineDescriptor::setVertexPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 246 · prototype

```
void MTL::RenderPipelineDescriptor::setVertexPreloadedLibraries(const NS::Array * vertexPreloadedLibraries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843149"></a>

## MTL::RenderPipelineDescriptor::fragmentPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 248 · prototype

```
NS::Array * MTL::RenderPipelineDescriptor::fragmentPreloadedLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843150"></a>

## MTL::RenderPipelineDescriptor::setFragmentPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 249 · prototype

```
void MTL::RenderPipelineDescriptor::setFragmentPreloadedLibraries(const NS::Array * fragmentPreloadedLibraries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843151"></a>

## MTL::RenderPipelineDescriptor::vertexLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 251 · prototype

```
class:LinkedFunctions * MTL::RenderPipelineDescriptor::vertexLinkedFunctions() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843367)

<a id="sym-1843152"></a>

## MTL::RenderPipelineDescriptor::setVertexLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 252 · prototype

```
void MTL::RenderPipelineDescriptor::setVertexLinkedFunctions(const class LinkedFunctions * vertexLinkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843153"></a>

## MTL::RenderPipelineDescriptor::fragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 254 · prototype

```
class:LinkedFunctions * MTL::RenderPipelineDescriptor::fragmentLinkedFunctions() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843369)

<a id="sym-1843154"></a>

## MTL::RenderPipelineDescriptor::setFragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 255 · prototype

```
void MTL::RenderPipelineDescriptor::setFragmentLinkedFunctions(const class LinkedFunctions * fragmentLinkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843155"></a>

## MTL::RenderPipelineDescriptor::supportAddingVertexBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 257 · prototype

```
bool MTL::RenderPipelineDescriptor::supportAddingVertexBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843156"></a>

## MTL::RenderPipelineDescriptor::setSupportAddingVertexBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 258 · prototype

```
void MTL::RenderPipelineDescriptor::setSupportAddingVertexBinaryFunctions(bool supportAddingVertexBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843157"></a>

## MTL::RenderPipelineDescriptor::supportAddingFragmentBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 260 · prototype

```
bool MTL::RenderPipelineDescriptor::supportAddingFragmentBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843158"></a>

## MTL::RenderPipelineDescriptor::setSupportAddingFragmentBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 261 · prototype

```
void MTL::RenderPipelineDescriptor::setSupportAddingFragmentBinaryFunctions(bool supportAddingFragmentBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843159"></a>

## MTL::RenderPipelineDescriptor::maxVertexCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 263 · prototype

```
NS::UInteger MTL::RenderPipelineDescriptor::maxVertexCallStackDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843160"></a>

## MTL::RenderPipelineDescriptor::setMaxVertexCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 264 · prototype

```
void MTL::RenderPipelineDescriptor::setMaxVertexCallStackDepth(NS::UInteger maxVertexCallStackDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843161"></a>

## MTL::RenderPipelineDescriptor::maxFragmentCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 266 · prototype

```
NS::UInteger MTL::RenderPipelineDescriptor::maxFragmentCallStackDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843162"></a>

## MTL::RenderPipelineDescriptor::setMaxFragmentCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 267 · prototype

```
void MTL::RenderPipelineDescriptor::setMaxFragmentCallStackDepth(NS::UInteger maxFragmentCallStackDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843163"></a>

## MTL::RenderPipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 269 · prototype

```
void MTL::RenderPipelineDescriptor::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843164"></a>

## MTL::RenderPipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 271 · prototype

```
MTL::ShaderValidation MTL::RenderPipelineDescriptor::shaderValidation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843165"></a>

## MTL::RenderPipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 272 · prototype

```
void MTL::RenderPipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843166"></a>

## MTL::RenderPipelineFunctionsDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 278 · prototype

```
class:RenderPipelineFunctionsDescriptor * MTL::RenderPipelineFunctionsDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843382)

<a id="sym-1843167"></a>

## MTL::RenderPipelineFunctionsDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 280 · prototype

```
class:RenderPipelineFunctionsDescriptor * MTL::RenderPipelineFunctionsDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843383)

<a id="sym-1843168"></a>

## MTL::RenderPipelineFunctionsDescriptor::vertexAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 282 · prototype

```
NS::Array * MTL::RenderPipelineFunctionsDescriptor::vertexAdditionalBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843169"></a>

## MTL::RenderPipelineFunctionsDescriptor::setVertexAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 283 · prototype

```
void MTL::RenderPipelineFunctionsDescriptor::setVertexAdditionalBinaryFunctions(const NS::Array * vertexAdditionalBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843170"></a>

## MTL::RenderPipelineFunctionsDescriptor::fragmentAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 285 · prototype

```
NS::Array * MTL::RenderPipelineFunctionsDescriptor::fragmentAdditionalBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843171"></a>

## MTL::RenderPipelineFunctionsDescriptor::setFragmentAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 286 · prototype

```
void MTL::RenderPipelineFunctionsDescriptor::setFragmentAdditionalBinaryFunctions(const NS::Array * fragmentAdditionalBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843172"></a>

## MTL::RenderPipelineFunctionsDescriptor::tileAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 288 · prototype

```
NS::Array * MTL::RenderPipelineFunctionsDescriptor::tileAdditionalBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843173"></a>

## MTL::RenderPipelineFunctionsDescriptor::setTileAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 289 · prototype

```
void MTL::RenderPipelineFunctionsDescriptor::setTileAdditionalBinaryFunctions(const NS::Array * tileAdditionalBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843174"></a>

## MTL::RenderPipelineState::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 295 · prototype

```
NS::String * MTL::RenderPipelineState::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843175"></a>

## MTL::RenderPipelineState::device

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 297 · prototype

```
class:Device * MTL::RenderPipelineState::device() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843391)

<a id="sym-1843176"></a>

## MTL::RenderPipelineState::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 299 · prototype

```
NS::UInteger MTL::RenderPipelineState::maxTotalThreadsPerThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843177"></a>

## MTL::RenderPipelineState::threadgroupSizeMatchesTileSize

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 301 · prototype

```
bool MTL::RenderPipelineState::threadgroupSizeMatchesTileSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843178"></a>

## MTL::RenderPipelineState::imageblockSampleLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 303 · prototype

```
NS::UInteger MTL::RenderPipelineState::imageblockSampleLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843179"></a>

## MTL::RenderPipelineState::imageblockMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 305 · prototype

```
NS::UInteger MTL::RenderPipelineState::imageblockMemoryLength(MTL::Size imageblockDimensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843180"></a>

## MTL::RenderPipelineState::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 307 · prototype

```
bool MTL::RenderPipelineState::supportIndirectCommandBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843181"></a>

## MTL::RenderPipelineState::maxTotalThreadsPerObjectThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 309 · prototype

```
NS::UInteger MTL::RenderPipelineState::maxTotalThreadsPerObjectThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843182"></a>

## MTL::RenderPipelineState::maxTotalThreadsPerMeshThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 311 · prototype

```
NS::UInteger MTL::RenderPipelineState::maxTotalThreadsPerMeshThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843183"></a>

## MTL::RenderPipelineState::objectThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 313 · prototype

```
NS::UInteger MTL::RenderPipelineState::objectThreadExecutionWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843184"></a>

## MTL::RenderPipelineState::meshThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 315 · prototype

```
NS::UInteger MTL::RenderPipelineState::meshThreadExecutionWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843185"></a>

## MTL::RenderPipelineState::maxTotalThreadgroupsPerMeshGrid

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 317 · prototype

```
NS::UInteger MTL::RenderPipelineState::maxTotalThreadgroupsPerMeshGrid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843186"></a>

## MTL::RenderPipelineState::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 319 · prototype

```
MTL::ResourceID MTL::RenderPipelineState::gpuResourceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843187"></a>

## MTL::RenderPipelineState::functionHandle

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 321 · prototype

```
class:FunctionHandle * MTL::RenderPipelineState::functionHandle(const class Function * function,MTL::RenderStages stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843188"></a>

## MTL::RenderPipelineState::newVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 323 · prototype

```
class:VisibleFunctionTable * MTL::RenderPipelineState::newVisibleFunctionTable(const class VisibleFunctionTableDescriptor * descriptor,MTL::RenderStages stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843189"></a>

## MTL::RenderPipelineState::newIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 325 · prototype

```
class:IntersectionFunctionTable * MTL::RenderPipelineState::newIntersectionFunctionTable(const class IntersectionFunctionTableDescriptor * descriptor,MTL::RenderStages stage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843190"></a>

## MTL::RenderPipelineState::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 327 · prototype

```
class:RenderPipelineState * MTL::RenderPipelineState::newRenderPipelineState(const class RenderPipelineFunctionsDescriptor * additionalBinaryFunctions,NS::Error ** error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843191"></a>

## MTL::RenderPipelineState::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 329 · prototype

```
MTL::ShaderValidation MTL::RenderPipelineState::shaderValidation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843192"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 335 · prototype

```
class:RenderPipelineColorAttachmentDescriptorArray * MTL::RenderPipelineColorAttachmentDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843408)

<a id="sym-1843193"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 337 · prototype

```
class:RenderPipelineColorAttachmentDescriptorArray * MTL::RenderPipelineColorAttachmentDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843409)

<a id="sym-1843194"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 339 · prototype

```
class:RenderPipelineColorAttachmentDescriptor * MTL::RenderPipelineColorAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843410)

<a id="sym-1843195"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 341 · prototype

```
void MTL::RenderPipelineColorAttachmentDescriptorArray::setObject(const class RenderPipelineColorAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843196"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 347 · prototype

```
class:TileRenderPipelineColorAttachmentDescriptor * MTL::TileRenderPipelineColorAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843412)

<a id="sym-1843197"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 349 · prototype

```
class:TileRenderPipelineColorAttachmentDescriptor * MTL::TileRenderPipelineColorAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843413)

<a id="sym-1843198"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 351 · prototype

```
MTL::PixelFormat MTL::TileRenderPipelineColorAttachmentDescriptor::pixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843199"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::setPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 352 · prototype

```
void MTL::TileRenderPipelineColorAttachmentDescriptor::setPixelFormat(MTL::PixelFormat pixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843200"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 358 · prototype

```
class:TileRenderPipelineColorAttachmentDescriptorArray * MTL::TileRenderPipelineColorAttachmentDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843416)

<a id="sym-1843201"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 360 · prototype

```
class:TileRenderPipelineColorAttachmentDescriptorArray * MTL::TileRenderPipelineColorAttachmentDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843417)

<a id="sym-1843202"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 362 · prototype

```
class:TileRenderPipelineColorAttachmentDescriptor * MTL::TileRenderPipelineColorAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843418)

<a id="sym-1843203"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 364 · prototype

```
void MTL::TileRenderPipelineColorAttachmentDescriptorArray::setObject(const class TileRenderPipelineColorAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843204"></a>

## MTL::TileRenderPipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 370 · prototype

```
class:TileRenderPipelineDescriptor * MTL::TileRenderPipelineDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843420)

<a id="sym-1843205"></a>

## MTL::TileRenderPipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 372 · prototype

```
class:TileRenderPipelineDescriptor * MTL::TileRenderPipelineDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843421)

<a id="sym-1843206"></a>

## MTL::TileRenderPipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 374 · prototype

```
NS::String * MTL::TileRenderPipelineDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843207"></a>

## MTL::TileRenderPipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 375 · prototype

```
void MTL::TileRenderPipelineDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843208"></a>

## MTL::TileRenderPipelineDescriptor::tileFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 377 · prototype

```
class:Function * MTL::TileRenderPipelineDescriptor::tileFunction() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843424)

<a id="sym-1843209"></a>

## MTL::TileRenderPipelineDescriptor::setTileFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 378 · prototype

```
void MTL::TileRenderPipelineDescriptor::setTileFunction(const class Function * tileFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843210"></a>

## MTL::TileRenderPipelineDescriptor::rasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 380 · prototype

```
NS::UInteger MTL::TileRenderPipelineDescriptor::rasterSampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843211"></a>

## MTL::TileRenderPipelineDescriptor::setRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 381 · prototype

```
void MTL::TileRenderPipelineDescriptor::setRasterSampleCount(NS::UInteger rasterSampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843212"></a>

## MTL::TileRenderPipelineDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 383 · prototype

```
class:TileRenderPipelineColorAttachmentDescriptorArray * MTL::TileRenderPipelineDescriptor::colorAttachments() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843428)

<a id="sym-1843213"></a>

## MTL::TileRenderPipelineDescriptor::threadgroupSizeMatchesTileSize

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 385 · prototype

```
bool MTL::TileRenderPipelineDescriptor::threadgroupSizeMatchesTileSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843214"></a>

## MTL::TileRenderPipelineDescriptor::setThreadgroupSizeMatchesTileSize

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 386 · prototype

```
void MTL::TileRenderPipelineDescriptor::setThreadgroupSizeMatchesTileSize(bool threadgroupSizeMatchesTileSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843215"></a>

## MTL::TileRenderPipelineDescriptor::tileBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 388 · prototype

```
class:PipelineBufferDescriptorArray * MTL::TileRenderPipelineDescriptor::tileBuffers() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843431)

<a id="sym-1843216"></a>

## MTL::TileRenderPipelineDescriptor::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 390 · prototype

```
NS::UInteger MTL::TileRenderPipelineDescriptor::maxTotalThreadsPerThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843217"></a>

## MTL::TileRenderPipelineDescriptor::setMaxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 391 · prototype

```
void MTL::TileRenderPipelineDescriptor::setMaxTotalThreadsPerThreadgroup(NS::UInteger maxTotalThreadsPerThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843218"></a>

## MTL::TileRenderPipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 393 · prototype

```
NS::Array * MTL::TileRenderPipelineDescriptor::binaryArchives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843219"></a>

## MTL::TileRenderPipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 394 · prototype

```
void MTL::TileRenderPipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843220"></a>

## MTL::TileRenderPipelineDescriptor::preloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 396 · prototype

```
NS::Array * MTL::TileRenderPipelineDescriptor::preloadedLibraries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843221"></a>

## MTL::TileRenderPipelineDescriptor::setPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 397 · prototype

```
void MTL::TileRenderPipelineDescriptor::setPreloadedLibraries(const NS::Array * preloadedLibraries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843222"></a>

## MTL::TileRenderPipelineDescriptor::linkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 399 · prototype

```
class:LinkedFunctions * MTL::TileRenderPipelineDescriptor::linkedFunctions() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843438)

<a id="sym-1843223"></a>

## MTL::TileRenderPipelineDescriptor::setLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 400 · prototype

```
void MTL::TileRenderPipelineDescriptor::setLinkedFunctions(const class LinkedFunctions * linkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843224"></a>

## MTL::TileRenderPipelineDescriptor::supportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 402 · prototype

```
bool MTL::TileRenderPipelineDescriptor::supportAddingBinaryFunctions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843225"></a>

## MTL::TileRenderPipelineDescriptor::setSupportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 403 · prototype

```
void MTL::TileRenderPipelineDescriptor::setSupportAddingBinaryFunctions(bool supportAddingBinaryFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843226"></a>

## MTL::TileRenderPipelineDescriptor::maxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 405 · prototype

```
NS::UInteger MTL::TileRenderPipelineDescriptor::maxCallStackDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843227"></a>

## MTL::TileRenderPipelineDescriptor::setMaxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 406 · prototype

```
void MTL::TileRenderPipelineDescriptor::setMaxCallStackDepth(NS::UInteger maxCallStackDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843228"></a>

## MTL::TileRenderPipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 408 · prototype

```
void MTL::TileRenderPipelineDescriptor::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843229"></a>

## MTL::TileRenderPipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 410 · prototype

```
MTL::ShaderValidation MTL::TileRenderPipelineDescriptor::shaderValidation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843230"></a>

## MTL::TileRenderPipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 411 · prototype

```
void MTL::TileRenderPipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843231"></a>

## MTL::MeshRenderPipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 417 · prototype

```
class:MeshRenderPipelineDescriptor * MTL::MeshRenderPipelineDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843447)

<a id="sym-1843232"></a>

## MTL::MeshRenderPipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 419 · prototype

```
class:MeshRenderPipelineDescriptor * MTL::MeshRenderPipelineDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843448)

<a id="sym-1843233"></a>

## MTL::MeshRenderPipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 421 · prototype

```
NS::String * MTL::MeshRenderPipelineDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843234"></a>

## MTL::MeshRenderPipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 422 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843235"></a>

## MTL::MeshRenderPipelineDescriptor::objectFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 424 · prototype

```
class:Function * MTL::MeshRenderPipelineDescriptor::objectFunction() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843451)

<a id="sym-1843236"></a>

## MTL::MeshRenderPipelineDescriptor::setObjectFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 425 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setObjectFunction(const class Function * objectFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843237"></a>

## MTL::MeshRenderPipelineDescriptor::meshFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 427 · prototype

```
class:Function * MTL::MeshRenderPipelineDescriptor::meshFunction() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843453)

<a id="sym-1843238"></a>

## MTL::MeshRenderPipelineDescriptor::setMeshFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 428 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMeshFunction(const class Function * meshFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843239"></a>

## MTL::MeshRenderPipelineDescriptor::fragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 430 · prototype

```
class:Function * MTL::MeshRenderPipelineDescriptor::fragmentFunction() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843455)

<a id="sym-1843240"></a>

## MTL::MeshRenderPipelineDescriptor::setFragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 431 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setFragmentFunction(const class Function * fragmentFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843241"></a>

## MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerObjectThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 433 · prototype

```
NS::UInteger MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerObjectThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843242"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerObjectThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 434 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerObjectThreadgroup(NS::UInteger maxTotalThreadsPerObjectThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843243"></a>

## MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerMeshThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 436 · prototype

```
NS::UInteger MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerMeshThreadgroup() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843244"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerMeshThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 437 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerMeshThreadgroup(NS::UInteger maxTotalThreadsPerMeshThreadgroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843245"></a>

## MTL::MeshRenderPipelineDescriptor::objectThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 439 · prototype

```
bool MTL::MeshRenderPipelineDescriptor::objectThreadgroupSizeIsMultipleOfThreadExecutionWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843246"></a>

## MTL::MeshRenderPipelineDescriptor::setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 440 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth(bool objectThreadgroupSizeIsMultipleOfThreadExecutionWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843247"></a>

## MTL::MeshRenderPipelineDescriptor::meshThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 442 · prototype

```
bool MTL::MeshRenderPipelineDescriptor::meshThreadgroupSizeIsMultipleOfThreadExecutionWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843248"></a>

## MTL::MeshRenderPipelineDescriptor::setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 443 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth(bool meshThreadgroupSizeIsMultipleOfThreadExecutionWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843249"></a>

## MTL::MeshRenderPipelineDescriptor::payloadMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 445 · prototype

```
NS::UInteger MTL::MeshRenderPipelineDescriptor::payloadMemoryLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843250"></a>

## MTL::MeshRenderPipelineDescriptor::setPayloadMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 446 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setPayloadMemoryLength(NS::UInteger payloadMemoryLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843251"></a>

## MTL::MeshRenderPipelineDescriptor::maxTotalThreadgroupsPerMeshGrid

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 448 · prototype

```
NS::UInteger MTL::MeshRenderPipelineDescriptor::maxTotalThreadgroupsPerMeshGrid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843252"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadgroupsPerMeshGrid

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 449 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadgroupsPerMeshGrid(NS::UInteger maxTotalThreadgroupsPerMeshGrid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843253"></a>

## MTL::MeshRenderPipelineDescriptor::objectBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 451 · prototype

```
class:PipelineBufferDescriptorArray * MTL::MeshRenderPipelineDescriptor::objectBuffers() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843469)

<a id="sym-1843254"></a>

## MTL::MeshRenderPipelineDescriptor::meshBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 453 · prototype

```
class:PipelineBufferDescriptorArray * MTL::MeshRenderPipelineDescriptor::meshBuffers() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843470)

<a id="sym-1843255"></a>

## MTL::MeshRenderPipelineDescriptor::fragmentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 455 · prototype

```
class:PipelineBufferDescriptorArray * MTL::MeshRenderPipelineDescriptor::fragmentBuffers() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843471)

<a id="sym-1843256"></a>

## MTL::MeshRenderPipelineDescriptor::rasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 457 · prototype

```
NS::UInteger MTL::MeshRenderPipelineDescriptor::rasterSampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843257"></a>

## MTL::MeshRenderPipelineDescriptor::setRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 458 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setRasterSampleCount(NS::UInteger rasterSampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843258"></a>

## MTL::MeshRenderPipelineDescriptor::alphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 460 · prototype

```
bool MTL::MeshRenderPipelineDescriptor::alphaToCoverageEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843259"></a>

## MTL::MeshRenderPipelineDescriptor::setAlphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 461 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setAlphaToCoverageEnabled(bool alphaToCoverageEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843260"></a>

## MTL::MeshRenderPipelineDescriptor::alphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 463 · prototype

```
bool MTL::MeshRenderPipelineDescriptor::alphaToOneEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843261"></a>

## MTL::MeshRenderPipelineDescriptor::setAlphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 464 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setAlphaToOneEnabled(bool alphaToOneEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843262"></a>

## MTL::MeshRenderPipelineDescriptor::rasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 466 · prototype

```
bool MTL::MeshRenderPipelineDescriptor::rasterizationEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843263"></a>

## MTL::MeshRenderPipelineDescriptor::setRasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 467 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setRasterizationEnabled(bool rasterizationEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843264"></a>

## MTL::MeshRenderPipelineDescriptor::maxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 469 · prototype

```
NS::UInteger MTL::MeshRenderPipelineDescriptor::maxVertexAmplificationCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843265"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 470 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMaxVertexAmplificationCount(NS::UInteger maxVertexAmplificationCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843266"></a>

## MTL::MeshRenderPipelineDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 472 · prototype

```
class:RenderPipelineColorAttachmentDescriptorArray * MTL::MeshRenderPipelineDescriptor::colorAttachments() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843482)

<a id="sym-1843267"></a>

## MTL::MeshRenderPipelineDescriptor::depthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 474 · prototype

```
MTL::PixelFormat MTL::MeshRenderPipelineDescriptor::depthAttachmentPixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843268"></a>

## MTL::MeshRenderPipelineDescriptor::setDepthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 475 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setDepthAttachmentPixelFormat(MTL::PixelFormat depthAttachmentPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843269"></a>

## MTL::MeshRenderPipelineDescriptor::stencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 477 · prototype

```
MTL::PixelFormat MTL::MeshRenderPipelineDescriptor::stencilAttachmentPixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843270"></a>

## MTL::MeshRenderPipelineDescriptor::setStencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 478 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setStencilAttachmentPixelFormat(MTL::PixelFormat stencilAttachmentPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843271"></a>

## MTL::MeshRenderPipelineDescriptor::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 480 · prototype

```
bool MTL::MeshRenderPipelineDescriptor::supportIndirectCommandBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843272"></a>

## MTL::MeshRenderPipelineDescriptor::setSupportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 481 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setSupportIndirectCommandBuffers(bool supportIndirectCommandBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843273"></a>

## MTL::MeshRenderPipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 483 · prototype

```
NS::Array * MTL::MeshRenderPipelineDescriptor::binaryArchives() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843274"></a>

## MTL::MeshRenderPipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 484 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843275"></a>

## MTL::MeshRenderPipelineDescriptor::objectLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 486 · prototype

```
class:LinkedFunctions * MTL::MeshRenderPipelineDescriptor::objectLinkedFunctions() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843491)

<a id="sym-1843276"></a>

## MTL::MeshRenderPipelineDescriptor::setObjectLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 487 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setObjectLinkedFunctions(const class LinkedFunctions * objectLinkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843277"></a>

## MTL::MeshRenderPipelineDescriptor::meshLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 489 · prototype

```
class:LinkedFunctions * MTL::MeshRenderPipelineDescriptor::meshLinkedFunctions() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843493)

<a id="sym-1843278"></a>

## MTL::MeshRenderPipelineDescriptor::setMeshLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 490 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setMeshLinkedFunctions(const class LinkedFunctions * meshLinkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843279"></a>

## MTL::MeshRenderPipelineDescriptor::fragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 492 · prototype

```
class:LinkedFunctions * MTL::MeshRenderPipelineDescriptor::fragmentLinkedFunctions() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843495)

<a id="sym-1843280"></a>

## MTL::MeshRenderPipelineDescriptor::setFragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 493 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setFragmentLinkedFunctions(const class LinkedFunctions * fragmentLinkedFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843281"></a>

## MTL::MeshRenderPipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 495 · prototype

```
void MTL::MeshRenderPipelineDescriptor::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843282"></a>

## MTL::MeshRenderPipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 497 · prototype

```
MTL::ShaderValidation MTL::MeshRenderPipelineDescriptor::shaderValidation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843283"></a>

## MTL::MeshRenderPipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 498 · prototype

```
void MTL::MeshRenderPipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843284"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 504 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptor * MTL::RenderPipelineColorAttachmentDescriptor::alloc()
```

Границы Ctags · строки 504–507

```
506 Возвращает NS::Object::alloc<MTL::RenderPipelineColorAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPipelineColorAttachmentDescriptor))
```

<a id="sym-1843285"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 510 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptor * MTL::RenderPipelineColorAttachmentDescriptor::init()
```

Границы Ctags · строки 510–513

```
512 Возвращает NS::Object::init<MTL::RenderPipelineColorAttachmentDescriptor>()
```

<a id="sym-1843286"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 516 · function

```
_MTL_INLINE MTL::PixelFormat MTL::RenderPipelineColorAttachmentDescriptor::pixelFormat() const
```

Границы Ctags · строки 516–519

```
518 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(pixelFormat))
```

<a id="sym-1843287"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 521 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setPixelFormat(MTL::PixelFormat pixelFormat)
```

Границы Ctags · строки 521–524

```
523 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPixelFormat_), pixelFormat)
```

<a id="sym-1843288"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::blendingEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 527 · function

```
_MTL_INLINE bool MTL::RenderPipelineColorAttachmentDescriptor::blendingEnabled() const
```

Границы Ctags · строки 527–530

```
529 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isBlendingEnabled))
```

<a id="sym-1843289"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setBlendingEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 532 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setBlendingEnabled(bool blendingEnabled)
```

Границы Ctags · строки 532–535

```
534 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBlendingEnabled_), blendingEnabled)
```

<a id="sym-1843290"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::sourceRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 538 · function

```
_MTL_INLINE MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::sourceRGBBlendFactor() const
```

Границы Ctags · строки 538–541

```
540 Возвращает Object::sendMessage<MTL::BlendFactor>(this, _MTL_PRIVATE_SEL(sourceRGBBlendFactor))
```

<a id="sym-1843291"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setSourceRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 543 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setSourceRGBBlendFactor(MTL::BlendFactor sourceRGBBlendFactor)
```

Границы Ctags · строки 543–546

```
545 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSourceRGBBlendFactor_), sourceRGBBlendFactor)
```

<a id="sym-1843292"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::destinationRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 549 · function

```
_MTL_INLINE MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::destinationRGBBlendFactor() const
```

Границы Ctags · строки 549–552

```
551 Возвращает Object::sendMessage<MTL::BlendFactor>(this, _MTL_PRIVATE_SEL(destinationRGBBlendFactor))
```

<a id="sym-1843293"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setDestinationRGBBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 554 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setDestinationRGBBlendFactor(MTL::BlendFactor destinationRGBBlendFactor)
```

Границы Ctags · строки 554–557

```
556 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDestinationRGBBlendFactor_), destinationRGBBlendFactor)
```

<a id="sym-1843294"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::rgbBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 560 · function

```
_MTL_INLINE MTL::BlendOperation MTL::RenderPipelineColorAttachmentDescriptor::rgbBlendOperation() const
```

Границы Ctags · строки 560–563

```
562 Возвращает Object::sendMessage<MTL::BlendOperation>(this, _MTL_PRIVATE_SEL(rgbBlendOperation))
```

<a id="sym-1843295"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setRgbBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 565 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setRgbBlendOperation(MTL::BlendOperation rgbBlendOperation)
```

Границы Ctags · строки 565–568

```
567 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRgbBlendOperation_), rgbBlendOperation)
```

<a id="sym-1843296"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::sourceAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 571 · function

```
_MTL_INLINE MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::sourceAlphaBlendFactor() const
```

Границы Ctags · строки 571–574

```
573 Возвращает Object::sendMessage<MTL::BlendFactor>(this, _MTL_PRIVATE_SEL(sourceAlphaBlendFactor))
```

<a id="sym-1843297"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setSourceAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 576 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setSourceAlphaBlendFactor(MTL::BlendFactor sourceAlphaBlendFactor)
```

Границы Ctags · строки 576–579

```
578 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSourceAlphaBlendFactor_), sourceAlphaBlendFactor)
```

<a id="sym-1843298"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::destinationAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 582 · function

```
_MTL_INLINE MTL::BlendFactor MTL::RenderPipelineColorAttachmentDescriptor::destinationAlphaBlendFactor() const
```

Границы Ctags · строки 582–585

```
584 Возвращает Object::sendMessage<MTL::BlendFactor>(this, _MTL_PRIVATE_SEL(destinationAlphaBlendFactor))
```

<a id="sym-1843299"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setDestinationAlphaBlendFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 587 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setDestinationAlphaBlendFactor(MTL::BlendFactor destinationAlphaBlendFactor)
```

Границы Ctags · строки 587–590

```
589 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDestinationAlphaBlendFactor_), destinationAlphaBlendFactor)
```

<a id="sym-1843300"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::alphaBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 593 · function

```
_MTL_INLINE MTL::BlendOperation MTL::RenderPipelineColorAttachmentDescriptor::alphaBlendOperation() const
```

Границы Ctags · строки 593–596

```
595 Возвращает Object::sendMessage<MTL::BlendOperation>(this, _MTL_PRIVATE_SEL(alphaBlendOperation))
```

<a id="sym-1843301"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setAlphaBlendOperation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 598 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setAlphaBlendOperation(MTL::BlendOperation alphaBlendOperation)
```

Границы Ctags · строки 598–601

```
600 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAlphaBlendOperation_), alphaBlendOperation)
```

<a id="sym-1843302"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::writeMask

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 604 · function

```
_MTL_INLINE MTL::ColorWriteMask MTL::RenderPipelineColorAttachmentDescriptor::writeMask() const
```

Границы Ctags · строки 604–607

```
606 Возвращает Object::sendMessage<MTL::ColorWriteMask>(this, _MTL_PRIVATE_SEL(writeMask))
```

<a id="sym-1843303"></a>

## MTL::RenderPipelineColorAttachmentDescriptor::setWriteMask

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 609 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptor::setWriteMask(MTL::ColorWriteMask writeMask)
```

Границы Ctags · строки 609–612

```
611 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setWriteMask_), writeMask)
```

<a id="sym-1843304"></a>

## MTL::RenderPipelineReflection::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 615 · function

```
_MTL_INLINE MTL::RenderPipelineReflection * MTL::RenderPipelineReflection::alloc()
```

Границы Ctags · строки 615–618

```
617 Возвращает NS::Object::alloc<MTL::RenderPipelineReflection>(_MTL_PRIVATE_CLS(MTLRenderPipelineReflection))
```

<a id="sym-1843305"></a>

## MTL::RenderPipelineReflection::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 621 · function

```
_MTL_INLINE MTL::RenderPipelineReflection * MTL::RenderPipelineReflection::init()
```

Границы Ctags · строки 621–624

```
623 Возвращает NS::Object::init<MTL::RenderPipelineReflection>()
```

<a id="sym-1843306"></a>

## MTL::RenderPipelineReflection::vertexBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 627 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::vertexBindings() const
```

Границы Ctags · строки 627–630

```
629 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(vertexBindings))
```

<a id="sym-1843307"></a>

## MTL::RenderPipelineReflection::fragmentBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 633 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::fragmentBindings() const
```

Границы Ctags · строки 633–636

```
635 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(fragmentBindings))
```

<a id="sym-1843308"></a>

## MTL::RenderPipelineReflection::tileBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 639 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::tileBindings() const
```

Границы Ctags · строки 639–642

```
641 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(tileBindings))
```

<a id="sym-1843309"></a>

## MTL::RenderPipelineReflection::objectBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 645 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::objectBindings() const
```

Границы Ctags · строки 645–648

```
647 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(objectBindings))
```

<a id="sym-1843310"></a>

## MTL::RenderPipelineReflection::meshBindings

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 651 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::meshBindings() const
```

Границы Ctags · строки 651–654

```
653 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(meshBindings))
```

<a id="sym-1843311"></a>

## MTL::RenderPipelineReflection::vertexArguments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 657 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::vertexArguments() const
```

Границы Ctags · строки 657–660

```
659 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(vertexArguments))
```

<a id="sym-1843312"></a>

## MTL::RenderPipelineReflection::fragmentArguments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 663 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::fragmentArguments() const
```

Границы Ctags · строки 663–666

```
665 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(fragmentArguments))
```

<a id="sym-1843313"></a>

## MTL::RenderPipelineReflection::tileArguments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 669 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineReflection::tileArguments() const
```

Границы Ctags · строки 669–672

```
671 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(tileArguments))
```

<a id="sym-1843314"></a>

## MTL::RenderPipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 675 · function

```
_MTL_INLINE MTL::RenderPipelineDescriptor * MTL::RenderPipelineDescriptor::alloc()
```

Границы Ctags · строки 675–678

```
677 Возвращает NS::Object::alloc<MTL::RenderPipelineDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPipelineDescriptor))
```

<a id="sym-1843315"></a>

## MTL::RenderPipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 681 · function

```
_MTL_INLINE MTL::RenderPipelineDescriptor * MTL::RenderPipelineDescriptor::init()
```

Границы Ctags · строки 681–684

```
683 Возвращает NS::Object::init<MTL::RenderPipelineDescriptor>()
```

<a id="sym-1843316"></a>

## MTL::RenderPipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 687 · function

```
_MTL_INLINE NS::String * MTL::RenderPipelineDescriptor::label() const
```

Границы Ctags · строки 687–690

```
689 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843317"></a>

## MTL::RenderPipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 692 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 692–695

```
694 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1843318"></a>

## MTL::RenderPipelineDescriptor::vertexFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 698 · function

```
_MTL_INLINE MTL::Function * MTL::RenderPipelineDescriptor::vertexFunction() const
```

Границы Ctags · строки 698–701

```
700 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(vertexFunction))
```

<a id="sym-1843319"></a>

## MTL::RenderPipelineDescriptor::setVertexFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 703 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setVertexFunction(const MTL::Function * vertexFunction)
```

Границы Ctags · строки 703–706

```
705 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexFunction_), vertexFunction)
```

<a id="sym-1843320"></a>

## MTL::RenderPipelineDescriptor::fragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 709 · function

```
_MTL_INLINE MTL::Function * MTL::RenderPipelineDescriptor::fragmentFunction() const
```

Границы Ctags · строки 709–712

```
711 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(fragmentFunction))
```

<a id="sym-1843321"></a>

## MTL::RenderPipelineDescriptor::setFragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 714 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setFragmentFunction(const MTL::Function * fragmentFunction)
```

Границы Ctags · строки 714–717

```
716 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentFunction_), fragmentFunction)
```

<a id="sym-1843322"></a>

## MTL::RenderPipelineDescriptor::vertexDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 720 · function

```
_MTL_INLINE MTL::VertexDescriptor * MTL::RenderPipelineDescriptor::vertexDescriptor() const
```

Границы Ctags · строки 720–723

```
722 Возвращает Object::sendMessage<MTL::VertexDescriptor*>(this, _MTL_PRIVATE_SEL(vertexDescriptor))
```

<a id="sym-1843323"></a>

## MTL::RenderPipelineDescriptor::setVertexDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 725 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setVertexDescriptor(const MTL::VertexDescriptor * vertexDescriptor)
```

Границы Ctags · строки 725–728

```
727 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexDescriptor_), vertexDescriptor)
```

<a id="sym-1843324"></a>

## MTL::RenderPipelineDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 731 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineDescriptor::sampleCount() const
```

Границы Ctags · строки 731–734

```
733 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sampleCount))
```

<a id="sym-1843325"></a>

## MTL::RenderPipelineDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 736 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setSampleCount(NS::UInteger sampleCount)
```

Границы Ctags · строки 736–739

```
738 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleCount_), sampleCount)
```

<a id="sym-1843326"></a>

## MTL::RenderPipelineDescriptor::rasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 742 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineDescriptor::rasterSampleCount() const
```

Границы Ctags · строки 742–745

```
744 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(rasterSampleCount))
```

<a id="sym-1843327"></a>

## MTL::RenderPipelineDescriptor::setRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 747 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setRasterSampleCount(NS::UInteger rasterSampleCount)
```

Границы Ctags · строки 747–750

```
749 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRasterSampleCount_), rasterSampleCount)
```

<a id="sym-1843328"></a>

## MTL::RenderPipelineDescriptor::alphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 753 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::alphaToCoverageEnabled() const
```

Границы Ctags · строки 753–756

```
755 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isAlphaToCoverageEnabled))
```

<a id="sym-1843329"></a>

## MTL::RenderPipelineDescriptor::setAlphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 758 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setAlphaToCoverageEnabled(bool alphaToCoverageEnabled)
```

Границы Ctags · строки 758–761

```
760 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAlphaToCoverageEnabled_), alphaToCoverageEnabled)
```

<a id="sym-1843330"></a>

## MTL::RenderPipelineDescriptor::alphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 764 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::alphaToOneEnabled() const
```

Границы Ctags · строки 764–767

```
766 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isAlphaToOneEnabled))
```

<a id="sym-1843331"></a>

## MTL::RenderPipelineDescriptor::setAlphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 769 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setAlphaToOneEnabled(bool alphaToOneEnabled)
```

Границы Ctags · строки 769–772

```
771 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAlphaToOneEnabled_), alphaToOneEnabled)
```

<a id="sym-1843332"></a>

## MTL::RenderPipelineDescriptor::rasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 775 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::rasterizationEnabled() const
```

Границы Ctags · строки 775–778

```
777 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isRasterizationEnabled))
```

<a id="sym-1843333"></a>

## MTL::RenderPipelineDescriptor::setRasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 780 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setRasterizationEnabled(bool rasterizationEnabled)
```

Границы Ctags · строки 780–783

```
782 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRasterizationEnabled_), rasterizationEnabled)
```

<a id="sym-1843334"></a>

## MTL::RenderPipelineDescriptor::maxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 786 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineDescriptor::maxVertexAmplificationCount() const
```

Границы Ctags · строки 786–789

```
788 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxVertexAmplificationCount))
```

<a id="sym-1843335"></a>

## MTL::RenderPipelineDescriptor::setMaxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 791 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setMaxVertexAmplificationCount(NS::UInteger maxVertexAmplificationCount)
```

Границы Ctags · строки 791–794

```
793 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxVertexAmplificationCount_), maxVertexAmplificationCount)
```

<a id="sym-1843336"></a>

## MTL::RenderPipelineDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 797 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptorArray * MTL::RenderPipelineDescriptor::colorAttachments() const
```

Границы Ctags · строки 797–800

```
799 Возвращает Object::sendMessage<MTL::RenderPipelineColorAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(colorAttachments))
```

<a id="sym-1843337"></a>

## MTL::RenderPipelineDescriptor::depthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 803 · function

```
_MTL_INLINE MTL::PixelFormat MTL::RenderPipelineDescriptor::depthAttachmentPixelFormat() const
```

Границы Ctags · строки 803–806

```
805 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(depthAttachmentPixelFormat))
```

<a id="sym-1843338"></a>

## MTL::RenderPipelineDescriptor::setDepthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 808 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setDepthAttachmentPixelFormat(MTL::PixelFormat depthAttachmentPixelFormat)
```

Границы Ctags · строки 808–811

```
810 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthAttachmentPixelFormat_), depthAttachmentPixelFormat)
```

<a id="sym-1843339"></a>

## MTL::RenderPipelineDescriptor::stencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 814 · function

```
_MTL_INLINE MTL::PixelFormat MTL::RenderPipelineDescriptor::stencilAttachmentPixelFormat() const
```

Границы Ctags · строки 814–817

```
816 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(stencilAttachmentPixelFormat))
```

<a id="sym-1843340"></a>

## MTL::RenderPipelineDescriptor::setStencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 819 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setStencilAttachmentPixelFormat(MTL::PixelFormat stencilAttachmentPixelFormat)
```

Границы Ctags · строки 819–822

```
821 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilAttachmentPixelFormat_), stencilAttachmentPixelFormat)
```

<a id="sym-1843341"></a>

## MTL::RenderPipelineDescriptor::inputPrimitiveTopology

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 825 · function

```
_MTL_INLINE MTL::PrimitiveTopologyClass MTL::RenderPipelineDescriptor::inputPrimitiveTopology() const
```

Границы Ctags · строки 825–828

```
827 Возвращает Object::sendMessage<MTL::PrimitiveTopologyClass>(this, _MTL_PRIVATE_SEL(inputPrimitiveTopology))
```

<a id="sym-1843342"></a>

## MTL::RenderPipelineDescriptor::setInputPrimitiveTopology

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 830 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setInputPrimitiveTopology(MTL::PrimitiveTopologyClass inputPrimitiveTopology)
```

Границы Ctags · строки 830–833

```
832 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setInputPrimitiveTopology_), inputPrimitiveTopology)
```

<a id="sym-1843343"></a>

## MTL::RenderPipelineDescriptor::tessellationPartitionMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 836 · function

```
_MTL_INLINE MTL::TessellationPartitionMode MTL::RenderPipelineDescriptor::tessellationPartitionMode() const
```

Границы Ctags · строки 836–839

```
838 Возвращает Object::sendMessage<MTL::TessellationPartitionMode>(this, _MTL_PRIVATE_SEL(tessellationPartitionMode))
```

<a id="sym-1843344"></a>

## MTL::RenderPipelineDescriptor::setTessellationPartitionMode

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 841 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setTessellationPartitionMode(MTL::TessellationPartitionMode tessellationPartitionMode)
```

Границы Ctags · строки 841–844

```
843 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationPartitionMode_), tessellationPartitionMode)
```

<a id="sym-1843345"></a>

## MTL::RenderPipelineDescriptor::maxTessellationFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 847 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineDescriptor::maxTessellationFactor() const
```

Границы Ctags · строки 847–850

```
849 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTessellationFactor))
```

<a id="sym-1843346"></a>

## MTL::RenderPipelineDescriptor::setMaxTessellationFactor

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 852 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setMaxTessellationFactor(NS::UInteger maxTessellationFactor)
```

Границы Ctags · строки 852–855

```
854 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTessellationFactor_), maxTessellationFactor)
```

<a id="sym-1843347"></a>

## MTL::RenderPipelineDescriptor::tessellationFactorScaleEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 858 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::tessellationFactorScaleEnabled() const
```

Границы Ctags · строки 858–861

```
860 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isTessellationFactorScaleEnabled))
```

<a id="sym-1843348"></a>

## MTL::RenderPipelineDescriptor::setTessellationFactorScaleEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 863 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setTessellationFactorScaleEnabled(bool tessellationFactorScaleEnabled)
```

Границы Ctags · строки 863–866

```
865 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationFactorScaleEnabled_), tessellationFactorScaleEnabled)
```

<a id="sym-1843349"></a>

## MTL::RenderPipelineDescriptor::tessellationFactorFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 869 · function

```
_MTL_INLINE MTL::TessellationFactorFormat MTL::RenderPipelineDescriptor::tessellationFactorFormat() const
```

Границы Ctags · строки 869–872

```
871 Возвращает Object::sendMessage<MTL::TessellationFactorFormat>(this, _MTL_PRIVATE_SEL(tessellationFactorFormat))
```

<a id="sym-1843350"></a>

## MTL::RenderPipelineDescriptor::setTessellationFactorFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 874 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setTessellationFactorFormat(MTL::TessellationFactorFormat tessellationFactorFormat)
```

Границы Ctags · строки 874–877

```
876 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationFactorFormat_), tessellationFactorFormat)
```

<a id="sym-1843351"></a>

## MTL::RenderPipelineDescriptor::tessellationControlPointIndexType

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 880 · function

```
_MTL_INLINE MTL::TessellationControlPointIndexType MTL::RenderPipelineDescriptor::tessellationControlPointIndexType() const
```

Границы Ctags · строки 880–883

```
882 Возвращает Object::sendMessage<MTL::TessellationControlPointIndexType>(this, _MTL_PRIVATE_SEL(tessellationControlPointIndexType))
```

<a id="sym-1843352"></a>

## MTL::RenderPipelineDescriptor::setTessellationControlPointIndexType

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 885 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setTessellationControlPointIndexType(MTL::TessellationControlPointIndexType tessellationControlPointIndexType)
```

Границы Ctags · строки 885–888

```
887 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationControlPointIndexType_), tessellationControlPointIndexType)
```

<a id="sym-1843353"></a>

## MTL::RenderPipelineDescriptor::tessellationFactorStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 891 · function

```
_MTL_INLINE MTL::TessellationFactorStepFunction MTL::RenderPipelineDescriptor::tessellationFactorStepFunction() const
```

Границы Ctags · строки 891–894

```
893 Возвращает Object::sendMessage<MTL::TessellationFactorStepFunction>(this, _MTL_PRIVATE_SEL(tessellationFactorStepFunction))
```

<a id="sym-1843354"></a>

## MTL::RenderPipelineDescriptor::setTessellationFactorStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 896 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setTessellationFactorStepFunction(MTL::TessellationFactorStepFunction tessellationFactorStepFunction)
```

Границы Ctags · строки 896–899

```
898 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationFactorStepFunction_), tessellationFactorStepFunction)
```

<a id="sym-1843355"></a>

## MTL::RenderPipelineDescriptor::tessellationOutputWindingOrder

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 902 · function

```
_MTL_INLINE MTL::Winding MTL::RenderPipelineDescriptor::tessellationOutputWindingOrder() const
```

Границы Ctags · строки 902–905

```
904 Возвращает Object::sendMessage<MTL::Winding>(this, _MTL_PRIVATE_SEL(tessellationOutputWindingOrder))
```

<a id="sym-1843356"></a>

## MTL::RenderPipelineDescriptor::setTessellationOutputWindingOrder

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 907 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setTessellationOutputWindingOrder(MTL::Winding tessellationOutputWindingOrder)
```

Границы Ctags · строки 907–910

```
909 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTessellationOutputWindingOrder_), tessellationOutputWindingOrder)
```

<a id="sym-1843357"></a>

## MTL::RenderPipelineDescriptor::vertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 913 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::RenderPipelineDescriptor::vertexBuffers() const
```

Границы Ctags · строки 913–916

```
915 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(vertexBuffers))
```

<a id="sym-1843358"></a>

## MTL::RenderPipelineDescriptor::fragmentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 919 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::RenderPipelineDescriptor::fragmentBuffers() const
```

Границы Ctags · строки 919–922

```
921 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(fragmentBuffers))
```

<a id="sym-1843359"></a>

## MTL::RenderPipelineDescriptor::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 925 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::supportIndirectCommandBuffers() const
```

Границы Ctags · строки 925–928

```
927 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportIndirectCommandBuffers))
```

<a id="sym-1843360"></a>

## MTL::RenderPipelineDescriptor::setSupportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 930 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setSupportIndirectCommandBuffers(bool supportIndirectCommandBuffers)
```

Границы Ctags · строки 930–933

```
932 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportIndirectCommandBuffers_), supportIndirectCommandBuffers)
```

<a id="sym-1843361"></a>

## MTL::RenderPipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 936 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineDescriptor::binaryArchives() const
```

Границы Ctags · строки 936–939

```
938 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryArchives))
```

<a id="sym-1843362"></a>

## MTL::RenderPipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 941 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Границы Ctags · строки 941–944

```
943 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryArchives_), binaryArchives)
```

<a id="sym-1843363"></a>

## MTL::RenderPipelineDescriptor::vertexPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 947 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineDescriptor::vertexPreloadedLibraries() const
```

Границы Ctags · строки 947–950

```
949 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(vertexPreloadedLibraries))
```

<a id="sym-1843364"></a>

## MTL::RenderPipelineDescriptor::setVertexPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 952 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setVertexPreloadedLibraries(const NS::Array * vertexPreloadedLibraries)
```

Границы Ctags · строки 952–955

```
954 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexPreloadedLibraries_), vertexPreloadedLibraries)
```

<a id="sym-1843365"></a>

## MTL::RenderPipelineDescriptor::fragmentPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 958 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineDescriptor::fragmentPreloadedLibraries() const
```

Границы Ctags · строки 958–961

```
960 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(fragmentPreloadedLibraries))
```

<a id="sym-1843366"></a>

## MTL::RenderPipelineDescriptor::setFragmentPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 963 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setFragmentPreloadedLibraries(const NS::Array * fragmentPreloadedLibraries)
```

Границы Ctags · строки 963–966

```
965 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentPreloadedLibraries_), fragmentPreloadedLibraries)
```

<a id="sym-1843367"></a>

## MTL::RenderPipelineDescriptor::vertexLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 969 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::RenderPipelineDescriptor::vertexLinkedFunctions() const
```

Границы Ctags · строки 969–972

```
971 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(vertexLinkedFunctions))
```

<a id="sym-1843368"></a>

## MTL::RenderPipelineDescriptor::setVertexLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 974 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setVertexLinkedFunctions(const MTL::LinkedFunctions * vertexLinkedFunctions)
```

Границы Ctags · строки 974–977

```
976 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexLinkedFunctions_), vertexLinkedFunctions)
```

<a id="sym-1843369"></a>

## MTL::RenderPipelineDescriptor::fragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 980 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::RenderPipelineDescriptor::fragmentLinkedFunctions() const
```

Границы Ctags · строки 980–983

```
982 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(fragmentLinkedFunctions))
```

<a id="sym-1843370"></a>

## MTL::RenderPipelineDescriptor::setFragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 985 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setFragmentLinkedFunctions(const MTL::LinkedFunctions * fragmentLinkedFunctions)
```

Границы Ctags · строки 985–988

```
987 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentLinkedFunctions_), fragmentLinkedFunctions)
```

<a id="sym-1843371"></a>

## MTL::RenderPipelineDescriptor::supportAddingVertexBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 991 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::supportAddingVertexBinaryFunctions() const
```

Границы Ctags · строки 991–994

```
993 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportAddingVertexBinaryFunctions))
```

<a id="sym-1843372"></a>

## MTL::RenderPipelineDescriptor::setSupportAddingVertexBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 996 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setSupportAddingVertexBinaryFunctions(bool supportAddingVertexBinaryFunctions)
```

Границы Ctags · строки 996–999

```
998 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportAddingVertexBinaryFunctions_), supportAddingVertexBinaryFunctions)
```

<a id="sym-1843373"></a>

## MTL::RenderPipelineDescriptor::supportAddingFragmentBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1002 · function

```
_MTL_INLINE bool MTL::RenderPipelineDescriptor::supportAddingFragmentBinaryFunctions() const
```

Границы Ctags · строки 1002–1005

```
1004 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportAddingFragmentBinaryFunctions))
```

<a id="sym-1843374"></a>

## MTL::RenderPipelineDescriptor::setSupportAddingFragmentBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1007 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setSupportAddingFragmentBinaryFunctions(bool supportAddingFragmentBinaryFunctions)
```

Границы Ctags · строки 1007–1010

```
1009 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportAddingFragmentBinaryFunctions_), supportAddingFragmentBinaryFunctions)
```

<a id="sym-1843375"></a>

## MTL::RenderPipelineDescriptor::maxVertexCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1013 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineDescriptor::maxVertexCallStackDepth() const
```

Границы Ctags · строки 1013–1016

```
1015 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxVertexCallStackDepth))
```

<a id="sym-1843376"></a>

## MTL::RenderPipelineDescriptor::setMaxVertexCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1018 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setMaxVertexCallStackDepth(NS::UInteger maxVertexCallStackDepth)
```

Границы Ctags · строки 1018–1021

```
1020 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxVertexCallStackDepth_), maxVertexCallStackDepth)
```

<a id="sym-1843377"></a>

## MTL::RenderPipelineDescriptor::maxFragmentCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1024 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineDescriptor::maxFragmentCallStackDepth() const
```

Границы Ctags · строки 1024–1027

```
1026 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxFragmentCallStackDepth))
```

<a id="sym-1843378"></a>

## MTL::RenderPipelineDescriptor::setMaxFragmentCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1029 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setMaxFragmentCallStackDepth(NS::UInteger maxFragmentCallStackDepth)
```

Границы Ctags · строки 1029–1032

```
1031 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxFragmentCallStackDepth_), maxFragmentCallStackDepth)
```

<a id="sym-1843379"></a>

## MTL::RenderPipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1035 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::reset()
```

Границы Ctags · строки 1035–1038

```
1037 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1843380"></a>

## MTL::RenderPipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1041 · function

```
_MTL_INLINE MTL::ShaderValidation MTL::RenderPipelineDescriptor::shaderValidation() const
```

Границы Ctags · строки 1041–1044

```
1043 Возвращает Object::sendMessage<MTL::ShaderValidation>(this, _MTL_PRIVATE_SEL(shaderValidation))
```

<a id="sym-1843381"></a>

## MTL::RenderPipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1046 · function

```
_MTL_INLINE void MTL::RenderPipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Границы Ctags · строки 1046–1049

```
1048 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setShaderValidation_), shaderValidation)
```

<a id="sym-1843382"></a>

## MTL::RenderPipelineFunctionsDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1052 · function

```
_MTL_INLINE MTL::RenderPipelineFunctionsDescriptor * MTL::RenderPipelineFunctionsDescriptor::alloc()
```

Границы Ctags · строки 1052–1055

```
1054 Возвращает NS::Object::alloc<MTL::RenderPipelineFunctionsDescriptor>(_MTL_PRIVATE_CLS(MTLRenderPipelineFunctionsDescriptor))
```

<a id="sym-1843383"></a>

## MTL::RenderPipelineFunctionsDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1058 · function

```
_MTL_INLINE MTL::RenderPipelineFunctionsDescriptor * MTL::RenderPipelineFunctionsDescriptor::init()
```

Границы Ctags · строки 1058–1061

```
1060 Возвращает NS::Object::init<MTL::RenderPipelineFunctionsDescriptor>()
```

<a id="sym-1843384"></a>

## MTL::RenderPipelineFunctionsDescriptor::vertexAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1064 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineFunctionsDescriptor::vertexAdditionalBinaryFunctions() const
```

Границы Ctags · строки 1064–1067

```
1066 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(vertexAdditionalBinaryFunctions))
```

<a id="sym-1843385"></a>

## MTL::RenderPipelineFunctionsDescriptor::setVertexAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1069 · function

```
_MTL_INLINE void MTL::RenderPipelineFunctionsDescriptor::setVertexAdditionalBinaryFunctions(const NS::Array * vertexAdditionalBinaryFunctions)
```

Границы Ctags · строки 1069–1072

```
1071 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setVertexAdditionalBinaryFunctions_), vertexAdditionalBinaryFunctions)
```

<a id="sym-1843386"></a>

## MTL::RenderPipelineFunctionsDescriptor::fragmentAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1075 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineFunctionsDescriptor::fragmentAdditionalBinaryFunctions() const
```

Границы Ctags · строки 1075–1078

```
1077 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(fragmentAdditionalBinaryFunctions))
```

<a id="sym-1843387"></a>

## MTL::RenderPipelineFunctionsDescriptor::setFragmentAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1080 · function

```
_MTL_INLINE void MTL::RenderPipelineFunctionsDescriptor::setFragmentAdditionalBinaryFunctions(const NS::Array * fragmentAdditionalBinaryFunctions)
```

Границы Ctags · строки 1080–1083

```
1082 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentAdditionalBinaryFunctions_), fragmentAdditionalBinaryFunctions)
```

<a id="sym-1843388"></a>

## MTL::RenderPipelineFunctionsDescriptor::tileAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1086 · function

```
_MTL_INLINE NS::Array * MTL::RenderPipelineFunctionsDescriptor::tileAdditionalBinaryFunctions() const
```

Границы Ctags · строки 1086–1089

```
1088 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(tileAdditionalBinaryFunctions))
```

<a id="sym-1843389"></a>

## MTL::RenderPipelineFunctionsDescriptor::setTileAdditionalBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1091 · function

```
_MTL_INLINE void MTL::RenderPipelineFunctionsDescriptor::setTileAdditionalBinaryFunctions(const NS::Array * tileAdditionalBinaryFunctions)
```

Границы Ctags · строки 1091–1094

```
1093 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileAdditionalBinaryFunctions_), tileAdditionalBinaryFunctions)
```

<a id="sym-1843390"></a>

## MTL::RenderPipelineState::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1097 · function

```
_MTL_INLINE NS::String * MTL::RenderPipelineState::label() const
```

Границы Ctags · строки 1097–1100

```
1099 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843391"></a>

## MTL::RenderPipelineState::device

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1103 · function

```
_MTL_INLINE MTL::Device * MTL::RenderPipelineState::device() const
```

Границы Ctags · строки 1103–1106

```
1105 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1843392"></a>

## MTL::RenderPipelineState::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1109 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::maxTotalThreadsPerThreadgroup() const
```

Границы Ctags · строки 1109–1112

```
1111 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerThreadgroup))
```

<a id="sym-1843393"></a>

## MTL::RenderPipelineState::threadgroupSizeMatchesTileSize

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1115 · function

```
_MTL_INLINE bool MTL::RenderPipelineState::threadgroupSizeMatchesTileSize() const
```

Границы Ctags · строки 1115–1118

```
1117 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(threadgroupSizeMatchesTileSize))
```

<a id="sym-1843394"></a>

## MTL::RenderPipelineState::imageblockSampleLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1121 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::imageblockSampleLength() const
```

Границы Ctags · строки 1121–1124

```
1123 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(imageblockSampleLength))
```

<a id="sym-1843395"></a>

## MTL::RenderPipelineState::imageblockMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1127 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::imageblockMemoryLength(MTL::Size imageblockDimensions)
```

Границы Ctags · строки 1127–1130

```
1129 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(imageblockMemoryLengthForDimensions_), imageblockDimensions)
```

<a id="sym-1843396"></a>

## MTL::RenderPipelineState::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1133 · function

```
_MTL_INLINE bool MTL::RenderPipelineState::supportIndirectCommandBuffers() const
```

Границы Ctags · строки 1133–1136

```
1135 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportIndirectCommandBuffers))
```

<a id="sym-1843397"></a>

## MTL::RenderPipelineState::maxTotalThreadsPerObjectThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1139 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::maxTotalThreadsPerObjectThreadgroup() const
```

Границы Ctags · строки 1139–1142

```
1141 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerObjectThreadgroup))
```

<a id="sym-1843398"></a>

## MTL::RenderPipelineState::maxTotalThreadsPerMeshThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1145 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::maxTotalThreadsPerMeshThreadgroup() const
```

Границы Ctags · строки 1145–1148

```
1147 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerMeshThreadgroup))
```

<a id="sym-1843399"></a>

## MTL::RenderPipelineState::objectThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1151 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::objectThreadExecutionWidth() const
```

Границы Ctags · строки 1151–1154

```
1153 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(objectThreadExecutionWidth))
```

<a id="sym-1843400"></a>

## MTL::RenderPipelineState::meshThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1157 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::meshThreadExecutionWidth() const
```

Границы Ctags · строки 1157–1160

```
1159 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(meshThreadExecutionWidth))
```

<a id="sym-1843401"></a>

## MTL::RenderPipelineState::maxTotalThreadgroupsPerMeshGrid

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1163 · function

```
_MTL_INLINE NS::UInteger MTL::RenderPipelineState::maxTotalThreadgroupsPerMeshGrid() const
```

Границы Ctags · строки 1163–1166

```
1165 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadgroupsPerMeshGrid))
```

<a id="sym-1843402"></a>

## MTL::RenderPipelineState::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1169 · function

```
_MTL_INLINE MTL::ResourceID MTL::RenderPipelineState::gpuResourceID() const
```

Границы Ctags · строки 1169–1172

```
1171 Возвращает Object::sendMessage<MTL::ResourceID>(this, _MTL_PRIVATE_SEL(gpuResourceID))
```

<a id="sym-1843403"></a>

## MTL::RenderPipelineState::functionHandle

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1175 · function

```
_MTL_INLINE MTL::FunctionHandle * MTL::RenderPipelineState::functionHandle(const MTL::Function * function,MTL::RenderStages stage)
```

Границы Ctags · строки 1175–1178

```
1177 Возвращает Object::sendMessage<MTL::FunctionHandle*>(this, _MTL_PRIVATE_SEL(functionHandleWithFunction_stage_), function, stage)
```

<a id="sym-1843404"></a>

## MTL::RenderPipelineState::newVisibleFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1181 · function

```
_MTL_INLINE MTL::VisibleFunctionTable * MTL::RenderPipelineState::newVisibleFunctionTable(const MTL::VisibleFunctionTableDescriptor * descriptor,MTL::RenderStages stage)
```

Границы Ctags · строки 1181–1184

```
1183 Возвращает Object::sendMessage<MTL::VisibleFunctionTable*>(this, _MTL_PRIVATE_SEL(newVisibleFunctionTableWithDescriptor_stage_), descriptor, stage)
```

<a id="sym-1843405"></a>

## MTL::RenderPipelineState::newIntersectionFunctionTable

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1187 · function

```
_MTL_INLINE MTL::IntersectionFunctionTable * MTL::RenderPipelineState::newIntersectionFunctionTable(const MTL::IntersectionFunctionTableDescriptor * descriptor,MTL::RenderStages stage)
```

Границы Ctags · строки 1187–1190

```
1189 Возвращает Object::sendMessage<MTL::IntersectionFunctionTable*>(this, _MTL_PRIVATE_SEL(newIntersectionFunctionTableWithDescriptor_stage_), descriptor, stage)
```

<a id="sym-1843406"></a>

## MTL::RenderPipelineState::newRenderPipelineState

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1193 · function

```
_MTL_INLINE MTL::RenderPipelineState * MTL::RenderPipelineState::newRenderPipelineState(const MTL::RenderPipelineFunctionsDescriptor * additionalBinaryFunctions,NS::Error ** error)
```

Границы Ctags · строки 1193–1196

```
1195 Возвращает Object::sendMessage<MTL::RenderPipelineState*>(this, _MTL_PRIVATE_SEL(newRenderPipelineStateWithAdditionalBinaryFunctions_error_), additionalBinaryFunctions, error)
```

<a id="sym-1843407"></a>

## MTL::RenderPipelineState::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1199 · function

```
_MTL_INLINE MTL::ShaderValidation MTL::RenderPipelineState::shaderValidation() const
```

Границы Ctags · строки 1199–1202

```
1201 Возвращает Object::sendMessage<MTL::ShaderValidation>(this, _MTL_PRIVATE_SEL(shaderValidation))
```

<a id="sym-1843408"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1205 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptorArray * MTL::RenderPipelineColorAttachmentDescriptorArray::alloc()
```

Границы Ctags · строки 1205–1208

```
1207 Возвращает NS::Object::alloc<MTL::RenderPipelineColorAttachmentDescriptorArray>(_MTL_PRIVATE_CLS(MTLRenderPipelineColorAttachmentDescriptorArray))
```

<a id="sym-1843409"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1211 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptorArray * MTL::RenderPipelineColorAttachmentDescriptorArray::init()
```

Границы Ctags · строки 1211–1214

```
1213 Возвращает NS::Object::init<MTL::RenderPipelineColorAttachmentDescriptorArray>()
```

<a id="sym-1843410"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1217 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptor * MTL::RenderPipelineColorAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

Границы Ctags · строки 1217–1220

```
1219 Возвращает Object::sendMessage<MTL::RenderPipelineColorAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), attachmentIndex)
```

<a id="sym-1843411"></a>

## MTL::RenderPipelineColorAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1223 · function

```
_MTL_INLINE void MTL::RenderPipelineColorAttachmentDescriptorArray::setObject(const MTL::RenderPipelineColorAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Границы Ctags · строки 1223–1226

```
1225 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attachment, attachmentIndex)
```

<a id="sym-1843412"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1229 · function

```
_MTL_INLINE MTL::TileRenderPipelineColorAttachmentDescriptor * MTL::TileRenderPipelineColorAttachmentDescriptor::alloc()
```

Границы Ctags · строки 1229–1232

```
1231 Возвращает NS::Object::alloc<MTL::TileRenderPipelineColorAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLTileRenderPipelineColorAttachmentDescriptor))
```

<a id="sym-1843413"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1235 · function

```
_MTL_INLINE MTL::TileRenderPipelineColorAttachmentDescriptor * MTL::TileRenderPipelineColorAttachmentDescriptor::init()
```

Границы Ctags · строки 1235–1238

```
1237 Возвращает NS::Object::init<MTL::TileRenderPipelineColorAttachmentDescriptor>()
```

<a id="sym-1843414"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1241 · function

```
_MTL_INLINE MTL::PixelFormat MTL::TileRenderPipelineColorAttachmentDescriptor::pixelFormat() const
```

Границы Ctags · строки 1241–1244

```
1243 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(pixelFormat))
```

<a id="sym-1843415"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptor::setPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1246 · function

```
_MTL_INLINE void MTL::TileRenderPipelineColorAttachmentDescriptor::setPixelFormat(MTL::PixelFormat pixelFormat)
```

Границы Ctags · строки 1246–1249

```
1248 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPixelFormat_), pixelFormat)
```

<a id="sym-1843416"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1252 · function

```
_MTL_INLINE MTL::TileRenderPipelineColorAttachmentDescriptorArray * MTL::TileRenderPipelineColorAttachmentDescriptorArray::alloc()
```

Границы Ctags · строки 1252–1255

```
1254 Возвращает NS::Object::alloc<MTL::TileRenderPipelineColorAttachmentDescriptorArray>(_MTL_PRIVATE_CLS(MTLTileRenderPipelineColorAttachmentDescriptorArray))
```

<a id="sym-1843417"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1258 · function

```
_MTL_INLINE MTL::TileRenderPipelineColorAttachmentDescriptorArray * MTL::TileRenderPipelineColorAttachmentDescriptorArray::init()
```

Границы Ctags · строки 1258–1261

```
1260 Возвращает NS::Object::init<MTL::TileRenderPipelineColorAttachmentDescriptorArray>()
```

<a id="sym-1843418"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1264 · function

```
_MTL_INLINE MTL::TileRenderPipelineColorAttachmentDescriptor * MTL::TileRenderPipelineColorAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

Границы Ctags · строки 1264–1267

```
1266 Возвращает Object::sendMessage<MTL::TileRenderPipelineColorAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), attachmentIndex)
```

<a id="sym-1843419"></a>

## MTL::TileRenderPipelineColorAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1270 · function

```
_MTL_INLINE void MTL::TileRenderPipelineColorAttachmentDescriptorArray::setObject(const MTL::TileRenderPipelineColorAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Границы Ctags · строки 1270–1273

```
1272 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attachment, attachmentIndex)
```

<a id="sym-1843420"></a>

## MTL::TileRenderPipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1276 · function

```
_MTL_INLINE MTL::TileRenderPipelineDescriptor * MTL::TileRenderPipelineDescriptor::alloc()
```

Границы Ctags · строки 1276–1279

```
1278 Возвращает NS::Object::alloc<MTL::TileRenderPipelineDescriptor>(_MTL_PRIVATE_CLS(MTLTileRenderPipelineDescriptor))
```

<a id="sym-1843421"></a>

## MTL::TileRenderPipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1282 · function

```
_MTL_INLINE MTL::TileRenderPipelineDescriptor * MTL::TileRenderPipelineDescriptor::init()
```

Границы Ctags · строки 1282–1285

```
1284 Возвращает NS::Object::init<MTL::TileRenderPipelineDescriptor>()
```

<a id="sym-1843422"></a>

## MTL::TileRenderPipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1288 · function

```
_MTL_INLINE NS::String * MTL::TileRenderPipelineDescriptor::label() const
```

Границы Ctags · строки 1288–1291

```
1290 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843423"></a>

## MTL::TileRenderPipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1293 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 1293–1296

```
1295 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1843424"></a>

## MTL::TileRenderPipelineDescriptor::tileFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1299 · function

```
_MTL_INLINE MTL::Function * MTL::TileRenderPipelineDescriptor::tileFunction() const
```

Границы Ctags · строки 1299–1302

```
1301 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(tileFunction))
```

<a id="sym-1843425"></a>

## MTL::TileRenderPipelineDescriptor::setTileFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1304 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setTileFunction(const MTL::Function * tileFunction)
```

Границы Ctags · строки 1304–1307

```
1306 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTileFunction_), tileFunction)
```

<a id="sym-1843426"></a>

## MTL::TileRenderPipelineDescriptor::rasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1310 · function

```
_MTL_INLINE NS::UInteger MTL::TileRenderPipelineDescriptor::rasterSampleCount() const
```

Границы Ctags · строки 1310–1313

```
1312 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(rasterSampleCount))
```

<a id="sym-1843427"></a>

## MTL::TileRenderPipelineDescriptor::setRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1315 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setRasterSampleCount(NS::UInteger rasterSampleCount)
```

Границы Ctags · строки 1315–1318

```
1317 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRasterSampleCount_), rasterSampleCount)
```

<a id="sym-1843428"></a>

## MTL::TileRenderPipelineDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1321 · function

```
_MTL_INLINE MTL::TileRenderPipelineColorAttachmentDescriptorArray * MTL::TileRenderPipelineDescriptor::colorAttachments() const
```

Границы Ctags · строки 1321–1324

```
1323 Возвращает Object::sendMessage<MTL::TileRenderPipelineColorAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(colorAttachments))
```

<a id="sym-1843429"></a>

## MTL::TileRenderPipelineDescriptor::threadgroupSizeMatchesTileSize

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1327 · function

```
_MTL_INLINE bool MTL::TileRenderPipelineDescriptor::threadgroupSizeMatchesTileSize() const
```

Границы Ctags · строки 1327–1330

```
1329 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(threadgroupSizeMatchesTileSize))
```

<a id="sym-1843430"></a>

## MTL::TileRenderPipelineDescriptor::setThreadgroupSizeMatchesTileSize

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1332 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setThreadgroupSizeMatchesTileSize(bool threadgroupSizeMatchesTileSize)
```

Границы Ctags · строки 1332–1335

```
1334 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setThreadgroupSizeMatchesTileSize_), threadgroupSizeMatchesTileSize)
```

<a id="sym-1843431"></a>

## MTL::TileRenderPipelineDescriptor::tileBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1338 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::TileRenderPipelineDescriptor::tileBuffers() const
```

Границы Ctags · строки 1338–1341

```
1340 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(tileBuffers))
```

<a id="sym-1843432"></a>

## MTL::TileRenderPipelineDescriptor::maxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1344 · function

```
_MTL_INLINE NS::UInteger MTL::TileRenderPipelineDescriptor::maxTotalThreadsPerThreadgroup() const
```

Границы Ctags · строки 1344–1347

```
1346 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerThreadgroup))
```

<a id="sym-1843433"></a>

## MTL::TileRenderPipelineDescriptor::setMaxTotalThreadsPerThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1349 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setMaxTotalThreadsPerThreadgroup(NS::UInteger maxTotalThreadsPerThreadgroup)
```

Границы Ctags · строки 1349–1352

```
1351 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTotalThreadsPerThreadgroup_), maxTotalThreadsPerThreadgroup)
```

<a id="sym-1843434"></a>

## MTL::TileRenderPipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1355 · function

```
_MTL_INLINE NS::Array * MTL::TileRenderPipelineDescriptor::binaryArchives() const
```

Границы Ctags · строки 1355–1358

```
1357 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryArchives))
```

<a id="sym-1843435"></a>

## MTL::TileRenderPipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1360 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Границы Ctags · строки 1360–1363

```
1362 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryArchives_), binaryArchives)
```

<a id="sym-1843436"></a>

## MTL::TileRenderPipelineDescriptor::preloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1366 · function

```
_MTL_INLINE NS::Array * MTL::TileRenderPipelineDescriptor::preloadedLibraries() const
```

Границы Ctags · строки 1366–1369

```
1368 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(preloadedLibraries))
```

<a id="sym-1843437"></a>

## MTL::TileRenderPipelineDescriptor::setPreloadedLibraries

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1371 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setPreloadedLibraries(const NS::Array * preloadedLibraries)
```

Границы Ctags · строки 1371–1374

```
1373 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPreloadedLibraries_), preloadedLibraries)
```

<a id="sym-1843438"></a>

## MTL::TileRenderPipelineDescriptor::linkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1377 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::TileRenderPipelineDescriptor::linkedFunctions() const
```

Границы Ctags · строки 1377–1380

```
1379 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(linkedFunctions))
```

<a id="sym-1843439"></a>

## MTL::TileRenderPipelineDescriptor::setLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1382 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setLinkedFunctions(const MTL::LinkedFunctions * linkedFunctions)
```

Границы Ctags · строки 1382–1385

```
1384 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLinkedFunctions_), linkedFunctions)
```

<a id="sym-1843440"></a>

## MTL::TileRenderPipelineDescriptor::supportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1388 · function

```
_MTL_INLINE bool MTL::TileRenderPipelineDescriptor::supportAddingBinaryFunctions() const
```

Границы Ctags · строки 1388–1391

```
1390 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportAddingBinaryFunctions))
```

<a id="sym-1843441"></a>

## MTL::TileRenderPipelineDescriptor::setSupportAddingBinaryFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1393 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setSupportAddingBinaryFunctions(bool supportAddingBinaryFunctions)
```

Границы Ctags · строки 1393–1396

```
1395 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportAddingBinaryFunctions_), supportAddingBinaryFunctions)
```

<a id="sym-1843442"></a>

## MTL::TileRenderPipelineDescriptor::maxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1399 · function

```
_MTL_INLINE NS::UInteger MTL::TileRenderPipelineDescriptor::maxCallStackDepth() const
```

Границы Ctags · строки 1399–1402

```
1401 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxCallStackDepth))
```

<a id="sym-1843443"></a>

## MTL::TileRenderPipelineDescriptor::setMaxCallStackDepth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1404 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setMaxCallStackDepth(NS::UInteger maxCallStackDepth)
```

Границы Ctags · строки 1404–1407

```
1406 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxCallStackDepth_), maxCallStackDepth)
```

<a id="sym-1843444"></a>

## MTL::TileRenderPipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1410 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::reset()
```

Границы Ctags · строки 1410–1413

```
1412 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1843445"></a>

## MTL::TileRenderPipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1416 · function

```
_MTL_INLINE MTL::ShaderValidation MTL::TileRenderPipelineDescriptor::shaderValidation() const
```

Границы Ctags · строки 1416–1419

```
1418 Возвращает Object::sendMessage<MTL::ShaderValidation>(this, _MTL_PRIVATE_SEL(shaderValidation))
```

<a id="sym-1843446"></a>

## MTL::TileRenderPipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1421 · function

```
_MTL_INLINE void MTL::TileRenderPipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Границы Ctags · строки 1421–1424

```
1423 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setShaderValidation_), shaderValidation)
```

<a id="sym-1843447"></a>

## MTL::MeshRenderPipelineDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1427 · function

```
_MTL_INLINE MTL::MeshRenderPipelineDescriptor * MTL::MeshRenderPipelineDescriptor::alloc()
```

Границы Ctags · строки 1427–1430

```
1429 Возвращает NS::Object::alloc<MTL::MeshRenderPipelineDescriptor>(_MTL_PRIVATE_CLS(MTLMeshRenderPipelineDescriptor))
```

<a id="sym-1843448"></a>

## MTL::MeshRenderPipelineDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1433 · function

```
_MTL_INLINE MTL::MeshRenderPipelineDescriptor * MTL::MeshRenderPipelineDescriptor::init()
```

Границы Ctags · строки 1433–1436

```
1435 Возвращает NS::Object::init<MTL::MeshRenderPipelineDescriptor>()
```

<a id="sym-1843449"></a>

## MTL::MeshRenderPipelineDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1439 · function

```
_MTL_INLINE NS::String * MTL::MeshRenderPipelineDescriptor::label() const
```

Границы Ctags · строки 1439–1442

```
1441 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843450"></a>

## MTL::MeshRenderPipelineDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1444 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 1444–1447

```
1446 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1843451"></a>

## MTL::MeshRenderPipelineDescriptor::objectFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1450 · function

```
_MTL_INLINE MTL::Function * MTL::MeshRenderPipelineDescriptor::objectFunction() const
```

Границы Ctags · строки 1450–1453

```
1452 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(objectFunction))
```

<a id="sym-1843452"></a>

## MTL::MeshRenderPipelineDescriptor::setObjectFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1455 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setObjectFunction(const MTL::Function * objectFunction)
```

Границы Ctags · строки 1455–1458

```
1457 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectFunction_), objectFunction)
```

<a id="sym-1843453"></a>

## MTL::MeshRenderPipelineDescriptor::meshFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1461 · function

```
_MTL_INLINE MTL::Function * MTL::MeshRenderPipelineDescriptor::meshFunction() const
```

Границы Ctags · строки 1461–1464

```
1463 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(meshFunction))
```

<a id="sym-1843454"></a>

## MTL::MeshRenderPipelineDescriptor::setMeshFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1466 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMeshFunction(const MTL::Function * meshFunction)
```

Границы Ctags · строки 1466–1469

```
1468 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshFunction_), meshFunction)
```

<a id="sym-1843455"></a>

## MTL::MeshRenderPipelineDescriptor::fragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1472 · function

```
_MTL_INLINE MTL::Function * MTL::MeshRenderPipelineDescriptor::fragmentFunction() const
```

Границы Ctags · строки 1472–1475

```
1474 Возвращает Object::sendMessage<MTL::Function*>(this, _MTL_PRIVATE_SEL(fragmentFunction))
```

<a id="sym-1843456"></a>

## MTL::MeshRenderPipelineDescriptor::setFragmentFunction

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1477 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setFragmentFunction(const MTL::Function * fragmentFunction)
```

Границы Ctags · строки 1477–1480

```
1479 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentFunction_), fragmentFunction)
```

<a id="sym-1843457"></a>

## MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerObjectThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1483 · function

```
_MTL_INLINE NS::UInteger MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerObjectThreadgroup() const
```

Границы Ctags · строки 1483–1486

```
1485 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerObjectThreadgroup))
```

<a id="sym-1843458"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerObjectThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1488 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerObjectThreadgroup(NS::UInteger maxTotalThreadsPerObjectThreadgroup)
```

Границы Ctags · строки 1488–1491

```
1490 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTotalThreadsPerObjectThreadgroup_), maxTotalThreadsPerObjectThreadgroup)
```

<a id="sym-1843459"></a>

## MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerMeshThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1494 · function

```
_MTL_INLINE NS::UInteger MTL::MeshRenderPipelineDescriptor::maxTotalThreadsPerMeshThreadgroup() const
```

Границы Ctags · строки 1494–1497

```
1496 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadsPerMeshThreadgroup))
```

<a id="sym-1843460"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerMeshThreadgroup

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1499 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadsPerMeshThreadgroup(NS::UInteger maxTotalThreadsPerMeshThreadgroup)
```

Границы Ctags · строки 1499–1502

```
1501 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTotalThreadsPerMeshThreadgroup_), maxTotalThreadsPerMeshThreadgroup)
```

<a id="sym-1843461"></a>

## MTL::MeshRenderPipelineDescriptor::objectThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1505 · function

```
_MTL_INLINE bool MTL::MeshRenderPipelineDescriptor::objectThreadgroupSizeIsMultipleOfThreadExecutionWidth() const
```

Границы Ctags · строки 1505–1508

```
1507 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(objectThreadgroupSizeIsMultipleOfThreadExecutionWidth))
```

<a id="sym-1843462"></a>

## MTL::MeshRenderPipelineDescriptor::setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1510 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth(bool objectThreadgroupSizeIsMultipleOfThreadExecutionWidth)
```

Границы Ctags · строки 1510–1513

```
1512 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectThreadgroupSizeIsMultipleOfThreadExecutionWidth_), objectThreadgroupSizeIsMultipleOfThreadExecutionWidth)
```

<a id="sym-1843463"></a>

## MTL::MeshRenderPipelineDescriptor::meshThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1516 · function

```
_MTL_INLINE bool MTL::MeshRenderPipelineDescriptor::meshThreadgroupSizeIsMultipleOfThreadExecutionWidth() const
```

Границы Ctags · строки 1516–1519

```
1518 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(meshThreadgroupSizeIsMultipleOfThreadExecutionWidth))
```

<a id="sym-1843464"></a>

## MTL::MeshRenderPipelineDescriptor::setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1521 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth(bool meshThreadgroupSizeIsMultipleOfThreadExecutionWidth)
```

Границы Ctags · строки 1521–1524

```
1523 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshThreadgroupSizeIsMultipleOfThreadExecutionWidth_), meshThreadgroupSizeIsMultipleOfThreadExecutionWidth)
```

<a id="sym-1843465"></a>

## MTL::MeshRenderPipelineDescriptor::payloadMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1527 · function

```
_MTL_INLINE NS::UInteger MTL::MeshRenderPipelineDescriptor::payloadMemoryLength() const
```

Границы Ctags · строки 1527–1530

```
1529 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(payloadMemoryLength))
```

<a id="sym-1843466"></a>

## MTL::MeshRenderPipelineDescriptor::setPayloadMemoryLength

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1532 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setPayloadMemoryLength(NS::UInteger payloadMemoryLength)
```

Границы Ctags · строки 1532–1535

```
1534 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPayloadMemoryLength_), payloadMemoryLength)
```

<a id="sym-1843467"></a>

## MTL::MeshRenderPipelineDescriptor::maxTotalThreadgroupsPerMeshGrid

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1538 · function

```
_MTL_INLINE NS::UInteger MTL::MeshRenderPipelineDescriptor::maxTotalThreadgroupsPerMeshGrid() const
```

Границы Ctags · строки 1538–1541

```
1540 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxTotalThreadgroupsPerMeshGrid))
```

<a id="sym-1843468"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadgroupsPerMeshGrid

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1543 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMaxTotalThreadgroupsPerMeshGrid(NS::UInteger maxTotalThreadgroupsPerMeshGrid)
```

Границы Ctags · строки 1543–1546

```
1545 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxTotalThreadgroupsPerMeshGrid_), maxTotalThreadgroupsPerMeshGrid)
```

<a id="sym-1843469"></a>

## MTL::MeshRenderPipelineDescriptor::objectBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1549 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::MeshRenderPipelineDescriptor::objectBuffers() const
```

Границы Ctags · строки 1549–1552

```
1551 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(objectBuffers))
```

<a id="sym-1843470"></a>

## MTL::MeshRenderPipelineDescriptor::meshBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1555 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::MeshRenderPipelineDescriptor::meshBuffers() const
```

Границы Ctags · строки 1555–1558

```
1557 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(meshBuffers))
```

<a id="sym-1843471"></a>

## MTL::MeshRenderPipelineDescriptor::fragmentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1561 · function

```
_MTL_INLINE MTL::PipelineBufferDescriptorArray * MTL::MeshRenderPipelineDescriptor::fragmentBuffers() const
```

Границы Ctags · строки 1561–1564

```
1563 Возвращает Object::sendMessage<MTL::PipelineBufferDescriptorArray*>(this, _MTL_PRIVATE_SEL(fragmentBuffers))
```

<a id="sym-1843472"></a>

## MTL::MeshRenderPipelineDescriptor::rasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1567 · function

```
_MTL_INLINE NS::UInteger MTL::MeshRenderPipelineDescriptor::rasterSampleCount() const
```

Границы Ctags · строки 1567–1570

```
1569 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(rasterSampleCount))
```

<a id="sym-1843473"></a>

## MTL::MeshRenderPipelineDescriptor::setRasterSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1572 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setRasterSampleCount(NS::UInteger rasterSampleCount)
```

Границы Ctags · строки 1572–1575

```
1574 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRasterSampleCount_), rasterSampleCount)
```

<a id="sym-1843474"></a>

## MTL::MeshRenderPipelineDescriptor::alphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1578 · function

```
_MTL_INLINE bool MTL::MeshRenderPipelineDescriptor::alphaToCoverageEnabled() const
```

Границы Ctags · строки 1578–1581

```
1580 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isAlphaToCoverageEnabled))
```

<a id="sym-1843475"></a>

## MTL::MeshRenderPipelineDescriptor::setAlphaToCoverageEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1583 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setAlphaToCoverageEnabled(bool alphaToCoverageEnabled)
```

Границы Ctags · строки 1583–1586

```
1585 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAlphaToCoverageEnabled_), alphaToCoverageEnabled)
```

<a id="sym-1843476"></a>

## MTL::MeshRenderPipelineDescriptor::alphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1589 · function

```
_MTL_INLINE bool MTL::MeshRenderPipelineDescriptor::alphaToOneEnabled() const
```

Границы Ctags · строки 1589–1592

```
1591 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isAlphaToOneEnabled))
```

<a id="sym-1843477"></a>

## MTL::MeshRenderPipelineDescriptor::setAlphaToOneEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1594 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setAlphaToOneEnabled(bool alphaToOneEnabled)
```

Границы Ctags · строки 1594–1597

```
1596 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAlphaToOneEnabled_), alphaToOneEnabled)
```

<a id="sym-1843478"></a>

## MTL::MeshRenderPipelineDescriptor::rasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1600 · function

```
_MTL_INLINE bool MTL::MeshRenderPipelineDescriptor::rasterizationEnabled() const
```

Границы Ctags · строки 1600–1603

```
1602 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isRasterizationEnabled))
```

<a id="sym-1843479"></a>

## MTL::MeshRenderPipelineDescriptor::setRasterizationEnabled

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1605 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setRasterizationEnabled(bool rasterizationEnabled)
```

Границы Ctags · строки 1605–1608

```
1607 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRasterizationEnabled_), rasterizationEnabled)
```

<a id="sym-1843480"></a>

## MTL::MeshRenderPipelineDescriptor::maxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1611 · function

```
_MTL_INLINE NS::UInteger MTL::MeshRenderPipelineDescriptor::maxVertexAmplificationCount() const
```

Границы Ctags · строки 1611–1614

```
1613 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxVertexAmplificationCount))
```

<a id="sym-1843481"></a>

## MTL::MeshRenderPipelineDescriptor::setMaxVertexAmplificationCount

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1616 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMaxVertexAmplificationCount(NS::UInteger maxVertexAmplificationCount)
```

Границы Ctags · строки 1616–1619

```
1618 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxVertexAmplificationCount_), maxVertexAmplificationCount)
```

<a id="sym-1843482"></a>

## MTL::MeshRenderPipelineDescriptor::colorAttachments

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1622 · function

```
_MTL_INLINE MTL::RenderPipelineColorAttachmentDescriptorArray * MTL::MeshRenderPipelineDescriptor::colorAttachments() const
```

Границы Ctags · строки 1622–1625

```
1624 Возвращает Object::sendMessage<MTL::RenderPipelineColorAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(colorAttachments))
```

<a id="sym-1843483"></a>

## MTL::MeshRenderPipelineDescriptor::depthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1628 · function

```
_MTL_INLINE MTL::PixelFormat MTL::MeshRenderPipelineDescriptor::depthAttachmentPixelFormat() const
```

Границы Ctags · строки 1628–1631

```
1630 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(depthAttachmentPixelFormat))
```

<a id="sym-1843484"></a>

## MTL::MeshRenderPipelineDescriptor::setDepthAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1633 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setDepthAttachmentPixelFormat(MTL::PixelFormat depthAttachmentPixelFormat)
```

Границы Ctags · строки 1633–1636

```
1635 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepthAttachmentPixelFormat_), depthAttachmentPixelFormat)
```

<a id="sym-1843485"></a>

## MTL::MeshRenderPipelineDescriptor::stencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1639 · function

```
_MTL_INLINE MTL::PixelFormat MTL::MeshRenderPipelineDescriptor::stencilAttachmentPixelFormat() const
```

Границы Ctags · строки 1639–1642

```
1641 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(stencilAttachmentPixelFormat))
```

<a id="sym-1843486"></a>

## MTL::MeshRenderPipelineDescriptor::setStencilAttachmentPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1644 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setStencilAttachmentPixelFormat(MTL::PixelFormat stencilAttachmentPixelFormat)
```

Границы Ctags · строки 1644–1647

```
1646 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStencilAttachmentPixelFormat_), stencilAttachmentPixelFormat)
```

<a id="sym-1843487"></a>

## MTL::MeshRenderPipelineDescriptor::supportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1650 · function

```
_MTL_INLINE bool MTL::MeshRenderPipelineDescriptor::supportIndirectCommandBuffers() const
```

Границы Ctags · строки 1650–1653

```
1652 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportIndirectCommandBuffers))
```

<a id="sym-1843488"></a>

## MTL::MeshRenderPipelineDescriptor::setSupportIndirectCommandBuffers

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1655 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setSupportIndirectCommandBuffers(bool supportIndirectCommandBuffers)
```

Границы Ctags · строки 1655–1658

```
1657 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportIndirectCommandBuffers_), supportIndirectCommandBuffers)
```

<a id="sym-1843489"></a>

## MTL::MeshRenderPipelineDescriptor::binaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1661 · function

```
_MTL_INLINE NS::Array * MTL::MeshRenderPipelineDescriptor::binaryArchives() const
```

Границы Ctags · строки 1661–1664

```
1663 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(binaryArchives))
```

<a id="sym-1843490"></a>

## MTL::MeshRenderPipelineDescriptor::setBinaryArchives

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1666 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setBinaryArchives(const NS::Array * binaryArchives)
```

Границы Ctags · строки 1666–1669

```
1668 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBinaryArchives_), binaryArchives)
```

<a id="sym-1843491"></a>

## MTL::MeshRenderPipelineDescriptor::objectLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1672 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::MeshRenderPipelineDescriptor::objectLinkedFunctions() const
```

Границы Ctags · строки 1672–1675

```
1674 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(objectLinkedFunctions))
```

<a id="sym-1843492"></a>

## MTL::MeshRenderPipelineDescriptor::setObjectLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1677 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setObjectLinkedFunctions(const MTL::LinkedFunctions * objectLinkedFunctions)
```

Границы Ctags · строки 1677–1680

```
1679 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObjectLinkedFunctions_), objectLinkedFunctions)
```

<a id="sym-1843493"></a>

## MTL::MeshRenderPipelineDescriptor::meshLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1683 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::MeshRenderPipelineDescriptor::meshLinkedFunctions() const
```

Границы Ctags · строки 1683–1686

```
1685 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(meshLinkedFunctions))
```

<a id="sym-1843494"></a>

## MTL::MeshRenderPipelineDescriptor::setMeshLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1688 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setMeshLinkedFunctions(const MTL::LinkedFunctions * meshLinkedFunctions)
```

Границы Ctags · строки 1688–1691

```
1690 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMeshLinkedFunctions_), meshLinkedFunctions)
```

<a id="sym-1843495"></a>

## MTL::MeshRenderPipelineDescriptor::fragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1694 · function

```
_MTL_INLINE MTL::LinkedFunctions * MTL::MeshRenderPipelineDescriptor::fragmentLinkedFunctions() const
```

Границы Ctags · строки 1694–1697

```
1696 Возвращает Object::sendMessage<MTL::LinkedFunctions*>(this, _MTL_PRIVATE_SEL(fragmentLinkedFunctions))
```

<a id="sym-1843496"></a>

## MTL::MeshRenderPipelineDescriptor::setFragmentLinkedFunctions

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1699 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setFragmentLinkedFunctions(const MTL::LinkedFunctions * fragmentLinkedFunctions)
```

Границы Ctags · строки 1699–1702

```
1701 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFragmentLinkedFunctions_), fragmentLinkedFunctions)
```

<a id="sym-1843497"></a>

## MTL::MeshRenderPipelineDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1705 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::reset()
```

Границы Ctags · строки 1705–1708

```
1707 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1843498"></a>

## MTL::MeshRenderPipelineDescriptor::shaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1711 · function

```
_MTL_INLINE MTL::ShaderValidation MTL::MeshRenderPipelineDescriptor::shaderValidation() const
```

Границы Ctags · строки 1711–1714

```
1713 Возвращает Object::sendMessage<MTL::ShaderValidation>(this, _MTL_PRIVATE_SEL(shaderValidation))
```

<a id="sym-1843499"></a>

## MTL::MeshRenderPipelineDescriptor::setShaderValidation

Source/ThirdParty/MetalCPP/Metal/MTLRenderPipeline.hpp, строка 1716 · function

```
_MTL_INLINE void MTL::MeshRenderPipelineDescriptor::setShaderValidation(MTL::ShaderValidation shaderValidation)
```

Границы Ctags · строки 1716–1719

```
1718 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setShaderValidation_), shaderValidation)
```

<a id="sym-1843500"></a>

## MTL::ResidencySetDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 34 · prototype

```
class:ResidencySetDescriptor * MTL::ResidencySetDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843520)

<a id="sym-1843501"></a>

## MTL::ResidencySetDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 36 · prototype

```
class:ResidencySetDescriptor * MTL::ResidencySetDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843521)

<a id="sym-1843502"></a>

## MTL::ResidencySetDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 38 · prototype

```
NS::String * MTL::ResidencySetDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843503"></a>

## MTL::ResidencySetDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 39 · prototype

```
void MTL::ResidencySetDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843504"></a>

## MTL::ResidencySetDescriptor::initialCapacity

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 41 · prototype

```
NS::UInteger MTL::ResidencySetDescriptor::initialCapacity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843505"></a>

## MTL::ResidencySetDescriptor::setInitialCapacity

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 42 · prototype

```
void MTL::ResidencySetDescriptor::setInitialCapacity(NS::UInteger initialCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843506"></a>

## MTL::ResidencySet::device

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 48 · prototype

```
class:Device * MTL::ResidencySet::device() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843526)

<a id="sym-1843507"></a>

## MTL::ResidencySet::label

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 50 · prototype

```
NS::String * MTL::ResidencySet::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843508"></a>

## MTL::ResidencySet::allocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 52 · prototype

```
uint64_t MTL::ResidencySet::allocatedSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843509"></a>

## MTL::ResidencySet::requestResidency

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 54 · prototype

```
void MTL::ResidencySet::requestResidency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843510"></a>

## MTL::ResidencySet::endResidency

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 56 · prototype

```
void MTL::ResidencySet::endResidency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843511"></a>

## MTL::ResidencySet::addAllocation

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 58 · prototype

```
void MTL::ResidencySet::addAllocation(const class Allocation * allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843512"></a>

## MTL::ResidencySet::addAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 60 · prototype

```
void MTL::ResidencySet::addAllocations(const class Allocation * const allocations[],NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843513"></a>

## MTL::ResidencySet::removeAllocation

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 62 · prototype

```
void MTL::ResidencySet::removeAllocation(const class Allocation * allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843514"></a>

## MTL::ResidencySet::removeAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 64 · prototype

```
void MTL::ResidencySet::removeAllocations(const class Allocation * const allocations[],NS::UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843515"></a>

## MTL::ResidencySet::removeAllAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 66 · prototype

```
void MTL::ResidencySet::removeAllAllocations()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843516"></a>

## MTL::ResidencySet::containsAllocation

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 68 · prototype

```
bool MTL::ResidencySet::containsAllocation(const class Allocation * anAllocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843517"></a>

## MTL::ResidencySet::allAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 70 · prototype

```
NS::Array * MTL::ResidencySet::allAllocations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843518"></a>

## MTL::ResidencySet::allocationCount

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 72 · prototype

```
NS::UInteger MTL::ResidencySet::allocationCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843519"></a>

## MTL::ResidencySet::commit

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 74 · prototype

```
void MTL::ResidencySet::commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843520"></a>

## MTL::ResidencySetDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 80 · function

```
_MTL_INLINE MTL::ResidencySetDescriptor * MTL::ResidencySetDescriptor::alloc()
```

Границы Ctags · строки 80–83

```
82 Возвращает NS::Object::alloc<MTL::ResidencySetDescriptor>(_MTL_PRIVATE_CLS(MTLResidencySetDescriptor))
```

<a id="sym-1843521"></a>

## MTL::ResidencySetDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 86 · function

```
_MTL_INLINE MTL::ResidencySetDescriptor * MTL::ResidencySetDescriptor::init()
```

Границы Ctags · строки 86–89

```
88 Возвращает NS::Object::init<MTL::ResidencySetDescriptor>()
```

<a id="sym-1843522"></a>

## MTL::ResidencySetDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 92 · function

```
_MTL_INLINE NS::String * MTL::ResidencySetDescriptor::label() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843523"></a>

## MTL::ResidencySetDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 97 · function

```
_MTL_INLINE void MTL::ResidencySetDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 97–100

```
99 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1843524"></a>

## MTL::ResidencySetDescriptor::initialCapacity

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 103 · function

```
_MTL_INLINE NS::UInteger MTL::ResidencySetDescriptor::initialCapacity() const
```

Границы Ctags · строки 103–106

```
105 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(initialCapacity))
```

<a id="sym-1843525"></a>

## MTL::ResidencySetDescriptor::setInitialCapacity

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 108 · function

```
_MTL_INLINE void MTL::ResidencySetDescriptor::setInitialCapacity(NS::UInteger initialCapacity)
```

Границы Ctags · строки 108–111

```
110 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setInitialCapacity_), initialCapacity)
```

<a id="sym-1843526"></a>

## MTL::ResidencySet::device

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 114 · function

```
_MTL_INLINE MTL::Device * MTL::ResidencySet::device() const
```

Границы Ctags · строки 114–117

```
116 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1843527"></a>

## MTL::ResidencySet::label

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 120 · function

```
_MTL_INLINE NS::String * MTL::ResidencySet::label() const
```

Границы Ctags · строки 120–123

```
122 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843528"></a>

## MTL::ResidencySet::allocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 126 · function

```
_MTL_INLINE uint64_t MTL::ResidencySet::allocatedSize() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Object::sendMessage<uint64_t>(this, _MTL_PRIVATE_SEL(allocatedSize))
```

<a id="sym-1843529"></a>

## MTL::ResidencySet::requestResidency

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 132 · function

```
_MTL_INLINE void MTL::ResidencySet::requestResidency()
```

Границы Ctags · строки 132–135

```
134 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(requestResidency))
```

<a id="sym-1843530"></a>

## MTL::ResidencySet::endResidency

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 138 · function

```
_MTL_INLINE void MTL::ResidencySet::endResidency()
```

Границы Ctags · строки 138–141

```
140 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(endResidency))
```

<a id="sym-1843531"></a>

## MTL::ResidencySet::addAllocation

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 144 · function

```
_MTL_INLINE void MTL::ResidencySet::addAllocation(const MTL::Allocation * allocation)
```

Границы Ctags · строки 144–147

```
146 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(addAllocation_), allocation)
```

<a id="sym-1843532"></a>

## MTL::ResidencySet::addAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 150 · function

```
_MTL_INLINE void MTL::ResidencySet::addAllocations(const MTL::Allocation * const allocations[],NS::UInteger count)
```

Границы Ctags · строки 150–153

```
152 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(addAllocations_count_), allocations, count)
```

<a id="sym-1843533"></a>

## MTL::ResidencySet::removeAllocation

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 156 · function

```
_MTL_INLINE void MTL::ResidencySet::removeAllocation(const MTL::Allocation * allocation)
```

Границы Ctags · строки 156–159

```
158 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(removeAllocation_), allocation)
```

<a id="sym-1843534"></a>

## MTL::ResidencySet::removeAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 162 · function

```
_MTL_INLINE void MTL::ResidencySet::removeAllocations(const MTL::Allocation * const allocations[],NS::UInteger count)
```

Границы Ctags · строки 162–165

```
164 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(removeAllocations_count_), allocations, count)
```

<a id="sym-1843535"></a>

## MTL::ResidencySet::removeAllAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 168 · function

```
_MTL_INLINE void MTL::ResidencySet::removeAllAllocations()
```

Границы Ctags · строки 168–171

```
170 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(removeAllAllocations))
```

<a id="sym-1843536"></a>

## MTL::ResidencySet::containsAllocation

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 174 · function

```
_MTL_INLINE bool MTL::ResidencySet::containsAllocation(const MTL::Allocation * anAllocation)
```

Границы Ctags · строки 174–177

```
176 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(containsAllocation_), anAllocation)
```

<a id="sym-1843537"></a>

## MTL::ResidencySet::allAllocations

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 180 · function

```
_MTL_INLINE NS::Array * MTL::ResidencySet::allAllocations() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Object::sendMessage<NS::Array*>(this, _MTL_PRIVATE_SEL(allAllocations))
```

<a id="sym-1843538"></a>

## MTL::ResidencySet::allocationCount

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 186 · function

```
_MTL_INLINE NS::UInteger MTL::ResidencySet::allocationCount() const
```

Границы Ctags · строки 186–189

```
188 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(allocationCount))
```

<a id="sym-1843539"></a>

## MTL::ResidencySet::commit

Source/ThirdParty/MetalCPP/Metal/MTLResidencySet.hpp, строка 192 · function

```
_MTL_INLINE void MTL::ResidencySet::commit()
```

Границы Ctags · строки 192–195

```
194 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(commit))
```

<a id="sym-1843540"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 36 · function

```
MTL::_MTL_ENUM(NS::UInteger,PurgeableState)
```

AST с фрагментами · строки 36–41

```
37 Операция — PurgeableStateKeepCurrent = 1, PurgeableStateNonVolatile = 2, PurgeableStateVolatile = 3, PurgeableStateEmpty = 4
```

<a id="sym-1843541"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 43 · function

```
MTL::_MTL_ENUM(NS::UInteger,CPUCacheMode)
```

AST с фрагментами · строки 43–46

```
44 Фрагмент с неоднозначным синтаксисом — CPUCacheModeDefaultCache = 0, CPUCacheModeWriteCombined = 1,
```

<a id="sym-1843542"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 48 · function

```
MTL::_MTL_ENUM(NS::UInteger,StorageMode)
```

AST с фрагментами · строки 48–53

```
49 Операция — StorageModeShared = 0, StorageModeManaged = 1, StorageModePrivate = 2, StorageModeMemoryless = 3
```

<a id="sym-1843543"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 55 · function

```
MTL::_MTL_ENUM(NS::UInteger,HazardTrackingMode)
```

AST с фрагментами · строки 55–59

```
56 Операция — HazardTrackingModeDefault = 0, HazardTrackingModeUntracked = 1, HazardTrackingModeTracked = 2
```

<a id="sym-1843544"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 61 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,ResourceOptions)
```

AST с фрагментами · строки 61–73

```
62 Операция — ResourceCPUCacheModeDefaultCache = 0, ResourceCPUCacheModeWriteCombined = 1, ResourceStorageModeShared = 0, ResourceStorageModeManaged = 16, ResourceStorageModePrivate = 32, ResourceStorageModeMemoryless = 48, ResourceHazardTrackingModeDefault = 0, ResourceHazardTrackingModeUntracked = 256, ResourceHazardTrackingModeTracked = 512, ResourceOptionCPUCacheModeDefault = 0, ResourceOptionCPUCacheModeWriteCombined = 1
```

<a id="sym-1843545"></a>

## MTL::Resource::label

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 78 · prototype

```
NS::String * MTL::Resource::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843546"></a>

## MTL::Resource::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 79 · prototype

```
void MTL::Resource::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843547"></a>

## MTL::Resource::device

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 81 · prototype

```
class:Device * MTL::Resource::device() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843561)

<a id="sym-1843548"></a>

## MTL::Resource::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 83 · prototype

```
MTL::CPUCacheMode MTL::Resource::cpuCacheMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843549"></a>

## MTL::Resource::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 85 · prototype

```
MTL::StorageMode MTL::Resource::storageMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843550"></a>

## MTL::Resource::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 87 · prototype

```
MTL::HazardTrackingMode MTL::Resource::hazardTrackingMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843551"></a>

## MTL::Resource::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 89 · prototype

```
MTL::ResourceOptions MTL::Resource::resourceOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843552"></a>

## MTL::Resource::setPurgeableState

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 91 · prototype

```
MTL::PurgeableState MTL::Resource::setPurgeableState(MTL::PurgeableState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843553"></a>

## MTL::Resource::heap

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 93 · prototype

```
class:Heap * MTL::Resource::heap() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843567)

<a id="sym-1843554"></a>

## MTL::Resource::heapOffset

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 95 · prototype

```
NS::UInteger MTL::Resource::heapOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843555"></a>

## MTL::Resource::allocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 97 · prototype

```
NS::UInteger MTL::Resource::allocatedSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843556"></a>

## MTL::Resource::makeAliasable

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 99 · prototype

```
void MTL::Resource::makeAliasable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843557"></a>

## MTL::Resource::isAliasable

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 101 · prototype

```
bool MTL::Resource::isAliasable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843558"></a>

## MTL::Resource::setOwner

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 103 · prototype

```
kern_return_t MTL::Resource::setOwner(task_id_token_t task_id_token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843559"></a>

## MTL::Resource::label

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 109 · function

```
_MTL_INLINE NS::String * MTL::Resource::label() const
```

Границы Ctags · строки 109–112

```
111 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843560"></a>

## MTL::Resource::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 114 · function

```
_MTL_INLINE void MTL::Resource::setLabel(const NS::String * label)
```

Границы Ctags · строки 114–117

```
116 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1843561"></a>

## MTL::Resource::device

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 120 · function

```
_MTL_INLINE MTL::Device * MTL::Resource::device() const
```

Границы Ctags · строки 120–123

```
122 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1843562"></a>

## MTL::Resource::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 126 · function

```
_MTL_INLINE MTL::CPUCacheMode MTL::Resource::cpuCacheMode() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Object::sendMessage<MTL::CPUCacheMode>(this, _MTL_PRIVATE_SEL(cpuCacheMode))
```

<a id="sym-1843563"></a>

## MTL::Resource::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 132 · function

```
_MTL_INLINE MTL::StorageMode MTL::Resource::storageMode() const
```

Границы Ctags · строки 132–135

```
134 Возвращает Object::sendMessage<MTL::StorageMode>(this, _MTL_PRIVATE_SEL(storageMode))
```

<a id="sym-1843564"></a>

## MTL::Resource::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 138 · function

```
_MTL_INLINE MTL::HazardTrackingMode MTL::Resource::hazardTrackingMode() const
```

Границы Ctags · строки 138–141

```
140 Возвращает Object::sendMessage<MTL::HazardTrackingMode>(this, _MTL_PRIVATE_SEL(hazardTrackingMode))
```

<a id="sym-1843565"></a>

## MTL::Resource::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 144 · function

```
_MTL_INLINE MTL::ResourceOptions MTL::Resource::resourceOptions() const
```

Границы Ctags · строки 144–147

```
146 Возвращает Object::sendMessage<MTL::ResourceOptions>(this, _MTL_PRIVATE_SEL(resourceOptions))
```

<a id="sym-1843566"></a>

## MTL::Resource::setPurgeableState

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 150 · function

```
_MTL_INLINE MTL::PurgeableState MTL::Resource::setPurgeableState(MTL::PurgeableState state)
```

Границы Ctags · строки 150–153

```
152 Возвращает Object::sendMessage<MTL::PurgeableState>(this, _MTL_PRIVATE_SEL(setPurgeableState_), state)
```

<a id="sym-1843567"></a>

## MTL::Resource::heap

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 156 · function

```
_MTL_INLINE MTL::Heap * MTL::Resource::heap() const
```

Границы Ctags · строки 156–159

```
158 Возвращает Object::sendMessage<MTL::Heap*>(this, _MTL_PRIVATE_SEL(heap))
```

<a id="sym-1843568"></a>

## MTL::Resource::heapOffset

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 162 · function

```
_MTL_INLINE NS::UInteger MTL::Resource::heapOffset() const
```

Границы Ctags · строки 162–165

```
164 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(heapOffset))
```

<a id="sym-1843569"></a>

## MTL::Resource::allocatedSize

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 168 · function

```
_MTL_INLINE NS::UInteger MTL::Resource::allocatedSize() const
```

Границы Ctags · строки 168–171

```
170 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(allocatedSize))
```

<a id="sym-1843570"></a>

## MTL::Resource::makeAliasable

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 174 · function

```
_MTL_INLINE void MTL::Resource::makeAliasable()
```

Границы Ctags · строки 174–177

```
176 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(makeAliasable))
```

<a id="sym-1843571"></a>

## MTL::Resource::isAliasable

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 180 · function

```
_MTL_INLINE bool MTL::Resource::isAliasable()
```

Границы Ctags · строки 180–183

```
182 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isAliasable))
```

<a id="sym-1843572"></a>

## MTL::Resource::setOwner

Source/ThirdParty/MetalCPP/Metal/MTLResource.hpp, строка 186 · function

```
_MTL_INLINE kern_return_t MTL::Resource::setOwner(task_id_token_t task_id_token)
```

Границы Ctags · строки 186–189

```
188 Возвращает Object::sendMessage<kern_return_t>(this, _MTL_PRIVATE_SEL(setOwnerWithIdentity_), task_id_token)
```

<a id="sym-1843573"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 34 · function

```
MTL::_MTL_ENUM(NS::UInteger,SparseTextureMappingMode)
```

AST с фрагментами · строки 34–37

```
35 Фрагмент с неоднозначным синтаксисом — SparseTextureMappingModeMap = 0, SparseTextureMappingModeUnmap = 1,
```

<a id="sym-1843574"></a>

## MTL::ResourceStateCommandEncoder::updateTextureMappings

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 54 · prototype

```
void MTL::ResourceStateCommandEncoder::updateTextureMappings(const class Texture * texture,const MTL::SparseTextureMappingMode mode,const MTL::Region * regions,const NS::UInteger * mipLevels,const NS::UInteger * slices,NS::UInteger numRegions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843575"></a>

## MTL::ResourceStateCommandEncoder::updateTextureMapping

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 56 · prototype

```
void MTL::ResourceStateCommandEncoder::updateTextureMapping(const class Texture * texture,const MTL::SparseTextureMappingMode mode,const MTL::Region region,const NS::UInteger mipLevel,const NS::UInteger slice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843576"></a>

## MTL::ResourceStateCommandEncoder::updateTextureMapping

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 58 · prototype

```
void MTL::ResourceStateCommandEncoder::updateTextureMapping(const class Texture * texture,const MTL::SparseTextureMappingMode mode,const class Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843577"></a>

## MTL::ResourceStateCommandEncoder::updateFence

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 60 · prototype

```
void MTL::ResourceStateCommandEncoder::updateFence(const class Fence * fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843578"></a>

## MTL::ResourceStateCommandEncoder::waitForFence

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 62 · prototype

```
void MTL::ResourceStateCommandEncoder::waitForFence(const class Fence * fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843579"></a>

## MTL::ResourceStateCommandEncoder::moveTextureMappingsFromTexture

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 64 · prototype

```
void MTL::ResourceStateCommandEncoder::moveTextureMappingsFromTexture(const class Texture * sourceTexture,NS::UInteger sourceSlice,NS::UInteger sourceLevel,MTL::Origin sourceOrigin,MTL::Size sourceSize,const class Texture * destinationTexture,NS::UInteger destinationSlice,NS::UInteger destinationLevel,MTL::Origin destinationOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843580"></a>

## MTL::ResourceStateCommandEncoder::updateTextureMappings

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 70 · function

```
_MTL_INLINE void MTL::ResourceStateCommandEncoder::updateTextureMappings(const MTL::Texture * texture,const MTL::SparseTextureMappingMode mode,const MTL::Region * regions,const NS::UInteger * mipLevels,const NS::UInteger * slices,NS::UInteger numRegions)
```

Границы Ctags · строки 70–73

```
72 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(updateTextureMappings_mode_regions_mipLevels_slices_numRegions_), texture, mode, regions, mipLevels, slices, numRegions)
```

<a id="sym-1843581"></a>

## MTL::ResourceStateCommandEncoder::updateTextureMapping

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 76 · function

```
_MTL_INLINE void MTL::ResourceStateCommandEncoder::updateTextureMapping(const MTL::Texture * texture,const MTL::SparseTextureMappingMode mode,const MTL::Region region,const NS::UInteger mipLevel,const NS::UInteger slice)
```

Границы Ctags · строки 76–79

```
78 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(updateTextureMapping_mode_region_mipLevel_slice_), texture, mode, region, mipLevel, slice)
```

<a id="sym-1843582"></a>

## MTL::ResourceStateCommandEncoder::updateTextureMapping

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 82 · function

```
_MTL_INLINE void MTL::ResourceStateCommandEncoder::updateTextureMapping(const MTL::Texture * texture,const MTL::SparseTextureMappingMode mode,const MTL::Buffer * indirectBuffer,NS::UInteger indirectBufferOffset)
```

Границы Ctags · строки 82–85

```
84 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(updateTextureMapping_mode_indirectBuffer_indirectBufferOffset_), texture, mode, indirectBuffer, indirectBufferOffset)
```

<a id="sym-1843583"></a>

## MTL::ResourceStateCommandEncoder::updateFence

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 88 · function

```
_MTL_INLINE void MTL::ResourceStateCommandEncoder::updateFence(const MTL::Fence * fence)
```

Границы Ctags · строки 88–91

```
90 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(updateFence_), fence)
```

<a id="sym-1843584"></a>

## MTL::ResourceStateCommandEncoder::waitForFence

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 94 · function

```
_MTL_INLINE void MTL::ResourceStateCommandEncoder::waitForFence(const MTL::Fence * fence)
```

Границы Ctags · строки 94–97

```
96 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(waitForFence_), fence)
```

<a id="sym-1843585"></a>

## MTL::ResourceStateCommandEncoder::moveTextureMappingsFromTexture

Source/ThirdParty/MetalCPP/Metal/MTLResourceStateCommandEncoder.hpp, строка 100 · function

```
_MTL_INLINE void MTL::ResourceStateCommandEncoder::moveTextureMappingsFromTexture(const MTL::Texture * sourceTexture,NS::UInteger sourceSlice,NS::UInteger sourceLevel,MTL::Origin sourceOrigin,MTL::Size sourceSize,const MTL::Texture * destinationTexture,NS::UInteger destinationSlice,NS::UInteger destinationLevel,MTL::Origin destinationOrigin)
```

Границы Ctags · строки 100–103

```
102 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(moveTextureMappingsFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin_), sourceTexture, sourceSlice, sourceLevel, sourceOrigin, sourceSize, destinationTexture, destinationSlice, destinationLevel, destinationOrigin)
```

<a id="sym-1843586"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 34 · prototype

```
class:ResourceStatePassSampleBufferAttachmentDescriptor * MTL::ResourceStatePassSampleBufferAttachmentDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843602)

<a id="sym-1843587"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 36 · prototype

```
class:ResourceStatePassSampleBufferAttachmentDescriptor * MTL::ResourceStatePassSampleBufferAttachmentDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843603)

<a id="sym-1843588"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::sampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 38 · prototype

```
class:CounterSampleBuffer * MTL::ResourceStatePassSampleBufferAttachmentDescriptor::sampleBuffer() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843604)

<a id="sym-1843589"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 39 · prototype

```
void MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setSampleBuffer(const class CounterSampleBuffer * sampleBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843590"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 41 · prototype

```
NS::UInteger MTL::ResourceStatePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843591"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 42 · prototype

```
void MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex(NS::UInteger startOfEncoderSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843592"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 44 · prototype

```
NS::UInteger MTL::ResourceStatePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843593"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 45 · prototype

```
void MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex(NS::UInteger endOfEncoderSampleIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843594"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 51 · prototype

```
class:ResourceStatePassSampleBufferAttachmentDescriptorArray * MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843610)

<a id="sym-1843595"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 53 · prototype

```
class:ResourceStatePassSampleBufferAttachmentDescriptorArray * MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843611)

<a id="sym-1843596"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 55 · prototype

```
class:ResourceStatePassSampleBufferAttachmentDescriptor * MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843612)

<a id="sym-1843597"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 57 · prototype

```
void MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::setObject(const class ResourceStatePassSampleBufferAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843598"></a>

## MTL::ResourceStatePassDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 63 · prototype

```
class:ResourceStatePassDescriptor * MTL::ResourceStatePassDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843614)

<a id="sym-1843599"></a>

## MTL::ResourceStatePassDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 65 · prototype

```
class:ResourceStatePassDescriptor * MTL::ResourceStatePassDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843615)

<a id="sym-1843600"></a>

## MTL::ResourceStatePassDescriptor::resourceStatePassDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 67 · prototype

```
class:ResourceStatePassDescriptor * MTL::ResourceStatePassDescriptor::resourceStatePassDescriptor()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843616)

<a id="sym-1843601"></a>

## MTL::ResourceStatePassDescriptor::sampleBufferAttachments

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 69 · prototype

```
class:ResourceStatePassSampleBufferAttachmentDescriptorArray * MTL::ResourceStatePassDescriptor::sampleBufferAttachments() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843617)

<a id="sym-1843602"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 75 · function

```
_MTL_INLINE MTL::ResourceStatePassSampleBufferAttachmentDescriptor * MTL::ResourceStatePassSampleBufferAttachmentDescriptor::alloc()
```

Границы Ctags · строки 75–78

```
77 Возвращает NS::Object::alloc<MTL::ResourceStatePassSampleBufferAttachmentDescriptor>(_MTL_PRIVATE_CLS(MTLResourceStatePassSampleBufferAttachmentDescriptor))
```

<a id="sym-1843603"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 81 · function

```
_MTL_INLINE MTL::ResourceStatePassSampleBufferAttachmentDescriptor * MTL::ResourceStatePassSampleBufferAttachmentDescriptor::init()
```

Границы Ctags · строки 81–84

```
83 Возвращает NS::Object::init<MTL::ResourceStatePassSampleBufferAttachmentDescriptor>()
```

<a id="sym-1843604"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::sampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 87 · function

```
_MTL_INLINE MTL::CounterSampleBuffer * MTL::ResourceStatePassSampleBufferAttachmentDescriptor::sampleBuffer() const
```

Границы Ctags · строки 87–90

```
89 Возвращает Object::sendMessage<MTL::CounterSampleBuffer*>(this, _MTL_PRIVATE_SEL(sampleBuffer))
```

<a id="sym-1843605"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setSampleBuffer

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 92 · function

```
_MTL_INLINE void MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setSampleBuffer(const MTL::CounterSampleBuffer * sampleBuffer)
```

Границы Ctags · строки 92–95

```
94 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleBuffer_), sampleBuffer)
```

<a id="sym-1843606"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 98 · function

```
_MTL_INLINE NS::UInteger MTL::ResourceStatePassSampleBufferAttachmentDescriptor::startOfEncoderSampleIndex() const
```

Границы Ctags · строки 98–101

```
100 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(startOfEncoderSampleIndex))
```

<a id="sym-1843607"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 103 · function

```
_MTL_INLINE void MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setStartOfEncoderSampleIndex(NS::UInteger startOfEncoderSampleIndex)
```

Границы Ctags · строки 103–106

```
105 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStartOfEncoderSampleIndex_), startOfEncoderSampleIndex)
```

<a id="sym-1843608"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 109 · function

```
_MTL_INLINE NS::UInteger MTL::ResourceStatePassSampleBufferAttachmentDescriptor::endOfEncoderSampleIndex() const
```

Границы Ctags · строки 109–112

```
111 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(endOfEncoderSampleIndex))
```

<a id="sym-1843609"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 114 · function

```
_MTL_INLINE void MTL::ResourceStatePassSampleBufferAttachmentDescriptor::setEndOfEncoderSampleIndex(NS::UInteger endOfEncoderSampleIndex)
```

Границы Ctags · строки 114–117

```
116 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setEndOfEncoderSampleIndex_), endOfEncoderSampleIndex)
```

<a id="sym-1843610"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 120 · function

```
_MTL_INLINE MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray * MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::alloc()
```

Границы Ctags · строки 120–123

```
122 Возвращает NS::Object::alloc<MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray>(_MTL_PRIVATE_CLS(MTLResourceStatePassSampleBufferAttachmentDescriptorArray))
```

<a id="sym-1843611"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 126 · function

```
_MTL_INLINE MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray * MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::init()
```

Границы Ctags · строки 126–129

```
128 Возвращает NS::Object::init<MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray>()
```

<a id="sym-1843612"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 132 · function

```
_MTL_INLINE MTL::ResourceStatePassSampleBufferAttachmentDescriptor * MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::object(NS::UInteger attachmentIndex)
```

Границы Ctags · строки 132–135

```
134 Возвращает Object::sendMessage<MTL::ResourceStatePassSampleBufferAttachmentDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), attachmentIndex)
```

<a id="sym-1843613"></a>

## MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 138 · function

```
_MTL_INLINE void MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray::setObject(const MTL::ResourceStatePassSampleBufferAttachmentDescriptor * attachment,NS::UInteger attachmentIndex)
```

Границы Ctags · строки 138–141

```
140 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attachment, attachmentIndex)
```

<a id="sym-1843614"></a>

## MTL::ResourceStatePassDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 144 · function

```
_MTL_INLINE MTL::ResourceStatePassDescriptor * MTL::ResourceStatePassDescriptor::alloc()
```

Границы Ctags · строки 144–147

```
146 Возвращает NS::Object::alloc<MTL::ResourceStatePassDescriptor>(_MTL_PRIVATE_CLS(MTLResourceStatePassDescriptor))
```

<a id="sym-1843615"></a>

## MTL::ResourceStatePassDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 150 · function

```
_MTL_INLINE MTL::ResourceStatePassDescriptor * MTL::ResourceStatePassDescriptor::init()
```

Границы Ctags · строки 150–153

```
152 Возвращает NS::Object::init<MTL::ResourceStatePassDescriptor>()
```

<a id="sym-1843616"></a>

## MTL::ResourceStatePassDescriptor::resourceStatePassDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 156 · function

```
_MTL_INLINE MTL::ResourceStatePassDescriptor * MTL::ResourceStatePassDescriptor::resourceStatePassDescriptor()
```

Границы Ctags · строки 156–159

```
158 Возвращает Object::sendMessage<MTL::ResourceStatePassDescriptor*>(_MTL_PRIVATE_CLS(MTLResourceStatePassDescriptor), _MTL_PRIVATE_SEL(resourceStatePassDescriptor))
```

<a id="sym-1843617"></a>

## MTL::ResourceStatePassDescriptor::sampleBufferAttachments

Source/ThirdParty/MetalCPP/Metal/MTLResourceStatePass.hpp, строка 162 · function

```
_MTL_INLINE MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray * MTL::ResourceStatePassDescriptor::sampleBufferAttachments() const
```

Границы Ctags · строки 162–165

```
164 Возвращает Object::sendMessage<MTL::ResourceStatePassSampleBufferAttachmentDescriptorArray*>(this, _MTL_PRIVATE_SEL(sampleBufferAttachments))
```

<a id="sym-1843618"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 35 · function

```
MTL::_MTL_ENUM(NS::UInteger,SamplerMinMagFilter)
```

AST с фрагментами · строки 35–38

```
36 Фрагмент с неоднозначным синтаксисом — SamplerMinMagFilterNearest = 0, SamplerMinMagFilterLinear = 1,
```

<a id="sym-1843619"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 40 · function

```
MTL::_MTL_ENUM(NS::UInteger,SamplerMipFilter)
```

AST с фрагментами · строки 40–44

```
41 Операция — SamplerMipFilterNotMipmapped = 0, SamplerMipFilterNearest = 1, SamplerMipFilterLinear = 2
```

<a id="sym-1843620"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 46 · function

```
MTL::_MTL_ENUM(NS::UInteger,SamplerAddressMode)
```

AST с фрагментами · строки 46–53

```
47 Операция — SamplerAddressModeClampToEdge = 0, SamplerAddressModeMirrorClampToEdge = 1, SamplerAddressModeRepeat = 2, SamplerAddressModeMirrorRepeat = 3, SamplerAddressModeClampToZero = 4, SamplerAddressModeClampToBorderColor = 5
```

<a id="sym-1843621"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 55 · function

```
MTL::_MTL_ENUM(NS::UInteger,SamplerBorderColor)
```

AST с фрагментами · строки 55–59

```
56 Операция — SamplerBorderColorTransparentBlack = 0, SamplerBorderColorOpaqueBlack = 1, SamplerBorderColorOpaqueWhite = 2
```

<a id="sym-1843622"></a>

## MTL::SamplerDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 64 · prototype

```
class:SamplerDescriptor * MTL::SamplerDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843657)

<a id="sym-1843623"></a>

## MTL::SamplerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 66 · prototype

```
class:SamplerDescriptor * MTL::SamplerDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843658)

<a id="sym-1843624"></a>

## MTL::SamplerDescriptor::minFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 68 · prototype

```
MTL::SamplerMinMagFilter MTL::SamplerDescriptor::minFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843625"></a>

## MTL::SamplerDescriptor::setMinFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 69 · prototype

```
void MTL::SamplerDescriptor::setMinFilter(MTL::SamplerMinMagFilter minFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843626"></a>

## MTL::SamplerDescriptor::magFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 71 · prototype

```
MTL::SamplerMinMagFilter MTL::SamplerDescriptor::magFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843627"></a>

## MTL::SamplerDescriptor::setMagFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 72 · prototype

```
void MTL::SamplerDescriptor::setMagFilter(MTL::SamplerMinMagFilter magFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843628"></a>

## MTL::SamplerDescriptor::mipFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 74 · prototype

```
MTL::SamplerMipFilter MTL::SamplerDescriptor::mipFilter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843629"></a>

## MTL::SamplerDescriptor::setMipFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 75 · prototype

```
void MTL::SamplerDescriptor::setMipFilter(MTL::SamplerMipFilter mipFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843630"></a>

## MTL::SamplerDescriptor::maxAnisotropy

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 77 · prototype

```
NS::UInteger MTL::SamplerDescriptor::maxAnisotropy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843631"></a>

## MTL::SamplerDescriptor::setMaxAnisotropy

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 78 · prototype

```
void MTL::SamplerDescriptor::setMaxAnisotropy(NS::UInteger maxAnisotropy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843632"></a>

## MTL::SamplerDescriptor::sAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 80 · prototype

```
MTL::SamplerAddressMode MTL::SamplerDescriptor::sAddressMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843633"></a>

## MTL::SamplerDescriptor::setSAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 81 · prototype

```
void MTL::SamplerDescriptor::setSAddressMode(MTL::SamplerAddressMode sAddressMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843634"></a>

## MTL::SamplerDescriptor::tAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 83 · prototype

```
MTL::SamplerAddressMode MTL::SamplerDescriptor::tAddressMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843635"></a>

## MTL::SamplerDescriptor::setTAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 84 · prototype

```
void MTL::SamplerDescriptor::setTAddressMode(MTL::SamplerAddressMode tAddressMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843636"></a>

## MTL::SamplerDescriptor::rAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 86 · prototype

```
MTL::SamplerAddressMode MTL::SamplerDescriptor::rAddressMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843637"></a>

## MTL::SamplerDescriptor::setRAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 87 · prototype

```
void MTL::SamplerDescriptor::setRAddressMode(MTL::SamplerAddressMode rAddressMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843638"></a>

## MTL::SamplerDescriptor::borderColor

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 89 · prototype

```
MTL::SamplerBorderColor MTL::SamplerDescriptor::borderColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843639"></a>

## MTL::SamplerDescriptor::setBorderColor

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 90 · prototype

```
void MTL::SamplerDescriptor::setBorderColor(MTL::SamplerBorderColor borderColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843640"></a>

## MTL::SamplerDescriptor::normalizedCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 92 · prototype

```
bool MTL::SamplerDescriptor::normalizedCoordinates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843641"></a>

## MTL::SamplerDescriptor::setNormalizedCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 93 · prototype

```
void MTL::SamplerDescriptor::setNormalizedCoordinates(bool normalizedCoordinates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843642"></a>

## MTL::SamplerDescriptor::lodMinClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 95 · prototype

```
float MTL::SamplerDescriptor::lodMinClamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843643"></a>

## MTL::SamplerDescriptor::setLodMinClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 96 · prototype

```
void MTL::SamplerDescriptor::setLodMinClamp(float lodMinClamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843644"></a>

## MTL::SamplerDescriptor::lodMaxClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 98 · prototype

```
float MTL::SamplerDescriptor::lodMaxClamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843645"></a>

## MTL::SamplerDescriptor::setLodMaxClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 99 · prototype

```
void MTL::SamplerDescriptor::setLodMaxClamp(float lodMaxClamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843646"></a>

## MTL::SamplerDescriptor::lodAverage

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 101 · prototype

```
bool MTL::SamplerDescriptor::lodAverage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843647"></a>

## MTL::SamplerDescriptor::setLodAverage

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 102 · prototype

```
void MTL::SamplerDescriptor::setLodAverage(bool lodAverage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843648"></a>

## MTL::SamplerDescriptor::compareFunction

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 104 · prototype

```
MTL::CompareFunction MTL::SamplerDescriptor::compareFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843649"></a>

## MTL::SamplerDescriptor::setCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 105 · prototype

```
void MTL::SamplerDescriptor::setCompareFunction(MTL::CompareFunction compareFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843650"></a>

## MTL::SamplerDescriptor::supportArgumentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 107 · prototype

```
bool MTL::SamplerDescriptor::supportArgumentBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843651"></a>

## MTL::SamplerDescriptor::setSupportArgumentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 108 · prototype

```
void MTL::SamplerDescriptor::setSupportArgumentBuffers(bool supportArgumentBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843652"></a>

## MTL::SamplerDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 110 · prototype

```
NS::String * MTL::SamplerDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843653"></a>

## MTL::SamplerDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 111 · prototype

```
void MTL::SamplerDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843654"></a>

## MTL::SamplerState::label

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 117 · prototype

```
NS::String * MTL::SamplerState::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843655"></a>

## MTL::SamplerState::device

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 119 · prototype

```
class:Device * MTL::SamplerState::device() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843690)

<a id="sym-1843656"></a>

## MTL::SamplerState::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 121 · prototype

```
MTL::ResourceID MTL::SamplerState::gpuResourceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843657"></a>

## MTL::SamplerDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 127 · function

```
_MTL_INLINE MTL::SamplerDescriptor * MTL::SamplerDescriptor::alloc()
```

Границы Ctags · строки 127–130

```
129 Возвращает NS::Object::alloc<MTL::SamplerDescriptor>(_MTL_PRIVATE_CLS(MTLSamplerDescriptor))
```

<a id="sym-1843658"></a>

## MTL::SamplerDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 133 · function

```
_MTL_INLINE MTL::SamplerDescriptor * MTL::SamplerDescriptor::init()
```

Границы Ctags · строки 133–136

```
135 Возвращает NS::Object::init<MTL::SamplerDescriptor>()
```

<a id="sym-1843659"></a>

## MTL::SamplerDescriptor::minFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 139 · function

```
_MTL_INLINE MTL::SamplerMinMagFilter MTL::SamplerDescriptor::minFilter() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Object::sendMessage<MTL::SamplerMinMagFilter>(this, _MTL_PRIVATE_SEL(minFilter))
```

<a id="sym-1843660"></a>

## MTL::SamplerDescriptor::setMinFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 144 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setMinFilter(MTL::SamplerMinMagFilter minFilter)
```

Границы Ctags · строки 144–147

```
146 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMinFilter_), minFilter)
```

<a id="sym-1843661"></a>

## MTL::SamplerDescriptor::magFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 150 · function

```
_MTL_INLINE MTL::SamplerMinMagFilter MTL::SamplerDescriptor::magFilter() const
```

Границы Ctags · строки 150–153

```
152 Возвращает Object::sendMessage<MTL::SamplerMinMagFilter>(this, _MTL_PRIVATE_SEL(magFilter))
```

<a id="sym-1843662"></a>

## MTL::SamplerDescriptor::setMagFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 155 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setMagFilter(MTL::SamplerMinMagFilter magFilter)
```

Границы Ctags · строки 155–158

```
157 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMagFilter_), magFilter)
```

<a id="sym-1843663"></a>

## MTL::SamplerDescriptor::mipFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 161 · function

```
_MTL_INLINE MTL::SamplerMipFilter MTL::SamplerDescriptor::mipFilter() const
```

Границы Ctags · строки 161–164

```
163 Возвращает Object::sendMessage<MTL::SamplerMipFilter>(this, _MTL_PRIVATE_SEL(mipFilter))
```

<a id="sym-1843664"></a>

## MTL::SamplerDescriptor::setMipFilter

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 166 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setMipFilter(MTL::SamplerMipFilter mipFilter)
```

Границы Ctags · строки 166–169

```
168 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMipFilter_), mipFilter)
```

<a id="sym-1843665"></a>

## MTL::SamplerDescriptor::maxAnisotropy

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 172 · function

```
_MTL_INLINE NS::UInteger MTL::SamplerDescriptor::maxAnisotropy() const
```

Границы Ctags · строки 172–175

```
174 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(maxAnisotropy))
```

<a id="sym-1843666"></a>

## MTL::SamplerDescriptor::setMaxAnisotropy

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 177 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setMaxAnisotropy(NS::UInteger maxAnisotropy)
```

Границы Ctags · строки 177–180

```
179 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMaxAnisotropy_), maxAnisotropy)
```

<a id="sym-1843667"></a>

## MTL::SamplerDescriptor::sAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 183 · function

```
_MTL_INLINE MTL::SamplerAddressMode MTL::SamplerDescriptor::sAddressMode() const
```

Границы Ctags · строки 183–186

```
185 Возвращает Object::sendMessage<MTL::SamplerAddressMode>(this, _MTL_PRIVATE_SEL(sAddressMode))
```

<a id="sym-1843668"></a>

## MTL::SamplerDescriptor::setSAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 188 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setSAddressMode(MTL::SamplerAddressMode sAddressMode)
```

Границы Ctags · строки 188–191

```
190 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSAddressMode_), sAddressMode)
```

<a id="sym-1843669"></a>

## MTL::SamplerDescriptor::tAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 194 · function

```
_MTL_INLINE MTL::SamplerAddressMode MTL::SamplerDescriptor::tAddressMode() const
```

Границы Ctags · строки 194–197

```
196 Возвращает Object::sendMessage<MTL::SamplerAddressMode>(this, _MTL_PRIVATE_SEL(tAddressMode))
```

<a id="sym-1843670"></a>

## MTL::SamplerDescriptor::setTAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 199 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setTAddressMode(MTL::SamplerAddressMode tAddressMode)
```

Границы Ctags · строки 199–202

```
201 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTAddressMode_), tAddressMode)
```

<a id="sym-1843671"></a>

## MTL::SamplerDescriptor::rAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 205 · function

```
_MTL_INLINE MTL::SamplerAddressMode MTL::SamplerDescriptor::rAddressMode() const
```

Границы Ctags · строки 205–208

```
207 Возвращает Object::sendMessage<MTL::SamplerAddressMode>(this, _MTL_PRIVATE_SEL(rAddressMode))
```

<a id="sym-1843672"></a>

## MTL::SamplerDescriptor::setRAddressMode

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 210 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setRAddressMode(MTL::SamplerAddressMode rAddressMode)
```

Границы Ctags · строки 210–213

```
212 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setRAddressMode_), rAddressMode)
```

<a id="sym-1843673"></a>

## MTL::SamplerDescriptor::borderColor

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 216 · function

```
_MTL_INLINE MTL::SamplerBorderColor MTL::SamplerDescriptor::borderColor() const
```

Границы Ctags · строки 216–219

```
218 Возвращает Object::sendMessage<MTL::SamplerBorderColor>(this, _MTL_PRIVATE_SEL(borderColor))
```

<a id="sym-1843674"></a>

## MTL::SamplerDescriptor::setBorderColor

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 221 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setBorderColor(MTL::SamplerBorderColor borderColor)
```

Границы Ctags · строки 221–224

```
223 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBorderColor_), borderColor)
```

<a id="sym-1843675"></a>

## MTL::SamplerDescriptor::normalizedCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 227 · function

```
_MTL_INLINE bool MTL::SamplerDescriptor::normalizedCoordinates() const
```

Границы Ctags · строки 227–230

```
229 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(normalizedCoordinates))
```

<a id="sym-1843676"></a>

## MTL::SamplerDescriptor::setNormalizedCoordinates

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 232 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setNormalizedCoordinates(bool normalizedCoordinates)
```

Границы Ctags · строки 232–235

```
234 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setNormalizedCoordinates_), normalizedCoordinates)
```

<a id="sym-1843677"></a>

## MTL::SamplerDescriptor::lodMinClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 238 · function

```
_MTL_INLINE float MTL::SamplerDescriptor::lodMinClamp() const
```

Границы Ctags · строки 238–241

```
240 Возвращает Object::sendMessage<float>(this, _MTL_PRIVATE_SEL(lodMinClamp))
```

<a id="sym-1843678"></a>

## MTL::SamplerDescriptor::setLodMinClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 243 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setLodMinClamp(float lodMinClamp)
```

Границы Ctags · строки 243–246

```
245 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLodMinClamp_), lodMinClamp)
```

<a id="sym-1843679"></a>

## MTL::SamplerDescriptor::lodMaxClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 249 · function

```
_MTL_INLINE float MTL::SamplerDescriptor::lodMaxClamp() const
```

Границы Ctags · строки 249–252

```
251 Возвращает Object::sendMessage<float>(this, _MTL_PRIVATE_SEL(lodMaxClamp))
```

<a id="sym-1843680"></a>

## MTL::SamplerDescriptor::setLodMaxClamp

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 254 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setLodMaxClamp(float lodMaxClamp)
```

Границы Ctags · строки 254–257

```
256 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLodMaxClamp_), lodMaxClamp)
```

<a id="sym-1843681"></a>

## MTL::SamplerDescriptor::lodAverage

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 260 · function

```
_MTL_INLINE bool MTL::SamplerDescriptor::lodAverage() const
```

Границы Ctags · строки 260–263

```
262 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(lodAverage))
```

<a id="sym-1843682"></a>

## MTL::SamplerDescriptor::setLodAverage

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 265 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setLodAverage(bool lodAverage)
```

Границы Ctags · строки 265–268

```
267 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLodAverage_), lodAverage)
```

<a id="sym-1843683"></a>

## MTL::SamplerDescriptor::compareFunction

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 271 · function

```
_MTL_INLINE MTL::CompareFunction MTL::SamplerDescriptor::compareFunction() const
```

Границы Ctags · строки 271–274

```
273 Возвращает Object::sendMessage<MTL::CompareFunction>(this, _MTL_PRIVATE_SEL(compareFunction))
```

<a id="sym-1843684"></a>

## MTL::SamplerDescriptor::setCompareFunction

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 276 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setCompareFunction(MTL::CompareFunction compareFunction)
```

Границы Ctags · строки 276–279

```
278 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCompareFunction_), compareFunction)
```

<a id="sym-1843685"></a>

## MTL::SamplerDescriptor::supportArgumentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 282 · function

```
_MTL_INLINE bool MTL::SamplerDescriptor::supportArgumentBuffers() const
```

Границы Ctags · строки 282–285

```
284 Возвращает Object::sendMessageSafe<bool>(this, _MTL_PRIVATE_SEL(supportArgumentBuffers))
```

<a id="sym-1843686"></a>

## MTL::SamplerDescriptor::setSupportArgumentBuffers

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 287 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setSupportArgumentBuffers(bool supportArgumentBuffers)
```

Границы Ctags · строки 287–290

```
289 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSupportArgumentBuffers_), supportArgumentBuffers)
```

<a id="sym-1843687"></a>

## MTL::SamplerDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 293 · function

```
_MTL_INLINE NS::String * MTL::SamplerDescriptor::label() const
```

Границы Ctags · строки 293–296

```
295 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843688"></a>

## MTL::SamplerDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 298 · function

```
_MTL_INLINE void MTL::SamplerDescriptor::setLabel(const NS::String * label)
```

Границы Ctags · строки 298–301

```
300 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setLabel_), label)
```

<a id="sym-1843689"></a>

## MTL::SamplerState::label

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 304 · function

```
_MTL_INLINE NS::String * MTL::SamplerState::label() const
```

Границы Ctags · строки 304–307

```
306 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843690"></a>

## MTL::SamplerState::device

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 310 · function

```
_MTL_INLINE MTL::Device * MTL::SamplerState::device() const
```

Границы Ctags · строки 310–313

```
312 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1843691"></a>

## MTL::SamplerState::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLSampler.hpp, строка 316 · function

```
_MTL_INLINE MTL::ResourceID MTL::SamplerState::gpuResourceID() const
```

Границы Ctags · строки 316–319

```
318 Возвращает Object::sendMessage<MTL::ResourceID>(this, _MTL_PRIVATE_SEL(gpuResourceID))
```

<a id="sym-1843692"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 33 · function

```
MTL::_MTL_ENUM(NS::UInteger,AttributeFormat)
```

AST с фрагментами · строки 33–88

```
34 Операция — AttributeFormatInvalid = 0, AttributeFormatUChar2 = 1, AttributeFormatUChar3 = 2, AttributeFormatUChar4 = 3, AttributeFormatChar2 = 4, AttributeFormatChar3 = 5, AttributeFormatChar4 = 6, AttributeFormatUChar2Normalized = 7, AttributeFormatUChar3Normalized = 8, AttributeFormatUChar4Normalized = 9, AttributeFormatChar2Normalized = 10, AttributeFormatChar3Normalized = 11, AttributeFormatChar4Normalized = 12, AttributeFormatUShort2 = 13, AttributeFormatUShort3 = 14, AttributeFormatUShort4 = 15, AttributeFormatShort2 = 16, AttributeFormatShort3 = 17, AttributeFormatShort4 = 18, AttributeFormatUShort2Normalized = 19, AttributeFormatUShort3Normalized = 20, AttributeFormatUShort4Normalized = 21, AttributeFormatShort2Normalized = 22, AttributeFormatShort3Normalized = 23, AttributeFormatShort4Normalized = 24, AttributeFormatHalf2 = 25, AttributeFormatHalf3 = 26, AttributeFormatHalf4 = 27, AttributeFormatFloat = 28, AttributeFormatFloat2 = 29, AttributeFormatFloat3 = 30, AttributeFormatFloat4 = 31, AttributeFormatInt = 32, AttributeFormatInt2 = 33, AttributeFormatInt3 = 34, AttributeFormatInt4 = 35, AttributeFormatUInt = 36, AttributeFormatUInt2 = 37, AttributeFormatUInt3 = 38, AttributeFormatUInt4 = 39, AttributeFormatInt1010102Normalized = 40, AttributeFormatUInt1010102Normalized = 41, AttributeFormatUChar4Normalized_BGRA = 42, AttributeFormatUChar = 45, AttributeFormatChar = 46, AttributeFormatUCharNormalized = 47, AttributeFormatCharNormalized = 48, AttributeFormatUShort = 49, AttributeFormatShort = 50, AttributeFormatUShortNormalized = 51, AttributeFormatShortNormalized = 52, AttributeFormatHalf = 53, AttributeFormatFloatRG11B10 = 54, AttributeFormatFloatRGB9E5 = 55
```

<a id="sym-1843693"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 90 · function

```
MTL::_MTL_ENUM(NS::UInteger,IndexType)
```

AST с фрагментами · строки 90–93

```
91 Фрагмент с неоднозначным синтаксисом — IndexTypeUInt16 = 0, IndexTypeUInt32 = 1,
```

<a id="sym-1843694"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 95 · function

```
MTL::_MTL_ENUM(NS::UInteger,StepFunction)
```

AST с фрагментами · строки 95–105

```
96 Операция — StepFunctionConstant = 0, StepFunctionPerVertex = 1, StepFunctionPerInstance = 2, StepFunctionPerPatch = 3, StepFunctionPerPatchControlPoint = 4, StepFunctionThreadPositionInGridX = 5, StepFunctionThreadPositionInGridY = 6, StepFunctionThreadPositionInGridXIndexed = 7, StepFunctionThreadPositionInGridYIndexed = 8
```

<a id="sym-1843695"></a>

## MTL::BufferLayoutDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 110 · prototype

```
class:BufferLayoutDescriptor * MTL::BufferLayoutDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843729)

<a id="sym-1843696"></a>

## MTL::BufferLayoutDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 112 · prototype

```
class:BufferLayoutDescriptor * MTL::BufferLayoutDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843730)

<a id="sym-1843697"></a>

## MTL::BufferLayoutDescriptor::stride

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 114 · prototype

```
NS::UInteger MTL::BufferLayoutDescriptor::stride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843698"></a>

## MTL::BufferLayoutDescriptor::setStride

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 115 · prototype

```
void MTL::BufferLayoutDescriptor::setStride(NS::UInteger stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843699"></a>

## MTL::BufferLayoutDescriptor::stepFunction

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 117 · prototype

```
MTL::StepFunction MTL::BufferLayoutDescriptor::stepFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843700"></a>

## MTL::BufferLayoutDescriptor::setStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 118 · prototype

```
void MTL::BufferLayoutDescriptor::setStepFunction(MTL::StepFunction stepFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843701"></a>

## MTL::BufferLayoutDescriptor::stepRate

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 120 · prototype

```
NS::UInteger MTL::BufferLayoutDescriptor::stepRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843702"></a>

## MTL::BufferLayoutDescriptor::setStepRate

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 121 · prototype

```
void MTL::BufferLayoutDescriptor::setStepRate(NS::UInteger stepRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843703"></a>

## MTL::BufferLayoutDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 127 · prototype

```
class:BufferLayoutDescriptorArray * MTL::BufferLayoutDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843737)

<a id="sym-1843704"></a>

## MTL::BufferLayoutDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 129 · prototype

```
class:BufferLayoutDescriptorArray * MTL::BufferLayoutDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843738)

<a id="sym-1843705"></a>

## MTL::BufferLayoutDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 131 · prototype

```
class:BufferLayoutDescriptor * MTL::BufferLayoutDescriptorArray::object(NS::UInteger index)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843739)

<a id="sym-1843706"></a>

## MTL::BufferLayoutDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 133 · prototype

```
void MTL::BufferLayoutDescriptorArray::setObject(const class BufferLayoutDescriptor * bufferDesc,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843707"></a>

## MTL::AttributeDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 139 · prototype

```
class:AttributeDescriptor * MTL::AttributeDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843741)

<a id="sym-1843708"></a>

## MTL::AttributeDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 141 · prototype

```
class:AttributeDescriptor * MTL::AttributeDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843742)

<a id="sym-1843709"></a>

## MTL::AttributeDescriptor::format

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 143 · prototype

```
MTL::AttributeFormat MTL::AttributeDescriptor::format() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843710"></a>

## MTL::AttributeDescriptor::setFormat

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 144 · prototype

```
void MTL::AttributeDescriptor::setFormat(MTL::AttributeFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843711"></a>

## MTL::AttributeDescriptor::offset

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 146 · prototype

```
NS::UInteger MTL::AttributeDescriptor::offset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843712"></a>

## MTL::AttributeDescriptor::setOffset

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 147 · prototype

```
void MTL::AttributeDescriptor::setOffset(NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843713"></a>

## MTL::AttributeDescriptor::bufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 149 · prototype

```
NS::UInteger MTL::AttributeDescriptor::bufferIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843714"></a>

## MTL::AttributeDescriptor::setBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 150 · prototype

```
void MTL::AttributeDescriptor::setBufferIndex(NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843715"></a>

## MTL::AttributeDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 156 · prototype

```
class:AttributeDescriptorArray * MTL::AttributeDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843749)

<a id="sym-1843716"></a>

## MTL::AttributeDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 158 · prototype

```
class:AttributeDescriptorArray * MTL::AttributeDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843750)

<a id="sym-1843717"></a>

## MTL::AttributeDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 160 · prototype

```
class:AttributeDescriptor * MTL::AttributeDescriptorArray::object(NS::UInteger index)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843751)

<a id="sym-1843718"></a>

## MTL::AttributeDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 162 · prototype

```
void MTL::AttributeDescriptorArray::setObject(const class AttributeDescriptor * attributeDesc,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843719"></a>

## MTL::StageInputOutputDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 168 · prototype

```
class:StageInputOutputDescriptor * MTL::StageInputOutputDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843753)

<a id="sym-1843720"></a>

## MTL::StageInputOutputDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 170 · prototype

```
class:StageInputOutputDescriptor * MTL::StageInputOutputDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843754)

<a id="sym-1843721"></a>

## MTL::StageInputOutputDescriptor::stageInputOutputDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 172 · prototype

```
class:StageInputOutputDescriptor * MTL::StageInputOutputDescriptor::stageInputOutputDescriptor()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843755)

<a id="sym-1843722"></a>

## MTL::StageInputOutputDescriptor::layouts

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 174 · prototype

```
class:BufferLayoutDescriptorArray * MTL::StageInputOutputDescriptor::layouts() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843756)

<a id="sym-1843723"></a>

## MTL::StageInputOutputDescriptor::attributes

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 176 · prototype

```
class:AttributeDescriptorArray * MTL::StageInputOutputDescriptor::attributes() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843757)

<a id="sym-1843724"></a>

## MTL::StageInputOutputDescriptor::indexType

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 178 · prototype

```
MTL::IndexType MTL::StageInputOutputDescriptor::indexType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843725"></a>

## MTL::StageInputOutputDescriptor::setIndexType

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 179 · prototype

```
void MTL::StageInputOutputDescriptor::setIndexType(MTL::IndexType indexType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843726"></a>

## MTL::StageInputOutputDescriptor::indexBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 181 · prototype

```
NS::UInteger MTL::StageInputOutputDescriptor::indexBufferIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843727"></a>

## MTL::StageInputOutputDescriptor::setIndexBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 182 · prototype

```
void MTL::StageInputOutputDescriptor::setIndexBufferIndex(NS::UInteger indexBufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843728"></a>

## MTL::StageInputOutputDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 184 · prototype

```
void MTL::StageInputOutputDescriptor::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843729"></a>

## MTL::BufferLayoutDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 190 · function

```
_MTL_INLINE MTL::BufferLayoutDescriptor * MTL::BufferLayoutDescriptor::alloc()
```

Границы Ctags · строки 190–193

```
192 Возвращает NS::Object::alloc<MTL::BufferLayoutDescriptor>(_MTL_PRIVATE_CLS(MTLBufferLayoutDescriptor))
```

<a id="sym-1843730"></a>

## MTL::BufferLayoutDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 196 · function

```
_MTL_INLINE MTL::BufferLayoutDescriptor * MTL::BufferLayoutDescriptor::init()
```

Границы Ctags · строки 196–199

```
198 Возвращает NS::Object::init<MTL::BufferLayoutDescriptor>()
```

<a id="sym-1843731"></a>

## MTL::BufferLayoutDescriptor::stride

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 202 · function

```
_MTL_INLINE NS::UInteger MTL::BufferLayoutDescriptor::stride() const
```

Границы Ctags · строки 202–205

```
204 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(stride))
```

<a id="sym-1843732"></a>

## MTL::BufferLayoutDescriptor::setStride

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 207 · function

```
_MTL_INLINE void MTL::BufferLayoutDescriptor::setStride(NS::UInteger stride)
```

Границы Ctags · строки 207–210

```
209 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStride_), stride)
```

<a id="sym-1843733"></a>

## MTL::BufferLayoutDescriptor::stepFunction

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 213 · function

```
_MTL_INLINE MTL::StepFunction MTL::BufferLayoutDescriptor::stepFunction() const
```

Границы Ctags · строки 213–216

```
215 Возвращает Object::sendMessage<MTL::StepFunction>(this, _MTL_PRIVATE_SEL(stepFunction))
```

<a id="sym-1843734"></a>

## MTL::BufferLayoutDescriptor::setStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 218 · function

```
_MTL_INLINE void MTL::BufferLayoutDescriptor::setStepFunction(MTL::StepFunction stepFunction)
```

Границы Ctags · строки 218–221

```
220 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStepFunction_), stepFunction)
```

<a id="sym-1843735"></a>

## MTL::BufferLayoutDescriptor::stepRate

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 224 · function

```
_MTL_INLINE NS::UInteger MTL::BufferLayoutDescriptor::stepRate() const
```

Границы Ctags · строки 224–227

```
226 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(stepRate))
```

<a id="sym-1843736"></a>

## MTL::BufferLayoutDescriptor::setStepRate

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 229 · function

```
_MTL_INLINE void MTL::BufferLayoutDescriptor::setStepRate(NS::UInteger stepRate)
```

Границы Ctags · строки 229–232

```
231 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStepRate_), stepRate)
```

<a id="sym-1843737"></a>

## MTL::BufferLayoutDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 235 · function

```
_MTL_INLINE MTL::BufferLayoutDescriptorArray * MTL::BufferLayoutDescriptorArray::alloc()
```

Границы Ctags · строки 235–238

```
237 Возвращает NS::Object::alloc<MTL::BufferLayoutDescriptorArray>(_MTL_PRIVATE_CLS(MTLBufferLayoutDescriptorArray))
```

<a id="sym-1843738"></a>

## MTL::BufferLayoutDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 241 · function

```
_MTL_INLINE MTL::BufferLayoutDescriptorArray * MTL::BufferLayoutDescriptorArray::init()
```

Границы Ctags · строки 241–244

```
243 Возвращает NS::Object::init<MTL::BufferLayoutDescriptorArray>()
```

<a id="sym-1843739"></a>

## MTL::BufferLayoutDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 247 · function

```
_MTL_INLINE MTL::BufferLayoutDescriptor * MTL::BufferLayoutDescriptorArray::object(NS::UInteger index)
```

Границы Ctags · строки 247–250

```
249 Возвращает Object::sendMessage<MTL::BufferLayoutDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), index)
```

<a id="sym-1843740"></a>

## MTL::BufferLayoutDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 253 · function

```
_MTL_INLINE void MTL::BufferLayoutDescriptorArray::setObject(const MTL::BufferLayoutDescriptor * bufferDesc,NS::UInteger index)
```

Границы Ctags · строки 253–256

```
255 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), bufferDesc, index)
```

<a id="sym-1843741"></a>

## MTL::AttributeDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 259 · function

```
_MTL_INLINE MTL::AttributeDescriptor * MTL::AttributeDescriptor::alloc()
```

Границы Ctags · строки 259–262

```
261 Возвращает NS::Object::alloc<MTL::AttributeDescriptor>(_MTL_PRIVATE_CLS(MTLAttributeDescriptor))
```

<a id="sym-1843742"></a>

## MTL::AttributeDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 265 · function

```
_MTL_INLINE MTL::AttributeDescriptor * MTL::AttributeDescriptor::init()
```

Границы Ctags · строки 265–268

```
267 Возвращает NS::Object::init<MTL::AttributeDescriptor>()
```

<a id="sym-1843743"></a>

## MTL::AttributeDescriptor::format

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 271 · function

```
_MTL_INLINE MTL::AttributeFormat MTL::AttributeDescriptor::format() const
```

Границы Ctags · строки 271–274

```
273 Возвращает Object::sendMessage<MTL::AttributeFormat>(this, _MTL_PRIVATE_SEL(format))
```

<a id="sym-1843744"></a>

## MTL::AttributeDescriptor::setFormat

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 276 · function

```
_MTL_INLINE void MTL::AttributeDescriptor::setFormat(MTL::AttributeFormat format)
```

Границы Ctags · строки 276–279

```
278 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setFormat_), format)
```

<a id="sym-1843745"></a>

## MTL::AttributeDescriptor::offset

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 282 · function

```
_MTL_INLINE NS::UInteger MTL::AttributeDescriptor::offset() const
```

Границы Ctags · строки 282–285

```
284 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(offset))
```

<a id="sym-1843746"></a>

## MTL::AttributeDescriptor::setOffset

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 287 · function

```
_MTL_INLINE void MTL::AttributeDescriptor::setOffset(NS::UInteger offset)
```

Границы Ctags · строки 287–290

```
289 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setOffset_), offset)
```

<a id="sym-1843747"></a>

## MTL::AttributeDescriptor::bufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 293 · function

```
_MTL_INLINE NS::UInteger MTL::AttributeDescriptor::bufferIndex() const
```

Границы Ctags · строки 293–296

```
295 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(bufferIndex))
```

<a id="sym-1843748"></a>

## MTL::AttributeDescriptor::setBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 298 · function

```
_MTL_INLINE void MTL::AttributeDescriptor::setBufferIndex(NS::UInteger bufferIndex)
```

Границы Ctags · строки 298–301

```
300 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setBufferIndex_), bufferIndex)
```

<a id="sym-1843749"></a>

## MTL::AttributeDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 304 · function

```
_MTL_INLINE MTL::AttributeDescriptorArray * MTL::AttributeDescriptorArray::alloc()
```

Границы Ctags · строки 304–307

```
306 Возвращает NS::Object::alloc<MTL::AttributeDescriptorArray>(_MTL_PRIVATE_CLS(MTLAttributeDescriptorArray))
```

<a id="sym-1843750"></a>

## MTL::AttributeDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 310 · function

```
_MTL_INLINE MTL::AttributeDescriptorArray * MTL::AttributeDescriptorArray::init()
```

Границы Ctags · строки 310–313

```
312 Возвращает NS::Object::init<MTL::AttributeDescriptorArray>()
```

<a id="sym-1843751"></a>

## MTL::AttributeDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 316 · function

```
_MTL_INLINE MTL::AttributeDescriptor * MTL::AttributeDescriptorArray::object(NS::UInteger index)
```

Границы Ctags · строки 316–319

```
318 Возвращает Object::sendMessage<MTL::AttributeDescriptor*>(this, _MTL_PRIVATE_SEL(objectAtIndexedSubscript_), index)
```

<a id="sym-1843752"></a>

## MTL::AttributeDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 322 · function

```
_MTL_INLINE void MTL::AttributeDescriptorArray::setObject(const MTL::AttributeDescriptor * attributeDesc,NS::UInteger index)
```

Границы Ctags · строки 322–325

```
324 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setObject_atIndexedSubscript_), attributeDesc, index)
```

<a id="sym-1843753"></a>

## MTL::StageInputOutputDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 328 · function

```
_MTL_INLINE MTL::StageInputOutputDescriptor * MTL::StageInputOutputDescriptor::alloc()
```

Границы Ctags · строки 328–331

```
330 Возвращает NS::Object::alloc<MTL::StageInputOutputDescriptor>(_MTL_PRIVATE_CLS(MTLStageInputOutputDescriptor))
```

<a id="sym-1843754"></a>

## MTL::StageInputOutputDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 334 · function

```
_MTL_INLINE MTL::StageInputOutputDescriptor * MTL::StageInputOutputDescriptor::init()
```

Границы Ctags · строки 334–337

```
336 Возвращает NS::Object::init<MTL::StageInputOutputDescriptor>()
```

<a id="sym-1843755"></a>

## MTL::StageInputOutputDescriptor::stageInputOutputDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 340 · function

```
_MTL_INLINE MTL::StageInputOutputDescriptor * MTL::StageInputOutputDescriptor::stageInputOutputDescriptor()
```

Границы Ctags · строки 340–343

```
342 Возвращает Object::sendMessage<MTL::StageInputOutputDescriptor*>(_MTL_PRIVATE_CLS(MTLStageInputOutputDescriptor), _MTL_PRIVATE_SEL(stageInputOutputDescriptor))
```

<a id="sym-1843756"></a>

## MTL::StageInputOutputDescriptor::layouts

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 346 · function

```
_MTL_INLINE MTL::BufferLayoutDescriptorArray * MTL::StageInputOutputDescriptor::layouts() const
```

Границы Ctags · строки 346–349

```
348 Возвращает Object::sendMessage<MTL::BufferLayoutDescriptorArray*>(this, _MTL_PRIVATE_SEL(layouts))
```

<a id="sym-1843757"></a>

## MTL::StageInputOutputDescriptor::attributes

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 352 · function

```
_MTL_INLINE MTL::AttributeDescriptorArray * MTL::StageInputOutputDescriptor::attributes() const
```

Границы Ctags · строки 352–355

```
354 Возвращает Object::sendMessage<MTL::AttributeDescriptorArray*>(this, _MTL_PRIVATE_SEL(attributes))
```

<a id="sym-1843758"></a>

## MTL::StageInputOutputDescriptor::indexType

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 358 · function

```
_MTL_INLINE MTL::IndexType MTL::StageInputOutputDescriptor::indexType() const
```

Границы Ctags · строки 358–361

```
360 Возвращает Object::sendMessage<MTL::IndexType>(this, _MTL_PRIVATE_SEL(indexType))
```

<a id="sym-1843759"></a>

## MTL::StageInputOutputDescriptor::setIndexType

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 363 · function

```
_MTL_INLINE void MTL::StageInputOutputDescriptor::setIndexType(MTL::IndexType indexType)
```

Границы Ctags · строки 363–366

```
365 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setIndexType_), indexType)
```

<a id="sym-1843760"></a>

## MTL::StageInputOutputDescriptor::indexBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 369 · function

```
_MTL_INLINE NS::UInteger MTL::StageInputOutputDescriptor::indexBufferIndex() const
```

Границы Ctags · строки 369–372

```
371 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(indexBufferIndex))
```

<a id="sym-1843761"></a>

## MTL::StageInputOutputDescriptor::setIndexBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 374 · function

```
_MTL_INLINE void MTL::StageInputOutputDescriptor::setIndexBufferIndex(NS::UInteger indexBufferIndex)
```

Границы Ctags · строки 374–377

```
376 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setIndexBufferIndex_), indexBufferIndex)
```

<a id="sym-1843762"></a>

## MTL::StageInputOutputDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLStageInputOutputDescriptor.hpp, строка 380 · function

```
_MTL_INLINE void MTL::StageInputOutputDescriptor::reset()
```

Границы Ctags · строки 380–383

```
382 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(reset))
```

<a id="sym-1843763"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 37 · function

```
MTL::_MTL_ENUM(NS::UInteger,TextureType)
```

AST с фрагментами · строки 37–48

```
38 Операция — TextureType1D = 0, TextureType1DArray = 1, TextureType2D = 2, TextureType2DArray = 3, TextureType2DMultisample = 4, TextureTypeCube = 5, TextureTypeCubeArray = 6, TextureType3D = 7, TextureType2DMultisampleArray = 8, TextureTypeTextureBuffer = 9
```

<a id="sym-1843764"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 50 · function

```
MTL::_MTL_ENUM(uint8_t,TextureSwizzle)
```

AST с фрагментами · строки 50–57

```
51 Операция — TextureSwizzleZero = 0, TextureSwizzleOne = 1, TextureSwizzleRed = 2, TextureSwizzleGreen = 3, TextureSwizzleBlue = 4, TextureSwizzleAlpha = 5
```

<a id="sym-1843765"></a>

## MTL::TextureSwizzleChannels::Default

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 61 · prototype

```
TextureSwizzleChannels MTL::TextureSwizzleChannels::Default()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843849)

<a id="sym-1843766"></a>

## MTL::TextureSwizzleChannels::Make

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 62 · prototype

```
TextureSwizzleChannels MTL::TextureSwizzleChannels::Make(TextureSwizzle r,TextureSwizzle g,TextureSwizzle b,TextureSwizzle a)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843851)

<a id="sym-1843767"></a>

## MTL::TextureSwizzleChannels::TextureSwizzleChannels

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 64 · prototype

```
MTL::TextureSwizzleChannels::TextureSwizzleChannels()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 257](symbols-1844.md#sym-1843851)

<a id="sym-1843768"></a>

## MTL::TextureSwizzleChannels::TextureSwizzleChannels

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 65 · prototype

```
MTL::TextureSwizzleChannels::TextureSwizzleChannels(TextureSwizzle r,TextureSwizzle g,TextureSwizzle b,TextureSwizzle a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 257](symbols-1844.md#sym-1843851)

<a id="sym-1843769"></a>

## MTL::SharedTextureHandle::alloc

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 76 · prototype

```
class:SharedTextureHandle * MTL::SharedTextureHandle::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843853)

<a id="sym-1843770"></a>

## MTL::SharedTextureHandle::init

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 78 · prototype

```
class:SharedTextureHandle * MTL::SharedTextureHandle::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843854)

<a id="sym-1843771"></a>

## MTL::SharedTextureHandle::device

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 80 · prototype

```
class:Device * MTL::SharedTextureHandle::device() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843855)

<a id="sym-1843772"></a>

## MTL::SharedTextureHandle::label

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 82 · prototype

```
NS::String * MTL::SharedTextureHandle::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843773"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 85 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,TextureUsage)
```

AST с фрагментами · строки 85–92

```
86 Операция — TextureUsageUnknown = 0, TextureUsageShaderRead = 1, TextureUsageShaderWrite = 2, TextureUsageRenderTarget = 4, TextureUsagePixelFormatView = 16, TextureUsageShaderAtomic = 32
```

<a id="sym-1843774"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 94 · function

```
MTL::_MTL_ENUM(NS::Integer,TextureCompressionType)
```

AST с фрагментами · строки 94–97

```
95 Фрагмент с неоднозначным синтаксисом — TextureCompressionTypeLossless = 0, TextureCompressionTypeLossy = 1,
```

<a id="sym-1843775"></a>

## MTL::TextureDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 102 · prototype

```
class:TextureDescriptor * MTL::TextureDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843857)

<a id="sym-1843776"></a>

## MTL::TextureDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 104 · prototype

```
class:TextureDescriptor * MTL::TextureDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843858)

<a id="sym-1843777"></a>

## MTL::TextureDescriptor::texture2DDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 106 · prototype

```
class:TextureDescriptor * MTL::TextureDescriptor::texture2DDescriptor(MTL::PixelFormat pixelFormat,NS::UInteger width,NS::UInteger height,bool mipmapped)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843859)

<a id="sym-1843778"></a>

## MTL::TextureDescriptor::textureCubeDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 108 · prototype

```
class:TextureDescriptor * MTL::TextureDescriptor::textureCubeDescriptor(MTL::PixelFormat pixelFormat,NS::UInteger size,bool mipmapped)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843860)

<a id="sym-1843779"></a>

## MTL::TextureDescriptor::textureBufferDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 110 · prototype

```
class:TextureDescriptor * MTL::TextureDescriptor::textureBufferDescriptor(MTL::PixelFormat pixelFormat,NS::UInteger width,MTL::ResourceOptions resourceOptions,MTL::TextureUsage usage)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843861)

<a id="sym-1843780"></a>

## MTL::TextureDescriptor::textureType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 112 · prototype

```
MTL::TextureType MTL::TextureDescriptor::textureType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843781"></a>

## MTL::TextureDescriptor::setTextureType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 113 · prototype

```
void MTL::TextureDescriptor::setTextureType(MTL::TextureType textureType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843782"></a>

## MTL::TextureDescriptor::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 115 · prototype

```
MTL::PixelFormat MTL::TextureDescriptor::pixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843783"></a>

## MTL::TextureDescriptor::setPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 116 · prototype

```
void MTL::TextureDescriptor::setPixelFormat(MTL::PixelFormat pixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843784"></a>

## MTL::TextureDescriptor::width

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 118 · prototype

```
NS::UInteger MTL::TextureDescriptor::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843785"></a>

## MTL::TextureDescriptor::setWidth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 119 · prototype

```
void MTL::TextureDescriptor::setWidth(NS::UInteger width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843786"></a>

## MTL::TextureDescriptor::height

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 121 · prototype

```
NS::UInteger MTL::TextureDescriptor::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843787"></a>

## MTL::TextureDescriptor::setHeight

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 122 · prototype

```
void MTL::TextureDescriptor::setHeight(NS::UInteger height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843788"></a>

## MTL::TextureDescriptor::depth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 124 · prototype

```
NS::UInteger MTL::TextureDescriptor::depth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843789"></a>

## MTL::TextureDescriptor::setDepth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 125 · prototype

```
void MTL::TextureDescriptor::setDepth(NS::UInteger depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843790"></a>

## MTL::TextureDescriptor::mipmapLevelCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 127 · prototype

```
NS::UInteger MTL::TextureDescriptor::mipmapLevelCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843791"></a>

## MTL::TextureDescriptor::setMipmapLevelCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 128 · prototype

```
void MTL::TextureDescriptor::setMipmapLevelCount(NS::UInteger mipmapLevelCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843792"></a>

## MTL::TextureDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 130 · prototype

```
NS::UInteger MTL::TextureDescriptor::sampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843793"></a>

## MTL::TextureDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 131 · prototype

```
void MTL::TextureDescriptor::setSampleCount(NS::UInteger sampleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843794"></a>

## MTL::TextureDescriptor::arrayLength

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 133 · prototype

```
NS::UInteger MTL::TextureDescriptor::arrayLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843795"></a>

## MTL::TextureDescriptor::setArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 134 · prototype

```
void MTL::TextureDescriptor::setArrayLength(NS::UInteger arrayLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843796"></a>

## MTL::TextureDescriptor::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 136 · prototype

```
MTL::ResourceOptions MTL::TextureDescriptor::resourceOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843797"></a>

## MTL::TextureDescriptor::setResourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 137 · prototype

```
void MTL::TextureDescriptor::setResourceOptions(MTL::ResourceOptions resourceOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843798"></a>

## MTL::TextureDescriptor::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 139 · prototype

```
MTL::CPUCacheMode MTL::TextureDescriptor::cpuCacheMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843799"></a>

## MTL::TextureDescriptor::setCpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 140 · prototype

```
void MTL::TextureDescriptor::setCpuCacheMode(MTL::CPUCacheMode cpuCacheMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843800"></a>

## MTL::TextureDescriptor::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 142 · prototype

```
MTL::StorageMode MTL::TextureDescriptor::storageMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843801"></a>

## MTL::TextureDescriptor::setStorageMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 143 · prototype

```
void MTL::TextureDescriptor::setStorageMode(MTL::StorageMode storageMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843802"></a>

## MTL::TextureDescriptor::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 145 · prototype

```
MTL::HazardTrackingMode MTL::TextureDescriptor::hazardTrackingMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843803"></a>

## MTL::TextureDescriptor::setHazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 146 · prototype

```
void MTL::TextureDescriptor::setHazardTrackingMode(MTL::HazardTrackingMode hazardTrackingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843804"></a>

## MTL::TextureDescriptor::usage

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 148 · prototype

```
MTL::TextureUsage MTL::TextureDescriptor::usage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843805"></a>

## MTL::TextureDescriptor::setUsage

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 149 · prototype

```
void MTL::TextureDescriptor::setUsage(MTL::TextureUsage usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843806"></a>

## MTL::TextureDescriptor::allowGPUOptimizedContents

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 151 · prototype

```
bool MTL::TextureDescriptor::allowGPUOptimizedContents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843807"></a>

## MTL::TextureDescriptor::setAllowGPUOptimizedContents

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 152 · prototype

```
void MTL::TextureDescriptor::setAllowGPUOptimizedContents(bool allowGPUOptimizedContents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843808"></a>

## MTL::TextureDescriptor::compressionType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 154 · prototype

```
MTL::TextureCompressionType MTL::TextureDescriptor::compressionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843809"></a>

## MTL::TextureDescriptor::setCompressionType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 155 · prototype

```
void MTL::TextureDescriptor::setCompressionType(MTL::TextureCompressionType compressionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843810"></a>

## MTL::TextureDescriptor::swizzle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 157 · prototype

```
MTL::TextureSwizzleChannels MTL::TextureDescriptor::swizzle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843811"></a>

## MTL::TextureDescriptor::setSwizzle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 158 · prototype

```
void MTL::TextureDescriptor::setSwizzle(MTL::TextureSwizzleChannels swizzle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843812"></a>

## MTL::Texture::rootResource

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 164 · prototype

```
class:Resource * MTL::Texture::rootResource() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843894)

<a id="sym-1843813"></a>

## MTL::Texture::parentTexture

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 166 · prototype

```
class:Texture * MTL::Texture::parentTexture() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843895)

<a id="sym-1843814"></a>

## MTL::Texture::parentRelativeLevel

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 168 · prototype

```
NS::UInteger MTL::Texture::parentRelativeLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843815"></a>

## MTL::Texture::parentRelativeSlice

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 170 · prototype

```
NS::UInteger MTL::Texture::parentRelativeSlice() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843816"></a>

## MTL::Texture::buffer

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 172 · prototype

```
class:Buffer * MTL::Texture::buffer() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843898)

<a id="sym-1843817"></a>

## MTL::Texture::bufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 174 · prototype

```
NS::UInteger MTL::Texture::bufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843818"></a>

## MTL::Texture::bufferBytesPerRow

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 176 · prototype

```
NS::UInteger MTL::Texture::bufferBytesPerRow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843819"></a>

## MTL::Texture::iosurface

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 178 · prototype

```
IOSurfaceRef MTL::Texture::iosurface() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843820"></a>

## MTL::Texture::iosurfacePlane

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 180 · prototype

```
NS::UInteger MTL::Texture::iosurfacePlane() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843821"></a>

## MTL::Texture::textureType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 182 · prototype

```
MTL::TextureType MTL::Texture::textureType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843822"></a>

## MTL::Texture::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 184 · prototype

```
MTL::PixelFormat MTL::Texture::pixelFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843823"></a>

## MTL::Texture::width

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 186 · prototype

```
NS::UInteger MTL::Texture::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843824"></a>

## MTL::Texture::height

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 188 · prototype

```
NS::UInteger MTL::Texture::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843825"></a>

## MTL::Texture::depth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 190 · prototype

```
NS::UInteger MTL::Texture::depth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843826"></a>

## MTL::Texture::mipmapLevelCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 192 · prototype

```
NS::UInteger MTL::Texture::mipmapLevelCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843827"></a>

## MTL::Texture::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 194 · prototype

```
NS::UInteger MTL::Texture::sampleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843828"></a>

## MTL::Texture::arrayLength

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 196 · prototype

```
NS::UInteger MTL::Texture::arrayLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843829"></a>

## MTL::Texture::usage

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 198 · prototype

```
MTL::TextureUsage MTL::Texture::usage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843830"></a>

## MTL::Texture::shareable

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 200 · prototype

```
bool MTL::Texture::shareable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843831"></a>

## MTL::Texture::framebufferOnly

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 202 · prototype

```
bool MTL::Texture::framebufferOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843832"></a>

## MTL::Texture::firstMipmapInTail

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 204 · prototype

```
NS::UInteger MTL::Texture::firstMipmapInTail() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843833"></a>

## MTL::Texture::tailSizeInBytes

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 206 · prototype

```
NS::UInteger MTL::Texture::tailSizeInBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843834"></a>

## MTL::Texture::isSparse

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 208 · prototype

```
bool MTL::Texture::isSparse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843835"></a>

## MTL::Texture::allowGPUOptimizedContents

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 210 · prototype

```
bool MTL::Texture::allowGPUOptimizedContents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843836"></a>

## MTL::Texture::compressionType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 212 · prototype

```
MTL::TextureCompressionType MTL::Texture::compressionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843837"></a>

## MTL::Texture::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 214 · prototype

```
MTL::ResourceID MTL::Texture::gpuResourceID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843838"></a>

## MTL::Texture::getBytes

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 216 · prototype

```
void MTL::Texture::getBytes(void * pixelBytes,NS::UInteger bytesPerRow,NS::UInteger bytesPerImage,MTL::Region region,NS::UInteger level,NS::UInteger slice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843839"></a>

## MTL::Texture::replaceRegion

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 218 · prototype

```
void MTL::Texture::replaceRegion(MTL::Region region,NS::UInteger level,NS::UInteger slice,const void * pixelBytes,NS::UInteger bytesPerRow,NS::UInteger bytesPerImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843840"></a>

## MTL::Texture::getBytes

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 220 · prototype

```
void MTL::Texture::getBytes(void * pixelBytes,NS::UInteger bytesPerRow,MTL::Region region,NS::UInteger level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843841"></a>

## MTL::Texture::replaceRegion

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 222 · prototype

```
void MTL::Texture::replaceRegion(MTL::Region region,NS::UInteger level,const void * pixelBytes,NS::UInteger bytesPerRow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843842"></a>

## MTL::Texture::newTextureView

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 224 · prototype

```
class:Texture * MTL::Texture::newTextureView(MTL::PixelFormat pixelFormat)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843924)

<a id="sym-1843843"></a>

## MTL::Texture::newTextureView

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 226 · prototype

```
class:Texture * MTL::Texture::newTextureView(MTL::PixelFormat pixelFormat,MTL::TextureType textureType,NS::Range levelRange,NS::Range sliceRange)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843925)

<a id="sym-1843844"></a>

## MTL::Texture::newSharedTextureHandle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 228 · prototype

```
class:SharedTextureHandle * MTL::Texture::newSharedTextureHandle()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843926)

<a id="sym-1843845"></a>

## MTL::Texture::remoteStorageTexture

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 230 · prototype

```
class:Texture * MTL::Texture::remoteStorageTexture() const
```

[Разбор связанной реализации](symbols-1844.md#sym-1843927)

<a id="sym-1843846"></a>

## MTL::Texture::newRemoteTextureViewForDevice

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 232 · prototype

```
class:Texture * MTL::Texture::newRemoteTextureViewForDevice(const class Device * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843847"></a>

## MTL::Texture::swizzle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 234 · prototype

```
MTL::TextureSwizzleChannels MTL::Texture::swizzle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843848"></a>

## MTL::Texture::newTextureView

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 236 · prototype

```
class:Texture * MTL::Texture::newTextureView(MTL::PixelFormat pixelFormat,MTL::TextureType textureType,NS::Range levelRange,NS::Range sliceRange,MTL::TextureSwizzleChannels swizzle)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843930)

<a id="sym-1843849"></a>

## MTL::TextureSwizzleChannels::Default

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 241 · function

```
_MTL_INLINE MTL::TextureSwizzleChannels MTL::TextureSwizzleChannels::Default()
```

Возвращает результат MTL::TextureSwizzleChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–244

```
243 Возвращает MTL::TextureSwizzleChannels()
```

<a id="sym-1843850"></a>

## MTL::TextureSwizzleChannels::TextureSwizzleChannels

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 246 · function

```
_MTL_INLINE  MTL::TextureSwizzleChannels::TextureSwizzleChannels()
```

Границы Ctags · строки 246–253

```
251 Пустое тело функции.
```

<a id="sym-1843851"></a>

## MTL::TextureSwizzleChannels::Make

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 255 · function

```
_MTL_INLINE MTL::TextureSwizzleChannels MTL::TextureSwizzleChannels::Make(TextureSwizzle r,TextureSwizzle g,TextureSwizzle b,TextureSwizzle a)
```

Возвращает результат TextureSwizzleChannels с аргументами r, g, b, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–258

```
257 Возвращает TextureSwizzleChannels(r, g, b, a)
```

<a id="sym-1843852"></a>

## MTL::TextureSwizzleChannels::TextureSwizzleChannels

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 260 · function

```
_MTL_INLINE  MTL::TextureSwizzleChannels::TextureSwizzleChannels(TextureSwizzle r,TextureSwizzle g,TextureSwizzle b,TextureSwizzle a)
```

Границы Ctags · строки 260–267

```
265 Пустое тело функции.
```

<a id="sym-1843853"></a>

## MTL::SharedTextureHandle::alloc

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 270 · function

```
_MTL_INLINE MTL::SharedTextureHandle * MTL::SharedTextureHandle::alloc()
```

Границы Ctags · строки 270–273

```
272 Возвращает NS::Object::alloc<MTL::SharedTextureHandle>(_MTL_PRIVATE_CLS(MTLSharedTextureHandle))
```

<a id="sym-1843854"></a>

## MTL::SharedTextureHandle::init

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 276 · function

```
_MTL_INLINE MTL::SharedTextureHandle * MTL::SharedTextureHandle::init()
```

Границы Ctags · строки 276–279

```
278 Возвращает NS::Object::init<MTL::SharedTextureHandle>()
```

<a id="sym-1843855"></a>

## MTL::SharedTextureHandle::device

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 282 · function

```
_MTL_INLINE MTL::Device * MTL::SharedTextureHandle::device() const
```

Границы Ctags · строки 282–285

```
284 Возвращает Object::sendMessage<MTL::Device*>(this, _MTL_PRIVATE_SEL(device))
```

<a id="sym-1843856"></a>

## MTL::SharedTextureHandle::label

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 288 · function

```
_MTL_INLINE NS::String * MTL::SharedTextureHandle::label() const
```

Границы Ctags · строки 288–291

```
290 Возвращает Object::sendMessage<NS::String*>(this, _MTL_PRIVATE_SEL(label))
```

<a id="sym-1843857"></a>

## MTL::TextureDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 294 · function

```
_MTL_INLINE MTL::TextureDescriptor * MTL::TextureDescriptor::alloc()
```

Границы Ctags · строки 294–297

```
296 Возвращает NS::Object::alloc<MTL::TextureDescriptor>(_MTL_PRIVATE_CLS(MTLTextureDescriptor))
```

<a id="sym-1843858"></a>

## MTL::TextureDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 300 · function

```
_MTL_INLINE MTL::TextureDescriptor * MTL::TextureDescriptor::init()
```

Границы Ctags · строки 300–303

```
302 Возвращает NS::Object::init<MTL::TextureDescriptor>()
```

<a id="sym-1843859"></a>

## MTL::TextureDescriptor::texture2DDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 306 · function

```
_MTL_INLINE MTL::TextureDescriptor * MTL::TextureDescriptor::texture2DDescriptor(MTL::PixelFormat pixelFormat,NS::UInteger width,NS::UInteger height,bool mipmapped)
```

Границы Ctags · строки 306–309

```
308 Возвращает Object::sendMessage<MTL::TextureDescriptor*>(_MTL_PRIVATE_CLS(MTLTextureDescriptor), _MTL_PRIVATE_SEL(texture2DDescriptorWithPixelFormat_width_height_mipmapped_), pixelFormat, width, height, mipmapped)
```

<a id="sym-1843860"></a>

## MTL::TextureDescriptor::textureCubeDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 312 · function

```
_MTL_INLINE MTL::TextureDescriptor * MTL::TextureDescriptor::textureCubeDescriptor(MTL::PixelFormat pixelFormat,NS::UInteger size,bool mipmapped)
```

Границы Ctags · строки 312–315

```
314 Возвращает Object::sendMessage<MTL::TextureDescriptor*>(_MTL_PRIVATE_CLS(MTLTextureDescriptor), _MTL_PRIVATE_SEL(textureCubeDescriptorWithPixelFormat_size_mipmapped_), pixelFormat, size, mipmapped)
```

<a id="sym-1843861"></a>

## MTL::TextureDescriptor::textureBufferDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 318 · function

```
_MTL_INLINE MTL::TextureDescriptor * MTL::TextureDescriptor::textureBufferDescriptor(MTL::PixelFormat pixelFormat,NS::UInteger width,MTL::ResourceOptions resourceOptions,MTL::TextureUsage usage)
```

Границы Ctags · строки 318–321

```
320 Возвращает Object::sendMessage<MTL::TextureDescriptor*>(_MTL_PRIVATE_CLS(MTLTextureDescriptor), _MTL_PRIVATE_SEL(textureBufferDescriptorWithPixelFormat_width_resourceOptions_usage_), pixelFormat, width, resourceOptions, usage)
```

<a id="sym-1843862"></a>

## MTL::TextureDescriptor::textureType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 324 · function

```
_MTL_INLINE MTL::TextureType MTL::TextureDescriptor::textureType() const
```

Границы Ctags · строки 324–327

```
326 Возвращает Object::sendMessage<MTL::TextureType>(this, _MTL_PRIVATE_SEL(textureType))
```

<a id="sym-1843863"></a>

## MTL::TextureDescriptor::setTextureType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 329 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setTextureType(MTL::TextureType textureType)
```

Границы Ctags · строки 329–332

```
331 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setTextureType_), textureType)
```

<a id="sym-1843864"></a>

## MTL::TextureDescriptor::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 335 · function

```
_MTL_INLINE MTL::PixelFormat MTL::TextureDescriptor::pixelFormat() const
```

Границы Ctags · строки 335–338

```
337 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(pixelFormat))
```

<a id="sym-1843865"></a>

## MTL::TextureDescriptor::setPixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 340 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setPixelFormat(MTL::PixelFormat pixelFormat)
```

Границы Ctags · строки 340–343

```
342 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setPixelFormat_), pixelFormat)
```

<a id="sym-1843866"></a>

## MTL::TextureDescriptor::width

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 346 · function

```
_MTL_INLINE NS::UInteger MTL::TextureDescriptor::width() const
```

Границы Ctags · строки 346–349

```
348 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(width))
```

<a id="sym-1843867"></a>

## MTL::TextureDescriptor::setWidth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 351 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setWidth(NS::UInteger width)
```

Границы Ctags · строки 351–354

```
353 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setWidth_), width)
```

<a id="sym-1843868"></a>

## MTL::TextureDescriptor::height

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 357 · function

```
_MTL_INLINE NS::UInteger MTL::TextureDescriptor::height() const
```

Границы Ctags · строки 357–360

```
359 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(height))
```

<a id="sym-1843869"></a>

## MTL::TextureDescriptor::setHeight

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 362 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setHeight(NS::UInteger height)
```

Границы Ctags · строки 362–365

```
364 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setHeight_), height)
```

<a id="sym-1843870"></a>

## MTL::TextureDescriptor::depth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 368 · function

```
_MTL_INLINE NS::UInteger MTL::TextureDescriptor::depth() const
```

Границы Ctags · строки 368–371

```
370 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(depth))
```

<a id="sym-1843871"></a>

## MTL::TextureDescriptor::setDepth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 373 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setDepth(NS::UInteger depth)
```

Границы Ctags · строки 373–376

```
375 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setDepth_), depth)
```

<a id="sym-1843872"></a>

## MTL::TextureDescriptor::mipmapLevelCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 379 · function

```
_MTL_INLINE NS::UInteger MTL::TextureDescriptor::mipmapLevelCount() const
```

Границы Ctags · строки 379–382

```
381 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(mipmapLevelCount))
```

<a id="sym-1843873"></a>

## MTL::TextureDescriptor::setMipmapLevelCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 384 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setMipmapLevelCount(NS::UInteger mipmapLevelCount)
```

Границы Ctags · строки 384–387

```
386 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setMipmapLevelCount_), mipmapLevelCount)
```

<a id="sym-1843874"></a>

## MTL::TextureDescriptor::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 390 · function

```
_MTL_INLINE NS::UInteger MTL::TextureDescriptor::sampleCount() const
```

Границы Ctags · строки 390–393

```
392 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sampleCount))
```

<a id="sym-1843875"></a>

## MTL::TextureDescriptor::setSampleCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 395 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setSampleCount(NS::UInteger sampleCount)
```

Границы Ctags · строки 395–398

```
397 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSampleCount_), sampleCount)
```

<a id="sym-1843876"></a>

## MTL::TextureDescriptor::arrayLength

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 401 · function

```
_MTL_INLINE NS::UInteger MTL::TextureDescriptor::arrayLength() const
```

Границы Ctags · строки 401–404

```
403 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(arrayLength))
```

<a id="sym-1843877"></a>

## MTL::TextureDescriptor::setArrayLength

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 406 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setArrayLength(NS::UInteger arrayLength)
```

Границы Ctags · строки 406–409

```
408 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setArrayLength_), arrayLength)
```

<a id="sym-1843878"></a>

## MTL::TextureDescriptor::resourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 412 · function

```
_MTL_INLINE MTL::ResourceOptions MTL::TextureDescriptor::resourceOptions() const
```

Границы Ctags · строки 412–415

```
414 Возвращает Object::sendMessage<MTL::ResourceOptions>(this, _MTL_PRIVATE_SEL(resourceOptions))
```

<a id="sym-1843879"></a>

## MTL::TextureDescriptor::setResourceOptions

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 417 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setResourceOptions(MTL::ResourceOptions resourceOptions)
```

Границы Ctags · строки 417–420

```
419 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setResourceOptions_), resourceOptions)
```

<a id="sym-1843880"></a>

## MTL::TextureDescriptor::cpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 423 · function

```
_MTL_INLINE MTL::CPUCacheMode MTL::TextureDescriptor::cpuCacheMode() const
```

Границы Ctags · строки 423–426

```
425 Возвращает Object::sendMessage<MTL::CPUCacheMode>(this, _MTL_PRIVATE_SEL(cpuCacheMode))
```

<a id="sym-1843881"></a>

## MTL::TextureDescriptor::setCpuCacheMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 428 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setCpuCacheMode(MTL::CPUCacheMode cpuCacheMode)
```

Границы Ctags · строки 428–431

```
430 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCpuCacheMode_), cpuCacheMode)
```

<a id="sym-1843882"></a>

## MTL::TextureDescriptor::storageMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 434 · function

```
_MTL_INLINE MTL::StorageMode MTL::TextureDescriptor::storageMode() const
```

Границы Ctags · строки 434–437

```
436 Возвращает Object::sendMessage<MTL::StorageMode>(this, _MTL_PRIVATE_SEL(storageMode))
```

<a id="sym-1843883"></a>

## MTL::TextureDescriptor::setStorageMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 439 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setStorageMode(MTL::StorageMode storageMode)
```

Границы Ctags · строки 439–442

```
441 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStorageMode_), storageMode)
```

<a id="sym-1843884"></a>

## MTL::TextureDescriptor::hazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 445 · function

```
_MTL_INLINE MTL::HazardTrackingMode MTL::TextureDescriptor::hazardTrackingMode() const
```

Границы Ctags · строки 445–448

```
447 Возвращает Object::sendMessage<MTL::HazardTrackingMode>(this, _MTL_PRIVATE_SEL(hazardTrackingMode))
```

<a id="sym-1843885"></a>

## MTL::TextureDescriptor::setHazardTrackingMode

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 450 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setHazardTrackingMode(MTL::HazardTrackingMode hazardTrackingMode)
```

Границы Ctags · строки 450–453

```
452 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setHazardTrackingMode_), hazardTrackingMode)
```

<a id="sym-1843886"></a>

## MTL::TextureDescriptor::usage

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 456 · function

```
_MTL_INLINE MTL::TextureUsage MTL::TextureDescriptor::usage() const
```

Границы Ctags · строки 456–459

```
458 Возвращает Object::sendMessage<MTL::TextureUsage>(this, _MTL_PRIVATE_SEL(usage))
```

<a id="sym-1843887"></a>

## MTL::TextureDescriptor::setUsage

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 461 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setUsage(MTL::TextureUsage usage)
```

Границы Ctags · строки 461–464

```
463 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setUsage_), usage)
```

<a id="sym-1843888"></a>

## MTL::TextureDescriptor::allowGPUOptimizedContents

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 467 · function

```
_MTL_INLINE bool MTL::TextureDescriptor::allowGPUOptimizedContents() const
```

Границы Ctags · строки 467–470

```
469 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(allowGPUOptimizedContents))
```

<a id="sym-1843889"></a>

## MTL::TextureDescriptor::setAllowGPUOptimizedContents

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 472 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setAllowGPUOptimizedContents(bool allowGPUOptimizedContents)
```

Границы Ctags · строки 472–475

```
474 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setAllowGPUOptimizedContents_), allowGPUOptimizedContents)
```

<a id="sym-1843890"></a>

## MTL::TextureDescriptor::compressionType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 478 · function

```
_MTL_INLINE MTL::TextureCompressionType MTL::TextureDescriptor::compressionType() const
```

Границы Ctags · строки 478–481

```
480 Возвращает Object::sendMessage<MTL::TextureCompressionType>(this, _MTL_PRIVATE_SEL(compressionType))
```

<a id="sym-1843891"></a>

## MTL::TextureDescriptor::setCompressionType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 483 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setCompressionType(MTL::TextureCompressionType compressionType)
```

Границы Ctags · строки 483–486

```
485 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setCompressionType_), compressionType)
```

<a id="sym-1843892"></a>

## MTL::TextureDescriptor::swizzle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 489 · function

```
_MTL_INLINE MTL::TextureSwizzleChannels MTL::TextureDescriptor::swizzle() const
```

Границы Ctags · строки 489–492

```
491 Возвращает Object::sendMessage<MTL::TextureSwizzleChannels>(this, _MTL_PRIVATE_SEL(swizzle))
```

<a id="sym-1843893"></a>

## MTL::TextureDescriptor::setSwizzle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 494 · function

```
_MTL_INLINE void MTL::TextureDescriptor::setSwizzle(MTL::TextureSwizzleChannels swizzle)
```

Границы Ctags · строки 494–497

```
496 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setSwizzle_), swizzle)
```

<a id="sym-1843894"></a>

## MTL::Texture::rootResource

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 500 · function

```
_MTL_INLINE MTL::Resource * MTL::Texture::rootResource() const
```

Границы Ctags · строки 500–503

```
502 Возвращает Object::sendMessage<MTL::Resource*>(this, _MTL_PRIVATE_SEL(rootResource))
```

<a id="sym-1843895"></a>

## MTL::Texture::parentTexture

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 506 · function

```
_MTL_INLINE MTL::Texture * MTL::Texture::parentTexture() const
```

Границы Ctags · строки 506–509

```
508 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(parentTexture))
```

<a id="sym-1843896"></a>

## MTL::Texture::parentRelativeLevel

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 512 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::parentRelativeLevel() const
```

Границы Ctags · строки 512–515

```
514 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(parentRelativeLevel))
```

<a id="sym-1843897"></a>

## MTL::Texture::parentRelativeSlice

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 518 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::parentRelativeSlice() const
```

Границы Ctags · строки 518–521

```
520 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(parentRelativeSlice))
```

<a id="sym-1843898"></a>

## MTL::Texture::buffer

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 524 · function

```
_MTL_INLINE MTL::Buffer * MTL::Texture::buffer() const
```

Границы Ctags · строки 524–527

```
526 Возвращает Object::sendMessage<MTL::Buffer*>(this, _MTL_PRIVATE_SEL(buffer))
```

<a id="sym-1843899"></a>

## MTL::Texture::bufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 530 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::bufferOffset() const
```

Границы Ctags · строки 530–533

```
532 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(bufferOffset))
```

<a id="sym-1843900"></a>

## MTL::Texture::bufferBytesPerRow

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 536 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::bufferBytesPerRow() const
```

Границы Ctags · строки 536–539

```
538 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(bufferBytesPerRow))
```

<a id="sym-1843901"></a>

## MTL::Texture::iosurface

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 542 · function

```
_MTL_INLINE IOSurfaceRef MTL::Texture::iosurface() const
```

Границы Ctags · строки 542–545

```
544 Возвращает Object::sendMessage<IOSurfaceRef>(this, _MTL_PRIVATE_SEL(iosurface))
```

<a id="sym-1843902"></a>

## MTL::Texture::iosurfacePlane

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 548 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::iosurfacePlane() const
```

Границы Ctags · строки 548–551

```
550 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(iosurfacePlane))
```

<a id="sym-1843903"></a>

## MTL::Texture::textureType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 554 · function

```
_MTL_INLINE MTL::TextureType MTL::Texture::textureType() const
```

Границы Ctags · строки 554–557

```
556 Возвращает Object::sendMessage<MTL::TextureType>(this, _MTL_PRIVATE_SEL(textureType))
```

<a id="sym-1843904"></a>

## MTL::Texture::pixelFormat

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 560 · function

```
_MTL_INLINE MTL::PixelFormat MTL::Texture::pixelFormat() const
```

Границы Ctags · строки 560–563

```
562 Возвращает Object::sendMessage<MTL::PixelFormat>(this, _MTL_PRIVATE_SEL(pixelFormat))
```

<a id="sym-1843905"></a>

## MTL::Texture::width

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 566 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::width() const
```

Границы Ctags · строки 566–569

```
568 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(width))
```

<a id="sym-1843906"></a>

## MTL::Texture::height

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 572 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::height() const
```

Границы Ctags · строки 572–575

```
574 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(height))
```

<a id="sym-1843907"></a>

## MTL::Texture::depth

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 578 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::depth() const
```

Границы Ctags · строки 578–581

```
580 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(depth))
```

<a id="sym-1843908"></a>

## MTL::Texture::mipmapLevelCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 584 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::mipmapLevelCount() const
```

Границы Ctags · строки 584–587

```
586 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(mipmapLevelCount))
```

<a id="sym-1843909"></a>

## MTL::Texture::sampleCount

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 590 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::sampleCount() const
```

Границы Ctags · строки 590–593

```
592 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(sampleCount))
```

<a id="sym-1843910"></a>

## MTL::Texture::arrayLength

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 596 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::arrayLength() const
```

Границы Ctags · строки 596–599

```
598 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(arrayLength))
```

<a id="sym-1843911"></a>

## MTL::Texture::usage

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 602 · function

```
_MTL_INLINE MTL::TextureUsage MTL::Texture::usage() const
```

Границы Ctags · строки 602–605

```
604 Возвращает Object::sendMessage<MTL::TextureUsage>(this, _MTL_PRIVATE_SEL(usage))
```

<a id="sym-1843912"></a>

## MTL::Texture::shareable

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 608 · function

```
_MTL_INLINE bool MTL::Texture::shareable() const
```

Границы Ctags · строки 608–611

```
610 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isShareable))
```

<a id="sym-1843913"></a>

## MTL::Texture::framebufferOnly

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 614 · function

```
_MTL_INLINE bool MTL::Texture::framebufferOnly() const
```

Границы Ctags · строки 614–617

```
616 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isFramebufferOnly))
```

<a id="sym-1843914"></a>

## MTL::Texture::firstMipmapInTail

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 620 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::firstMipmapInTail() const
```

Границы Ctags · строки 620–623

```
622 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(firstMipmapInTail))
```

<a id="sym-1843915"></a>

## MTL::Texture::tailSizeInBytes

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 626 · function

```
_MTL_INLINE NS::UInteger MTL::Texture::tailSizeInBytes() const
```

Границы Ctags · строки 626–629

```
628 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(tailSizeInBytes))
```

<a id="sym-1843916"></a>

## MTL::Texture::isSparse

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 632 · function

```
_MTL_INLINE bool MTL::Texture::isSparse() const
```

Границы Ctags · строки 632–635

```
634 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(isSparse))
```

<a id="sym-1843917"></a>

## MTL::Texture::allowGPUOptimizedContents

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 638 · function

```
_MTL_INLINE bool MTL::Texture::allowGPUOptimizedContents() const
```

Границы Ctags · строки 638–641

```
640 Возвращает Object::sendMessage<bool>(this, _MTL_PRIVATE_SEL(allowGPUOptimizedContents))
```

<a id="sym-1843918"></a>

## MTL::Texture::compressionType

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 644 · function

```
_MTL_INLINE MTL::TextureCompressionType MTL::Texture::compressionType() const
```

Границы Ctags · строки 644–647

```
646 Возвращает Object::sendMessage<MTL::TextureCompressionType>(this, _MTL_PRIVATE_SEL(compressionType))
```

<a id="sym-1843919"></a>

## MTL::Texture::gpuResourceID

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 650 · function

```
_MTL_INLINE MTL::ResourceID MTL::Texture::gpuResourceID() const
```

Границы Ctags · строки 650–653

```
652 Возвращает Object::sendMessage<MTL::ResourceID>(this, _MTL_PRIVATE_SEL(gpuResourceID))
```

<a id="sym-1843920"></a>

## MTL::Texture::getBytes

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 656 · function

```
_MTL_INLINE void MTL::Texture::getBytes(void * pixelBytes,NS::UInteger bytesPerRow,NS::UInteger bytesPerImage,MTL::Region region,NS::UInteger level,NS::UInteger slice)
```

Границы Ctags · строки 656–659

```
658 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(getBytes_bytesPerRow_bytesPerImage_fromRegion_mipmapLevel_slice_), pixelBytes, bytesPerRow, bytesPerImage, region, level, slice)
```

<a id="sym-1843921"></a>

## MTL::Texture::replaceRegion

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 662 · function

```
_MTL_INLINE void MTL::Texture::replaceRegion(MTL::Region region,NS::UInteger level,NS::UInteger slice,const void * pixelBytes,NS::UInteger bytesPerRow,NS::UInteger bytesPerImage)
```

Границы Ctags · строки 662–665

```
664 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(replaceRegion_mipmapLevel_slice_withBytes_bytesPerRow_bytesPerImage_), region, level, slice, pixelBytes, bytesPerRow, bytesPerImage)
```

<a id="sym-1843922"></a>

## MTL::Texture::getBytes

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 668 · function

```
_MTL_INLINE void MTL::Texture::getBytes(void * pixelBytes,NS::UInteger bytesPerRow,MTL::Region region,NS::UInteger level)
```

Границы Ctags · строки 668–671

```
670 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(getBytes_bytesPerRow_fromRegion_mipmapLevel_), pixelBytes, bytesPerRow, region, level)
```

<a id="sym-1843923"></a>

## MTL::Texture::replaceRegion

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 674 · function

```
_MTL_INLINE void MTL::Texture::replaceRegion(MTL::Region region,NS::UInteger level,const void * pixelBytes,NS::UInteger bytesPerRow)
```

Границы Ctags · строки 674–677

```
676 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(replaceRegion_mipmapLevel_withBytes_bytesPerRow_), region, level, pixelBytes, bytesPerRow)
```

<a id="sym-1843924"></a>

## MTL::Texture::newTextureView

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 680 · function

```
_MTL_INLINE MTL::Texture * MTL::Texture::newTextureView(MTL::PixelFormat pixelFormat)
```

Границы Ctags · строки 680–683

```
682 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureViewWithPixelFormat_), pixelFormat)
```

<a id="sym-1843925"></a>

## MTL::Texture::newTextureView

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 686 · function

```
_MTL_INLINE MTL::Texture * MTL::Texture::newTextureView(MTL::PixelFormat pixelFormat,MTL::TextureType textureType,NS::Range levelRange,NS::Range sliceRange)
```

Границы Ctags · строки 686–689

```
688 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureViewWithPixelFormat_textureType_levels_slices_), pixelFormat, textureType, levelRange, sliceRange)
```

<a id="sym-1843926"></a>

## MTL::Texture::newSharedTextureHandle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 692 · function

```
_MTL_INLINE MTL::SharedTextureHandle * MTL::Texture::newSharedTextureHandle()
```

Границы Ctags · строки 692–695

```
694 Возвращает Object::sendMessage<MTL::SharedTextureHandle*>(this, _MTL_PRIVATE_SEL(newSharedTextureHandle))
```

<a id="sym-1843927"></a>

## MTL::Texture::remoteStorageTexture

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 698 · function

```
_MTL_INLINE MTL::Texture * MTL::Texture::remoteStorageTexture() const
```

Границы Ctags · строки 698–701

```
700 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(remoteStorageTexture))
```

<a id="sym-1843928"></a>

## MTL::Texture::newRemoteTextureViewForDevice

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 704 · function

```
_MTL_INLINE MTL::Texture * MTL::Texture::newRemoteTextureViewForDevice(const MTL::Device * device)
```

Границы Ctags · строки 704–707

```
706 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newRemoteTextureViewForDevice_), device)
```

<a id="sym-1843929"></a>

## MTL::Texture::swizzle

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 710 · function

```
_MTL_INLINE MTL::TextureSwizzleChannels MTL::Texture::swizzle() const
```

Границы Ctags · строки 710–713

```
712 Возвращает Object::sendMessage<MTL::TextureSwizzleChannels>(this, _MTL_PRIVATE_SEL(swizzle))
```

<a id="sym-1843930"></a>

## MTL::Texture::newTextureView

Source/ThirdParty/MetalCPP/Metal/MTLTexture.hpp, строка 716 · function

```
_MTL_INLINE MTL::Texture * MTL::Texture::newTextureView(MTL::PixelFormat pixelFormat,MTL::TextureType textureType,NS::Range levelRange,NS::Range sliceRange,MTL::TextureSwizzleChannels swizzle)
```

Границы Ctags · строки 716–719

```
718 Возвращает Object::sendMessage<MTL::Texture*>(this, _MTL_PRIVATE_SEL(newTextureViewWithPixelFormat_textureType_levels_slices_swizzle_), pixelFormat, textureType, levelRange, sliceRange, swizzle)
```

<a id="sym-1843931"></a>

## MTL::Origin::Origin

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 35 · prototype

```
MTL::Origin::Origin()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1843932"></a>

## MTL::Origin::Origin

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 37 · prototype

```
MTL::Origin::Origin(NS::UInteger x,NS::UInteger y,NS::UInteger z)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 111](symbols-1844.md#sym-1843948)

<a id="sym-1843933"></a>

## MTL::Origin::Make

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 39 · prototype

```
Origin MTL::Origin::Make(NS::UInteger x,NS::UInteger y,NS::UInteger z)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843948)

<a id="sym-1843934"></a>

## MTL::Size::Size

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 48 · prototype

```
MTL::Size::Size()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1843935"></a>

## MTL::Size::Size

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 50 · prototype

```
MTL::Size::Size(NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 123](symbols-1844.md#sym-1843950)

<a id="sym-1843936"></a>

## MTL::Size::Make

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 52 · prototype

```
Size MTL::Size::Make(NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843950)

<a id="sym-1843937"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 61 · prototype

```
MTL::Region::Region()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1843938"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 63 · prototype

```
MTL::Region::Region(NS::UInteger x,NS::UInteger width)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 146](symbols-1844.md#sym-1843954) · [строка 151](symbols-1844.md#sym-1843955) · [строка 156](symbols-1844.md#sym-1843956)

<a id="sym-1843939"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 65 · prototype

```
MTL::Region::Region(NS::UInteger x,NS::UInteger y,NS::UInteger width,NS::UInteger height)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 146](symbols-1844.md#sym-1843954) · [строка 151](symbols-1844.md#sym-1843955) · [строка 156](symbols-1844.md#sym-1843956)

<a id="sym-1843940"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 67 · prototype

```
MTL::Region::Region(NS::UInteger x,NS::UInteger y,NS::UInteger z,NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 146](symbols-1844.md#sym-1843954) · [строка 151](symbols-1844.md#sym-1843955) · [строка 156](symbols-1844.md#sym-1843956)

<a id="sym-1843941"></a>

## MTL::Region::Make1D

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 69 · prototype

```
Region MTL::Region::Make1D(NS::UInteger x,NS::UInteger width)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843954)

<a id="sym-1843942"></a>

## MTL::Region::Make2D

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 71 · prototype

```
Region MTL::Region::Make2D(NS::UInteger x,NS::UInteger y,NS::UInteger width,NS::UInteger height)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843955)

<a id="sym-1843943"></a>

## MTL::Region::Make3D

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 73 · prototype

```
Region MTL::Region::Make3D(NS::UInteger x,NS::UInteger y,NS::UInteger z,NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843956)

<a id="sym-1843944"></a>

## MTL::SamplePosition::SamplePosition

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 85 · prototype

```
MTL::SamplePosition::SamplePosition()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1843945"></a>

## MTL::SamplePosition::SamplePosition

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 87 · prototype

```
MTL::SamplePosition::SamplePosition(float _x,float _y)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-1844.md#sym-1843958)

<a id="sym-1843946"></a>

## MTL::SamplePosition::Make

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 89 · prototype

```
SamplePosition MTL::SamplePosition::Make(float x,float y)
```

[Разбор связанной реализации](symbols-1844.md#sym-1843958)

<a id="sym-1843947"></a>

## MTL::Origin::Origin

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 102 · function

```
_MTL_INLINE MTL::Origin::Origin(NS::UInteger _x,NS::UInteger _y,NS::UInteger _z)
```

Границы Ctags · строки 102–107

```
106 Пустое тело функции.
```

<a id="sym-1843948"></a>

## MTL::Origin::Make

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 109 · function

```
_MTL_INLINE MTL::Origin MTL::Origin::Make(NS::UInteger x,NS::UInteger y,NS::UInteger z)
```

Возвращает результат Origin с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 109–112

```
111 Возвращает Origin(x, y, z)
```

<a id="sym-1843949"></a>

## MTL::Size::Size

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 114 · function

```
_MTL_INLINE MTL::Size::Size(NS::UInteger _width,NS::UInteger _height,NS::UInteger _depth)
```

Границы Ctags · строки 114–119

```
118 Пустое тело функции.
```

<a id="sym-1843950"></a>

## MTL::Size::Make

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 121 · function

```
_MTL_INLINE MTL::Size MTL::Size::Make(NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

Возвращает результат Size с аргументами width, height, depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает Size(width, height, depth)
```

<a id="sym-1843951"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 126 · function

```
_MTL_INLINE MTL::Region::Region(NS::UInteger x,NS::UInteger width)
```

Границы Ctags · строки 126–130

```
129 Пустое тело функции.
```

<a id="sym-1843952"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 132 · function

```
_MTL_INLINE MTL::Region::Region(NS::UInteger x,NS::UInteger y,NS::UInteger width,NS::UInteger height)
```

Границы Ctags · строки 132–136

```
135 Пустое тело функции.
```

<a id="sym-1843953"></a>

## MTL::Region::Region

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 138 · function

```
_MTL_INLINE MTL::Region::Region(NS::UInteger x,NS::UInteger y,NS::UInteger z,NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

Границы Ctags · строки 138–142

```
141 Пустое тело функции.
```

<a id="sym-1843954"></a>

## MTL::Region::Make1D

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 144 · function

```
_MTL_INLINE MTL::Region MTL::Region::Make1D(NS::UInteger x,NS::UInteger width)
```

Возвращает результат Region с аргументами x, width. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–147

```
146 Возвращает Region(x, width)
```

<a id="sym-1843955"></a>

## MTL::Region::Make2D

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 149 · function

```
_MTL_INLINE MTL::Region MTL::Region::Make2D(NS::UInteger x,NS::UInteger y,NS::UInteger width,NS::UInteger height)
```

Возвращает результат Region с аргументами x, y, width, height. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–152

```
151 Возвращает Region(x, y, width, height)
```

<a id="sym-1843956"></a>

## MTL::Region::Make3D

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 154 · function

```
_MTL_INLINE MTL::Region MTL::Region::Make3D(NS::UInteger x,NS::UInteger y,NS::UInteger z,NS::UInteger width,NS::UInteger height,NS::UInteger depth)
```

Возвращает результат Region с аргументами x, y, z, width, height, depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 154–157

```
156 Возвращает Region(x, y, z, width, height, depth)
```

<a id="sym-1843957"></a>

## MTL::SamplePosition::SamplePosition

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 159 · function

```
_MTL_INLINE MTL::SamplePosition::SamplePosition(float _x,float _y)
```

Границы Ctags · строки 159–163

```
162 Пустое тело функции.
```

<a id="sym-1843958"></a>

## MTL::SamplePosition::Make

Source/ThirdParty/MetalCPP/Metal/MTLTypes.hpp, строка 165 · function

```
_MTL_INLINE MTL::SamplePosition MTL::SamplePosition::Make(float x,float y)
```

Возвращает результат SamplePosition с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–168

```
167 Возвращает SamplePosition(x, y)
```

<a id="sym-1843959"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 36 · function

```
MTL::_MTL_ENUM(NS::UInteger,VertexFormat)
```

AST с фрагментами · строки 36–91

```
37 Операция — VertexFormatInvalid = 0, VertexFormatUChar2 = 1, VertexFormatUChar3 = 2, VertexFormatUChar4 = 3, VertexFormatChar2 = 4, VertexFormatChar3 = 5, VertexFormatChar4 = 6, VertexFormatUChar2Normalized = 7, VertexFormatUChar3Normalized = 8, VertexFormatUChar4Normalized = 9, VertexFormatChar2Normalized = 10, VertexFormatChar3Normalized = 11, VertexFormatChar4Normalized = 12, VertexFormatUShort2 = 13, VertexFormatUShort3 = 14, VertexFormatUShort4 = 15, VertexFormatShort2 = 16, VertexFormatShort3 = 17, VertexFormatShort4 = 18, VertexFormatUShort2Normalized = 19, VertexFormatUShort3Normalized = 20, VertexFormatUShort4Normalized = 21, VertexFormatShort2Normalized = 22, VertexFormatShort3Normalized = 23, VertexFormatShort4Normalized = 24, VertexFormatHalf2 = 25, VertexFormatHalf3 = 26, VertexFormatHalf4 = 27, VertexFormatFloat = 28, VertexFormatFloat2 = 29, VertexFormatFloat3 = 30, VertexFormatFloat4 = 31, VertexFormatInt = 32, VertexFormatInt2 = 33, VertexFormatInt3 = 34, VertexFormatInt4 = 35, VertexFormatUInt = 36, VertexFormatUInt2 = 37, VertexFormatUInt3 = 38, VertexFormatUInt4 = 39, VertexFormatInt1010102Normalized = 40, VertexFormatUInt1010102Normalized = 41, VertexFormatUChar4Normalized_BGRA = 42, VertexFormatUChar = 45, VertexFormatChar = 46, VertexFormatUCharNormalized = 47, VertexFormatCharNormalized = 48, VertexFormatUShort = 49, VertexFormatShort = 50, VertexFormatUShortNormalized = 51, VertexFormatShortNormalized = 52, VertexFormatHalf = 53, VertexFormatFloatRG11B10 = 54, VertexFormatFloatRGB9E5 = 55
```

<a id="sym-1843960"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 93 · function

```
MTL::_MTL_ENUM(NS::UInteger,VertexStepFunction)
```

AST с фрагментами · строки 93–99

```
94 Операция — VertexStepFunctionConstant = 0, VertexStepFunctionPerVertex = 1, VertexStepFunctionPerInstance = 2, VertexStepFunctionPerPatch = 3, VertexStepFunctionPerPatchControlPoint = 4
```

<a id="sym-1843961"></a>

## MTL::VertexBufferLayoutDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 104 · prototype

```
class:VertexBufferLayoutDescriptor * MTL::VertexBufferLayoutDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843991)

<a id="sym-1843962"></a>

## MTL::VertexBufferLayoutDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 106 · prototype

```
class:VertexBufferLayoutDescriptor * MTL::VertexBufferLayoutDescriptor::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843992)

<a id="sym-1843963"></a>

## MTL::VertexBufferLayoutDescriptor::stride

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 108 · prototype

```
NS::UInteger MTL::VertexBufferLayoutDescriptor::stride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843964"></a>

## MTL::VertexBufferLayoutDescriptor::setStride

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 109 · prototype

```
void MTL::VertexBufferLayoutDescriptor::setStride(NS::UInteger stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843965"></a>

## MTL::VertexBufferLayoutDescriptor::stepFunction

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 111 · prototype

```
MTL::VertexStepFunction MTL::VertexBufferLayoutDescriptor::stepFunction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843966"></a>

## MTL::VertexBufferLayoutDescriptor::setStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 112 · prototype

```
void MTL::VertexBufferLayoutDescriptor::setStepFunction(MTL::VertexStepFunction stepFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843967"></a>

## MTL::VertexBufferLayoutDescriptor::stepRate

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 114 · prototype

```
NS::UInteger MTL::VertexBufferLayoutDescriptor::stepRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843968"></a>

## MTL::VertexBufferLayoutDescriptor::setStepRate

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 115 · prototype

```
void MTL::VertexBufferLayoutDescriptor::setStepRate(NS::UInteger stepRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843969"></a>

## MTL::VertexBufferLayoutDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 121 · prototype

```
class:VertexBufferLayoutDescriptorArray * MTL::VertexBufferLayoutDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1844.md#sym-1843999)

<a id="sym-1843970"></a>

## MTL::VertexBufferLayoutDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 123 · prototype

```
class:VertexBufferLayoutDescriptorArray * MTL::VertexBufferLayoutDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1844.md#sym-1844000)

<a id="sym-1843971"></a>

## MTL::VertexBufferLayoutDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 125 · prototype

```
class:VertexBufferLayoutDescriptor * MTL::VertexBufferLayoutDescriptorArray::object(NS::UInteger index)
```

[Разбор связанной реализации](symbols-1845.md#sym-1844001)

<a id="sym-1843972"></a>

## MTL::VertexBufferLayoutDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 127 · prototype

```
void MTL::VertexBufferLayoutDescriptorArray::setObject(const class VertexBufferLayoutDescriptor * bufferDesc,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843973"></a>

## MTL::VertexAttributeDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 133 · prototype

```
class:VertexAttributeDescriptor * MTL::VertexAttributeDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844003)

<a id="sym-1843974"></a>

## MTL::VertexAttributeDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 135 · prototype

```
class:VertexAttributeDescriptor * MTL::VertexAttributeDescriptor::init()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844004)

<a id="sym-1843975"></a>

## MTL::VertexAttributeDescriptor::format

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 137 · prototype

```
MTL::VertexFormat MTL::VertexAttributeDescriptor::format() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843976"></a>

## MTL::VertexAttributeDescriptor::setFormat

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 138 · prototype

```
void MTL::VertexAttributeDescriptor::setFormat(MTL::VertexFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843977"></a>

## MTL::VertexAttributeDescriptor::offset

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 140 · prototype

```
NS::UInteger MTL::VertexAttributeDescriptor::offset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843978"></a>

## MTL::VertexAttributeDescriptor::setOffset

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 141 · prototype

```
void MTL::VertexAttributeDescriptor::setOffset(NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843979"></a>

## MTL::VertexAttributeDescriptor::bufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 143 · prototype

```
NS::UInteger MTL::VertexAttributeDescriptor::bufferIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1843980"></a>

## MTL::VertexAttributeDescriptor::setBufferIndex

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 144 · prototype

```
void MTL::VertexAttributeDescriptor::setBufferIndex(NS::UInteger bufferIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843981"></a>

## MTL::VertexAttributeDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 150 · prototype

```
class:VertexAttributeDescriptorArray * MTL::VertexAttributeDescriptorArray::alloc()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844011)

<a id="sym-1843982"></a>

## MTL::VertexAttributeDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 152 · prototype

```
class:VertexAttributeDescriptorArray * MTL::VertexAttributeDescriptorArray::init()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844012)

<a id="sym-1843983"></a>

## MTL::VertexAttributeDescriptorArray::object

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 154 · prototype

```
class:VertexAttributeDescriptor * MTL::VertexAttributeDescriptorArray::object(NS::UInteger index)
```

[Разбор связанной реализации](symbols-1845.md#sym-1844013)

<a id="sym-1843984"></a>

## MTL::VertexAttributeDescriptorArray::setObject

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 156 · prototype

```
void MTL::VertexAttributeDescriptorArray::setObject(const class VertexAttributeDescriptor * attributeDesc,NS::UInteger index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1843985"></a>

## MTL::VertexDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 162 · prototype

```
class:VertexDescriptor * MTL::VertexDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844015)

<a id="sym-1843986"></a>

## MTL::VertexDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 164 · prototype

```
class:VertexDescriptor * MTL::VertexDescriptor::init()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844016)

<a id="sym-1843987"></a>

## MTL::VertexDescriptor::vertexDescriptor

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 166 · prototype

```
class:VertexDescriptor * MTL::VertexDescriptor::vertexDescriptor()
```

[Разбор связанной реализации](symbols-1845.md#sym-1844017)

<a id="sym-1843988"></a>

## MTL::VertexDescriptor::layouts

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 168 · prototype

```
class:VertexBufferLayoutDescriptorArray * MTL::VertexDescriptor::layouts() const
```

[Разбор связанной реализации](symbols-1845.md#sym-1844018)

<a id="sym-1843989"></a>

## MTL::VertexDescriptor::attributes

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 170 · prototype

```
class:VertexAttributeDescriptorArray * MTL::VertexDescriptor::attributes() const
```

[Разбор связанной реализации](symbols-1845.md#sym-1844019)

<a id="sym-1843990"></a>

## MTL::VertexDescriptor::reset

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 172 · prototype

```
void MTL::VertexDescriptor::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1843991"></a>

## MTL::VertexBufferLayoutDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 178 · function

```
_MTL_INLINE MTL::VertexBufferLayoutDescriptor * MTL::VertexBufferLayoutDescriptor::alloc()
```

Границы Ctags · строки 178–181

```
180 Возвращает NS::Object::alloc<MTL::VertexBufferLayoutDescriptor>(_MTL_PRIVATE_CLS(MTLVertexBufferLayoutDescriptor))
```

<a id="sym-1843992"></a>

## MTL::VertexBufferLayoutDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 184 · function

```
_MTL_INLINE MTL::VertexBufferLayoutDescriptor * MTL::VertexBufferLayoutDescriptor::init()
```

Границы Ctags · строки 184–187

```
186 Возвращает NS::Object::init<MTL::VertexBufferLayoutDescriptor>()
```

<a id="sym-1843993"></a>

## MTL::VertexBufferLayoutDescriptor::stride

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 190 · function

```
_MTL_INLINE NS::UInteger MTL::VertexBufferLayoutDescriptor::stride() const
```

Границы Ctags · строки 190–193

```
192 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(stride))
```

<a id="sym-1843994"></a>

## MTL::VertexBufferLayoutDescriptor::setStride

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 195 · function

```
_MTL_INLINE void MTL::VertexBufferLayoutDescriptor::setStride(NS::UInteger stride)
```

Границы Ctags · строки 195–198

```
197 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStride_), stride)
```

<a id="sym-1843995"></a>

## MTL::VertexBufferLayoutDescriptor::stepFunction

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 201 · function

```
_MTL_INLINE MTL::VertexStepFunction MTL::VertexBufferLayoutDescriptor::stepFunction() const
```

Границы Ctags · строки 201–204

```
203 Возвращает Object::sendMessage<MTL::VertexStepFunction>(this, _MTL_PRIVATE_SEL(stepFunction))
```

<a id="sym-1843996"></a>

## MTL::VertexBufferLayoutDescriptor::setStepFunction

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 206 · function

```
_MTL_INLINE void MTL::VertexBufferLayoutDescriptor::setStepFunction(MTL::VertexStepFunction stepFunction)
```

Границы Ctags · строки 206–209

```
208 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStepFunction_), stepFunction)
```

<a id="sym-1843997"></a>

## MTL::VertexBufferLayoutDescriptor::stepRate

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 212 · function

```
_MTL_INLINE NS::UInteger MTL::VertexBufferLayoutDescriptor::stepRate() const
```

Границы Ctags · строки 212–215

```
214 Возвращает Object::sendMessage<NS::UInteger>(this, _MTL_PRIVATE_SEL(stepRate))
```

<a id="sym-1843998"></a>

## MTL::VertexBufferLayoutDescriptor::setStepRate

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 217 · function

```
_MTL_INLINE void MTL::VertexBufferLayoutDescriptor::setStepRate(NS::UInteger stepRate)
```

Границы Ctags · строки 217–220

```
219 Вызывает Object::sendMessage<void>(this, _MTL_PRIVATE_SEL(setStepRate_), stepRate)
```

<a id="sym-1843999"></a>

## MTL::VertexBufferLayoutDescriptorArray::alloc

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 223 · function

```
_MTL_INLINE MTL::VertexBufferLayoutDescriptorArray * MTL::VertexBufferLayoutDescriptorArray::alloc()
```

Границы Ctags · строки 223–226

```
225 Возвращает NS::Object::alloc<MTL::VertexBufferLayoutDescriptorArray>(_MTL_PRIVATE_CLS(MTLVertexBufferLayoutDescriptorArray))
```

<a id="sym-1844000"></a>

## MTL::VertexBufferLayoutDescriptorArray::init

Source/ThirdParty/MetalCPP/Metal/MTLVertexDescriptor.hpp, строка 229 · function

```
_MTL_INLINE MTL::VertexBufferLayoutDescriptorArray * MTL::VertexBufferLayoutDescriptorArray::init()
```

Границы Ctags · строки 229–232

```
231 Возвращает NS::Object::init<MTL::VertexBufferLayoutDescriptorArray>()
```

