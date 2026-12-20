# Записи 1600001–1601000

[По модулям](README.md) · [Предыдущий том](symbols-1600.md) · [Следующий том](symbols-1602.md)

<a id="sym-1600001"></a>

## FVulkanSubpassDescription::SetDepthStencilResolveAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 220 · function

```
void FVulkanSubpassDescription::SetDepthStencilResolveAttachment(VkSubpassDescriptionDepthStencilResolveKHR * DepthStencilResolveAttachmentDesc)
```

AST · строки 220–225

```
222 Объявляет — const void* Next = pNext;
223 Записывает в pNext значение DepthStencilResolveAttachmentDesc
224 Записывает в DepthStencilResolveAttachmentDesc->pNext значение Next
```

<a id="sym-1600002"></a>

## FVulkanSubpassDescription::SetShadingRateAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 227 · function

```
void FVulkanSubpassDescription::SetShadingRateAttachment(VkFragmentShadingRateAttachmentInfoKHR * ShadingRateAttachmentInfo)
```

AST · строки 227–232

```
229 Объявляет — const void* Next = pNext;
230 Записывает в pNext значение ShadingRateAttachmentInfo
231 Записывает в ShadingRateAttachmentInfo->pNext значение Next
```

<a id="sym-1600003"></a>

## FVulkanSubpassDescription::SetMultiViewMask

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 234 · function

```
void FVulkanSubpassDescription::SetMultiViewMask(uint32_t Mask)
```

Выполняет присваивание viewMask из Mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в viewMask значение Mask
```

<a id="sym-1600004"></a>

## FVulkanSubpassDependency::FVulkanSubpassDependency

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 250 · function

```
FVulkanSubpassDependency::FVulkanSubpassDependency()
```

AST · строки 250–253

```
252 Вызывает FMemory::Memzero(this, sizeof(VkSubpassDependency))
```

<a id="sym-1600005"></a>

## FVulkanSubpassDependency::FVulkanSubpassDependency

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 260 · function

```
FVulkanSubpassDependency::FVulkanSubpassDependency()
```

AST · строки 260–264

```
262 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_SUBPASS_DEPENDENCY_2)
263 Записывает в viewOffset значение 0
```

<a id="sym-1600006"></a>

## FVulkanAttachmentDescription::FVulkanAttachmentDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 276 · function

```
FVulkanAttachmentDescription::FVulkanAttachmentDescription()
```

AST · строки 276–279

```
278 Вызывает FMemory::Memzero(this, sizeof(VkAttachmentDescription))
```

<a id="sym-1600007"></a>

## FVulkanAttachmentDescription::FVulkanAttachmentDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 281 · function

```
FVulkanAttachmentDescription::FVulkanAttachmentDescription(const VkAttachmentDescription & InDesc)
```

AST · строки 281–292

```
283 Записывает в flags значение InDesc.flags
284 Записывает в format значение InDesc.format
285 Записывает в samples значение InDesc.samples
286 Записывает в loadOp значение InDesc.loadOp
287 Записывает в storeOp значение InDesc.storeOp
288 Записывает в stencilLoadOp значение InDesc.stencilLoadOp
289 Записывает в stencilStoreOp значение InDesc.stencilStoreOp
290 Записывает в initialLayout значение InDesc.initialLayout
291 Записывает в finalLayout значение InDesc.finalLayout
```

<a id="sym-1600008"></a>

## FVulkanAttachmentDescription::FVulkanAttachmentDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 294 · function

```
FVulkanAttachmentDescription::FVulkanAttachmentDescription(const VkAttachmentDescription & InDesc,const VkAttachmentDescriptionStencilLayout * InStencilDesc,bool bSupportsParallelRendering)
```

AST · строки 294–309

```
296 Записывает в flags значение InDesc.flags
297 Записывает в format значение InDesc.format
298 Записывает в samples значение InDesc.samples
299 Записывает в loadOp значение InDesc.loadOp
300 Записывает в storeOp значение InDesc.storeOp
301 Записывает в stencilLoadOp значение InDesc.stencilLoadOp
302 Записывает в stencilStoreOp значение InDesc.stencilStoreOp
304 Объявляет — const bool bHasStencilLayout = VulkanRHI::VulkanFormatHasStencil(InDesc.format) && (InStencilDesc != nullptr);
305 Объявляет — const VkImageLayout StencilInitialLayout = bHasStencilLayout ? InStencilDesc->stencilInitialLayout : VK_IMAGE_LAYOUT_UNDEFINED;
306 Записывает в initialLayout значение VulkanRHI::GetMergedDepthStencilLayout(InDesc.initialLayout, StencilInitialLayout)
307 Объявляет — const VkImageLayout StencilFinalLayout = bHasStencilLayout ? InStencilDesc->stencilFinalLayout : VK_IMAGE_LAYOUT_UNDEFINED;
308 Записывает в finalLayout значение VulkanRHI::GetMergedDepthStencilLayout(InDesc.finalLayout, StencilFinalLayout)
```

<a id="sym-1600009"></a>

## FVulkanAttachmentDescription::FVulkanAttachmentDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 316 · function

```
FVulkanAttachmentDescription::FVulkanAttachmentDescription()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2)
```

<a id="sym-1600010"></a>

## FVulkanAttachmentDescription::FVulkanAttachmentDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 321 · function

```
FVulkanAttachmentDescription::FVulkanAttachmentDescription(const VkAttachmentDescription & InDesc)
```

AST · строки 321–334

```
323 Записывает в sType значение VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2
324 Записывает в pNext значение nullptr
325 Записывает в flags значение InDesc.flags
326 Записывает в format значение InDesc.format
327 Записывает в samples значение InDesc.samples
328 Записывает в loadOp значение InDesc.loadOp
329 Записывает в storeOp значение InDesc.storeOp
330 Записывает в stencilLoadOp значение InDesc.stencilLoadOp
331 Записывает в stencilStoreOp значение InDesc.stencilStoreOp
332 Записывает в initialLayout значение InDesc.initialLayout
333 Записывает в finalLayout значение InDesc.finalLayout
```

<a id="sym-1600011"></a>

## FVulkanAttachmentDescription::FVulkanAttachmentDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 336 · function

```
FVulkanAttachmentDescription::FVulkanAttachmentDescription(const VkAttachmentDescription & InDesc,const VkAttachmentDescriptionStencilLayout * InStencilDesc,bool bSupportsParallelRendering)
```

AST · строки 336–365

```
338 Если (FVulkanPlatform::RequiresMergedDepthStencilLayout())
340   Записывает в bSupportsParallelRendering значение false
342 Объявляет — const bool bHasStencilLayout = bSupportsParallelRendering && VulkanRHI::VulkanFormatHasStencil(InDesc.format) && (InStencilDesc != nullptr);
344 Записывает в sType значение VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2
345 Записывает в pNext значение (bHasStencilLayout && (InStencilDesc->stencilFinalLayout != VK_IMAGE_LAYOUT_UNDEFINED)) ? InStencilDesc : nullptr
346 Записывает в flags значение InDesc.flags
347 Записывает в format значение InDesc.format
348 Записывает в samples значение InDesc.samples
349 Записывает в loadOp значение InDesc.loadOp
350 Записывает в storeOp значение InDesc.storeOp
351 Записывает в stencilLoadOp значение InDesc.stencilLoadOp
352 Записывает в stencilStoreOp значение InDesc.stencilStoreOp
353 Если (bSupportsParallelRendering)
355   Записывает в initialLayout значение InDesc.initialLayout
356   Записывает в finalLayout значение InDesc.finalLayout
358 Иначе
360   Объявляет — const VkImageLayout StencilInitialLayout = InStencilDesc ? InStencilDesc->stencilInitialLayout : VK_IMAGE_LAYOUT_UNDEFINED;
361   Записывает в initialLayout значение VulkanRHI::GetMergedDepthStencilLayout(InDesc.initialLayout, StencilInitialLayout)
362   Объявляет — const VkImageLayout StencilFinalLayout = InStencilDesc ? InStencilDesc->stencilFinalLayout : VK_IMAGE_LAYOUT_UNDEFINED;
363   Записывает в finalLayout значение VulkanRHI::GetMergedDepthStencilLayout(InDesc.finalLayout, StencilFinalLayout)
```

<a id="sym-1600012"></a>

## FVulkanRenderPassCreateInfo::FVulkanRenderPassCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 376 · function

```
FVulkanRenderPassCreateInfo::FVulkanRenderPassCreateInfo()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO)
```

<a id="sym-1600013"></a>

## FVulkanRenderPassCreateInfo::SetCorrelationMask

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 381 · function

```
void FVulkanRenderPassCreateInfo::SetCorrelationMask(const uint32_t * MaskPtr)
```

AST · строки 381–384

```
382 Пустое тело функции.
```

<a id="sym-1600014"></a>

## FVulkanRenderPassCreateInfo::Create

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 386 · function

```
VkRenderPass FVulkanRenderPassCreateInfo::Create(FVulkanDevice & Device)
```

AST · строки 386–391

```
388 Объявляет — VkRenderPass Handle = VK_NULL_HANDLE;
389 Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkCreateRenderPass(Device.GetHandle(), this, VULKAN_CPU_ALLOCATOR, &Handle))
390 Возвращает Handle
```

<a id="sym-1600015"></a>

## FVulkanRenderPassFragmentDensityMapCreateInfoEXT::FVulkanRenderPassFragmentDensityMapCreateInfoEXT

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 397 · function

```
FVulkanRenderPassFragmentDensityMapCreateInfoEXT::FVulkanRenderPassFragmentDensityMapCreateInfoEXT()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT)
```

<a id="sym-1600016"></a>

## FVulkanRenderPassMultiviewCreateInfo::FVulkanRenderPassMultiviewCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 406 · function

```
FVulkanRenderPassMultiviewCreateInfo::FVulkanRenderPassMultiviewCreateInfo()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_RENDER_PASS_MULTIVIEW_CREATE_INFO. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_RENDER_PASS_MULTIVIEW_CREATE_INFO)
```

<a id="sym-1600017"></a>

## FVulkanRenderPassCreateInfo::FVulkanRenderPassCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 416 · function

```
FVulkanRenderPassCreateInfo::FVulkanRenderPassCreateInfo()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO_2. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO_2)
```

<a id="sym-1600018"></a>

## FVulkanRenderPassCreateInfo::SetCorrelationMask

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 421 · function

```
void FVulkanRenderPassCreateInfo::SetCorrelationMask(const uint32_t * MaskPtr)
```

AST · строки 421–425

```
423 Записывает в correlatedViewMaskCount значение 1
424 Записывает в pCorrelatedViewMasks значение MaskPtr
```

<a id="sym-1600019"></a>

## FVulkanRenderPassCreateInfo::Create

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 427 · function

```
VkRenderPass FVulkanRenderPassCreateInfo::Create(FVulkanDevice & Device)
```

AST · строки 427–432

```
429 Объявляет — VkRenderPass Handle = VK_NULL_HANDLE;
430 Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkCreateRenderPass2KHR(Device.GetHandle(), this, VULKAN_CPU_ALLOCATOR, &Handle))
431 Возвращает Handle
```

<a id="sym-1600020"></a>

## FVulkanFragmentShadingRateAttachmentInfo::FVulkanFragmentShadingRateAttachmentInfo

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 438 · function

```
FVulkanFragmentShadingRateAttachmentInfo::FVulkanFragmentShadingRateAttachmentInfo()
```

AST · строки 438–444

```
440 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR)
443 Записывает в shadingRateAttachmentTexelSize значение { (uint32)GRHIVariableRateShadingImageTileMinWidth, (uint32)GRHIVariableRateShadingImageTileMinHeight }
```

<a id="sym-1600021"></a>

## FVulkanFragmentShadingRateAttachmentInfo::SetReference

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 446 · function

```
void FVulkanFragmentShadingRateAttachmentInfo::SetReference(FVulkanAttachmentReference<VkAttachmentReference2> * AttachmentReference)
```

Выполняет присваивание pFragmentShadingRateAttachment из AttachmentReference. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–449

```
448 Записывает в pFragmentShadingRateAttachment значение AttachmentReference
```

<a id="sym-1600022"></a>

## FVulkanDepthStencilResolveSubpassDesc::FVulkanDepthStencilResolveSubpassDesc

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 455 · function

```
FVulkanDepthStencilResolveSubpassDesc::FVulkanDepthStencilResolveSubpassDesc()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_DEPTH_STENCIL_RESOLVE. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_DEPTH_STENCIL_RESOLVE)
```

<a id="sym-1600023"></a>

## FVulkanDepthStencilResolveSubpassDesc::SetResolveModes

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 460 · function

```
void FVulkanDepthStencilResolveSubpassDesc::SetResolveModes(VkResolveModeFlagBits DepthMode,VkResolveModeFlagBits StencilMode)
```

AST · строки 460–464

```
462 Записывает в depthResolveMode значение DepthMode
463 Записывает в stencilResolveMode значение StencilMode
```

<a id="sym-1600024"></a>

## FVulkanDepthStencilResolveSubpassDesc::SetReference

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 466 · function

```
void FVulkanDepthStencilResolveSubpassDesc::SetReference(FVulkanAttachmentReference<VkAttachmentReference2> * AttachmentReference)
```

Выполняет присваивание pDepthStencilResolveAttachment из AttachmentReference. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–469

```
468 Записывает в pDepthStencilResolveAttachment значение AttachmentReference
```

<a id="sym-1600025"></a>

## FVulkanRenderPass::GetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 475 · function

```
const FVulkanRenderTargetLayout & FVulkanRenderPass::GetLayout() const
```

Границы Ctags · строки 475–478

```
477 Возвращает Layout
```

<a id="sym-1600026"></a>

## FVulkanRenderPass::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 480 · function

```
VkRenderPass FVulkanRenderPass::GetHandle() const
```

AST · строки 480–483

```
482 Возвращает RenderPass
```

<a id="sym-1600027"></a>

## FVulkanRenderPass::GetNumUsedClearValues

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 485 · function

```
uint32 FVulkanRenderPass::GetNumUsedClearValues() const
```

AST · строки 485–488

```
487 Возвращает NumUsedClearValues
```

<a id="sym-1600028"></a>

## FVulkanRenderPass::FVulkanRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 494 · prototype

```
FVulkanRenderPass::FVulkanRenderPass(FVulkanDevice & Device,const FVulkanRenderTargetLayout & RTLayout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599717)

<a id="sym-1600029"></a>

## FVulkanRenderPass::~FVulkanRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 495 · prototype

```
FVulkanRenderPass::~FVulkanRenderPass()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599718)

<a id="sym-1600030"></a>

## FVulkanRenderPassBuilder::FVulkanRenderPassBuilder

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 510 · function

```
FVulkanRenderPassBuilder::FVulkanRenderPassBuilder(FVulkanDevice & InDevice)
```

AST · строки 510–513

```
511 Инициализирует — : Device(InDevice) , CorrelationMask(0)
513 Пустое тело функции.
```

<a id="sym-1600031"></a>

## FVulkanRenderPassBuilder::BuildCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 515 · function

```
void FVulkanRenderPassBuilder::BuildCreateInfo(const FVulkanRenderTargetLayout & RTLayout)
```

AST · строки 515–863

```
517 Объявляет — uint32 NumSubpasses = 0;
518 Объявляет — uint32 NumDependencies = 0;
521 Объявляет — uint32 MultiviewMask = (0b1 << RTLayout.GetMultiViewCount()) - 1;
523 Объявляет — const bool bDeferredShadingSubpass = RTLayout.GetSubpassHint() == ESubpassHint::DeferredShadingSubpass;
524 Объявляет — const bool bApplyFragmentShadingRate = GRHISupportsAttachmentVariableRateShading && RTLayout.GetFragmentDensityAttachmentReference() != nullptr && Device.GetOptionalExtensions().HasKHRFragmentShadingRate && Device.GetOptionalExtensionProperties().FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE;
528 Объявляет — const bool bResolveDepth = GRHISupportsDepthStencilResolve && Device.GetOptionalExtensions().HasKHRDepthStencilResolve && RTLayout.GetHasDepthStencilResolve();
532 Объявляет — const bool bCustomResolveSubpass = RTLayout.GetSubpassHint() == ESubpassHint::CustomResolveSubpass;
533 Объявляет — const bool bDepthReadSubpass = bCustomResolveSubpass || (RTLayout.GetSubpassHint() == ESubpassHint::DepthReadSubpass);
534 Объявляет — const bool bHasDepthStencilAttachmentReference = (RTLayout.GetDepthAttachmentReference() != nullptr);
536 Если (bApplyFragmentShadingRate)
538   Вызывает ShadingRateAttachmentReference.SetAttachment(*RTLayout.GetFragmentDensityAttachmentReference(), VkImageAspectFlagBits::VK_IMAGE_ASPECT_COLOR_BIT)
539   Вызывает FragmentShadingRateAttachmentInfo.SetReference(&ShadingRateAttachmentReference)
542 Если (bResolveDepth)
544   Вызывает DepthStencilResolveAttachmentReference.SetAttachment(*RTLayout.GetDepthStencilResolveAttachmentReference(), VkImageAspectFlagBits::VK_IMAGE_ASPECT_NONE)
547   Вызывает DepthStencilResolveSubpassDesc.SetResolveModes(VK_RESOLVE_MODE_SAMPLE_ZERO_BIT, VK_RESOLVE_MODE_SAMPLE_ZERO_BIT)
548   Вызывает DepthStencilResolveSubpassDesc.SetReference(&DepthStencilResolveAttachmentReference)
552 Объявляет — uint32 NumColorAttachments = RTLayout.GetNumColorAttachments();
553 Цикл — for (uint32 ColorAttachment = 0; ColorAttachment < NumColorAttachments; ++ColorAttachment)
555   Вызывает ColorAttachmentReferences.Add(TAttachmentReferenceClass(RTLayout.GetColorAttachmentReferences()[ColorAttachment], 0))
556   Если (RTLayout.GetResolveAttachmentReferences() != nullptr)
558     Вызывает ResolveAttachmentReferences.Add(TAttachmentReferenceClass(RTLayout.GetResolveAttachmentReferences()[ColorAttachment], 0))
563 Если (bCustomResolveSubpass && (NumColorAttachments > 1))
565   Операция — NumColorAttachments--
568 Объявляет — uint32_t DepthInputAttachment = VK_ATTACHMENT_UNUSED;
569 Объявляет — VkImageLayout DepthInputAttachmentLayout = VK_IMAGE_LAYOUT_UNDEFINED;
570 Объявляет — VkImageAspectFlags DepthInputAspectMask = 0;
571 Если (bHasDepthStencilAttachmentReference)
573   Вызывает DepthStencilAttachmentReference.SetDepthStencilAttachment(*RTLayout.GetDepthAttachmentReference(), RTLayout.GetStencilAttachmentReference(), 0, Device.SupportsParallelRendering())
575   Если (bDepthReadSubpass || bDeferredShadingSubpass)
577     Записывает в DepthStencilAttachment.attachment значение RTLayout.GetDepthAttachmentReference()->attachment
578     Вызывает DepthStencilAttachment.SetAspect(VK_IMAGE_ASPECT_DEPTH_BIT)
582     Если (false && RTLayout.GetDepthAttachmentReference()->layout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL)
585       Записывает в DepthStencilAttachment.layout значение VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
587     Иначе
590       Записывает в DepthStencilAttachment.layout значение VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL
591       Записывает в DepthInputAttachment значение DepthStencilAttachment.attachment
592       Записывает в DepthInputAttachmentLayout значение DepthStencilAttachment.layout
593       Записывает в DepthInputAspectMask значение VK_IMAGE_ASPECT_DEPTH_BIT
600 Объявляет — TSubpassDescriptionClass& SubpassDesc = SubpassDescriptions[NumSubpasses++];
602 Вызывает SubpassDesc.SetColorAttachments(ColorAttachmentReferences, NumColorAttachments)
604 Если (bHasDepthStencilAttachmentReference)
606   Вызывает SubpassDesc.SetDepthStencilAttachment(&DepthStencilAttachmentReference)
609 Если (!bDepthReadSubpass && bResolveDepth)
611   Вызывает SubpassDesc.SetDepthStencilResolveAttachment(&DepthStencilResolveSubpassDesc)
614 Если (bApplyFragmentShadingRate)
616   Вызывает SubpassDesc.SetShadingRateAttachment(&FragmentShadingRateAttachmentInfo)
618 Вызывает SubpassDesc.SetMultiViewMask(MultiviewMask)
622 Если (bDepthReadSubpass)
624   Объявляет — TSubpassDescriptionClass& SubpassDesc = SubpassDescriptions[NumSubpasses++];
626   Вызывает SubpassDesc.SetColorAttachments(ColorAttachmentReferences, 1)
628   Вызывает check(RTLayout.GetDepthAttachmentReference())
631   Записывает в InputAttachments1[0].attachment значение DepthInputAttachment
632   Записывает в InputAttachments1[0].layout значение DepthInputAttachmentLayout
633   Вызывает InputAttachments1[0].SetAspect(DepthInputAspectMask)
634   Вызывает SubpassDesc.SetInputAttachments(InputAttachments1, InputAttachment1Count)
636   Вызывает SubpassDesc.SetDepthStencilAttachment(&DepthStencilAttachment)
638   Если (bResolveDepth && !bCustomResolveSubpass)
640     Вызывает SubpassDesc.SetDepthStencilResolveAttachment(&DepthStencilResolveSubpassDesc)
643   Если (bApplyFragmentShadingRate)
645     Вызывает SubpassDesc.SetShadingRateAttachment(&FragmentShadingRateAttachmentInfo)
647   Вызывает SubpassDesc.SetMultiViewMask(MultiviewMask)
649   Объявляет — TSubpassDependencyClass& SubpassDep = SubpassDependencies[NumDependencies++];
650   Записывает в SubpassDep.srcSubpass значение 0
651   Записывает в SubpassDep.dstSubpass значение 1
652   Записывает в SubpassDep.srcStageMask значение VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
653   Записывает в SubpassDep.dstStageMask значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
654   Записывает в SubpassDep.srcAccessMask значение VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
655   Записывает в SubpassDep.dstAccessMask значение VK_ACCESS_INPUT_ATTACHMENT_READ_BIT
656   Записывает в SubpassDep.dependencyFlags значение VK_DEPENDENCY_BY_REGION_BIT
660 Если (bDeferredShadingSubpass)
668   Объявляет — TSubpassDescriptionClass& SubpassDesc = SubpassDescriptions[NumSubpasses++];
669   Вызывает SubpassDesc.SetColorAttachments(ColorAttachmentReferences)
670   Вызывает SubpassDesc.SetDepthStencilAttachment(&DepthStencilAttachment)
671   Записывает в InputAttachments1[0].attachment значение DepthInputAttachment
672   Записывает в InputAttachments1[0].layout значение DepthInputAttachmentLayout
673   Вызывает InputAttachments1[0].SetAspect(DepthInputAspectMask)
674   Вызывает SubpassDesc.SetInputAttachments(InputAttachments1, InputAttachment1Count)
676   Если (bApplyFragmentShadingRate)
678     Вызывает SubpassDesc.SetShadingRateAttachment(&FragmentShadingRateAttachmentInfo)
680   Вызывает SubpassDesc.SetMultiViewMask(MultiviewMask)
683   Объявляет — TSubpassDependencyClass& SubpassDep = SubpassDependencies[NumDependencies++];
684   Записывает в SubpassDep.srcSubpass значение 0
685   Записывает в SubpassDep.dstSubpass значение 1
686   Записывает в SubpassDep.srcStageMask значение VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
687   Записывает в SubpassDep.dstStageMask значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
688   Записывает в SubpassDep.srcAccessMask значение VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
689   Записывает в SubpassDep.dstAccessMask значение VK_ACCESS_INPUT_ATTACHMENT_READ_BIT
690   Записывает в SubpassDep.dependencyFlags значение VK_DEPENDENCY_BY_REGION_BIT
695   Объявляет — TSubpassDescriptionClass& SubpassDesc = SubpassDescriptions[NumSubpasses++];
696   Вызывает SubpassDesc.SetColorAttachments(ColorAttachmentReferences, 1)
697   Вызывает SubpassDesc.SetDepthStencilAttachment(&DepthStencilAttachment)
700   Записывает в InputAttachments2[0].attachment значение DepthInputAttachment
701   Записывает в InputAttachments2[0].layout значение DepthInputAttachmentLayout
702   Вызывает InputAttachments2[0].SetAspect(DepthInputAspectMask)
705   Записывает в InputAttachments2[1].attachment значение VK_ATTACHMENT_UNUSED
706   Записывает в InputAttachments2[1].layout значение VK_IMAGE_LAYOUT_UNDEFINED
707   Вызывает InputAttachments2[1].SetAspect(0)
710   Объявляет — int32 NumColorInputs = ColorAttachmentReferences.Num() - 1;
711   Цикл — for (int32 i = 2; i < (NumColorInputs + 2); ++i)
713     Записывает в InputAttachments2[i].attachment значение ColorAttachmentReferences[i - 1].attachment
714     Записывает в InputAttachments2[i].layout значение VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
715     Вызывает InputAttachments2[i].SetAspect(VK_IMAGE_ASPECT_COLOR_BIT)
718   Вызывает SubpassDesc.SetInputAttachments(InputAttachments2, NumColorInputs + 2)
719   Если (bApplyFragmentShadingRate)
721     Вызывает SubpassDesc.SetShadingRateAttachment(&FragmentShadingRateAttachmentInfo)
723   Вызывает SubpassDesc.SetMultiViewMask(MultiviewMask)
725   Объявляет — TSubpassDependencyClass& SubpassDep = SubpassDependencies[NumDependencies++];
726   Записывает в SubpassDep.srcSubpass значение 1
727   Записывает в SubpassDep.dstSubpass значение 2
728   Записывает в SubpassDep.srcStageMask значение VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
729   Записывает в SubpassDep.dstStageMask значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
730   Записывает в SubpassDep.srcAccessMask значение VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
731   Записывает в SubpassDep.dstAccessMask значение VK_ACCESS_INPUT_ATTACHMENT_READ_BIT
732   Если (GVulkanInputAttachmentShaderRead == 1)
735     Обновляет SubpassDep.dstAccessMask операцией |= с VK_ACCESS_SHADER_READ_BIT
737   Записывает в SubpassDep.dependencyFlags значение VK_DEPENDENCY_BY_REGION_BIT
742 Если (bCustomResolveSubpass)
744   Объявляет — TSubpassDescriptionClass& SubpassDesc = SubpassDescriptions[NumSubpasses++];
745   Записывает в ColorAttachments3[0].attachment значение ColorAttachmentReferences[1].attachment
746   Записывает в ColorAttachments3[0].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
747   Вызывает ColorAttachments3[0].SetAspect(VK_IMAGE_ASPECT_COLOR_BIT)
749   Записывает в InputAttachments3[0].attachment значение VK_ATTACHMENT_UNUSED
750   Записывает в InputAttachments3[0].layout значение VK_IMAGE_LAYOUT_UNDEFINED
751   Вызывает InputAttachments3[0].SetAspect(0)
753   Записывает в InputAttachments3[1].attachment значение ColorAttachmentReferences[0].attachment
754   Записывает в InputAttachments3[1].layout значение VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
755   Вызывает InputAttachments3[1].SetAspect(VK_IMAGE_ASPECT_COLOR_BIT)
757   Вызывает SubpassDesc.SetDepthStencilAttachment(&DepthStencilAttachment)
759   Если (bResolveDepth)
761     Вызывает SubpassDesc.SetDepthStencilResolveAttachment(&DepthStencilResolveSubpassDesc)
764   Вызывает SubpassDesc.SetInputAttachments(InputAttachments3, 2)
765   Записывает в SubpassDesc.colorAttachmentCount значение 1
766   Записывает в SubpassDesc.pColorAttachments значение ColorAttachments3
768   Вызывает SubpassDesc.SetMultiViewMask(MultiviewMask)
770   Объявляет — TSubpassDependencyClass& SubpassDep = SubpassDependencies[NumDependencies++];
771   Записывает в SubpassDep.srcSubpass значение 1
772   Записывает в SubpassDep.dstSubpass значение 2
773   Записывает в SubpassDep.srcStageMask значение VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
774   Записывает в SubpassDep.dstStageMask значение VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
775   Записывает в SubpassDep.srcAccessMask значение VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
776   Записывает в SubpassDep.dstAccessMask значение VK_ACCESS_INPUT_ATTACHMENT_READ_BIT
777   Записывает в SubpassDep.dependencyFlags значение VK_DEPENDENCY_BY_REGION_BIT
781 Если (!bCustomResolveSubpass)
783   Если (bDepthReadSubpass && ResolveAttachmentReferences.Num() > 1)
787     Вызывает ResolveAttachmentReferences.Add(TAttachmentReferenceClass{})
788     Записывает в ResolveAttachmentReferences.Last().attachment значение VK_ATTACHMENT_UNUSED
789     Вызывает Swap(ResolveAttachmentReferences.Last(), ResolveAttachmentReferences[0])
791     Вызывает SubpassDescriptions[0].SetResolveAttachments(TArrayView<TAttachmentReferenceClass>(ResolveAttachmentReferences.GetData(), ResolveAttachmentReferences.Num() - 1))
792     Вызывает SubpassDescriptions[NumSubpasses - 1].SetResolveAttachments(TArrayView<TAttachmentReferenceClass>(&ResolveAttachmentReferences.Last(), 1))
794   Иначе
797     Вызывает SubpassDescriptions[NumSubpasses - 1].SetResolveAttachments(ResolveAttachmentReferences)
801 Цикл — for (uint32 Attachment = 0; Attachment < RTLayout.GetNumAttachmentDescriptions(); ++Attachment)
803   Если (bHasDepthStencilAttachmentReference && (Attachment == DepthStencilAttachmentReference.attachment))
805     Вызывает AttachmentDescriptions.Add(TAttachmentDescriptionClass(RTLayout.GetAttachmentDescriptions()[Attachment], RTLayout.GetStencilDesc(), Device.SupportsParallelRendering()))
807   Иначе
809     Вызывает AttachmentDescriptions.Add(TAttachmentDescriptionClass(RTLayout.GetAttachmentDescriptions()[Attachment]))
813 Записывает в CreateInfo.attachmentCount значение AttachmentDescriptions.Num()
814 Записывает в CreateInfo.pAttachments значение AttachmentDescriptions.GetData()
815 Записывает в CreateInfo.subpassCount значение NumSubpasses
816 Записывает в CreateInfo.pSubpasses значение SubpassDescriptions
817 Записывает в CreateInfo.dependencyCount значение NumDependencies
818 Записывает в CreateInfo.pDependencies значение SubpassDependencies
824 Записывает в ViewMask[0] значение MultiviewMask
825 Записывает в ViewMask[1] значение MultiviewMask
831 Записывает в CorrelationMask значение MultiviewMask
833 Если (RTLayout.GetIsMultiView())
835   Если (Device.GetOptionalExtensions().HasKHRRenderPass2)
837     Вызывает CreateInfo.SetCorrelationMask(&CorrelationMask)
839   Иначе
841     Вызывает checkf(Device.GetOptionalExtensions().HasKHRMultiview, TEXT("Layout is multiview but extension is not supported!"))
842     Записывает в MultiviewInfo.subpassCount значение NumSubpasses
843     Записывает в MultiviewInfo.pViewMasks значение ViewMask
844     Записывает в MultiviewInfo.dependencyCount значение 0
845     Записывает в MultiviewInfo.pViewOffsets значение nullptr
846     Записывает в MultiviewInfo.correlationMaskCount значение 1
847     Записывает в MultiviewInfo.pCorrelationMasks значение &CorrelationMask
849     Записывает в MultiviewInfo.pNext значение CreateInfo.pNext
850     Записывает в CreateInfo.pNext значение &MultiviewInfo
854 Если (Device.GetOptionalExtensions().HasEXTFragmentDensityMap && RTLayout.GetHasFragmentDensityAttachment())
856   Записывает в FragDensityCreateInfo.fragmentDensityMapAttachment значение *RTLayout.GetFragmentDensityAttachmentReference()
860   Записывает в FragDensityCreateInfo.pNext значение CreateInfo.pNext
861   Записывает в CreateInfo.pNext значение &FragDensityCreateInfo
```

<a id="sym-1600032"></a>

## FVulkanRenderPassBuilder::Create

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 865 · function

```
VkRenderPass FVulkanRenderPassBuilder::Create(const FVulkanRenderTargetLayout & RTLayout)
```

AST · строки 865–870

```
867 Вызывает BuildCreateInfo(RTLayout)
869 Возвращает CreateInfo.Create(Device)
```

<a id="sym-1600033"></a>

## FVulkanRenderPassBuilder::GetCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 872 · function

```
TRenderPassCreateInfoClass & FVulkanRenderPassBuilder::GetCreateInfo()
```

Границы Ctags · строки 872–875

```
874 Возвращает CreateInfo
```

<a id="sym-1600034"></a>

## CreateVulkanRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 916 · prototype

```
VkRenderPass CreateVulkanRenderPass(FVulkanDevice & Device,const FVulkanRenderTargetLayout & RTLayout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599966)

<a id="sym-1600035"></a>

## FVulkanRenderPassManager::FVulkanRenderPassManager

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 928 · function

```
FVulkanRenderPassManager::FVulkanRenderPassManager(FVulkanDevice & InDevice)
```

AST · строки 928–928

```
928 Инициализирует — : Device(InDevice)
928 Пустое тело функции.
```

<a id="sym-1600036"></a>

## FVulkanRenderPassManager::~FVulkanRenderPassManager

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 929 · prototype

```
FVulkanRenderPassManager::~FVulkanRenderPassManager()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599967)

<a id="sym-1600037"></a>

## FVulkanRenderPassManager::GetOrCreateFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 931 · prototype

```
FVulkanFramebuffer * FVulkanRenderPassManager::GetOrCreateFramebuffer(const FRHISetRenderTargetsInfo & RenderTargetsInfo,const FVulkanRenderTargetLayout & RTLayout,FVulkanRenderPass & RenderPass)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599968)

<a id="sym-1600038"></a>

## FVulkanRenderPassManager::GetOrCreateRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 932 · function

```
FVulkanRenderPass * FVulkanRenderPassManager::GetOrCreateRenderPass(const FVulkanRenderTargetLayout & RTLayout)
```

AST · строки 932–957

```
934 Объявляет — const uint32 RenderPassHash = RTLayout.GetRenderPassFullHash();
937 Объявляет — FRWScopeLock ScopedReadLock(RenderPassesLock, SLT_ReadOnly);
938 Объявляет — FVulkanRenderPass** FoundRenderPass = RenderPasses.Find(RenderPassHash);
939 Если (FoundRenderPass)
941   Возвращает *FoundRenderPass
945 Объявляет — FVulkanRenderPass* RenderPass = new FVulkanRenderPass(Device, RTLayout);
947 Объявляет — FRWScopeLock ScopedWriteLock(RenderPassesLock, SLT_Write);
948 Объявляет — FVulkanRenderPass** FoundRenderPass = RenderPasses.Find(RenderPassHash);
949 Если (FoundRenderPass)
951   Операция — delete RenderPass
952   Возвращает *FoundRenderPass
954 Вызывает RenderPasses.Add(RenderPassHash, RenderPass)
956 Возвращает RenderPass
```

<a id="sym-1600039"></a>

## FVulkanRenderPassManager::BeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 959 · prototype

```
void FVulkanRenderPassManager::BeginRenderPass(FVulkanCommandListContext & Context,const FRHIRenderPassInfo & RPInfo,const FVulkanRenderTargetLayout & RTLayout,const FVulkanBeginRenderPassInfo & BeginRenderPassInfo)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599970)

<a id="sym-1600040"></a>

## FVulkanRenderPassManager::EndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 960 · prototype

```
void FVulkanRenderPassManager::EndRenderPass(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599971)

<a id="sym-1600041"></a>

## FVulkanRenderPassManager::NotifyDeletedRenderTarget

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 965 · prototype

```
void FVulkanRenderPassManager::NotifyDeletedRenderTarget(VkImage Image)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599972)

<a id="sym-1600042"></a>

## UETextureDimensionToVkImageViewType

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 58 · function

```
VkImageViewType UETextureDimensionToVkImageViewType(ETextureDimension Dimension)
```

AST · строки 58–69

```
60 Выбор ветви — switch (Dimension)
62   Ветка ETextureDimension::Texture2D
62     Возвращает VK_IMAGE_VIEW_TYPE_2D
63   Ветка ETextureDimension::Texture2DArray
63     Возвращает VK_IMAGE_VIEW_TYPE_2D_ARRAY
64   Ветка ETextureDimension::Texture3D
64     Возвращает VK_IMAGE_VIEW_TYPE_3D
65   Ветка ETextureDimension::TextureCube
65     Возвращает VK_IMAGE_VIEW_TYPE_CUBE
66   Ветка ETextureDimension::TextureCubeArray
66     Возвращает VK_IMAGE_VIEW_TYPE_CUBE_ARRAY
67   Ветка default
67     Вызывает checkNoEntry()
67     Возвращает VK_IMAGE_VIEW_TYPE_MAX_ENUM
```

<a id="sym-1600043"></a>

## FVulkanVertexDeclaration::FVulkanVertexDeclaration

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 79 · prototype

```
FVulkanVertexDeclaration::FVulkanVertexDeclaration(const FVertexDeclarationElementList & InElements,uint32 InHash,uint32 InHashNoStrides)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600651)

<a id="sym-1600044"></a>

## FVulkanVertexDeclaration::GetInitializer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 81 · function

```
bool FVulkanVertexDeclaration::GetInitializer(FVertexDeclarationElementList & Out)
```

AST · строки 81–85

```
83 Записывает в Out значение Elements
84 Возвращает true
```

<a id="sym-1600045"></a>

## FVulkanVertexDeclaration::EmptyCache

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 87 · prototype

```
void FVulkanVertexDeclaration::EmptyCache()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600652)

<a id="sym-1600046"></a>

## FVulkanVertexDeclaration::GetPrecachePSOHash

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 89 · function

```
uint32 FVulkanVertexDeclaration::GetPrecachePSOHash() const
```

AST · строки 89–89

```
89 Возвращает HashNoStrides
```

<a id="sym-1600047"></a>

## FVulkanShaderModule::FVulkanShaderModule

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 99 · function

```
FVulkanShaderModule::FVulkanShaderModule(FVulkanDevice * DeviceIn,VkShaderModule ShaderModuleIn)
```

AST · строки 99–103

```
99 Инициализирует — : ActualShaderModule(ShaderModuleIn)
101 Вызывает check(DeviceIn && (Device == DeviceIn || !Device))
102 Записывает в Device значение DeviceIn
```

<a id="sym-1600048"></a>

## FVulkanShaderModule::~FVulkanShaderModule

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 104 · prototype

```
FVulkanShaderModule::~FVulkanShaderModule()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600269)

<a id="sym-1600049"></a>

## FVulkanShaderModule::GetVkShaderModule

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 105 · function

```
VkShaderModule & FVulkanShaderModule::GetVkShaderModule()
```

Границы Ctags · строки 105–105

```
105 Возвращает ActualShaderModule
```

<a id="sym-1600050"></a>

## FVulkanShader::~FVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 115 · prototype

```
FVulkanShader::~FVulkanShader()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600281)

<a id="sym-1600051"></a>

## FVulkanShader::PurgeShaderModules

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 117 · prototype

```
void FVulkanShader::PurgeShaderModules()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600283)

<a id="sym-1600052"></a>

## FVulkanShader::GetOrCreateHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 119 · prototype

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::GetOrCreateHandle()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600277)

<a id="sym-1600053"></a>

## FVulkanShader::GetOrCreateHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 121 · function

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::GetOrCreateHandle(const FVulkanLayout * Layout,uint32 LayoutHash)
```

AST · строки 121–131

```
123 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
124 Объявляет — TRefCountPtr<FVulkanShaderModule>* Found = ShaderModules.Find(LayoutHash);
125 Если (Found)
127   Возвращает *Found
130 Возвращает CreateHandle(Layout, LayoutHash)
```

<a id="sym-1600054"></a>

## FVulkanShader::GetOrCreateHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 133 · function

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::GetOrCreateHandle(const FGfxPipelineDesc & Desc,const FVulkanLayout * Layout,uint32 LayoutHash)
```

AST · строки 133–148

```
135 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
136 Если (NeedsSpirvInputAttachmentPatching(Desc))
138   Записывает в LayoutHash значение HashCombine(LayoutHash, 1)
141 Объявляет — TRefCountPtr<FVulkanShaderModule>* Found = ShaderModules.Find(LayoutHash);
142 Если (Found)
144   Возвращает *Found
147 Возвращает CreateHandle(Desc, Layout, LayoutHash)
```

<a id="sym-1600055"></a>

## FVulkanShader::GetDebugName

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 150 · function

```
const FString & FVulkanShader::GetDebugName() const
```

Границы Ctags · строки 150–153

```
152 Возвращает CodeHeader.DebugName
```

<a id="sym-1600056"></a>

## FVulkanShader::GetEntryPoint

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 156 · function

```
void FVulkanShader::GetEntryPoint(ANSICHAR * Name,int32 NameLength) const
```

AST · строки 156–159

```
158 Вызывает FCStringAnsi::Snprintf(Name, NameLength, "main_%0.8x_%0.8x", SpirvContainer.GetSizeBytes(), CodeHeader.SpirvCRC)
```

<a id="sym-1600057"></a>

## FVulkanShader::GetCodeHeader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 161 · function

```
const FVulkanShaderHeader & FVulkanShader::GetCodeHeader() const
```

Границы Ctags · строки 161–164

```
163 Возвращает CodeHeader
```

<a id="sym-1600058"></a>

## FVulkanShader::GetShaderKey

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 166 · function

```
uint64 FVulkanShader::GetShaderKey() const
```

AST · строки 166–169

```
168 Возвращает ShaderKey
```

<a id="sym-1600059"></a>

## FVulkanShader::FSpirvCode::FSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 176 · function

```
FVulkanShader::FSpirvCode::FSpirvCode(TArray<uint32> && UncompressedCodeIn)
```

AST · строки 176–179

```
176 Инициализирует — : UncompressedCode(MoveTemp(UncompressedCodeIn))
178 Записывает в CodeView значение UncompressedCode
```

<a id="sym-1600060"></a>

## FVulkanShader::FSpirvCode::FSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 180 · function

```
FVulkanShader::FSpirvCode::FSpirvCode(TArrayView<uint32> UncompressedCodeView)
```

AST · строки 180–180

```
180 Инициализирует — : CodeView(UncompressedCodeView)
180 Пустое тело функции.
```

<a id="sym-1600061"></a>

## FVulkanShader::FSpirvCode::GetCodeView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 184 · function

```
TArrayView<uint32> FVulkanShader::FSpirvCode::GetCodeView()
```

AST · строки 184–184

```
184 Возвращает CodeView
```

<a id="sym-1600062"></a>

## FVulkanShader::FSpirvCode::GetCodeSizeInBytes

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 185 · function

```
int32 FVulkanShader::FSpirvCode::GetCodeSizeInBytes()
```

AST · строки 185–185

```
185 Возвращает CodeView.Num() * sizeof(uint32)
```

<a id="sym-1600063"></a>

## FVulkanShader::GetSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 188 · function

```
FSpirvCode FVulkanShader::GetSpirvCode() const
```

Возвращает результат GetSpirvCode с аргументами SpirvContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает GetSpirvCode(SpirvContainer)
```

<a id="sym-1600064"></a>

## FVulkanShader::GetPatchedSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 193 · prototype

```
FSpirvCode FVulkanShader::GetPatchedSpirvCode(const FGfxPipelineDesc & Desc,const FVulkanLayout * Layout)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600276)

<a id="sym-1600065"></a>

## FVulkanShader::SetUsesBindless

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 197 · function

```
void FVulkanShader::SetUsesBindless(bool bValue)
```

Выполняет присваивание bUsesBindless из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в bUsesBindless значение bValue
```

<a id="sym-1600066"></a>

## FVulkanShader::UsesBindless

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 202 · function

```
bool FVulkanShader::UsesBindless() const
```

AST · строки 202–205

```
204 Возвращает bUsesBindless
```

<a id="sym-1600067"></a>

## FVulkanShader::WaitForAsyncCompile

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 207 · function

```
void FVulkanShader::WaitForAsyncCompile()
```

AST · строки 207–213

```
209 Если (AsyncCompileTask.IsValid() && !AsyncCompileTask->IsComplete())
211   Вызывает AsyncCompileTask->Wait()
```

<a id="sym-1600068"></a>

## FVulkanShader::GetShaderObject

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 215 · function

```
VkShaderEXT FVulkanShader::GetShaderObject() const
```

AST · строки 215–218

```
217 Возвращает ShaderObject
```

<a id="sym-1600069"></a>

## FVulkanShader::FSpirvContainer::IsCompressed

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 244 · function

```
bool FVulkanShader::FSpirvContainer::IsCompressed() const
```

Результат определяет оператор != для левого операнда UncompressedSizeBytes и правого операнда -1.

AST · строки 244–244

```
244 Возвращает UncompressedSizeBytes != -1
```

<a id="sym-1600070"></a>

## FVulkanShader::FSpirvContainer::GetSizeBytes

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 245 · function

```
int32 FVulkanShader::FSpirvContainer::GetSizeBytes() const
```

AST · строки 245–245

```
245 Возвращает UncompressedSizeBytes >= 0 ? UncompressedSizeBytes : SpirvCode.Num()
```

<a id="sym-1600071"></a>

## FVulkanShader::PatchSpirvInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 250 · prototype

```
FSpirvCode FVulkanShader::PatchSpirvInputAttachments(FSpirvCode & SpirvCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1600072"></a>

## FVulkanShader::GetSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 252 · prototype

```
FSpirvCode FVulkanShader::GetSpirvCode(const FSpirvContainer & Container)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600270)

<a id="sym-1600073"></a>

## FVulkanShader::CreateHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 257 · prototype

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::CreateHandle(const FVulkanLayout * Layout,uint32 LayoutHash)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600280)

<a id="sym-1600074"></a>

## FVulkanShader::CreateHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 258 · prototype

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::CreateHandle(const FGfxPipelineDesc & Desc,const FVulkanLayout * Layout,uint32 LayoutHash)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600275)

<a id="sym-1600075"></a>

## FVulkanShader::NeedsSpirvInputAttachmentPatching

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 260 · prototype

```
bool FVulkanShader::NeedsSpirvInputAttachmentPatching(const FGfxPipelineDesc & Desc) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600274)

<a id="sym-1600076"></a>

## FVulkanShader::FVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 262 · prototype

```
FVulkanShader::FVulkanShader(FVulkanDevice * InDevice,EShaderFrequency InFrequency,FVulkanShaderHeader && InCodeHeader,FSpirvContainer && InSpirvContainer,uint64 InShaderKey,TArray<FUniformBufferStaticSlot> & InStaticSlots)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600271)

<a id="sym-1600077"></a>

## TVulkanBaseShader::TVulkanBaseShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 278 · function

```
TVulkanBaseShader::TVulkanBaseShader(FVulkanDevice * InDevice,FShaderResourceTable && InSRT,FVulkanShaderHeader && InCodeHeader,FSpirvContainer && InSpirvContainer,uint64 InShaderKey)
```

AST · строки 278–283

```
279 Инициализирует — : BaseResourceType() , FVulkanShader(InDevice, ShaderType, MoveTemp(InCodeHeader), MoveTemp(InSpirvContainer), InShaderKey, BaseResourceType::StaticSlots)
282 Записывает в BaseResourceType::ShaderResourceTable значение MoveTemp(InSRT)
```

<a id="sym-1600078"></a>

## TVulkanBaseShader::AddRef

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 289 · function

```
void TVulkanBaseShader::AddRef() const
```

Передаёт управление FRHIResource::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает FRHIResource::AddRef()
```

<a id="sym-1600079"></a>

## TVulkanBaseShader::Release

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 293 · function

```
FReturnedRefCountValue TVulkanBaseShader::Release() const
```

AST · строки 293–296

```
295 Возвращает FReturnedRefCountValue{ FRHIResource::Release() }
```

<a id="sym-1600080"></a>

## TVulkanBaseShader::GetRefCount

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 297 · function

```
FReturnedRefCountValue TVulkanBaseShader::GetRefCount() const
```

AST · строки 297–300

```
299 Возвращает FReturnedRefCountValue{ FRHIResource::GetRefCount() }
```

<a id="sym-1600081"></a>

## FVulkanRayTracingShader::FVulkanRayTracingShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 313 · function

```
FVulkanRayTracingShader::FVulkanRayTracingShader(FVulkanDevice * InDevice,EShaderFrequency InFrequency,FShaderResourceTable && InSRT,FVulkanShaderHeader && InCodeHeader,FSpirvContainer && InSpirvContainer,uint64 InShaderKey)
```

AST · строки 313–318

```
314 Инициализирует — : FRHIRayTracingShader(InFrequency) , FVulkanShader(InDevice, InFrequency, MoveTemp(InCodeHeader), MoveTemp(InSpirvContainer), InShaderKey, FRHIRayTracingShader::StaticSlots)
317 Записывает в ShaderResourceTable значение MoveTemp(InSRT)
```

<a id="sym-1600082"></a>

## FVulkanRayTracingShader::GetOrCreateHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 331 · prototype

```
TRefCountPtr<FVulkanShaderModule> FVulkanRayTracingShader::GetOrCreateHandle(uint32 ModuleIdentifier)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600278)

<a id="sym-1600083"></a>

## FVulkanRayTracingShader::AddRef

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 334 · function

```
void FVulkanRayTracingShader::AddRef() const
```

Передаёт управление FRHIResource::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает FRHIResource::AddRef()
```

<a id="sym-1600084"></a>

## FVulkanRayTracingShader::Release

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 338 · function

```
FReturnedRefCountValue FVulkanRayTracingShader::Release() const
```

AST · строки 338–341

```
340 Возвращает FReturnedRefCountValue{ FRHIResource::Release() }
```

<a id="sym-1600085"></a>

## FVulkanRayTracingShader::GetRefCount

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 342 · function

```
FReturnedRefCountValue FVulkanRayTracingShader::GetRefCount() const
```

AST · строки 342–345

```
344 Возвращает FReturnedRefCountValue{ FRHIResource::GetRefCount() }
```

<a id="sym-1600086"></a>

## FVulkanShaderFactory::~FVulkanShaderFactory

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 351 · prototype

```
FVulkanShaderFactory::~FVulkanShaderFactory()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600259)

<a id="sym-1600087"></a>

## FVulkanShaderFactory::CreateShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 354 · prototype

```
ShaderType * FVulkanShaderFactory::CreateShader(TArrayView<const uint8> Code,FVulkanDevice * Device)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600263)

<a id="sym-1600088"></a>

## FVulkanShaderFactory::LookupShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 357 · function

```
ShaderType * FVulkanShaderFactory::LookupShader(uint64 ShaderKey) const
```

AST · строки 357–369

```
359 Если (ShaderKey)
361   Объявляет — FRWScopeLock ScopedLock(RWLock[ShaderType::StaticFrequency], SLT_ReadOnly);
362   Объявляет — FVulkanShader* const * FoundShaderPtr = ShaderMap[ShaderType::StaticFrequency].Find(ShaderKey);
363   Если (FoundShaderPtr)
365     Возвращает static_cast<ShaderType*>(*FoundShaderPtr)
368 Возвращает nullptr
```

<a id="sym-1600089"></a>

## FVulkanShaderFactory::CreateRayTracingShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 372 · prototype

```
FVulkanRayTracingShader * FVulkanShaderFactory::CreateRayTracingShader(TArrayView<const uint8> Code,FVulkanDevice * Device)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600264)

<a id="sym-1600090"></a>

## FVulkanShaderFactory::LookupGfxShaders

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 374 · prototype

```
void FVulkanShaderFactory::LookupGfxShaders(const uint64 InShaderKeys[ShaderStage::NumGraphicsStages],FVulkanShader * OutShaders[ShaderStage::NumGraphicsStages]) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600266)

<a id="sym-1600091"></a>

## FVulkanShaderFactory::OnDeleteShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 376 · prototype

```
void FVulkanShaderFactory::OnDeleteShader(const FVulkanShader & Shader)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600267)

<a id="sym-1600092"></a>

## FVulkanBoundShaderState::FVulkanBoundShaderState

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 386 · prototype

```
FVulkanBoundShaderState::FVulkanBoundShaderState(FRHIVertexDeclaration * InVertexDeclarationRHI,FRHIVertexShader * InVertexShaderRHI,FRHIPixelShader * InPixelShaderRHI,FRHIGeometryShader * InGeometryShaderRHI)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600291)

<a id="sym-1600093"></a>

## FVulkanBoundShaderState::~FVulkanBoundShaderState

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 393 · prototype

```
FVulkanBoundShaderState::~FVulkanBoundShaderState()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600292)

<a id="sym-1600094"></a>

## FVulkanBoundShaderState::GetVertexShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 395 · function

```
FVulkanVertexShader * FVulkanBoundShaderState::GetVertexShader() const
```

AST · строки 395–395

```
395 Возвращает (FVulkanVertexShader*)CacheLink.GetVertexShader()
```

<a id="sym-1600095"></a>

## FVulkanBoundShaderState::GetPixelShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 396 · function

```
FVulkanPixelShader * FVulkanBoundShaderState::GetPixelShader() const
```

AST · строки 396–396

```
396 Возвращает (FVulkanPixelShader*)CacheLink.GetPixelShader()
```

<a id="sym-1600096"></a>

## FVulkanBoundShaderState::GetMeshShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 397 · function

```
FVulkanMeshShader * FVulkanBoundShaderState::GetMeshShader() const
```

AST · строки 397–397

```
397 Возвращает (FVulkanMeshShader*)CacheLink.GetMeshShader()
```

<a id="sym-1600097"></a>

## FVulkanBoundShaderState::GetTaskShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 398 · function

```
FVulkanTaskShader * FVulkanBoundShaderState::GetTaskShader() const
```

AST · строки 398–398

```
398 Возвращает (FVulkanTaskShader*)CacheLink.GetAmplificationShader()
```

<a id="sym-1600098"></a>

## FVulkanBoundShaderState::GetGeometryShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 399 · function

```
FVulkanGeometryShader * FVulkanBoundShaderState::GetGeometryShader() const
```

AST · строки 399–399

```
399 Возвращает (FVulkanGeometryShader*)CacheLink.GetGeometryShader()
```

<a id="sym-1600099"></a>

## FVulkanBoundShaderState::GetShader

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 401 · function

```
const FVulkanShader * FVulkanBoundShaderState::GetShader(ShaderStage::EStage Stage) const
```

AST · строки 401–418

```
403 Выбор ветви — switch (Stage)
405   Ветка ShaderStage::Vertex
405     Возвращает GetVertexShader()
406   Ветка ShaderStage::Pixel
406     Возвращает GetPixelShader()
407   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
408     Ветка ShaderStage::Mesh
408       Возвращает GetMeshShader()
409     Ветка ShaderStage::Task
409       Возвращает GetTaskShader()
411   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
412     Ветка ShaderStage::Geometry
412       Возвращает GetGeometryShader()
414   Ветка default
414     Выходит из ближайшего цикла или switch — break;
416 Вызывает checkf(0, TEXT("Invalid Shader Frequency %d"), (int32)Stage)
417 Возвращает nullptr
```

<a id="sym-1600100"></a>

## FVulkanTextureViewDesc::GetHash

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 445 · prototype

```
uint32 FVulkanTextureViewDesc::GetHash() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600658)

<a id="sym-1600101"></a>

## FVulkanView::FVulkanView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 501 · prototype

```
FVulkanView::FVulkanView(FVulkanDevice & InDevice,ERHIDescriptorType InDescriptorType)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600659)

<a id="sym-1600102"></a>

## FVulkanView::~FVulkanView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 503 · prototype

```
FVulkanView::~FVulkanView()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600660)

<a id="sym-1600103"></a>

## FVulkanView::Invalidate

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 505 · prototype

```
void FVulkanView::Invalidate()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600661)

<a id="sym-1600104"></a>

## FVulkanView::GetViewType

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 507 · function

```
EType FVulkanView::GetViewType() const
```

AST · строки 507–510

```
509 Возвращает EType(Storage.GetIndex())
```

<a id="sym-1600105"></a>

## FVulkanView::IsInitialized

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 512 · function

```
bool FVulkanView::IsInitialized() const
```

AST · строки 512–515

```
514 Возвращает (GetViewType() != Null) || Storage.Get<FInvalidatedState>().bInitialized
```

<a id="sym-1600106"></a>

## FVulkanView::GetTypedBufferView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 517 · function

```
FTypedBufferView const & FVulkanView::GetTypedBufferView() const
```

Границы Ctags · строки 517–517

```
517 Возвращает Storage.Get<FTypedBufferView >()
```

<a id="sym-1600107"></a>

## FVulkanView::GetTextureView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 518 · function

```
FTextureView const & FVulkanView::GetTextureView() const
```

Границы Ctags · строки 518–518

```
518 Возвращает Storage.Get<FTextureView >()
```

<a id="sym-1600108"></a>

## FVulkanView::GetStructuredBufferView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 519 · function

```
FStructuredBufferView const & FVulkanView::GetStructuredBufferView() const
```

Границы Ctags · строки 519–519

```
519 Возвращает Storage.Get<FStructuredBufferView >()
```

<a id="sym-1600109"></a>

## FVulkanView::GetAccelerationStructureView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 520 · function

```
FAccelerationStructureView const & FVulkanView::GetAccelerationStructureView() const
```

Границы Ctags · строки 520–520

```
520 Возвращает Storage.Get<FAccelerationStructureView>()
```

<a id="sym-1600110"></a>

## FVulkanView::CreateTextureView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 522 · prototype

```
void FVulkanView::CreateTextureView(VkImage InImage,const FVulkanTextureViewDesc & ViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600664)

<a id="sym-1600111"></a>

## FVulkanView::UpdateTextureView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 523 · prototype

```
void FVulkanView::UpdateTextureView(const FVulkanContextArray & Contexts,VkImage InImage,const FVulkanTextureViewDesc & ViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600665)

<a id="sym-1600112"></a>

## FVulkanView::InitAsTypedBufferView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 526 · prototype

```
void FVulkanView::InitAsTypedBufferView(const FVulkanContextArray & Contexts,FVulkanBuffer * Buffer,EPixelFormat Format,uint32 InOffset,uint32 InSize)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600662)

Комментарий исходника

```
NOTE: The InOffset applies to the FVulkanBuffer (it does not include any internal Allocation offsets that may exist)
```

<a id="sym-1600113"></a>

## FVulkanView::InitAsStructuredBufferView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 529 · prototype

```
void FVulkanView::InitAsStructuredBufferView(const FVulkanContextArray & Contexts,FVulkanBuffer * Buffer,uint32 InOffset,uint32 InSize)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600666)

Комментарий исходника

```
NOTE: The InOffset applies to the FVulkanBuffer (it does not include any internal Allocation offsets that may exist)
```

<a id="sym-1600114"></a>

## FVulkanView::InitAsAccelerationStructureView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 530 · prototype

```
void FVulkanView::InitAsAccelerationStructureView(const FVulkanContextArray & Contexts,FVulkanBuffer * Buffer,uint32 Offset,uint32 Size)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600667)

<a id="sym-1600115"></a>

## FVulkanView::FVulkanView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 533 · prototype

```
FVulkanView::FVulkanView(FVulkanView &&)
```

Явное объявление · строки 533–533

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1600116"></a>

## FVulkanView::FVulkanView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 534 · prototype

```
FVulkanView::FVulkanView(FVulkanView const &)
```

Явное объявление · строки 534–534

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1600117"></a>

## FVulkanView::operator =

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 535 · prototype

```
FVulkanView & FVulkanView::operator =(FVulkanView &&)
```

Явное объявление · строки 535–535

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1600118"></a>

## FVulkanView::operator =

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 536 · prototype

```
FVulkanView & FVulkanView::operator =(FVulkanView const &)
```

Явное объявление · строки 536–536

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1600119"></a>

## FVulkanView::GetBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 538 · function

```
FRHIDescriptorHandle FVulkanView::GetBindlessHandle() const
```

AST · строки 538–541

```
540 Возвращает BindlessHandle
```

<a id="sym-1600120"></a>

## FVulkanView::InitAsTextureView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 544 · prototype

```
void FVulkanView::InitAsTextureView(const FVulkanContextArray & Contexts,VkImage InImage,const FVulkanTextureViewDesc & ViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600663)

<a id="sym-1600121"></a>

## FVulkanLinkedView::FVulkanLinkedView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 556 · function

```
FVulkanLinkedView::FVulkanLinkedView(FVulkanDevice & Device,ERHIDescriptorType DescriptorType)
```

AST · строки 556–558

```
557 Инициализирует — : FVulkanView(Device, DescriptorType)
558 Пустое тело функции.
```

<a id="sym-1600122"></a>

## FVulkanLinkedView::~FVulkanLinkedView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 560 · function

```
FVulkanLinkedView::~FVulkanLinkedView()
```

Передаёт управление Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает Unlink()
```

<a id="sym-1600123"></a>

## FVulkanLinkedView::UpdateView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 566 · prototype

```
void FVulkanLinkedView::UpdateView(const FVulkanContextArray & Contexts)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600124"></a>

## FVulkanViewableResource::~FVulkanViewableResource

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 572 · function

```
FVulkanViewableResource::~FVulkanViewableResource()
```

AST · строки 572–575

```
574 Вызывает checkf(!HasLinkedViews(), TEXT("All linked views must have been removed before the underlying resource can be deleted."))
```

<a id="sym-1600125"></a>

## FVulkanViewableResource::HasLinkedViews

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 577 · function

```
bool FVulkanViewableResource::HasLinkedViews() const
```

Результат определяет оператор != для левого операнда LinkedViews и правого операнда nullptr.

AST · строки 577–580

```
579 Возвращает LinkedViews != nullptr
```

<a id="sym-1600126"></a>

## FVulkanViewableResource::UpdateLinkedViews

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 584 · prototype

```
void FVulkanViewableResource::UpdateLinkedViews(const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600668)

Комментарий исходника

```
@todo convert views owned by the texture into proper
FVulkanView instances, then remove 'virtual' from this class
```

<a id="sym-1600127"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 620 · prototype

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,const FRHITransientHeapAllocation * InTransientHeapAllocation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600494)

Комментарий исходника

```
Constructor without command list: targets will not be cleared, cannot contain initial data, will be left in VK_IMAGE_LAYOUT_UNDEFINED.
Layout changes and initial data upload should be handled by FinalizeCreateTextureInternal
```

<a id="sym-1600128"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 623 · prototype

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,VkImage InImage,const FVulkanRHIExternalImageDeleteCallbackInfo & InExternalImageDeleteCallbackInfo)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600495)

Комментарий исходника

```
Construct from external resource.
```

<a id="sym-1600129"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 627 · prototype

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,const AHardwareBuffer_Desc & HardwareBufferDesc,AHardwareBuffer * HardwareBuffer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600498)

Комментарий исходника

```
Construct from Android Hardware buffer. HardwareBuffer_Desc could be extracted from HardwareBuffer, but adding it here makes the function signature unambigious
```

<a id="sym-1600130"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 631 · prototype

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,FTextureRHIRef & SrcTextureRHI)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600503)

Комментарий исходника

```
Aliasing constructor.
```

<a id="sym-1600131"></a>

## FVulkanTexture::~FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 633 · prototype

```
FVulkanTexture::~FVulkanTexture()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600504)

<a id="sym-1600132"></a>

## FVulkanTexture::AliasTextureResources

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 635 · prototype

```
void FVulkanTexture::AliasTextureResources(FTextureRHIRef & SrcTextureRHI)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600505)

<a id="sym-1600133"></a>

## FVulkanTexture::UploadInitialData

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 637 · prototype

```
void FVulkanTexture::UploadInitialData(FRHICommandListBase & RHICmdList,VulkanRHI::FStagingBuffer * UploadBuffer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600474)

<a id="sym-1600134"></a>

## FVulkanTexture::HostUploadInitialData

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 638 · prototype

```
void FVulkanTexture::HostUploadInitialData(FRHICommandListBase & RHICmdList,const uint8 * BulkData,uint32 BulkDataSize)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600476)

<a id="sym-1600135"></a>

## FVulkanTexture::FindOrAddInternalView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 646 · prototype

```
FVulkanView * FVulkanTexture::FindOrAddInternalView(const FVulkanTextureViewDesc & ViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600502)

<a id="sym-1600136"></a>

## FVulkanTexture::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 651 · function

```
void FVulkanTexture::DumpMemory(T Callback)
```

AST · строки 651–655

```
653 Объявляет — const FIntVector SizeXYZ = GetSizeXYZ();
654 Вызывает Callback(TEXT("FVulkanTexture"), GetName(), this, static_cast<FRHIResource*>(this), SizeXYZ.X, SizeXYZ.Y, SizeXYZ.Z, StorageFormat)
```

<a id="sym-1600137"></a>

## FVulkanTexture::CanMove

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 658 · function

```
bool FVulkanTexture::CanMove() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 658–658

```
658 Возвращает false
```

<a id="sym-1600138"></a>

## FVulkanTexture::CanEvict

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 659 · function

```
bool FVulkanTexture::CanEvict() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 659–659

```
659 Возвращает false
```

<a id="sym-1600139"></a>

## FVulkanTexture::Evict

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 660 · prototype

```
void FVulkanTexture::Evict(FVulkanDevice & Device,const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600508)

<a id="sym-1600140"></a>

## FVulkanTexture::Move

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 661 · prototype

```
void FVulkanTexture::Move(FVulkanDevice & Device,const FVulkanContextArray & Contexts,VulkanRHI::FVulkanAllocation & NewAllocation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600507)

<a id="sym-1600141"></a>

## FVulkanTexture::GetEvictableTexture

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 662 · function

```
FVulkanTexture * FVulkanTexture::GetEvictableTexture()
```

AST · строки 662–662

```
662 Возвращает CanEvict() ? this : nullptr
```

<a id="sym-1600142"></a>

## FVulkanTexture::GetTextureResourceInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 664 · prototype

```
bool FVulkanTexture::GetTextureResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600509)

<a id="sym-1600143"></a>

## FVulkanTexture::GetNativeResource

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 666 · function

```
void * FVulkanTexture::GetNativeResource() const
```

AST · строки 666–666

```
666 Возвращает (void*)Image
```

<a id="sym-1600144"></a>

## FVulkanTexture::GetTextureBaseRHI

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 667 · function

```
void * FVulkanTexture::GetTextureBaseRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 667–667

```
667 Возвращает this
```

<a id="sym-1600145"></a>

## FVulkanTexture::GetDefaultBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 669 · function

```
FRHIDescriptorHandle FVulkanTexture::GetDefaultBindlessHandle() const
```

AST · строки 669–673

```
671 Вызывает check(PartialView)
672 Возвращает PartialView->GetBindlessHandle()
```

<a id="sym-1600146"></a>

## FVulkanTexture::GenerateImageCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 689 · prototype

```
void FVulkanTexture::GenerateImageCreateInfo(FImageCreateInfo & OutImageCreateInfo,FVulkanDevice & InDevice,const FRHITextureDesc & InDesc,VkFormat * OutStorageFormat=nullptr,VkFormat * OutViewFormat=nullptr,bool bForceLinearTexture=false)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600448)

Комментарий исходника

```
Separate method for creating VkImageCreateInfo
```

<a id="sym-1600147"></a>

## FVulkanTexture::DestroySurface

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 697 · prototype

```
void FVulkanTexture::DestroySurface()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600450)

<a id="sym-1600148"></a>

## FVulkanTexture::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 698 · prototype

```
void FVulkanTexture::InvalidateMappedMemory()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600451)

<a id="sym-1600149"></a>

## FVulkanTexture::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 699 · prototype

```
void * FVulkanTexture::GetMappedPointer()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600452)

<a id="sym-1600150"></a>

## FVulkanTexture::GetResourceInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 703 · prototype

```
bool FVulkanTexture::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600453)

<a id="sym-1600151"></a>

## FVulkanTexture::GetMemorySize

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 709 · function

```
uint32 FVulkanTexture::GetMemorySize() const
```

AST · строки 709–712

```
711 Возвращает MemoryRequirements.size
```

<a id="sym-1600152"></a>

## FVulkanTexture::GetMipStride

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 717 · prototype

```
void FVulkanTexture::GetMipStride(uint32 MipIndex,uint32 & Stride)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600456)

Комментарий исходника

```
Returns one of the texture's mip-maps stride.
```

<a id="sym-1600153"></a>

## FVulkanTexture::GetMipSize

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 722 · prototype

```
void FVulkanTexture::GetMipSize(uint32 MipIndex,uint64 & MipBytes)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600457)

Комментарий исходника

```
Returns how much memory a single mip uses.
```

<a id="sym-1600154"></a>

## FVulkanTexture::GetViewType

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 724 · function

```
VkImageViewType FVulkanTexture::GetViewType() const
```

AST · строки 724–727

```
726 Возвращает UETextureDimensionToVkImageViewType(GetDesc().Dimension)
```

<a id="sym-1600155"></a>

## FVulkanTexture::GetTiling

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 729 · function

```
VkImageTiling FVulkanTexture::GetTiling() const
```

AST · строки 729–732

```
731 Возвращает Tiling
```

<a id="sym-1600156"></a>

## FVulkanTexture::GetNumberOfArrayLevels

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 734 · function

```
uint32 FVulkanTexture::GetNumberOfArrayLevels() const
```

AST · строки 734–752

```
736 Выбор ветви — switch (GetViewType())
738   Ветка VK_IMAGE_VIEW_TYPE_1D
739   Ветка VK_IMAGE_VIEW_TYPE_2D
740   Ветка VK_IMAGE_VIEW_TYPE_3D
741     Возвращает 1
742   Ветка VK_IMAGE_VIEW_TYPE_2D_ARRAY
743     Возвращает GetDesc().ArraySize
744   Ветка VK_IMAGE_VIEW_TYPE_CUBE
745     Возвращает 6
746   Ветка VK_IMAGE_VIEW_TYPE_CUBE_ARRAY
747     Возвращает 6 * GetDesc().ArraySize
748   Ветка default
749     Вызывает ErrorInvalidViewType()
750     Возвращает 1
```

<a id="sym-1600157"></a>

## FVulkanTexture::ErrorInvalidViewType

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 753 · prototype

```
void FVulkanTexture::ErrorInvalidViewType() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600446)

<a id="sym-1600158"></a>

## FVulkanTexture::GetFullAspectMask

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 756 · function

```
VkImageAspectFlags FVulkanTexture::GetFullAspectMask() const
```

AST · строки 756–759

```
758 Возвращает FullAspectMask
```

<a id="sym-1600159"></a>

## FVulkanTexture::GetPartialAspectMask

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 762 · function

```
VkImageAspectFlags FVulkanTexture::GetPartialAspectMask() const
```

AST · строки 762–765

```
764 Возвращает PartialAspectMask
```

<a id="sym-1600160"></a>

## FVulkanTexture::IsDepthOrStencilAspect

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 767 · function

```
bool FVulkanTexture::IsDepthOrStencilAspect() const
```

AST · строки 767–770

```
769 Возвращает (FullAspectMask & (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT)) != 0
```

<a id="sym-1600161"></a>

## FVulkanTexture::IsImageOwner

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 772 · function

```
bool FVulkanTexture::IsImageOwner() const
```

AST · строки 772–775

```
774 Возвращает (ImageOwnerType == EImageOwnerType::LocalOwner)
```

<a id="sym-1600162"></a>

## FVulkanTexture::SupportsSampling

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 777 · function

```
bool FVulkanTexture::SupportsSampling() const
```

AST · строки 777–781

```
779 Возвращает EnumHasAllFlags(GPixelFormats[GetDesc().Format].Capabilities, EPixelFormatCapabilities::TextureSample) && ((ImageUsageFlags & VK_IMAGE_USAGE_SAMPLED_BIT) != 0)
```

<a id="sym-1600163"></a>

## FVulkanTexture::GetAllocationHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 783 · prototype

```
VkDeviceMemory FVulkanTexture::GetAllocationHandle() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600454)

<a id="sym-1600164"></a>

## FVulkanTexture::GetAllocationOffset

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 784 · prototype

```
uint64 FVulkanTexture::GetAllocationOffset() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600455)

<a id="sym-1600165"></a>

## FVulkanTexture::InternalLockWrite

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 786 · prototype

```
void FVulkanTexture::InternalLockWrite(FVulkanContextCommon & Context,FVulkanTexture * Surface,const VkBufferImageCopy & Region,VulkanRHI::FStagingBuffer * StagingBuffer,bool bNeedsTransitions)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600445)

<a id="sym-1600166"></a>

## FVulkanTexture::GetCpuReadbackBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 788 · function

```
const FVulkanCpuReadbackBuffer * FVulkanTexture::GetCpuReadbackBuffer() const
```

AST · строки 788–788

```
788 Возвращает CpuReadbackBuffer
```

<a id="sym-1600167"></a>

## FVulkanTexture::UpdateLinkedViews

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 790 · prototype

```
void FVulkanTexture::UpdateLinkedViews(const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600506)

<a id="sym-1600168"></a>

## FVulkanTexture::SetInitialImageState

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 810 · prototype

```
void FVulkanTexture::SetInitialImageState(FRHICommandListBase & RHICmdList,VkImageLayout InitialLayout,bool bClear,const FClearValueBinding & ClearValueBinding,bool bIsTransientResource)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600458)

<a id="sym-1600169"></a>

## FVulkanTexture::CommitReservedResource

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 812 · prototype

```
TArray<VkSparseMemoryBind> FVulkanTexture::CommitReservedResource(uint64 RequiredCommitSizeInBytes)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600460)

<a id="sym-1600170"></a>

## FVulkanTexture::InternalMoveSurface

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 815 · prototype

```
void FVulkanTexture::InternalMoveSurface(FVulkanDevice & InDevice,FVulkanCommandListContext & Context,VulkanRHI::FVulkanAllocation & DestAllocation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600449)

<a id="sym-1600171"></a>

## FVulkanTexture::InitViews

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 818 · prototype

```
void FVulkanTexture::InitViews(VkImageUsageFlags ViewUsageFlags,VkSamplerYcbcrConversion SamplerYcbcrConversion=VK_NULL_HANDLE)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600500)

<a id="sym-1600172"></a>

## FVulkanTexture::UpdateViews

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 819 · prototype

```
void FVulkanTexture::UpdateViews(const FVulkanContextArray & Contexts,VkImageUsageFlags ViewUsageFlags,VkSamplerYcbcrConversion SamplerYcbcrConversion=VK_NULL_HANDLE)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600501)

<a id="sym-1600173"></a>

## FVulkanBuffer::FVulkanBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 840 · prototype

```
FVulkanBuffer::FVulkanBuffer(FVulkanDevice & InDevice,const FRHIBufferCreateDesc & CreateDesc,const FRHITransientHeapAllocation * InTransientHeapAllocation=nullptr)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596858)

<a id="sym-1600174"></a>

## FVulkanBuffer::~FVulkanBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 841 · prototype

```
FVulkanBuffer::~FVulkanBuffer()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596859)

<a id="sym-1600175"></a>

## FVulkanBuffer::GetCurrentAllocation

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 843 · function

```
const VulkanRHI::FVulkanAllocation & FVulkanBuffer::GetCurrentAllocation() const
```

Границы Ctags · строки 843–846

```
845 Возвращает CurrentBufferAlloc.Alloc
```

<a id="sym-1600176"></a>

## FVulkanBuffer::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 848 · function

```
VkBuffer FVulkanBuffer::GetHandle() const
```

AST · строки 848–851

```
850 Возвращает (VkBuffer)GetCurrentAllocation().VulkanHandle
```

<a id="sym-1600177"></a>

## FVulkanBuffer::IsVolatile

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 853 · function

```
bool FVulkanBuffer::IsVolatile() const
```

AST · строки 853–856

```
855 Возвращает EnumHasAnyFlags(GetUsage(), BUF_Volatile)
```

<a id="sym-1600178"></a>

## FVulkanBuffer::GetOffset

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 859 · function

```
uint32 FVulkanBuffer::GetOffset() const
```

AST · строки 859–862

```
861 Возвращает GetCurrentAllocation().Offset
```

<a id="sym-1600179"></a>

## FVulkanBuffer::GetCurrentSize

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 865 · function

```
uint64 FVulkanBuffer::GetCurrentSize() const
```

AST · строки 865–868

```
867 Возвращает GetCurrentAllocation().Size
```

<a id="sym-1600180"></a>

## FVulkanBuffer::GetDeviceAddress

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 870 · function

```
VkDeviceAddress FVulkanBuffer::GetDeviceAddress() const
```

AST · строки 870–873

```
872 Возвращает CurrentBufferAlloc.DeviceAddress
```

<a id="sym-1600181"></a>

## FVulkanBuffer::GetBufferUsageFlags

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 875 · function

```
VkBufferUsageFlags FVulkanBuffer::GetBufferUsageFlags() const
```

AST · строки 875–878

```
877 Возвращает BufferUsageFlags
```

<a id="sym-1600182"></a>

## FVulkanBuffer::GetIndexType

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 880 · function

```
VkIndexType FVulkanBuffer::GetIndexType() const
```

AST · строки 880–883

```
882 Возвращает (GetStride() == 4)? VK_INDEX_TYPE_UINT32 : VK_INDEX_TYPE_UINT16
```

<a id="sym-1600183"></a>

## FVulkanBuffer::Lock

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 885 · prototype

```
void * FVulkanBuffer::Lock(FRHICommandListBase & RHICmdList,EResourceLockMode LockMode,uint32 Size,uint32 Offset)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596862)

<a id="sym-1600184"></a>

## FVulkanBuffer::Unlock

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 886 · prototype

```
void FVulkanBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596865)

<a id="sym-1600185"></a>

## FVulkanBuffer::TakeOwnership

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 888 · prototype

```
void FVulkanBuffer::TakeOwnership(FVulkanBuffer & Other)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596867)

<a id="sym-1600186"></a>

## FVulkanBuffer::ReleaseOwnership

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 889 · prototype

```
void FVulkanBuffer::ReleaseOwnership()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596868)

<a id="sym-1600187"></a>

## FVulkanBuffer::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 892 · function

```
void FVulkanBuffer::DumpMemory(T Callback)
```

AST · строки 892–895

```
894 Вызывает Callback(TEXT("FVulkanBuffer"), FName(), this, 0, GetCurrentSize(), 1, 1, VK_FORMAT_UNDEFINED)
```

<a id="sym-1600188"></a>

## FVulkanBuffer::UEToVKBufferUsageFlags

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 897 · prototype

```
VkBufferUsageFlags FVulkanBuffer::UEToVKBufferUsageFlags(FVulkanDevice & InDevice,EBufferUsageFlags InUEUsage,bool bZeroSize)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596856)

<a id="sym-1600189"></a>

## FVulkanBuffer::GetCurrentHostPointer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 906 · function

```
void * FVulkanBuffer::GetCurrentHostPointer()
```

AST · строки 906–909

```
908 Возвращает CurrentBufferAlloc.HostPtr
```

<a id="sym-1600190"></a>

## FVulkanBuffer::IncrementLockCounter

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 911 · function

```
void FVulkanBuffer::IncrementLockCounter()
```

AST · строки 911–914

```
913 Операция — LockCounter++
```

<a id="sym-1600191"></a>

## FVulkanBuffer::GetResourceInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 918 · function

```
bool FVulkanBuffer::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 918–927

```
920 Записывает в OutResourceInfo значение FRHIResourceInfo{}
921 Записывает в OutResourceInfo.Name значение GetName()
922 Записывает в OutResourceInfo.Type значение GetType()
923 Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение GetCurrentSize()
924 Записывает в OutResourceInfo.IsTransient значение CurrentBufferAlloc.Alloc.bTransient
926 Возвращает true
```

<a id="sym-1600192"></a>

## FVulkanBuffer::CommitReservedResource

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 930 · prototype

```
TArray<VkSparseMemoryBind> FVulkanBuffer::CommitReservedResource(uint64 RequiredCommitSizeInBytes)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596861)

<a id="sym-1600193"></a>

## FVulkanBuffer::AllocateMemory

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 935 · prototype

```
void FVulkanBuffer::AllocateMemory(FBufferAlloc & OutAlloc)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596860)

Комментарий исходника

```
Will return a new allocation that can be used for this buffer (proper memory type and size)
```

<a id="sym-1600194"></a>

## FVulkanUniformBuffer::FVulkanUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 960 · prototype

```
FVulkanUniformBuffer::FVulkanUniformBuffer(FVulkanDevice & Device,const FRHIUniformBufferLayout * InLayout,const void * Contents,EUniformBufferUsage InUsage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600551)

<a id="sym-1600195"></a>

## FVulkanUniformBuffer::~FVulkanUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 961 · prototype

```
FVulkanUniformBuffer::~FVulkanUniformBuffer()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600552)

<a id="sym-1600196"></a>

## FVulkanUniformBuffer::GetResourceTable

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 963 · function

```
const TArray<TRefCountPtr<FRHIResource>> & FVulkanUniformBuffer::GetResourceTable() const
```

Границы Ctags · строки 963–963

```
963 Возвращает ResourceTable
```

<a id="sym-1600197"></a>

## FVulkanUniformBuffer::UpdateResourceTable

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 965 · prototype

```
void FVulkanUniformBuffer::UpdateResourceTable(const FRHIUniformBufferLayout & InLayout,const void * Contents,int32 ResourceNum)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600553)

<a id="sym-1600198"></a>

## FVulkanUniformBuffer::UpdateResourceTable

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 966 · prototype

```
void FVulkanUniformBuffer::UpdateResourceTable(TArrayView<FRHIResource * > Resources)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600554)

<a id="sym-1600199"></a>

## FVulkanUniformBuffer::GetBufferHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 968 · function

```
VkBuffer FVulkanUniformBuffer::GetBufferHandle() const
```

Возвращает результат Allocation.GetBufferHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает Allocation.GetBufferHandle()
```

<a id="sym-1600200"></a>

## FVulkanUniformBuffer::GetOffset

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 973 · function

```
uint32 FVulkanUniformBuffer::GetOffset() const
```

AST · строки 973–976

```
975 Возвращает Allocation.Offset
```

<a id="sym-1600201"></a>

## FVulkanUniformBuffer::GetAllocation

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 978 · function

```
const VulkanRHI::FVulkanAllocation & FVulkanUniformBuffer::GetAllocation() const
```

Границы Ctags · строки 978–981

```
980 Возвращает Allocation
```

<a id="sym-1600202"></a>

## FVulkanUniformBuffer::IsUniformView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 983 · function

```
bool FVulkanUniformBuffer::IsUniformView() const
```

Результат определяет оператор != для левого операнда UniformViewSRV и правого операнда nullptr.

AST · строки 983–986

```
985 Возвращает UniformViewSRV != nullptr
```

<a id="sym-1600203"></a>

## FVulkanUniformBuffer::GetBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 988 · function

```
FRHIDescriptorHandle FVulkanUniformBuffer::GetBindlessHandle() const
```

AST · строки 988–991

```
990 Возвращает BindlessHandle
```

<a id="sym-1600204"></a>

## FVulkanUniformBuffer::UpdateBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 993 · prototype

```
void FVulkanUniformBuffer::UpdateBindlessHandle(const FVulkanContextArray & Contexts,bool bImmediate)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600555)

<a id="sym-1600205"></a>

## FVulkanUniformBuffer::GetDeviceAddress

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 994 · prototype

```
VkDeviceAddress FVulkanUniformBuffer::GetDeviceAddress() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600556)

<a id="sym-1600206"></a>

## FVulkanUniformBuffer::SetupUniformBufferView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 996 · prototype

```
void FVulkanUniformBuffer::SetupUniformBufferView()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600550)

<a id="sym-1600207"></a>

## FVulkanUniformBuffer::AllocateMemory

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 998 · prototype

```
void FVulkanUniformBuffer::AllocateMemory(const void * InitialData)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600549)

<a id="sym-1600208"></a>

## FVulkanUnorderedAccessView::FVulkanUnorderedAccessView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1014 · prototype

```
FVulkanUnorderedAccessView::FVulkanUnorderedAccessView(FRHICommandListBase & RHICmdList,FVulkanDevice & InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600539)

<a id="sym-1600209"></a>

## FVulkanUnorderedAccessView::GetBaseResource

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1016 · prototype

```
FVulkanViewableResource * FVulkanUnorderedAccessView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600541)

<a id="sym-1600210"></a>

## FVulkanUnorderedAccessView::UpdateView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1017 · prototype

```
void FVulkanUnorderedAccessView::UpdateView(const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600542)

<a id="sym-1600211"></a>

## FVulkanUnorderedAccessView::GetBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1019 · function

```
FRHIDescriptorHandle FVulkanUnorderedAccessView::GetBindlessHandle() const
```

Возвращает результат FVulkanLinkedView::GetBindlessHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает FVulkanLinkedView::GetBindlessHandle()
```

<a id="sym-1600212"></a>

## FVulkanUnorderedAccessView::Clear

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1024 · prototype

```
void FVulkanUnorderedAccessView::Clear(TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> & RHICmdList,const void * ClearValue,bool bFloat)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600543)

<a id="sym-1600213"></a>

## FVulkanShaderResourceView::FVulkanShaderResourceView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1031 · prototype

```
FVulkanShaderResourceView::FVulkanShaderResourceView(FRHICommandListBase & RHICmdList,FVulkanDevice & InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600241)

<a id="sym-1600214"></a>

## FVulkanShaderResourceView::GetBaseResource

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1033 · prototype

```
FVulkanViewableResource * FVulkanShaderResourceView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600243)

<a id="sym-1600215"></a>

## FVulkanShaderResourceView::UpdateView

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1034 · prototype

```
void FVulkanShaderResourceView::UpdateView(const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600244)

<a id="sym-1600216"></a>

## FVulkanShaderResourceView::GetBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1036 · function

```
FRHIDescriptorHandle FVulkanShaderResourceView::GetBindlessHandle() const
```

Возвращает результат FVulkanLinkedView::GetBindlessHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1039

```
1038 Возвращает FVulkanLinkedView::GetBindlessHandle()
```

<a id="sym-1600217"></a>

## FVulkanVertexInputStateInfo::FVulkanVertexInputStateInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1045 · prototype

```
FVulkanVertexInputStateInfo::FVulkanVertexInputStateInfo()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600655)

<a id="sym-1600218"></a>

## FVulkanVertexInputStateInfo::~FVulkanVertexInputStateInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1046 · prototype

```
FVulkanVertexInputStateInfo::~FVulkanVertexInputStateInfo()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600654)

<a id="sym-1600219"></a>

## FVulkanVertexInputStateInfo::Generate

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1048 · prototype

```
void FVulkanVertexInputStateInfo::Generate(FVulkanVertexDeclaration * VertexDeclaration,uint32 VertexHeaderInOutAttributeMask)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600657)

<a id="sym-1600220"></a>

## FVulkanVertexInputStateInfo::GetHash

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1050 · function

```
uint32 FVulkanVertexInputStateInfo::GetHash() const
```

AST · строки 1050–1054

```
1052 Вызывает check(Info.sType == VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO)
1053 Возвращает Hash
```

<a id="sym-1600221"></a>

## FVulkanVertexInputStateInfo::GetInfo

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1056 · function

```
const VkPipelineVertexInputStateCreateInfo & FVulkanVertexInputStateInfo::GetInfo() const
```

Границы Ctags · строки 1056–1059

```
1058 Возвращает Info
```

<a id="sym-1600222"></a>

## FVulkanVertexInputStateInfo::operator ==

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1061 · prototype

```
bool FVulkanVertexInputStateInfo::operator ==(const FVulkanVertexInputStateInfo & Other)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600656)

<a id="sym-1600223"></a>

## FPackedUniformBuffers::Init

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1089 · function

```
void FPackedUniformBuffers::Init(const FVulkanShaderHeader & InCodeHeader,uint32 & OutPackedUniformBufferStagingMask)
```

AST · строки 1089–1101

```
1091 Если (InCodeHeader.PackedGlobalsSize > 0)
1093   Вызывает check(PackedUniformBuffers.Num() == 0)
1094   Вызывает PackedUniformBuffers.AddUninitialized(InCodeHeader.PackedGlobalsSize)
1095   Записывает в OutPackedUniformBufferStagingMask значение 1
1097 Иначе
1099   Записывает в OutPackedUniformBufferStagingMask значение 0
```

<a id="sym-1600224"></a>

## FPackedUniformBuffers::SetPackedGlobalParameter

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1103 · function

```
void FPackedUniformBuffers::SetPackedGlobalParameter(uint32 ByteOffset,uint32 NumBytes,const void * RESTRICT NewValue,uint32 & InOutPackedUniformBufferStagingDirty)
```

AST с фрагментами · строки 1103–1121

```
1105 Вызывает check(ByteOffset + NumBytes <= (uint32)PackedUniformBuffers.Num())
1106 Вызывает check((NumBytes & 3) == 0 && (ByteOffset & 3) == 0)
1107 Операция — uint32* RESTRICT RawDst = (uint32*)(PackedUniformBuffers.GetData() + ByteOffset)
1108 Операция — uint32* RESTRICT RawSrc = (uint32*)NewValue
1109 Операция — uint32* RESTRICT RawSrcEnd = RawSrc + (NumBytes >> 2)
1111 Объявляет — bool bChanged = false;
1112 Цикл с условием — while (RawSrc != RawSrcEnd)
1114   Обновляет bChanged операцией |= с CopyAndReturnNotEqual(*RawDst++, *RawSrc++)
1117 Если (bChanged)
1119   Записывает в InOutPackedUniformBufferStagingDirty значение 1
```

<a id="sym-1600225"></a>

## FPackedUniformBuffers::GetBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1123 · function

```
const FPackedBuffer & FPackedUniformBuffers::GetBuffer() const
```

Границы Ctags · строки 1123–1126

```
1125 Возвращает PackedUniformBuffers
```

<a id="sym-1600226"></a>

## FVulkanStagingBuffer::FVulkanStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1136 · function

```
FVulkanStagingBuffer::FVulkanStagingBuffer()
```

AST · строки 1136–1140

```
1137 Инициализирует — : FRHIStagingBuffer()
1139 Вызывает check(!bIsLocked)
```

<a id="sym-1600227"></a>

## FVulkanStagingBuffer::~FVulkanStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1142 · prototype

```
FVulkanStagingBuffer::~FVulkanStagingBuffer()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600566)

<a id="sym-1600228"></a>

## FVulkanStagingBuffer::Lock

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1144 · prototype

```
void * FVulkanStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600567)

<a id="sym-1600229"></a>

## FVulkanStagingBuffer::Unlock

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1145 · prototype

```
void FVulkanStagingBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600568)

<a id="sym-1600230"></a>

## FVulkanStagingBuffer::GetGPUSizeBytes

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1147 · function

```
uint64 FVulkanStagingBuffer::GetGPUSizeBytes() const
```

AST · строки 1147–1147

```
1147 Возвращает StagingBuffer ? StagingBuffer->GetSize() : 0
```

<a id="sym-1600231"></a>

## FVulkanGPUFence::FVulkanGPUFence

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1159 · prototype

```
FVulkanGPUFence::FVulkanGPUFence(FVulkanDevice & InDevice,FName InName)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600572)

<a id="sym-1600232"></a>

## FVulkanGPUFence::~FVulkanGPUFence

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1160 · prototype

```
FVulkanGPUFence::~FVulkanGPUFence()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600573)

<a id="sym-1600233"></a>

## FVulkanGPUFence::Clear

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1162 · prototype

```
void FVulkanGPUFence::Clear()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600574)

<a id="sym-1600234"></a>

## FVulkanGPUFence::Poll

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1163 · prototype

```
bool FVulkanGPUFence::Poll() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600575)

<a id="sym-1600235"></a>

## FVulkanGPUFence::Wait

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1164 · prototype

```
void FVulkanGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600576)

<a id="sym-1600236"></a>

## ResourceCast

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1280 · function

```
TVulkanResourceTraits<TRHIType>::TConcreteType * ResourceCast(TRHIType * Resource)
```

AST · строки 1280–1283

```
1282 Возвращает static_cast<typename TVulkanResourceTraits<TRHIType>::TConcreteType*>(Resource)
```

<a id="sym-1600237"></a>

## ResourceCast

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1286 · function

```
const typename TVulkanResourceTraits<TRHIType>::TConcreteType * ResourceCast(const TRHIType * Resource)
```

AST · строки 1286–1289

```
1288 Возвращает static_cast<const typename TVulkanResourceTraits<TRHIType>::TConcreteType*>(Resource)
```

<a id="sym-1600238"></a>

## ResourceCast

Source/Runtime/VulkanRHI/Private/VulkanResources.h, строка 1291 · function

```
FVulkanTexture * ResourceCast(FRHITexture * Texture)
```

Границы Ctags · строки 1291–1294

```
1293 Возвращает static_cast<FVulkanTexture*>(Texture->GetTextureBaseRHI())
```

<a id="sym-1600239"></a>

## GetVkImageViewTypeForDimensionSRV

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 6 · function

```
VkImageViewType GetVkImageViewTypeForDimensionSRV(FRHIViewDesc::EDimension DescDimension,VkImageViewType TextureViewType)
```

AST · строки 6–21

```
8 Выбор ветви — switch (DescDimension)
10   Ветка FRHIViewDesc::EDimension::Texture2D
10     Возвращает VK_IMAGE_VIEW_TYPE_2D
11   Ветка FRHIViewDesc::EDimension::Texture2DArray
11     Возвращает VK_IMAGE_VIEW_TYPE_2D_ARRAY
12   Ветка FRHIViewDesc::EDimension::Texture3D
12     Возвращает VK_IMAGE_VIEW_TYPE_3D
13   Ветка FRHIViewDesc::EDimension::TextureCube
13     Возвращает VK_IMAGE_VIEW_TYPE_CUBE
14   Ветка FRHIViewDesc::EDimension::TextureCubeArray
14     Возвращает VK_IMAGE_VIEW_TYPE_CUBE_ARRAY
15   Ветка FRHIViewDesc::EDimension::Unknown
15     Возвращает TextureViewType
16   Ветка default
16     Выходит из ближайшего цикла или switch — break;
19 Вызывает checkf(false, TEXT("Unknown texture dimension value!"))
20 Возвращает VK_IMAGE_VIEW_TYPE_MAX_ENUM
```

<a id="sym-1600240"></a>

## GetSRVDescriptorType

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 23 · function

```
ERHIDescriptorType GetSRVDescriptorType(const FRHIViewDesc & ViewDesc)
```

AST · строки 23–52

```
25 Если (ViewDesc.IsTexture())
28   Если (ViewDesc.Texture.SRV.Format == PF_R64_UINT)
30     Возвращает ERHIDescriptorType::TextureUAV
33   Возвращает ERHIDescriptorType::TextureSRV
36 Выбор ветви — switch (ViewDesc.Buffer.SRV.BufferType)
38   Ветка FRHIViewDesc::EBufferType::Raw
39   Ветка FRHIViewDesc::EBufferType::Structured
40     Возвращает ERHIDescriptorType::BufferUAV
42   Ветка FRHIViewDesc::EBufferType::Typed
43     Возвращает ERHIDescriptorType::TypedBufferSRV
45   Ветка FRHIViewDesc::EBufferType::AccelerationStructure
46     Возвращает ERHIDescriptorType::AccelerationStructure
48   Ветка default
49     Вызывает checkNoEntry()
50     Возвращает ERHIDescriptorType::Invalid
```

<a id="sym-1600241"></a>

## FVulkanShaderResourceView::FVulkanShaderResourceView

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 54 · function

```
FVulkanShaderResourceView::FVulkanShaderResourceView(FRHICommandListBase & RHICmdList,FVulkanDevice & InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 54–65

```
55 Инициализирует — : FRHIShaderResourceView(InResource, InViewDesc) , FVulkanLinkedView(InDevice, GetSRVDescriptorType(InViewDesc))
58 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { LinkHead(GetBaseResource()->LinkedViews); UpdateView({}); })
64 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1600242"></a>

## FVulkanShaderResourceView::FVulkanShaderResourceView::__anon99bc7f820102

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 59 · function

```
FVulkanShaderResourceView::FVulkanShaderResourceView::__anon99bc7f820102(FRHICommandListBase&)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [this]
60 Вызывает LinkHead(GetBaseResource()->LinkedViews)
61 Вызывает UpdateView({})
```

<a id="sym-1600243"></a>

## FVulkanShaderResourceView::GetBaseResource

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 67 · function

```
FVulkanViewableResource * FVulkanShaderResourceView::GetBaseResource() const
```

AST · строки 67–75

```
69 Если (IsBuffer())
71   Возвращает ResourceCast(GetBuffer())
74 Возвращает ResourceCast(GetTexture())
```

<a id="sym-1600244"></a>

## FVulkanShaderResourceView::UpdateView

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 77 · function

```
void FVulkanShaderResourceView::UpdateView(const FVulkanContextArray & Contexts)
```

AST · строки 77–144

```
79 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
80   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanSRVUpdateTime)
83 Вызывает Invalidate()
85 Если (IsBuffer())
87   Объявляет — FVulkanBuffer* Buffer = ResourceCast(GetBuffer());
88   Объявляет — auto const Info = ViewDesc.Buffer.SRV.GetViewInfo(Buffer);
90   Если (!Info.bNullView)
92     Выбор ветви — switch (Info.BufferType)
94       Ветка FRHIViewDesc::EBufferType::Raw
95       Ветка FRHIViewDesc::EBufferType::Structured
96         Вызывает InitAsStructuredBufferView(Contexts, Buffer, Info.OffsetInBytes, Info.SizeInBytes)
97         Выходит из ближайшего цикла или switch — break;
99       Ветка FRHIViewDesc::EBufferType::Typed
100         Вызывает check(VKHasAllFlags(Buffer->GetBufferUsageFlags(), VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT))
101         Вызывает InitAsTypedBufferView(Contexts, Buffer, Info.Format, Info.OffsetInBytes, Info.SizeInBytes)
102         Выходит из ближайшего цикла или switch — break;
104       Ветка FRHIViewDesc::EBufferType::AccelerationStructure
105         Вызывает InitAsAccelerationStructureView(Contexts, Buffer, Info.OffsetInBytes, Info.SizeInBytes)
106         Выходит из ближайшего цикла или switch — break;
108       Ветка default
109         Вызывает checkNoEntry()
110         Выходит из ближайшего цикла или switch — break;
114 Иначе
116   Объявляет — FVulkanTexture* Texture = ResourceCast(GetTexture());
117   Объявляет — auto const Info = ViewDesc.Texture.SRV.GetViewInfo(Texture);
119   Объявляет — uint32 ArrayFirst = Info.ArrayRange.First;
120   Объявляет — uint32 ArrayNum = Info.ArrayRange.Num;
121   Если (Info.Dimension == FRHIViewDesc::EDimension::TextureCube || Info.Dimension == FRHIViewDesc::EDimension::TextureCubeArray)
123     Обновляет ArrayFirst операцией *= с 6
124     Обновляет ArrayNum операцией *= с 6
125     Вызывает checkf((ArrayFirst + ArrayNum) <= Texture->GetNumberOfArrayLevels(), TEXT("View extends beyond original cube texture level count!"))
129   Объявляет — const VkImageUsageFlags ImageUsageFlags = Texture->ImageUsageFlags & ~VK_IMAGE_USAGE_STORAGE_BIT;
131   Объявляет — FVulkanTextureViewDesc VulkanViewDesc;
132   Записывает в VulkanViewDesc.ViewType значение GetVkImageViewTypeForDimensionSRV(Info.Dimension, Texture->GetViewType())
133   Записывает в VulkanViewDesc.AspectFlags значение Texture->GetPartialAspectMask()
134   Записывает в VulkanViewDesc.UEFormat значение Info.Format
135   Записывает в VulkanViewDesc.Format значение UEToVkTextureFormat(Info.Format, Info.bSRGB)
136   Записывает в VulkanViewDesc.FirstMip значение Info.MipRange.First
137   Записывает в VulkanViewDesc.NumMips значение Info.MipRange.Num
138   Записывает в VulkanViewDesc.ArraySliceIndex значение ArrayFirst
139   Записывает в VulkanViewDesc.NumArraySlices значение ArrayNum
140   Записывает в VulkanViewDesc.bUseIdentitySwizzle значение false
141   Записывает в VulkanViewDesc.ImageUsageFlags значение ImageUsageFlags
142   Вызывает InitAsTextureView(Contexts, Texture->Image, VulkanViewDesc)
```

<a id="sym-1600245"></a>

## FVulkanDynamicRHI::RHICreateShaderResourceView

Source/Runtime/VulkanRHI/Private/VulkanSRV.cpp, строка 146 · function

```
FShaderResourceViewRHIRef FVulkanDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 146–149

```
148 Возвращает new FVulkanShaderResourceView(RHICmdList, *Device, Resource, ViewDesc)
```

<a id="sym-1600246"></a>

## FVulkanShaderObjectManager::FVulkanShaderObjectManager

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 20 · function

```
FVulkanShaderObjectManager::FVulkanShaderObjectManager(FVulkanDevice & InDevice)
```

AST · строки 20–23

```
21 Инициализирует — : Device(InDevice)
22 Пустое тело функции.
```

<a id="sym-1600247"></a>

## FVulkanShaderObjectManager::~FVulkanShaderObjectManager

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 25 · function

```
FVulkanShaderObjectManager::~FVulkanShaderObjectManager()
```

AST · строки 25–41

```
28 Объявляет — TArray<TRefCountPtr<FVulkanShader>> ShaderArray;
30 Объявляет — FScopeLock ScopeLock(&AsyncTaskLock);
31 Записывает в ShaderArray значение AsyncTasks.Array()
32 Вызывает AsyncTasks.Empty()
34 Перебор — for (TRefCountPtr<FVulkanShader>& ShaderRef : ShaderArray)
36   Если (ShaderRef->AsyncCompileTask.IsValid() && !ShaderRef->AsyncCompileTask->IsComplete())
38     Вызывает ShaderRef->AsyncCompileTask->Wait()
```

<a id="sym-1600248"></a>

## FVulkanShaderObjectManager::GetPossibleNextStages

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 43 · function

```
VkShaderStageFlags FVulkanShaderObjectManager::GetPossibleNextStages(VkShaderStageFlagBits Stage)
```

AST · строки 43–65

```
45 Выбор ветви — switch (Stage)
47   Ветка VK_SHADER_STAGE_VERTEX_BIT
48     Возвращает Device.GetPhysicalDeviceFeatures().Core_1_0.geometryShader ? VK_SHADER_STAGE_GEOMETRY_BIT | VK_SHADER_STAGE_FRAGMENT_BIT : VK_SHADER_STAGE_FRAGMENT_BIT
51   Ветка VK_SHADER_STAGE_GEOMETRY_BIT
52   Ветка VK_SHADER_STAGE_MESH_BIT_EXT
53     Возвращает VK_SHADER_STAGE_FRAGMENT_BIT
55   Ветка VK_SHADER_STAGE_TASK_BIT_EXT
56     Возвращает VK_SHADER_STAGE_MESH_BIT_EXT
58   Ветка VK_SHADER_STAGE_FRAGMENT_BIT
59   Ветка VK_SHADER_STAGE_COMPUTE_BIT
60     Возвращает 0
63 Вызывает checkNoEntry()
64 Возвращает 0
```

<a id="sym-1600249"></a>

## FVulkanShaderObjectManager::CreateShaderObject

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 67 · function

```
void FVulkanShaderObjectManager::CreateShaderObject(FVulkanShader & VulkanShader)
```

AST · строки 67–82

```
69 Если (GAllowAsyncShaderObjectCompilation)
71   Объявляет — FScopeLock ScopeLock(&AsyncTaskLock);
72   Записывает в VulkanShader.AsyncCompileTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([ShaderObjectManager = this, &VulkanShader]() { ShaderObjectManager->InternalCreateShaderObject(VulkanShader); })
76   Вызывает AsyncTasks.Emplace(&VulkanShader)
78 Иначе
80   Вызывает InternalCreateShaderObject(VulkanShader)
```

<a id="sym-1600250"></a>

## FVulkanShaderObjectManager::CreateShaderObject::__anon9df3dd300102

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 73 · function

```
FVulkanShaderObjectManager::CreateShaderObject::__anon9df3dd300102()
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [ShaderObjectManager = this, &VulkanShader]
74 Вызывает ShaderObjectManager->InternalCreateShaderObject(VulkanShader)
```

<a id="sym-1600251"></a>

## FVulkanShaderObjectManager::InternalCreateShaderObject

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 84 · function

```
void FVulkanShaderObjectManager::InternalCreateShaderObject(FVulkanShader & VulkanShader)
```

AST · строки 84–182

```
86 Вызывает checkf(VulkanShader.UsesBindless(), TEXT("Shader Objects currently only supported in bindless."))
88 Объявляет — const VkShaderStageFlagBits Stage = UEFrequencyToVKStageBit(VulkanShader.Frequency);
89 Объявляет — FVulkanShader::FSpirvCode SpirvCode = VulkanShader.GetSpirvCode();
91 Объявляет — ANSICHAR EntryPoint[24];
92 Вызывает VulkanShader.GetEntryPoint(EntryPoint, 24)
94 Объявляет — TConstArrayView<VkDescriptorSetLayout> DescriptorSetLayout = Device.GetBindlessDescriptorManager()->GetDescriptorSetLayouts();
95 Объявляет — TConstArrayView<VkPushConstantRange> PushConstantRanges = Device.GetBindlessDescriptorManager()->GetPushConstantRanges();
97 Объявляет — VkShaderCreateInfoEXT ShaderCreateInfo = { .sType = VK_STRUCTURE_TYPE_SHADER_CREATE_INFO_EXT, .pNext = nullptr, .flags = 0, .stage = Stage, .nextStage = GetPossibleNextStages(Stage), .codeType = VK_SHADER_CODE_TYPE_SPIRV_EXT, .codeSize = (size_t)SpirvCode.GetCodeSizeInBytes(), .pCode = SpirvCode.GetCodeView().GetData(), .pName = EntryPoint, .setLayoutCount = (uint32)DescriptorSetLayout.Num(), .pSetLayouts = DescriptorSetLayout.GetData(), .pushConstantRangeCount = (uint32)PushConstantRanges.Num(), .pPushConstantRanges = PushConstantRanges.GetData(), .pSpecializationInfo = nullptr };
114 Объявляет — VkShaderDescriptorSetAndBindingMappingInfoEXT BindingMappingInfo;
115 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
117   Обновляет ShaderCreateInfo.flags операцией |= с VK_SHADER_CREATE_DESCRIPTOR_HEAP_BIT_EXT
119   Объявляет — TConstArrayView<VkDescriptorSetAndBindingMappingEXT> BindingMappings = Device.GetBindlessDescriptorManager()->GetBindingMappings(VulkanShader.Frequency, (VulkanShader.GetCodeHeader().PackedGlobalsSize > 0));
120   Записывает в BindingMappingInfo значение { .sType = VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT, .pNext = nullptr, .mappingCount = (uint32)BindingMappings.Num(), .pMappings = BindingMappings.GetData() }
126   Вызывает AddToPNext(ShaderCreateInfo, BindingMappingInfo)
129 Объявляет — const uint32 WaveSize = VulkanShader.GetCodeHeader().WaveSize;
130 Объявляет — VkPipelineShaderStageRequiredSubgroupSizeCreateInfo RequiredSubgroupSizeCreateInfo;
131 Если ((WaveSize > 0) && Device.GetOptionalExtensions().HasEXTSubgroupSizeControl)
133   Объявляет — const VkPhysicalDeviceSubgroupSizeControlPropertiesEXT& SubgroupSizeControlProperties = Device.GetOptionalExtensionProperties().SubgroupSizeControlProperties;
134   Объявляет — const bool bSupportedStage = (VKHasAllFlags(SubgroupSizeControlProperties.requiredSubgroupSizeStages, Stage));
135   Объявляет — const bool bSupportedSize = ((WaveSize >= SubgroupSizeControlProperties.minSubgroupSize) && (WaveSize <= SubgroupSizeControlProperties.maxSubgroupSize));
136   Если (bSupportedStage && bSupportedSize)
138     Записывает в RequiredSubgroupSizeCreateInfo значение { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO, .pNext = nullptr, .requiredSubgroupSize = WaveSize }
144     Вызывает AddToPNext(ShaderCreateInfo, RequiredSubgroupSizeCreateInfo)
149 Если (Stage == VK_SHADER_STAGE_MESH_BIT_EXT)
151   Обновляет ShaderCreateInfo.flags операцией |= с VK_SHADER_CREATE_NO_TASK_SHADER_BIT_EXT
155 Если (GRHISupportsAttachmentVariableRateShading && (Stage == VK_SHADER_STAGE_FRAGMENT_BIT))
157   Если (ValidateShadingRateDataType())
159     Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
161       Обновляет ShaderCreateInfo.flags операцией |= с VK_SHADER_CREATE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_EXT
163     Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
165       Обновляет ShaderCreateInfo.flags операцией |= с VK_SHADER_CREATE_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT
170 Вызывает check(VulkanShader.ShaderObject == VK_NULL_HANDLE)
171 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateShadersEXT(Device.GetHandle(), 1, &ShaderCreateInfo, VULKAN_CPU_ALLOCATOR, &VulkanShader.ShaderObject))
173 Если (!VulkanShader.GetCodeHeader().DebugName.IsEmpty())
175   Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_SHADER_EXT, VulkanShader.ShaderObject, TEXT("%s"), *VulkanShader.GetCodeHeader().DebugName)
179 Объявляет — FScopeLock ScopeLock(&AsyncTaskLock);
180 Вызывает AsyncTasks.Remove(&VulkanShader)
```

<a id="sym-1600252"></a>

## FVulkanShaderObjectManager::CreateLinkedShaderObjects

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.cpp, строка 184 · function

```
bool FVulkanShaderObjectManager::CreateLinkedShaderObjects(FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–190

```
189 Возвращает true
```

<a id="sym-1600253"></a>

## FVulkanShaderObjectManager::FVulkanShaderObjectManager

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.h, строка 17 · prototype

```
FVulkanShaderObjectManager::FVulkanShaderObjectManager(FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600246)

<a id="sym-1600254"></a>

## FVulkanShaderObjectManager::~FVulkanShaderObjectManager

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.h, строка 18 · prototype

```
FVulkanShaderObjectManager::~FVulkanShaderObjectManager()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600247)

<a id="sym-1600255"></a>

## FVulkanShaderObjectManager::CreateShaderObject

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.h, строка 20 · prototype

```
void FVulkanShaderObjectManager::CreateShaderObject(FVulkanShader & VulkanShader)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600249)

<a id="sym-1600256"></a>

## FVulkanShaderObjectManager::CreateLinkedShaderObjects

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.h, строка 21 · prototype

```
bool FVulkanShaderObjectManager::CreateLinkedShaderObjects(FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600252)

<a id="sym-1600257"></a>

## FVulkanShaderObjectManager::GetPossibleNextStages

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.h, строка 24 · prototype

```
VkShaderStageFlags FVulkanShaderObjectManager::GetPossibleNextStages(VkShaderStageFlagBits Stage)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600248)

<a id="sym-1600258"></a>

## FVulkanShaderObjectManager::InternalCreateShaderObject

Source/Runtime/VulkanRHI/Private/VulkanShaderObjectManager.h, строка 25 · prototype

```
void FVulkanShaderObjectManager::InternalCreateShaderObject(FVulkanShader & VulkanShader)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600251)

<a id="sym-1600259"></a>

## FVulkanShaderFactory::~FVulkanShaderFactory

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 32 · function

```
FVulkanShaderFactory::~FVulkanShaderFactory()
```

AST · строки 32–38

```
34 Перебор — for (auto& Map : ShaderMap)
36   Вызывает Map.Empty()
```

<a id="sym-1600260"></a>

## ReadShaderOptionalData

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 41 · function

```
void ReadShaderOptionalData(FShaderCodeReader & ShaderCode,ShaderType * RHIShader)
```

AST · строки 41–58

```
43 Объявляет — const FShaderCodePackedResourceCounts* PackedResourceCounts = ShaderCode.FindOptionalData<FShaderCodePackedResourceCounts>();
44 Если (PackedResourceCounts)
46   Если (RHIShader->GetFrequency() == SF_Compute)
48     Вызывает RHIShader->SetNoDerivativeOps(EnumHasAnyFlags(PackedResourceCounts->UsageFlags, EShaderResourceUsageFlags::NoDerivativeOps))
50   Вызывает RHIShader->SetShaderBundleUsage(EnumHasAnyFlags(PackedResourceCounts->UsageFlags, EShaderResourceUsageFlags::ShaderBundle))
51   Вызывает RHIShader->SetUsesBindless(EnumHasAnyFlags(PackedResourceCounts->UsageFlags, EShaderResourceUsageFlags::BindlessSamplers | EShaderResourceUsageFlags::BindlessResources))
54 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
55   Записывает в RHIShader->Debug.ShaderName значение ShaderCode.FindOptionalData(FShaderCodeName::Key)
56   Вызывает UE::RHICore::SetupShaderCodeValidationData(RHIShader, ShaderCode)
```

<a id="sym-1600261"></a>

## CreatePreRasterShaderLibrary

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 60 · function

```
VkPipeline CreatePreRasterShaderLibrary(FVulkanDevice * Device,FVulkanShader * Shader,VkShaderStageFlagBits StageFlag)
```

AST · строки 60–151

```
62 Если (StageFlag == VK_SHADER_STAGE_VERTEX_BIT)
64   Вызывает INC_DWORD_STAT(STAT_VulkanNumVSLibs)
66 Иначе
66   Если (StageFlag == VK_SHADER_STAGE_MESH_BIT_EXT)
68     Вызывает INC_DWORD_STAT(STAT_VulkanNumMSLibs)
70   Иначе
72     Вызывает checkNoEntry()
75 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
76   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_CONDITIONAL(VulkanVSLibTime, (StageFlag == VK_SHADER_STAGE_VERTEX_BIT))
77   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_CONDITIONAL(VulkanMSLibTime, (StageFlag == VK_SHADER_STAGE_MESH_BIT_EXT))
80 Объявляет — const VkGraphicsPipelineLibraryCreateInfoEXT LibraryInfo = { .sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT, .pNext = nullptr, .flags = VK_GRAPHICS_PIPELINE_LIBRARY_PRE_RASTERIZATION_SHADERS_BIT_EXT };
86 Объявляет — FVulkanShader::FSpirvCode SpirvCode = Shader->GetSpirvCode();
87 Объявляет — const VkShaderModuleCreateInfo ModuleCreateInfo = { .sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, .pNext = nullptr, .flags = 0, .codeSize = (size_t)SpirvCode.GetCodeSizeInBytes(), .pCode = SpirvCode.GetCodeView().GetData() };
95 Объявляет — ANSICHAR EntryPoint[24];
96 Вызывает Shader->GetEntryPoint(EntryPoint, 24)
97 Объявляет — const VkPipelineShaderStageCreateInfo ShaderStageCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .pNext = &ModuleCreateInfo, .flags = 0, .stage = StageFlag, .module = VK_NULL_HANDLE, // specified in pNext .pName = EntryPoint, .pSpecializationInfo = nullptr // :todo: create every specialization };
108 Объявляет — const VkDynamicState PreRasterDynamicStates[] = { VK_DYNAMIC_STATE_DEPTH_BIAS, VK_DYNAMIC_STATE_CULL_MODE, // ext1 VK_DYNAMIC_STATE_VIEWPORT_WITH_COUNT_EXT, // ext1 VK_DYNAMIC_STATE_SCISSOR_WITH_COUNT_EXT, // ext1 VK_DYNAMIC_STATE_DEPTH_BIAS_ENABLE, // ext2 VK_DYNAMIC_STATE_POLYGON_MODE_EXT // ext3 };
117 Объявляет — const VkPipelineDynamicStateCreateInfo DynamicStateCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO, .pNext = nullptr, .flags = 0, .dynamicStateCount = UE_ARRAY_COUNT(PreRasterDynamicStates), .pDynamicStates = PreRasterDynamicStates };
126 Объявляет — VkPipelineRasterizationStateCreateInfo RasterizerState;
127 Вызывает FVulkanRasterizerState::ResetCreateInfo(RasterizerState)
129 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = &LibraryInfo, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GVulkanGraphicPipelineLibraryLinkingMode == 1 ? VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT : 0) };
137 Объявляет — VkGraphicsPipelineCreateInfo GraphicsPipelineCreateInfo;
138 Вызывает ZeroVulkanStruct(GraphicsPipelineCreateInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
139 Записывает в GraphicsPipelineCreateInfo.sType значение VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
140 Записывает в GraphicsPipelineCreateInfo.pNext значение &Flags2CreateInfo
141 Записывает в GraphicsPipelineCreateInfo.flags значение 0
142 Записывает в GraphicsPipelineCreateInfo.stageCount значение 1
143 Записывает в GraphicsPipelineCreateInfo.pStages значение &ShaderStageCreateInfo
144 Записывает в GraphicsPipelineCreateInfo.layout значение Device->GetBindlessDescriptorManager()->GetPipelineLayout()
145 Записывает в GraphicsPipelineCreateInfo.pDynamicState значение &DynamicStateCreateInfo
146 Записывает в GraphicsPipelineCreateInfo.pRasterizationState значение &RasterizerState
148 Объявляет — VkPipeline PipelineLibrary = VK_NULL_HANDLE;
149 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), VK_NULL_HANDLE, 1, &GraphicsPipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &PipelineLibrary))
150 Возвращает PipelineLibrary
```

<a id="sym-1600262"></a>

## CreatePixelShaderLibrary

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 153 · function

```
VkPipeline CreatePixelShaderLibrary(FVulkanDevice * Device,FVulkanShader * PixelShader)
```

AST · строки 153–249

```
155 Вызывает INC_DWORD_STAT(STAT_VulkanNumPSLibs)
157 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
158   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanPSLibTime)
161 Объявляет — const VkPipelineRenderingCreateInfo RenderingCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO, .pNext = nullptr, .viewMask = 0, // :todo-jn: fill viewMask for multiview .colorAttachmentCount = 0, // not used .pColorAttachmentFormats = nullptr, // not used .depthAttachmentFormat = VK_FORMAT_UNDEFINED, // not used .stencilAttachmentFormat = VK_FORMAT_UNDEFINED // not used };
171 Объявляет — const VkGraphicsPipelineLibraryCreateInfoEXT LibraryInfo = { .sType = VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT, .pNext = &RenderingCreateInfo, .flags = VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_SHADER_BIT_EXT };
177 Объявляет — FVulkanShader::FSpirvCode SpirvCode = PixelShader->GetSpirvCode();
178 Объявляет — const VkShaderModuleCreateInfo ModuleCreateInfo = { .sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, .pNext = nullptr, .flags = 0, .codeSize = (size_t)SpirvCode.GetCodeSizeInBytes(), .pCode = SpirvCode.GetCodeView().GetData() };
186 Объявляет — ANSICHAR EntryPoint[24];
187 Вызывает PixelShader->GetEntryPoint(EntryPoint, 24)
188 Объявляет — const VkPipelineShaderStageCreateInfo ShaderStageCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .pNext = &ModuleCreateInfo, .flags = 0, .stage = VK_SHADER_STAGE_FRAGMENT_BIT, .module = VK_NULL_HANDLE, // specified in pNext chain .pName = EntryPoint, .pSpecializationInfo = nullptr // :todo: create every specialization };
199 Объявляет — const VkDynamicState FragmentShaderDynamicStates[] = { VK_DYNAMIC_STATE_STENCIL_REFERENCE, VK_DYNAMIC_STATE_DEPTH_BOUNDS, VK_DYNAMIC_STATE_STENCIL_TEST_ENABLE, // ext1 VK_DYNAMIC_STATE_STENCIL_OP, // ext1 VK_DYNAMIC_STATE_DEPTH_COMPARE_OP, // ext1 VK_DYNAMIC_STATE_DEPTH_TEST_ENABLE, // ext1 VK_DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE, // ext1 VK_DYNAMIC_STATE_DEPTH_WRITE_ENABLE, // ext1 VK_DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT, // ext3 VK_DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT // ext3 };
212 Объявляет — const VkPipelineDynamicStateCreateInfo DynamicStateCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO, .pNext = nullptr, .flags = 0, .dynamicStateCount = UE_ARRAY_COUNT(FragmentShaderDynamicStates), .pDynamicStates = FragmentShaderDynamicStates };
221 Объявляет — VkPipelineMultisampleStateCreateInfo MultisampleStateCreateInfo;
222 Вызывает ZeroVulkanStruct(MultisampleStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO)
223 Объявляет — VkPipelineDepthStencilStateCreateInfo DepthStencilStateCreateInfo;
224 Вызывает ZeroVulkanStruct(DepthStencilStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO)
226 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = &LibraryInfo, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GVulkanGraphicPipelineLibraryLinkingMode == 1 ? VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT : 0) };
234 Объявляет — VkGraphicsPipelineCreateInfo GraphicsPipelineCreateInfo;
235 Вызывает ZeroVulkanStruct(GraphicsPipelineCreateInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
236 Записывает в GraphicsPipelineCreateInfo.sType значение VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
237 Записывает в GraphicsPipelineCreateInfo.pNext значение &Flags2CreateInfo
238 Записывает в GraphicsPipelineCreateInfo.flags значение 0
239 Записывает в GraphicsPipelineCreateInfo.stageCount значение 1
240 Записывает в GraphicsPipelineCreateInfo.pStages значение &ShaderStageCreateInfo
241 Записывает в GraphicsPipelineCreateInfo.pMultisampleState значение &MultisampleStateCreateInfo
242 Записывает в GraphicsPipelineCreateInfo.pDepthStencilState значение &DepthStencilStateCreateInfo
243 Записывает в GraphicsPipelineCreateInfo.layout значение Device->GetBindlessDescriptorManager()->GetPipelineLayout()
244 Записывает в GraphicsPipelineCreateInfo.pDynamicState значение &DynamicStateCreateInfo
246 Объявляет — VkPipeline PipelineLibrary = VK_NULL_HANDLE;
247 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), VK_NULL_HANDLE, 1, &GraphicsPipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &PipelineLibrary))
248 Возвращает PipelineLibrary
```

<a id="sym-1600263"></a>

## FVulkanShaderFactory::CreateShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 252 · function

```
ShaderType * FVulkanShaderFactory::CreateShader(TArrayView<const uint8> Code,FVulkanDevice * Device)
```

AST · строки 252–319

```
254 Операция — static_assert(ShaderType::StaticFrequency != SF_RayCallable && ShaderType::StaticFrequency != SF_RayGen && ShaderType::StaticFrequency != SF_RayHitGroup && ShaderType::StaticFrequency != SF_RayMiss);
256 Объявляет — const uint32 ShaderCodeLen = Code.Num();
257 Объявляет — const uint32 ShaderCodeCRC = FCrc::MemCrc32(Code.GetData(), Code.Num());
258 Объявляет — const uint64 ShaderKey = ((uint64)ShaderCodeLen | ((uint64)ShaderCodeCRC << 32));
260 Объявляет — ShaderType* RetShader = LookupShader<ShaderType>(ShaderKey);
262 Если (RetShader == nullptr)
265   Объявляет — FMemoryReaderView Ar(Code, true);
266   Объявляет — FVulkanShaderHeader CodeHeader;
267   Операция — Ar << CodeHeader
268   Объявляет — FShaderResourceTable SerializedSRT;
269   Операция — Ar << SerializedSRT
270   Объявляет — FVulkanShader::FSpirvContainer SpirvContainer;
271   Операция — Ar << SpirvContainer
274   Объявляет — FRWScopeLock ScopedLock(RWLock[ShaderType::StaticFrequency], SLT_Write);
275   Объявляет — FVulkanShader* const* FoundShaderPtr = ShaderMap[ShaderType::StaticFrequency].Find(ShaderKey);
276   Если (FoundShaderPtr)
278     Записывает в RetShader значение static_cast<ShaderType*>(*FoundShaderPtr)
280   Иначе
282     Записывает в RetShader значение new ShaderType(Device, MoveTemp(SerializedSRT), MoveTemp(CodeHeader), MoveTemp(SpirvContainer), ShaderKey)
284     Вызывает ShaderMap[ShaderType::StaticFrequency].Add(ShaderKey, RetShader)
286     Объявляет — FShaderCodeReader ShaderCode(Code);
287     Вызывает ReadShaderOptionalData(ShaderCode, RetShader)
289     Если (FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(GMaxRHIShaderPlatform))
291       Вызывает RetShader->SetSpecializationConstants(RetShader->GetCodeHeader().SpecializationConstantData.Values.Num() > 0)
292       Вызывает RetShader->SetSpecializationExclusions(RetShader->GetCodeHeader().SpecializationConstantData.GetExclusionMap())
295     Если (Device->SupportsShaderObjects())
297       Вызывает Device->GetShaderObjectManager()->CreateShaderObject(*RetShader)
299     Иначе
299       Если (Device->SupportsGraphicPipelineLibraries())
301         Если (std::is_same_v<ShaderType, FVulkanVertexShader>)
303           Записывает в RetShader->PipelineLibrary значение CreatePreRasterShaderLibrary(Device, RetShader, VK_SHADER_STAGE_VERTEX_BIT)
305         Если (std::is_same_v<ShaderType, FVulkanMeshShader>)
307           Записывает в RetShader->PipelineLibrary значение CreatePreRasterShaderLibrary(Device, RetShader, VK_SHADER_STAGE_MESH_BIT_EXT)
309         Если (std::is_same_v<ShaderType, FVulkanPixelShader>)
311           Записывает в RetShader->PipelineLibrary значение CreatePixelShaderLibrary(Device, RetShader)
318 Возвращает RetShader
```

<a id="sym-1600264"></a>

## FVulkanShaderFactory::CreateRayTracingShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 322 · function

```
FVulkanRayTracingShader * FVulkanShaderFactory::CreateRayTracingShader(TArrayView<const uint8> Code,FVulkanDevice * Device)
```

AST · строки 322–401

```
324 Операция — static_assert(ShaderFrequency == SF_RayCallable || ShaderFrequency == SF_RayGen || ShaderFrequency == SF_RayHitGroup || ShaderFrequency == SF_RayMiss);
326 Объявляет — auto LookupRayTracingShader = [this](uint64 ShaderKey) { FVulkanRayTracingShader* RTShader = nullptr; if (ShaderKey) { FRWScopeLock ScopedLock(RWLock[ShaderFrequency], SLT_ReadOnly); FVulkanShader* const* FoundShaderPtr = ShaderMap[ShaderFrequency].Find(ShaderKey); if (FoundShaderPtr) { RTShader = static_cast<FVulkanRayTracingShader*>(*FoundShaderPtr); } } return RTShader; };
341 Объявляет — const uint32 ShaderCodeLen = Code.Num();
342 Объявляет — const uint32 ShaderCodeCRC = FCrc::MemCrc32(Code.GetData(), Code.Num());
343 Объявляет — const uint64 ShaderKey = ((uint64)ShaderCodeLen | ((uint64)ShaderCodeCRC << 32));
345 Объявляет — FVulkanRayTracingShader* RetShader = LookupRayTracingShader(ShaderKey);
347 Если (RetShader == nullptr)
350   Объявляет — FMemoryReaderView Ar(Code, true);
351   Объявляет — FVulkanShaderHeader CodeHeader;
352   Операция — Ar << CodeHeader
353   Объявляет — FShaderResourceTable SerializedSRT;
354   Операция — Ar << SerializedSRT
355   Объявляет — FVulkanShader::FSpirvContainer SpirvContainer;
356   Операция — Ar << SpirvContainer
358   Объявляет — const bool bIsHitGroup = (ShaderFrequency == SF_RayHitGroup);
359   Объявляет — FVulkanShader::FSpirvContainer AnyHitSpirvContainer;
360   Объявляет — FVulkanShader::FSpirvContainer IntersectionSpirvContainer;
361   Если (bIsHitGroup)
363     Если (CodeHeader.RayGroupAnyHit == FVulkanShaderHeader::ERayHitGroupEntrypoint::SeparateBlob)
365       Операция — Ar << AnyHitSpirvContainer
367     Если (CodeHeader.RayGroupIntersection == FVulkanShaderHeader::ERayHitGroupEntrypoint::SeparateBlob)
369       Операция — Ar << IntersectionSpirvContainer
374   Объявляет — FRWScopeLock ScopedLock(RWLock[ShaderFrequency], SLT_Write);
375   Объявляет — FVulkanShader* const* FoundShaderPtr = ShaderMap[ShaderFrequency].Find(ShaderKey);
376   Если (FoundShaderPtr)
378     Записывает в RetShader значение static_cast<FVulkanRayTracingShader*>(*FoundShaderPtr)
380   Иначе
382     Записывает в RetShader значение new FVulkanRayTracingShader(Device, ShaderFrequency, MoveTemp(SerializedSRT), MoveTemp(CodeHeader), MoveTemp(SpirvContainer), ShaderKey)
384     Если (bIsHitGroup)
386       Записывает в RetShader->AnyHitSpirvContainer значение MoveTemp(AnyHitSpirvContainer)
387       Записывает в RetShader->IntersectionSpirvContainer значение MoveTemp(IntersectionSpirvContainer)
389     Записывает в RetShader->RayTracingPayloadType значение RetShader->CodeHeader.RayTracingPayloadType
390     Записывает в RetShader->RayTracingPayloadSize значение RetShader->CodeHeader.RayTracingPayloadSize
392     Вызывает ShaderMap[ShaderFrequency].Add(ShaderKey, RetShader)
394     Объявляет — FShaderCodeReader ShaderCode(Code);
395     Вызывает ReadShaderOptionalData(ShaderCode, RetShader)
400 Возвращает RetShader
```

<a id="sym-1600265"></a>

## FVulkanShaderFactory::CreateRayTracingShader::__anonea28ad910102

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 327 · function

```
FVulkanShaderFactory::CreateRayTracingShader::__anonea28ad910102(uint64 ShaderKey)
```

Лямбда AST · строки 327–339

```
326 Захват лямбды — [this]
328 Объявляет — FVulkanRayTracingShader* RTShader = nullptr;
329 Если (ShaderKey)
331   Объявляет — FRWScopeLock ScopedLock(RWLock[ShaderFrequency], SLT_ReadOnly);
332   Объявляет — FVulkanShader* const* FoundShaderPtr = ShaderMap[ShaderFrequency].Find(ShaderKey);
333   Если (FoundShaderPtr)
335     Записывает в RTShader значение static_cast<FVulkanRayTracingShader*>(*FoundShaderPtr)
338 Возвращает RTShader
```

<a id="sym-1600266"></a>

## FVulkanShaderFactory::LookupGfxShaders

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 403 · function

```
void FVulkanShaderFactory::LookupGfxShaders(const uint64 InShaderKeys[ShaderStage::NumGraphicsStages],FVulkanShader * OutShaders[ShaderStage::NumGraphicsStages]) const
```

AST · строки 403–419

```
405 Цикл — for (int32 Idx = 0; Idx < ShaderStage::NumGraphicsStages; ++Idx)
407   Объявляет — uint64 ShaderKey = InShaderKeys[Idx];
408   Если (ShaderKey)
410     Объявляет — EShaderFrequency ShaderFrequency = ShaderStage::GetFrequencyForGfxStage((ShaderStage::EStage)Idx);
411     Объявляет — FRWScopeLock ScopedLock(RWLock[ShaderFrequency], SLT_ReadOnly);
412     Объявляет — FVulkanShader* const * FoundShaderPtr = ShaderMap[ShaderFrequency].Find(ShaderKey);
413     Если (FoundShaderPtr)
415       Записывает в OutShaders[Idx] значение *FoundShaderPtr
```

<a id="sym-1600267"></a>

## FVulkanShaderFactory::OnDeleteShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 421 · function

```
void FVulkanShaderFactory::OnDeleteShader(const FVulkanShader & Shader)
```

AST · строки 421–426

```
423 Объявляет — const uint64 ShaderKey = Shader.GetShaderKey();
424 Объявляет — FRWScopeLock ScopedLock(RWLock[Shader.Frequency], SLT_Write);
425 Вызывает ShaderMap[Shader.Frequency].Remove(ShaderKey)
```

<a id="sym-1600268"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 428 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanShader::FSpirvContainer & SpirvContainer)
```

Границы Ctags · строки 428–466

```
430 Объявляет — uint32 SpirvCodeSizeInBytes;
431 Операция — Ar << SpirvCodeSizeInBytes
432 Вызывает check(SpirvCodeSizeInBytes)
433 Вызывает check(Ar.IsLoading())
435 Объявляет — TArray<uint8>& SpirvCode = SpirvContainer.SpirvCode;
437 Если (!GVulkanCompressSPIRV)
439   Вызывает SpirvCode.Reserve(SpirvCodeSizeInBytes)
440   Вызывает SpirvCode.SetNumUninitialized(SpirvCodeSizeInBytes)
441   Вызывает Ar.Serialize(SpirvCode.GetData(), SpirvCodeSizeInBytes)
443 Иначе
445   Объявляет — const int32 CompressedUpperBound = FCompression::CompressMemoryBound(NAME_Oodle, SpirvCodeSizeInBytes);
446   Вызывает SpirvCode.Reserve(CompressedUpperBound)
447   Вызывает SpirvCode.SetNumUninitialized(CompressedUpperBound)
449   Объявляет — TArray<uint8> UncompressedSpirv;
450   Вызывает UncompressedSpirv.SetNumUninitialized(SpirvCodeSizeInBytes)
451   Вызывает Ar.Serialize(UncompressedSpirv.GetData(), SpirvCodeSizeInBytes)
453   Объявляет — int32 CompressedSizeBytes = CompressedUpperBound;
454   Если (FCompression::CompressMemory(NAME_Oodle, SpirvCode.GetData(), CompressedSizeBytes, UncompressedSpirv.GetData(), UncompressedSpirv.GetTypeSize() * UncompressedSpirv.Num(), ECompressionFlags::COMPRESS_BiasSpeed))
456     Записывает в SpirvContainer.UncompressedSizeBytes значение SpirvCodeSizeInBytes
457     Вызывает SpirvCode.SetNumUninitialized(CompressedSizeBytes)
459   Иначе
461     Записывает в SpirvCode значение MoveTemp(UncompressedSpirv)
465 Возвращает Ar
```

<a id="sym-1600269"></a>

## FVulkanShaderModule::~FVulkanShaderModule

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 470 · function

```
FVulkanShaderModule::~FVulkanShaderModule()
```

AST · строки 470–474

```
472 Вызывает DEC_DWORD_STAT(STAT_VulkanNumShaderModule)
473 Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::ShaderModule, ActualShaderModule)
```

<a id="sym-1600270"></a>

## FVulkanShader::GetSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 476 · function

```
FVulkanShader::FSpirvCode FVulkanShader::GetSpirvCode(const FSpirvContainer & Container)
```

AST · строки 476–492

```
478 Если (Container.IsCompressed())
480   Объявляет — TArray<uint32> UncompressedSpirv;
481   Объявляет — const size_t ElementSize = UncompressedSpirv.GetTypeSize();
482   Вызывает UncompressedSpirv.Reserve(Container.GetSizeBytes() / ElementSize)
483   Вызывает UncompressedSpirv.SetNumUninitialized(Container.GetSizeBytes() / ElementSize)
484   Вызывает FCompression::UncompressMemory(NAME_Oodle, UncompressedSpirv.GetData(), Container.GetSizeBytes(), Container.SpirvCode.GetData(), Container.SpirvCode.Num())
486   Возвращает FSpirvCode(MoveTemp(UncompressedSpirv))
488 Иначе
490   Возвращает FSpirvCode(TArrayView<uint32>((uint32*)Container.SpirvCode.GetData(), Container.SpirvCode.Num() / sizeof(uint32)))
```

<a id="sym-1600271"></a>

## FVulkanShader::FVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 495 · function

```
FVulkanShader::FVulkanShader(FVulkanDevice * InDevice,EShaderFrequency InFrequency,FVulkanShaderHeader && InCodeHeader,FSpirvContainer && InSpirvContainer,uint64 InShaderKey,TArray<FUniformBufferStaticSlot> & InStaticSlots)
```

AST · строки 495–532

```
496 Инициализирует — : StaticSlots(InStaticSlots) , ShaderKey(InShaderKey) , CodeHeader(MoveTemp(InCodeHeader)) , Frequency(InFrequency) , SpirvContainer(MoveTemp(InSpirvContainer)) , Device(InDevice)
503 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanShaders)
504 Вызывает check(Device)
506 Вызывает checkf(SpirvContainer.GetSizeBytes() != 0, TEXT("Empty SPIR-V! %s"), *CodeHeader.DebugName)
508 Объявляет — const int32 NumGlobalPackedBuffer = (CodeHeader.PackedGlobalsSize > 0) ? 1 : 0;
509 Если (CodeHeader.UniformBufferInfos.Num() > NumGlobalPackedBuffer)
511   Вызывает StaticSlots.Reserve(CodeHeader.UniformBufferInfos.Num())
513   Перебор — for (const FVulkanShaderHeader::FUniformBufferInfo& UBInfo : CodeHeader.UniformBufferInfos)
515     Если (const FShaderParametersMetadata* Metadata = FindUniformBufferStructByLayoutHash(UBInfo.LayoutHash))
517       Вызывает StaticSlots.Add(Metadata->GetLayout().StaticSlot)
519     Иначе
521       Вызывает StaticSlots.Add(MAX_UNIFORM_BUFFER_STATIC_SLOTS)
526 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
528   Объявляет — ANSICHAR EntryPoint[24];
529   Вызывает GetEntryPoint(EntryPoint, 24)
530   Записывает в DebugEntryPoint значение EntryPoint
```

<a id="sym-1600272"></a>

## CreateShaderModule

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 534 · function

```
TRefCountPtr<FVulkanShaderModule> CreateShaderModule(FVulkanDevice * Device,FVulkanShader::FSpirvCode & SpirvCode)
```

AST · строки 534–566

```
536 Вызывает INC_DWORD_STAT(STAT_VulkanNumShaderModule)
538 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
539   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanShaderModuleTime)
542 Объявляет — const TArrayView<uint32> Spirv = SpirvCode.GetCodeView();
543 Объявляет — VkShaderModule ShaderModule;
544 Объявляет — VkShaderModuleCreateInfo ModuleCreateInfo;
545 Вызывает ZeroVulkanStruct(ModuleCreateInfo, VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO)
548 Записывает в ModuleCreateInfo.codeSize значение Spirv.Num() * sizeof(uint32)
549 Записывает в ModuleCreateInfo.pCode значение Spirv.GetData()
551 Ветка препроцессора — #if VULKAN_SUPPORTS_VALIDATION_CACHE
552   Объявляет — VkShaderModuleValidationCacheCreateInfoEXT ValidationInfo;
553   Если (Device->GetOptionalExtensions().HasEXTValidationCache)
555     Вызывает ZeroVulkanStruct(ValidationInfo, VK_STRUCTURE_TYPE_SHADER_MODULE_VALIDATION_CACHE_CREATE_INFO_EXT)
556     Записывает в ValidationInfo.validationCache значение Device->GetValidationCache()
557     Записывает в ModuleCreateInfo.pNext значение &ValidationInfo
561 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateShaderModule(Device->GetHandle(), &ModuleCreateInfo, VULKAN_CPU_ALLOCATOR, &ShaderModule))
563 Объявляет — TRefCountPtr<FVulkanShaderModule> ReturnPtr = TRefCountPtr<FVulkanShaderModule>(new FVulkanShaderModule(Device, ShaderModule));
565 Возвращает ReturnPtr
```

<a id="sym-1600273"></a>

## FVulkanShader::PatchSpirvInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 572 · function

```
FVulkanShader::FSpirvCode FVulkanShader::PatchSpirvInputAttachments(FVulkanShader::FSpirvCode & SpirvCode)
```

AST · строки 572–645

```
574 Объявляет — TArrayView<uint32> InSpirv = SpirvCode.GetCodeView();
575 Объявляет — const uint32 kHeaderLength = 5;
576 Объявляет — const uint32 kOpTypeImage = 25;
577 Объявляет — const uint32 kDimSubpassData = 6;
578 Объявляет — const uint32 kOpImageRead = 98;
579 Объявляет — const uint32 kOpLoad = 61;
580 Объявляет — const uint32 kOpConstant = 43;
581 Объявляет — const uint32 kOpTypeInt = 21;
583 Объявляет — const uint32 Len = InSpirv.Num();
585 Если (Len < kHeaderLength)
587   Возвращает SpirvCode
590 Объявляет — TArray<uint32> OutSpirv;
591 Вызывает OutSpirv.Reserve(Len + 2)
593 Вызывает OutSpirv.Append(&InSpirv[0], kHeaderLength)
595 Объявляет — uint32 IntegerType = 0;
596 Объявляет — uint32 Constant0 = 0;
597 Объявляет — TArray<uint32, TInlineAllocator<4>> SubpassDataImages;
599 Цикл — for (uint32 Pos = kHeaderLength; Pos < Len;)
601   Объявляет — uint32* SpirvData = &InSpirv[Pos];
602   Объявляет — const uint32 InstLen = SpirvData[0] >> 16;
603   Объявляет — const uint32 Opcode = SpirvData[0] & 0x0000ffffu;
604   Объявляет — bool bSkip = false;
606   Если (Opcode == kOpTypeInt && SpirvData[3] == 1)
609     Записывает в IntegerType значение SpirvData[1]
611   Иначе
611     Если (Opcode == kOpConstant && SpirvData[1] == IntegerType && SpirvData[3] == 0)
614       Записывает в Constant0 значение SpirvData[2]
616     Иначе
616       Если (Opcode == kOpTypeImage && SpirvData[3] == kDimSubpassData)
618         Записывает в SpirvData[6] значение 1
619         Вызывает SubpassDataImages.Add(SpirvData[1])
621       Иначе
621         Если (Opcode == kOpLoad && SubpassDataImages.Contains(SpirvData[1]))
624           Вызывает SubpassDataImages.Add(SpirvData[2])
626         Иначе
626           Если (Opcode == kOpImageRead && SubpassDataImages.Contains(SpirvData[3]))
629             Вызывает check(Constant0 != 0)
631             Вызывает OutSpirv.Add((7u << 16) | kOpImageRead)
632             Вызывает OutSpirv.Append(&SpirvData[1], 4)
633             Вызывает OutSpirv.Add(0x40)
634             Вызывает OutSpirv.Add(Constant0)
635             Записывает в bSkip значение true
638   Если (!bSkip)
640     Вызывает OutSpirv.Append(&SpirvData[0], InstLen)
642   Обновляет Pos операцией += с InstLen
644 Возвращает FVulkanShader::FSpirvCode(MoveTemp(OutSpirv))
```

<a id="sym-1600274"></a>

## FVulkanShader::NeedsSpirvInputAttachmentPatching

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 647 · function

```
bool FVulkanShader::NeedsSpirvInputAttachmentPatching(const FGfxPipelineDesc & Desc) const
```

AST · строки 647–650

```
649 Возвращает (Desc.RasterizationSamples > 1 && CodeHeader.InputAttachmentsMask != 0)
```

<a id="sym-1600275"></a>

## FVulkanShader::CreateHandle

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 652 · function

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::CreateHandle(const FGfxPipelineDesc & Desc,const FVulkanLayout * Layout,uint32 LayoutHash)
```

AST · строки 652–660

```
654 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
655 Объявляет — FSpirvCode Spirv = GetPatchedSpirvCode(Desc, Layout);
657 Объявляет — TRefCountPtr<FVulkanShaderModule> Module = CreateShaderModule(Device, Spirv);
658 Вызывает ShaderModules.Add(LayoutHash, Module)
659 Возвращает Module
```

<a id="sym-1600276"></a>

## FVulkanShader::GetPatchedSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 662 · function

```
FVulkanShader::FSpirvCode FVulkanShader::GetPatchedSpirvCode(const FGfxPipelineDesc & Desc,const FVulkanLayout * Layout)
```

AST · строки 662–672

```
664 Объявляет — FSpirvCode Spirv = GetSpirvCode();
666 Если (NeedsSpirvInputAttachmentPatching(Desc))
668   Записывает в Spirv значение PatchSpirvInputAttachments(Spirv)
671 Возвращает Spirv
```

<a id="sym-1600277"></a>

## FVulkanShader::GetOrCreateHandle

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 675 · function

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::GetOrCreateHandle()
```

AST · строки 675–696

```
677 Вызывает check(Device->SupportsBindless())
678 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
680 Объявляет — const uint32 MainModuleIndex = 0;
681 Объявляет — TRefCountPtr<FVulkanShaderModule>* Found = ShaderModules.Find(MainModuleIndex);
682 Если (Found)
684   Возвращает *Found
687 Объявляет — FSpirvCode Spirv = GetSpirvCode();
689 Объявляет — TRefCountPtr<FVulkanShaderModule> Module = CreateShaderModule(Device, Spirv);
690 Вызывает ShaderModules.Add(MainModuleIndex, Module)
691 Если (!CodeHeader.DebugName.IsEmpty())
693   Вызывает VULKAN_SET_DEBUG_NAME((*Device), VK_OBJECT_TYPE_SHADER_MODULE, Module->GetVkShaderModule(), TEXT("%s : (FVulkanShader*)0x%p"), *CodeHeader.DebugName, this)
695 Возвращает Module
```

<a id="sym-1600278"></a>

## FVulkanRayTracingShader::GetOrCreateHandle

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 698 · function

```
TRefCountPtr<FVulkanShaderModule> FVulkanRayTracingShader::GetOrCreateHandle(uint32 ModuleIdentifier)
```

AST · строки 698–764

```
700 Вызывает check(Device->SupportsBindless())
702 Объявляет — const bool bIsAnyHitModuleIdentifier = (ModuleIdentifier == AnyHitModuleIdentifier);
703 Объявляет — const bool bIsIntersectionModuleIdentifier = (ModuleIdentifier == IntersectionModuleIdentifier);
706 Если ((bIsAnyHitModuleIdentifier && (GetCodeHeader().RayGroupAnyHit == FVulkanShaderHeader::ERayHitGroupEntrypoint::CommonBlob)) || (bIsIntersectionModuleIdentifier && (GetCodeHeader().RayGroupIntersection == FVulkanShaderHeader::ERayHitGroupEntrypoint::CommonBlob)))
709   Возвращает GetOrCreateHandle(MainModuleIdentifier)
712 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
714 Объявляет — TRefCountPtr<FVulkanShaderModule>* Found = ShaderModules.Find(ModuleIdentifier);
715 Если (Found)
717   Возвращает *Found
720 Объявляет — auto CreateHitGroupHandle = [&](const FSpirvContainer& Container) { FSpirvCode Spirv = GetSpirvCode(Container); TRefCountPtr<FVulkanShaderModule> Module = CreateShaderModule(Device, Spirv); ShaderModules.Add(ModuleIdentifier, Module); return Module; };
728 Объявляет — TRefCountPtr<FVulkanShaderModule> Module;
729 Если (bIsAnyHitModuleIdentifier)
731   Вызывает check(GetFrequency() == SF_RayHitGroup)
732   Если (GetCodeHeader().RayGroupAnyHit == FVulkanShaderHeader::ERayHitGroupEntrypoint::SeparateBlob)
734     Записывает в Module значение CreateHitGroupHandle(AnyHitSpirvContainer)
736   Иначе
738     Возвращает TRefCountPtr<FVulkanShaderModule>()
741 Иначе
741   Если (bIsIntersectionModuleIdentifier)
743     Вызывает check(GetFrequency() == SF_RayHitGroup)
744     Если (GetCodeHeader().RayGroupIntersection == FVulkanShaderHeader::ERayHitGroupEntrypoint::SeparateBlob)
746       Записывает в Module значение CreateHitGroupHandle(IntersectionSpirvContainer)
748     Иначе
750       Возвращает TRefCountPtr<FVulkanShaderModule>()
753   Иначе
755     Записывает в Module значение CreateHitGroupHandle(SpirvContainer)
758 Если (!CodeHeader.DebugName.IsEmpty())
760   Вызывает VULKAN_SET_DEBUG_NAME((*Device), VK_OBJECT_TYPE_SHADER_MODULE, Module->GetVkShaderModule(), TEXT("%s : (FVulkanShader*)0x%p"), *CodeHeader.DebugName, this)
763 Возвращает Module
```

<a id="sym-1600279"></a>

## FVulkanRayTracingShader::GetOrCreateHandle::__anonea28ad910202

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 721 · function

```
FVulkanRayTracingShader::GetOrCreateHandle::__anonea28ad910202(const FSpirvContainer& Container)
```

Лямбда AST · строки 721–726

```
720 Захват лямбды — [&]
722 Объявляет — FSpirvCode Spirv = GetSpirvCode(Container);
723 Объявляет — TRefCountPtr<FVulkanShaderModule> Module = CreateShaderModule(Device, Spirv);
724 Вызывает ShaderModules.Add(ModuleIdentifier, Module)
725 Возвращает Module
```

<a id="sym-1600280"></a>

## FVulkanShader::CreateHandle

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 767 · function

```
TRefCountPtr<FVulkanShaderModule> FVulkanShader::CreateHandle(const FVulkanLayout * Layout,uint32 LayoutHash)
```

AST · строки 767–779

```
769 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
770 Объявляет — FSpirvCode Spirv = GetSpirvCode();
772 Объявляет — TRefCountPtr<FVulkanShaderModule> Module = CreateShaderModule(Device, Spirv);
773 Вызывает ShaderModules.Add(LayoutHash, Module)
774 Если (!CodeHeader.DebugName.IsEmpty())
776   Вызывает VULKAN_SET_DEBUG_NAME((*Device), VK_OBJECT_TYPE_SHADER_MODULE, Module->GetVkShaderModule(), TEXT("%s : (FVulkanShader*)0x%p"), *CodeHeader.DebugName, this)
778 Возвращает Module
```

<a id="sym-1600281"></a>

## FVulkanShader::~FVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 781 · function

```
FVulkanShader::~FVulkanShader()
```

AST · строки 781–818

```
783 Вызывает PurgeShaderModules()
784 Вызывает Device->GetShaderFactory().OnDeleteShader(*this)
786 Если (AsyncCompileTask.IsValid() && !AsyncCompileTask->IsComplete())
788   Вызывает AsyncCompileTask->Wait()
791 Если (ShaderObject)
793   Вызывает Device->GetDeferredDeletionQueue().EnqueueFunc([Handle=ShaderObject](FVulkanDevice& Device) { VulkanRHI::vkDestroyShaderEXT(Device.GetHandle(), Handle, VULKAN_CPU_ALLOCATOR); })
797   Записывает в ShaderObject значение VK_NULL_HANDLE
800 Если (PipelineLibrary)
802   Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Pipeline, PipelineLibrary)
803   Записывает в PipelineLibrary значение VK_NULL_HANDLE
805   Если (Frequency == SF_Vertex)
807     Вызывает DEC_DWORD_STAT(STAT_VulkanNumVSLibs)
809   Иначе
809     Если (Frequency == SF_Mesh)
811       Вызывает DEC_DWORD_STAT(STAT_VulkanNumMSLibs)
813     Иначе
813       Если (Frequency == SF_Pixel)
815         Вызывает DEC_DWORD_STAT(STAT_VulkanNumPSLibs)
```

<a id="sym-1600282"></a>

## FVulkanShader::~FVulkanShader::__anonea28ad910302

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 794 · function

```
FVulkanShader::~FVulkanShader::__anonea28ad910302(FVulkanDevice& Device)
```

Лямбда AST · строки 794–796

```
793 Захват лямбды — [Handle=ShaderObject]
795 Вызывает VulkanRHI::vkDestroyShaderEXT(Device.GetHandle(), Handle, VULKAN_CPU_ALLOCATOR)
```

<a id="sym-1600283"></a>

## FVulkanShader::PurgeShaderModules

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 820 · function

```
void FVulkanShader::PurgeShaderModules()
```

AST · строки 820–824

```
822 Объявляет — FScopeLock Lock(&VulkanShaderModulesMapCS);
823 Вызывает ShaderModules.Empty(0)
```

<a id="sym-1600284"></a>

## FVulkanDynamicRHI::RHICreateVertexShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 826 · function

```
FVertexShaderRHIRef FVulkanDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 826–829

```
828 Возвращает Device->GetShaderFactory().CreateShader<FVulkanVertexShader>(CreateShaderDesc.Code, Device)
```

<a id="sym-1600285"></a>

## FVulkanDynamicRHI::RHICreatePixelShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 831 · function

```
FPixelShaderRHIRef FVulkanDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 831–834

```
833 Возвращает Device->GetShaderFactory().CreateShader<FVulkanPixelShader>(CreateShaderDesc.Code, Device)
```

<a id="sym-1600286"></a>

## FVulkanDynamicRHI::RHICreateMeshShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 836 · function

```
FMeshShaderRHIRef FVulkanDynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 836–839

```
838 Возвращает Device->GetShaderFactory().CreateShader<FVulkanMeshShader>(CreateShaderDesc.Code, Device)
```

<a id="sym-1600287"></a>

## FVulkanDynamicRHI::RHICreateAmplificationShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 841 · function

```
FAmplificationShaderRHIRef FVulkanDynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 841–844

```
843 Возвращает Device->GetShaderFactory().CreateShader<FVulkanTaskShader>(CreateShaderDesc.Code, Device)
```

<a id="sym-1600288"></a>

## FVulkanDynamicRHI::RHICreateGeometryShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 846 · function

```
FGeometryShaderRHIRef FVulkanDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 846–849

```
848 Возвращает Device->GetShaderFactory().CreateShader<FVulkanGeometryShader>(CreateShaderDesc.Code, Device)
```

<a id="sym-1600289"></a>

## FVulkanDynamicRHI::RHICreateComputeShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 851 · function

```
FComputeShaderRHIRef FVulkanDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 851–854

```
853 Возвращает Device->GetShaderFactory().CreateShader<FVulkanComputeShader>(CreateShaderDesc.Code, Device)
```

<a id="sym-1600290"></a>

## FVulkanDynamicRHI::RHICreateRayTracingShader

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 856 · function

```
FRayTracingShaderRHIRef FVulkanDynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

AST · строки 856–876

```
858 Выбор ветви — switch (ShaderFrequency)
860   Ветка EShaderFrequency::SF_RayGen
861     Возвращает Device->GetShaderFactory().CreateRayTracingShader<SF_RayGen>(CreateShaderDesc.Code, Device)
863   Ветка EShaderFrequency::SF_RayMiss
864     Возвращает Device->GetShaderFactory().CreateRayTracingShader<SF_RayMiss>(CreateShaderDesc.Code, Device)
866   Ветка EShaderFrequency::SF_RayCallable
867     Возвращает Device->GetShaderFactory().CreateRayTracingShader<SF_RayCallable>(CreateShaderDesc.Code, Device)
869   Ветка EShaderFrequency::SF_RayHitGroup
870     Возвращает Device->GetShaderFactory().CreateRayTracingShader<SF_RayHitGroup>(CreateShaderDesc.Code, Device)
872   Ветка default
873     Вызывает check(false)
874     Возвращает nullptr
```

<a id="sym-1600291"></a>

## FVulkanBoundShaderState::FVulkanBoundShaderState

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 878 · function

```
FVulkanBoundShaderState::FVulkanBoundShaderState(FRHIVertexDeclaration * InVertexDeclarationRHI,FRHIVertexShader * InVertexShaderRHI,FRHIPixelShader * InPixelShaderRHI,FRHIGeometryShader * InGeometryShaderRHI)
```

AST · строки 878–883

```
880 Инициализирует — : CacheLink(InVertexDeclarationRHI, InVertexShaderRHI, InPixelShaderRHI, InGeometryShaderRHI, this)
882 Вызывает CacheLink.AddToCache()
```

<a id="sym-1600292"></a>

## FVulkanBoundShaderState::~FVulkanBoundShaderState

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 885 · function

```
FVulkanBoundShaderState::~FVulkanBoundShaderState()
```

Передаёт управление CacheLink.RemoveFromCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 885–888

```
887 Вызывает CacheLink.RemoveFromCache()
```

<a id="sym-1600293"></a>

## FVulkanDynamicRHI::RHICreateBoundShaderState

Source/Runtime/VulkanRHI/Private/VulkanShaders.cpp, строка 890 · function

```
FBoundShaderStateRHIRef FVulkanDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclarationRHI,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

AST · строки 890–911

```
897 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanShaders)
898 Объявляет — FBoundShaderStateRHIRef CachedBoundShaderState = GetCachedBoundShaderState_Threadsafe( VertexDeclarationRHI, VertexShaderRHI, PixelShaderRHI, GeometryShaderRHI );
904 Если (CachedBoundShaderState.GetReference())
907   Возвращает CachedBoundShaderState
910 Возвращает new FVulkanBoundShaderState(VertexDeclarationRHI, VertexShaderRHI, PixelShaderRHI, GeometryShaderRHI)
```

<a id="sym-1600294"></a>

## TranslateMipFilterMode

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 16 · function

```
VkSamplerMipmapMode TranslateMipFilterMode(ESamplerFilter InFilter)
```

AST · строки 16–31

```
18 Выбор ветви — switch (InFilter)
20   Ветка SF_Point
20     Возвращает VK_SAMPLER_MIPMAP_MODE_NEAREST
21   Ветка SF_Bilinear
21     Возвращает VK_SAMPLER_MIPMAP_MODE_NEAREST
22   Ветка SF_Trilinear
22     Возвращает VK_SAMPLER_MIPMAP_MODE_LINEAR
23   Ветка SF_AnisotropicPoint
23     Возвращает VK_SAMPLER_MIPMAP_MODE_NEAREST
24   Ветка SF_AnisotropicLinear
24     Возвращает VK_SAMPLER_MIPMAP_MODE_LINEAR
25   Ветка default
26     Выходит из ближайшего цикла или switch — break;
29 Вызывает checkf(0, TEXT("Unknown Mip ESamplerFilter %d"), (uint32)InFilter)
30 Возвращает VK_SAMPLER_MIPMAP_MODE_MAX_ENUM
```

<a id="sym-1600295"></a>

## TranslateMinMagFilterMode

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 33 · function

```
VkFilter TranslateMinMagFilterMode(ESamplerFilter InFilter)
```

AST · строки 33–48

```
35 Выбор ветви — switch (InFilter)
37   Ветка SF_Point
37     Возвращает VK_FILTER_NEAREST
38   Ветка SF_Bilinear
38     Возвращает VK_FILTER_LINEAR
39   Ветка SF_Trilinear
39     Возвращает VK_FILTER_LINEAR
40   Ветка SF_AnisotropicPoint
41   Ветка SF_AnisotropicLinear
41     Возвращает VK_FILTER_LINEAR
42   Ветка default
43     Выходит из ближайшего цикла или switch — break;
46 Вызывает checkf(0, TEXT("Unknown ESamplerFilter %d"), (uint32)InFilter)
47 Возвращает VK_FILTER_MAX_ENUM
```

<a id="sym-1600296"></a>

## TranslateWrapMode

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 50 · function

```
VkSamplerAddressMode TranslateWrapMode(ESamplerAddressMode InAddressMode)
```

AST · строки 50–64

```
52 Выбор ветви — switch (InAddressMode)
54   Ветка AM_Wrap
54     Возвращает VK_SAMPLER_ADDRESS_MODE_REPEAT
55   Ветка AM_Clamp
55     Возвращает VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE
56   Ветка AM_Mirror
56     Возвращает VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT
57   Ветка AM_Border
57     Возвращает VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER
58   Ветка default
59     Выходит из ближайшего цикла или switch — break;
62 Вызывает checkf(0, TEXT("Unknown Wrap ESamplerAddressMode %d"), (uint32)InAddressMode)
63 Возвращает VK_SAMPLER_ADDRESS_MODE_MAX_ENUM
```

<a id="sym-1600297"></a>

## TranslateSamplerCompareFunction

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 66 · function

```
VkCompareOp TranslateSamplerCompareFunction(ESamplerCompareFunction InSamplerComparisonFunction)
```

AST · строки 66–78

```
68 Выбор ветви — switch (InSamplerComparisonFunction)
70   Ветка SCF_Less
70     Возвращает VK_COMPARE_OP_LESS
71   Ветка SCF_Never
71     Возвращает VK_COMPARE_OP_NEVER
72   Ветка default
73     Выходит из ближайшего цикла или switch — break;
74 Операция — ;
76 Вызывает checkf(0, TEXT("Unknown ESamplerCompareFunction %d"), (uint32)InSamplerComparisonFunction)
77 Возвращает VK_COMPARE_OP_MAX_ENUM
```

<a id="sym-1600298"></a>

## BlendOpToVulkan

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 80 · function

```
VkBlendOp BlendOpToVulkan(EBlendOperation InOp)
```

AST · строки 80–95

```
82 Выбор ветви — switch (InOp)
84   Ветка BO_Add
84     Возвращает VK_BLEND_OP_ADD
85   Ветка BO_Subtract
85     Возвращает VK_BLEND_OP_SUBTRACT
86   Ветка BO_Min
86     Возвращает VK_BLEND_OP_MIN
87   Ветка BO_Max
87     Возвращает VK_BLEND_OP_MAX
88   Ветка BO_ReverseSubtract
88     Возвращает VK_BLEND_OP_REVERSE_SUBTRACT
89   Ветка default
90     Выходит из ближайшего цикла или switch — break;
93 Вызывает checkf(0, TEXT("Unknown EBlendOperation %d"), (uint32)InOp)
94 Возвращает VK_BLEND_OP_MAX_ENUM
```

<a id="sym-1600299"></a>

## BlendFactorToVulkan

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 97 · function

```
VkBlendFactor BlendFactorToVulkan(EBlendFactor InFactor)
```

AST · строки 97–123

```
99 Выбор ветви — switch (InFactor)
101   Ветка BF_Zero
101     Возвращает VK_BLEND_FACTOR_ZERO
102   Ветка BF_One
102     Возвращает VK_BLEND_FACTOR_ONE
103   Ветка BF_SourceColor
103     Возвращает VK_BLEND_FACTOR_SRC_COLOR
104   Ветка BF_InverseSourceColor
104     Возвращает VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR
105   Ветка BF_SourceAlpha
105     Возвращает VK_BLEND_FACTOR_SRC_ALPHA
106   Ветка BF_InverseSourceAlpha
106     Возвращает VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
107   Ветка BF_DestAlpha
107     Возвращает VK_BLEND_FACTOR_DST_ALPHA
108   Ветка BF_InverseDestAlpha
108     Возвращает VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA
109   Ветка BF_DestColor
109     Возвращает VK_BLEND_FACTOR_DST_COLOR
110   Ветка BF_InverseDestColor
110     Возвращает VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR
111   Ветка BF_ConstantBlendFactor
111     Возвращает VK_BLEND_FACTOR_CONSTANT_COLOR
112   Ветка BF_InverseConstantBlendFactor
112     Возвращает VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR
113   Ветка BF_Source1Color
113     Возвращает VK_BLEND_FACTOR_SRC1_COLOR
114   Ветка BF_InverseSource1Color
114     Возвращает VK_BLEND_FACTOR_ONE_MINUS_SRC1_COLOR
115   Ветка BF_Source1Alpha
115     Возвращает VK_BLEND_FACTOR_SRC1_ALPHA
116   Ветка BF_InverseSource1Alpha
116     Возвращает VK_BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA
117   Ветка default
118     Выходит из ближайшего цикла или switch — break;
121 Вызывает checkf(0, TEXT("Unknown EBlendFactor %d"), (uint32)InFactor)
122 Возвращает VK_BLEND_FACTOR_MAX_ENUM
```

<a id="sym-1600300"></a>

## CompareOpToVulkan

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 125 · function

```
VkCompareOp CompareOpToVulkan(ECompareFunction InOp)
```

AST · строки 125–143

```
127 Выбор ветви — switch (InOp)
129   Ветка CF_Less
129     Возвращает VK_COMPARE_OP_LESS
130   Ветка CF_LessEqual
130     Возвращает VK_COMPARE_OP_LESS_OR_EQUAL
131   Ветка CF_Greater
131     Возвращает VK_COMPARE_OP_GREATER
132   Ветка CF_GreaterEqual
132     Возвращает VK_COMPARE_OP_GREATER_OR_EQUAL
133   Ветка CF_Equal
133     Возвращает VK_COMPARE_OP_EQUAL
134   Ветка CF_NotEqual
134     Возвращает VK_COMPARE_OP_NOT_EQUAL
135   Ветка CF_Never
135     Возвращает VK_COMPARE_OP_NEVER
136   Ветка CF_Always
136     Возвращает VK_COMPARE_OP_ALWAYS
137   Ветка default
138     Выходит из ближайшего цикла или switch — break;
141 Вызывает checkf(0, TEXT("Unknown ECompareFunction %d"), (uint32)InOp)
142 Возвращает VK_COMPARE_OP_MAX_ENUM
```

<a id="sym-1600301"></a>

## StencilOpToVulkan

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 145 · function

```
VkStencilOp StencilOpToVulkan(EStencilOp InOp)
```

AST · строки 145–165

```
147 Объявляет — VkStencilOp OutOp = VK_STENCIL_OP_MAX_ENUM;
149 Выбор ветви — switch (InOp)
151   Ветка SO_Keep
151     Возвращает VK_STENCIL_OP_KEEP
152   Ветка SO_Zero
152     Возвращает VK_STENCIL_OP_ZERO
153   Ветка SO_Replace
153     Возвращает VK_STENCIL_OP_REPLACE
154   Ветка SO_SaturatedIncrement
154     Возвращает VK_STENCIL_OP_INCREMENT_AND_CLAMP
155   Ветка SO_SaturatedDecrement
155     Возвращает VK_STENCIL_OP_DECREMENT_AND_CLAMP
156   Ветка SO_Invert
156     Возвращает VK_STENCIL_OP_INVERT
157   Ветка SO_Increment
157     Возвращает VK_STENCIL_OP_INCREMENT_AND_WRAP
158   Ветка SO_Decrement
158     Возвращает VK_STENCIL_OP_DECREMENT_AND_WRAP
159   Ветка default
160     Выходит из ближайшего цикла или switch — break;
163 Вызывает checkf(0, TEXT("Unknown EStencilOp %d"), (uint32)InOp)
164 Возвращает VK_STENCIL_OP_MAX_ENUM
```

<a id="sym-1600302"></a>

## RasterizerFillModeToVulkan

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 167 · function

```
VkPolygonMode RasterizerFillModeToVulkan(ERasterizerFillMode InFillMode)
```

AST · строки 167–180

```
169 Выбор ветви — switch (InFillMode)
171   Ветка FM_Point
171     Возвращает VK_POLYGON_MODE_POINT
172   Ветка FM_Wireframe
172     Возвращает VK_POLYGON_MODE_LINE
173   Ветка FM_Solid
173     Возвращает VK_POLYGON_MODE_FILL
174   Ветка default
175     Выходит из ближайшего цикла или switch — break;
178 Вызывает checkf(0, TEXT("Unknown ERasterizerFillMode %d"), (uint32)InFillMode)
179 Возвращает VK_POLYGON_MODE_MAX_ENUM
```

<a id="sym-1600303"></a>

## RasterizerCullModeToVulkan

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 182 · function

```
VkCullModeFlags RasterizerCullModeToVulkan(ERasterizerCullMode InCullMode)
```

AST · строки 182–194

```
184 Выбор ветви — switch (InCullMode)
186   Ветка CM_None
186     Возвращает VK_CULL_MODE_NONE
187   Ветка CM_CW
187     Возвращает VK_CULL_MODE_FRONT_BIT
188   Ветка CM_CCW
188     Возвращает VK_CULL_MODE_BACK_BIT
189   Ветка default
189     Выходит из ближайшего цикла или switch — break;
192 Вызывает checkf(0, TEXT("Unknown ERasterizerCullMode %d"), (uint32)InCullMode)
193 Возвращает VK_CULL_MODE_NONE
```

<a id="sym-1600304"></a>

## FVulkanSamplerState::SetupSamplerCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 197 · function

```
void FVulkanSamplerState::SetupSamplerCreateInfo(const FSamplerStateInitializerRHI & Initializer,FVulkanDevice & InDevice,VkSamplerCreateInfo & OutSamplerInfo)
```

AST · строки 197–222

```
199 Вызывает ZeroVulkanStruct(OutSamplerInfo, VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO)
201 Записывает в OutSamplerInfo.magFilter значение TranslateMinMagFilterMode(Initializer.Filter)
202 Записывает в OutSamplerInfo.minFilter значение TranslateMinMagFilterMode(Initializer.Filter)
203 Записывает в OutSamplerInfo.mipmapMode значение TranslateMipFilterMode(Initializer.Filter)
204 Записывает в OutSamplerInfo.addressModeU значение TranslateWrapMode(Initializer.AddressU)
205 Записывает в OutSamplerInfo.addressModeV значение TranslateWrapMode(Initializer.AddressV)
206 Записывает в OutSamplerInfo.addressModeW значение TranslateWrapMode(Initializer.AddressW)
208 Записывает в OutSamplerInfo.mipLodBias значение Initializer.MipBias
210 Записывает в OutSamplerInfo.maxAnisotropy значение 1.0f
211 Если (Initializer.Filter == SF_AnisotropicLinear || Initializer.Filter == SF_AnisotropicPoint)
213   Записывает в OutSamplerInfo.maxAnisotropy значение FMath::Clamp((float)ComputeAnisotropyRT(Initializer.MaxAnisotropy), 1.0f, InDevice.GetLimits().maxSamplerAnisotropy)
215 Записывает в OutSamplerInfo.anisotropyEnable значение OutSamplerInfo.maxAnisotropy > 1.0f
217 Записывает в OutSamplerInfo.compareEnable значение Initializer.SamplerComparisonFunction != SCF_Never ? VK_TRUE : VK_FALSE
218 Записывает в OutSamplerInfo.compareOp значение TranslateSamplerCompareFunction(Initializer.SamplerComparisonFunction)
219 Записывает в OutSamplerInfo.minLod значение Initializer.MinMipLevel
220 Записывает в OutSamplerInfo.maxLod значение Initializer.MaxMipLevel
221 Записывает в OutSamplerInfo.borderColor значение Initializer.BorderColor == 0 ? VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK : VK_BORDER_COLOR_FLOAT_OPAQUE_WHITE
```

<a id="sym-1600305"></a>

## FVulkanSamplerState::FVulkanSamplerState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 225 · function

```
FVulkanSamplerState::FVulkanSamplerState(const VkSamplerCreateInfo & InInfo,FVulkanDevice & InDevice,const bool bInIsImmutable)
```

AST · строки 225–254

```
226 Инициализирует — : Sampler(VK_NULL_HANDLE) , SamplerId(0) , BindlessHandle() , bIsImmutable(bInIsImmutable)
231 Объявляет — FVulkanBindlessDescriptorManager* BindlessDescriptorManager = InDevice.GetBindlessDescriptorManager();
232 Вызывает checkf(BindlessDescriptorManager, TEXT("SamplerState is being created before creation of the vulkan bindless manager."))
234 Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::Sampler)
236 Если (BindlessDescriptorManager->UseDescriptorHeaps())
238   Вызывает BindlessDescriptorManager->UpdateDescriptor(BindlessHandle, InInfo)
240 Иначе
242   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateSampler(InDevice.GetHandle(), &InInfo, VULKAN_CPU_ALLOCATOR, &Sampler))
244   Если (BindlessDescriptorManager->UseDescriptorBuffers())
246     Вызывает BindlessDescriptorManager->UpdateDescriptor(BindlessHandle, Sampler)
250 Если (UseVulkanDescriptorCache())
252   Записывает в SamplerId значение ++GVulkanSamplerHandleIdCounter
```

<a id="sym-1600306"></a>

## FVulkanRasterizerState::FVulkanRasterizerState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 256 · function

```
FVulkanRasterizerState::FVulkanRasterizerState(const FRasterizerStateInitializerRHI & InInitializer)
```

AST · строки 256–275

```
257 Инициализирует — : Initializer(InInitializer)
259 Вызывает FVulkanRasterizerState::ResetCreateInfo(RasterizerState)
264 Записывает в RasterizerState.polygonMode значение RasterizerFillModeToVulkan(Initializer.FillMode)
265 Записывает в RasterizerState.cullMode значение RasterizerCullModeToVulkan(Initializer.CullMode)
267 Записывает в RasterizerState.depthClampEnable значение InInitializer.DepthClipMode == ERasterizerDepthClipMode::DepthClamp ? VK_TRUE : VK_FALSE
268 Записывает в RasterizerState.depthBiasEnable значение Initializer.DepthBias != 0.0f ? VK_TRUE : VK_FALSE
271 Записывает в RasterizerState.depthBiasSlopeFactor значение Initializer.SlopeScaleDepthBias
272 Записывает в RasterizerState.depthBiasConstantFactor значение Initializer.DepthBias
```

<a id="sym-1600307"></a>

## FVulkanDepthStencilState::SetupCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 277 · function

```
void FVulkanDepthStencilState::SetupCreateInfo(const FGraphicsPipelineStateInitializer & GfxPSOInit,VkPipelineDepthStencilStateCreateInfo & OutDepthStencilState)
```

AST · строки 277–318

```
279 Вызывает ZeroVulkanStruct(OutDepthStencilState, VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO)
281 Записывает в OutDepthStencilState.depthTestEnable значение (Initializer.DepthTest != CF_Always || Initializer.bEnableDepthWrite) ? VK_TRUE : VK_FALSE
282 Записывает в OutDepthStencilState.depthCompareOp значение CompareOpToVulkan(Initializer.DepthTest)
283 Записывает в OutDepthStencilState.depthWriteEnable значение Initializer.bEnableDepthWrite ? VK_TRUE : VK_FALSE
287 Записывает в OutDepthStencilState.depthBoundsTestEnable значение GfxPSOInit.bDepthBounds
288 Записывает в OutDepthStencilState.minDepthBounds значение 0.0f
289 Записывает в OutDepthStencilState.maxDepthBounds значение 1.0f
292 Записывает в OutDepthStencilState.stencilTestEnable значение (Initializer.bEnableFrontFaceStencil || Initializer.bEnableBackFaceStencil) ? VK_TRUE : VK_FALSE
295 Записывает в OutDepthStencilState.back.failOp значение StencilOpToVulkan(Initializer.FrontFaceStencilFailStencilOp)
296 Записывает в OutDepthStencilState.back.passOp значение StencilOpToVulkan(Initializer.FrontFacePassStencilOp)
297 Записывает в OutDepthStencilState.back.depthFailOp значение StencilOpToVulkan(Initializer.FrontFaceDepthFailStencilOp)
298 Записывает в OutDepthStencilState.back.compareOp значение CompareOpToVulkan(Initializer.FrontFaceStencilTest)
299 Записывает в OutDepthStencilState.back.compareMask значение Initializer.StencilReadMask
300 Записывает в OutDepthStencilState.back.writeMask значение Initializer.StencilWriteMask
301 Записывает в OutDepthStencilState.back.reference значение 0
303 Если (Initializer.bEnableBackFaceStencil)
306   Записывает в OutDepthStencilState.front.failOp значение StencilOpToVulkan(Initializer.BackFaceStencilFailStencilOp)
307   Записывает в OutDepthStencilState.front.passOp значение StencilOpToVulkan(Initializer.BackFacePassStencilOp)
308   Записывает в OutDepthStencilState.front.depthFailOp значение StencilOpToVulkan(Initializer.BackFaceDepthFailStencilOp)
309   Записывает в OutDepthStencilState.front.compareOp значение CompareOpToVulkan(Initializer.BackFaceStencilTest)
310   Записывает в OutDepthStencilState.front.compareMask значение Initializer.StencilReadMask
311   Записывает в OutDepthStencilState.front.writeMask значение Initializer.StencilWriteMask
312   Записывает в OutDepthStencilState.front.reference значение 0
314 Иначе
316   Записывает в OutDepthStencilState.front значение OutDepthStencilState.back
```

<a id="sym-1600308"></a>

## FVulkanBlendState::FVulkanBlendState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 320 · function

```
FVulkanBlendState::FVulkanBlendState(const FBlendStateInitializerRHI & InInitializer)
```

AST · строки 320–347

```
322 Записывает в Initializer значение InInitializer
323 Цикл — for (uint32 Index = 0; Index < MaxSimultaneousRenderTargets; ++Index)
325   Объявляет — const FBlendStateInitializerRHI::FRenderTarget& ColorTarget = Initializer.RenderTargets[Index];
326   Объявляет — VkPipelineColorBlendAttachmentState& BlendState = BlendStates[Index];
327   Вызывает FMemory::Memzero(BlendState)
329   Записывает в BlendState.colorBlendOp значение BlendOpToVulkan(ColorTarget.ColorBlendOp)
330   Записывает в BlendState.alphaBlendOp значение BlendOpToVulkan(ColorTarget.AlphaBlendOp)
332   Записывает в BlendState.dstColorBlendFactor значение BlendFactorToVulkan(ColorTarget.ColorDestBlend)
333   Записывает в BlendState.dstAlphaBlendFactor значение BlendFactorToVulkan(ColorTarget.AlphaDestBlend)
335   Записывает в BlendState.srcColorBlendFactor значение BlendFactorToVulkan(ColorTarget.ColorSrcBlend)
336   Записывает в BlendState.srcAlphaBlendFactor значение BlendFactorToVulkan(ColorTarget.AlphaSrcBlend)
338   Записывает в BlendState.blendEnable значение (ColorTarget.ColorBlendOp != BO_Add || ColorTarget.ColorDestBlend != BF_Zero || ColorTarget.ColorSrcBlend != BF_One || ColorTarget.AlphaBlendOp != BO_Add || ColorTarget.AlphaDestBlend != BF_Zero || ColorTarget.AlphaSrcBlend != BF_One) ? VK_TRUE : VK_FALSE
342   Записывает в BlendState.colorWriteMask значение (ColorTarget.ColorWriteMask & CW_RED) ? VK_COLOR_COMPONENT_R_BIT : 0
343   Обновляет BlendState.colorWriteMask операцией |= с (ColorTarget.ColorWriteMask & CW_GREEN) ? VK_COLOR_COMPONENT_G_BIT : 0
344   Обновляет BlendState.colorWriteMask операцией |= с (ColorTarget.ColorWriteMask & CW_BLUE) ? VK_COLOR_COMPONENT_B_BIT : 0
345   Обновляет BlendState.colorWriteMask операцией |= с (ColorTarget.ColorWriteMask & CW_ALPHA) ? VK_COLOR_COMPONENT_A_BIT : 0
```

<a id="sym-1600309"></a>

## FVulkanDynamicRHI::RHICreateSamplerState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 349 · function

```
FSamplerStateRHIRef FVulkanDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 349–369

```
351 Объявляет — VkSamplerCreateInfo SamplerInfo;
352 Вызывает FVulkanSamplerState::SetupSamplerCreateInfo(Initializer, *Device, SamplerInfo)
354 Объявляет — uint32 CRC = FCrc::MemCrc32(&SamplerInfo, sizeof(SamplerInfo));
357 Объявляет — FScopeLock ScopeLock(&GSamplerHashLock);
358 Объявляет — TMap<uint32, TRefCountPtr<FVulkanSamplerState>>& SamplerMap = Device->GetSamplerMap();
360 Если (TRefCountPtr<FVulkanSamplerState>* Found = SamplerMap.Find(CRC))
362   Возвращает FSamplerStateRHIRef(*Found)
365 Объявляет — TRefCountPtr<FVulkanSamplerState> New = new FVulkanSamplerState(SamplerInfo, *Device);
366 Вызывает SamplerMap.Add(CRC, New)
367 Возвращает FSamplerStateRHIRef(MoveTemp(New))
```

<a id="sym-1600310"></a>

## FVulkanDynamicRHI::RHICreateRasterizerState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 371 · function

```
FRasterizerStateRHIRef FVulkanDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 371–374

```
373 Возвращает new FVulkanRasterizerState(Initializer)
```

<a id="sym-1600311"></a>

## FVulkanDynamicRHI::RHICreateDepthStencilState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 377 · function

```
FDepthStencilStateRHIRef FVulkanDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 377–380

```
379 Возвращает new FVulkanDepthStencilState(Initializer)
```

<a id="sym-1600312"></a>

## FVulkanDynamicRHI::RHICreateBlendState

Source/Runtime/VulkanRHI/Private/VulkanState.cpp, строка 383 · function

```
FBlendStateRHIRef FVulkanDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 383–386

```
385 Возвращает new FVulkanBlendState(Initializer)
```

<a id="sym-1600313"></a>

## FVulkanSamplerState::FVulkanSamplerState

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 19 · prototype

```
FVulkanSamplerState::FVulkanSamplerState(const VkSamplerCreateInfo & InInfo,FVulkanDevice & InDevice,const bool bInIsImmutable=false)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600305)

<a id="sym-1600314"></a>

## FVulkanSamplerState::IsImmutable

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 21 · function

```
bool FVulkanSamplerState::IsImmutable() const
```

AST · строки 21–21

```
21 Возвращает bIsImmutable
```

<a id="sym-1600315"></a>

## FVulkanSamplerState::SetupSamplerCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 27 · prototype

```
void FVulkanSamplerState::SetupSamplerCreateInfo(const FSamplerStateInitializerRHI & Initializer,FVulkanDevice & InDevice,VkSamplerCreateInfo & OutSamplerInfo)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600304)

<a id="sym-1600316"></a>

## FVulkanSamplerState::GetBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 29 · function

```
FRHIDescriptorHandle FVulkanSamplerState::GetBindlessHandle() const
```

AST · строки 29–29

```
29 Возвращает BindlessHandle
```

<a id="sym-1600317"></a>

## FVulkanRasterizerState::FVulkanRasterizerState

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 38 · prototype

```
FVulkanRasterizerState::FVulkanRasterizerState(const FRasterizerStateInitializerRHI & InInitializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600306)

<a id="sym-1600318"></a>

## FVulkanRasterizerState::ResetCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 40 · function

```
void FVulkanRasterizerState::ResetCreateInfo(VkPipelineRasterizationStateCreateInfo & OutInfo)
```

AST · строки 40–45

```
42 Вызывает ZeroVulkanStruct(OutInfo, VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO)
43 Записывает в OutInfo.frontFace значение VK_FRONT_FACE_CLOCKWISE
44 Записывает в OutInfo.lineWidth значение 1.0f
```

<a id="sym-1600319"></a>

## FVulkanRasterizerState::GetInitializer

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 47 · function

```
bool FVulkanRasterizerState::GetInitializer(FRasterizerStateInitializerRHI & Out)
```

AST · строки 47–51

```
49 Записывает в Out значение Initializer
50 Возвращает true
```

<a id="sym-1600320"></a>

## FVulkanDepthStencilState::FVulkanDepthStencilState

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 60 · function

```
FVulkanDepthStencilState::FVulkanDepthStencilState(const FDepthStencilStateInitializerRHI & InInitializer)
```

Выполняет присваивание Initializer из InInitializer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Initializer значение InInitializer
```

<a id="sym-1600321"></a>

## FVulkanDepthStencilState::GetInitializer

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 65 · function

```
bool FVulkanDepthStencilState::GetInitializer(FDepthStencilStateInitializerRHI & Out)
```

AST · строки 65–69

```
67 Записывает в Out значение Initializer
68 Возвращает true
```

<a id="sym-1600322"></a>

## FVulkanDepthStencilState::SetupCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 71 · prototype

```
void FVulkanDepthStencilState::SetupCreateInfo(const FGraphicsPipelineStateInitializer & GfxPSOInit,VkPipelineDepthStencilStateCreateInfo & OutDepthStencilState)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600307)

<a id="sym-1600323"></a>

## FVulkanBlendState::FVulkanBlendState

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 79 · prototype

```
FVulkanBlendState::FVulkanBlendState(const FBlendStateInitializerRHI & InInitializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600308)

<a id="sym-1600324"></a>

## FVulkanBlendState::GetInitializer

Source/Runtime/VulkanRHI/Private/VulkanState.h, строка 81 · function

```
bool FVulkanBlendState::GetInitializer(FBlendStateInitializerRHI & Out)
```

AST · строки 81–85

```
83 Записывает в Out значение Initializer
84 Возвращает true
```

<a id="sym-1600325"></a>

## FVulkanSyncPoint::Wait

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 23 · function

```
void FVulkanSyncPoint::Wait() const
```

AST · строки 23–35

```
25 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event. Cannot wait for completion on the CPU."))
27 Если (!GraphEvent->IsComplete())
30   Вызывает SCOPED_NAMED_EVENT_TEXT("SyncPoint_Wait", FColor::Turquoise)
31   Вызывает FVulkanDynamicRHI::Get().ProcessInterruptQueueUntil(GraphEvent)
34 Вызывает check(GraphEvent->IsComplete())
```

<a id="sym-1600326"></a>

## FVulkanPayload::~FVulkanPayload

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 39 · function

```
FVulkanPayload::~FVulkanPayload()
```

AST · строки 39–45

```
41 Если (Fence)
43   Вызывает Fence->GetOwner().ReleaseFence(Fence)
```

<a id="sym-1600327"></a>

## FVulkanPayload::Merge

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 47 · function

```
void FVulkanPayload::Merge(FVulkanPayload & OtherPayload)
```

AST · строки 47–64

```
49 Вызывает check(OtherPayload.SignalSemaphores.Num() == 0)
50 Вызывает check(OtherPayload.WaitSemaphores.Num() == 0)
52 Цикл — for (int32 QueryPoolTypeIndex = 0; QueryPoolTypeIndex < OtherPayload.QueryPools.Num(); ++QueryPoolTypeIndex)
54   Вызывает QueryPools[QueryPoolTypeIndex].Append(MoveTemp(OtherPayload.QueryPools[QueryPoolTypeIndex]))
57 Вызывает DescriptorPoolSetContainers.Append(MoveTemp(OtherPayload.DescriptorPoolSetContainers))
59 Вызывает checkf(OtherPayload.CommandBuffers.IsEmpty() || (OtherPayload.CommandBuffers[0]->GetCommandBufferType() != EVulkanCommandBufferType::Primary), TEXT("Merging payloads should only be used on Secondary or Parallel command buffers."))
61 Вызывает CommandBuffers.Append(MoveTemp(OtherPayload.CommandBuffers))
63 Вызывает SyncPoints.Append(MoveTemp(OtherPayload.SyncPoints))
```

<a id="sym-1600328"></a>

## FVulkanThread::FVulkanThread

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 72 · function

```
FVulkanThread::FVulkanThread(TCHAR const * InName,EThreadPriority InPriority,FVulkanDynamicRHI * InRHI,FQueueFunc InFunc)
```

AST · строки 72–77

```
73 Инициализирует — : RHI(InRHI) , Event(FPlatformProcess::GetSynchEventFromPool(false)) , Func(InFunc) , Thread(FRunnableThread::Create(this, InName, 0, InPriority))
77 Пустое тело функции.
```

<a id="sym-1600329"></a>

## FVulkanThread::~FVulkanThread

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 79 · function

```
FVulkanThread::~FVulkanThread()
```

AST · строки 79–90

```
81 Записывает в bExit значение true
82 Вызывает Event->Trigger()
84 Вызывает Thread->WaitForCompletion()
85 Операция — delete Thread
86 Записывает в Thread значение nullptr
88 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
89 Записывает в Event значение nullptr
```

<a id="sym-1600330"></a>

## FVulkanThread::Kick

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 92 · function

```
void FVulkanThread::Kick() const
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Event->Trigger()
```

<a id="sym-1600331"></a>

## FVulkanThread::Join

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 97 · function

```
void FVulkanThread::Join() const
```

Передаёт управление Thread->WaitForCompletion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Thread->WaitForCompletion()
```

<a id="sym-1600332"></a>

## FVulkanThread::GetThreadID

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 102 · function

```
uint32 FVulkanThread::GetThreadID() const
```

Возвращает результат Thread->GetThreadID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Thread->GetThreadID()
```

<a id="sym-1600333"></a>

## FVulkanThread::Run

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 109 · function

```
uint32 FVulkanThread::Run()
```

AST с фрагментами · строки 109–122

```
111 Цикл с условием — while (!bExit)
114   Цикл с условием — while ((RHI->*Func)())
114     Операция — ;
116   Вызывает Event->Wait()
121 Возвращает 0
```

<a id="sym-1600334"></a>

## FVulkanDynamicRHI::InitializeSubmissionPipe

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 150 · function

```
void FVulkanDynamicRHI::InitializeSubmissionPipe()
```

AST · строки 150–183

```
152 Объявляет — const bool UseMultiThreading = FPlatformProcess::SupportsMultithreading() && FApp::ShouldUseThreadingForPerformance() && (FTaskGraphInterface::Get().GetNumWorkerThreads() > 6);
153 Объявляет — const bool UseTimelineSemaphores = GAllowTimelineSemaphores && Device->GetOptionalExtensions().HasKHRTimelineSemaphore;
154 Если (UseTimelineSemaphores && UseMultiThreading)
156   Если (CVarVulkanUseInterruptThread.GetValueOnAnyThread())
158     Записывает в CPUTimelineSemaphore значение new FVulkanSemaphore(*Device, EVulkanSemaphoreFlags::Timeline | EVulkanSemaphoreFlags::ImmediateDeletion, CPUTimelineSemaphoreValue++)
159     Записывает в InterruptThread значение new FVulkanThread(TEXT("RHIInterruptThread"), TPri_Highest, this, &FVulkanDynamicRHI::WaitAndProcessInterruptQueue)
162   Если (CVarVulkanUseSubmissionThread.GetValueOnAnyThread())
164     Записывает в SubmissionThread значение new FVulkanThread(TEXT("RHISubmissionThread"), TPri_Highest, this, &FVulkanDynamicRHI::ProcessSubmissionQueue)
170 Объявляет — TArray<UE::RHI::GPUProfiler::FQueue> ProfilerQueues;
171 Объявляет — FVulkanPlatformCommandList* Payloads = new FVulkanPlatformCommandList;
172 Вызывает Payloads->Reserve((int32)EVulkanQueueType::Count)
173 Вызывает Device->ForEachQueue([&](FVulkanQueue& Queue) { ProfilerQueues.Add(Queue.GetProfilerQueue()); FVulkanPayload* Payload = Payloads->Emplace_GetRef(new FVulkanPayload(Queue)); Payload->Timing = CurrentTimingPerQueue.CreateNew(Queue); })
180 Вызывает UE::RHI::GPUProfiler::InitializeQueues(ProfilerQueues)
181 Вызывает PendingPayloadsForSubmission.Enqueue(Payloads)
```

<a id="sym-1600335"></a>

## FVulkanDynamicRHI::InitializeSubmissionPipe::__anon3f6837b30102

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 174 · function

```
FVulkanDynamicRHI::InitializeSubmissionPipe::__anon3f6837b30102(FVulkanQueue& Queue)
```

Лямбда AST · строки 174–178

```
173 Захват лямбды — [&]
175 Вызывает ProfilerQueues.Add(Queue.GetProfilerQueue())
176 Объявляет — FVulkanPayload* Payload = Payloads->Emplace_GetRef(new FVulkanPayload(Queue));
177 Записывает в Payload->Timing значение CurrentTimingPerQueue.CreateNew(Queue)
```

<a id="sym-1600336"></a>

## FVulkanDynamicRHI::ShutdownSubmissionPipe

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 185 · function

```
void FVulkanDynamicRHI::ShutdownSubmissionPipe()
```

AST · строки 185–210

```
187 Если (SubmissionThread)
189   Операция — delete SubmissionThread
190   Записывает в SubmissionThread значение nullptr
193 Если (InterruptThread)
195   Операция — delete InterruptThread
196   Записывает в InterruptThread значение nullptr
199 Если (EopTask)
201   Вызывает ProcessInterruptQueueUntil(EopTask)
202   Записывает в EopTask значение nullptr
205 Если (CPUTimelineSemaphore)
207   Операция — delete CPUTimelineSemaphore
208   Записывает в CPUTimelineSemaphore значение nullptr
```

<a id="sym-1600337"></a>

## FVulkanDynamicRHI::KickInterruptThread

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 212 · function

```
void FVulkanDynamicRHI::KickInterruptThread()
```

AST · строки 212–225

```
214 Если (InterruptThread)
216   Вызывает checkSlow(CPUTimelineSemaphore)
217   Объявляет — VkSemaphoreSignalInfo SignalInfo;
218   Вызывает ZeroVulkanStruct(SignalInfo, VK_STRUCTURE_TYPE_SEMAPHORE_SIGNAL_INFO)
219   Записывает в SignalInfo.semaphore значение CPUTimelineSemaphore->GetHandle()
220   Записывает в SignalInfo.value значение (uint64_t)CPUTimelineSemaphoreValue++
221   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkSignalSemaphoreKHR(Device->GetHandle(), &SignalInfo))
223   Вызывает InterruptThread->Kick()
```

<a id="sym-1600338"></a>

## FVulkanDynamicRHI::KickSubmissionThread

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 227 · function

```
void FVulkanDynamicRHI::KickSubmissionThread(bool bForce)
```

AST · строки 227–238

```
229 Если (SubmissionThread)
231   Вызывает SubmissionThread->Kick()
233 Иначе
233   Если (bForce || !Device->UseMinimalSubmits())
235     Объявляет — FScopeLock Lock(&SubmissionCS);
236     Цикл с условием — while (ProcessSubmissionQueue())
236     Операция — ;
```

<a id="sym-1600339"></a>

## FVulkanDynamicRHI::RHIFinalizeContexts

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 241 · function

```
FDynamicRHI::FRHIFinalizeContextsResult FVulkanDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 241–295

```
243 Объявляет — FRHIFinalizeContextsResult Result;
245 Если (Args.UploadContext)
247   Объявляет — FVulkanPlatformCommandList* PlatformCmdList = new FVulkanPlatformCommandList;
248   Записывает в Result.UploadCommandList значение PlatformCmdList
250   Объявляет — FVulkanUploadContext* UploadContext = ResourceCast(Args.UploadContext);
251   Вызывает UploadContext->Finalize(*PlatformCmdList)
253   Вызывает FVulkanUploadContext::Pool.Push(UploadContext)
256 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
258   Если (FVulkanCommandListContext* Context = static_cast<FVulkanCommandListContext*>(Args.Contexts[Pipeline]))
260     Если (FVulkanParallelRenderPassInfo* ParallelRPInfo = Context->GetParallelRenderPassInfo())
263       Если (Device->GetOptionalExtensions().HasKHRDynamicRendering)
265         Объявляет — FVulkanQueryPool* OptionalTimestampQueryPool = GRHIGlobals.SupportsTimestampRenderQueries ? Context->GetCurrentTimestampQueryPool() : nullptr;
269         Вызывает Context->GetCommandBuffer().EndDynamicRendering(OptionalTimestampQueryPool)
272       Объявляет — FScopeLock Lock(&GSecondaryPayloadsCS);
273       Вызывает Context->Finalize(ParallelRPInfo->SecondaryPayloads)
275     Иначе
277       Объявляет — FVulkanPlatformCommandList* PlatformCmdList = new FVulkanPlatformCommandList;
278       Записывает в Result.CommandLists[Pipeline] значение PlatformCmdList
280       Вызывает Context->Finalize(*PlatformCmdList)
283     Если (Context->IsImmediate())
287     Иначе
289       Операция — delete Context
294 Возвращает Result
```

<a id="sym-1600340"></a>

## FVulkanDynamicRHI::RHIGetParallelCommandContext

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 297 · function

```
IRHICommandContext * FVulkanDynamicRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

AST · строки 297–330

```
299 Объявляет — FVulkanParallelRenderPassInfo* VulkanParallelRenderPassInfo = static_cast<FVulkanParallelRenderPassInfo*>(ParallelRenderPass.RHIPlatformData);
300 Вызывает checkf(VulkanParallelRenderPassInfo, TEXT("Must begin parallel render pass on parent context before creating parallel contexts!"))
302 Объявляет — FVulkanCommandListContext* ParallelCommandContext = new FVulkanCommandListContext(*Device, VulkanParallelRenderPassInfo);
304 Записывает в ParallelCommandContext->RenderPassInfo значение ParallelRenderPass
306 Если (Device->GetOptionalExtensions().HasKHRDynamicRendering)
308   Вызывает check(VulkanParallelRenderPassInfo->DynamicRenderingInfo)
310   Объявляет — FVulkanQueryPool* OptionalTimestampQueryPool = GRHIGlobals.SupportsTimestampRenderQueries ? ParallelCommandContext->GetCurrentTimestampQueryPool() : nullptr;
314   Объявляет — const int32 ContextIndex = VulkanParallelRenderPassInfo->NumParallelContexts++;
315   Если (ContextIndex == 0)
319     Объявляет — VkRenderingInfo RenderingInfo = VulkanParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo;
320     Записывает в RenderingInfo.flags значение VK_RENDERING_SUSPENDING_BIT
321     Вызывает ParallelCommandContext->GetCommandBuffer().BeginDynamicRendering(RenderingInfo, OptionalTimestampQueryPool)
323   Иначе
325     Вызывает ParallelCommandContext->GetCommandBuffer().BeginDynamicRendering(VulkanParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo, OptionalTimestampQueryPool)
329 Возвращает ParallelCommandContext
```

<a id="sym-1600341"></a>

## FVulkanDynamicRHI::ProcessSubmissionQueue

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 332 · function

```
bool FVulkanDynamicRHI::ProcessSubmissionQueue()
```

AST · строки 332–378

```
334 Вызывает SCOPED_NAMED_EVENT_TEXT("ProcessSubmissionQueue", FColor::Orange)
337 Объявляет — FVulkanPlatformCommandList* PlatformCmdList = nullptr;
338 Цикл с условием — while (PendingPayloadsForSubmission.Dequeue(PlatformCmdList))
340   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
341     Объявляет — TSharedPtr<FRHIBreadcrumbAllocatorArray> BreadcrumbAllocators{};
342     Если (PlatformCmdList->BreadcrumbAllocators.Num())
344       Записывает в BreadcrumbAllocators значение MakeShared<FRHIBreadcrumbAllocatorArray>(MoveTemp(PlatformCmdList->BreadcrumbAllocators))
348   Перебор — for (FVulkanPayload* Payload : *PlatformCmdList)
350     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
351       Записывает в Payload->BreadcrumbRange значение PlatformCmdList->BreadcrumbRange
352       Если (BreadcrumbAllocators.IsValid())
354         Вызывает check(!Payload->BreadcrumbAllocators.IsValid())
355         Записывает в Payload->BreadcrumbAllocators значение BreadcrumbAllocators
359     Вызывает Payload->Queue.PendingSubmission.Enqueue(Payload)
362   Операция — delete PlatformCmdList
365 Объявляет — bool bProgress = false;
366 Вызывает Device->ForEachQueue([&bProgress, &SignaledSemaphores=SignaledSemaphores](FVulkanQueue& Queue) { bProgress |= Queue.SubmitQueuedPayloads(SignaledSemaphores) > 0; })
372 Если (InterruptThread)
374   Вызывает KickInterruptThread()
377 Возвращает bProgress
```

<a id="sym-1600342"></a>

## FVulkanDynamicRHI::ProcessSubmissionQueue::__anon3f6837b30202

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 367 · function

```
FVulkanDynamicRHI::ProcessSubmissionQueue::__anon3f6837b30202(FVulkanQueue& Queue)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&bProgress, &SignaledSemaphores=SignaledSemaphores]
368 Обновляет bProgress операцией |= с Queue.SubmitQueuedPayloads(SignaledSemaphores) > 0
```

<a id="sym-1600343"></a>

## FVulkanDynamicRHI::WaitAndProcessInterruptQueue

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 380 · function

```
bool FVulkanDynamicRHI::WaitAndProcessInterruptQueue()
```

AST · строки 380–474

```
382 Вызывает SCOPED_NAMED_EVENT_TEXT("WaitAndProcessInterruptQueue", FColor::Orange)
384 Объявляет — bool bProgress = false;
388 Объявляет — const int32 NumQueues = (int32)EVulkanQueueType::Count;
392 Объявляет — FVulkanPayload* NextPayloads[NumQueues];
393 Объявляет — uint32 NumSyncs = 0;
394 Вызывает Device->ForEachQueue([&NumSyncs, &NextPayloads, &bProgress](FVulkanQueue& Queue) { // Clear any existing completed payloads bProgress |= (Queue.ProcessInterruptQueue(0) > 0); // Get the next payload to wait on if (FVulkanPayload* Payload = Queue.PendingInterrupt.Peek()) { NextPayloads[NumSyncs++] = Payload; } })
406 Если (NumSyncs)
408   Объявляет — const uint64 Timeout = 10ULL * 1000 * 1000;
411   Если (NextPayloads[0]->Fence)
413     Объявляет — FVulkanFence* Fences[NumQueues];
414     Объявляет — int32 NumFences = 0;
415     Цикл — for (uint32 Index = 0; Index < NumSyncs; ++Index)
417       Объявляет — FVulkanFence* Fence = NextPayloads[Index]->Fence;
418       Вызывает checkf(Fence, TEXT("Payloads should all use the same types of syncs!"))
419       Если (!Fence->IsSignaled())
421         Записывает в Fences[NumFences++] значение Fence
426     Если (NumFences == NumSyncs)
428       Вызывает Device->GetFenceManager().WaitForAnyFence(MakeArrayView<FVulkanFence*>(Fences, NumFences), Timeout)
431   Иначе
433     Объявляет — const int32 NumSemas = NumQueues + 1;
434     Объявляет — VkSemaphore Semaphores[NumSemas];
435     Объявляет — uint64_t Values[NumSemas];
436     Объявляет — uint32 NumWaits = 0;
437     Цикл — for (uint32 Index = 0; Index < NumSyncs; ++Index)
439       Если (NextPayloads[Index]->TimelineSemaphoreValue > 0)
441         Записывает в Semaphores[NumWaits] значение NextPayloads[Index]->Queue.GetTimelineSemaphore()->GetHandle()
442         Записывает в Values[NumWaits] значение (uint64_t)NextPayloads[Index]->TimelineSemaphoreValue
443         Операция — NumWaits++
445       Иначе
447         Вызывает checkf(NextPayloads[Index]->CommandBuffers.Num() == 0, TEXT("TimelineSemaphoreValue should only be 0 on unused queues."))
451     Если (CPUTimelineSemaphore)
453       Записывает в Semaphores[NumWaits] значение CPUTimelineSemaphore->GetHandle()
454       Записывает в Values[NumWaits] значение (uint64_t)(CPUTimelineSemaphoreValue)
455       Операция — NumWaits++
458     Объявляет — VkSemaphoreWaitInfo WaitInfo;
459     Вызывает ZeroVulkanStruct(WaitInfo, VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO)
460     Записывает в WaitInfo.flags значение VK_SEMAPHORE_WAIT_ANY_BIT
461     Записывает в WaitInfo.semaphoreCount значение NumWaits
462     Записывает в WaitInfo.pSemaphores значение Semaphores
463     Записывает в WaitInfo.pValues значение Values
464     Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkWaitSemaphoresKHR(Device->GetHandle(), &WaitInfo, (uint64_t)Timeout))
469   Записывает в bProgress значение true
473 Возвращает bProgress || ProcessInterruptQueue()
```

<a id="sym-1600344"></a>

## FVulkanDynamicRHI::WaitAndProcessInterruptQueue::__anon3f6837b30302

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 395 · function

```
FVulkanDynamicRHI::WaitAndProcessInterruptQueue::__anon3f6837b30302(FVulkanQueue& Queue)
```

Лямбда AST · строки 395–404

```
394 Захват лямбды — [&NumSyncs, &NextPayloads, &bProgress]
397 Обновляет bProgress операцией |= с (Queue.ProcessInterruptQueue(0) > 0)
400 Если (FVulkanPayload* Payload = Queue.PendingInterrupt.Peek())
402   Записывает в NextPayloads[NumSyncs++] значение Payload
```

<a id="sym-1600345"></a>

## FVulkanDynamicRHI::ProcessInterruptQueue

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 476 · function

```
bool FVulkanDynamicRHI::ProcessInterruptQueue()
```

AST · строки 476–492

```
478 Вызывает SCOPED_NAMED_EVENT_TEXT("ProcessInterruptQueue", FColor::Magenta)
480 Объявляет — bool bProgress = false;
481 Вызывает Device->ForEachQueue([&bProgress](FVulkanQueue& Queue) { bProgress |= Queue.ProcessInterruptQueue(0) > 0; })
486 Если (GGPUCrashDetected.load())
488   Вызывает TerminateOnGPUCrash(TEXT("ProcessInterruptQueue"))
491 Возвращает bProgress
```

<a id="sym-1600346"></a>

## FVulkanDynamicRHI::ProcessInterruptQueue::__anon3f6837b30402

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 482 · function

```
FVulkanDynamicRHI::ProcessInterruptQueue::__anon3f6837b30402(FVulkanQueue& Queue)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [&bProgress]
483 Обновляет bProgress операцией |= с Queue.ProcessInterruptQueue(0) > 0
```

<a id="sym-1600347"></a>

## FVulkanDynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 494 · function

```
void FVulkanDynamicRHI::ProcessInterruptQueueUntil(FVulkanSyncPointRef SyncPoint)
```

AST · строки 494–498

```
496 Вызывает checkf(SyncPoint.IsValid(), TEXT("Waiting on invalid sync point."))
497 Вызывает ProcessInterruptQueueUntil(SyncPoint->GetGraphEvent())
```

<a id="sym-1600348"></a>

## FVulkanDynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 500 · function

```
void FVulkanDynamicRHI::ProcessInterruptQueueUntil(FGraphEvent * GraphEvent)
```

AST · строки 500–551

```
502 Если (InterruptThread)
504   Если (GraphEvent && !GraphEvent->IsComplete())
506     Вызывает GraphEvent->Wait()
509 Иначе
509   Если (GraphEvent)
511     Если (Device->UseMinimalSubmits())
513       Вызывает KickSubmissionThread(true)
517     Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle IdleScope;
520     Цикл с условием — while (!GraphEvent->IsComplete())
522       Если (InterruptCS.TryLock())
524         Объявляет — TGuardValue<uint32> Guard(InterruptThreadID, FPlatformTLS::GetCurrentThreadId());
525         Вызывает WaitAndProcessInterruptQueue()
526         Вызывает InterruptCS.Unlock()
528       Иначе
531         Вызывает FPlatformProcess::SleepNoStats(0)
535   Иначе
538     Объявляет — bool bProgress;
539     Тело цикла — do
541       Записывает в bProgress значение false
542       Если (InterruptCS.TryLock())
544         Объявляет — TGuardValue<uint32> Guard(InterruptThreadID, FPlatformTLS::GetCurrentThreadId());
545         Записывает в bProgress значение ProcessInterruptQueue()
546         Вызывает InterruptCS.Unlock()
539     Условие продолжения — (bProgress)
```

<a id="sym-1600349"></a>

## FVulkanDynamicRHI::RHISubmitCommandLists

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 553 · function

```
void FVulkanDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 553–564

```
555 Перебор — for (IRHIPlatformCommandList* CommandList : Args.CommandLists)
557   Объявляет — FVulkanPlatformCommandList* PlatformCmdList = ResourceCast(CommandList);
558   Вызывает PendingPayloadsForSubmission.Enqueue(PlatformCmdList)
561 Вызывает KickSubmissionThread()
563 Вызывает ProcessInterruptQueueUntil(nullptr)
```

<a id="sym-1600350"></a>

## FVulkanDynamicRHI::EnqueueEndOfPipeTask

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 566 · function

```
void FVulkanDynamicRHI::EnqueueEndOfPipeTask(TUniqueFunction<void ()> TaskFunc,TUniqueFunction<void (FVulkanPayload &)> ModifyPayloadCallback)
```

AST · строки 566–603

```
568 Объявляет — FGraphEventArray Prereqs;
569 Вызывает Prereqs.Reserve((int32)EVulkanQueueType::Count + 1)
570 Если (EopTask.IsValid())
572   Вызывает Prereqs.Add(EopTask)
575 Объявляет — FVulkanPlatformCommandList* Payloads = new FVulkanPlatformCommandList;
576 Вызывает Payloads->Reserve((int32)EVulkanQueueType::Count)
578 Вызывает Device->ForEachQueue([&](FVulkanQueue& Queue) { FVulkanPayload* Payload = new FVulkanPayload(Queue); FVulkanSyncPointRef SyncPoint = FVulkanSyncPoint::Create(EVulkanSyncPointType::GPUAndCPU, TEXT("VulkanEndOfPipeTask")); Payload->SyncPoints.Add(SyncPoint); Prereqs.Add(SyncPoint->GetGraphEvent()); if (ModifyPayloadCallback) { ModifyPayloadCallback(*Payload); } Payloads->Add(Payload); })
594 Вызывает PendingPayloadsForSubmission.Enqueue(Payloads)
596 Вызывает KickSubmissionThread()
598 Записывает в EopTask значение FFunctionGraphTask::CreateAndDispatchWhenReady( MoveTemp(TaskFunc), QUICK_USE_CYCLE_STAT(FExecuteRHIThreadTask, STATGROUP_TaskGraphTasks), &Prereqs )
```

<a id="sym-1600351"></a>

## FVulkanDynamicRHI::EnqueueEndOfPipeTask::__anon3f6837b30502

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 579 · function

```
FVulkanDynamicRHI::EnqueueEndOfPipeTask::__anon3f6837b30502(FVulkanQueue& Queue)
```

Лямбда AST · строки 579–592

```
578 Захват лямбды — [&]
580 Объявляет — FVulkanPayload* Payload = new FVulkanPayload(Queue);
582 Объявляет — FVulkanSyncPointRef SyncPoint = FVulkanSyncPoint::Create(EVulkanSyncPointType::GPUAndCPU, TEXT("VulkanEndOfPipeTask"));
583 Вызывает Payload->SyncPoints.Add(SyncPoint)
584 Вызывает Prereqs.Add(SyncPoint->GetGraphEvent())
586 Если (ModifyPayloadCallback)
588   Вызывает ModifyPayloadCallback(*Payload)
591 Вызывает Payloads->Add(Payload)
```

<a id="sym-1600352"></a>

## FVulkanDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 606 · function

```
void FVulkanDynamicRHI::RHIBlockUntilGPUIdle()
```

AST · строки 606–635

```
608 Объявляет — TArray<FVulkanSyncPointRef, TInlineAllocator<(int32)EVulkanQueueType::Count>> EndOfQueueEvent;
612 Объявляет — FVulkanPlatformCommandList* Payloads = new FVulkanPlatformCommandList;
613 Вызывает Payloads->Reserve((int32)EVulkanQueueType::Count)
615 Вызывает Device->ForEachQueue([&EndOfQueueEvent, &Payloads](FVulkanQueue& Queue) { FVulkanPayload* Payload = new FVulkanPayload(Queue); FVulkanSyncPointRef SyncPoint = FVulkanSyncPoint::Create(EVulkanSyncPointType::GPUAndCPU, TEXT("BlockUntilGPUIdle")); Payload->SyncPoints.Add(SyncPoint); Payloads->Add(Payload); EndOfQueueEvent.Add(SyncPoint); })
625 Вызывает PendingPayloadsForSubmission.Enqueue(Payloads)
628 Вызывает KickSubmissionThread()
631 Перебор — for (FVulkanSyncPointRef& Event : EndOfQueueEvent)
633   Вызывает ProcessInterruptQueueUntil(Event)
```

<a id="sym-1600353"></a>

## FVulkanDynamicRHI::RHIBlockUntilGPUIdle::__anon3f6837b30602

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 616 · function

```
FVulkanDynamicRHI::RHIBlockUntilGPUIdle::__anon3f6837b30602(FVulkanQueue& Queue)
```

Лямбда AST · строки 616–623

```
615 Захват лямбды — [&EndOfQueueEvent, &Payloads]
617 Объявляет — FVulkanPayload* Payload = new FVulkanPayload(Queue);
618 Объявляет — FVulkanSyncPointRef SyncPoint = FVulkanSyncPoint::Create(EVulkanSyncPointType::GPUAndCPU, TEXT("BlockUntilGPUIdle"));
619 Вызывает Payload->SyncPoints.Add(SyncPoint)
620 Вызывает Payloads->Add(Payload)
622 Вызывает EndOfQueueEvent.Add(SyncPoint)
```

<a id="sym-1600354"></a>

## FVulkanDynamicRHI::CompletePayload

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 639 · function

```
void FVulkanDynamicRHI::CompletePayload(FVulkanPayload * Payload)
```

AST · строки 639–857

```
641 Перебор — for (FVulkanCommandBuffer* CommandBuffer : Payload->CommandBuffers)
643   Вызывает CommandBuffer->Reset()
646 Перебор — for (FVulkanDescriptorPoolSetContainer* DescriptorPoolSetContainer : Payload->DescriptorPoolSetContainers)
648   Вызывает Device->GetDescriptorPoolsManager().ReleasePoolSet(*DescriptorPoolSetContainer)
651 Операция — struct FQueryResult { uint64 Result; uint64 Availability; }
657 Объявляет — static TArray<FQueryResult> TempResults;
660 Объявляет — static bool bBypassTiming = false;
661 Объявляет — static uint64 ReferenceCPUTimestamp = 0;
662 Объявляет — static uint64 ReferenceGPUTimestamp = 0;
664 Перебор — for (TArray<FVulkanQueryPool*>& QueryPoolArray : Payload->QueryPools)
666   Перебор — for (FVulkanQueryPool* QueryPool : QueryPoolArray)
668     Если (QueryPool->CurrentQueryCount == 0)
670       Вызывает Device->ReleaseQueryPool(QueryPool)
671       Переходит к следующей итерации — continue;
675     Если (TempResults.Num() < (int32)QueryPool->GetMaxQueries())
677       Вызывает TempResults.SetNumZeroed(QueryPool->GetMaxQueries())
683     Объявляет — VkResult Result = VK_SUCCESS;
684     Цикл с условием — while (Result >= VK_SUCCESS)
686       Объявляет — const VkQueryResultFlags QueryFlags = VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WITH_AVAILABILITY_BIT;
687       Записывает в Result значение VulkanRHI::vkGetQueryPoolResults( Device->GetHandle(), QueryPool->GetHandle(), 0, QueryPool->CurrentQueryCount * QueryPool->QueryStride, TempResults.Num() * TempResults.GetTypeSize(), (uint64_t*)TempResults.GetData(), sizeof(FQueryResult), QueryFlags)
697       Если (Result == VK_SUCCESS)
699         Выходит из ближайшего цикла или switch — break;
701       Иначе
701         Если (GGPUCrashDetected.load())
705           Вызывает TerminateOnGPUCrash(TEXT("CompletePayload"))
707         Иначе
709           Вызывает FPlatformProcess::SleepNoStats(0.005f)
710           Вызывает VERIFYVULKANRESULT_EXPANDED(Result)
722     Объявляет — const bool bUseMaxValue = QueryPool->GetPoolType() == EVulkanQueryPoolType::Timestamp;
724     Цикл — for (uint32 QueryIndex = 0; QueryIndex < QueryPool->CurrentQueryCount; ++QueryIndex)
726       Объявляет — uint64* ResultPtr = QueryPool->QueryResults[QueryIndex];
727       Если (!ResultPtr)
729         Переходит к следующей итерации — continue;
732       Объявляет — uint64 QueryResult = 0;
733       Цикл — for (uint32 ViewIndex = 0; ViewIndex < QueryPool->QueryStride; ++ViewIndex)
735         Объявляет — uint32 ResultIndex = QueryIndex * QueryPool->QueryStride + ViewIndex;
736         Если (TempResults[ResultIndex].Availability)
738           Если (bUseMaxValue)
740             Записывает в QueryResult значение FMath::Max(QueryResult, TempResults[ResultIndex].Result)
742           Иначе
744             Обновляет QueryResult операцией += с TempResults[ResultIndex].Result
747         Иначе
749           Вызывает UE_LOGF(LogVulkanRHI, Warning, "Could not read back query: [PoolType=%d, Index=%d, View=%d]", (int32)QueryPool->GetPoolType(), QueryIndex, ViewIndex)
753       Если (QueryPool->GetPoolType() == EVulkanQueryPoolType::Timestamp)
756         Вызывает checkSlow(Payload->Queue.Timing)
757         Объявляет — const FVulkanTiming* CurrentTiming = Payload->Queue.Timing;
759         Объявляет — uint64 CPUCalibrationTimestamp = CurrentTiming->CPUTimestamp;
760         Объявляет — uint64 GPUCalibrationTimestamp = CurrentTiming->GPUTimestamp;
763         Если (bBypassTiming || (QueryResult < GPUCalibrationTimestamp) || (GPUCalibrationTimestamp == 0))
765           Если (!bBypassTiming)
767             Объявляет — static bool bWarnOnce = false;
768             Если (!bWarnOnce)
770               Записывает в bWarnOnce значение true
771               Вызывает UE_LOGF(LogVulkanRHI, Warning, "GPU timestamp can't be moved to CPU timeline.  " "Calibration data is invalid (Curr=%lld  Cal=%lld)!  " "CPU and GPU profiling data will not line up!", QueryResult, GPUCalibrationTimestamp)
776             Объявляет — const uint64 CurrentTimestamp = FPlatformTime::Cycles64();
778             Записывает в ReferenceCPUTimestamp значение ((CPUCalibrationTimestamp != 0) && (CPUCalibrationTimestamp < CurrentTimestamp)) ? CPUCalibrationTimestamp : CurrentTimestamp
782             Записывает в ReferenceGPUTimestamp значение QueryResult
783             Записывает в bBypassTiming значение true
786           Записывает в CPUCalibrationTimestamp значение ReferenceCPUTimestamp
787           Записывает в GPUCalibrationTimestamp значение ReferenceGPUTimestamp
790           Записывает в QueryResult значение FMath::Max(QueryResult, GPUCalibrationTimestamp)
793         Объявляет — const uint64 GPUDelta = QueryResult - GPUCalibrationTimestamp;
794         Объявляет — const uint64 CPUDelta = (GPUDelta * CurrentTiming->CPUFrequency) / CurrentTiming->GPUFrequency;
796         Записывает в (*ResultPtr) значение CPUCalibrationTimestamp + CPUDelta
798       Иначе
800         Записывает в (*ResultPtr) значение QueryResult
804     Вызывает QueryPool->QueryRefs.Empty(QueryPool->GetMaxQueries())
805     Вызывает Device->ReleaseQueryPool(QueryPool)
807   Вызывает QueryPoolArray.Reset()
810 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
813   Если (Device->GetOptionalExtensions().HasNVDiagnosticCheckpoints && Payload->Queue.GetDiagnosticBuffer() && Payload->Queue.GetDiagnosticBuffer()->ExtendedBreadcrumbAllocators.Num())
817     Объявляет — FVulkanDiagnosticBuffer& DiagnosticBuffer = *Payload->Queue.GetDiagnosticBuffer();
819     Если (Payload->BreadcrumbAllocators.IsValid())
821       Перебор — for (TSharedRef<FRHIBreadcrumbAllocator>& Allocator : *Payload->BreadcrumbAllocators)
823         Вызывает DiagnosticBuffer.ExtendedBreadcrumbAllocators[DiagnosticBuffer.CurrentExtendedIndex].AddUnique(&Allocator.Get())
827     Если (Payload->EndFrameEvent.IsSet())
829       Записывает в DiagnosticBuffer.CurrentExtendedIndex значение (DiagnosticBuffer.CurrentExtendedIndex + 1) % DiagnosticBuffer.ExtendedBreadcrumbAllocators.Num()
830       Вызывает DiagnosticBuffer.ExtendedBreadcrumbAllocators[DiagnosticBuffer.CurrentExtendedIndex].Reset()
835 Если (!Payload->EventStream.IsEmpty())
837   Вызывает check(Payload->Queue.Timing)
838   Вызывает Payload->Queue.Timing->EventStream.Append(MoveTemp(Payload->EventStream))
841 Если (Payload->Timing.IsSet())
844   Записывает в Payload->Queue.Timing значение Payload->Timing.GetValue()
847   Записывает в bBypassTiming значение false
848   Записывает в ReferenceCPUTimestamp значение 0
849   Записывает в ReferenceGPUTimestamp значение 0
852 Перебор — for (FVulkanSyncPointRef& SyncPoint : Payload->SyncPoints)
854   Вызывает SyncPoint->GetGraphEvent()->DispatchSubsequents()
856 Вызывает Payload->SyncPoints.Empty()
```

<a id="sym-1600355"></a>

## FVulkanPayload::PreExecute

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 859 · function

```
void FVulkanPayload::PreExecute()
```

AST · строки 859–865

```
861 Если (PreExecuteCallback)
863   Вызывает PreExecuteCallback(Queue.GetHandle())
```

<a id="sym-1600356"></a>

## FVulkanDynamicRHI::RHIRunOnQueue

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 867 · function

```
void FVulkanDynamicRHI::RHIRunOnQueue(EVulkanRHIRunOnQueueType QueueType,TFunction<void (VkQueue)> && CodeToRun,bool bWaitForSubmission)
```

AST · строки 867–907

```
869 Объявляет — FGraphEventRef SubmissionEvent;
871 Объявляет — FVulkanQueue* Queue = nullptr;
872 Выбор ветви — switch (QueueType)
874   Ветка EVulkanRHIRunOnQueueType::Graphics
875     Записывает в Queue значение Device->GetQueue(EVulkanQueueType::Graphics)
876     Выходит из ближайшего цикла или switch — break;
877   Ветка EVulkanRHIRunOnQueueType::Transfer
878     Записывает в Queue значение Device->GetQueue(EVulkanQueueType::Transfer)
879     Выходит из ближайшего цикла или switch — break;
880   Ветка default
881     Вызывает checkf(false, TEXT("Unknown EVulkanRHIRunOnQueueType, skipping call."))
882     Завершает вызов без значения
885 Объявляет — FVulkanPlatformCommandList* Payloads = new FVulkanPlatformCommandList;
886 Объявляет — FVulkanPayload* Payload = new FVulkanPayload(*Queue);
887 Вызывает Payloads->Add(Payload)
889 Записывает в Payload->PreExecuteCallback значение MoveTemp(CodeToRun)
891 Если (bWaitForSubmission)
893   Записывает в SubmissionEvent значение FGraphEvent::CreateGraphEvent()
894   Вызывает Payload->SubmissionEvents.Add(SubmissionEvent)
897 Вызывает PendingPayloadsForSubmission.Enqueue(Payloads)
898 Вызывает KickSubmissionThread(bWaitForSubmission)
901 Вызывает ProcessInterruptQueueUntil(nullptr)
903 Если (SubmissionEvent && !SubmissionEvent->IsComplete())
905   Вызывает SubmissionEvent->Wait()
```

<a id="sym-1600357"></a>

## FVulkanDynamicRHI::ProcessInterruptQueueOnGPUCrash

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 909 · function

```
void FVulkanDynamicRHI::ProcessInterruptQueueOnGPUCrash()
```

AST · строки 909–935

```
912 Вызывает GGPUCrashDetected.store(true)
914 Если (InterruptThread)
918   Вызывает InterruptThread->Kick()
921   Вызывает InterruptThread->Join()
923 Иначе
927   Объявляет — FScopeLock Lock(&InterruptCS);
928   Объявляет — TGuardValue<uint32> Guard(InterruptThreadID, FPlatformTLS::GetCurrentThreadId());
930   Цикл с условием — while (true)
932     Вызывает ProcessInterruptQueue()
```

<a id="sym-1600358"></a>

## FVulkanDynamicRHI::IsInInterruptThread

Source/Runtime/VulkanRHI/Private/VulkanSubmission.cpp, строка 937 · function

```
bool FVulkanDynamicRHI::IsInInterruptThread() const
```

AST · строки 937–952

```
939 Объявляет — uint32 ThisThreadID = FPlatformTLS::GetCurrentThreadId();
944 Если (InterruptThread)
946   Возвращает ThisThreadID == InterruptThread->GetThreadID()
948 Иначе
950   Возвращает ThisThreadID == InterruptThreadID
```

<a id="sym-1600359"></a>

## FVulkanSyncPoint::FVulkanSyncPoint

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 61 · prototype

```
FVulkanSyncPoint::FVulkanSyncPoint(FVulkanSyncPoint const &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1600360"></a>

## FVulkanSyncPoint::FVulkanSyncPoint

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 62 · prototype

```
FVulkanSyncPoint::FVulkanSyncPoint(FVulkanSyncPoint &&)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1600361"></a>

## FVulkanSyncPoint::FVulkanSyncPoint

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 64 · function

```
FVulkanSyncPoint::FVulkanSyncPoint(EVulkanSyncPointType InType,const TCHAR * InDebugName)
```

AST · строки 64–74

```
65 Инициализирует — : Type(InType) #if RHI_USE_SYNC_POINT_DEBUG_NAME , DebugName(InDebugName)
70 Если ((Type == EVulkanSyncPointType::GPUAndCPU) || (Type == EVulkanSyncPointType::Context))
72   Записывает в GraphEvent значение FGraphEvent::CreateGraphEvent()
```

<a id="sym-1600362"></a>

## FVulkanSyncPoint::Create

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 77 · function

```
FVulkanSyncPointRef FVulkanSyncPoint::Create(EVulkanSyncPointType Type,const TCHAR * InDebugName)
```

AST · строки 77–81

```
79 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateSyncPoint"))
80 Возвращает new FVulkanSyncPoint(Type, InDebugName)
```

<a id="sym-1600363"></a>

## FVulkanSyncPoint::IsComplete

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 83 · function

```
bool FVulkanSyncPoint::IsComplete() const
```

AST · строки 83–87

```
85 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event. Cannot check completion on the CPU."))
86 Возвращает GraphEvent->IsComplete()
```

<a id="sym-1600364"></a>

## FVulkanSyncPoint::Wait

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 89 · prototype

```
void FVulkanSyncPoint::Wait() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600325)

<a id="sym-1600365"></a>

## FVulkanSyncPoint::GetGraphEvent

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 91 · function

```
FGraphEvent * FVulkanSyncPoint::GetGraphEvent() const
```

AST · строки 91–95

```
93 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event."))
94 Возвращает GraphEvent
```

<a id="sym-1600366"></a>

## FVulkanSyncPoint::GetType

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 97 · function

```
EVulkanSyncPointType FVulkanSyncPoint::GetType() const
```

AST · строки 97–100

```
99 Возвращает Type
```

<a id="sym-1600367"></a>

## FVulkanSyncPoint::operator new

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 102 · function

```
void * FVulkanSyncPoint::operator new(size_t Size)
```

AST · строки 102–112

```
104 Вызывает check(Size == sizeof(FVulkanSyncPoint))
106 Объявляет — void* Memory = MemoryPool.Pop();
107 Если (!Memory)
109   Записывает в Memory значение FMemory::Malloc(sizeof(FVulkanSyncPoint), alignof(FVulkanSyncPoint))
111 Возвращает Memory
```

<a id="sym-1600368"></a>

## FVulkanSyncPoint::operator delete

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 114 · function

```
void FVulkanSyncPoint::operator delete(void * Pointer)
```

Передаёт управление MemoryPool.Push с аргументами Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает MemoryPool.Push(Pointer)
```

<a id="sym-1600369"></a>

## FVulkanSyncPoint::GetDebugName

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 119 · function

```
const TCHAR * FVulkanSyncPoint::GetDebugName() const
```

AST · строки 119–126

```
121 Ветка препроцессора — #if RHI_USE_SYNC_POINT_DEBUG_NAME
122   Возвращает DebugName
123   Ветка препроцессора — #else
124     Возвращает TEXT("SyncPointBusyWait")
```

<a id="sym-1600370"></a>

## FVulkanPayload::FVulkanPayload

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 155 · function

```
FVulkanPayload::FVulkanPayload(FVulkanQueue & InQueue)
```

AST · строки 155–158

```
156 Инициализирует — : Queue(InQueue) , EventStream(InQueue.GetProfilerQueue())
158 Пустое тело функции.
```

<a id="sym-1600371"></a>

## FVulkanPayload::~FVulkanPayload

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 160 · prototype

```
FVulkanPayload::~FVulkanPayload()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600326)

<a id="sym-1600372"></a>

## FVulkanPayload::Merge

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 165 · prototype

```
void FVulkanPayload::Merge(FVulkanPayload & Other)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600327)

Комментарий исходника

```
Must only be used to merge Secondary or Parallel command buffers
```

<a id="sym-1600373"></a>

## FVulkanPayload::PreExecute

Source/Runtime/VulkanRHI/Private/VulkanSubmission.h, строка 167 · prototype

```
void FVulkanPayload::PreExecute()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600355)

<a id="sym-1600374"></a>

## FVulkanCommandsHelper::Exec_Dev

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 91 · function

```
bool FVulkanCommandsHelper::Exec_Dev(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 91–115

```
93 Если (FParse::Command(&Cmd, TEXT("VULKAN_SIMULATE_LOST_SURFACE")))
95   Записывает в GSimulateLostSurfaceInNextPresent значение true
96   Вызывает Ar.Log(FString::Printf(TEXT("Vulkan: simulating lost surface next frame's present")))
97   Возвращает true
99 Иначе
99   Если (FParse::Command(&Cmd, TEXT("VULKAN_SIMULATE_SUBOPTIMAL_SURFACE")))
101     Записывает в GSimulateSuboptimalSurfaceInNextTick значение true
102     Вызывает Ar.Log(FString::Printf(TEXT("Vulkan: simulating suboptimal surface next frame")))
103     Возвращает true
105   Иначе
105     Если (FParse::Command(&Cmd, TEXT("VULKAN_SIMULATE_SWAPCHAIN_LOST_SURFACE")))
107       Записывает в GSimulateLostSurfaceInNextSwapChain значение true
108       Вызывает Ar.Log(FString::Printf(TEXT("Vulkan: simulating lost surface on next swapchain creation")))
109       Возвращает true
111     Иначе
113       Возвращает false
```

<a id="sym-1600375"></a>

## SimulateErrors

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 119 · function

```
VkResult SimulateErrors(VkResult Result)
```

AST · строки 119–134

```
121 Если (GSimulateLostSurfaceInNextPresent)
123   Записывает в GSimulateLostSurfaceInNextPresent значение false
124   Возвращает VK_ERROR_SURFACE_LOST_KHR
127 Если (GSimulateSuboptimalSurfaceInNextTick)
129   Записывает в GSimulateSuboptimalSurfaceInNextTick значение false
130   Возвращает VK_SUBOPTIMAL_KHR
133 Возвращает Result
```

<a id="sym-1600376"></a>

## IsVulkanPreTransformEnabled

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 141 · function

```
bool IsVulkanPreTransformEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 141–147

```
143 Возвращает (IsVulkanMobilePlatform(Platform) || IsVulkanMobileSM5Platform(Platform)) // Request an intermediate image as the BackBuffer && GVulkanDelayAcquireImage == EDelayAcquireImageType::DelayAcquire && CVarVulkanPreTransform.GetValueOnAnyThread() > 0
```

<a id="sym-1600377"></a>

## FVulkanSwapChain::Create

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 149 · function

```
FVulkanSwapChain * FVulkanSwapChain::Create(VkInstance InInstance,FVulkanDevice & Device,EPixelFormat & InOutPixelFormat,uint32 Width,uint32 Height,bool bIsFullScreen,uint32 * InOutDesiredNumBackBuffers,TArray<VkImage> & OutImages,int8 LockToVsync,FVulkanPlatformWindowContext & WindowContext,FVulkanSwapChainRecreateInfo * RecreateInfo)
```

AST с фрагментами · строки 149–632

```
155 Операция — #define VERIFYVULKANSURFACERESULT(VkFunction) \ {\ const VkResult ScopedResult = VkFunction; \ /* Bail gracefully on the recoverable surface-state errors: \ * - SURFACE_LOST_KHR: the surface backing has gone away. \ * - INITIALIZATION_FAILED: on Linux X11/XWayland a destroyed underlying window \ * surfaces here (driver-translated X11 BadWindow). \ * - NATIVE_WINDOW_IN_USE_KHR: another swapchain still holds the surface, or \ * another API holds the native window. Common during rapid popup churn on \ * XWayland when an old viewport's swapchain is still being torn down. \ * Returning null lets the caller retry next frame; fatal handling kills the \ * editor mid-Slate-popup. */
167 Если (ScopedResult == VK_ERROR_SURFACE_LOST_KHR || \ ScopedResult == VK_ERROR_INITIALIZATION_FAILED || \ ScopedResult == VK_ERROR_NATIVE_WINDOW_IN_USE_KHR)
171   Фрагмент с неоднозначным синтаксисом — UE_LOGF(LogVulkanRHI, Warning, "Swapchain surface bail (%ls) at %ls; returning null for caller retry.", \ VK_TYPE_TO_STRING(VkResult, ScopedResult), TEXT(
172   Операция — #VkFunction)); \ DestroyRecreateInfo(); \ FVulkanPlatform::DestroySurface(WindowContext.GetWindowId(), InInstance, Surface); \ return nullptr; \ } \ else if (ScopedResult < VK_SUCCESS) \ { \ VulkanRHI::VerifyVulkanResult(ScopedResult, #VkFunction, __FILE__, __LINE__); \ } \ }
183   Объявляет — VkSurfaceKHR Surface = VK_NULL_HANDLE;
185   Если (RecreateInfo != nullptr && RecreateInfo->SwapChain != VK_NULL_HANDLE)
187     Вызывает check(RecreateInfo->Surface != VK_NULL_HANDLE)
188     Записывает в Surface значение RecreateInfo->Surface
189     Записывает в RecreateInfo->Surface значение VK_NULL_HANDLE
191   Иначе
194     Вызывает FVulkanPlatform::CreateSurface(WindowContext, InInstance, &Surface)
197   Объявляет — auto DestroyRecreateInfo = [RecreateInfo, InInstance, &Device, &WindowContext]() { if (RecreateInfo != nullptr) { if (RecreateInfo->SwapChain != VK_NULL_HANDLE) { FVulkanPlatform::DestroySwapchainKHR(Device.GetHandle(), RecreateInfo->SwapChain, VULKAN_CPU_ALLOCATOR); RecreateInfo->SwapChain = VK_NULL_HANDLE; } if (RecreateInfo->Surface != VK_NULL_HANDLE) { FVulkanPlatform::DestroySurface(WindowContext.GetWindowId(), InInstance, RecreateInfo->Surface); RecreateInfo->Surface = VK_NULL_HANDLE; } } };
214   Операция — ON_SCOPE_EXIT { DestroyRecreateInfo(); }
219   Ветка препроцессора — #if !UE_BUILD_SHIPPING
220     Если (GSimulateLostSurfaceInNextSwapChain)
222       Записывает в GSimulateLostSurfaceInNextSwapChain значение false
223       Вызывает VERIFYVULKANSURFACERESULT(VK_ERROR_SURFACE_LOST_KHR)
227   Объявляет — uint32 NumFormats;
228   Вызывает VERIFYVULKANSURFACERESULT(VulkanRHI::vkGetPhysicalDeviceSurfaceFormatsKHR(Device.GetPhysicalHandle(), Surface, &NumFormats, nullptr))
229   Если (NumFormats == 0)
231     Вызывает UE_LOGF(LogVulkanRHI, Warning, "vkGetPhysicalDeviceSurfaceFormatsKHR returned 0 formats! Handling as surface lost.")
232     Вызывает VERIFYVULKANSURFACERESULT(VK_ERROR_SURFACE_LOST_KHR)
235   Объявляет — TArray<VkSurfaceFormatKHR> Formats;
236   Вызывает Formats.AddZeroed(NumFormats)
237   Вызывает VERIFYVULKANSURFACERESULT(VulkanRHI::vkGetPhysicalDeviceSurfaceFormatsKHR(Device.GetPhysicalHandle(), Surface, &NumFormats, Formats.GetData()))
239   Объявляет — VkColorSpaceKHR RequestedColorSpace = Formats[0].colorSpace;
242   Цикл — for (int32 Index = 1; Index < Formats.Num(); ++Index)
244     Если (Formats[Index].colorSpace != RequestedColorSpace)
246       Объявляет — static const auto CVarHDROutputDevice = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HDR.Display.OutputDevice"));
247       Объявляет — EDisplayOutputFormat OutputDevice = CVarHDROutputDevice ? (EDisplayOutputFormat)CVarHDROutputDevice->GetValueOnAnyThread() : EDisplayOutputFormat::SDR_sRGB;
248       Выбор ветви — switch (OutputDevice)
250         Ветка EDisplayOutputFormat::SDR_sRGB
251           Записывает в RequestedColorSpace значение VK_COLOR_SPACE_SRGB_NONLINEAR_KHR
252           Выходит из ближайшего цикла или switch — break;
253         Ветка EDisplayOutputFormat::SDR_Rec709
254           Записывает в RequestedColorSpace значение VK_COLOR_SPACE_BT709_NONLINEAR_EXT
255           Выходит из ближайшего цикла или switch — break;
256         Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ST2084
257         Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ST2084
258           Записывает в RequestedColorSpace значение VK_COLOR_SPACE_HDR10_ST2084_EXT
259           Выходит из ближайшего цикла или switch — break;
260         Ветка default
261           Вызывает UE_LOGF(LogVulkanRHI, Warning, "Requested color format %d not supported in Vulkan, falling back to sRGB. Please check the value of r.HDR.Display.OutputDevice.", int(OutputDevice))
262           Записывает в RequestedColorSpace значение VK_COLOR_SPACE_SRGB_NONLINEAR_KHR
263           Выходит из ближайшего цикла или switch — break;
266       Выходит из ближайшего цикла или switch — break;
271   Объявляет — VkSurfaceFormatKHR CurrFormat;
272   Вызывает FMemory::Memzero(CurrFormat)
274   Вызывает check(InOutPixelFormat != PF_Unknown)
277   Объявляет — bool bFound = false;
278   Если (GPixelFormats[InOutPixelFormat].Supported)
280     Объявляет — VkFormat Requested = (VkFormat)GPixelFormats[InOutPixelFormat].PlatformFormat;
281     Цикл — for (int32 Index = 0; Index < Formats.Num(); ++Index)
283       Если (Formats[Index].format == Requested)
285         Записывает в CurrFormat значение Formats[Index]
286         Записывает в bFound значение true
290         Если (CurrFormat.colorSpace == RequestedColorSpace)
292           Выходит из ближайшего цикла или switch — break;
297     Если (!bFound)
299       Если (!GPixelFormatNotSupportedWarning.Contains(InOutPixelFormat))
301         Вызывает GPixelFormatNotSupportedWarning.Add(InOutPixelFormat)
302         Вызывает UE_LOGF(LogVulkanRHI, Display, "Requested PixelFormat %d not supported by this swapchain! Falling back to supported swapchain format...", (uint32)InOutPixelFormat)
304       Записывает в InOutPixelFormat значение PF_Unknown
307   Иначе
309     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Requested PixelFormat %d not supported by this Vulkan implementation!", (uint32)InOutPixelFormat)
310     Записывает в InOutPixelFormat значение PF_Unknown
314   Если (InOutPixelFormat == PF_Unknown)
316     Цикл — for (int32 Index = 0; Index < Formats.Num(); ++Index)
319       Вызывает check(Formats[Index].format != VK_FORMAT_UNDEFINED)
320       Цикл — for (int32 PFIndex = 0; PFIndex < PF_MAX; ++PFIndex)
322         Если (Formats[Index].format == GPixelFormats[PFIndex].PlatformFormat && Formats[Index].colorSpace == RequestedColorSpace)
324           Записывает в InOutPixelFormat значение (EPixelFormat)PFIndex
325           Записывает в CurrFormat значение Formats[Index]
326           Вызывает UE_LOGF(LogVulkanRHI, Verbose, "No swapchain format requested, picking up VulkanFormat %ls", VK_TYPE_TO_STRING(VkFormat, CurrFormat.format))
327           Выходит из ближайшего цикла или switch — break;
331       Если (InOutPixelFormat != PF_Unknown)
333         Выходит из ближайшего цикла или switch — break;
338   Если (InOutPixelFormat == PF_Unknown)
340     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Can't find a proper pixel format for the swapchain, trying to pick up the first available")
341     Объявляет — VkFormat PlatformFormat = UEToVkTextureFormat(InOutPixelFormat, false);
342     Объявляет — bool bSupported = false;
343     Цикл — for (int32 Index = 0; Index < Formats.Num(); ++Index)
345       Если (Formats[Index].format == PlatformFormat && Formats[Index].colorSpace == RequestedColorSpace)
347         Записывает в bSupported значение true
348         Записывает в CurrFormat значение Formats[Index]
349         Выходит из ближайшего цикла или switch — break;
353     Вызывает check(bSupported)
356   Если (InOutPixelFormat == PF_Unknown)
358     Объявляет — FString Msg;
359     Цикл — for (int32 Index = 0; Index < Formats.Num(); ++Index)
361       Если (Index == 0)
363         Обновляет Msg операцией += с TEXT("(")
365       Иначе
367         Обновляет Msg операцией += с TEXT(", ")
369       Обновляет Msg операцией += с FString::Printf(TEXT("%d/%d"), (int32)Formats[Index].format, (int32)Formats[Index].colorSpace)
371     Если (Formats.Num())
373       Обновляет Msg операцией += с TEXT(")")
375     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Unable to find a pixel format for the swapchain; swapchain returned %d Vulkan formats %ls", Formats.Num(), *Msg)
379   Если (CurrFormat.colorSpace != RequestedColorSpace)
381     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Requested color format %d not supported by this Vulkan implementation, falling back to %d. Please check the value of r.HDR.Display.OutputDevice.", (int32)RequestedColorSpace, (int32)CurrFormat.colorSpace)
384   Объявляет — VkFormat PlatformFormat = UEToVkTextureFormat(InOutPixelFormat, false);
386   Вызывает Device.SetupPresentQueue(Surface)
389   Объявляет — VkPresentModeKHR PresentMode = VK_PRESENT_MODE_FIFO_KHR;
390   Если (FVulkanPlatform::SupportsQuerySurfaceProperties())
393     Объявляет — static bool bFirstTimeLog = !!VULKAN_HAS_DEBUGGING_ENABLED;
395     Объявляет — uint32 NumFoundPresentModes = 0;
396     Вызывает VERIFYVULKANSURFACERESULT(VulkanRHI::vkGetPhysicalDeviceSurfacePresentModesKHR(Device.GetPhysicalHandle(), Surface, &NumFoundPresentModes, nullptr))
397     Вызывает check(NumFoundPresentModes > 0)
399     Объявляет — TArray<VkPresentModeKHR> FoundPresentModes;
400     Вызывает FoundPresentModes.AddZeroed(NumFoundPresentModes)
401     Вызывает VERIFYVULKANSURFACERESULT(VulkanRHI::vkGetPhysicalDeviceSurfacePresentModesKHR(Device.GetPhysicalHandle(), Surface, &NumFoundPresentModes, FoundPresentModes.GetData()))
403     Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "Found %d Surface present modes:", NumFoundPresentModes)
405     Объявляет — bool bFoundPresentModeMailbox = false;
406     Объявляет — bool bFoundPresentModeImmediate = false;
407     Объявляет — bool bFoundPresentModeFIFO = false;
409     Цикл — for (size_t i = 0; i < NumFoundPresentModes; i++)
411       Выбор ветви — switch (FoundPresentModes[i])
413         Ветка VK_PRESENT_MODE_MAILBOX_KHR
414           Записывает в bFoundPresentModeMailbox значение true
415           Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "- VK_PRESENT_MODE_MAILBOX_KHR (%d)", (int32)VK_PRESENT_MODE_MAILBOX_KHR)
416           Выходит из ближайшего цикла или switch — break;
417         Ветка VK_PRESENT_MODE_IMMEDIATE_KHR
418           Записывает в bFoundPresentModeImmediate значение true
419           Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "- VK_PRESENT_MODE_IMMEDIATE_KHR (%d)", (int32)VK_PRESENT_MODE_IMMEDIATE_KHR)
420           Выходит из ближайшего цикла или switch — break;
421         Ветка VK_PRESENT_MODE_FIFO_KHR
422           Записывает в bFoundPresentModeFIFO значение true
423           Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "- VK_PRESENT_MODE_FIFO_KHR (%d)", (int32)VK_PRESENT_MODE_FIFO_KHR)
424           Выходит из ближайшего цикла или switch — break;
425         Ветка VK_PRESENT_MODE_FIFO_RELAXED_KHR
426           Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "- VK_PRESENT_MODE_FIFO_RELAXED_KHR (%d)", (int32)VK_PRESENT_MODE_FIFO_RELAXED_KHR)
427           Выходит из ближайшего цикла или switch — break;
428         Ветка default
429           Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "- VkPresentModeKHR %d", (int32)FoundPresentModes[i])
430           Выходит из ближайшего цикла или switch — break;
434     Объявляет — int32 RequestedPresentMode = -1;
435     Если (FParse::Value(FCommandLine::Get(), TEXT("vulkanpresentmode="), RequestedPresentMode))
437       Объявляет — bool bRequestSuccessful = false;
438       Выбор ветви — switch (RequestedPresentMode)
440         Ветка VK_PRESENT_MODE_MAILBOX_KHR
441           Если (bFoundPresentModeMailbox)
443             Записывает в PresentMode значение VK_PRESENT_MODE_MAILBOX_KHR
444             Записывает в bRequestSuccessful значение true
446           Выходит из ближайшего цикла или switch — break;
447         Ветка VK_PRESENT_MODE_IMMEDIATE_KHR
448           Если (bFoundPresentModeImmediate)
450             Записывает в PresentMode значение VK_PRESENT_MODE_IMMEDIATE_KHR
451             Записывает в bRequestSuccessful значение true
453           Выходит из ближайшего цикла или switch — break;
454         Ветка VK_PRESENT_MODE_FIFO_KHR
455           Если (bFoundPresentModeFIFO)
457             Записывает в PresentMode значение VK_PRESENT_MODE_FIFO_KHR
458             Записывает в bRequestSuccessful значение true
460           Выходит из ближайшего цикла или switch — break;
461         Ветка default
462           Выходит из ближайшего цикла или switch — break;
465       Если (!bRequestSuccessful)
467         Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Warning, "Requested PresentMode (%d) is not handled or available, ignoring...", RequestedPresentMode)
468         Записывает в RequestedPresentMode значение -1
472     Если (RequestedPresentMode == -1)
475       Объявляет — const bool bDisableVsyncForHMD = (FVulkanDynamicRHI::HMDVulkanExtensions.IsValid()) ? FVulkanDynamicRHI::HMDVulkanExtensions->ShouldDisableVulkanVSync() : false;
477       Если (bFoundPresentModeImmediate && (bDisableVsyncForHMD || !LockToVsync))
479         Записывает в PresentMode значение VK_PRESENT_MODE_IMMEDIATE_KHR
481       Иначе
481         Если (bFoundPresentModeMailbox)
483           Записывает в PresentMode значение VK_PRESENT_MODE_MAILBOX_KHR
485         Иначе
485           Если (bFoundPresentModeFIFO)
487             Записывает в PresentMode значение VK_PRESENT_MODE_FIFO_KHR
489           Иначе
491             Вызывает UE_LOGF(LogVulkanRHI, Warning, "Couldn't find desired PresentMode! Using %ls", VK_TYPE_TO_STRING(VkPresentModeKHR, FoundPresentModes[0]))
492             Записывает в PresentMode значение FoundPresentModes[0]
496     Вызывает UE_CLOGF(bFirstTimeLog, LogVulkanRHI, Display, "Selected VkPresentModeKHR mode %ls", VK_TYPE_TO_STRING(VkPresentModeKHR, PresentMode))
497     Записывает в bFirstTimeLog значение false
502   Объявляет — VkSurfaceCapabilitiesKHR SurfProperties;
503   Вызывает VERIFYVULKANSURFACERESULT(VulkanRHI::vkGetPhysicalDeviceSurfaceCapabilitiesKHR(Device.GetPhysicalHandle(), Surface, &SurfProperties))
505   Объявляет — VkBool32 bSupportsPresent;
506   Вызывает VERIFYVULKANSURFACERESULT(VulkanRHI::vkGetPhysicalDeviceSurfaceSupportKHR(Device.GetPhysicalHandle(), Device.GetPresentQueue()->GetFamilyIndex(), Surface, &bSupportsPresent))
507   Вызывает ensure(bSupportsPresent)
509   Объявляет — const VkSurfaceTransformFlagBitsKHR PreTransform = IsVulkanPreTransformEnabled(GMaxRHIShaderPlatform) ? SurfProperties.currentTransform : VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR;
511   Объявляет — VkCompositeAlphaFlagBitsKHR CompositeAlpha = VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR;
512   Если (SurfProperties.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
514     Записывает в CompositeAlpha значение VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR
518   Если (((*InOutDesiredNumBackBuffers) < SurfProperties.minImageCount) || ((SurfProperties.maxImageCount > 0) && ((*InOutDesiredNumBackBuffers) > SurfProperties.maxImageCount)))
521     Вызывает UE_LOGF(LogVulkanRHI, Warning, "VkSurfaceCapabilitiesKHR returned [%u,%u] image count, requested %u", SurfProperties.minImageCount, SurfProperties.maxImageCount, *InOutDesiredNumBackBuffers)
524   Объявляет — const uint32 DesiredNumBuffers = SurfProperties.maxImageCount > 0 ? FMath::Clamp(*InOutDesiredNumBackBuffers, SurfProperties.minImageCount, SurfProperties.maxImageCount) : *InOutDesiredNumBackBuffers;
526   Объявляет — const uint32 SizeX = FVulkanPlatform::SupportsQuerySurfaceProperties() ? (SurfProperties.currentExtent.width == 0xFFFFFFFF ? Width : SurfProperties.currentExtent.width) : Width;
527   Объявляет — const uint32 SizeY = FVulkanPlatform::SupportsQuerySurfaceProperties() ? (SurfProperties.currentExtent.height == 0xFFFFFFFF ? Height : SurfProperties.currentExtent.height) : Height;
529   Объявляет — VkSwapchainCreateInfoKHR SwapChainInfo;
530   Вызывает ZeroVulkanStruct(SwapChainInfo, VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR)
531   Записывает в SwapChainInfo.surface значение Surface
532   Записывает в SwapChainInfo.minImageCount значение DesiredNumBuffers
533   Записывает в SwapChainInfo.imageFormat значение CurrFormat.format
534   Записывает в SwapChainInfo.imageColorSpace значение CurrFormat.colorSpace
535   Записывает в SwapChainInfo.imageExtent.width значение SizeX
536   Записывает в SwapChainInfo.imageExtent.height значение SizeY
537   Записывает в SwapChainInfo.imageUsage значение VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT
538   Записывает в SwapChainInfo.preTransform значение PreTransform
539   Записывает в SwapChainInfo.imageArrayLayers значение 1
540   Записывает в SwapChainInfo.imageSharingMode значение VK_SHARING_MODE_EXCLUSIVE
541   Записывает в SwapChainInfo.presentMode значение PresentMode
542   Записывает в SwapChainInfo.oldSwapchain значение VK_NULL_HANDLE
543   Если (RecreateInfo != nullptr)
545     Записывает в SwapChainInfo.oldSwapchain значение RecreateInfo->SwapChain
548   Записывает в SwapChainInfo.clipped значение VK_TRUE
549   Записывает в SwapChainInfo.compositeAlpha значение CompositeAlpha
553   Если (SwapChainInfo.imageExtent.width == 0)
555     Записывает в SwapChainInfo.imageExtent.width значение Width
557   Если (SwapChainInfo.imageExtent.height == 0)
559     Записывает в SwapChainInfo.imageExtent.height значение Height
566   Объявляет — static bool bPrintSwapchainCreationInfo = true;
567   Если (bPrintSwapchainCreationInfo)
569     Вызывает UE_LOGF(LogVulkanRHI, Log, "Creating new VK swapchain with %ls, %ls, %ls, num images %d", VK_TYPE_TO_STRING(VkPresentModeKHR, SwapChainInfo.presentMode), VK_TYPE_TO_STRING(VkFormat, SwapChainInfo.imageFormat), VK_TYPE_TO_STRING(VkColorSpaceKHR, SwapChainInfo.imageColorSpace), static_cast<uint32>(SwapChainInfo.minImageCount))
572     Ветка препроцессора — #if WITH_EDITOR
573       Записывает в bPrintSwapchainCreationInfo значение false
577   Ветка препроцессора — #if VULKAN_SUPPORTS_FULLSCREEN_EXCLUSIVE
578     Объявляет — VkSurfaceFullScreenExclusiveInfoEXT FullScreenInfo;
579     Вызывает ZeroVulkanStruct(FullScreenInfo, VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT)
580     Если (Device.GetOptionalExtensions().HasEXTFullscreenExclusive)
582       Записывает в FullScreenInfo.fullScreenExclusive значение bIsFullScreen ? VK_FULL_SCREEN_EXCLUSIVE_ALLOWED_EXT : VK_FULL_SCREEN_EXCLUSIVE_DISALLOWED_EXT
583       Записывает в FullScreenInfo.pNext значение (void*)SwapChainInfo.pNext
584       Записывает в SwapChainInfo.pNext значение &FullScreenInfo
588   Объявляет — const bool bSwapChainNeedsTransform = PreTransform == VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR || PreTransform == VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR;
589   Если (bSwapChainNeedsTransform)
591     Вызывает Swap(SwapChainInfo.imageExtent.width, SwapChainInfo.imageExtent.height)
594   Объявляет — VkSwapchainKHR SwapChain = VK_NULL_HANDLE;
595   Объявляет — VkResult Result = FVulkanPlatform::CreateSwapchainKHR(WindowContext, Device.GetPhysicalHandle(), Device.GetHandle(), &SwapChainInfo, VULKAN_CPU_ALLOCATOR, &SwapChain);
598   Если (bSwapChainNeedsTransform)
600     Вызывает Swap(SwapChainInfo.imageExtent.width, SwapChainInfo.imageExtent.height)
603   Ветка препроцессора — #if VULKAN_SUPPORTS_FULLSCREEN_EXCLUSIVE
604     Если (Device.GetOptionalExtensions().HasEXTFullscreenExclusive && Result == VK_ERROR_INITIALIZATION_FAILED)
607       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Create swapchain failed with Initialization error; removing FullScreen extension...")
608       Записывает в SwapChainInfo.pNext значение FullScreenInfo.pNext
609       Записывает в Result значение FVulkanPlatform::CreateSwapchainKHR(WindowContext, Device.GetPhysicalHandle(), Device.GetHandle(), &SwapChainInfo, VULKAN_CPU_ALLOCATOR, &SwapChain)
612   Вызывает VERIFYVULKANSURFACERESULT(Result)
614   Записывает в Width значение FMath::Min(Width, SwapChainInfo.imageExtent.width)
615   Записывает в Height значение FMath::Min(Height, SwapChainInfo.imageExtent.height)
617   Объявляет — uint32 NumSwapChainImages;
618   Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkGetSwapchainImagesKHR(Device.GetHandle(), SwapChain, &NumSwapChainImages, nullptr))
620   Если (GVulkanSwapChainIgnoreExtraImages != 0)
622     Записывает в NumSwapChainImages значение DesiredNumBuffers
625   Вызывает OutImages.AddUninitialized(NumSwapChainImages)
626   Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkGetSwapchainImagesKHR(Device.GetHandle(), SwapChain, &NumSwapChainImages, OutImages.GetData()))
628   Записывает в *InOutDesiredNumBackBuffers значение NumSwapChainImages
630   Возвращает new FVulkanSwapChain(InInstance, Device, Surface, SwapChain, PreTransform, Width, Height, bIsFullScreen, NumSwapChainImages, LockToVsync, WindowContext)
631   Операция — #undef VERIFYVULKANSURFACERESULT
```

<a id="sym-1600378"></a>

## FVulkanSwapChain::Create::__anon935d14c50102

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 198 · function

```
FVulkanSwapChain::Create::__anon935d14c50102()
```

Лямбда AST · строки 198–212

```
197 Захват лямбды — [RecreateInfo, InInstance, &Device, &WindowContext]
199 Если (RecreateInfo != nullptr)
201   Если (RecreateInfo->SwapChain != VK_NULL_HANDLE)
203     Вызывает FVulkanPlatform::DestroySwapchainKHR(Device.GetHandle(), RecreateInfo->SwapChain, VULKAN_CPU_ALLOCATOR)
204     Записывает в RecreateInfo->SwapChain значение VK_NULL_HANDLE
206   Если (RecreateInfo->Surface != VK_NULL_HANDLE)
208     Вызывает FVulkanPlatform::DestroySurface(WindowContext.GetWindowId(), InInstance, RecreateInfo->Surface)
209     Записывает в RecreateInfo->Surface значение VK_NULL_HANDLE
```

<a id="sym-1600379"></a>

## FVulkanSwapChain::FVulkanSwapChain

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 634 · function

```
FVulkanSwapChain::FVulkanSwapChain(VkInstance InInstance,FVulkanDevice & InDevice,VkSurfaceKHR InSurface,VkSwapchainKHR InSwapChain,VkSurfaceTransformFlagBitsKHR InPreTransform,uint32 InWidth,uint32 InHeight,bool InIsFullscreen,uint32 NumSwapChainImages,int8 InLockToVsync,FVulkanPlatformWindowContext & WindowContext)
```

AST · строки 634–664

```
638 Инициализирует — : Instance(InInstance) , Device(InDevice) , Surface(InSurface) , SwapChain(InSwapChain) , PreTransform(InPreTransform) , InternalWidth(InWidth) , InternalHeight(InHeight) , bInternalFullScreen(InIsFullscreen) , WindowHandle(WindowContext.GetWindowHandle()) , WindowId(WindowContext.GetWindowId()) , LockToVsync(InLockToVsync)
650 Записывает в NextPresentTargetTime значение (FPlatformTime::Seconds() - GStartTime)
652 Вызывает ImageAcquiredFences.AddUninitialized(NumSwapChainImages)
653 Объявляет — FVulkanFenceManager& FenceMgr = Device.GetFenceManager();
654 Цикл — for (uint32 BufferIndex = 0; BufferIndex < NumSwapChainImages; ++BufferIndex)
656   Записывает в ImageAcquiredFences[BufferIndex] значение FenceMgr.AllocateFence()
659 Вызывает ImageAcquiredSemaphore.SetNum(NumSwapChainImages)
660 Цикл — for (uint32 BufferIndex = 0; BufferIndex < NumSwapChainImages; ++BufferIndex)
662   Записывает в ImageAcquiredSemaphore[BufferIndex] значение new FVulkanSemaphore(Device, EVulkanSemaphoreFlags::ExternallySignaled)
```

<a id="sym-1600380"></a>

## FVulkanSwapChain::Destroy

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 666 · function

```
void FVulkanSwapChain::Destroy(FVulkanSwapChainRecreateInfo * RecreateInfo)
```

AST · строки 666–699

```
670 Вызывает Device.WaitUntilIdle()
672 Объявляет — const bool bRecreate = RecreateInfo && GVulkanKeepSwapChain;
673 Если (bRecreate)
675   Записывает в RecreateInfo->SwapChain значение SwapChain
676   Записывает в RecreateInfo->Surface значение Surface
678 Иначе
680   Вызывает FVulkanPlatform::DestroySwapchainKHR(Device.GetHandle(), SwapChain, VULKAN_CPU_ALLOCATOR)
682 Записывает в SwapChain значение VK_NULL_HANDLE
684 Объявляет — FVulkanFenceManager& FenceMgr = Device.GetFenceManager();
685 Цикл — for (int32 Index = 0; Index < ImageAcquiredFences.Num(); ++Index)
687   Вызывает FenceMgr.ReleaseFence(ImageAcquiredFences[Index])
689 Вызывает ImageAcquiredFences.Empty()
691 Вызывает ImageAcquiredSemaphore.Empty()
693 Если (!bRecreate)
695   Вызывает FVulkanPlatform::DestroySurface(WindowId, Instance, Surface)
698 Записывает в Surface значение VK_NULL_HANDLE
```

<a id="sym-1600381"></a>

## FVulkanSwapChain::AcquireImageIndex

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 701 · function

```
int32 FVulkanSwapChain::AcquireImageIndex(TRefCountPtr<FVulkanSemaphore> * OutSemaphore)
```

AST с фрагментами · строки 701–783

```
703 Вызывает check(CurrentImageIndex == -1)
708 Объявляет — uint32 ImageIndex = 0;
709 Объявляет — const int32 PrevSyncIndex = SyncIndex;
710 Записывает в SyncIndex значение (SyncIndex + 1) % ImageAcquiredSemaphore.Num()
713 Вызывает checkf(!(NumAcquireCalls == ImageAcquiredSemaphore.Num() - 1 && NumPresentCalls == 0), TEXT("vkAcquireNextImageKHR will fail as no images have been presented before acquiring all of them"))
715 Объявляет — const VkFence AcquiredFence = GShouldCpuWaitForFence ? ImageAcquiredFences[SyncIndex]->GetHandle() : VK_NULL_HANDLE;
716 Объявляет — const VkSemaphore AcquiredSemaphore = GShouldCpuWaitForFence ? VK_NULL_HANDLE : ImageAcquiredSemaphore[SyncIndex]->GetHandle();
718 Объявляет — VkResult Result;
720 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanAcquireBackBuffer)
721 Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent);
723 Записывает в Result значение VulkanRHI::vkAcquireNextImageKHR( Device.GetHandle(), SwapChain, UINT64_MAX, AcquiredSemaphore, AcquiredFence, &ImageIndex)
732 Если (Result == VK_ERROR_OUT_OF_DATE_KHR)
734   Записывает в SyncIndex значение PrevSyncIndex
735   Возвращает (int32)EStatus::OutOfDate
738 Если (Result == VK_ERROR_SURFACE_LOST_KHR)
740   Записывает в SyncIndex значение PrevSyncIndex
741   Возвращает (int32)EStatus::SurfaceLost
744 Если (Result == VK_NOT_READY)
748   Записывает в SyncIndex значение PrevSyncIndex
749   Возвращает (int32)EStatus::NotReady
752 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
753   Если (Result == VK_ERROR_VALIDATION_FAILED_EXT)
755     Объявляет — extern TAutoConsoleVariable<int32> GValidationCvar;
756     Если (GValidationCvar.GetValueOnRenderThread() == 0)
758       Вызывает UE_LOGF(LogVulkanRHI, Fatal, "vkAcquireNextImageKHR failed with Validation error. Try running with r.Vulkan.EnableValidation=1 to get information from the driver")
761   Фрагмент с неоднозначным синтаксисом — else
764 Вызывает checkf(Result == VK_SUCCESS || Result == VK_SUBOPTIMAL_KHR, TEXT("vkAcquireNextImageKHR failed Result = %d"), int32(Result))
766 Записывает в CurrentImageIndex значение (int32)ImageIndex
767 Операция — ++NumAcquireCalls
769 Если (GShouldCpuWaitForFence)
771   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanWaitSwapchain)
772   Объявляет — FVulkanFenceManager& FenceMgr = Device.GetFenceManager();
773   Объявляет — const bool bResult = FenceMgr.WaitForFence(ImageAcquiredFences[SyncIndex], UINT64_MAX);
774   Вызывает ensure(bResult)
775   Вызывает FenceMgr.ResetFence(ImageAcquiredFences[SyncIndex])
777 Иначе
777   Если (OutSemaphore)
779     Записывает в *OutSemaphore значение ImageAcquiredSemaphore[SyncIndex]
782 Возвращает CurrentImageIndex
```

<a id="sym-1600382"></a>

## FVulkanSwapChain::Present

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 785 · function

```
FVulkanSwapChain::EStatus FVulkanSwapChain::Present(FVulkanQueue * PresentQueue,FVulkanSemaphore * BackBufferRenderingDoneSemaphore)
```

AST · строки 785–879

```
787 Вызывает check(CurrentImageIndex != -1)
789 Если (Device.UseMinimalSubmits())
791   Вызывает GVulkanRHI->KickSubmissionThread(true)
794 Объявляет — VkPresentInfoKHR Info;
795 Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_PRESENT_INFO_KHR)
796 Объявляет — VkSemaphore Semaphore = VK_NULL_HANDLE;
797 Если (BackBufferRenderingDoneSemaphore)
799   Записывает в Info.waitSemaphoreCount значение 1
800   Записывает в Semaphore значение BackBufferRenderingDoneSemaphore->GetHandle()
801   Записывает в Info.pWaitSemaphores значение &Semaphore
803 Записывает в Info.swapchainCount значение 1
804 Записывает в Info.pSwapchains значение &SwapChain
805 Записывает в Info.pImageIndices значение (uint32*)&CurrentImageIndex
807 Объявляет — bool bPlatformHandlesFramePacing = FVulkanPlatform::FramePace(Device, WindowHandle, SwapChain, PresentID, Info);
809 Если (!bPlatformHandlesFramePacing)
811   Объявляет — const int32 FramePace = (LockToVsync || GVulkanForcePacingWithoutVSync) ? FPlatformRHIFramePacer::GetFramePace() : 0;
814   Если (GVulkanCPURHIFramePacer && FramePace > 0)
816     Объявляет — const double NowCPUTime = (FPlatformTime::Seconds() - GStartTime);
818     Объявляет — const double TimeToSleep = (NextPresentTargetTime - NowCPUTime);
819     Объявляет — const double TargetIntervalWithEpsilon = 1.0 / (double)FramePace;
821     Если (TimeToSleep > 0.0)
823       Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent);
825       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_StallForEmulatedSyncInterval)
826       Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(TimeToSleep))
827       Если (GPrintVulkanVsyncDebug)
829         Вызывает UE_LOGF(LogVulkanRHI, Log, "CurrentID: %i, CPU TimeToSleep: %f, TargetWEps: %f", PresentID, TimeToSleep * 1000.0, TargetIntervalWithEpsilon * 1000.0)
832     Иначе
834       Если (GPrintVulkanVsyncDebug)
836         Вызывает UE_LOGF(LogVulkanRHI, Log, "CurrentID: %i, CPU TimeToSleep: %f", PresentID, TimeToSleep * 1000.0)
839     Записывает в NextPresentTargetTime значение FMath::Max(NextPresentTargetTime + TargetIntervalWithEpsilon, NowCPUTime)
842 Операция — PresentID++
845 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanQueuePresent)
846 Вызывает SCOPED_NAMED_EVENT(VulkanQueuePresent, FColor::Yellow)
848 Объявляет — VkResult PresentResult;
850 Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent);
851 Записывает в PresentResult значение FVulkanPlatform::Present(PresentQueue->GetHandle(), Info)
854 Записывает в CurrentImageIndex значение -1
856 Ветка препроцессора — #if !UE_BUILD_SHIPPING
857   Записывает в PresentResult значение SimulateErrors(PresentResult)
860 Если (PresentResult == VK_ERROR_OUT_OF_DATE_KHR)
862   Возвращает EStatus::OutOfDate
865 Если (PresentResult == VK_ERROR_SURFACE_LOST_KHR)
867   Возвращает EStatus::SurfaceLost
870 Если (PresentResult != VK_SUCCESS && PresentResult != VK_SUBOPTIMAL_KHR)
872   Вызывает VERIFYVULKANRESULT(PresentResult)
876 Операция — ++NumPresentCalls
878 Возвращает EStatus::Healthy
```

<a id="sym-1600383"></a>

## FVulkanDevice::SetupPresentQueue

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 881 · function

```
void FVulkanDevice::SetupPresentQueue(VkSurfaceKHR Surface)
```

AST · строки 881–916

```
883 Если (!PresentQueue)
885   Объявляет — const auto SupportsPresent = [Surface](VkPhysicalDevice PhysicalDevice, FVulkanQueue* Queue) { VkBool32 bSupportsPresent = VK_FALSE; const uint32 FamilyIndex = Queue->GetFamilyIndex(); VERIFYVULKANRESULT(VulkanRHI::vkGetPhysicalDeviceSurfaceSupportKHR(PhysicalDevice, FamilyIndex, Surface, &bSupportsPresent)); if (bSupportsPresent) { UE_LOGF(LogVulkanRHI, Display, "Queue Family %d: Supports Present", FamilyIndex); } return (bSupportsPresent == VK_TRUE); };
897   Объявляет — const bool bGfx = SupportsPresent(Gpu, GetGraphicsQueue());
898   Если (!bGfx)
900     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Cannot find a compatible Vulkan device that supports surface presentation.\n\n"), TEXT("Vulkan device not available"))
901     Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
903   Записывает в PresentQueue значение GetGraphicsQueue()
905   Если (HasAsyncComputeQueue())
907     Объявляет — const bool bCompute = SupportsPresent(Gpu, GetComputeQueue());
908     Если (bCompute && (GAllowPresentOnComputeQueue.GetValueOnAnyThread() != 0))
911       Записывает в bPresentOnComputeQueue значение (VendorId == EGpuVendorId::Amd)
912       Записывает в PresentQueue значение GetComputeQueue()
```

<a id="sym-1600384"></a>

## FVulkanDevice::SetupPresentQueue::__anon935d14c50202

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.cpp, строка 886 · function

```
FVulkanDevice::SetupPresentQueue::__anon935d14c50202(VkPhysicalDevice PhysicalDevice, FVulkanQueue* Queue)
```

Лямбда AST · строки 886–895

```
885 Захват лямбды — [Surface]
887 Объявляет — VkBool32 bSupportsPresent = VK_FALSE;
888 Объявляет — const uint32 FamilyIndex = Queue->GetFamilyIndex();
889 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkGetPhysicalDeviceSurfaceSupportKHR(PhysicalDevice, FamilyIndex, Surface, &bSupportsPresent))
890 Если (bSupportsPresent)
892   Вызывает UE_LOGF(LogVulkanRHI, Display, "Queue Family %d: Supports Present", FamilyIndex)
894 Возвращает (bSupportsPresent == VK_TRUE)
```

<a id="sym-1600385"></a>

## FVulkanSwapChain::FVulkanSwapChain

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 31 · prototype

```
FVulkanSwapChain::FVulkanSwapChain(VkInstance InInstance,FVulkanDevice & InDevice,VkSurfaceKHR InSurface,VkSwapchainKHR InSwapChain,VkSurfaceTransformFlagBitsKHR PreTransform,uint32 InWidth,uint32 InHeight,bool InIsFullscreen,uint32 NumSwapChainImages,int8 InLockToVsync,FVulkanPlatformWindowContext & WindowContext)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600379)

<a id="sym-1600386"></a>

## FVulkanSwapChain::Create

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 36 · prototype

```
FVulkanSwapChain * FVulkanSwapChain::Create(VkInstance InInstance,FVulkanDevice & Device,EPixelFormat & InOutPixelFormat,uint32 Width,uint32 Height,bool bIsFullScreen,uint32 * InOutDesiredNumBackBuffers,TArray<VkImage> & OutImages,int8 LockToVsync,FVulkanPlatformWindowContext & WindowContext,FVulkanSwapChainRecreateInfo * RecreateInfo)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600377)

<a id="sym-1600387"></a>

## FVulkanSwapChain::Destroy

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 42 · prototype

```
void FVulkanSwapChain::Destroy(FVulkanSwapChainRecreateInfo * RecreateInfo)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600380)

<a id="sym-1600388"></a>

## FVulkanSwapChain::Present

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 52 · prototype

```
EStatus FVulkanSwapChain::Present(FVulkanQueue * PresentQueue,FVulkanSemaphore * BackBufferRenderingDoneSemaphore)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600382)

<a id="sym-1600389"></a>

## FVulkanSwapChain::DoesLockToVsync

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 54 · function

```
int8 FVulkanSwapChain::DoesLockToVsync()
```

AST · строки 54–54

```
54 Возвращает LockToVsync
```

<a id="sym-1600390"></a>

## FVulkanSwapChain::GetCachedSurfaceTransform

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 56 · function

```
VkSurfaceTransformFlagBitsKHR FVulkanSwapChain::GetCachedSurfaceTransform() const
```

AST · строки 56–56

```
56 Возвращает PreTransform
```

<a id="sym-1600391"></a>

## FVulkanSwapChain::ResetCurrentImageIndex

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 59 · function

```
void FVulkanSwapChain::ResetCurrentImageIndex()
```

Выполняет присваивание CurrentImageIndex из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в CurrentImageIndex значение -1
```

<a id="sym-1600392"></a>

## FVulkanSwapChain::AcquireImageIndex

Source/Runtime/VulkanRHI/Private/VulkanSwapChain.h, строка 97 · prototype

```
int32 FVulkanSwapChain::AcquireImageIndex(TRefCountPtr<FVulkanSemaphore> * OutSemaphore)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600381)

<a id="sym-1600393"></a>

## FVulkanFence::FVulkanFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 8 · function

```
FVulkanFence::FVulkanFence(FVulkanDevice & InDevice,FVulkanFenceManager & InOwner,bool bCreateSignaled)
```

AST · строки 8–16

```
9 Инициализирует — : State(bCreateSignaled ? FVulkanFence::EState::Signaled : FVulkanFence::EState::NotReady) , Owner(InOwner)
12 Объявляет — VkFenceCreateInfo Info;
13 Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_FENCE_CREATE_INFO)
14 Записывает в Info.flags значение bCreateSignaled ? VK_FENCE_CREATE_SIGNALED_BIT : 0
15 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateFence(InDevice.GetHandle(), &Info, VULKAN_CPU_ALLOCATOR, &Handle))
```

<a id="sym-1600394"></a>

## FVulkanFence::~FVulkanFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 18 · function

```
FVulkanFence::~FVulkanFence()
```

AST · строки 18–21

```
20 Вызывает checkf(Handle == VK_NULL_HANDLE, TEXT("Didn't get properly destroyed by FVulkanFenceManager!"))
```

<a id="sym-1600395"></a>

## FVulkanFenceManager::~FVulkanFenceManager

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 25 · function

```
FVulkanFenceManager::~FVulkanFenceManager()
```

AST · строки 25–28

```
27 Вызывает ensure(UsedFences.Num() == 0)
```

<a id="sym-1600396"></a>

## FVulkanFenceManager::DestroyFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 30 · function

```
void FVulkanFenceManager::DestroyFence(FVulkanFence * Fence)
```

AST · строки 30–36

```
33 Вызывает VulkanRHI::vkDestroyFence(Device.GetHandle(), Fence->GetHandle(), VULKAN_CPU_ALLOCATOR)
34 Записывает в Fence->Handle значение VK_NULL_HANDLE
35 Операция — delete Fence
```

<a id="sym-1600397"></a>

## FVulkanFenceManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 38 · function

```
void FVulkanFenceManager::Deinit()
```

AST · строки 38–46

```
40 Объявляет — FScopeLock Lock(&FenceLock);
41 Вызывает ensureMsgf(UsedFences.Num() == 0, TEXT("No all fences are done!"))
42 Перебор — for (FVulkanFence* Fence : FreeFences)
44   Вызывает DestroyFence(Fence)
```

<a id="sym-1600398"></a>

## FVulkanFenceManager::AllocateFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 48 · function

```
FVulkanFence * FVulkanFenceManager::AllocateFence(bool bCreateSignaled)
```

AST · строки 48–67

```
50 Объявляет — FScopeLock Lock(&FenceLock);
51 Если (FreeFences.Num() != 0)
53   Объявляет — FVulkanFence* Fence = FreeFences[0];
54   Вызывает FreeFences.RemoveAtSwap(0, EAllowShrinking::No)
55   Вызывает UsedFences.Add(Fence)
57   Если (bCreateSignaled)
59     Записывает в Fence->State значение FVulkanFence::EState::Signaled
61   Возвращает Fence
64 Объявляет — FVulkanFence* NewFence = new FVulkanFence(Device, *this, bCreateSignaled);
65 Вызывает UsedFences.Add(NewFence)
66 Возвращает NewFence
```

<a id="sym-1600399"></a>

## FVulkanFenceManager::ReleaseFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 70 · function

```
void FVulkanFenceManager::ReleaseFence(FVulkanFence * & Fence)
```

AST · строки 70–81

```
72 Объявляет — FScopeLock Lock(&FenceLock);
73 Вызывает ResetFence(Fence)
74 Вызывает UsedFences.RemoveSingleSwap(Fence, EAllowShrinking::No)
75 Ветка препроцессора — #if VULKAN_REUSE_FENCES
76   Вызывает FreeFences.Add(Fence)
77   Ветка препроцессора — #else
78     Вызывает DestroyFence(Fence)
80 Записывает в Fence значение nullptr
```

<a id="sym-1600400"></a>

## FVulkanFenceManager::WaitAndReleaseFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 83 · function

```
void FVulkanFenceManager::WaitAndReleaseFence(FVulkanFence * & Fence,uint64 TimeInNanoseconds)
```

AST · строки 83–95

```
85 Объявляет — FScopeLock Lock(&FenceLock);
86 Если (!Fence->IsSignaled())
88   Вызывает WaitForFence(Fence, TimeInNanoseconds)
91 Вызывает ResetFence(Fence)
92 Вызывает UsedFences.RemoveSingleSwap(Fence, EAllowShrinking::No)
93 Вызывает FreeFences.Add(Fence)
94 Записывает в Fence значение nullptr
```

<a id="sym-1600401"></a>

## FVulkanFenceManager::CheckFenceState

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 97 · function

```
bool FVulkanFenceManager::CheckFenceState(FVulkanFence * Fence)
```

AST · строки 97–117

```
99 Вызывает check(UsedFences.Contains(Fence))
100 Вызывает check(Fence->State == FVulkanFence::EState::NotReady)
101 Объявляет — const VkResult Result = VulkanRHI::vkGetFenceStatus(Device.GetHandle(), Fence->Handle);
102 Выбор ветви — switch (Result)
104   Ветка VK_SUCCESS
105     Записывает в Fence->State значение FVulkanFence::EState::Signaled
106     Возвращает true
108   Ветка VK_NOT_READY
109     Выходит из ближайшего цикла или switch — break;
111   Ветка default
112     Вызывает VERIFYVULKANRESULT(Result)
113     Выходит из ближайшего цикла или switch — break;
116 Возвращает false
```

<a id="sym-1600402"></a>

## FVulkanFenceManager::WaitForFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 119 · function

```
bool FVulkanFenceManager::WaitForFence(FVulkanFence * Fence,uint64 TimeInNanoseconds)
```

AST · строки 119–141

```
121 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
122   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanWaitFence)
125 Вызывает check(UsedFences.Contains(Fence))
126 Вызывает check(Fence->State == FVulkanFence::EState::NotReady)
127 Объявляет — VkResult Result = VulkanRHI::vkWaitForFences(Device.GetHandle(), 1, &Fence->Handle, true, TimeInNanoseconds);
128 Выбор ветви — switch (Result)
130   Ветка VK_SUCCESS
131     Записывает в Fence->State значение FVulkanFence::EState::Signaled
132     Возвращает true
133   Ветка VK_TIMEOUT
134     Выходит из ближайшего цикла или switch — break;
135   Ветка default
136     Вызывает VERIFYVULKANRESULT(Result)
137     Выходит из ближайшего цикла или switch — break;
140 Возвращает false
```

<a id="sym-1600403"></a>

## FVulkanFenceManager::WaitForAnyFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 143 · function

```
bool FVulkanFenceManager::WaitForAnyFence(TArrayView<FVulkanFence * > Fences,uint64 TimeInNanoseconds)
```

AST · строки 143–173

```
146 Объявляет — TArray<VkFence, TInlineAllocator<(int32)EVulkanQueueType::Count>> FenceHandles;
147 Перебор — for (FVulkanFence* Fence : Fences)
149   Если (Fence && !Fence->IsSignaled())
151     Вызывает check(UsedFences.Contains(Fence))
152     Вызывает FenceHandles.Add(Fence->GetHandle())
156 Объявляет — const VkResult Result = VulkanRHI::vkWaitForFences(Device.GetHandle(), FenceHandles.Num(), FenceHandles.GetData(), false, TimeInNanoseconds);
157 Выбор ветви — switch (Result)
159   Ветка VK_SUCCESS
160     Если (Fences.Num() == 1)
162       Записывает в Fences[0]->State значение FVulkanFence::EState::Signaled
164     Возвращает true
165   Ветка VK_TIMEOUT
166     Выходит из ближайшего цикла или switch — break;
167   Ветка default
168     Вызывает VERIFYVULKANRESULT(Result)
169     Выходит из ближайшего цикла или switch — break;
172 Возвращает false
```

<a id="sym-1600404"></a>

## FVulkanFenceManager::ResetFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 175 · function

```
void FVulkanFenceManager::ResetFence(FVulkanFence * Fence)
```

AST · строки 175–182

```
177 Если (Fence->State != FVulkanFence::EState::NotReady)
179   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkResetFences(Device.GetHandle(), 1, &Fence->Handle))
180   Записывает в Fence->State значение FVulkanFence::EState::NotReady
```

<a id="sym-1600405"></a>

## FVulkanSemaphore::FVulkanSemaphore

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 187 · function

```
FVulkanSemaphore::FVulkanSemaphore(FVulkanDevice & InDevice,EVulkanSemaphoreFlags InFlags,uint64 InInitialTimelineValue)
```

AST · строки 187–207

```
188 Инициализирует — : Device(InDevice) , SemaphoreHandle(VK_NULL_HANDLE) , Flags(InFlags)
193 Объявляет — VkSemaphoreCreateInfo CreateInfo;
194 Вызывает ZeroVulkanStruct(CreateInfo, VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO)
196 Объявляет — VkSemaphoreTypeCreateInfo TypeCreateInfo;
197 Если (IsTimeline())
199   Вызывает checkf(InDevice.GetOptionalExtensions().HasKHRTimelineSemaphore, TEXT("Trying to create timeline semaphore without device support!"))
200   Вызывает ZeroVulkanStruct(TypeCreateInfo, VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO)
201   Записывает в TypeCreateInfo.semaphoreType значение VK_SEMAPHORE_TYPE_TIMELINE
202   Записывает в TypeCreateInfo.initialValue значение (uint64_t)InInitialTimelineValue
203   Записывает в CreateInfo.pNext значение &TypeCreateInfo
206 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateSemaphore(Device.GetHandle(), &CreateInfo, VULKAN_CPU_ALLOCATOR, &SemaphoreHandle))
```

<a id="sym-1600406"></a>

## FVulkanSemaphore::FVulkanSemaphore

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 209 · function

```
FVulkanSemaphore::FVulkanSemaphore(FVulkanDevice & InDevice,const VkSemaphore & InExternalSemaphore)
```

AST · строки 209–213

```
210 Инициализирует — : Device(InDevice) , SemaphoreHandle(InExternalSemaphore) , Flags(EVulkanSemaphoreFlags::ExternallySignaled)
213 Пустое тело функции.
```

<a id="sym-1600407"></a>

## FVulkanSemaphore::~FVulkanSemaphore

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 215 · function

```
FVulkanSemaphore::~FVulkanSemaphore()
```

AST · строки 215–227

```
217 Вызывает check(SemaphoreHandle != VK_NULL_HANDLE)
218 Если (EnumHasAnyFlags(Flags, EVulkanSemaphoreFlags::ImmediateDeletion))
220   Вызывает VulkanRHI::vkDestroySemaphore(Device.GetHandle(), SemaphoreHandle, VULKAN_CPU_ALLOCATOR)
222 Иначе
222   Если (!IsExternallyOwned())
224     Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Semaphore, SemaphoreHandle)
226 Записывает в SemaphoreHandle значение VK_NULL_HANDLE
```

<a id="sym-1600408"></a>

## FVulkanSemaphore::WaitForTimelineSemaphoreValue

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 229 · function

```
bool FVulkanSemaphore::WaitForTimelineSemaphoreValue(uint64 Value,uint64 Timeout)
```

AST · строки 229–250

```
231 Вызывает checkf(IsTimeline(), TEXT("WaitForTimelineSemaphoreValue not available!  Semaphore was not created with EVulkanSemaphoreFlags::Timeline."))
232 Вызывает checkSlow(SemaphoreHandle != VK_NULL_HANDLE)
233 Объявляет — VkSemaphoreWaitInfo WaitInfo;
234 Вызывает ZeroVulkanStruct(WaitInfo, VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO)
235 Записывает в WaitInfo.semaphoreCount значение 1
236 Записывает в WaitInfo.pSemaphores значение &SemaphoreHandle
237 Записывает в WaitInfo.pValues значение (uint64_t*)&Value
238 Объявляет — const VkResult Result = VulkanRHI::vkWaitSemaphoresKHR(Device.GetHandle(), &WaitInfo, Timeout);
239 Выбор ветви — switch (Result)
241   Ветка VK_SUCCESS
242     Возвращает true
243   Ветка VK_TIMEOUT
244     Выходит из ближайшего цикла или switch — break;
245   Ветка default
246     Вызывает VERIFYVULKANRESULT(Result)
247     Выходит из ближайшего цикла или switch — break;
249 Возвращает false
```

<a id="sym-1600409"></a>

## FVulkanSemaphore::GetTimelineSemaphoreValue

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.cpp, строка 252 · function

```
void FVulkanSemaphore::GetTimelineSemaphoreValue(uint64 & OutValue)
```

AST · строки 252–270

```
254 Вызывает checkf(IsTimeline(), TEXT("GetTimelineSemaphoreValue not available!  Semaphore was not created with EVulkanSemaphoreFlags::Timeline."))
255 Объявляет — uint64_t TempValue = 0;
256 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkGetSemaphoreCounterValueKHR(Device.GetHandle(), SemaphoreHandle, &TempValue))
257 Если (TempValue != MAX_uint64)
259   Записывает в OutValue значение TempValue
261 Иначе
264   Объявляет — static int32 MessageCounter = 0;
265   Если (MessageCounter++ < 10)
267     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Timeline semaphore value is MAX_uint64 (this can happen when the device is lost).")
```

<a id="sym-1600410"></a>

## FVulkanFence::FVulkanFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 19 · prototype

```
FVulkanFence::FVulkanFence(FVulkanDevice & InDevice,FVulkanFenceManager & InOwner,bool bCreateSignaled)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600393)

<a id="sym-1600411"></a>

## FVulkanFence::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 21 · function

```
VkFence FVulkanFence::GetHandle() const
```

AST · строки 21–24

```
23 Возвращает Handle
```

<a id="sym-1600412"></a>

## FVulkanFence::IsSignaled

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 26 · function

```
bool FVulkanFence::IsSignaled() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Signaled.

AST · строки 26–29

```
28 Возвращает State == EState::Signaled
```

<a id="sym-1600413"></a>

## FVulkanFence::GetOwner

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 31 · function

```
FVulkanFenceManager & FVulkanFence::GetOwner()
```

Границы Ctags · строки 31–34

```
33 Возвращает Owner
```

<a id="sym-1600414"></a>

## FVulkanFence::~FVulkanFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 53 · prototype

```
FVulkanFence::~FVulkanFence()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600394)

Комментарий исходника

```
Only owner can delete!
```

<a id="sym-1600415"></a>

## FVulkanFenceManager::FVulkanFenceManager

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 60 · function

```
FVulkanFenceManager::FVulkanFenceManager(FVulkanDevice & InDevice)
```

AST · строки 60–63

```
61 Инициализирует — : Device(InDevice)
62 Пустое тело функции.
```

<a id="sym-1600416"></a>

## FVulkanFenceManager::~FVulkanFenceManager

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 64 · prototype

```
FVulkanFenceManager::~FVulkanFenceManager()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600395)

<a id="sym-1600417"></a>

## FVulkanFenceManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 66 · prototype

```
void FVulkanFenceManager::Deinit()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600397)

<a id="sym-1600418"></a>

## FVulkanFenceManager::AllocateFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 68 · prototype

```
FVulkanFence * FVulkanFenceManager::AllocateFence(bool bCreateSignaled=false)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600398)

<a id="sym-1600419"></a>

## FVulkanFenceManager::IsFenceSignaled

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 70 · function

```
bool FVulkanFenceManager::IsFenceSignaled(FVulkanFence * Fence)
```

AST · строки 70–78

```
72 Если (Fence->IsSignaled())
74   Возвращает true
77 Возвращает CheckFenceState(Fence)
```

<a id="sym-1600420"></a>

## FVulkanFenceManager::WaitForAnyFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 81 · prototype

```
bool FVulkanFenceManager::WaitForAnyFence(TArrayView<FVulkanFence * > Fences,uint64 TimeInNanoseconds)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600403)

Комментарий исходника

```
Returns false if it timed out
```

<a id="sym-1600421"></a>

## FVulkanFenceManager::WaitForFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 82 · prototype

```
bool FVulkanFenceManager::WaitForFence(FVulkanFence * Fence,uint64 TimeInNanoseconds)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600402)

<a id="sym-1600422"></a>

## FVulkanFenceManager::ResetFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 84 · prototype

```
void FVulkanFenceManager::ResetFence(FVulkanFence * Fence)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600404)

<a id="sym-1600423"></a>

## FVulkanFenceManager::ReleaseFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 87 · prototype

```
void FVulkanFenceManager::ReleaseFence(FVulkanFence * & Fence)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600399)

Комментарий исходника

```
Sets it to nullptr
```

<a id="sym-1600424"></a>

## FVulkanFenceManager::WaitAndReleaseFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 90 · prototype

```
void FVulkanFenceManager::WaitAndReleaseFence(FVulkanFence * & Fence,uint64 TimeInNanoseconds)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600400)

Комментарий исходника

```
Sets it to nullptr
```

<a id="sym-1600425"></a>

## FVulkanFenceManager::CheckFenceState

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 99 · prototype

```
bool FVulkanFenceManager::CheckFenceState(FVulkanFence * Fence)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600401)

Комментарий исходника

```
Returns true if signaled
```

<a id="sym-1600426"></a>

## FVulkanFenceManager::DestroyFence

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 101 · prototype

```
void FVulkanFenceManager::DestroyFence(FVulkanFence * Fence)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600396)

<a id="sym-1600427"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 125 · prototype

```
ENUM_CLASS_FLAGS(EVulkanSemaphoreFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1600428"></a>

## FVulkanSemaphore::FVulkanSemaphore

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 132 · prototype

```
FVulkanSemaphore::FVulkanSemaphore(FVulkanDevice & InDevice,EVulkanSemaphoreFlags InFlags=EVulkanSemaphoreFlags::None,uint64 InInitialTimelineValue=0)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600405)

<a id="sym-1600429"></a>

## FVulkanSemaphore::FVulkanSemaphore

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 133 · prototype

```
FVulkanSemaphore::FVulkanSemaphore(FVulkanDevice & InDevice,const VkSemaphore & InExternalSemaphore)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600406)

<a id="sym-1600430"></a>

## FVulkanSemaphore::~FVulkanSemaphore

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 134 · prototype

```
FVulkanSemaphore::~FVulkanSemaphore()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600407)

<a id="sym-1600431"></a>

## FVulkanSemaphore::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 136 · function

```
VkSemaphore FVulkanSemaphore::GetHandle() const
```

AST · строки 136–139

```
138 Возвращает SemaphoreHandle
```

<a id="sym-1600432"></a>

## FVulkanSemaphore::IsExternallyOwned

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 141 · function

```
bool FVulkanSemaphore::IsExternallyOwned() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EVulkanSemaphoreFlags::ExternallyOwned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает EnumHasAnyFlags(Flags, EVulkanSemaphoreFlags::ExternallyOwned)
```

<a id="sym-1600433"></a>

## FVulkanSemaphore::IsExternallySignaled

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 146 · function

```
bool FVulkanSemaphore::IsExternallySignaled() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EVulkanSemaphoreFlags::ExternallySignaled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает EnumHasAnyFlags(Flags, EVulkanSemaphoreFlags::ExternallySignaled)
```

<a id="sym-1600434"></a>

## FVulkanSemaphore::IsExternallyWaited

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 151 · function

```
bool FVulkanSemaphore::IsExternallyWaited() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EVulkanSemaphoreFlags::ExternallyWaited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает EnumHasAnyFlags(Flags, EVulkanSemaphoreFlags::ExternallyWaited)
```

<a id="sym-1600435"></a>

## FVulkanSemaphore::IsTimeline

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 156 · function

```
bool FVulkanSemaphore::IsTimeline() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EVulkanSemaphoreFlags::Timeline. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает EnumHasAnyFlags(Flags, EVulkanSemaphoreFlags::Timeline)
```

<a id="sym-1600436"></a>

## FVulkanSemaphore::GetTimelineSemaphoreValue

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 161 · prototype

```
void FVulkanSemaphore::GetTimelineSemaphoreValue(uint64 & OutValue)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600409)

<a id="sym-1600437"></a>

## FVulkanSemaphore::WaitForTimelineSemaphoreValue

Source/Runtime/VulkanRHI/Private/VulkanSynchronization.h, строка 162 · prototype

```
bool FVulkanSemaphore::WaitForTimelineSemaphoreValue(uint64 Value,uint64 Timeout)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600408)

<a id="sym-1600438"></a>

## GetMemoryTagForTextureFlags

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 60 · function

```
ELLMTagVulkan GetMemoryTagForTextureFlags(ETextureCreateFlags UEFlags)
```

AST · строки 60–64

```
62 Объявляет — bool bRenderTarget = EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilTargetable);
63 Возвращает bRenderTarget ? ELLMTagVulkan::VulkanRenderTargets : ELLMTagVulkan::VulkanTextures
```

<a id="sym-1600439"></a>

## GetVulkanStatEnum

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 78 · function

```
TStatId GetVulkanStatEnum(bool bIsCube,bool bIs3D,bool bIsRT)
```

AST · строки 78–116

```
80 Ветка препроцессора — #if STATS
81   Если (bIsRT == false)
84     Если (bIsCube)
86       Возвращает GET_STATID(STAT_TextureMemoryCube)
88     Иначе
88       Если (bIs3D)
90         Возвращает GET_STATID(STAT_TextureMemory3D)
92       Иначе
94         Возвращает GET_STATID(STAT_TextureMemory2D)
97   Иначе
100     Если (bIsCube)
102       Возвращает GET_STATID(STAT_RenderTargetMemoryCube)
104     Иначе
104       Если (bIs3D)
106         Возвращает GET_STATID(STAT_RenderTargetMemory3D)
108       Иначе
110         Возвращает GET_STATID(STAT_RenderTargetMemory2D)
113   Ветка препроцессора — #else
114     Возвращает TStatId()
```

<a id="sym-1600440"></a>

## ChooseVRSLayout

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 118 · function

```
VkImageLayout ChooseVRSLayout()
```

AST · строки 118–131

```
120 Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
122   Возвращает VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
124 Иначе
124   Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
126     Возвращает VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
129 Вызывает checkNoEntry()
130 Возвращает VK_IMAGE_LAYOUT_UNDEFINED
```

<a id="sym-1600441"></a>

## GetInitialLayoutFromRHIAccess

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 133 · function

```
VkImageLayout GetInitialLayoutFromRHIAccess(ERHIAccess RHIAccess,bool bIsDepthStencilTarget,bool bSupportReadOnlyOptimal)
```

AST · строки 133–182

```
135 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::RTV))
137   Возвращает VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
140 Если (RHIAccess == ERHIAccess::Present)
142   Возвращает VK_IMAGE_LAYOUT_PRESENT_SRC_KHR
145 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::DSVWrite))
147   Возвращает VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
150 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::DSVRead))
152   Возвращает VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
155 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::SRVMask))
157   Если (bIsDepthStencilTarget)
159     Возвращает VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
162   Возвращает bSupportReadOnlyOptimal ? VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL : VK_IMAGE_LAYOUT_GENERAL
165 Если (EnumHasAnyFlags(RHIAccess, ERHIAccess::UAVMask))
167   Возвращает VK_IMAGE_LAYOUT_GENERAL
170 Выбор ветви — switch (RHIAccess)
172   Ветка ERHIAccess::Unknown
172     Возвращает VK_IMAGE_LAYOUT_UNDEFINED
173   Ветка ERHIAccess::Discard
173     Возвращает VK_IMAGE_LAYOUT_UNDEFINED
174   Ветка ERHIAccess::CPURead
174     Возвращает VK_IMAGE_LAYOUT_UNDEFINED
175   Ветка ERHIAccess::CopySrc
175     Возвращает VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
176   Ветка ERHIAccess::CopyDest
176     Возвращает VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
177   Ветка ERHIAccess::ShadingRateSource
177     Возвращает ChooseVRSLayout()
180 Вызывает checkf(false, TEXT("Invalid initial access %d"), RHIAccess)
181 Возвращает VK_IMAGE_LAYOUT_UNDEFINED
```

<a id="sym-1600442"></a>

## UpdateVulkanTextureStats

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 184 · function

```
void UpdateVulkanTextureStats(const FRHITextureDesc & TextureDesc,uint64 TextureSize,bool bAllocating)
```

AST · строки 184–188

```
186 Объявляет — const bool bOnlyStreamableTexturesInTexturePool = false;
187 Вызывает UE::RHICore::UpdateGlobalTextureStats(TextureDesc, TextureSize, bOnlyStreamableTexturesInTexturePool, bAllocating)
```

<a id="sym-1600443"></a>

## VulkanTextureAllocated

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 190 · function

```
void VulkanTextureAllocated(const FRHITextureDesc & TextureDesc,uint64 Size)
```

Передаёт управление UpdateVulkanTextureStats с аргументами TextureDesc, Size, true. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает UpdateVulkanTextureStats(TextureDesc, Size, true)
```

<a id="sym-1600444"></a>

## VulkanTextureDestroyed

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 195 · function

```
void VulkanTextureDestroyed(const FRHITextureDesc & TextureDesc,uint64 Size)
```

Передаёт управление UpdateVulkanTextureStats с аргументами TextureDesc, Size, false. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает UpdateVulkanTextureStats(TextureDesc, Size, false)
```

<a id="sym-1600445"></a>

## FVulkanTexture::InternalLockWrite

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 200 · function

```
void FVulkanTexture::InternalLockWrite(FVulkanContextCommon & Context,FVulkanTexture * Surface,const VkBufferImageCopy & Region,VulkanRHI::FStagingBuffer * StagingBuffer,bool bNeedsTransitions)
```

AST · строки 200–231

```
202 Объявляет — FVulkanCommandBuffer* CmdBuffer = Context.GetActiveCmdBuffer();
203 Вызывает ensure(CmdBuffer->IsOutsideRenderPass())
204 Объявляет — VkCommandBuffer StagingCommandBuffer = CmdBuffer->GetHandle();
206 Объявляет — const VkImageSubresourceLayers& ImageSubresource = Region.imageSubresource;
207 Объявляет — const VkImageSubresourceRange SubresourceRange = FVulkanPipelineBarrier::MakeSubresourceRange(ImageSubresource.aspectMask, ImageSubresource.mipLevel, 1, ImageSubresource.baseArrayLayer, ImageSubresource.layerCount);
210 Если (bNeedsTransitions)
212   Объявляет — FVulkanPipelineBarrier Barrier;
213   Вызывает Barrier.AddImageLayoutTransition(Surface->Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, SubresourceRange)
214   Вызывает Barrier.Execute(CmdBuffer)
217 Вызывает VulkanRHI::vkCmdCopyBufferToImage(StagingCommandBuffer, StagingBuffer->GetHandle(), Surface->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &Region)
219 Если (bNeedsTransitions)
221   Объявляет — const bool bIsTargetable = EnumHasAnyFlags(Surface->GetDesc().Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable);
222   Объявляет — const ERHIAccess DefaultAccess = RHIGetDefaultResourceState(Surface->GetDesc().Flags, false);
223   Объявляет — const VkImageLayout DestLayout = GetInitialLayoutFromRHIAccess(DefaultAccess, bIsTargetable && Surface->IsDepthOrStencilAspect(), Surface->SupportsSampling());
225   Объявляет — FVulkanPipelineBarrier Barrier;
226   Вызывает Barrier.AddImageLayoutTransition(Surface->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, DestLayout, SubresourceRange)
227   Вызывает Barrier.Execute(CmdBuffer)
230 Вызывает Surface->Device->GetStagingManager().ReleaseBuffer(&Context, StagingBuffer)
```

<a id="sym-1600446"></a>

## FVulkanTexture::ErrorInvalidViewType

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 233 · function

```
void FVulkanTexture::ErrorInvalidViewType() const
```

AST · строки 233–236

```
235 Вызывает UE_LOGF(LogVulkanRHI, Error, "Invalid ViewType %ls", VK_TYPE_TO_STRING(VkImageViewType, GetViewType()))
```

<a id="sym-1600447"></a>

## GetUsageFlagsFromCreateFlags

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 239 · function

```
VkImageUsageFlags GetUsageFlagsFromCreateFlags(FVulkanDevice & InDevice,const ETextureCreateFlags & UEFlags)
```

AST · строки 239–296

```
241 Объявляет — VkImageUsageFlags UsageFlags = VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_SAMPLED_BIT;
243 Если (EnumHasAnyFlags(UEFlags, TexCreate_Presentable))
245   Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_STORAGE_BIT
247 Иначе
247   Если (EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable))
249     Если (EnumHasAllFlags(UEFlags, TexCreate_InputAttachmentRead))
251       Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT
253     Обновляет UsageFlags операцией |= с (EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable) ? VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT : VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT)
254     Если (EnumHasAllFlags(UEFlags, TexCreate_Memoryless) && InDevice.GetDeviceMemoryManager().SupportsMemoryless())
256       Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT
258       Обновляет UsageFlags операцией &= с ~(VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_SAMPLED_BIT)
261   Иначе
261     Если (EnumHasAnyFlags(UEFlags, TexCreate_DepthStencilResolveTarget))
263       Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
265     Иначе
265       Если (EnumHasAnyFlags(UEFlags, TexCreate_ResolveTargetable))
267         Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
269       Иначе
269         Если (InDevice.GetOptionalExtensions().HasEXTHostImageCopy)
272           Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_HOST_TRANSFER_BIT
275 Если (EnumHasAnyFlags(UEFlags, TexCreate_Foveation) && ValidateShadingRateDataType())
277   Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
279     Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
282   Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
284     Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_FRAGMENT_DENSITY_MAP_BIT_EXT
288 Если (EnumHasAnyFlags(UEFlags, TexCreate_UAV))
291   Вызывает ensure(!EnumHasAnyFlags(UEFlags, TexCreate_Memoryless))
292   Обновляет UsageFlags операцией |= с VK_IMAGE_USAGE_STORAGE_BIT
295 Возвращает UsageFlags
```

<a id="sym-1600448"></a>

## FVulkanTexture::GenerateImageCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 300 · function

```
void FVulkanTexture::GenerateImageCreateInfo(FImageCreateInfo & OutImageCreateInfo,FVulkanDevice & InDevice,const FRHITextureDesc & InDesc,VkFormat * OutStorageFormat,VkFormat * OutViewFormat,bool bForceLinearTexture)
```

AST · строки 300–625

```
308 Объявляет — const VkPhysicalDeviceProperties& DeviceProperties = InDevice.GetDeviceProperties();
309 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InDesc.Format];
310 Объявляет — VkFormat TextureFormat = (VkFormat)FormatInfo.PlatformFormat;
312 Объявляет — const ETextureCreateFlags UEFlags = InDesc.Flags;
313 Если (EnumHasAnyFlags(UEFlags, TexCreate_CPUReadback))
315   Записывает в bForceLinearTexture значение true
319 Если (IsRHIDeviceAMD() && (InDesc.Format == PF_R32_UINT && UEFlags == (TexCreate_ShaderResource | TexCreate_UAV | TexCreate_AtomicCompatible)))
321   Записывает в bForceLinearTexture значение true
324 Вызывает checkf(TextureFormat != VK_FORMAT_UNDEFINED, TEXT("PixelFormat %d, is not supported for images"), (int32)InDesc.Format)
325 Объявляет — VkImageCreateInfo& ImageCreateInfo = OutImageCreateInfo.ImageCreateInfo;
326 Вызывает ZeroVulkanStruct(ImageCreateInfo, VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO)
328 Объявляет — const VkImageViewType ResourceType = UETextureDimensionToVkImageViewType(InDesc.Dimension);
329 Выбор ветви — switch(ResourceType)
331   Ветка VK_IMAGE_VIEW_TYPE_1D
332     Записывает в ImageCreateInfo.imageType значение VK_IMAGE_TYPE_1D
333     Вызывает check((uint32)InDesc.Extent.X <= DeviceProperties.limits.maxImageDimension1D)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка VK_IMAGE_VIEW_TYPE_CUBE
336   Ветка VK_IMAGE_VIEW_TYPE_CUBE_ARRAY
337     Вызывает check(InDesc.Extent.X == InDesc.Extent.Y)
338     Вызывает check((uint32)InDesc.Extent.X <= DeviceProperties.limits.maxImageDimensionCube)
339     Вызывает check((uint32)InDesc.Extent.Y <= DeviceProperties.limits.maxImageDimensionCube)
340     Записывает в ImageCreateInfo.imageType значение VK_IMAGE_TYPE_2D
341     Выходит из ближайшего цикла или switch — break;
342   Ветка VK_IMAGE_VIEW_TYPE_2D
343   Ветка VK_IMAGE_VIEW_TYPE_2D_ARRAY
344     Вызывает check((uint32)InDesc.Extent.X <= DeviceProperties.limits.maxImageDimension2D)
345     Вызывает check((uint32)InDesc.Extent.Y <= DeviceProperties.limits.maxImageDimension2D)
346     Записывает в ImageCreateInfo.imageType значение VK_IMAGE_TYPE_2D
347     Выходит из ближайшего цикла или switch — break;
348   Ветка VK_IMAGE_VIEW_TYPE_3D
349     Вызывает check((uint32)InDesc.Extent.Y <= DeviceProperties.limits.maxImageDimension3D)
350     Записывает в ImageCreateInfo.imageType значение VK_IMAGE_TYPE_3D
351     Выходит из ближайшего цикла или switch — break;
352   Ветка default
353     Вызывает checkf(false, TEXT("Unhandled image type %d"), (int32)ResourceType)
354     Выходит из ближайшего цикла или switch — break;
357 Объявляет — VkFormat srgbFormat = UEToVkTextureFormat(InDesc.Format, EnumHasAllFlags(UEFlags, TexCreate_SRGB));
358 Объявляет — VkFormat nonSrgbFormat = UEToVkTextureFormat(InDesc.Format, false);
360 Записывает в ImageCreateInfo.format значение EnumHasAnyFlags(UEFlags, TexCreate_UAV) ? nonSrgbFormat : srgbFormat
362 Вызывает checkf(ImageCreateInfo.format != VK_FORMAT_UNDEFINED, TEXT("Pixel Format %d not defined!"), (int32)InDesc.Format)
363 Если (OutViewFormat)
365   Записывает в *OutViewFormat значение srgbFormat
367 Если (OutStorageFormat)
369   Записывает в *OutStorageFormat значение nonSrgbFormat
372 Записывает в ImageCreateInfo.extent.width значение InDesc.Extent.X
373 Записывает в ImageCreateInfo.extent.height значение InDesc.Extent.Y
374 Записывает в ImageCreateInfo.extent.depth значение ResourceType == VK_IMAGE_VIEW_TYPE_3D ? InDesc.Depth : 1
375 Записывает в ImageCreateInfo.mipLevels значение InDesc.NumMips
376 Объявляет — const uint32 LayerCount = (ResourceType == VK_IMAGE_VIEW_TYPE_CUBE || ResourceType == VK_IMAGE_VIEW_TYPE_CUBE_ARRAY) ? 6 : 1;
377 Записывает в ImageCreateInfo.arrayLayers значение InDesc.ArraySize * LayerCount
378 Вызывает check(ImageCreateInfo.arrayLayers <= DeviceProperties.limits.maxImageArrayLayers)
380 Записывает в ImageCreateInfo.flags значение (ResourceType == VK_IMAGE_VIEW_TYPE_CUBE || ResourceType == VK_IMAGE_VIEW_TYPE_CUBE_ARRAY) ? VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT : 0
382 Если (EnumHasAnyFlags(UEFlags, TexCreate_ReservedResource))
384   Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_SPARSE_BINDING_BIT
387 Объявляет — const bool bHasUAVFormat = (InDesc.UAVFormat != PF_Unknown && InDesc.UAVFormat != InDesc.Format);
388 Объявляет — const bool bNeedsMutableFormat = (EnumHasAllFlags(UEFlags, TexCreate_SRGB) || (InDesc.Format == PF_R64_UINT) || bHasUAVFormat || !InDesc.AliasableFormats.IsEmpty());
389 Если (bNeedsMutableFormat)
391   Если (InDevice.GetOptionalExtensions().HasKHRImageFormatList)
393     Объявляет — VkImageFormatListCreateInfoKHR& ImageFormatListCreateInfo = OutImageCreateInfo.ImageFormatListCreateInfo;
394     Вызывает ZeroVulkanStruct(ImageFormatListCreateInfo, VK_STRUCTURE_TYPE_IMAGE_FORMAT_LIST_CREATE_INFO_KHR)
395     Записывает в ImageFormatListCreateInfo.pNext значение ImageCreateInfo.pNext
396     Записывает в ImageCreateInfo.pNext значение &ImageFormatListCreateInfo
399     Если (EnumHasAllFlags(UEFlags, TexCreate_SRGB) && (nonSrgbFormat != srgbFormat))
401       Вызывает OutImageCreateInfo.FormatsUsed.Add(nonSrgbFormat)
402       Вызывает OutImageCreateInfo.FormatsUsed.Add(srgbFormat)
406     Если (InDesc.Format == PF_R64_UINT)
408       Вызывает OutImageCreateInfo.FormatsUsed.AddUnique(nonSrgbFormat)
409       Вызывает OutImageCreateInfo.FormatsUsed.AddUnique(UEToVkTextureFormat(PF_R32G32_UINT, false))
412     Если (bHasUAVFormat)
414       Вызывает OutImageCreateInfo.FormatsUsed.AddUnique(nonSrgbFormat)
415       Вызывает OutImageCreateInfo.FormatsUsed.AddUnique(UEToVkTextureFormat(InDesc.UAVFormat, false))
418     Перебор — for (EPixelFormat AliasPixelFormat : InDesc.AliasableFormats)
420       Объявляет — const VkFormat AliasFormat = UEToVkTextureFormat(AliasPixelFormat, false);
421       Если (ImageCreateInfo.format != AliasFormat)
423         Вызывает OutImageCreateInfo.FormatsUsed.AddUnique(AliasFormat)
427     Записывает в ImageFormatListCreateInfo.pViewFormats значение OutImageCreateInfo.FormatsUsed.GetData()
428     Записывает в ImageFormatListCreateInfo.viewFormatCount значение OutImageCreateInfo.FormatsUsed.Num()
431   Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT
432   Если (bHasUAVFormat && IsAnyBlockCompressedPixelFormat(InDesc.Format) && !IsAnyBlockCompressedPixelFormat(InDesc.UAVFormat))
434     Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT
438 Если ((ImageCreateInfo.imageType == VK_IMAGE_TYPE_3D) && !EnumHasAnyFlags(UEFlags, TexCreate_ReservedResource))
440   Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT
443 Если (InDevice.GetOptionalExtensions().HasEXTFragmentDensityMapOffset && GRHISupportsVariableRateShadingImageOffsets)
445   Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_FRAGMENT_DENSITY_MAP_OFFSET_BIT_EXT
448 Записывает в ImageCreateInfo.tiling значение bForceLinearTexture ? VK_IMAGE_TILING_LINEAR : GVulkanViewTypeTilingMode[ResourceType]
449 Если (EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilResolveTarget))
451   Записывает в ImageCreateInfo.tiling значение VK_IMAGE_TILING_OPTIMAL
454 Записывает в ImageCreateInfo.usage значение GetUsageFlagsFromCreateFlags(InDevice, UEFlags)
456 Если (EnumHasAnyFlags(UEFlags, TexCreate_External))
458   Объявляет — VkExternalMemoryImageCreateInfoKHR& ExternalMemImageCreateInfo = OutImageCreateInfo.ExternalMemImageCreateInfo;
459   Вызывает ZeroVulkanStruct(ExternalMemImageCreateInfo, VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO_KHR)
460   Ветка препроцессора — #if PLATFORM_WINDOWS
461     Записывает в ExternalMemImageCreateInfo.handleTypes значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT_KHR
462     Ветка препроцессора — #else
463       Записывает в ExternalMemImageCreateInfo.handleTypes значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT_KHR
465   Записывает в ExternalMemImageCreateInfo.pNext значение ImageCreateInfo.pNext
466   Записывает в ImageCreateInfo.pNext значение &ExternalMemImageCreateInfo
470 Записывает в ImageCreateInfo.sharingMode значение VK_SHARING_MODE_EXCLUSIVE
471 Записывает в ImageCreateInfo.queueFamilyIndexCount значение 0
472 Записывает в ImageCreateInfo.pQueueFamilyIndices значение nullptr
474 Объявляет — uint8 NumSamples = InDesc.NumSamples;
475 Если (ImageCreateInfo.tiling == VK_IMAGE_TILING_LINEAR && NumSamples > 1)
477   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Not allowed to create Linear textures with %d samples, reverting to 1 sample", NumSamples)
478   Записывает в NumSamples значение 1
481 Выбор ветви — switch (NumSamples)
483   Ветка 1
484     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_1_BIT
485     Выходит из ближайшего цикла или switch — break;
486   Ветка 2
487     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_2_BIT
488     Выходит из ближайшего цикла или switch — break;
489   Ветка 4
490     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_4_BIT
491     Выходит из ближайшего цикла или switch — break;
492   Ветка 8
493     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_8_BIT
494     Выходит из ближайшего цикла или switch — break;
495   Ветка 16
496     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_16_BIT
497     Выходит из ближайшего цикла или switch — break;
498   Ветка 32
499     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_32_BIT
500     Выходит из ближайшего цикла или switch — break;
501   Ветка 64
502     Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_64_BIT
503     Выходит из ближайшего цикла или switch — break;
504   Ветка default
505     Вызывает checkf(0, TEXT("Unsupported number of samples %d"), NumSamples)
506     Выходит из ближайшего цикла или switch — break;
509 Вызывает FVulkanPlatform::SetImageMemoryRequirementWorkaround(ImageCreateInfo)
511 Объявляет — const VkFormatProperties& FormatProperties = InDevice.GetFormatProperties(ImageCreateInfo.format);
512 Объявляет — const VkFormatFeatureFlags FormatFlags = ImageCreateInfo.tiling == VK_IMAGE_TILING_LINEAR ? FormatProperties.linearTilingFeatures : FormatProperties.optimalTilingFeatures;
516 Если (!VKHasAnyFlags(FormatFlags, VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT))
519   Вызывает check(EnumHasAnyFlags(UEFlags, TexCreate_UAV | TexCreate_CPUReadback))
520   Обновляет ImageCreateInfo.usage операцией &= с ~VK_IMAGE_USAGE_SAMPLED_BIT
523 Если (bHasUAVFormat)
525   Объявляет — const VkFormat UAVFormat = UEToVkTextureFormat(InDesc.UAVFormat, false);
526   Объявляет — const VkFormatProperties& UAVFormatProperties = InDevice.GetFormatProperties(UAVFormat);
527   Объявляет — const VkFormatFeatureFlags UAVFormatFlags = ImageCreateInfo.tiling == VK_IMAGE_TILING_LINEAR ? UAVFormatProperties.linearTilingFeatures : UAVFormatProperties.optimalTilingFeatures;
531   Вызывает ensure((UAVFormatFlags & VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT) != 0)
534 Если (!VKHasAnyFlags(FormatFlags, VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT))
536   Вызывает ensure((ImageCreateInfo.usage & VK_IMAGE_USAGE_STORAGE_BIT) == 0 || bHasUAVFormat)
537   Если (bHasUAVFormat)
539     Обновляет ImageCreateInfo.flags операцией |= с VK_IMAGE_CREATE_EXTENDED_USAGE_BIT
541   Иначе
543     Обновляет ImageCreateInfo.usage операцией &= с ~VK_IMAGE_USAGE_STORAGE_BIT
547 Если (!VKHasAnyFlags(FormatFlags, VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT))
549   Вызывает ensure((ImageCreateInfo.usage & VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT) == 0)
550   Обновляет ImageCreateInfo.usage операцией &= с ~VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
553 Если (!VKHasAnyFlags(FormatFlags, VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT))
555   Вызывает ensure((ImageCreateInfo.usage & VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT) == 0)
556   Обновляет ImageCreateInfo.usage операцией &= с ~VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
559 Если (!VKHasAnyFlags(FormatFlags, VK_FORMAT_FEATURE_TRANSFER_SRC_BIT))
562   Обновляет ImageCreateInfo.usage операцией &= с ~VK_IMAGE_USAGE_TRANSFER_SRC_BIT
565 Если (!VKHasAnyFlags(FormatFlags, VK_FORMAT_FEATURE_TRANSFER_DST_BIT))
568   Обновляет ImageCreateInfo.usage операцией &= с ~VK_IMAGE_USAGE_TRANSFER_DST_BIT
571 Если (GVulkanDepthStencilForceStorageBit && EnumHasAnyFlags(UEFlags, TexCreate_DepthStencilTargetable) && (TextureFormat != VK_FORMAT_D16_UNORM && TextureFormat != VK_FORMAT_D32_SFLOAT))
573   Обновляет ImageCreateInfo.usage операцией |= с VK_IMAGE_USAGE_STORAGE_BIT
576 Вызывает ZeroVulkanStruct(OutImageCreateInfo.CompressionControl, VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT)
577 Записывает в OutImageCreateInfo.CompressionFixedRateFlags значение 0
579 Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_LossyCompression | TexCreate_LossyCompressionLowBitrate) && InDevice.GetOptionalExtensions().HasEXTImageCompressionControl)
581   Объявляет — VkImageCompressionControlEXT& CompressionControl = OutImageCreateInfo.CompressionControl;
582   Записывает в CompressionControl значение VkImageCompressionControlEXT{ VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT }
583   Записывает в CompressionControl.flags значение VK_IMAGE_COMPRESSION_FIXED_RATE_DEFAULT_EXT
585   Объявляет — VkImageCompressionPropertiesEXT ImageCompressionProperties{ VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_PROPERTIES_EXT };
586   Объявляет — VkImageFormatProperties2 ImageFormatProperties{ VK_STRUCTURE_TYPE_IMAGE_FORMAT_PROPERTIES_2 };
587   Записывает в ImageFormatProperties.pNext значение &ImageCompressionProperties
589   Объявляет — VkPhysicalDeviceImageFormatInfo2 ImageFormatInfo{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_FORMAT_INFO_2 };
590   Записывает в ImageFormatInfo.pNext значение &CompressionControl
591   Записывает в ImageFormatInfo.format значение ImageCreateInfo.format
592   Записывает в ImageFormatInfo.type значение ImageCreateInfo.imageType
593   Записывает в ImageFormatInfo.tiling значение ImageCreateInfo.tiling
594   Записывает в ImageFormatInfo.usage значение ImageCreateInfo.usage
595   Записывает в ImageFormatInfo.flags значение ImageCreateInfo.flags
597   Если (VulkanRHI::vkGetPhysicalDeviceImageFormatProperties2(InDevice.GetPhysicalHandle(), &ImageFormatInfo, &ImageFormatProperties) == VK_SUCCESS)
599     Если (ImageCompressionProperties.imageCompressionFlags == VK_IMAGE_COMPRESSION_FIXED_RATE_EXPLICIT_EXT)
601       Записывает в CompressionControl.pNext значение ImageCreateInfo.pNext
602       Записывает в ImageCreateInfo.pNext значение &CompressionControl
604       Если (EnumHasAllFlags(InDesc.Flags, TexCreate_LossyCompressionLowBitrate) && ImageCompressionProperties.imageCompressionFixedRateFlags)
606         Записывает в CompressionControl.flags значение VK_IMAGE_COMPRESSION_FIXED_RATE_EXPLICIT_EXT
607         Записывает в OutImageCreateInfo.CompressionFixedRateFlags значение 1 << FMath::CountTrailingZeros(ImageCompressionProperties.imageCompressionFixedRateFlags)
608         Записывает в CompressionControl.compressionControlPlaneCount значение 1
609         Записывает в CompressionControl.pFixedRateFlags значение &OutImageCreateInfo.CompressionFixedRateFlags
615 Если (InDevice.HasMultipleQueues() && (GVulkanAllowConcurrentImage != 0))
617   Записывает в ImageCreateInfo.sharingMode значение VK_SHARING_MODE_CONCURRENT
618   Записывает в ImageCreateInfo.queueFamilyIndexCount значение InDevice.GetActiveQueueFamilies().Num()
619   Записывает в ImageCreateInfo.pQueueFamilyIndices значение (uint32_t*)InDevice.GetActiveQueueFamilies().GetData()
621 Иначе
623   Записывает в ImageCreateInfo.sharingMode значение VK_SHARING_MODE_EXCLUSIVE
```

<a id="sym-1600449"></a>

## FVulkanTexture::InternalMoveSurface

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 627 · function

```
void FVulkanTexture::InternalMoveSurface(FVulkanDevice & InDevice,FVulkanCommandListContext & Context,VulkanRHI::FVulkanAllocation & DestAllocation)
```

AST · строки 627–723

```
629 Объявляет — FImageCreateInfo ImageCreateInfo;
630 Объявляет — const FRHITextureDesc& Desc = GetDesc();
631 Вызывает FVulkanTexture::GenerateImageCreateInfo(ImageCreateInfo, InDevice, Desc, &StorageFormat, &ViewFormat)
633 Объявляет — VkImage MovedImage;
634 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo.ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &MovedImage))
635 Вызывает checkf(Tiling == ImageCreateInfo.ImageCreateInfo.tiling, TEXT("Move has changed image tiling:  before [%s] != after [%s]"), VK_TYPE_TO_STRING(VkImageTiling, Tiling), VK_TYPE_TO_STRING(VkImageTiling, ImageCreateInfo.ImageCreateInfo.tiling))
637 Объявляет — const ETextureCreateFlags UEFlags = Desc.Flags;
638 Объявляет — const bool bRenderTarget = EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable);
639 Объявляет — const bool bCPUReadback = EnumHasAnyFlags(UEFlags, TexCreate_CPUReadback);
640 Объявляет — const bool bMemoryless = EnumHasAnyFlags(UEFlags, TexCreate_Memoryless);
641 Объявляет — const bool bExternal = EnumHasAnyFlags(UEFlags, TexCreate_External);
642 Вызывает checkf(!bCPUReadback, TEXT("Move of CPUReadback surfaces not currently supported.   UEFlags=0x%x"), (int32)UEFlags)
643 Вызывает checkf(!bMemoryless || !InDevice.GetDeviceMemoryManager().SupportsMemoryless(), TEXT("Move of Memoryless surfaces not currently supported.   UEFlags=0x%x"), (int32)UEFlags)
644 Вызывает checkf(!bExternal, TEXT("Move of external memory not supported. UEFlags=0x%x"), (int32)UEFlags)
646 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
648   Объявляет — VkMemoryRequirements MovedMemReqs;
649   Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), MovedImage, &MovedMemReqs)
650   Вызывает checkf((MemoryRequirements.alignment == MovedMemReqs.alignment), TEXT("Memory requirements changed: alignment %d -> %d"), (int32)MemoryRequirements.alignment, (int32)MovedMemReqs.alignment)
651   Вызывает checkf((MemoryRequirements.size == MovedMemReqs.size), TEXT("Memory requirements changed: size %d -> %d"), (int32)MemoryRequirements.size, (int32)MovedMemReqs.size)
652   Вызывает checkf((MemoryRequirements.memoryTypeBits == MovedMemReqs.memoryTypeBits), TEXT("Memory requirements changed: memoryTypeBits %d -> %d"), (int32)MemoryRequirements.memoryTypeBits, (int32)MovedMemReqs.memoryTypeBits)
655 Вызывает DestAllocation.BindImage(&InDevice, MovedImage)
658 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
659 Объявляет — VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle();
660 Вызывает ensure(CommandBuffer.IsOutsideRenderPass())
663 Объявляет — const uint32 NumberOfArrayLevels = GetNumberOfArrayLevels();
664 Объявляет — const VkImageSubresourceRange FullSubresourceRange = FVulkanPipelineBarrier::MakeSubresourceRange(FullAspectMask);
666 Объявляет — const ERHIAccess OriginalAccess = GetTrackedAccess_Unsafe();
667 Объявляет — const VkImageLayout OriginalLayout = GetInitialLayoutFromRHIAccess(OriginalAccess, IsDepthOrStencilAspect(), SupportsSampling());
671 Объявляет — FVulkanPipelineBarrier Barrier;
672 Вызывает Barrier.AddImageLayoutTransition(Image, OriginalLayout, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, FullSubresourceRange)
673 Вызывает Barrier.AddImageLayoutTransition(MovedImage, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, FullSubresourceRange)
674 Вызывает Barrier.Execute(&CommandBuffer)
677 Объявляет — VkImageCopy Regions[MAX_TEXTURE_MIP_COUNT];
678 Вызывает check(Desc.NumMips <= MAX_TEXTURE_MIP_COUNT)
679 Вызывает FMemory::Memzero(Regions)
680 Цикл — for (uint32 i = 0; i < Desc.NumMips; ++i)
682   Объявляет — VkImageCopy& Region = Regions[i];
683   Записывает в Region.extent.width значение FMath::Max(1, Desc.Extent.X >> i)
684   Записывает в Region.extent.height значение FMath::Max(1, Desc.Extent.Y >> i)
685   Записывает в Region.extent.depth значение FMath::Max(1, Desc.Depth >> i)
686   Записывает в Region.srcSubresource.aspectMask значение FullAspectMask
687   Записывает в Region.dstSubresource.aspectMask значение FullAspectMask
688   Записывает в Region.srcSubresource.baseArrayLayer значение 0
689   Записывает в Region.dstSubresource.baseArrayLayer значение 0
690   Записывает в Region.srcSubresource.layerCount значение NumberOfArrayLevels
691   Записывает в Region.dstSubresource.layerCount значение NumberOfArrayLevels
692   Записывает в Region.srcSubresource.mipLevel значение i
693   Записывает в Region.dstSubresource.mipLevel значение i
696 Вызывает VulkanRHI::vkCmdCopyImage(CommandBufferHandle, Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, MovedImage, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, Desc.NumMips, &Regions[0])
704 Объявляет — FVulkanPipelineBarrier Barrier;
705 Вызывает Barrier.AddImageLayoutTransition(Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, OriginalLayout, FullSubresourceRange)
706 Вызывает Barrier.AddImageLayoutTransition(MovedImage, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, OriginalLayout, FullSubresourceRange)
707 Вызывает Barrier.Execute(&CommandBuffer)
712 Вызывает check(Image != VK_NULL_HANDLE)
713 Вызывает InDevice.NotifyDeletedImage(Image, bRenderTarget)
714 Вызывает InDevice.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Image, Image)
716 Если (GVulkanLogDefrag)
718   Вызывает FGenericPlatformMisc::LowLevelOutputDebugStringf(TEXT("** MOVE IMAGE %p -> %p\n"), Image, MovedImage)
722 Записывает в Image значение MovedImage
```

<a id="sym-1600450"></a>

## FVulkanTexture::DestroySurface

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 725 · function

```
void FVulkanTexture::DestroySurface()
```

AST · строки 725–779

```
727 Объявляет — const bool bIsLocalOwner = (ImageOwnerType == EImageOwnerType::LocalOwner);
728 Объявляет — const bool bHasExternalOwner = (ImageOwnerType == EImageOwnerType::ExternalOwner);
730 Если (CpuReadbackBuffer)
732   Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Buffer, CpuReadbackBuffer->Buffer)
733   Вызывает Device->GetMemoryManager().FreeVulkanAllocation(Allocation)
734   Операция — delete CpuReadbackBuffer
737 Иначе
737   Если (bIsLocalOwner || bHasExternalOwner)
739     Объявляет — const bool bRenderTarget = EnumHasAnyFlags(GetDesc().Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable);
740     Вызывает Device->NotifyDeletedImage(Image, bRenderTarget)
742     Если (bIsLocalOwner)
745       Если (Allocation.HasAllocation())
747         Вызывает VulkanTextureDestroyed(GetDesc(), Allocation.Size)
750       Если (Image != VK_NULL_HANDLE)
752         Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Image, Image)
754         Если (ReservedResourceData)
756           Вызывает check(!Allocation.HasAllocation())
757           Вызывает CommitReservedResource(0)
758           Вызывает VulkanTextureDestroyed(GetDesc(), MemoryRequirements.size)
760         Иначе
762           Вызывает Device->GetMemoryManager().FreeVulkanAllocation(Allocation)
765         Записывает в Image значение VK_NULL_HANDLE
768     Иначе
770       Записывает в Image значение VK_NULL_HANDLE
771       Если (ExternalImageDeleteCallbackInfo.Function)
773         Вызывает ExternalImageDeleteCallbackInfo.Function(ExternalImageDeleteCallbackInfo.UserData)
777     Записывает в ImageOwnerType значение EImageOwnerType::None
```

<a id="sym-1600451"></a>

## FVulkanTexture::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 782 · function

```
void FVulkanTexture::InvalidateMappedMemory()
```

Передаёт управление Allocation.InvalidateMappedMemory с аргументами Device. Сам вызов записан как отдельная инструкция.

AST · строки 782–786

```
784 Вызывает Allocation.InvalidateMappedMemory(Device)
```

<a id="sym-1600452"></a>

## FVulkanTexture::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 787 · function

```
void * FVulkanTexture::GetMappedPointer()
```

Возвращает результат Allocation.GetMappedPointer с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает Allocation.GetMappedPointer(Device)
```

<a id="sym-1600453"></a>

## FVulkanTexture::GetResourceInfo

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 793 · function

```
bool FVulkanTexture::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 793–802

```
795 Записывает в OutResourceInfo значение FRHIResourceInfo{}
796 Записывает в OutResourceInfo.Name значение GetName()
797 Записывает в OutResourceInfo.Type значение GetType()
798 Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение GetMemorySize()
799 Записывает в OutResourceInfo.IsTransient значение Allocation.bTransient
801 Возвращает true
```

<a id="sym-1600454"></a>

## FVulkanTexture::GetAllocationHandle

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 805 · function

```
VkDeviceMemory FVulkanTexture::GetAllocationHandle() const
```

AST · строки 805–815

```
807 Если (Allocation.IsValid())
809   Возвращает Allocation.GetDeviceMemoryHandle(Device)
811 Иначе
813   Возвращает VK_NULL_HANDLE
```

<a id="sym-1600455"></a>

## FVulkanTexture::GetAllocationOffset

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 817 · function

```
uint64 FVulkanTexture::GetAllocationOffset() const
```

AST · строки 817–827

```
819 Если (Allocation.IsValid())
821   Возвращает Allocation.Offset
823 Иначе
825   Возвращает 0
```

<a id="sym-1600456"></a>

## FVulkanTexture::GetMipStride

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 829 · function

```
void FVulkanTexture::GetMipStride(uint32 MipIndex,uint32 & Stride)
```

AST · строки 829–847

```
832 Объявляет — const FRHITextureDesc& Desc = GetDesc();
833 Объявляет — const EPixelFormat PixelFormat = Desc.Format;
834 Объявляет — const uint32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
835 Объявляет — const uint32 MipSizeX = FMath::Max<uint32>(Desc.Extent.X >> MipIndex, BlockSizeX);
836 Объявляет — uint32 NumBlocksX = (MipSizeX + BlockSizeX - 1) / BlockSizeX;
838 Если (PixelFormat == PF_PVRTC2 || PixelFormat == PF_PVRTC4)
841   Записывает в NumBlocksX значение FMath::Max<uint32>(NumBlocksX, 2)
844 Объявляет — const uint32 BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
846 Записывает в Stride значение NumBlocksX * BlockBytes
```

<a id="sym-1600457"></a>

## FVulkanTexture::GetMipSize

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 850 · function

```
void FVulkanTexture::GetMipSize(uint32 MipIndex,uint64 & MipBytes)
```

AST · строки 850–872

```
853 Объявляет — const FRHITextureDesc& Desc = GetDesc();
854 Объявляет — const EPixelFormat PixelFormat = Desc.Format;
855 Объявляет — const uint32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
856 Объявляет — const uint32 BlockSizeY = GPixelFormats[PixelFormat].BlockSizeY;
857 Объявляет — const uint32 BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
858 Объявляет — const uint32 MipSizeX = FMath::Max<uint32>(Desc.Extent.X >> MipIndex, BlockSizeX);
859 Объявляет — const uint32 MipSizeY = FMath::Max<uint32>(Desc.Extent.Y >> MipIndex, BlockSizeY);
860 Объявляет — uint32 NumBlocksX = (MipSizeX + BlockSizeX - 1) / BlockSizeX;
861 Объявляет — uint32 NumBlocksY = (MipSizeY + BlockSizeY - 1) / BlockSizeY;
863 Если (PixelFormat == PF_PVRTC2 || PixelFormat == PF_PVRTC4)
866   Записывает в NumBlocksX значение FMath::Max<uint32>(NumBlocksX, 2)
867   Записывает в NumBlocksY значение FMath::Max<uint32>(NumBlocksY, 2)
871 Записывает в MipBytes значение NumBlocksX * NumBlocksY * BlockBytes * Desc.Depth
```

<a id="sym-1600458"></a>

## FVulkanTexture::SetInitialImageState

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 874 · function

```
void FVulkanTexture::SetInitialImageState(FRHICommandListBase & RHICmdList,VkImageLayout InitialLayout,bool bClear,const FClearValueBinding & ClearValueBinding,bool bIsTransientResource)
```

AST · строки 874–929

```
876 Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanTexture::SetInitialImageState"), [VulkanTexture = this, InitialLayout, bClear, bIsTransientResource, ClearValueBinding](FRHICommandListBase& ExecutingCmdList) { // Can't use TransferQueue as Vulkan requires that queue to also have Gfx or Compute capabilities...
			// NOTE: Transient resources' memory might have belonged to another resource earlier in the ActiveCmdBuffer, so we can't use UploadCmdBuffer FVulkanCommandBuffer& CommandBuffer = bIsTransientResource ? FVulkanCommandListContext::Get(ExecutingCmdList).GetCommandBuffer() : FVulkanUploadContext::Get(ExecutingCmdList).GetCommandBuffer(); ensure(CommandBuffer.IsOutsideRenderPass()); VkImageSubresourceRange SubresourceRange = FVulkanPipelineBarrier::MakeSubresourceRange(VulkanTexture->GetFullAspectMask()); VkImageLayout CurrentLayout = VK_IMAGE_LAYOUT_UNDEFINED; if (bClear && !bIsTransientResource) { { FVulkanPipelineBarrier Barrier; Barrier.AddImageLayoutTransition(VulkanTexture->Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, SubresourceRange); Barrier.Execute(&CommandBuffer); } if (VulkanTexture->GetFullAspectMask() == VK_IMAGE_ASPECT_COLOR_BIT) { VkClearColorValue Color; FMemory::Memzero(Color); Color.float32[0] = ClearValueBinding.Value.Color[0]; Color.float32[1] = ClearValueBinding.Value.Color[1]; Color.float32[2] = ClearValueBinding.Value.Color[2]; Color.float32[3] = ClearValueBinding.Value.Color[3]; VulkanRHI::vkCmdClearColorImage(CommandBuffer.GetHandle(), VulkanTexture->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &Color, 1, &SubresourceRange); } else { check(VulkanTexture->IsDepthOrStencilAspect()); VkClearDepthStencilValue Value; FMemory::Memzero(Value); Value.depth = ClearValueBinding.Value.DSValue.Depth; Value.stencil = ClearValueBinding.Value.DSValue.Stencil; VulkanRHI::vkCmdClearDepthStencilImage(CommandBuffer.GetHandle(), VulkanTexture->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &Value, 1, &SubresourceRange); } CurrentLayout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL; } if ((InitialLayout != CurrentLayout) && (InitialLayout != VK_IMAGE_LAYOUT_UNDEFINED)) { FVulkanPipelineBarrier Barrier; Barrier.AddFullImageLayoutTransition(*VulkanTexture, CurrentLayout, InitialLayout); Barrier.Execute(&CommandBuffer); } })
```

<a id="sym-1600459"></a>

## FVulkanTexture::SetInitialImageState::__anon6d5799980102

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 878 · function

```
FVulkanTexture::SetInitialImageState::__anon6d5799980102(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 878–928

```
877 Захват лямбды — [VulkanTexture = this, InitialLayout, bClear, bIsTransientResource, ClearValueBinding]
881 Объявляет — FVulkanCommandBuffer& CommandBuffer = bIsTransientResource ? FVulkanCommandListContext::Get(ExecutingCmdList).GetCommandBuffer() : FVulkanUploadContext::Get(ExecutingCmdList).GetCommandBuffer();
884 Вызывает ensure(CommandBuffer.IsOutsideRenderPass())
886 Объявляет — VkImageSubresourceRange SubresourceRange = FVulkanPipelineBarrier::MakeSubresourceRange(VulkanTexture->GetFullAspectMask());
888 Объявляет — VkImageLayout CurrentLayout = VK_IMAGE_LAYOUT_UNDEFINED;
889 Если (bClear && !bIsTransientResource)
892   Объявляет — FVulkanPipelineBarrier Barrier;
893   Вызывает Barrier.AddImageLayoutTransition(VulkanTexture->Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, SubresourceRange)
894   Вызывает Barrier.Execute(&CommandBuffer)
897   Если (VulkanTexture->GetFullAspectMask() == VK_IMAGE_ASPECT_COLOR_BIT)
899     Объявляет — VkClearColorValue Color;
900     Вызывает FMemory::Memzero(Color)
901     Записывает в Color.float32[0] значение ClearValueBinding.Value.Color[0]
902     Записывает в Color.float32[1] значение ClearValueBinding.Value.Color[1]
903     Записывает в Color.float32[2] значение ClearValueBinding.Value.Color[2]
904     Записывает в Color.float32[3] значение ClearValueBinding.Value.Color[3]
906     Вызывает VulkanRHI::vkCmdClearColorImage(CommandBuffer.GetHandle(), VulkanTexture->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &Color, 1, &SubresourceRange)
908   Иначе
910     Вызывает check(VulkanTexture->IsDepthOrStencilAspect())
911     Объявляет — VkClearDepthStencilValue Value;
912     Вызывает FMemory::Memzero(Value)
913     Записывает в Value.depth значение ClearValueBinding.Value.DSValue.Depth
914     Записывает в Value.stencil значение ClearValueBinding.Value.DSValue.Stencil
916     Вызывает VulkanRHI::vkCmdClearDepthStencilImage(CommandBuffer.GetHandle(), VulkanTexture->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &Value, 1, &SubresourceRange)
919   Записывает в CurrentLayout значение VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
922 Если ((InitialLayout != CurrentLayout) && (InitialLayout != VK_IMAGE_LAYOUT_UNDEFINED))
924   Объявляет — FVulkanPipelineBarrier Barrier;
925   Вызывает Barrier.AddFullImageLayoutTransition(*VulkanTexture, CurrentLayout, InitialLayout)
926   Вызывает Barrier.Execute(&CommandBuffer)
```

<a id="sym-1600460"></a>

## FVulkanTexture::CommitReservedResource

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 931 · function

```
TArray<VkSparseMemoryBind> FVulkanTexture::CommitReservedResource(uint64 RequiredCommitSizeInBytes)
```

AST · строки 931–1036

```
933 Вызывает checkf((RequiredCommitSizeInBytes == UINT64_MAX) || (RequiredCommitSizeInBytes == 0), TEXT("Only full resource commits are supported for images."))
934 Вызывает checkf(ReservedResourceData, TEXT("CommitReservedResource called on a resource without any ReservedResourceData.  Resource needs to be created with the ReservedResource flag."))
936 Объявляет — const bool bMergeConsecutiveBindings = CVarVulkanSparseImageMergeBindings.GetValueOnAnyThread() != 0;
938 Объявляет — const uint64 SparseBlockSize = (uint64)CVarVulkanSparseImageAllocSizeMB.GetValueOnAnyThread() * 1024 * 1024;
939 Объявляет — const uint64 TileSize = GRHIGlobals.ReservedResources.TileSizeInBytes;
940 Записывает в RequiredCommitSizeInBytes значение Align(FMath::Min<uint64>(RequiredCommitSizeInBytes, ReservedResourceData->MemoryRequirements.size), TileSize)
943 Объявляет — const uint64 RequiredBlockCount = Align(RequiredCommitSizeInBytes, SparseBlockSize) / SparseBlockSize;
944 Объявляет — const uint64 CurrentBlockCount = ReservedResourceData->Allocations.Num();
947 Объявляет — const uint64 RequiredTileCount = Align(RequiredCommitSizeInBytes, TileSize) / TileSize;
948 Объявляет — const uint64 CurrentTileCount = ReservedResourceData->NumCommittedTiles;
950 Объявляет — TArray<VkSparseMemoryBind> Binds;
951 Если (RequiredTileCount > CurrentTileCount)
953   Объявляет — VkMemoryRequirements BlockMemoryRequirements = ReservedResourceData->MemoryRequirements;
954   Записывает в BlockMemoryRequirements.size значение SparseBlockSize
957   Вызывает ReservedResourceData->Allocations.Reserve(RequiredBlockCount)
958   Цикл — for (uint64 BlockCount = CurrentBlockCount; BlockCount < RequiredBlockCount; BlockCount++)
960     Объявляет — const uint32 BlockSize = (BlockCount == ReservedResourceData->BlockCount - 1) ? ReservedResourceData->LastBlockSize : SparseBlockSize;
961     Объявляет — FVulkanReservedResourceData::FSparseAllocation& NewBlockAlloc = ReservedResourceData->Allocations.AddDefaulted_GetRef();
962     Если (!Device->GetMemoryManager().AllocateImageMemory( NewBlockAlloc.Allocation, nullptr, BlockMemoryRequirements, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT, VulkanRHI::EVulkanAllocationMetaImageOther, false, __FILE__, __LINE__))
967       Вызывает Device->GetMemoryManager().HandleOOM()
969     Записывает в NewBlockAlloc.ResourceOffset значение BlockCount * SparseBlockSize
973   Вызывает Binds.Reserve(RequiredTileCount - CurrentTileCount)
974   Объявляет — uint32 LastAllocIndex = MAX_uint32;
975   Цикл — for (uint64 TileCount = CurrentTileCount; TileCount < RequiredTileCount; TileCount++)
977     Объявляет — const uint32 TileOffset = (TileCount * TileSize);
979     Объявляет — const uint32 AllocIndex = TileOffset / SparseBlockSize;
980     Объявляет — const FVulkanReservedResourceData::FSparseAllocation& SparseAlloc = ReservedResourceData->Allocations[AllocIndex];
982     Если (bMergeConsecutiveBindings && !Binds.IsEmpty() && (LastAllocIndex == AllocIndex))
984       Обновляет Binds.Last().size операцией += с TileSize
986     Иначе
988       Объявляет — VkSparseMemoryBind& NewBind = Binds.AddZeroed_GetRef();
989       Записывает в NewBind.size значение TileSize
990       Записывает в NewBind.memory значение SparseAlloc.Allocation.GetDeviceMemoryHandle(Device)
991       Записывает в NewBind.memoryOffset значение SparseAlloc.Allocation.Offset + TileOffset - SparseAlloc.ResourceOffset
992       Записывает в NewBind.resourceOffset значение TileOffset
995     Записывает в LastAllocIndex значение AllocIndex
998   Объявляет — const int64 CommitDeltaInBytes = TileSize * (RequiredTileCount - CurrentTileCount);
999   Вызывает UE::RHICore::UpdateReservedResourceStatsOnCommit(CommitDeltaInBytes, false /* bBuffer */, true /* bCommitting */)
1001 Иначе
1001   Если (RequiredTileCount < CurrentTileCount)
1003     Если (bMergeConsecutiveBindings)
1005       Объявляет — VkSparseMemoryBind& NewBind = Binds.AddZeroed_GetRef();
1006       Записывает в NewBind.size значение (CurrentTileCount - RequiredTileCount) * TileSize
1007       Записывает в NewBind.memory значение VK_NULL_HANDLE
1008       Записывает в NewBind.memoryOffset значение 0
1009       Записывает в NewBind.resourceOffset значение (RequiredTileCount * TileSize)
1011     Иначе
1013       Цикл — for (int64 TileIndex = CurrentTileCount - 1; TileIndex >= (int64)RequiredTileCount; TileIndex--)
1015         Объявляет — VkSparseMemoryBind& NewBind = Binds.AddZeroed_GetRef();
1016         Записывает в NewBind.size значение TileSize
1017         Записывает в NewBind.memory значение VK_NULL_HANDLE
1018         Записывает в NewBind.memoryOffset значение 0
1019         Записывает в NewBind.resourceOffset значение (TileIndex * TileSize)
1024     Цикл с условием — while (ReservedResourceData->Allocations.Num() > RequiredBlockCount)
1026       Вызывает ReservedResourceData->Allocations.Last().Allocation.Free(*Device)
1027       Вызывает ReservedResourceData->Allocations.Pop()
1030     Объявляет — const int64 CommitDeltaInBytes = TileSize * (CurrentTileCount - RequiredTileCount);
1031     Вызывает UE::RHICore::UpdateReservedResourceStatsOnCommit(CommitDeltaInBytes, false /* bBuffer */, false /* bCommitting */)
1034 Записывает в ReservedResourceData->NumCommittedTiles значение RequiredTileCount
1035 Возвращает Binds
```

<a id="sym-1600461"></a>

## FVulkanDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1043 · function

```
void FVulkanDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 1043–1057

```
1045 Вызывает UE::RHICore::FillBaselineTextureMemoryStats(OutStats)
1047 Вызывает check(Device)
1048 Объявляет — const uint64 TotalGPUMemory = Device->GetDeviceMemoryManager().GetTotalMemory(true);
1049 Объявляет — const uint64 TotalCPUMemory = Device->GetDeviceMemoryManager().GetTotalMemory(false);
1051 Записывает в OutStats.DedicatedVideoMemory значение TotalGPUMemory
1052 Записывает в OutStats.DedicatedSystemMemory значение TotalCPUMemory
1053 Записывает в OutStats.SharedSystemMemory значение -1
1054 Записывает в OutStats.TotalGraphicsMemory значение TotalGPUMemory ? TotalGPUMemory : -1
1056 Записывает в OutStats.LargestContiguousAllocation значение OutStats.StreamingMemorySize
```

<a id="sym-1600462"></a>

## FVulkanDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1059 · function

```
bool FVulkanDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor *,int32,int32,int32,int32)
```

AST · строки 1059–1064

```
1061 Вызывает VULKAN_SIGNAL_UNIMPLEMENTED()
1063 Возвращает false
```

<a id="sym-1600463"></a>

## FVulkanDynamicRHI::RHIComputeMemorySize

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1066 · function

```
uint32 FVulkanDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

AST · строки 1066–1074

```
1068 Если (!TextureRHI)
1070   Возвращает 0
1073 Возвращает ResourceCast(TextureRHI)->GetMemorySize()
```

<a id="sym-1600464"></a>

## FVulkanTextureReference::FVulkanTextureReference

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1079 · function

```
FVulkanTextureReference::FVulkanTextureReference(FRHITexture * InReferencedTexture)
```

AST · строки 1079–1082

```
1080 Инициализирует — : FRHITextureReference(InReferencedTexture)
1081 Пустое тело функции.
```

<a id="sym-1600465"></a>

## FVulkanTextureReference::FVulkanTextureReference

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1085 · function

```
FVulkanTextureReference::FVulkanTextureReference(FRHITexture * InReferencedTexture,FVulkanShaderResourceView * InBindlessView)
```

AST · строки 1085–1089

```
1086 Инициализирует — : FRHITextureReference(InReferencedTexture, InBindlessView->GetBindlessHandle()) , BindlessView(InBindlessView)
1088 Пустое тело функции.
```

<a id="sym-1600466"></a>

## FVulkanDynamicRHI::RHICreateTextureReference

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1101 · function

```
FTextureReferenceRHIRef FVulkanDynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

AST · строки 1101–1119

```
1103 Объявляет — FRHITexture* ReferencedTexture = InReferencedTexture ? InReferencedTexture : FRHITextureReference::GetDefaultTexture();
1105 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1107   Если (ReferencedTexture && ReferencedTexture->GetDefaultBindlessHandle().IsValid())
1109     Объявляет — FShaderResourceViewRHIRef BindlessView = RHICmdList.CreateShaderResourceView( ReferencedTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(ReferencedTexture) .SetMipRange(0, 1));
1114     Возвращает new FVulkanTextureReference(ReferencedTexture, ResourceCast(BindlessView.GetReference()))
1118 Возвращает new FVulkanTextureReference(ReferencedTexture)
```

<a id="sym-1600467"></a>

## FVulkanDynamicRHI::RHIUpdateTextureReference

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1121 · function

```
void FVulkanDynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * InNewTexture)
```

AST · строки 1121–1162

```
1123 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1124   Если (Device->SupportsBindless() && TextureRef && TextureRef->IsBindless())
1129     Объявляет — TRefCountPtr<FVulkanTextureReference> Ref = ResourceCast(TextureRef);
1131     Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FVulkanDynamicRHI::RHIUpdateTextureReference"), [TextureRef = MoveTemp(Ref), NewTexture = ResourceCast(InNewTexture ? InNewTexture : FRHITextureReference::GetDefaultTexture())](const FVulkanContextArray& Contexts) { FVulkanShaderResourceView* VulkanTextureRefSRV = TextureRef->BindlessView; FRHIDescriptorHandle DestHandle = VulkanTextureRefSRV->GetBindlessHandle(); if (DestHandle.IsValid()) { checkf(VulkanTextureRefSRV->IsInitialized(), TEXT("TextureReference should always be created with a view of the default texture at least")); const FRHITextureDesc& Desc = NewTexture->GetDesc(); VulkanTextureRefSRV->Invalidate(); FVulkanTextureViewDesc VulkanViewDesc; VulkanViewDesc.ViewType = NewTexture->GetViewType(); VulkanViewDesc.AspectFlags = NewTexture->GetPartialAspectMask(); VulkanViewDesc.UEFormat = Desc.Format; VulkanViewDesc.Format = NewTexture->ViewFormat; VulkanViewDesc.FirstMip = 0u; VulkanViewDesc.NumMips = FMath::Max(Desc.NumMips, (uint8)1u); VulkanViewDesc.ArraySliceIndex = 0u; VulkanViewDesc.NumArraySlices = NewTexture->GetNumberOfArrayLevels(); VulkanViewDesc.bUseIdentitySwizzle = !NewTexture->SupportsSampling(); VulkanTextureRefSRV->UpdateTextureView(Contexts, NewTexture->Image, VulkanViewDesc); } })
1161 Вызывает FDynamicRHI::RHIUpdateTextureReference(RHICmdList, TextureRef, InNewTexture)
```

<a id="sym-1600468"></a>

## FVulkanDynamicRHI::RHIUpdateTextureReference::__anon6d5799980202

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1133 · function

```
FVulkanDynamicRHI::RHIUpdateTextureReference::__anon6d5799980202(const FVulkanContextArray& Contexts)
```

Лямбда AST · строки 1133–1157

```
1132 Захват лямбды — [TextureRef = MoveTemp(Ref), NewTexture = ResourceCast(InNewTexture ? InNewTexture : FRHITextureReference::GetDefaultTexture())]
1134 Объявляет — FVulkanShaderResourceView* VulkanTextureRefSRV = TextureRef->BindlessView;
1135 Объявляет — FRHIDescriptorHandle DestHandle = VulkanTextureRefSRV->GetBindlessHandle();
1137 Если (DestHandle.IsValid())
1139   Вызывает checkf(VulkanTextureRefSRV->IsInitialized(), TEXT("TextureReference should always be created with a view of the default texture at least"))
1141   Объявляет — const FRHITextureDesc& Desc = NewTexture->GetDesc();
1143   Вызывает VulkanTextureRefSRV->Invalidate()
1145   Объявляет — FVulkanTextureViewDesc VulkanViewDesc;
1146   Записывает в VulkanViewDesc.ViewType значение NewTexture->GetViewType()
1147   Записывает в VulkanViewDesc.AspectFlags значение NewTexture->GetPartialAspectMask()
1148   Записывает в VulkanViewDesc.UEFormat значение Desc.Format
1149   Записывает в VulkanViewDesc.Format значение NewTexture->ViewFormat
1150   Записывает в VulkanViewDesc.FirstMip значение 0u
1151   Записывает в VulkanViewDesc.NumMips значение FMath::Max(Desc.NumMips, (uint8)1u)
1152   Записывает в VulkanViewDesc.ArraySliceIndex значение 0u
1153   Записывает в VulkanViewDesc.NumArraySlices значение NewTexture->GetNumberOfArrayLevels()
1154   Записывает в VulkanViewDesc.bUseIdentitySwizzle значение !NewTexture->SupportsSampling()
1155   Вызывает VulkanTextureRefSRV->UpdateTextureView(Contexts, NewTexture->Image, VulkanViewDesc)
```

<a id="sym-1600469"></a>

## FVulkanDynamicRHI::BeginCreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1168 · function

```
FVulkanDynamicRHI::FCreateTextureResult FVulkanDynamicRHI::BeginCreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,const FRHITransientHeapAllocation * InTransientHeapAllocation)
```

AST · строки 1168–1196

```
1170 Вызывает LLM_SCOPE_VULKAN(GetMemoryTagForTextureFlags(CreateDesc.Flags))
1171 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
1172 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
1173 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
1175 Объявляет — FVulkanTexture* Texture = new FVulkanTexture(*Device, CreateDesc, InTransientHeapAllocation);
1177 Объявляет — const bool bNeedsAllPlanes = Device->NeedsAllPlanes();
1179 Если (bNeedsAllPlanes)
1181   Записывает в Texture->AllPlanesTrackedAccess[0] значение CreateDesc.InitialState
1182   Записывает в Texture->AllPlanesTrackedAccess[1] значение CreateDesc.InitialState
1185 Объявляет — const bool bIsTransientResource = (InTransientHeapAllocation != nullptr);
1186 Объявляет — const bool bIsTargetable = EnumHasAnyFlags(CreateDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable);
1187 Объявляет — const bool bDoInitialClear = VKHasAnyFlags(Texture->ImageUsageFlags, VK_IMAGE_USAGE_SAMPLED_BIT) && bIsTargetable && !bIsTransientResource;
1189 Объявляет — FCreateTextureResult Result{};
1190 Записывает в Result.Texture значение Texture
1191 Записывает в Result.DefaultLayout значение GetInitialLayoutFromRHIAccess(CreateDesc.InitialState, bIsTargetable && Texture->IsDepthOrStencilAspect(), Texture->SupportsSampling())
1192 Записывает в Result.bTransientResource значение bIsTransientResource
1193 Записывает в Result.bClear значение bDoInitialClear
1195 Возвращает Result
```

<a id="sym-1600470"></a>

## FVulkanDynamicRHI::FinalizeCreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1198 · function

```
FVulkanTexture * FVulkanDynamicRHI::FinalizeCreateTextureInternal(FRHICommandListBase & RHICmdList,FCreateTextureResult CreateResult)
```

AST · строки 1198–1228

```
1200 Объявляет — FVulkanTexture* Texture = CreateResult.Texture;
1201 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
1203 Если (EnumHasAnyFlags(Desc.Flags, TexCreate_ImmediateCommit))
1205   Вызывает checkf(EnumHasAnyFlags(Desc.Flags, TexCreate_ReservedResource), TEXT("The ImmediateCommit flag can only be used on textures created with the ReservedResource flag."))
1207   Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanTexture::ImmediateCommit"), [Texture](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommitReservedResourceDesc CommitDesc; CommitDesc.Resource = Texture; CommitDesc.CommitSizeInBytes = UINT64_MAX; Context.GetPayload(FVulkanCommandListContext::EPhase::UpdateReservedResources).ReservedResourcesToCommit.Add(CommitDesc); })
1219 Если (!EnumHasAnyFlags(Desc.Flags, TexCreate_CPUReadback))
1221   Если (CreateResult.DefaultLayout != VK_IMAGE_LAYOUT_UNDEFINED || CreateResult.bClear)
1223     Вызывает Texture->SetInitialImageState(RHICmdList, CreateResult.DefaultLayout, CreateResult.bClear, Desc.ClearValue, CreateResult.bTransientResource)
1227 Возвращает Texture
```

<a id="sym-1600471"></a>

## FVulkanDynamicRHI::FinalizeCreateTextureInternal::__anon6d5799980302

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1209 · function

```
FVulkanDynamicRHI::FinalizeCreateTextureInternal::__anon6d5799980302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1209–1216

```
1208 Захват лямбды — [Texture]
1210 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
1212 Объявляет — FVulkanCommitReservedResourceDesc CommitDesc;
1213 Записывает в CommitDesc.Resource значение Texture
1214 Записывает в CommitDesc.CommitSizeInBytes значение UINT64_MAX
1215 Вызывает Context.GetPayload(FVulkanCommandListContext::EPhase::UpdateReservedResources).ReservedResourcesToCommit.Add(CommitDesc)
```

<a id="sym-1600472"></a>

## VulkanCalculateTextureSize

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1230 · function

```
size_t VulkanCalculateTextureSize(FVulkanTexture * Texture)
```

AST · строки 1230–1243

```
1232 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
1233 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[Desc.Format];
1235 Объявляет — const uint32 WidthInBlocks = FMath::DivideAndRoundUp<uint32>(Desc.Extent.X, FormatInfo.BlockSizeX);
1236 Объявляет — const uint32 HeightInBlocks = FMath::DivideAndRoundUp<uint32>(Desc.Extent.Y, FormatInfo.BlockSizeY);
1238 Объявляет — const VkPhysicalDeviceLimits& Limits = Texture->Device->GetLimits();
1240 Объявляет — const size_t StagingPitch = static_cast<size_t>(WidthInBlocks) * FormatInfo.BlockBytes;
1241 Объявляет — const size_t StagingBufferSize = Align(StagingPitch * HeightInBlocks, Limits.minMemoryMapAlignment);
1242 Возвращает StagingBufferSize
```

<a id="sym-1600473"></a>

## UE::VulkanTexture::CalculateSubresourceOffset

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1249 · function

```
uint64 UE::VulkanTexture::CalculateSubresourceOffset(const FRHITextureDesc & Desc,FRHITextureInitializer::FSubresourceIndex SubresourceIndex,uint64 & OutStride,uint64 & OutSize)
```

AST · строки 1249–1278

```
1251 Объявляет — const uint64 FaceCount = Desc.IsTextureCube() ? 6 : 1;
1252 Объявляет — const uint64 LayerCount = FaceCount * Desc.ArraySize;
1253 Объявляет — const uint64 LayerIndex = SubresourceIndex.FaceIndex + SubresourceIndex.ArrayIndex * FaceCount;
1255 Объявляет — uint64 LayerOffset = 0;
1257 Объявляет — uint64 MipOffset = 0;
1258 Объявляет — uint64 MipStride = 0;
1260 Цикл — for (int32 Index = 0; Index <= SubresourceIndex.MipIndex; Index++)
1262   Объявляет — const uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(Desc, Index, MipStride);
1264   Если (Index == SubresourceIndex.MipIndex)
1266     Обновляет LayerOffset операцией += с MipSize * LayerIndex
1268     Записывает в OutSize значение MipSize
1269     Записывает в OutStride значение MipStride
1271   Иначе
1273     Обновляет LayerOffset операцией += с MipSize * LayerCount
1277 Возвращает LayerOffset
```

<a id="sym-1600474"></a>

## FVulkanTexture::UploadInitialData

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1281 · function

```
void FVulkanTexture::UploadInitialData(FRHICommandListBase & RHICmdList,VulkanRHI::FStagingBuffer * UploadBuffer)
```

AST · строки 1281–1350

```
1283 Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanTexture::UploadInitialData"), [this, UploadBuffer](FRHICommandListBase& ExecutingCmdList) mutable { const FRHITextureDesc& Desc = GetDesc(); const uint32 LayerCount = GetNumberOfArrayLevels(); TArray<VkBufferImageCopy, TInlineAllocator<12>> Regions; Regions.AddZeroed(Desc.NumMips); uint64 MipOffset = 0; for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; MipIndex++) { VkBufferImageCopy& Region = Regions[MipIndex]; check(MipOffset < UploadBuffer->GetSize()); const FUintVector3 MipExtents = UE::RHITextureUtils::CalculateMipExtents(Desc, MipIndex); Region.bufferOffset = MipOffset; Region.imageExtent.width = MipExtents.X; Region.imageExtent.height = MipExtents.Y; Region.imageExtent.depth = MipExtents.Z; Region.imageSubresource.aspectMask = FullAspectMask; Region.imageSubresource.layerCount = LayerCount; Region.imageSubresource.mipLevel = MipIndex; uint64 Stride = 0; const uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(Desc, MipIndex, Stride); const uint64 SubresourceSize = MipSize * LayerCount; MipOffset += SubresourceSize; } FVulkanUploadContext& Context = FVulkanUploadContext::Get(ExecutingCmdList); FVulkanCommandBuffer* CmdBuffer = Context.GetActiveCmdBuffer(); ensure(CmdBuffer->IsOutsideRenderPass()); VkCommandBuffer StagingCommandBuffer = CmdBuffer->GetHandle(); // The layers refer to slices in 3D textures created with VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT if Maintenance9 is enabled const bool bUseSlices = (Desc.Dimension == ETextureDimension::Texture3D) && Device->GetOptionalExtensions().HasKHRMaintenance9 && !EnumHasAnyFlags(Desc.Flags, TexCreate_ReservedResource); const VkImageSubresourceRange SubresourceRange = FVulkanPipelineBarrier::MakeSubresourceRange(FullAspectMask, 0, Desc.NumMips, 0, bUseSlices ? VK_REMAINING_ARRAY_LAYERS : LayerCount); { FVulkanPipelineBarrier Barrier; Barrier.AddImageLayoutTransition(Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, SubresourceRange); Barrier.Execute(CmdBuffer); } VulkanRHI::vkCmdCopyBufferToImage(StagingCommandBuffer, UploadBuffer->GetHandle(), Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, Regions.Num(), Regions.GetData()); { FVulkanPipelineBarrier Barrier; Barrier.AddImageLayoutTransition(Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, SubresourceRange); Barrier.Execute(CmdBuffer); } Device->GetStagingManager().ReleaseBuffer(&Context, UploadBuffer); })
```

<a id="sym-1600475"></a>

## FVulkanTexture::UploadInitialData::__anon6d5799980402

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1285 · function

```
FVulkanTexture::UploadInitialData::__anon6d5799980402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1285–1349

```
1284 Захват лямбды — [this, UploadBuffer]
1286 Объявляет — const FRHITextureDesc& Desc = GetDesc();
1288 Объявляет — const uint32 LayerCount = GetNumberOfArrayLevels();
1290 Объявляет — TArray<VkBufferImageCopy, TInlineAllocator<12>> Regions;
1291 Вызывает Regions.AddZeroed(Desc.NumMips)
1293 Объявляет — uint64 MipOffset = 0;
1295 Цикл — for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; MipIndex++)
1297   Объявляет — VkBufferImageCopy& Region = Regions[MipIndex];
1299   Вызывает check(MipOffset < UploadBuffer->GetSize())
1301   Объявляет — const FUintVector3 MipExtents = UE::RHITextureUtils::CalculateMipExtents(Desc, MipIndex);
1303   Записывает в Region.bufferOffset значение MipOffset
1305   Записывает в Region.imageExtent.width значение MipExtents.X
1306   Записывает в Region.imageExtent.height значение MipExtents.Y
1307   Записывает в Region.imageExtent.depth значение MipExtents.Z
1309   Записывает в Region.imageSubresource.aspectMask значение FullAspectMask
1310   Записывает в Region.imageSubresource.layerCount значение LayerCount
1311   Записывает в Region.imageSubresource.mipLevel значение MipIndex
1313   Объявляет — uint64 Stride = 0;
1314   Объявляет — const uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(Desc, MipIndex, Stride);
1315   Объявляет — const uint64 SubresourceSize = MipSize * LayerCount;
1317   Обновляет MipOffset операцией += с SubresourceSize
1320 Объявляет — FVulkanUploadContext& Context = FVulkanUploadContext::Get(ExecutingCmdList);
1322 Объявляет — FVulkanCommandBuffer* CmdBuffer = Context.GetActiveCmdBuffer();
1323 Вызывает ensure(CmdBuffer->IsOutsideRenderPass())
1324 Объявляет — VkCommandBuffer StagingCommandBuffer = CmdBuffer->GetHandle();
1327 Объявляет — const bool bUseSlices = (Desc.Dimension == ETextureDimension::Texture3D) && Device->GetOptionalExtensions().HasKHRMaintenance9 && !EnumHasAnyFlags(Desc.Flags, TexCreate_ReservedResource);
1332 Объявляет — const VkImageSubresourceRange SubresourceRange = FVulkanPipelineBarrier::MakeSubresourceRange(FullAspectMask, 0, Desc.NumMips, 0, bUseSlices ? VK_REMAINING_ARRAY_LAYERS : LayerCount);
1335 Объявляет — FVulkanPipelineBarrier Barrier;
1336 Вызывает Barrier.AddImageLayoutTransition(Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, SubresourceRange)
1337 Вызывает Barrier.Execute(CmdBuffer)
1340 Вызывает VulkanRHI::vkCmdCopyBufferToImage(StagingCommandBuffer, UploadBuffer->GetHandle(), Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, Regions.Num(), Regions.GetData())
1343 Объявляет — FVulkanPipelineBarrier Barrier;
1344 Вызывает Barrier.AddImageLayoutTransition(Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, SubresourceRange)
1345 Вызывает Barrier.Execute(CmdBuffer)
1348 Вызывает Device->GetStagingManager().ReleaseBuffer(&Context, UploadBuffer)
```

<a id="sym-1600476"></a>

## FVulkanTexture::HostUploadInitialData

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1352 · function

```
void FVulkanTexture::HostUploadInitialData(FRHICommandListBase & RHICmdList,const uint8 * BulkData,uint32 BulkDataSize)
```

AST · строки 1352–1430

```
1354 Вызывает check(Device->GetOptionalExtensions().HasEXTHostImageCopy)
1355 Вызывает check(BulkData)
1357 Объявляет — const FRHITextureDesc& Desc = GetDesc();
1358 Объявляет — const uint32 LayerCount = GetNumberOfArrayLevels();
1360 Объявляет — const VkImageSubresourceRange FullSubresourceRange = { .aspectMask = GetFullAspectMask(), .baseMipLevel = 0, .levelCount = Desc.NumMips, .baseArrayLayer = 0, .layerCount = LayerCount };
1369 Объявляет — VkHostImageLayoutTransitionInfo TransitionInfo = { .sType = VK_STRUCTURE_TYPE_HOST_IMAGE_LAYOUT_TRANSITION_INFO, .pNext = nullptr, .image = Image, .oldLayout = VK_IMAGE_LAYOUT_UNDEFINED, .newLayout = VK_IMAGE_LAYOUT_GENERAL, .subresourceRange = FullSubresourceRange };
1377 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkTransitionImageLayoutEXT(Device->GetHandle(), 1, &TransitionInfo))
1379 Объявляет — TArray<VkMemoryToImageCopy, TInlineAllocator<12>> Regions;
1380 Вызывает Regions.AddZeroed(Desc.NumMips)
1382 Объявляет — uint64 MipOffset = 0;
1383 Цикл — for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; MipIndex++)
1385   Объявляет — VkMemoryToImageCopy& Region = Regions[MipIndex];
1387   Вызывает check(MipOffset < BulkDataSize)
1389   Объявляет — const FUintVector3 MipExtents = UE::RHITextureUtils::CalculateMipExtents(Desc, MipIndex);
1391   Записывает в Region.pHostPointer значение BulkData + MipOffset
1393   Записывает в Region.imageExtent.width значение MipExtents.X
1394   Записывает в Region.imageExtent.height значение MipExtents.Y
1395   Записывает в Region.imageExtent.depth значение MipExtents.Z
1397   Записывает в Region.imageSubresource.aspectMask значение FullAspectMask
1398   Записывает в Region.imageSubresource.layerCount значение LayerCount
1399   Записывает в Region.imageSubresource.mipLevel значение MipIndex
1401   Объявляет — uint64 Stride = 0;
1402   Объявляет — const uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(Desc, MipIndex, Stride);
1403   Объявляет — const uint64 SubresourceSize = MipSize * LayerCount;
1405   Обновляет MipOffset операцией += с SubresourceSize
1409 Объявляет — VkCopyMemoryToImageInfo CopyMemoryToImageInfo = { .sType = VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INFO, .pNext = nullptr, .flags = 0, .dstImage = Image, .dstImageLayout = VK_IMAGE_LAYOUT_GENERAL, .regionCount = (uint32)Regions.Num(), .pRegions = Regions.GetData() };
1418 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCopyMemoryToImageEXT(Device->GetHandle(), &CopyMemoryToImageInfo))
1422 Объявляет — FVulkanUploadContext& Context = FVulkanUploadContext::Get(RHICmdList);
1423 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
1424 Вызывает ensure(CommandBuffer.IsOutsideRenderPass())
1426 Объявляет — FVulkanPipelineBarrier Barrier;
1427 Вызывает Barrier.AddImageLayoutTransition(Image, VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, FullSubresourceRange)
1428 Вызывает Barrier.Execute(CommandBuffer.GetHandle())
```

<a id="sym-1600477"></a>

## FVulkanDynamicRHI::CreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1433 · function

```
FVulkanTexture * FVulkanDynamicRHI::CreateTextureInternal(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1433–1437

```
1435 Объявляет — FCreateTextureResult CreateResult = BeginCreateTextureInternal(CreateDesc, nullptr);
1436 Возвращает FinalizeCreateTextureInternal(RHICmdList, CreateResult)
```

<a id="sym-1600478"></a>

## FVulkanDynamicRHI::CreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1439 · function

```
FVulkanTexture * FVulkanDynamicRHI::CreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,const FRHITransientHeapAllocation & InTransientHeapAllocation)
```

AST · строки 1439–1444

```
1441 Вызывает checkf(!EnumHasAnyFlags(CreateDesc.Flags, TexCreate_ReservedResource), TEXT("Can't use reserved resources with transient allocation."))
1442 Объявляет — FCreateTextureResult CreateResult = BeginCreateTextureInternal(CreateDesc, &InTransientHeapAllocation);
1443 Возвращает CreateResult.Texture
```

<a id="sym-1600479"></a>

## FVulkanDynamicRHI::RHICreateTextureInitializer

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1446 · function

```
FRHITextureInitializer FVulkanDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1446–1569

```
1448 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
1449 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
1450 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
1452 Если (CreateDesc.InitAction == ERHITextureInitAction::Default)
1454   Возвращает UE::RHICore::FDefaultTextureInitializer(RHICmdList, CreateTextureInternal(RHICmdList, CreateDesc))
1457 Вызывает check(EnumHasAnyFlags(CreateDesc.InitialState, ERHIAccess::SRVMask))
1461 Объявляет — FCreateTextureResult CreateResult = BeginCreateTextureInternal(CreateDesc, nullptr);
1462 Объявляет — const bool bUseHostImageCopies = Device->GetOptionalExtensions().HasEXTHostImageCopy && !CreateResult.bClear && CreateResult.Texture && VKHasAllFlags(CreateResult.Texture->ImageUsageFlags, VK_IMAGE_USAGE_HOST_TRANSFER_BIT);
1465 Если (bUseHostImageCopies)
1468   Записывает в CreateResult.DefaultLayout значение VK_IMAGE_LAYOUT_UNDEFINED
1470 Объявляет — FVulkanTexture* Texture = FinalizeCreateTextureInternal(RHICmdList, CreateResult);
1472 Если (bUseHostImageCopies)
1474   Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData)
1476     Вызывает checkf(CreateDesc.BulkData, TEXT("InitAction was BulkData, but none was specified!"))
1477     Вызывает Texture->HostUploadInitialData(RHICmdList, reinterpret_cast<const uint8*>(CreateDesc.BulkData->GetResourceBulkData()), CreateDesc.BulkData->GetResourceBulkDataSize())
1480     Вызывает CreateDesc.BulkData->Discard()
1482     Возвращает UE::RHICore::FDefaultTextureInitializer(RHICmdList, Texture)
1484   Иначе
1484     Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
1486       Объявляет — const uint64 UploadMemorySize = UE::RHITextureUtils::CalculateTextureSize(CreateDesc);
1487       Объявляет — uint8* UploadMemory = reinterpret_cast<uint8*>(FMemory::Malloc(UploadMemorySize));
1489       Возвращает UE::RHICore::FBaseTextureInitializerImplementation(RHICmdList, Texture, UploadMemory, UploadMemorySize, [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadMemory, UploadMemorySize](FRHICommandListBase& RHICmdList) mutable { Texture->HostUploadInitialData(RHICmdList, UploadMemory, UploadMemorySize); FMemory::Free(UploadMemory); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); }, [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadMemory, UploadMemorySize](FRHITextureInitializer::FSubresourceIndex SubresourceIndex) mutable { const FRHITextureDesc& TextureDesc = Texture->GetDesc(); uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::VulkanTexture::CalculateSubresourceOffset(TextureDesc, SubresourceIndex, SubresourceStride, SubresourceSize); checkf(Offset + SubresourceSize <= UploadMemorySize, TEXT("Subresource(Face=%d,Array=%d,Mip=%d) access out of bounds: Offset=%lld + SubresourceSize=%lld > UploadMemorySize=%lld"), SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex, SubresourceIndex.MipIndex, Offset, SubresourceSize, UploadMemorySize); FRHITextureSubresourceInitializer Result{}; Result.Data = UploadMemory + Offset; Result.Stride = SubresourceStride; Result.Size = SubresourceSize; return Result; } )
1518 Иначе
1520   Объявляет — const uint64 UploadMemorySize = UE::RHITextureUtils::CalculateTextureSize(CreateDesc);
1523   Объявляет — VulkanRHI::FStagingBuffer* UploadBuffer = Device->GetStagingManager().AcquireBuffer(UploadMemorySize);
1524   Объявляет — void* const UploadData = UploadBuffer->GetMappedPointer();
1526   Объявляет — UE::RHICore::FBaseTextureInitializerImplementation Initializer(RHICmdList, Texture, UploadData, UploadMemorySize, [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadBuffer](FRHICommandListBase& RHICmdList) mutable { Texture->UploadInitialData(RHICmdList, UploadBuffer); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); }, [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadBuffer](FRHITextureInitializer::FSubresourceIndex SubresourceIndex) mutable { const FRHITextureDesc& TextureDesc = Texture->GetDesc(); uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::VulkanTexture::CalculateSubresourceOffset(TextureDesc, SubresourceIndex, SubresourceStride, SubresourceSize); check(Offset + SubresourceSize <= UploadBuffer->GetSize()); FRHITextureSubresourceInitializer Result{}; Result.Data = reinterpret_cast<uint8*>(UploadBuffer->GetMappedPointer()) + Offset; Result.Stride = SubresourceStride; Result.Size = SubresourceSize; return Result; } );
1550   Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData)
1552     Вызывает check(CreateDesc.BulkData)
1553     Вызывает check(UploadMemorySize >= CreateDesc.BulkData->GetResourceBulkDataSize())
1555     Вызывает FMemory::Memcpy(UploadData, CreateDesc.BulkData->GetResourceBulkData(), CreateDesc.BulkData->GetResourceBulkDataSize())
1558     Вызывает CreateDesc.BulkData->Discard()
1560     Возвращает MoveTemp(Initializer)
1562   Иначе
1562     Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
1564       Возвращает MoveTemp(Initializer)
1568 Возвращает UE::RHICore::HandleUnknownTextureInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1600480"></a>

## FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980502

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1491 · function

```
FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980502(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1491–1495

```
1490 Захват лямбды — [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadMemory, UploadMemorySize]
1492 Вызывает Texture->HostUploadInitialData(RHICmdList, UploadMemory, UploadMemorySize)
1493 Вызывает FMemory::Free(UploadMemory)
1494 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1600481"></a>

## FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980602

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1497 · function

```
FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980602(FRHITextureInitializer::FSubresourceIndex SubresourceIndex)
```

Лямбда AST · строки 1497–1514

```
1496 Захват лямбды — [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadMemory, UploadMemorySize]
1498 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
1500 Объявляет — uint64 SubresourceStride = 0;
1501 Объявляет — uint64 SubresourceSize = 0;
1502 Объявляет — const uint64 Offset = UE::VulkanTexture::CalculateSubresourceOffset(TextureDesc, SubresourceIndex, SubresourceStride, SubresourceSize);
1503 Вызывает checkf(Offset + SubresourceSize <= UploadMemorySize, TEXT("Subresource(Face=%d,Array=%d,Mip=%d) access out of bounds: Offset=%lld + SubresourceSize=%lld > UploadMemorySize=%lld"), SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex, SubresourceIndex.MipIndex, Offset, SubresourceSize, UploadMemorySize)
1508 Объявляет — FRHITextureSubresourceInitializer Result{};
1509 Записывает в Result.Data значение UploadMemory + Offset
1510 Записывает в Result.Stride значение SubresourceStride
1511 Записывает в Result.Size значение SubresourceSize
1513 Возвращает Result
```

<a id="sym-1600482"></a>

## FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980702

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1528 · function

```
FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980702(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1528–1531

```
1527 Захват лямбды — [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadBuffer]
1529 Вызывает Texture->UploadInitialData(RHICmdList, UploadBuffer)
1530 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1600483"></a>

## FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980802

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1533 · function

```
FVulkanDynamicRHI::RHICreateTextureInitializer::__anon6d5799980802(FRHITextureInitializer::FSubresourceIndex SubresourceIndex)
```

Лямбда AST · строки 1533–1547

```
1532 Захват лямбды — [Texture = TRefCountPtr<FVulkanTexture>(Texture), UploadBuffer]
1534 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
1536 Объявляет — uint64 SubresourceStride = 0;
1537 Объявляет — uint64 SubresourceSize = 0;
1538 Объявляет — const uint64 Offset = UE::VulkanTexture::CalculateSubresourceOffset(TextureDesc, SubresourceIndex, SubresourceStride, SubresourceSize);
1539 Вызывает check(Offset + SubresourceSize <= UploadBuffer->GetSize())
1541 Объявляет — FRHITextureSubresourceInitializer Result{};
1542 Записывает в Result.Data значение reinterpret_cast<uint8*>(UploadBuffer->GetMappedPointer()) + Offset
1543 Записывает в Result.Stride значение SubresourceStride
1544 Записывает в Result.Size значение SubresourceSize
1546 Возвращает Result
```

<a id="sym-1600484"></a>

## FVulkanDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1571 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 1571–1576

```
1573 Вызывает UE_LOGF(LogVulkan, Fatal, "RHIAsyncCreateTexture2D is not supported")
1574 Вызывает VULKAN_SIGNAL_UNIMPLEMENTED()
1575 Возвращает FTextureRHIRef()
```

<a id="sym-1600485"></a>

## FVulkanDynamicRHI::RHILockTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1580 · function

```
FRHILockTextureResult FVulkanDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1580–1599

```
1582 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
1584 Объявляет — FVulkanTexture* Texture = ResourceCast(Arguments.Texture);
1586 Объявляет — FRHILockTextureResult Result{};
1587 Вызывает Texture->GetMipSize(Arguments.MipIndex, Result.ByteCount)
1588 Вызывает Texture->GetMipStride(Arguments.MipIndex, Result.Stride)
1590 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device->GetStagingManager().AcquireBuffer(Result.ByteCount);
1592 Объявляет — FScopeLock Lock(&GTextureMapLock);
1593 Вызывает GRHILockTracker.Lock(Arguments, reinterpret_cast<void*>(StagingBuffer), false)
1596 Записывает в Result.Data значение StagingBuffer->GetMappedPointer()
1598 Возвращает Result
```

<a id="sym-1600486"></a>

## FVulkanDynamicRHI::RHIUnlockTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1601 · function

```
void FVulkanDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1601–1641

```
1603 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
1605 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = nullptr;
1607 Объявляет — FScopeLock Lock(&GTextureMapLock);
1608 Объявляет — const FRHILockTracker::FTextureLockParams Params = GRHILockTracker.Unlock(Arguments);
1609 Записывает в StagingBuffer значение reinterpret_cast<VulkanRHI::FStagingBuffer*>(Params.Data)
1610 Вызывает checkf(StagingBuffer, TEXT("Texture was not locked!"))
1613 Объявляет — FVulkanTexture* Texture = ResourceCast(Arguments.Texture);
1614 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
1616 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Desc, Arguments);
1618 Объявляет — uint32 MipWidth = FMath::Max<uint32>(Desc.Extent.X >> Arguments.MipIndex, 0);
1619 Объявляет — uint32 MipHeight = FMath::Max<uint32>(Desc.Extent.Y >> Arguments.MipIndex, 0);
1621 Вызывает ensure(!(MipHeight == 0 && MipWidth == 0))
1623 Записывает в MipWidth значение FMath::Max<uint32>(MipWidth, 1)
1624 Записывает в MipHeight значение FMath::Max<uint32>(MipHeight, 1)
1626 Объявляет — VkBufferImageCopy Region{};
1627 Записывает в Region.imageSubresource.aspectMask значение Texture->GetPartialAspectMask()
1628 Записывает в Region.imageSubresource.mipLevel значение Arguments.MipIndex
1629 Записывает в Region.imageSubresource.baseArrayLayer значение ArrayIndex
1630 Записывает в Region.imageSubresource.layerCount значение 1
1631 Записывает в Region.imageExtent.width значение MipWidth
1632 Записывает в Region.imageExtent.height значение MipHeight
1633 Записывает в Region.imageExtent.depth значение 1
1635 Объявляет — const bool bNeedsTransition = RHICmdList.NeedsExtraTransitions();
1636 Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanTexture::InternalLockWrite"), [Texture, Region, StagingBuffer, bNeedsTransition](FRHICommandListBase& ExecutingCmdList) { FVulkanTexture::InternalLockWrite(FVulkanCommandListContext::Get(ExecutingCmdList), Texture, Region, StagingBuffer, bNeedsTransition); })
```

<a id="sym-1600487"></a>

## FVulkanDynamicRHI::RHIUnlockTexture::__anon6d5799980902

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1638 · function

```
FVulkanDynamicRHI::RHIUnlockTexture::__anon6d5799980902(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1638–1640

```
1637 Захват лямбды — [Texture, Region, StagingBuffer, bNeedsTransition]
1639 Вызывает FVulkanTexture::InternalLockWrite(FVulkanCommandListContext::Get(ExecutingCmdList), Texture, Region, StagingBuffer, bNeedsTransition)
```

<a id="sym-1600488"></a>

## FVulkanDynamicRHI::InternalUpdateTexture2D

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1644 · function

```
void FVulkanDynamicRHI::InternalUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST с фрагментами · строки 1644–1697

```
1646 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
1648 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[TextureRHI->GetFormat()];
1650 Вызывает check(UpdateRegion.Width % FormatInfo.BlockSizeX == 0)
1651 Вызывает check(UpdateRegion.Height % FormatInfo.BlockSizeY == 0)
1652 Вызывает check(UpdateRegion.DestX % FormatInfo.BlockSizeX == 0)
1653 Вызывает check(UpdateRegion.DestY % FormatInfo.BlockSizeY == 0)
1654 Вызывает check(UpdateRegion.SrcX % FormatInfo.BlockSizeX == 0)
1655 Вызывает check(UpdateRegion.SrcY % FormatInfo.BlockSizeY == 0)
1657 Объявляет — const uint32 SrcXInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcX, FormatInfo.BlockSizeX);
1658 Объявляет — const uint32 SrcYInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcY, FormatInfo.BlockSizeY);
1659 Объявляет — const uint32 WidthInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
1660 Объявляет — const uint32 HeightInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
1662 Объявляет — const VkPhysicalDeviceLimits& Limits = Device->GetLimits();
1664 Объявляет — const size_t StagingPitch = static_cast<size_t>(WidthInBlocks) * FormatInfo.BlockBytes;
1665 Объявляет — const size_t StagingBufferSize = Align(StagingPitch * HeightInBlocks, Limits.minMemoryMapAlignment);
1667 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device->GetStagingManager().AcquireBuffer(StagingBufferSize);
1668 Объявляет — void* RESTRICT StagingMemory = StagingBuffer->GetMappedPointer();
1670 Объявляет — const uint8* CopySrc = SourceData + FormatInfo.BlockBytes * SrcXInBlocks + SourcePitch * SrcYInBlocks;
1671 Объявляет — uint8* CopyDst = (uint8*)StagingMemory;
1672 Цикл — for (uint32 BlockRow = 0; BlockRow < HeightInBlocks; BlockRow++)
1674   Вызывает FMemory::Memcpy(CopyDst, CopySrc, WidthInBlocks * FormatInfo.BlockBytes)
1675   Обновляет CopySrc операцией += с SourcePitch
1676   Обновляет CopyDst операцией += с StagingPitch
1679 Объявляет — const FIntVector MipDimensions = TextureRHI->GetMipDimensions(MipIndex);
1680 Объявляет — VkBufferImageCopy Region{};
1681 Записывает в Region.imageSubresource.aspectMask значение VK_IMAGE_ASPECT_COLOR_BIT
1682 Записывает в Region.imageSubresource.mipLevel значение MipIndex
1683 Записывает в Region.imageSubresource.layerCount значение 1
1684 Записывает в Region.imageOffset.x значение UpdateRegion.DestX
1685 Записывает в Region.imageOffset.y значение UpdateRegion.DestY
1686 Записывает в Region.imageExtent.width значение FMath::Min(UpdateRegion.Width, static_cast<uint32>(MipDimensions.X) - UpdateRegion.DestX)
1687 Записывает в Region.imageExtent.height значение FMath::Min(UpdateRegion.Height, static_cast<uint32>(MipDimensions.Y) - UpdateRegion.DestY)
1688 Записывает в Region.imageExtent.depth значение 1
1690 Объявляет — FVulkanTexture* Texture = ResourceCast(TextureRHI);
1691 Объявляет — const bool bNeedsTransition = RHICmdList.NeedsExtraTransitions();
1692 Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanTexture::InternalLockWrite"), [Texture, Region, StagingBuffer, bNeedsTransition](FRHICommandListBase& ExecutingCmdList) { FVulkanTexture::InternalLockWrite(FVulkanCommandListContext::Get(ExecutingCmdList), Texture, Region, StagingBuffer, bNeedsTransition); })
```

<a id="sym-1600489"></a>

## FVulkanDynamicRHI::InternalUpdateTexture2D::__anon6d5799980a02

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1694 · function

```
FVulkanDynamicRHI::InternalUpdateTexture2D::__anon6d5799980a02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1694–1696

```
1693 Захват лямбды — [Texture, Region, StagingBuffer, bNeedsTransition]
1695 Вызывает FVulkanTexture::InternalLockWrite(FVulkanCommandListContext::Get(ExecutingCmdList), Texture, Region, StagingBuffer, bNeedsTransition)
```

<a id="sym-1600490"></a>

## FVulkanDynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1699 · function

```
FUpdateTexture3DData FVulkanDynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

AST · строки 1699–1709

```
1701 Объявляет — const int32 FormatSize = PixelFormatBlockBytes[Texture->GetFormat()];
1702 Объявляет — const int32 RowPitch = UpdateRegion.Width * FormatSize;
1703 Объявляет — const int32 DepthPitch = UpdateRegion.Width * UpdateRegion.Height * FormatSize;
1705 Объявляет — SIZE_T MemorySize = static_cast<SIZE_T>(DepthPitch)* UpdateRegion.Depth;
1706 Объявляет — uint8* Data = (uint8*)FMemory::Malloc(MemorySize);
1708 Возвращает FUpdateTexture3DData(Texture, MipIndex, UpdateRegion, RowPitch, DepthPitch, Data, MemorySize, GFrameNumberRenderThread)
```

<a id="sym-1600491"></a>

## FVulkanDynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1711 · function

```
void FVulkanDynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

AST · строки 1711–1720

```
1713 Вызывает check(IsInParallelRenderingThread())
1714 Вызывает check(GFrameNumberRenderThread == UpdateData.FrameNumber)
1716 Вызывает InternalUpdateTexture3D(RHICmdList, UpdateData.Texture, UpdateData.MipIndex, UpdateData.UpdateRegion, UpdateData.RowPitch, UpdateData.DepthPitch, UpdateData.Data)
1718 Вызывает FMemory::Free(UpdateData.Data)
1719 Записывает в UpdateData.Data значение nullptr
```

<a id="sym-1600492"></a>

## FVulkanDynamicRHI::InternalUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1722 · function

```
void FVulkanDynamicRHI::InternalUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST с фрагментами · строки 1722–1801

```
1724 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
1725 Объявляет — FVulkanTexture* Texture = ResourceCast(TextureRHI);
1727 Объявляет — const EPixelFormat PixelFormat = Texture->GetDesc().Format;
1728 Объявляет — const int32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
1729 Объявляет — const int32 BlockSizeY = GPixelFormats[PixelFormat].BlockSizeY;
1730 Объявляет — const int32 BlockSizeZ = GPixelFormats[PixelFormat].BlockSizeZ;
1731 Объявляет — const int32 BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
1732 Объявляет — const VkFormat Format = UEToVkTextureFormat(PixelFormat, false);
1734 Вызывает ensure(BlockSizeZ == 1)
1736 Объявляет — const VkPhysicalDeviceLimits& Limits = Device->GetLimits();
1738 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = nullptr;
1739 Объявляет — const uint32 NumBlocksX = (uint32)FMath::DivideAndRoundUp<int32>(UpdateRegion.Width, (uint32)BlockSizeX);
1740 Объявляет — const uint32 NumBlocksY = (uint32)FMath::DivideAndRoundUp<int32>(UpdateRegion.Height, (uint32)BlockSizeY);
1741 Вызывает check(NumBlocksX * BlockBytes <= SourceRowPitch)
1742 Вызывает check(NumBlocksX * BlockBytes * NumBlocksY <= SourceDepthPitch)
1744 Объявляет — const uint32 DestRowPitch = NumBlocksX * BlockBytes;
1745 Объявляет — const uint32 DestSlicePitch = DestRowPitch * NumBlocksY;
1747 Объявляет — const uint32 BufferSize = Align(DestSlicePitch * UpdateRegion.Depth, Limits.minMemoryMapAlignment);
1748 Записывает в StagingBuffer значение Device->GetStagingManager().AcquireBuffer(BufferSize)
1749 Объявляет — void* RESTRICT Memory = StagingBuffer->GetMappedPointer();
1751 Вызывает ensure(UpdateRegion.SrcX == 0)
1752 Вызывает ensure(UpdateRegion.SrcY == 0)
1754 Операция — uint8* RESTRICT DestData = (uint8*)Memory
1755 Цикл — for (uint32 Depth = 0; Depth < UpdateRegion.Depth; Depth++)
1757   Операция — uint8* RESTRICT SourceRowData = (uint8*)SourceData + SourceDepthPitch * Depth
1758   Цикл — for (uint32 Height = 0; Height < NumBlocksY; ++Height)
1760     Вызывает FMemory::Memcpy(DestData, SourceRowData, NumBlocksX * BlockBytes)
1761     Обновляет DestData операцией += с DestRowPitch
1762     Обновляет SourceRowData операцией += с SourceRowPitch
1765 Объявляет — uint32 TextureSizeX = FMath::Max(1u, TextureRHI->GetSizeX() >> MipIndex);
1766 Объявляет — uint32 TextureSizeY = FMath::Max(1u, TextureRHI->GetSizeY() >> MipIndex);
1767 Объявляет — uint32 TextureSizeZ = FMath::Max(1u, TextureRHI->GetSizeZ() >> MipIndex);
1771 Объявляет — const bool bUseSlices = Device->GetOptionalExtensions().HasKHRMaintenance5 && Device->GetOptionalExtensions().HasKHRMaintenance9 && !EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_ReservedResource);
1773 Объявляет — const VkBufferImageCopy Region = { .bufferOffset = 0, .bufferRowLength = 0, // zero assumes tightly packed buffer .bufferImageHeight = 0, // zero assumes tightly packed buffer .imageSubresource = { .aspectMask = VK_IMAGE_ASPECT_COLOR_BIT, .mipLevel = MipIndex, .baseArrayLayer = 0, .layerCount = bUseSlices ? VK_REMAINING_ARRAY_LAYERS : 1 }, .imageOffset = { .x = (int32)UpdateRegion.DestX, .y = (int32)UpdateRegion.DestY, .z = (int32)UpdateRegion.DestZ }, .imageExtent = { .width = (uint32)FMath::Min((int32)(TextureSizeX - UpdateRegion.DestX), (int32)UpdateRegion.Width), .height = (uint32)FMath::Min((int32)(TextureSizeY - UpdateRegion.DestY), (int32)UpdateRegion.Height), .depth = (uint32)FMath::Min((int32)(TextureSizeZ - UpdateRegion.DestZ), (int32)UpdateRegion.Depth) } };
1795 Объявляет — const bool bNeedsTransition = RHICmdList.NeedsExtraTransitions();
1796 Вызывает RHICmdList.EnqueueLambda(TEXT("FVulkanTexture::InternalLockWrite"), [Texture, Region, StagingBuffer, bNeedsTransition](FRHICommandListBase& ExecutingCmdList) { FVulkanTexture::InternalLockWrite(FVulkanCommandListContext::Get(ExecutingCmdList), Texture, Region, StagingBuffer, bNeedsTransition); })
```

<a id="sym-1600493"></a>

## FVulkanDynamicRHI::InternalUpdateTexture3D::__anon6d5799980b02

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1798 · function

```
FVulkanDynamicRHI::InternalUpdateTexture3D::__anon6d5799980b02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1798–1800

```
1797 Захват лямбды — [Texture, Region, StagingBuffer, bNeedsTransition]
1799 Вызывает FVulkanTexture::InternalLockWrite(FVulkanCommandListContext::Get(ExecutingCmdList), Texture, Region, StagingBuffer, bNeedsTransition)
```

<a id="sym-1600494"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1806 · function

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,const FRHITransientHeapAllocation * InTransientHeapAllocation)
```

AST с фрагментами · строки 1806–1970

```
1807 Инициализирует — : FRHITexture(InCreateDesc) , Device(&InDevice) , ImageOwnerType(EImageOwnerType::LocalOwner)
1811 Вызывает VULKAN_TRACK_OBJECT_CREATE(FVulkanTexture, this)
1813 Если (EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_CPUReadback))
1815   Вызывает check(InCreateDesc.NumSamples == 1)
1816   Вызывает check(InCreateDesc.ArraySize == 1)
1818   Записывает в CpuReadbackBuffer значение new FVulkanCpuReadbackBuffer
1819   Объявляет — uint64 Size = 0;
1820   Цикл — for (uint32 Mip = 0; Mip < InCreateDesc.NumMips; ++Mip)
1822     Объявляет — uint64 LocalSize = 0;
1823     Вызывает GetMipSize(Mip, LocalSize)
1824     Записывает в CpuReadbackBuffer->MipOffsets[Mip] значение Size
1825     Обновляет Size операцией += с LocalSize
1828   Записывает в CpuReadbackBuffer->Buffer значение InDevice.CreateBuffer(Size, VK_BUFFER_USAGE_TRANSFER_DST_BIT)
1831   Объявляет — const uint32 ForcedMinAlignment = 16u;
1832   Объявляет — const VulkanRHI::EVulkanAllocationFlags AllocFlags = VulkanRHI::EVulkanAllocationFlags::HostCached | VulkanRHI::EVulkanAllocationFlags::AutoBind;
1833   Вызывает InDevice.GetMemoryManager().AllocateBufferMemory(Allocation, CpuReadbackBuffer->Buffer, AllocFlags, InCreateDesc.DebugName, ForcedMinAlignment)
1835   Объявляет — void* Memory = Allocation.GetMappedPointer(Device);
1836   Вызывает FMemory::Memzero(Memory, Size)
1837   Вызывает Allocation.FlushMappedMemory(Device)
1839   Записывает в ImageOwnerType значение EImageOwnerType::None
1840   Записывает в ViewFormat значение StorageFormat = UEToVkTextureFormat(InCreateDesc.Format, false)
1843   Вызывает VulkanRHI::vkGetBufferMemoryRequirements(InDevice.GetHandle(), CpuReadbackBuffer->Buffer, &MemoryRequirements)
1845   Завершает вызов без значения
1848 Объявляет — FImageCreateInfo ImageCreateInfo;
1849 Вызывает FVulkanTexture::GenerateImageCreateInfo(ImageCreateInfo, InDevice, InCreateDesc, &StorageFormat, &ViewFormat)
1851 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(InDevice.GetHandle(), &ImageCreateInfo.ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &Image))
1854 Вызывает VulkanRHI::vkGetImageMemoryRequirements(InDevice.GetHandle(), Image, &MemoryRequirements)
1856 Вызывает VULKAN_SET_DEBUG_NAME(InDevice, VK_OBJECT_TYPE_IMAGE, Image, TEXT("%s:(FVulkanTexture*)0x%p"), InCreateDesc.DebugName ? InCreateDesc.DebugName : TEXT("?"), this)
1858 Записывает в FullAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, true, true)
1859 Записывает в PartialAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, false, true)
1864 Если (ImageCreateInfo.ImageCreateInfo.tiling != VK_IMAGE_TILING_OPTIMAL)
1866   Обновляет MemProps операцией |= с VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
1869 Объявляет — const bool bRenderTarget = EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable);
1870 Объявляет — const bool bUAV = EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_UAV);
1871 Объявляет — const bool bExternal = EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_External);
1872 Объявляет — const bool bIsTransientResource = (InTransientHeapAllocation != nullptr) && InTransientHeapAllocation->IsValid();
1874 Объявляет — VkMemoryPropertyFlags MemoryFlags = VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT;
1876 Объявляет — bool bMemoryless = EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_Memoryless) && InDevice.GetDeviceMemoryManager().SupportsMemoryless();
1877 Если (bMemoryless)
1879   Если (ensureMsgf(bRenderTarget, TEXT("Memoryless surfaces can only be used for render targets")))
1881     Обновляет MemoryFlags операцией |= с VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT
1883   Иначе
1885     Записывает в bMemoryless значение false
1889 Если (EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_ReservedResource))
1891   Вызывает check(!bIsTransientResource)
1892   Записывает в ReservedResourceData значение MakeUnique<FVulkanReservedResourceData>()
1893   Записывает в ReservedResourceData->MemoryRequirements значение MemoryRequirements
1895   Объявляет — const uint64 SparseBlockSize = (uint64)CVarVulkanSparseImageAllocSizeMB.GetValueOnAnyThread() * 1024 * 1024;
1896   Записывает в ReservedResourceData->LastBlockSize значение Align(MemoryRequirements.size % SparseBlockSize, GRHIGlobals.ReservedResources.TileSizeInBytes)
1897   Записывает в ReservedResourceData->BlockCount значение MemoryRequirements.size / SparseBlockSize
1898   Если (ReservedResourceData->LastBlockSize == 0)
1900     Записывает в ReservedResourceData->LastBlockSize значение SparseBlockSize
1902   Иначе
1904     Операция — ReservedResourceData->BlockCount++
1907   Вызывает checkf(SparseBlockSize % ReservedResourceData->MemoryRequirements.alignment == 0, TEXT("The value of r.Vulkan.SparseImageAllocSizeMB (%dMB) is not compatible with this resource's tile size requirements (%lld)."), CVarVulkanSparseImageAllocSizeMB.GetValueOnAnyThread(), ReservedResourceData->MemoryRequirements.alignment)
1910   Вызывает checkf(ReservedResourceData->LastBlockSize % ReservedResourceData->MemoryRequirements.alignment == 0, TEXT("The value of GRHIGlobals.ReservedResources.TileSizeInBytes (%d) is not compatible with this resource's tile size requirements (%lld)."), GRHIGlobals.ReservedResources.TileSizeInBytes, ReservedResourceData->MemoryRequirements.alignment)
1914   Вызывает VulkanTextureAllocated(GetDesc(), MemoryRequirements.size)
1916 Иначе
1918   Если (bIsTransientResource)
1920     Вызывает check(!bMemoryless)
1921     Вызывает check(InTransientHeapAllocation->Offset % MemoryRequirements.alignment == 0)
1922     Вызывает check(InTransientHeapAllocation->Size >= MemoryRequirements.size)
1923     Записывает в Allocation значение FVulkanTransientHeap::GetVulkanAllocation(*InTransientHeapAllocation)
1925   Иначе
1927     Объявляет — VulkanRHI::EVulkanAllocationMetaType MetaType = (bRenderTarget || bUAV) ? VulkanRHI::EVulkanAllocationMetaImageRenderTarget : VulkanRHI::EVulkanAllocationMetaImageOther;
1928     Ветка препроцессора — #if VULKAN_SUPPORTS_DEDICATED_ALLOCATION
1929       Объявляет — extern int32 GVulkanEnableDedicatedImageMemory;
1931       Объявляет — VkDeviceSize SizeToBeConsideredForDedicated = 12 * 1024 * 1024;
1932       Если ((bRenderTarget || MemoryRequirements.size >= SizeToBeConsideredForDedicated) && !bMemoryless && GVulkanEnableDedicatedImageMemory)
1934         Объявляет — constexpr bool bForceDedicated = false;
1935         Если (!InDevice.GetMemoryManager().AllocateDedicatedImageMemory(Allocation, this, Image, MemoryFlags, MetaType, bExternal, bForceDedicated, __FILE__, __LINE__))
1937           Вызывает checkNoEntry()
1940       Фрагмент с неоднозначным синтаксисом — else
1943     Если (!InDevice.GetMemoryManager().AllocateImageMemory(Allocation, this, MemoryRequirements, MemoryFlags, MetaType, bExternal, __FILE__, __LINE__))
1945       Вызывает checkNoEntry()
1950     Вызывает VulkanTextureAllocated(GetDesc(), Allocation.Size)
1952   Вызывает Allocation.BindImage(Device, Image)
1955 Записывает в Tiling значение ImageCreateInfo.ImageCreateInfo.tiling
1956 Вызывает check(Tiling == VK_IMAGE_TILING_LINEAR || Tiling == VK_IMAGE_TILING_OPTIMAL)
1957 Записывает в ImageUsageFlags значение ImageCreateInfo.ImageCreateInfo.usage
1959 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
1960 Объявляет — const VkImageViewType ViewType = GetViewType();
1961 Объявляет — const bool bIsSRGB = EnumHasAllFlags(InCreateDesc.Flags, TexCreate_SRGB);
1962 Если (ViewFormat == VK_FORMAT_UNDEFINED)
1964   Записывает в StorageFormat значение UEToVkTextureFormat(InCreateDesc.Format, false)
1965   Записывает в ViewFormat значение UEToVkTextureFormat(InCreateDesc.Format, bIsSRGB)
1966   Вызывает checkf(StorageFormat != VK_FORMAT_UNDEFINED, TEXT("Pixel Format %d not defined!"), (int32)InCreateDesc.Format)
1969 Вызывает InitViews(ImageUsageFlags)
```

<a id="sym-1600495"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 1972 · function

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,VkImage InImage,const FVulkanRHIExternalImageDeleteCallbackInfo & InExternalImageDeleteCallbackInfo)
```

AST · строки 1972–2017

```
1973 Инициализирует — : FRHITexture(InCreateDesc) , Device(&InDevice) , Image(InImage) , ExternalImageDeleteCallbackInfo(InExternalImageDeleteCallbackInfo) , ImageOwnerType(EImageOwnerType::ExternalOwner)
1979 Вызывает VULKAN_TRACK_OBJECT_CREATE(FVulkanTexture, this)
1982 Записывает в StorageFormat значение UEToVkTextureFormat(InCreateDesc.Format, false)
1984 Вызывает checkf(InCreateDesc.Format == PF_Unknown || StorageFormat != VK_FORMAT_UNDEFINED, TEXT("PixelFormat %d, is not supported for images"), (int32)InCreateDesc.Format)
1986 Записывает в ViewFormat значение UEToVkTextureFormat(InCreateDesc.Format, EnumHasAllFlags(InCreateDesc.Flags, TexCreate_SRGB))
1987 Записывает в FullAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, true, true)
1988 Записывает в PartialAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, false, true)
1991 Если (EnumHasAllFlags(InCreateDesc.Flags, TexCreate_Presentable) && GetTiling() == VK_IMAGE_TILING_MAX_ENUM)
1993   Записывает в Tiling значение VK_IMAGE_TILING_OPTIMAL
1996 Если (Image != VK_NULL_HANDLE)
1998   Записывает в ImageUsageFlags значение GetUsageFlagsFromCreateFlags(InDevice, InCreateDesc.Flags)
1999   Ветка препроцессора — #if VULKAN_ENABLE_WRAP_LAYER
2000     Вызывает FWrapLayer::CreateImage(VK_SUCCESS, InDevice.GetHandle(), nullptr, &Image)
2002   Вызывает VULKAN_SET_DEBUG_NAME(InDevice, VK_OBJECT_TYPE_IMAGE, Image, TEXT("%s:(FVulkanTexture*)0x%p"), InCreateDesc.DebugName ? InCreateDesc.DebugName : TEXT("?"), this)
2004   Объявляет — const bool bRenderTarget = EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable);
2005   Объявляет — const bool bDoInitialClear = bRenderTarget;
2006   Объявляет — const VkImageLayout InitialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
2008   Если (!EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_Presentable))
2010     Объявляет — FRHICommandList& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
2011     Вызывает SetInitialImageState(RHICmdList, InitialLayout, bDoInitialClear, InCreateDesc.ClearValue, false)
2016 Вызывает InitViews(DefaultImageUsageFlags)
```

<a id="sym-1600496"></a>

## CleanupVulkanAndroidTextureResources

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2030 · function

```
void CleanupVulkanAndroidTextureResources(void * UserData)
```

AST · строки 2030–2063

```
2032 Вызывает check(UserData)
2033 Объявляет — FVulkanAndroidTextureResources* VulkanResources = static_cast<FVulkanAndroidTextureResources*>(UserData);
2035 Если (VulkanResources->Device)
2037   Вызывает VulkanResources->Device->GetDeferredDeletionQueue().EnqueueFunc([VulkanResources](FVulkanDevice& Device) { if (VulkanResources->SamplerYcbcrConversion != VK_NULL_HANDLE) { VulkanRHI::vkDestroySamplerYcbcrConversion(Device.GetHandle(), VulkanResources->SamplerYcbcrConversion, VULKAN_CPU_ALLOCATOR); } if (VulkanResources->DeviceMemory != VK_NULL_HANDLE) { VulkanRHI::vkFreeMemory(Device.GetHandle(), VulkanResources->DeviceMemory, VULKAN_CPU_ALLOCATOR); } if (VulkanResources->Image != VK_NULL_HANDLE) { VulkanRHI::vkDestroyImage(Device.GetHandle(), VulkanResources->Image, VULKAN_CPU_ALLOCATOR); } if (VulkanResources->HardwareBuffer) { AHardwareBuffer_release(VulkanResources->HardwareBuffer); } delete VulkanResources; })
```

<a id="sym-1600497"></a>

## CleanupVulkanAndroidTextureResources::__anon6d5799980c02

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2038 · function

```
CleanupVulkanAndroidTextureResources::__anon6d5799980c02(FVulkanDevice& Device)
```

Лямбда AST · строки 2038–2060

```
2037 Захват лямбды — [VulkanResources]
2039 Если (VulkanResources->SamplerYcbcrConversion != VK_NULL_HANDLE)
2041   Вызывает VulkanRHI::vkDestroySamplerYcbcrConversion(Device.GetHandle(), VulkanResources->SamplerYcbcrConversion, VULKAN_CPU_ALLOCATOR)
2044 Если (VulkanResources->DeviceMemory != VK_NULL_HANDLE)
2046   Вызывает VulkanRHI::vkFreeMemory(Device.GetHandle(), VulkanResources->DeviceMemory, VULKAN_CPU_ALLOCATOR)
2049 Если (VulkanResources->Image != VK_NULL_HANDLE)
2051   Вызывает VulkanRHI::vkDestroyImage(Device.GetHandle(), VulkanResources->Image, VULKAN_CPU_ALLOCATOR)
2054 Если (VulkanResources->HardwareBuffer)
2056   Вызывает AHardwareBuffer_release(VulkanResources->HardwareBuffer)
2059 Операция — delete VulkanResources
```

<a id="sym-1600498"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2065 · function

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,const AHardwareBuffer_Desc & HardwareBufferDesc,AHardwareBuffer * HardwareBuffer)
```

AST · строки 2065–2215

```
2066 Инициализирует — : FRHITexture(InCreateDesc) , Device(&InDevice) , ImageOwnerType(EImageOwnerType::ExternalOwner)
2070 Вызывает VULKAN_TRACK_OBJECT_CREATE(FVulkanTexture, this)
2072 Вызывает check(HardwareBuffer)
2073 Вызывает AHardwareBuffer_acquire(HardwareBuffer)
2075 Объявляет — VkDevice VulkanDevice = InDevice.GetHandle();
2077 Объявляет — VkAndroidHardwareBufferFormatPropertiesANDROID HardwareBufferFormatProperties;
2078 Вызывает ZeroVulkanStruct(HardwareBufferFormatProperties, VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID)
2080 Объявляет — VkAndroidHardwareBufferPropertiesANDROID HardwareBufferProperties;
2081 Вызывает ZeroVulkanStruct(HardwareBufferProperties, VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID)
2082 Записывает в HardwareBufferProperties.pNext значение &HardwareBufferFormatProperties
2084 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkGetAndroidHardwareBufferPropertiesANDROID(VulkanDevice, HardwareBuffer, &HardwareBufferProperties))
2086 Объявляет — VkExternalFormatANDROID ExternalFormat;
2087 Вызывает ZeroVulkanStruct(ExternalFormat, VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_ANDROID)
2088 Записывает в ExternalFormat.externalFormat значение HardwareBufferFormatProperties.externalFormat
2090 Объявляет — VkExternalMemoryImageCreateInfo ExternalMemoryImageCreateInfo;
2091 Вызывает ZeroVulkanStruct(ExternalMemoryImageCreateInfo, VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO)
2092 Записывает в ExternalMemoryImageCreateInfo.handleTypes значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_ANDROID_HARDWARE_BUFFER_BIT_ANDROID
2093 Записывает в ExternalMemoryImageCreateInfo.pNext значение &ExternalFormat
2095 Объявляет — VkImageCreateInfo ImageCreateInfo;
2096 Вызывает ZeroVulkanStruct(ImageCreateInfo, VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO)
2097 Записывает в ImageCreateInfo.imageType значение VK_IMAGE_TYPE_2D
2098 Записывает в ImageCreateInfo.format значение VK_FORMAT_UNDEFINED
2099 Записывает в ImageCreateInfo.extent.width значение HardwareBufferDesc.width
2100 Записывает в ImageCreateInfo.extent.height значение HardwareBufferDesc.height
2101 Записывает в ImageCreateInfo.extent.depth значение 1
2102 Записывает в ImageCreateInfo.mipLevels значение 1
2103 Записывает в ImageCreateInfo.arrayLayers значение HardwareBufferDesc.layers
2105 Записывает в ImageCreateInfo.flags значение 0
2106 Записывает в ImageCreateInfo.samples значение VK_SAMPLE_COUNT_1_BIT
2108 Записывает в ImageCreateInfo.tiling значение VK_IMAGE_TILING_OPTIMAL
2109 Записывает в ImageCreateInfo.usage значение VK_IMAGE_USAGE_SAMPLED_BIT
2110 Записывает в ImageCreateInfo.sharingMode значение VK_SHARING_MODE_EXCLUSIVE
2111 Записывает в ImageCreateInfo.queueFamilyIndexCount значение 0
2112 Записывает в ImageCreateInfo.pQueueFamilyIndices значение nullptr
2113 Записывает в ImageCreateInfo.initialLayout значение VK_IMAGE_LAYOUT_UNDEFINED
2115 Записывает в ImageCreateInfo.pNext значение &ExternalMemoryImageCreateInfo
2117 Объявляет — VkImage VulkanImage;
2118 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(VulkanDevice, &ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &VulkanImage))
2120 Объявляет — VkMemoryDedicatedAllocateInfo MemoryDedicatedAllocateInfo;
2121 Вызывает ZeroVulkanStruct(MemoryDedicatedAllocateInfo, VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO)
2122 Записывает в MemoryDedicatedAllocateInfo.image значение VulkanImage
2123 Записывает в MemoryDedicatedAllocateInfo.buffer значение VK_NULL_HANDLE
2125 Объявляет — VkImportAndroidHardwareBufferInfoANDROID ImportAndroidHardwareBufferInfo;
2126 Вызывает ZeroVulkanStruct(ImportAndroidHardwareBufferInfo, VK_STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID)
2127 Записывает в ImportAndroidHardwareBufferInfo.buffer значение HardwareBuffer
2128 Записывает в ImportAndroidHardwareBufferInfo.pNext значение &MemoryDedicatedAllocateInfo
2130 Объявляет — uint32 MemoryTypeBits = HardwareBufferProperties.memoryTypeBits;
2131 Вызывает check(MemoryTypeBits > 0)
2132 Объявляет — uint32 MemoryTypeIndex = 0;
2133 Цикл — for (;(MemoryTypeBits & 1) != 1; ++MemoryTypeIndex)
2135   Обновляет MemoryTypeBits операцией >>= с 1
2138 Объявляет — VkMemoryAllocateInfo MemoryAllocateInfo;
2139 Вызывает ZeroVulkanStruct(MemoryAllocateInfo, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO)
2140 Записывает в MemoryAllocateInfo.allocationSize значение HardwareBufferProperties.allocationSize
2141 Записывает в MemoryAllocateInfo.memoryTypeIndex значение MemoryTypeIndex
2142 Записывает в MemoryAllocateInfo.pNext значение &ImportAndroidHardwareBufferInfo
2144 Объявляет — VkDeviceMemory VulkanDeviceMemory;
2145 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkAllocateMemory(VulkanDevice, &MemoryAllocateInfo, VULKAN_CPU_ALLOCATOR, &VulkanDeviceMemory))
2146 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkBindImageMemory(VulkanDevice, VulkanImage, VulkanDeviceMemory, 0))
2148 Объявляет — VkSamplerYcbcrConversionCreateInfo SamplerYcbcrConversionCreateInfo;
2149 Вызывает ZeroVulkanStruct(SamplerYcbcrConversionCreateInfo, VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_CREATE_INFO)
2150 Записывает в SamplerYcbcrConversionCreateInfo.format значение VK_FORMAT_UNDEFINED
2151 Записывает в SamplerYcbcrConversionCreateInfo.ycbcrModel значение HardwareBufferFormatProperties.suggestedYcbcrModel
2152 Записывает в SamplerYcbcrConversionCreateInfo.ycbcrRange значение HardwareBufferFormatProperties.suggestedYcbcrRange
2153 Записывает в SamplerYcbcrConversionCreateInfo.components значение HardwareBufferFormatProperties.samplerYcbcrConversionComponents
2154 Записывает в SamplerYcbcrConversionCreateInfo.xChromaOffset значение HardwareBufferFormatProperties.suggestedXChromaOffset
2155 Записывает в SamplerYcbcrConversionCreateInfo.yChromaOffset значение HardwareBufferFormatProperties.suggestedYChromaOffset
2156 Записывает в SamplerYcbcrConversionCreateInfo.chromaFilter значение VK_FILTER_LINEAR
2157 Записывает в SamplerYcbcrConversionCreateInfo.forceExplicitReconstruction значение VK_FALSE
2158 Записывает в SamplerYcbcrConversionCreateInfo.pNext значение &ExternalFormat
2160 Объявляет — VkSamplerYcbcrConversion SamplerYcbcrConversion;
2161 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateSamplerYcbcrConversion(VulkanDevice, &SamplerYcbcrConversionCreateInfo, VULKAN_CPU_ALLOCATOR, &SamplerYcbcrConversion))
2163 Объявляет — FVulkanAndroidTextureResources* VulkanAndroidTextureResources = new FVulkanAndroidTextureResources { &InDevice, VulkanImage, VulkanDeviceMemory, SamplerYcbcrConversion, HardwareBuffer };
2172 Записывает в ExternalImageDeleteCallbackInfo значение { VulkanAndroidTextureResources, CleanupVulkanAndroidTextureResources }
2178 Записывает в Image значение VulkanImage
2183 Записывает в StorageFormat значение UEToVkTextureFormat(InCreateDesc.Format, false)
2185 Вызывает checkf(InCreateDesc.Format == PF_Unknown || StorageFormat != VK_FORMAT_UNDEFINED, TEXT("PixelFormat %d, is not supported for images"), (int32)InCreateDesc.Format)
2187 Записывает в ViewFormat значение UEToVkTextureFormat(InCreateDesc.Format, EnumHasAllFlags(InCreateDesc.Flags, TexCreate_SRGB))
2188 Записывает в FullAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, true, true)
2189 Записывает в PartialAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, false, true)
2192 Если (EnumHasAllFlags(InCreateDesc.Flags, TexCreate_Presentable) && GetTiling() == VK_IMAGE_TILING_MAX_ENUM)
2194   Записывает в Tiling значение VK_IMAGE_TILING_OPTIMAL
2197 Если (Image != VK_NULL_HANDLE)
2199   Записывает в ImageUsageFlags значение GetUsageFlagsFromCreateFlags(InDevice, InCreateDesc.Flags)
2200   Ветка препроцессора — #if VULKAN_ENABLE_WRAP_LAYER
2201     Вызывает FWrapLayer::CreateImage(VK_SUCCESS, InDevice.GetHandle(), nullptr, &Image)
2203   Вызывает VULKAN_SET_DEBUG_NAME(InDevice, VK_OBJECT_TYPE_IMAGE, Image, TEXT("%s:(FVulkanTexture*)0x%p"), InCreateDesc.DebugName ? InCreateDesc.DebugName : TEXT("?"), this)
2205   Объявляет — const bool bRenderTarget = EnumHasAnyFlags(InCreateDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable);
2206   Объявляет — const bool bDoInitialClear = bRenderTarget;
2207   Объявляет — const VkImageLayout InitialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
2209   Объявляет — FRHICommandList& RHICmdList = FRHICommandListImmediate::Get();
2210   Вызывает SetInitialImageState(RHICmdList, InitialLayout, bDoInitialClear, InCreateDesc.ClearValue, false)
2214 Вызывает InitViews(DefaultImageUsageFlags, SamplerYcbcrConversion)
```

<a id="sym-1600499"></a>

## CreateTextureViewDesc

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2220 · function

```
FVulkanTextureViewDesc CreateTextureViewDesc(FVulkanTexture * Texture,VkImageUsageFlags ViewUsageFlags,VkSamplerYcbcrConversion SamplerYcbcrConversion)
```

AST · строки 2220–2248

```
2222 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
2223 Объявляет — const bool bHasUAVFormat = (Desc.UAVFormat != PF_Unknown) && (Desc.UAVFormat != Desc.Format);
2225 Если (EnumHasAllFlags(Desc.Flags, ETextureCreateFlags::SRGB) || (bHasUAVFormat && !UE::PixelFormat::HasCapabilities(Desc.Format, EPixelFormatCapabilities::UAV)))
2227   Записывает в ViewUsageFlags значение (ViewUsageFlags & ~VK_IMAGE_USAGE_STORAGE_BIT)
2230 Объявляет — const bool bUseIdentitySwizzle = !Texture->SupportsSampling() || (Texture->ViewFormat == VK_FORMAT_UNDEFINED);
2234 Объявляет — FVulkanTextureViewDesc ViewDesc;
2235 Записывает в ViewDesc.ViewType значение Texture->GetViewType()
2236 Записывает в ViewDesc.AspectFlags значение Texture->GetFullAspectMask()
2237 Записывает в ViewDesc.UEFormat значение Desc.Format
2238 Записывает в ViewDesc.Format значение Texture->ViewFormat
2239 Записывает в ViewDesc.FirstMip значение 0
2240 Записывает в ViewDesc.NumMips значение FMath::Max(Desc.NumMips, (uint8)1u)
2241 Записывает в ViewDesc.ArraySliceIndex значение 0
2242 Записывает в ViewDesc.NumArraySlices значение Texture->GetNumberOfArrayLevels()
2243 Записывает в ViewDesc.bUseIdentitySwizzle значение bUseIdentitySwizzle
2244 Записывает в ViewDesc.ImageUsageFlags значение ViewUsageFlags
2245 Записывает в ViewDesc.SamplerYcbcrConversion значение SamplerYcbcrConversion
2247 Возвращает ViewDesc
```

<a id="sym-1600500"></a>

## FVulkanTexture::InitViews

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2250 · function

```
void FVulkanTexture::InitViews(VkImageUsageFlags ViewUsageFlags,VkSamplerYcbcrConversion SamplerYcbcrConversion)
```

AST · строки 2250–2298

```
2252 Если (Image != VK_NULL_HANDLE && GetViewType() != VK_IMAGE_VIEW_TYPE_MAX_ENUM)
2254   Объявляет — const FVulkanTextureViewDesc ViewDesc = CreateTextureViewDesc(this, ViewUsageFlags, SamplerYcbcrConversion);
2256   Если (DefaultView)
2258     Вызывает DefaultView->Invalidate()
2259     Вызывает DefaultView->CreateTextureView(Image, ViewDesc)
2261   Иначе
2263     Объявляет — const ERHIDescriptorType DescriptorType = (FullAspectMask != PartialAspectMask) ? ERHIDescriptorType::Invalid : SupportsSampling() ? ERHIDescriptorType::TextureSRV : ERHIDescriptorType::TextureUAV;
2267     Записывает в DefaultView значение new FVulkanView(*Device, DescriptorType)
2268     Вызывает DefaultView->CreateTextureView(Image, ViewDesc)
2271   Если (FullAspectMask == PartialAspectMask)
2273     Записывает в PartialView значение DefaultView
2275   Иначе
2277     Объявляет — FVulkanTextureViewDesc PartialViewDesc = ViewDesc;
2279     Записывает в PartialViewDesc.AspectFlags значение PartialAspectMask
2280     Записывает в PartialViewDesc.bUseIdentitySwizzle значение false
2281     Записывает в PartialViewDesc.SamplerYcbcrConversion значение VK_NULL_HANDLE
2283     Если (PartialView)
2285       Вызывает PartialView->Invalidate()
2286       Вызывает PartialView->CreateTextureView(Image, PartialViewDesc)
2288     Иначе
2290       Объявляет — const ERHIDescriptorType DescriptorType = SupportsSampling() ? ERHIDescriptorType::TextureSRV : ERHIDescriptorType::TextureUAV;
2293       Записывает в PartialView значение new FVulkanView(*Device, DescriptorType)
2294       Вызывает PartialView->CreateTextureView(Image, PartialViewDesc)
```

<a id="sym-1600501"></a>

## FVulkanTexture::UpdateViews

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2300 · function

```
void FVulkanTexture::UpdateViews(const FVulkanContextArray & Contexts,VkImageUsageFlags ViewUsageFlags,VkSamplerYcbcrConversion SamplerYcbcrConversion)
```

AST · строки 2300–2342

```
2302 Если (Image != VK_NULL_HANDLE && GetViewType() != VK_IMAGE_VIEW_TYPE_MAX_ENUM)
2304   Объявляет — const FVulkanTextureViewDesc ViewDesc = CreateTextureViewDesc(this, ViewUsageFlags, SamplerYcbcrConversion);
2305   Объявляет — const ERHIDescriptorType DescriptorType = SupportsSampling() ? ERHIDescriptorType::TextureSRV : ERHIDescriptorType::TextureUAV;
2307   Если (DefaultView)
2309     Вызывает DefaultView->Invalidate()
2310     Вызывает DefaultView->UpdateTextureView(Contexts, Image, ViewDesc)
2312   Иначе
2314     Записывает в DefaultView значение new FVulkanView(*Device, DescriptorType)
2315     Вызывает DefaultView->CreateTextureView(Image, ViewDesc)
2318   Если (FullAspectMask == PartialAspectMask)
2320     Записывает в PartialView значение DefaultView
2322   Иначе
2324     Объявляет — FVulkanTextureViewDesc PartialViewDesc = ViewDesc;
2326     Записывает в PartialViewDesc.AspectFlags значение PartialAspectMask
2327     Записывает в PartialViewDesc.bUseIdentitySwizzle значение false
2328     Записывает в PartialViewDesc.SamplerYcbcrConversion значение VK_NULL_HANDLE
2330     Если (PartialView)
2332       Вызывает PartialView->Invalidate()
2333       Вызывает PartialView->UpdateTextureView(Contexts, Image, PartialViewDesc)
2335     Иначе
2337       Записывает в PartialView значение new FVulkanView(*Device, DescriptorType)
2338       Вызывает PartialView->CreateTextureView(Image, PartialViewDesc)
```

<a id="sym-1600502"></a>

## FVulkanTexture::FindOrAddInternalView

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2345 · function

```
FVulkanView * FVulkanTexture::FindOrAddInternalView(const FVulkanTextureViewDesc & ViewDesc)
```

AST · строки 2345–2370

```
2347 Если ((ImageOwnerType == EImageOwnerType::Aliased) && AliasedTexture.IsValid())
2349   Возвращает ResourceCast(AliasedTexture)->FindOrAddInternalView(ViewDesc)
2353 Объявляет — FRWScopeLock ScopedLock(GInternalViewRWLock, SLT_ReadOnly);
2354 Если (FVulkanView** VulkanView = InternalViews.Find(ViewDesc.GetHash()))
2356   Возвращает *VulkanView
2360 Объявляет — FRWScopeLock ScopedLock(GInternalViewRWLock, SLT_Write);
2361 Объявляет — FVulkanView*& VulkanView = InternalViews.FindOrAdd(ViewDesc.GetHash(), nullptr);
2362 Если (!VulkanView)
2365   Объявляет — const ERHIDescriptorType DescriptorType = VKHasAnyFlags(ViewDesc.ImageUsageFlags, VK_IMAGE_USAGE_SAMPLED_BIT) ? ERHIDescriptorType::TextureSRV : ERHIDescriptorType::Invalid;
2366   Записывает в VulkanView значение new FVulkanView(*Device, DescriptorType)
2367   Вызывает VulkanView->CreateTextureView(Image, ViewDesc)
2369 Возвращает VulkanView
```

<a id="sym-1600503"></a>

## FVulkanTexture::FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2372 · function

```
FVulkanTexture::FVulkanTexture(FVulkanDevice & InDevice,const FRHITextureCreateDesc & InCreateDesc,FTextureRHIRef & SrcTextureRHI)
```

AST · строки 2372–2401

```
2373 Инициализирует — : FRHITexture(InCreateDesc) , Device(&InDevice) , ImageOwnerType(EImageOwnerType::Aliased)
2377 Вызывает VULKAN_TRACK_OBJECT_CREATE(FVulkanTexture, this)
2380 Записывает в StorageFormat значение UEToVkTextureFormat(InCreateDesc.Format, false)
2382 Вызывает checkf(InCreateDesc.Format == PF_Unknown || StorageFormat != VK_FORMAT_UNDEFINED, TEXT("PixelFormat %d, is not supported for images"), (int32)InCreateDesc.Format)
2384 Записывает в ViewFormat значение UEToVkTextureFormat(InCreateDesc.Format, EnumHasAllFlags(InCreateDesc.Flags, TexCreate_SRGB))
2385 Записывает в FullAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, true, true)
2386 Записывает в PartialAspectMask значение VulkanRHI::GetAspectMaskFromUEFormat(InCreateDesc.Format, false, true)
2389 Если (EnumHasAllFlags(InCreateDesc.Flags, TexCreate_Presentable) && GetTiling() == VK_IMAGE_TILING_MAX_ENUM)
2391   Записывает в Tiling значение VK_IMAGE_TILING_OPTIMAL
2394 Объявляет — FImageCreateInfo ImageCreateInfo;
2395 Вызывает FVulkanTexture::GenerateImageCreateInfo(ImageCreateInfo, InDevice, InCreateDesc, &StorageFormat, &ViewFormat)
2397 Записывает в ImageUsageFlags значение ImageCreateInfo.ImageCreateInfo.usage
2400 Вызывает AliasTextureResources(SrcTextureRHI)
```

<a id="sym-1600504"></a>

## FVulkanTexture::~FVulkanTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2403 · function

```
FVulkanTexture::~FVulkanTexture()
```

AST · строки 2403–2423

```
2405 Вызывает VULKAN_TRACK_OBJECT_DELETE(FVulkanTexture, this)
2406 Если (ImageOwnerType != EImageOwnerType::Aliased)
2408   Если (PartialView != DefaultView)
2410     Операция — delete PartialView
2413   Операция — delete DefaultView
2415   Перебор — for (auto& Pair : InternalViews)
2417     Операция — delete Pair.Value
2419   Вызывает InternalViews.Reset()
2421   Вызывает DestroySurface()
```

<a id="sym-1600505"></a>

## FVulkanTexture::AliasTextureResources

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2425 · function

```
void FVulkanTexture::AliasTextureResources(FTextureRHIRef & SrcTextureRHI)
```

AST · строки 2425–2433

```
2427 Объявляет — FVulkanTexture* SrcTexture = ResourceCast(SrcTextureRHI);
2429 Записывает в Image значение SrcTexture->Image
2430 Записывает в DefaultView значение SrcTexture->DefaultView
2431 Записывает в PartialView значение SrcTexture->PartialView
2432 Записывает в AliasedTexture значение SrcTexture
```

<a id="sym-1600506"></a>

## FVulkanTexture::UpdateLinkedViews

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2435 · function

```
void FVulkanTexture::UpdateLinkedViews(const FVulkanContextArray & Contexts)
```

AST · строки 2435–2452

```
2437 Вызывает UpdateViews(Contexts, ImageUsageFlags)
2439 Объявляет — const bool bRenderTarget = EnumHasAnyFlags(GetDesc().Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable);
2440 Если (bRenderTarget)
2442   Вызывает Device->NotifyDeletedImage(Image, true)
2445 Перебор — for (TPair<uint32, FVulkanView*>& Pair : InternalViews)
2447   Операция — delete Pair.Value
2449 Вызывает InternalViews.Reset()
2451 Вызывает FVulkanViewableResource::UpdateLinkedViews(Contexts)
```

<a id="sym-1600507"></a>

## FVulkanTexture::Move

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2454 · function

```
void FVulkanTexture::Move(FVulkanDevice & InDevice,const FVulkanContextArray & Contexts,VulkanRHI::FVulkanAllocation & NewAllocation)
```

AST · строки 2454–2477

```
2456 Объявляет — const uint64 Size = GetMemorySize();
2457 Объявляет — static uint64 TotalSize = 0;
2458 Обновляет TotalSize операцией += с Size
2459 Если (GVulkanLogDefrag)
2461   Вызывает UE_LOGF(LogVulkanRHI, Display, "Moving Surface, %d <<-- %d    :::: %ls\n", NewAllocation.Offset, 42, *GetName().ToString())
2462   Вызывает UE_LOGF(LogVulkanRHI, Display, "Moved %8.4fkb %8.4fkb   TB %p  :: IMG %p   %-40ls\n", Size / (1024.f), TotalSize / (1024.f), this, reinterpret_cast<const void*>(Image), *GetName().ToString())
2465 Объявляет — const ETextureCreateFlags UEFlags = GetDesc().Flags;
2466 Объявляет — const bool bRenderTarget = EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable);
2467 Объявляет — const bool bUAV = EnumHasAnyFlags(UEFlags, TexCreate_UAV);
2468 Вызывает checkf(bRenderTarget || bUAV, TEXT("Surface must be a RenderTarget or a UAV in order to be moved.  UEFlags=0x%x"), (int32)UEFlags)
2469 Вызывает checkf(Tiling == VK_IMAGE_TILING_OPTIMAL, TEXT("Tiling [%s] is not supported for move, only VK_IMAGE_TILING_OPTIMAL"), VK_TYPE_TO_STRING(VkImageTiling, Tiling))
2471 Вызывает InternalMoveSurface(InDevice, *Contexts[ERHIPipeline::Graphics], NewAllocation)
2474 Вызывает Allocation.Swap(NewAllocation)
2476 Вызывает UpdateLinkedViews(Contexts)
```

<a id="sym-1600508"></a>

## FVulkanTexture::Evict

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2479 · function

```
void FVulkanTexture::Evict(FVulkanDevice & InDevice,const FVulkanContextArray & Contexts)
```

AST · строки 2479–2524

```
2481 Вызывает check(AliasedTexture == nullptr)
2482 Объявляет — const uint64 Size = GetMemorySize();
2483 Объявляет — static uint64 TotalSize = 0;
2484 Обновляет TotalSize операцией += с Size
2485 Если (GVulkanLogDefrag)
2487   Вызывает FGenericPlatformMisc::LowLevelOutputDebugStringf(TEXT("Evicted %8.4fkb %8.4fkb   TB %p  :: IMG %p   %-40s\n"), Size / (1024.f), TotalSize / (1024.f), this, Image, *GetName().ToString())
2491 Вызывает check(0 == CpuReadbackBuffer)
2492 Вызывает checkf(MemProps == VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT, TEXT("Can't evict surface that isn't device local.  MemoryProperties=%s"), VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, MemProps))
2493 Вызывает checkf(VulkanRHI::GetAspectMaskFromUEFormat(GetDesc().Format, true, true) == FullAspectMask, TEXT("FullAspectMask (%s) does not match with PixelFormat (%d)"), VK_FLAGS_TO_STRING(VkImageAspectFlags, FullAspectMask), (int32)GetDesc().Format)
2494 Вызывает checkf(VulkanRHI::GetAspectMaskFromUEFormat(GetDesc().Format, false, true) == PartialAspectMask, TEXT("PartialAspectMask (%s) does not match with PixelFormat (%d)"), VK_FLAGS_TO_STRING(VkImageAspectFlags, PartialAspectMask), (int32)GetDesc().Format)
2496 Объявляет — const ETextureCreateFlags UEFlags = GetDesc().Flags;
2497 Объявляет — const bool bRenderTarget = EnumHasAnyFlags(UEFlags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable);
2498 Объявляет — const bool bUAV = EnumHasAnyFlags(UEFlags, TexCreate_UAV);
2500 Вызывает checkf(!bRenderTarget, TEXT("RenderTargets do not support evict."))
2501 Вызывает checkf(!bUAV, TEXT("UAV do not support evict."))
2503 Записывает в MemProps значение InDevice.GetDeviceMemoryManager().GetEvictedMemoryProperties()
2506 Объявляет — VulkanRHI::FVulkanAllocation HostAllocation;
2507 Объявляет — const VulkanRHI::EVulkanAllocationMetaType MetaType = VulkanRHI::EVulkanAllocationMetaImageOther;
2508 Если (!InDevice.GetMemoryManager().AllocateImageMemory(HostAllocation, this, MemoryRequirements, MemProps, MetaType, false, __FILE__, __LINE__))
2510   Вызывает InDevice.GetMemoryManager().HandleOOM()
2511   Вызывает checkNoEntry()
2514 Вызывает InternalMoveSurface(InDevice, *Contexts[ERHIPipeline::Graphics], HostAllocation)
2517 Вызывает Device->GetMemoryManager().FreeVulkanAllocation(Allocation)
2518 Вызывает Allocation.Swap(HostAllocation)
2520 Вызывает VULKAN_SET_DEBUG_NAME(InDevice, VK_OBJECT_TYPE_IMAGE, Image, TEXT("(FVulkanTexture*)0x%p [hostimage]"), this)
2522 Вызывает UpdateLinkedViews(Contexts)
```

<a id="sym-1600509"></a>

## FVulkanTexture::GetTextureResourceInfo

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2526 · function

```
bool FVulkanTexture::GetTextureResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 2526–2531

```
2528 Записывает в OutResourceInfo значение FRHIResourceInfo()
2529 Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение GetMemorySize()
2530 Возвращает true
```

<a id="sym-1600510"></a>

## FVulkanDynamicRHI::RHIBindDebugLabelName

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2533 · function

```
void FVulkanDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,const TCHAR * Name)
```

AST · строки 2533–2540

```
2535 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
2536   Вызывает TextureRHI->SetName(Name)
2538   Вызывает SetVulkanResourceName(Device, ResourceCast(TextureRHI), Name)
```

<a id="sym-1600511"></a>

## FVulkanDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2542 · function

```
FDynamicRHI::FRHICalcTextureSizeResult FVulkanDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

AST · строки 2542–2601

```
2547 Объявляет — FRHITextureDesc CleanDesc = Desc;
2548 Записывает в CleanDesc.UAVFormat значение PF_Unknown
2549 Записывает в CleanDesc.ClearValue значение FClearValueBinding::None
2550 Записывает в CleanDesc.ExtData значение 0
2553 Записывает в CleanDesc.NumMips значение (uint8)FMath::Min(FMath::FloorLog2(FMath::Max(CleanDesc.Extent.X, FMath::Max(CleanDesc.Extent.Y, (int32)CleanDesc.Depth))) + 1, (uint32)CleanDesc.NumMips)
2555 Объявляет — static TMap<FRHITextureDesc, VkMemoryRequirements> TextureSizes;
2556 Объявляет — static FCriticalSection TextureSizesLock;
2558 Объявляет — VkMemoryRequirements* Found = nullptr;
2560 Объявляет — FScopeLock Lock(&TextureSizesLock);
2561 Записывает в Found значение TextureSizes.Find(CleanDesc)
2562 Если (Found)
2564   Возвращает { (uint64)Found->size, (uint32)Found->alignment }
2569 Объявляет — FVulkanTexture::FImageCreateInfo TmpCreateInfo;
2570 Вызывает FVulkanTexture::GenerateImageCreateInfo(TmpCreateInfo, *Device, CleanDesc, nullptr, nullptr, false)
2572 Объявляет — VkMemoryRequirements OutMemReq;
2574 Если (Device->GetOptionalExtensions().HasKHRMaintenance4)
2576   Объявляет — VkDeviceImageMemoryRequirements ImageMemReq;
2577   Вызывает ZeroVulkanStruct(ImageMemReq, VK_STRUCTURE_TYPE_DEVICE_IMAGE_MEMORY_REQUIREMENTS)
2578   Записывает в ImageMemReq.pCreateInfo значение &TmpCreateInfo.ImageCreateInfo
2579   Записывает в ImageMemReq.planeAspect значение (VulkanRHI::GetAspectMaskFromUEFormat(CleanDesc.Format, true, true) == VK_IMAGE_ASPECT_COLOR_BIT) ? VK_IMAGE_ASPECT_COLOR_BIT : VK_IMAGE_ASPECT_DEPTH_BIT
2581   Объявляет — VkMemoryRequirements2 MemReq2;
2582   Вызывает ZeroVulkanStruct(MemReq2, VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2)
2584   Вызывает VulkanRHI::vkGetDeviceImageMemoryRequirementsKHR(Device->GetHandle(), &ImageMemReq, &MemReq2)
2585   Записывает в OutMemReq значение MemReq2.memoryRequirements
2587 Иначе
2589   Объявляет — VkImage TmpImage;
2590   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImage(Device->GetHandle(), &TmpCreateInfo.ImageCreateInfo, VULKAN_CPU_ALLOCATOR, &TmpImage))
2591   Вызывает VulkanRHI::vkGetImageMemoryRequirements(Device->GetHandle(), TmpImage, &OutMemReq)
2592   Вызывает VulkanRHI::vkDestroyImage(Device->GetHandle(), TmpImage, VULKAN_CPU_ALLOCATOR)
2596 Объявляет — FScopeLock Lock(&TextureSizesLock);
2597 Вызывает TextureSizes.Add(CleanDesc, OutMemReq)
2600 Возвращает { (uint64)OutMemReq.size, (uint32)OutMemReq.alignment }
```

<a id="sym-1600512"></a>

## FVulkanCommandListContext::RHICopyTexture

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2603 · function

```
void FVulkanCommandListContext::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 2603–2733

```
2605 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
2606 Вызывает check(SourceTexture && DestTexture)
2608 Объявляет — FVulkanTexture* Source = ResourceCast(SourceTexture);
2609 Объявляет — FVulkanTexture* Dest = ResourceCast(DestTexture);
2611 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
2612 Вызывает check(CommandBuffer.IsOutsideRenderPass())
2614 Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[DestTexture->GetDesc().Format];
2615 Объявляет — const FRHITextureDesc& SourceDesc = SourceTexture->GetDesc();
2616 Объявляет — const FRHITextureDesc& DestDesc = DestTexture->GetDesc();
2617 Объявляет — const FIntVector SourceXYZ = SourceDesc.GetSize();
2618 Объявляет — const FIntVector DestXYZ = DestDesc.GetSize();
2620 Вызывает check(!EnumHasAnyFlags(Source->GetDesc().Flags, TexCreate_CPUReadback))
2621 Если (EnumHasAllFlags(Dest->GetDesc().Flags, TexCreate_CPUReadback))
2623   Вызывает checkf(CopyInfo.DestSliceIndex == 0, TEXT("Slices not supported in TexCreate_CPUReadback textures"))
2624   Вызывает checkf(CopyInfo.DestPosition.IsZero(), TEXT("Destination position not supported in TexCreate_CPUReadback textures"))
2625   Объявляет — FIntVector Size = CopyInfo.Size;
2626   Если (Size == FIntVector::ZeroValue)
2628     Вызывает ensure(SourceXYZ.X <= DestXYZ.X && SourceXYZ.Y <= DestXYZ.Y)
2629     Записывает в Size.X значение FMath::Max<uint32>(1u, SourceXYZ.X >> CopyInfo.SourceMipIndex)
2630     Записывает в Size.Y значение FMath::Max<uint32>(1u, SourceXYZ.Y >> CopyInfo.SourceMipIndex)
2631     Записывает в Size.Z значение FMath::Max<uint32>(1u, SourceXYZ.Z >> CopyInfo.SourceMipIndex)
2633   Объявляет — VkBufferImageCopy CopyRegion[MAX_TEXTURE_MIP_COUNT];
2634   Вызывает FMemory::Memzero(CopyRegion)
2636   Объявляет — const FVulkanCpuReadbackBuffer* CpuReadbackBuffer = Dest->GetCpuReadbackBuffer();
2637   Объявляет — const uint32 SourceSliceIndex = CopyInfo.SourceSliceIndex;
2638   Объявляет — const uint32 SourceMipIndex = CopyInfo.SourceMipIndex;
2639   Объявляет — const uint32 DestMipIndex = CopyInfo.DestMipIndex;
2640   Цикл — for (uint32 Index = 0; Index < CopyInfo.NumMips; ++Index)
2642     Записывает в CopyRegion[Index].bufferOffset значение CpuReadbackBuffer->MipOffsets[DestMipIndex + Index]
2643     Записывает в CopyRegion[Index].bufferRowLength значение Size.X
2644     Записывает в CopyRegion[Index].bufferImageHeight значение Size.Y
2645     Записывает в CopyRegion[Index].imageSubresource.aspectMask значение Source->GetFullAspectMask()
2646     Записывает в CopyRegion[Index].imageSubresource.mipLevel значение SourceMipIndex + Index
2647     Записывает в CopyRegion[Index].imageSubresource.baseArrayLayer значение SourceSliceIndex
2648     Записывает в CopyRegion[Index].imageSubresource.layerCount значение 1
2649     Записывает в CopyRegion[Index].imageOffset.x значение CopyInfo.SourcePosition.X
2650     Записывает в CopyRegion[Index].imageOffset.y значение CopyInfo.SourcePosition.Y
2651     Записывает в CopyRegion[Index].imageOffset.z значение CopyInfo.SourcePosition.Z
2652     Записывает в CopyRegion[Index].imageExtent.width значение Size.X
2653     Записывает в CopyRegion[Index].imageExtent.height значение Size.Y
2654     Записывает в CopyRegion[Index].imageExtent.depth значение Size.Z
2656     Записывает в Size.X значение FMath::Max(1, Size.X / 2)
2657     Записывает в Size.Y значение FMath::Max(1, Size.Y / 2)
2658     Записывает в Size.Z значение FMath::Max(1, Size.Z / 2)
2661   Вызывает VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), Source->Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, CpuReadbackBuffer->Buffer, CopyInfo.NumMips, &CopyRegion[0])
2663   Объявляет — FVulkanPipelineBarrier BarrierMemory;
2664   Вызывает BarrierMemory.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_HOST_BIT)
2665   Вызывает BarrierMemory.Execute(&CommandBuffer)
2667 Иначе
2669   Объявляет — VkImageCopy Region;
2670   Вызывает FMemory::Memzero(Region)
2671   Если (CopyInfo.Size == FIntVector::ZeroValue)
2674     Записывает в Region.extent.width значение FMath::Max<uint32>(1u, SourceXYZ.X >> CopyInfo.SourceMipIndex)
2675     Записывает в Region.extent.height значение FMath::Max<uint32>(1u, SourceXYZ.Y >> CopyInfo.SourceMipIndex)
2676     Записывает в Region.extent.depth значение FMath::Max<uint32>(1u, SourceXYZ.Z >> CopyInfo.SourceMipIndex)
2677     Вызывает ensure(Region.extent.width <= (uint32)DestXYZ.X && Region.extent.height <= (uint32)DestXYZ.Y)
2679   Иначе
2681     Вызывает ensure(CopyInfo.Size.X > 0 && CopyInfo.Size.X <= DestXYZ.X && CopyInfo.Size.Y > 0 && CopyInfo.Size.Y <= DestXYZ.Y)
2682     Записывает в Region.extent.width значение FMath::Max(1, CopyInfo.Size.X)
2683     Записывает в Region.extent.height значение FMath::Max(1, CopyInfo.Size.Y)
2684     Записывает в Region.extent.depth значение FMath::Max(1, CopyInfo.Size.Z)
2686   Записывает в Region.srcSubresource.aspectMask значение Source->GetFullAspectMask()
2687   Записывает в Region.srcSubresource.baseArrayLayer значение CopyInfo.SourceSliceIndex
2688   Записывает в Region.srcSubresource.layerCount значение CopyInfo.NumSlices
2689   Записывает в Region.srcSubresource.mipLevel значение CopyInfo.SourceMipIndex
2690   Записывает в Region.srcOffset.x значение CopyInfo.SourcePosition.X
2691   Записывает в Region.srcOffset.y значение CopyInfo.SourcePosition.Y
2692   Записывает в Region.srcOffset.z значение CopyInfo.SourcePosition.Z
2693   Записывает в Region.dstSubresource.aspectMask значение Dest->GetFullAspectMask()
2694   Записывает в Region.dstSubresource.baseArrayLayer значение CopyInfo.DestSliceIndex
2695   Записывает в Region.dstSubresource.layerCount значение CopyInfo.NumSlices
2696   Записывает в Region.dstSubresource.mipLevel значение CopyInfo.DestMipIndex
2697   Записывает в Region.dstOffset.x значение CopyInfo.DestPosition.X
2698   Записывает в Region.dstOffset.y значение CopyInfo.DestPosition.Y
2699   Записывает в Region.dstOffset.z значение CopyInfo.DestPosition.Z
2701   Цикл — for (uint32 Index = 0; Index < CopyInfo.NumMips; ++Index)
2703     Вызывает VulkanRHI::vkCmdCopyImage(CommandBuffer.GetHandle(), Source->Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, Dest->Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &Region)
2708     Операция — ++Region.srcSubresource.mipLevel
2709     Операция — ++Region.dstSubresource.mipLevel
2712     Если (Index != CopyInfo.NumMips - 1)
2714       Обновляет Region.srcOffset.x операцией /= с 2
2715       Обновляет Region.srcOffset.y операцией /= с 2
2716       Обновляет Region.srcOffset.z операцией /= с 2
2718       Обновляет Region.dstOffset.x операцией /= с 2
2719       Обновляет Region.dstOffset.y операцией /= с 2
2720       Обновляет Region.dstOffset.z операцией /= с 2
2722       Записывает в Region.extent.width значение FMath::Max<uint32>(Region.extent.width / 2, 1u)
2723       Записывает в Region.extent.height значение FMath::Max<uint32>(Region.extent.height / 2, 1u)
2724       Записывает в Region.extent.depth значение FMath::Max<uint32>(Region.extent.depth / 2, 1u)
2727       Вызывает ensure(Region.srcOffset.x % PixelFormatInfo.BlockSizeX == 0 && Region.srcOffset.y % PixelFormatInfo.BlockSizeY == 0 && Region.srcOffset.z % PixelFormatInfo.BlockSizeZ == 0)
2728       Вызывает ensure(Region.dstOffset.x % PixelFormatInfo.BlockSizeX == 0 && Region.dstOffset.y % PixelFormatInfo.BlockSizeY == 0 && Region.dstOffset.z % PixelFormatInfo.BlockSizeZ == 0)
```

<a id="sym-1600513"></a>

## FVulkanCommandListContext::RHICopyBufferRegion

Source/Runtime/VulkanRHI/Private/VulkanTexture.cpp, строка 2735 · function

```
void FVulkanCommandListContext::RHICopyBufferRegion(FRHIBuffer * DstBuffer,uint64 DstOffset,FRHIBuffer * SrcBuffer,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 2735–2766

```
2737 Если (!DstBuffer || !SrcBuffer || DstBuffer == SrcBuffer || !NumBytes)
2739   Завершает вызов без значения
2742 Объявляет — FVulkanBuffer* DstBufferVk = ResourceCast(DstBuffer);
2743 Объявляет — FVulkanBuffer* SrcBufferVk = ResourceCast(SrcBuffer);
2745 Вызывает check(DstBufferVk && SrcBufferVk)
2746 Вызывает check(DstOffset + NumBytes <= DstBuffer->GetSize() && SrcOffset + NumBytes <= SrcBuffer->GetSize())
2748 Объявляет — uint64 DstOffsetVk = DstBufferVk->GetOffset() + DstOffset;
2749 Объявляет — uint64 SrcOffsetVk = SrcBufferVk->GetOffset() + SrcOffset;
2751 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
2752 Вызывает check(CommandBuffer.IsOutsideRenderPass())
2753 Объявляет — VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle();
2755 Объявляет — VkMemoryBarrier BarrierBefore = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_MEMORY_READ_BIT|VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_TRANSFER_READ_BIT| VK_ACCESS_TRANSFER_WRITE_BIT };
2756 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBufferHandle, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, 0, 1, &BarrierBefore, 0, nullptr, 0, nullptr)
2758 Объявляет — VkBufferCopy Region = {};
2759 Записывает в Region.srcOffset значение SrcOffsetVk
2760 Записывает в Region.dstOffset значение DstOffsetVk
2761 Записывает в Region.size значение NumBytes
2762 Вызывает VulkanRHI::vkCmdCopyBuffer(CommandBufferHandle, SrcBufferVk->GetHandle(), DstBufferVk->GetHandle(), 1, &Region)
2764 Объявляет — VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT };
2765 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBufferHandle, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr)
```

<a id="sym-1600514"></a>

## FVulkanTransientHeap::FVulkanTransientHeap

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 10 · function

```
FVulkanTransientHeap::FVulkanTransientHeap(const FInitializer & Initializer,FVulkanDevice & InDevice)
```

AST · строки 10–37

```
11 Инициализирует — : FRHITransientHeap(Initializer) , Device(InDevice)
14 Объявляет — EBufferUsageFlags UEBufferUsageFlags = BUF_UniformBuffer | BUF_VertexBuffer | BUF_IndexBuffer | BUF_DrawIndirect | BUF_UnorderedAccess | BUF_StructuredBuffer | BUF_ShaderResource | BUF_KeepCPUAccessible;
17 Если (InDevice.GetOptionalExtensions().HasRaytracingExtensions())
19   Обновляет UEBufferUsageFlags операцией |= с BUF_RayTracingScratch
24 Объявляет — const bool bZeroSize = false;
25 Объявляет — const VkBufferUsageFlags BufferUsageFlags = FVulkanBuffer::UEToVKBufferUsageFlags(InDevice, UEBufferUsageFlags, bZeroSize);
26 Записывает в VulkanBuffer значение InDevice.CreateBuffer(Initializer.Size, BufferUsageFlags)
27 Если (UseVulkanDescriptorCache())
29   Записывает в HandleID значение ++GVulkanBufferHandleIdCounter
33 Объявляет — const uint32 MinBufferAlignment = FMath::Max<uint32>(Initializer.Alignment, VulkanRHI::FMemoryManager::CalculateBufferAlignment(InDevice, UEBufferUsageFlags, bZeroSize));
35 Объявляет — const VulkanRHI::EVulkanAllocationFlags AllocFlags = VulkanRHI::EVulkanAllocationFlags::Dedicated | VulkanRHI::EVulkanAllocationFlags::AutoBind;
36 Вызывает InDevice.GetMemoryManager().AllocateBufferMemory(InternalAllocation, VulkanBuffer, AllocFlags, TEXT("VulkanTransientHeap"), MinBufferAlignment)
```

<a id="sym-1600515"></a>

## FVulkanTransientHeap::~FVulkanTransientHeap

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 39 · function

```
FVulkanTransientHeap::~FVulkanTransientHeap()
```

AST · строки 39–45

```
41 Вызывает Device.GetMemoryManager().FreeVulkanAllocation(InternalAllocation)
42 Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Buffer, VulkanBuffer)
43 Записывает в VulkanBuffer значение VK_NULL_HANDLE
44 Записывает в HandleID значение 0
```

<a id="sym-1600516"></a>

## FVulkanTransientHeap::GetMemoryHandle

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 47 · function

```
VkDeviceMemory FVulkanTransientHeap::GetMemoryHandle()
```

Возвращает результат InternalAllocation.GetDeviceMemoryHandle с аргументами &Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает InternalAllocation.GetDeviceMemoryHandle(&Device)
```

<a id="sym-1600517"></a>

## FVulkanTransientHeap::GetVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 52 · function

```
VulkanRHI::FVulkanAllocation FVulkanTransientHeap::GetVulkanAllocation(const FRHITransientHeapAllocation & HeapAllocation)
```

AST · строки 52–66

```
54 Объявляет — FVulkanTransientHeap* Heap = static_cast<FVulkanTransientHeap*>(HeapAllocation.Heap);
55 Вызывает check(Heap)
57 Объявляет — VulkanRHI::FVulkanAllocation TransientAlloc;
58 Вызывает TransientAlloc.Reference(Heap->InternalAllocation)
59 Записывает в TransientAlloc.VulkanHandle значение (uint64)Heap->VulkanBuffer
60 Записывает в TransientAlloc.HandleId значение Heap->HandleID
61 Обновляет TransientAlloc.Offset операцией += с HeapAllocation.Offset
62 Записывает в TransientAlloc.Size значение HeapAllocation.Size
63 Записывает в TransientAlloc.bTransient значение true
64 Вызывает check((TransientAlloc.Offset + TransientAlloc.Size) <= Heap->InternalAllocation.Size)
65 Возвращает TransientAlloc
```

<a id="sym-1600518"></a>

## FVulkanTransientHeapCache::Create

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 68 · function

```
FVulkanTransientHeapCache * FVulkanTransientHeapCache::Create(FVulkanDevice & InDevice)
```

AST · строки 68–79

```
70 Объявляет — FRHITransientHeapCache::FInitializer Initializer = FRHITransientHeapCache::FInitializer::CreateDefault();
73 Записывает в Initializer.HeapAlignment значение FMath::Max((uint32)InDevice.GetLimits().bufferImageGranularity, 256u)
76 Записывает в Initializer.bSupportsAllHeapFlags значение true
78 Возвращает new FVulkanTransientHeapCache(Initializer, InDevice)
```

<a id="sym-1600519"></a>

## FVulkanTransientHeapCache::FVulkanTransientHeapCache

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 81 · function

```
FVulkanTransientHeapCache::FVulkanTransientHeapCache(const FRHITransientHeapCache::FInitializer & Initializer,FVulkanDevice & InDevice)
```

AST · строки 81–85

```
82 Инициализирует — : FRHITransientHeapCache(Initializer) , Device(InDevice)
84 Пустое тело функции.
```

<a id="sym-1600520"></a>

## FVulkanTransientHeapCache::CreateHeap

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 87 · function

```
FRHITransientHeap * FVulkanTransientHeapCache::CreateHeap(const FRHITransientHeap::FInitializer & HeapInitializer)
```

AST · строки 87–90

```
89 Возвращает new FVulkanTransientHeap(HeapInitializer, Device)
```

<a id="sym-1600521"></a>

## FVulkanTransientResourceAllocator::FVulkanTransientResourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 93 · function

```
FVulkanTransientResourceAllocator::FVulkanTransientResourceAllocator(FVulkanTransientHeapCache & InHeapCache)
```

AST · строки 93–97

```
94 Инициализирует — : FRHITransientResourceHeapAllocator(InHeapCache) , Device(InHeapCache.Device)
96 Пустое тело функции.
```

<a id="sym-1600522"></a>

## FVulkanTransientResourceAllocator::CreateTexture

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 99 · function

```
FRHITransientTexture * FVulkanTransientResourceAllocator::CreateTexture(const FRHITextureCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 99–111

```
101 Объявляет — FDynamicRHI::FRHICalcTextureSizeResult MemReq = GDynamicRHI->RHICalcTexturePlatformSize(InCreateInfo, 0);
103 Возвращает CreateTextureInternal(InCreateInfo, InDebugName, Fences, MemReq.Size, MemReq.Align, [InCreateInfo, InDebugName, MemReq](const FRHITransientHeap::FResourceInitializer& Initializer) { FRHITextureCreateDesc CreateDesc(InCreateInfo, ERHIAccess::Discard, InDebugName); FRHITexture* Texture = FVulkanDynamicRHI::Get().CreateTextureInternal(CreateDesc, Initializer.Allocation); return new FRHITransientTexture(Texture, 0/*GpuVirtualAddress*/, Initializer.Hash, MemReq.Size, ERHITransientAllocationType::Heap, InCreateInfo); })
```

<a id="sym-1600523"></a>

## FVulkanTransientResourceAllocator::CreateTexture::__anon69fa93c80102

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 105 · function

```
FVulkanTransientResourceAllocator::CreateTexture::__anon69fa93c80102(const FRHITransientHeap::FResourceInitializer& Initializer)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [InCreateInfo, InDebugName, MemReq]
106 Объявляет — FRHITextureCreateDesc CreateDesc(InCreateInfo, ERHIAccess::Discard, InDebugName);
108 Объявляет — FRHITexture* Texture = FVulkanDynamicRHI::Get().CreateTextureInternal(CreateDesc, Initializer.Allocation);
109 Возвращает new FRHITransientTexture(Texture, 0/*GpuVirtualAddress*/, Initializer.Hash, MemReq.Size, ERHITransientAllocationType::Heap, InCreateInfo)
```

<a id="sym-1600524"></a>

## FVulkanTransientResourceAllocator::CreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 113 · function

```
FRHITransientBuffer * FVulkanTransientResourceAllocator::CreateBuffer(const FRHIBufferCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 113–132

```
115 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(InDebugName, InCreateInfo) .SetInitialState(ERHIAccess::Discard);
119 Вызывает checkf(!EnumHasAnyFlags(CreateDesc.Usage, BUF_AccelerationStructure), TEXT("AccelerationStructure not yet supported as TransientResource."))
120 Вызывает checkf(!EnumHasAnyFlags(CreateDesc.Usage, BUF_Volatile), TEXT("The volatile flag is not supported for transient resources."))
122 Объявляет — const bool bZeroSize = (CreateDesc.Size == 0);
123 Объявляет — const uint32 Alignment = VulkanRHI::FMemoryManager::CalculateBufferAlignment(Device, CreateDesc.Usage, bZeroSize);
124 Объявляет — uint64 Size = Align(CreateDesc.Size, Alignment);
126 Возвращает CreateBufferInternal(CreateDesc, InDebugName, Fences, Size, Alignment, [&Device=Device, CreateDesc, InDebugName, Size](const FRHITransientHeap::FResourceInitializer& Initializer) { FRHIBuffer* Buffer = new FVulkanBuffer(Device, CreateDesc, &Initializer.Allocation); return new FRHITransientBuffer(Buffer, 0/*GpuVirtualAddress*/, Initializer.Hash, Size, ERHITransientAllocationType::Heap, CreateDesc); })
```

<a id="sym-1600525"></a>

## FVulkanTransientResourceAllocator::CreateBuffer::__anon69fa93c80202

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.cpp, строка 128 · function

```
FVulkanTransientResourceAllocator::CreateBuffer::__anon69fa93c80202(const FRHITransientHeap::FResourceInitializer& Initializer)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [&Device=Device, CreateDesc, InDebugName, Size]
129 Объявляет — FRHIBuffer* Buffer = new FVulkanBuffer(Device, CreateDesc, &Initializer.Allocation);
130 Возвращает new FRHITransientBuffer(Buffer, 0/*GpuVirtualAddress*/, Initializer.Hash, Size, ERHITransientAllocationType::Heap, CreateDesc)
```

<a id="sym-1600526"></a>

## FVulkanTransientHeap::FVulkanTransientHeap

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 14 · prototype

```
FVulkanTransientHeap::FVulkanTransientHeap(const FInitializer & Initializer,FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600514)

<a id="sym-1600527"></a>

## FVulkanTransientHeap::~FVulkanTransientHeap

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 15 · prototype

```
FVulkanTransientHeap::~FVulkanTransientHeap()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600515)

<a id="sym-1600528"></a>

## FVulkanTransientHeap::GetMemoryHandle

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 17 · prototype

```
VkDeviceMemory FVulkanTransientHeap::GetMemoryHandle()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600516)

<a id="sym-1600529"></a>

## FVulkanTransientHeap::GetVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 18 · prototype

```
VulkanRHI::FVulkanAllocation FVulkanTransientHeap::GetVulkanAllocation(const FRHITransientHeapAllocation & TransientInitializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600517)

<a id="sym-1600530"></a>

## FVulkanTransientHeapCache::Create

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 33 · prototype

```
FVulkanTransientHeapCache * FVulkanTransientHeapCache::Create(FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600518)

<a id="sym-1600531"></a>

## FVulkanTransientHeapCache::CreateHeap

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 35 · prototype

```
FRHITransientHeap * FVulkanTransientHeapCache::CreateHeap(const FRHITransientHeap::FInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600520)

<a id="sym-1600532"></a>

## FVulkanTransientHeapCache::FVulkanTransientHeapCache

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 40 · prototype

```
FVulkanTransientHeapCache::FVulkanTransientHeapCache(const FInitializer & Initializer,FVulkanDevice & InDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1600533"></a>

## FVulkanTransientResourceAllocator::FVulkanTransientResourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 48 · prototype

```
FVulkanTransientResourceAllocator::FVulkanTransientResourceAllocator(FVulkanTransientHeapCache & InHeapCache)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600521)

<a id="sym-1600534"></a>

## FVulkanTransientResourceAllocator::SupportsResourceType

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 51 · function

```
bool FVulkanTransientResourceAllocator::SupportsResourceType(ERHITransientResourceType InType) const
```

AST · строки 51–59

```
53 Выбор ветви — switch (InType)
55   Ветка ERHITransientResourceType::Buffer
55     Возвращает true
56   Ветка ERHITransientResourceType::Texture
56     Возвращает true
57   Ветка default
57     Вызывает checkNoEntry()
57     Возвращает false
```

<a id="sym-1600535"></a>

## FVulkanTransientResourceAllocator::CreateTexture

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 60 · prototype

```
FRHITransientTexture * FVulkanTransientResourceAllocator::CreateTexture(const FRHITextureCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600522)

<a id="sym-1600536"></a>

## FVulkanTransientResourceAllocator::CreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanTransientResourceAllocator.h, строка 61 · prototype

```
FRHITransientBuffer * FVulkanTransientResourceAllocator::CreateBuffer(const FRHIBufferCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600524)

<a id="sym-1600537"></a>

## GetVkImageViewTypeForDimensionUAV

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 10 · function

```
VkImageViewType GetVkImageViewTypeForDimensionUAV(FRHIViewDesc::EDimension DescDimension,VkImageViewType TextureViewType)
```

AST · строки 10–26

```
12 Выбор ветви — switch (DescDimension)
14   Ветка FRHIViewDesc::EDimension::Texture2D
14     Возвращает VK_IMAGE_VIEW_TYPE_2D
15   Ветка FRHIViewDesc::EDimension::Texture2DArray
15     Возвращает VK_IMAGE_VIEW_TYPE_2D_ARRAY
16   Ветка FRHIViewDesc::EDimension::Texture3D
16     Возвращает VK_IMAGE_VIEW_TYPE_3D
17   Ветка FRHIViewDesc::EDimension::TextureCube
17     Возвращает VK_IMAGE_VIEW_TYPE_2D_ARRAY
18   Ветка FRHIViewDesc::EDimension::TextureCubeArray
18     Возвращает VK_IMAGE_VIEW_TYPE_2D_ARRAY
19   Ветка FRHIViewDesc::EDimension::Unknown
19     Возвращает TextureViewType
20   Ветка default
20     Выходит из ближайшего цикла или switch — break;
23 Вызывает checkf(false, TEXT("Unknown texture dimension value!"))
24 Возвращает VK_IMAGE_VIEW_TYPE_MAX_ENUM
```

<a id="sym-1600538"></a>

## GetUAVDescriptorType

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 28 · function

```
ERHIDescriptorType GetUAVDescriptorType(const FRHIViewDesc & ViewDesc)
```

AST · строки 28–51

```
30 Если (ViewDesc.IsTexture())
32   Возвращает ERHIDescriptorType::TextureUAV
35 Выбор ветви — switch (ViewDesc.Buffer.UAV.BufferType)
37   Ветка FRHIViewDesc::EBufferType::Raw
38   Ветка FRHIViewDesc::EBufferType::Structured
39     Возвращает ERHIDescriptorType::BufferUAV
41   Ветка FRHIViewDesc::EBufferType::Typed
42     Возвращает ERHIDescriptorType::TypedBufferUAV
44   Ветка FRHIViewDesc::EBufferType::AccelerationStructure
45     Возвращает ERHIDescriptorType::AccelerationStructure
47   Ветка default
48     Вызывает checkNoEntry()
49     Возвращает ERHIDescriptorType::Invalid
```

<a id="sym-1600539"></a>

## FVulkanUnorderedAccessView::FVulkanUnorderedAccessView

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 53 · function

```
FVulkanUnorderedAccessView::FVulkanUnorderedAccessView(FRHICommandListBase & RHICmdList,FVulkanDevice & InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 53–64

```
54 Инициализирует — : FRHIUnorderedAccessView(InResource, InViewDesc) , FVulkanLinkedView(InDevice, GetUAVDescriptorType(InViewDesc))
57 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { LinkHead(GetBaseResource()->LinkedViews); UpdateView({}); })
63 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1600540"></a>

## FVulkanUnorderedAccessView::FVulkanUnorderedAccessView::__anon0c0946530102

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 58 · function

```
FVulkanUnorderedAccessView::FVulkanUnorderedAccessView::__anon0c0946530102(FRHICommandListBase&)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [this]
59 Вызывает LinkHead(GetBaseResource()->LinkedViews)
60 Вызывает UpdateView({})
```

<a id="sym-1600541"></a>

## FVulkanUnorderedAccessView::GetBaseResource

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 66 · function

```
FVulkanViewableResource * FVulkanUnorderedAccessView::GetBaseResource() const
```

AST · строки 66–74

```
68 Если (IsBuffer())
70   Возвращает ResourceCast(GetBuffer())
73 Возвращает ResourceCast(GetTexture())
```

<a id="sym-1600542"></a>

## FVulkanUnorderedAccessView::UpdateView

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 76 · function

```
void FVulkanUnorderedAccessView::UpdateView(const FVulkanContextArray & Contexts)
```

AST · строки 76–141

```
78 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
79   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanUAVUpdateTime)
82 Вызывает Invalidate()
84 Если (IsBuffer())
86   Объявляет — FVulkanBuffer* Buffer = ResourceCast(GetBuffer());
87   Объявляет — auto const Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
89   Вызывает checkf(!Info.bAppendBuffer && !Info.bAtomicCounter, TEXT("UAV counters not implemented in Vulkan RHI."))
91   Если (!Info.bNullView)
93     Выбор ветви — switch (Info.BufferType)
95       Ветка FRHIViewDesc::EBufferType::Raw
96       Ветка FRHIViewDesc::EBufferType::Structured
97         Вызывает InitAsStructuredBufferView(Contexts, Buffer, Info.OffsetInBytes, Info.SizeInBytes)
98         Выходит из ближайшего цикла или switch — break;
100       Ветка FRHIViewDesc::EBufferType::Typed
101         Вызывает check(VKHasAllFlags(Buffer->GetBufferUsageFlags(), VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT))
102         Вызывает InitAsTypedBufferView(Contexts, Buffer, Info.Format, Info.OffsetInBytes, Info.SizeInBytes)
103         Выходит из ближайшего цикла или switch — break;
105       Ветка FRHIViewDesc::EBufferType::AccelerationStructure
106         Вызывает checkNoEntry()
107         Выходит из ближайшего цикла или switch — break;
109       Ветка default
110         Вызывает checkNoEntry()
111         Выходит из ближайшего цикла или switch — break;
115 Иначе
117   Объявляет — FVulkanTexture* Texture = ResourceCast(GetTexture());
118   Объявляет — auto const Info = ViewDesc.Texture.UAV.GetViewInfo(Texture);
120   Объявляет — uint32 ArrayFirst = Info.ArrayRange.First;
121   Объявляет — uint32 ArrayNum = Info.ArrayRange.Num;
122   Если (Info.Dimension == FRHIViewDesc::EDimension::TextureCube || Info.Dimension == FRHIViewDesc::EDimension::TextureCubeArray)
124     Обновляет ArrayFirst операцией *= с 6
125     Обновляет ArrayNum операцией *= с 6
126     Вызывает checkf((ArrayFirst + ArrayNum) <= Texture->GetNumberOfArrayLevels(), TEXT("View extends beyond original cube texture level count!"))
129   Объявляет — FVulkanTextureViewDesc VulkanViewDesc;
130   Записывает в VulkanViewDesc.ViewType значение GetVkImageViewTypeForDimensionUAV(Info.Dimension, Texture->GetViewType())
131   Записывает в VulkanViewDesc.AspectFlags значение Texture->GetPartialAspectMask()
132   Записывает в VulkanViewDesc.UEFormat значение Info.Format
133   Записывает в VulkanViewDesc.Format значение UEToVkTextureFormat(Info.Format, false)
134   Записывает в VulkanViewDesc.FirstMip значение Info.MipLevel
135   Записывает в VulkanViewDesc.NumMips значение 1
136   Записывает в VulkanViewDesc.ArraySliceIndex значение ArrayFirst
137   Записывает в VulkanViewDesc.NumArraySlices значение ArrayNum
138   Записывает в VulkanViewDesc.bUseIdentitySwizzle значение true
139   Вызывает InitAsTextureView(Contexts, Texture->Image, VulkanViewDesc)
```

<a id="sym-1600543"></a>

## FVulkanUnorderedAccessView::Clear

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 143 · function

```
void FVulkanUnorderedAccessView::Clear(TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> & RHICmdList,const void * ClearValue,bool bFloat)
```

AST · строки 143–253

```
145 Объявляет — auto GetValueType = [bFloat](EPixelFormat Format) { if (bFloat) { return EClearReplacementValueType::Float; } switch (Format) { case PF_R32_SINT: case PF_R16_SINT: case PF_R16G16B16A16_SINT: return EClearReplacementValueType::Int32; } return EClearReplacementValueType::Uint32; };
163 Если (IsBuffer())
165   Объявляет — FVulkanBuffer* Buffer = ResourceCast(GetBuffer());
166   Объявляет — auto const Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
168   Выбор ветви — switch (Info.BufferType)
170     Ветка FRHIViewDesc::EBufferType::Raw
171     Ветка FRHIViewDesc::EBufferType::Structured
172       Вызывает RHICmdList.RunOnContext([this, Buffer, Info, ClearValue = *static_cast<const uint32*>(ClearValue)](FVulkanCommandListContext& Context) { FVulkanCommandBuffer& CmdBuffer = Context.GetCommandBuffer(); // vkCmdFillBuffer is treated as a transfer operation for the purposes of synchronization barriers. { FVulkanPipelineBarrier BeforeBarrier; BeforeBarrier.AddMemoryBarrier(VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_TRANSFER_WRITE_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT); BeforeBarrier.Execute(&CmdBuffer); } VulkanRHI::vkCmdFillBuffer( CmdBuffer.GetHandle() , Buffer->GetHandle() , Buffer->GetOffset() + Info.OffsetInBytes , Info.SizeInBytes , ClearValue ); { FVulkanPipelineBarrier AfterBarrier; AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT); AfterBarrier.Execute(&CmdBuffer); } })
197       Выходит из ближайшего цикла или switch — break;
199     Ветка FRHIViewDesc::EBufferType::Typed
201       Объявляет — const uint32 ComputeWorkGroupCount = FMath::DivideAndRoundUp(Info.NumElements, (uint32)ClearReplacementCS::TThreadGroupSize<EClearReplacementResourceType::Buffer>::X);
203       Объявляет — FVulkanDevice& TargetDevice = FVulkanCommandListContext::Get(RHICmdList).Device;
204       Объявляет — const bool bOversizedBuffer = (ComputeWorkGroupCount > TargetDevice.GetLimits().maxComputeWorkGroupCount[0]);
206       Если (bOversizedBuffer)
208         Вызывает ClearUAVShader_T<EClearReplacementResourceType::LargeBuffer, 4, false>(RHICmdList, this, Info.NumElements, 1, 1, ClearValue, GetValueType(Info.Format))
210       Иначе
212         Вызывает ClearUAVShader_T<EClearReplacementResourceType::Buffer, 4, false>(RHICmdList, this, Info.NumElements, 1, 1, ClearValue, GetValueType(Info.Format))
215       Выходит из ближайшего цикла или switch — break;
217     Ветка default
218       Вызывает checkNoEntry()
219       Выходит из ближайшего цикла или switch — break;
222 Иначе
224   Объявляет — FVulkanTexture* Texture = ResourceCast(GetTexture());
225   Объявляет — auto const Info = ViewDesc.Texture.UAV.GetViewInfo(Texture);
227   Объявляет — FIntVector SizeXYZ = Texture->GetMipDimensions(Info.MipLevel);
229   Выбор ветви — switch (Texture->GetDesc().Dimension)
231     Ветка ETextureDimension::Texture2D
232       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2D, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, SizeXYZ.Z, ClearValue, GetValueType(Info.Format))
233       Выходит из ближайшего цикла или switch — break;
235     Ветка ETextureDimension::Texture2DArray
236       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2DArray, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, Info.ArrayRange.Num, ClearValue, GetValueType(Info.Format))
237       Выходит из ближайшего цикла или switch — break;
239     Ветка ETextureDimension::TextureCube
240     Ветка ETextureDimension::TextureCubeArray
241       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2DArray, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, Info.ArrayRange.Num * 6, ClearValue, GetValueType(Info.Format))
242       Выходит из ближайшего цикла или switch — break;
244     Ветка ETextureDimension::Texture3D
245       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture3D, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, SizeXYZ.Z, ClearValue, GetValueType(Info.Format))
246       Выходит из ближайшего цикла или switch — break;
248     Ветка default
249       Вызывает checkNoEntry()
250       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1600544"></a>

## FVulkanUnorderedAccessView::Clear::__anon0c0946530202

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 146 · function

```
FVulkanUnorderedAccessView::Clear::__anon0c0946530202(EPixelFormat Format)
```

Лямбда AST · строки 146–161

```
145 Захват лямбды — [bFloat]
147 Если (bFloat)
149   Возвращает EClearReplacementValueType::Float
152 Выбор ветви — switch (Format)
154   Ветка PF_R32_SINT
155   Ветка PF_R16_SINT
156   Ветка PF_R16G16B16A16_SINT
157     Возвращает EClearReplacementValueType::Int32
160 Возвращает EClearReplacementValueType::Uint32
```

<a id="sym-1600545"></a>

## FVulkanUnorderedAccessView::Clear::__anon0c0946530302

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 173 · function

```
FVulkanUnorderedAccessView::Clear::__anon0c0946530302(FVulkanCommandListContext& Context)
```

Лямбда AST · строки 173–196

```
172 Захват лямбды — [this, Buffer, Info, ClearValue = *static_cast<const uint32*>(ClearValue)]
174 Объявляет — FVulkanCommandBuffer& CmdBuffer = Context.GetCommandBuffer();
178 Объявляет — FVulkanPipelineBarrier BeforeBarrier;
179 Вызывает BeforeBarrier.AddMemoryBarrier(VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_TRANSFER_WRITE_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT)
180 Вызывает BeforeBarrier.Execute(&CmdBuffer)
183 Вызывает VulkanRHI::vkCmdFillBuffer( CmdBuffer.GetHandle() , Buffer->GetHandle() , Buffer->GetOffset() + Info.OffsetInBytes , Info.SizeInBytes , ClearValue )
192 Объявляет — FVulkanPipelineBarrier AfterBarrier;
193 Вызывает AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT)
194 Вызывает AfterBarrier.Execute(&CmdBuffer)
```

<a id="sym-1600546"></a>

## FVulkanCommandListContext::RHIClearUAVFloat

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 255 · function

```
void FVulkanCommandListContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 255–259

```
257 Объявляет — TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> RHICmdList(this);
258 Вызывает ResourceCast(UnorderedAccessViewRHI)->Clear(RHICmdList, &Values, true)
```

<a id="sym-1600547"></a>

## FVulkanCommandListContext::RHIClearUAVUint

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 261 · function

```
void FVulkanCommandListContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 261–265

```
263 Объявляет — TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> RHICmdList(this);
264 Вызывает ResourceCast(UnorderedAccessViewRHI)->Clear(RHICmdList, &Values, false)
```

<a id="sym-1600548"></a>

## FVulkanDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/VulkanRHI/Private/VulkanUAV.cpp, строка 267 · function

```
FUnorderedAccessViewRHIRef FVulkanDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 267–270

```
269 Возвращает new FVulkanUnorderedAccessView(RHICmdList, *Device, Resource, ViewDesc)
```

<a id="sym-1600549"></a>

## FVulkanUniformBuffer::AllocateMemory

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 31 · function

```
void FVulkanUniformBuffer::AllocateMemory(const void * InitialData)
```

AST · строки 31–55

```
33 Объявляет — const int32 DataSize = GetLayout().ConstantBufferSize;
36 Вызывает Device.GetMemoryManager().FreeUniformBuffer(Allocation)
38 Объявляет — void* DestinationData = nullptr;
39 Если (Usage == UniformBuffer_SingleDraw || Usage == UniformBuffer_SingleFrame)
41   Объявляет — const int32 UBAlignment = FMath::Max<uint32>(Device.GetLimits().minUniformBufferOffsetAlignment, 16u);
42   Записывает в DestinationData значение Device.GetTempBlockAllocator().Alloc(DataSize, UBAlignment, nullptr, Allocation)
44 Иначе
46   Вызывает Device.GetMemoryManager().AllocUniformBuffer(Allocation, DataSize)
47   Записывает в DestinationData значение Allocation.GetMappedPointer(&Device)
50 Если (DestinationData && InitialData)
52   Вызывает UE::RHICore::UpdateUniformBufferConstants(DestinationData, InitialData, GetLayout(), Device.SupportsBindless())
53   Вызывает Allocation.FlushMappedMemory(&Device)
```

<a id="sym-1600550"></a>

## FVulkanUniformBuffer::SetupUniformBufferView

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 57 · function

```
void FVulkanUniformBuffer::SetupUniformBufferView()
```

AST · строки 57–68

```
59 Если (UniformViewSRV && GetBufferHandle() == VK_NULL_HANDLE)
61   Объявляет — const FRHIViewDesc::FBufferSRV& SRVInfo = UniformViewSRV->GetDesc().Buffer.SRV;
62   Объявляет — FVulkanBuffer* Buffer = ResourceCast(UniformViewSRV->GetBuffer());
63   Вызывает Allocation.Reference(Buffer->GetCurrentAllocation())
64   Вызывает check(Allocation.Size >= PLATFORM_MAX_UNIFORM_BUFFER_RANGE)
66   Обновляет Allocation.Offset операцией += с SRVInfo.OffsetInBytes
```

<a id="sym-1600551"></a>

## FVulkanUniformBuffer::FVulkanUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 70 · function

```
FVulkanUniformBuffer::FVulkanUniformBuffer(FVulkanDevice & InDevice,const FRHIUniformBufferLayout * InLayout,const void * Contents,EUniformBufferUsage InUsage,EUniformBufferValidation Validation)
```

AST с фрагментами · строки 70–120

```
71 Инициализирует — : FRHIUniformBuffer(InLayout) , Usage(InUsage) , Device(InDevice)
75 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
76   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanUniformBufferCreateTime)
82 Вызывает check(InLayout->Resources.Num() > 0 || InLayout->ConstantBufferSize > 0)
83 Объявляет — const uint32 NumResources = InLayout->Resources.Num();
86 Если (NumResources > 0)
89   Вызывает ResourceTable.Empty(NumResources)
90   Вызывает ResourceTable.AddZeroed(NumResources)
92   Если (Contents)
94     Цикл — for (uint32 Index = 0; Index < NumResources; ++Index)
96       Записывает в ResourceTable[Index] значение GetShaderParameterResourceRHI(Contents, InLayout->Resources[Index].MemberOffset, InLayout->Resources[Index].MemberType)
101 Если (EnumHasAnyFlags(InLayout->Flags, ERHIUniformBufferFlags::UniformView))
104   Вызывает check(InLayout->Resources.Num() > 0)
105   Объявляет — EUniformBufferBaseType ResourceBaseType = InLayout->Resources[0].MemberType;
106   Если (ResourceBaseType == UBMT_SRV || ResourceBaseType == UBMT_RDG_BUFFER_SRV)
108     Записывает в UniformViewSRV значение (FRHIShaderResourceView*)GetShaderParameterResourceRHI(Contents, InLayout->Resources[0].MemberOffset, ResourceBaseType)
110   Вызывает check(UniformViewSRV)
114 Если (InLayout->ConstantBufferSize > 0)
116   Вызывает AllocateMemory(Contents)
117   Записывает в BindlessHandle значение Device.GetBindlessDescriptorManager()->AllocateDescriptor(ERHIDescriptorType::CBV)
118   Вызывает UpdateBindlessHandle({}, true)
```

<a id="sym-1600552"></a>

## FVulkanUniformBuffer::~FVulkanUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 122 · function

```
FVulkanUniformBuffer::~FVulkanUniformBuffer()
```

AST · строки 122–130

```
124 Если (BindlessHandle.IsValid())
126   Вызывает Device.GetDeferredDeletionQueue().EnqueueBindlessHandle(BindlessHandle)
129 Вызывает Device.GetMemoryManager().FreeUniformBuffer(Allocation)
```

<a id="sym-1600553"></a>

## FVulkanUniformBuffer::UpdateResourceTable

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 132 · function

```
void FVulkanUniformBuffer::UpdateResourceTable(const FRHIUniformBufferLayout & InLayout,const void * Contents,int32 NumResources)
```

AST · строки 132–141

```
134 Вызывает check(ResourceTable.Num() == NumResources)
136 Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
138   Объявляет — const auto Parameter = InLayout.Resources[Index];
139   Записывает в ResourceTable[Index] значение GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType)
```

<a id="sym-1600554"></a>

## FVulkanUniformBuffer::UpdateResourceTable

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 143 · function

```
void FVulkanUniformBuffer::UpdateResourceTable(TArrayView<FRHIResource * > Resources)
```

AST · строки 143–150

```
145 Вызывает check(Resources.Num() <= ResourceTable.Num())
146 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex)
148   Записывает в ResourceTable[ResourceIndex] значение Resources[ResourceIndex]
```

<a id="sym-1600555"></a>

## FVulkanUniformBuffer::UpdateBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 152 · function

```
void FVulkanUniformBuffer::UpdateBindlessHandle(const FVulkanContextArray & Contexts,bool bImmediate)
```

AST · строки 152–159

```
154 Если (BindlessHandle.IsValid() && Device.GetBindlessDescriptorManager()->IsSupported())
156   Объявляет — const VkDeviceAddress BufferAddress = GetDeviceAddress();
157   Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, BufferAddress, GetSize(), bImmediate)
```

<a id="sym-1600556"></a>

## FVulkanUniformBuffer::GetDeviceAddress

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 161 · function

```
VkDeviceAddress FVulkanUniformBuffer::GetDeviceAddress() const
```

AST · строки 161–175

```
163 Если (Device.GetOptionalExtensions().HasBufferDeviceAddress)
165   Объявляет — const VkBufferDeviceAddressInfo BufferInfo = { .sType = VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, .pNext = nullptr, .buffer = GetBufferHandle() };
170   Объявляет — VkDeviceAddress BufferAddress = VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &BufferInfo);
171   Обновляет BufferAddress операцией += с GetOffset()
172   Возвращает BufferAddress
174 Возвращает 0
```

<a id="sym-1600557"></a>

## FVulkanDynamicRHI::RHICreateUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 177 · function

```
FUniformBufferRHIRef FVulkanDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST · строки 177–182

```
179 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanUniformBuffers)
181 Возвращает new FVulkanUniformBuffer(*Device, Layout, Contents, Usage, Validation)
```

<a id="sym-1600558"></a>

## FVulkanDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 184 · function

```
void FVulkanDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 184–238

```
186 Объявляет — FVulkanUniformBuffer* UniformBuffer = ResourceCast(UniformBufferRHI);
188 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanUpdateUniformBuffers)
190 Объявляет — const FRHIUniformBufferLayout& Layout = UniformBuffer->GetLayout();
191 Объявляет — const int32 ConstantBufferSize = Layout.ConstantBufferSize;
192 Объявляет — const bool bBypass = RHICmdList.Bypass();
194 Объявляет — TArrayView<FRHIResource*> CmdListResources;
195 Если (const int32 NumResources = Layout.Resources.Num())
197   Записывает в CmdListResources значение bBypass ? TArrayView<FRHIResource*>((FRHIResource**)FMemory_Alloca(sizeof(FRHIResource*) * NumResources), NumResources) : RHICmdList.AllocArrayUninitialized<FRHIResource*>(NumResources)
201   Цикл — for (int32 Index = 0; Index < NumResources; Index++)
203     Объявляет — const FRHIUniformBufferResource& Parameter = Layout.Resources[Index];
204     Записывает в CmdListResources[Index] значение GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType)
208 Если (!bBypass)
210   Перебор — for (FRHIResource* Resource : CmdListResources)
212     Вызывает Resource->AddRef()
216 Объявляет — const void* const TempContents = (bBypass || ConstantBufferSize == 0) ? Contents : RHICmdList.AllocCopy(Contents, ConstantBufferSize, 16);
220 Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("RHIUpdateUniformBuffer"), [UniformBuffer, TempContents, ConstantBufferSize, bBypass, CmdListResources = MoveTemp(CmdListResources)](const FVulkanContextArray& Contexts) { if (ConstantBufferSize > 0) { UniformBuffer->AllocateMemory(TempContents); UniformBuffer->UpdateBindlessHandle(Contexts, false); } UniformBuffer->UpdateResourceTable(CmdListResources); if (!bBypass) { for (FRHIResource* Resource : CmdListResources) { Resource->Release(); } } })
```

<a id="sym-1600559"></a>

## FVulkanDynamicRHI::RHIUpdateUniformBuffer::__anoncf28f5210102

Source/Runtime/VulkanRHI/Private/VulkanUniformBuffer.cpp, строка 222 · function

```
FVulkanDynamicRHI::RHIUpdateUniformBuffer::__anoncf28f5210102(const FVulkanContextArray& Contexts)
```

Лямбда AST · строки 222–237

```
221 Захват лямбды — [UniformBuffer, TempContents, ConstantBufferSize, bBypass, CmdListResources = MoveTemp(CmdListResources)]
223 Если (ConstantBufferSize > 0)
225   Вызывает UniformBuffer->AllocateMemory(TempContents)
226   Вызывает UniformBuffer->UpdateBindlessHandle(Contexts, false)
229 Вызывает UniformBuffer->UpdateResourceTable(CmdListResources)
230 Если (!bBypass)
232   Перебор — for (FRHIResource* Resource : CmdListResources)
234     Вызывает Resource->Release()
```

<a id="sym-1600560"></a>

## SetVulkanResourceName

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 34 · function

```
void SetVulkanResourceName(FVulkanDevice * Device,FVulkanTexture * Texture,const TCHAR * Name)
```

AST · строки 34–54

```
36 Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
37   Вызывает VulkanRHI::BindDebugLabelName(Texture->Image, Name)
40 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
42   Ветка препроцессора — #if !PLATFORM_ANDROID
43     Вызывает VulkanRHI::PrintfBegin(*FString::Printf(TEXT("vkDebugMarkerSetObjectNameEXT(0x%p=%s)\n"), Texture->Image, Name))
47 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
48   Если (PFN_vkSetDebugUtilsObjectNameEXT SetDebugName = Device->GetSetDebugName())
50     Объявляет — FAnsiString AnsiName(Name);
51     Вызывает VulkanRHI::SetDebugName(SetDebugName, Device->GetHandle(), Texture->Image, GetData(AnsiName))
```

<a id="sym-1600561"></a>

## ConditionallyAddShader

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 64 · function

```
void ConditionallyAddShader(const T * Value,TArray<FShaderPair> & Shaders,TSet<const FRHIShader * > & ShaderSet)
```

AST · строки 64–75

```
66 Если (Value && !ShaderSet.Contains(Value))
68   Вызывает Shaders.Add(FShaderPair { static_cast<const FRHIShader*>(Value), static_cast<const FVulkanShader*>(Value), })
73   Вызывает ShaderSet.Add(Value)
```

<a id="sym-1600562"></a>

## IsPipelineUnused

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 77 · function

```
bool IsPipelineUnused(const VulkanResourceFrameCounter & Counter,uint32_t Threshold)
```

AST · строки 77–82

```
80 Объявляет — const uint32 PipelineFrameIndex = Counter.Get();
81 Возвращает (PipelineFrameIndex <= GFrameNumberRenderThread) && (GFrameNumberRenderThread - PipelineFrameIndex) > Threshold
```

<a id="sym-1600563"></a>

## AftermathLateAssociate

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 84 · function

```
void AftermathLateAssociate(float TimeLimitSeconds,uint32 FrameLimit)
```

AST · строки 84–215

```
86 Объявляет — uint64 CycleStart = FPlatformTime::Cycles64();
88 Вызывает UE_LOGF(LogVulkanRHI, Log, "Starting late shader associations...")
90 Объявляет — TArray<FShaderPair> Shaders;
91 Объявляет — TSet<const FRHIShader*> ShaderSet;
93 Объявляет — uint32_t IgnoredPipelines = 0;
96 Объявляет — TArray<TRefCountPtr<FRHIResource>> PipelineResources;
97 Вызывает PipelineStateCache::GetPipelineStates(PipelineResources, true, UE::FTimeout(FTimespan::FromSeconds(1)))
100 Перебор — for (FRHIResource* Resource : PipelineResources)
102   Если (!Resource)
104     Переходит к следующей итерации — continue;
107   Выбор ветви — switch (Resource->GetType())
109     Ветка default
110       Вызывает checkNoEntry()
111     Ветка RRT_GraphicsPipelineState
113       Объявляет — auto* Pipeline = static_cast<FVulkanGraphicsPipelineState*>(Resource);
115       Если (IsPipelineUnused(Pipeline->FrameCounter, FrameLimit))
117         Операция — IgnoredPipelines++
118         Переходит к следующей итерации — continue;
121       Вызывает ConditionallyAddShader(static_cast<FVulkanVertexShader*>(Pipeline->GetShader(SF_Vertex)), Shaders, ShaderSet)
122       Вызывает ConditionallyAddShader(static_cast<FVulkanGeometryShader*>(Pipeline->GetShader(SF_Geometry)), Shaders, ShaderSet)
123       Вызывает ConditionallyAddShader(static_cast<FVulkanGeometryShader*>(Pipeline->GetShader(SF_Amplification)), Shaders, ShaderSet)
124       Вызывает ConditionallyAddShader(static_cast<FVulkanGeometryShader*>(Pipeline->GetShader(SF_Mesh)), Shaders, ShaderSet)
125       Вызывает ConditionallyAddShader(static_cast<FVulkanPixelShader*>(Pipeline->GetShader(SF_Pixel)), Shaders, ShaderSet)
126       Выходит из ближайшего цикла или switch — break;
128     Ветка RRT_ComputePipelineState
130       Объявляет — auto* Pipeline = static_cast<FVulkanComputePipeline*>(Resource);
132       Если (IsPipelineUnused(Pipeline->FrameCounter, FrameLimit))
134         Операция — IgnoredPipelines++
135         Переходит к следующей итерации — continue;
138       Вызывает ConditionallyAddShader(static_cast<FVulkanComputeShader*>(Pipeline->GetComputeShader()), Shaders, ShaderSet)
139       Выходит из ближайшего цикла или switch — break;
141     Ветка RRT_RayTracingPipelineState
143       Объявляет — auto* Pipeline = static_cast<FVulkanRayTracingPipelineState*>(Resource);
145       Если (IsPipelineUnused(Pipeline->FrameCounter, FrameLimit))
147         Операция — IgnoredPipelines++
148         Переходит к следующей итерации — continue;
151       Цикл — for (int32 i = 0; i < Pipeline->GetVulkanShaderNum(SF_RayGen); i++)
153         Вызывает ConditionallyAddShader(Pipeline->GetVulkanShader(SF_RayGen, i), Shaders, ShaderSet)
156       Цикл — for (int32 i = 0; i < Pipeline->GetVulkanShaderNum(SF_RayCallable); i++)
158         Вызывает ConditionallyAddShader(Pipeline->GetVulkanShader(SF_RayCallable, i), Shaders, ShaderSet)
161       Цикл — for (int32 i = 0; i < Pipeline->GetVulkanShaderNum(SF_RayHitGroup); i++)
163         Вызывает ConditionallyAddShader(Pipeline->GetVulkanShader(SF_RayHitGroup, i), Shaders, ShaderSet)
166       Цикл — for (int32 i = 0; i < Pipeline->GetVulkanShaderNum(SF_RayMiss); i++)
168         Вызывает ConditionallyAddShader(Pipeline->GetVulkanShader(SF_RayMiss, i), Shaders, ShaderSet)
170       Выходит из ближайшего цикла или switch — break;
175 Вызывает UE_LOGF(LogVulkanRHI, Log, "Late shader associations ignored %u pipelines based on frame fences", IgnoredPipelines)
178 Вызывает ParallelFor(Shaders.Num(), [CycleStart, TimeLimitSeconds, &Shaders](int32 Index) { // Aftermath handling is time constrained, if we hit the limit just stop float Elapsed = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - CycleStart); if (Elapsed >= TimeLimitSeconds) { UE_CALL_ONCE([Elapsed] { UE_LOGF(LogVulkanRHI, Warning, "Late shader associations timed out at %.0fs", Elapsed); }); return; } FShaderPair Shader = Shaders[Index]; FVulkanShader::FSpirvCode Code = Shader.VulkanShader->GetSpirvCode(); FString DebugName; if (Shader.RHIShader->HasShaderName()) { DebugName = Shader.RHIShader->GetShaderName(); } else { ANSICHAR AnsiName[1024]; Shader.VulkanShader->GetEntryPoint(AnsiName, 1024); DebugName = AnsiName; } UE::RHICore::Nvidia::Aftermath::RegisterShaderBinary( Code.GetCodeView().GetData(), Code.GetCodeView().Num() * sizeof(uint32_t), DebugName ); })
213 Объявляет — double TimeMS = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - CycleStart);
214 Вызывает UE_LOGF(LogVulkanRHI, Log, "Created late shader associations, took %.0fms", TimeMS)
```

<a id="sym-1600564"></a>

## AftermathLateAssociate::__anon13a2d7650102

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 179 · function

```
AftermathLateAssociate::__anon13a2d7650102(int32 Index)
```

Лямбда AST · строки 179–211

```
178 Захват лямбды — [CycleStart, TimeLimitSeconds, &Shaders]
181 Объявляет — float Elapsed = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - CycleStart);
182 Если (Elapsed >= TimeLimitSeconds)
184   Вызывает UE_CALL_ONCE([Elapsed] { UE_LOGF(LogVulkanRHI, Warning, "Late shader associations timed out at %.0fs", Elapsed); })
188   Завершает вызов без значения
191 Объявляет — FShaderPair Shader = Shaders[Index];
192 Объявляет — FVulkanShader::FSpirvCode Code = Shader.VulkanShader->GetSpirvCode();
194 Объявляет — FString DebugName;
195 Если (Shader.RHIShader->HasShaderName())
197   Записывает в DebugName значение Shader.RHIShader->GetShaderName()
199 Иначе
201   Объявляет — ANSICHAR AnsiName[1024];
202   Вызывает Shader.VulkanShader->GetEntryPoint(AnsiName, 1024)
203   Записывает в DebugName значение AnsiName
206 Вызывает UE::RHICore::Nvidia::Aftermath::RegisterShaderBinary( Code.GetCodeView().GetData(), Code.GetCodeView().Num() * sizeof(uint32_t), DebugName )
```

<a id="sym-1600565"></a>

## AftermathLateAssociate::__anon13a2d7650102::__anon13a2d7650202

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 185 · function

```
AftermathLateAssociate::__anon13a2d7650102::__anon13a2d7650202
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [Elapsed]
186 Вызывает UE_LOGF(LogVulkanRHI, Warning, "Late shader associations timed out at %.0fs", Elapsed)
```

<a id="sym-1600566"></a>

## FVulkanStagingBuffer::~FVulkanStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 219 · function

```
FVulkanStagingBuffer::~FVulkanStagingBuffer()
```

AST · строки 219–226

```
221 Если (StagingBuffer)
223   Вызывает check(Device)
224   Вызывает Device->GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer)
```

<a id="sym-1600567"></a>

## FVulkanStagingBuffer::Lock

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 228 · function

```
void * FVulkanStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

AST · строки 228–237

```
230 Вызывает check(!bIsLocked)
231 Записывает в bIsLocked значение true
232 Объявляет — const uint32 EndOffset = Offset + NumBytes;
233 Вызывает checkf(EndOffset <= QueuedNumBytes, TEXT("Lock at Offset (%u) and NumBytes (%u) reads beyond the allocated size of the staging buffer (%u)"), Offset, NumBytes, QueuedNumBytes)
235 Вызывает StagingBuffer->InvalidateMappedMemory()
236 Возвращает (void*)((uint8*)StagingBuffer->GetMappedPointer() + Offset)
```

<a id="sym-1600568"></a>

## FVulkanStagingBuffer::Unlock

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 239 · function

```
void FVulkanStagingBuffer::Unlock()
```

AST · строки 239–243

```
241 Вызывает check(bIsLocked)
242 Записывает в bIsLocked значение false
```

<a id="sym-1600569"></a>

## FVulkanDynamicRHI::RHICreateStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 245 · function

```
FStagingBufferRHIRef FVulkanDynamicRHI::RHICreateStagingBuffer()
```

AST · строки 245–248

```
247 Возвращает new FVulkanStagingBuffer()
```

<a id="sym-1600570"></a>

## FVulkanDynamicRHI::RHILockStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 250 · function

```
void * FVulkanDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBufferRHI,FRHIGPUFence * FenceRHI,uint32 Offset,uint32 NumBytes)
```

AST · строки 250–255

```
252 Объявляет — FVulkanStagingBuffer* StagingBuffer = ResourceCast(StagingBufferRHI);
253 Вызывает checkSlow(!FenceRHI || FenceRHI->Poll())
254 Возвращает StagingBuffer->Lock(Offset, NumBytes)
```

<a id="sym-1600571"></a>

## FVulkanDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 257 · function

```
void FVulkanDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBufferRHI)
```

AST · строки 257–261

```
259 Объявляет — FVulkanStagingBuffer* StagingBuffer = ResourceCast(StagingBufferRHI);
260 Вызывает StagingBuffer->Unlock()
```

<a id="sym-1600572"></a>

## FVulkanGPUFence::FVulkanGPUFence

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 265 · function

```
FVulkanGPUFence::FVulkanGPUFence(FVulkanDevice & InDevice,FName InName)
```

AST · строки 265–276

```
266 Инициализирует — : FRHIGPUFence(InName) , Device(InDevice)
269 Если (!GAllowTimelineSemaphores)
271   Объявляет — VkEventCreateInfo EventCreateInfo;
272   Вызывает ZeroVulkanStruct(EventCreateInfo, VK_STRUCTURE_TYPE_EVENT_CREATE_INFO)
273   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateEvent(InDevice.GetHandle(), &EventCreateInfo, VULKAN_CPU_ALLOCATOR, &Event))
274   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkResetEvent(InDevice.GetHandle(), Event))
```

<a id="sym-1600573"></a>

## FVulkanGPUFence::~FVulkanGPUFence

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 278 · function

```
FVulkanGPUFence::~FVulkanGPUFence()
```

AST · строки 278–285

```
280 Если (Event)
282   Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Event, Event)
283   Записывает в Event значение VK_NULL_HANDLE
```

<a id="sym-1600574"></a>

## FVulkanGPUFence::Clear

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 287 · function

```
void FVulkanGPUFence::Clear()
```

AST · строки 287–296

```
289 Записывает в CompletedSyncPoint значение nullptr
291 Если (Event)
293   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkResetEvent(Device.GetHandle(), Event))
294   Записывает в SubmittedSyncPoint значение nullptr
```

<a id="sym-1600575"></a>

## FVulkanGPUFence::Poll

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 298 · function

```
bool FVulkanGPUFence::Poll() const
```

AST · строки 298–311

```
300 Если (CompletedSyncPoint.IsValid() && CompletedSyncPoint->IsComplete())
302   Возвращает true
305 Если (Event && SubmittedSyncPoint.IsValid() && SubmittedSyncPoint->IsComplete())
307   Возвращает (VulkanRHI::vkGetEventStatus(Device.GetHandle(), Event) == VK_EVENT_SET)
310 Возвращает false
```

<a id="sym-1600576"></a>

## FVulkanGPUFence::Wait

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 313 · function

```
void FVulkanGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 313–320

```
315 Если (!Poll())
317   Вызывает SCOPED_NAMED_EVENT_TEXT("FVulkanGPUFence_Wait", FColor::Turquoise)
318   Вызывает FVulkanDynamicRHI::Get().ProcessInterruptQueueUntil(CompletedSyncPoint)
```

<a id="sym-1600577"></a>

## FVulkanDynamicRHI::RHICreateGPUFence

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 322 · function

```
FGPUFenceRHIRef FVulkanDynamicRHI::RHICreateGPUFence(const FName & Name)
```

AST · строки 322–325

```
324 Возвращает new FVulkanGPUFence(*Device, Name)
```

<a id="sym-1600578"></a>

## FVulkanDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 327 · function

```
void FVulkanDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

AST · строки 327–361

```
329 Объявляет — FVulkanGPUFence* Fence = ResourceCast(FenceRHI);
330 Вызывает check(Fence)
332 Вызывает checkf(!Fence->SubmittedSyncPoint.IsValid() && !Fence->CompletedSyncPoint.IsValid(), TEXT("The fence for the current GPU node has already been issued."))
335 Объявляет — const EVulkanSyncPointType SyncPointType = Device->UseMinimalSubmits() ? EVulkanSyncPointType::Context : EVulkanSyncPointType::GPUAndCPU;
336 Записывает в Fence->CompletedSyncPoint значение FVulkanSyncPoint::Create(SyncPointType, TEXT("GPUFence"))
338 Если (Fence->Event)
340   Записывает в Fence->SubmittedSyncPoint значение FGraphEvent::CreateGraphEvent()
343 Вызывает Fence->NumPendingWriteCommands.Increment()
344 Вызывает RHICmdList.EnqueueLambda([FenceRef=TRefCountPtr<FVulkanGPUFence>(Fence), CompletedSyncPoint=Fence->CompletedSyncPoint, SubmittedSyncPoint=Fence->SubmittedSyncPoint](FRHICommandListBase& CmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(CmdList); if (FenceRef->Event) { VulkanRHI::vkCmdSetEvent(Context.GetCommandBuffer().GetHandle(), FenceRef->Event, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT); Context.AddSubmissionEvent(SubmittedSyncPoint); Context.AddPendingSyncPoint(CompletedSyncPoint); } else { Context.SignalSyncPoint(CompletedSyncPoint); } FenceRef->NumPendingWriteCommands.Decrement(); })
```

<a id="sym-1600579"></a>

## FVulkanDynamicRHI::RHIWriteGPUFence_TopOfPipe::__anon13a2d7650302

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 345 · function

```
FVulkanDynamicRHI::RHIWriteGPUFence_TopOfPipe::__anon13a2d7650302(FRHICommandListBase& CmdList)
```

Лямбда AST · строки 345–360

```
344 Захват лямбды — [FenceRef=TRefCountPtr<FVulkanGPUFence>(Fence), CompletedSyncPoint=Fence->CompletedSyncPoint, SubmittedSyncPoint=Fence->SubmittedSyncPoint]
346 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(CmdList);
348 Если (FenceRef->Event)
350   Вызывает VulkanRHI::vkCmdSetEvent(Context.GetCommandBuffer().GetHandle(), FenceRef->Event, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT)
351   Вызывает Context.AddSubmissionEvent(SubmittedSyncPoint)
352   Вызывает Context.AddPendingSyncPoint(CompletedSyncPoint)
354 Иначе
356   Вызывает Context.SignalSyncPoint(CompletedSyncPoint)
359 Вызывает FenceRef->NumPendingWriteCommands.Decrement()
```

<a id="sym-1600580"></a>

## VulkanRHI::CreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 365 · function

```
VkBuffer VulkanRHI::CreateBuffer(FVulkanDevice * InDevice,VkDeviceSize Size,VkBufferUsageFlags BufferUsageFlags,VkMemoryRequirements & OutMemoryRequirements)
```

AST · строки 365–379

```
367 Объявляет — VkDevice Device = InDevice->GetHandle();
368 Объявляет — VkBuffer Buffer = VK_NULL_HANDLE;
370 Объявляет — VkBufferCreateInfo BufferCreateInfo;
371 Вызывает ZeroVulkanStruct(BufferCreateInfo, VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO)
372 Записывает в BufferCreateInfo.size значение Size
373 Записывает в BufferCreateInfo.usage значение BufferUsageFlags
374 Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkCreateBuffer(Device, &BufferCreateInfo, VULKAN_CPU_ALLOCATOR, &Buffer))
376 Вызывает VulkanRHI::vkGetBufferMemoryRequirements(Device, Buffer, &OutMemoryRequirements)
378 Возвращает Buffer
```

<a id="sym-1600581"></a>

## VulkanRHI::VerifyVulkanResult

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 389 · function

```
void VulkanRHI::VerifyVulkanResult(VkResult Result,const ANSICHAR * VkFunction,const ANSICHAR * Filename,uint32 Line)
```

AST · строки 389–494

```
393 Объявляет — static FCriticalSection CrashCritSec;
395 Объявляет — bool bDumpMemory = false;
396 Объявляет — bool bIsGPUCrashed = false;
397 Объявляет — FString ErrorString;
398 Выбор ветви — switch (Result)
400   Операция — #define VKERRORCASE(x) case x: ErrorString = TEXT(#x)
401   Вызывает VKERRORCASE(VK_NOT_READY)
401   Выходит из ближайшего цикла или switch — break;
402   Вызывает VKERRORCASE(VK_TIMEOUT)
402   Выходит из ближайшего цикла или switch — break;
403   Вызывает VKERRORCASE(VK_EVENT_SET)
403   Выходит из ближайшего цикла или switch — break;
404   Вызывает VKERRORCASE(VK_EVENT_RESET)
404   Выходит из ближайшего цикла или switch — break;
405   Вызывает VKERRORCASE(VK_INCOMPLETE)
405   Выходит из ближайшего цикла или switch — break;
406   Вызывает VKERRORCASE(VK_ERROR_OUT_OF_HOST_MEMORY)
406   Записывает в bDumpMemory значение true
406   Выходит из ближайшего цикла или switch — break;
407   Вызывает VKERRORCASE(VK_ERROR_OUT_OF_DEVICE_MEMORY)
407   Записывает в bDumpMemory значение true
407   Выходит из ближайшего цикла или switch — break;
408   Вызывает VKERRORCASE(VK_ERROR_INITIALIZATION_FAILED)
408   Выходит из ближайшего цикла или switch — break;
409   Вызывает VKERRORCASE(VK_ERROR_DEVICE_LOST)
410   Записывает в bIsGPUCrashed значение true
411   Ветка препроцессора — #if PLATFORM_ANDROID
412     Вызывает FAndroidStats::LogGPUStats()
414   Выходит из ближайшего цикла или switch — break;
415   Вызывает VKERRORCASE(VK_ERROR_MEMORY_MAP_FAILED)
415   Выходит из ближайшего цикла или switch — break;
416   Вызывает VKERRORCASE(VK_ERROR_LAYER_NOT_PRESENT)
416   Выходит из ближайшего цикла или switch — break;
417   Вызывает VKERRORCASE(VK_ERROR_EXTENSION_NOT_PRESENT)
417   Выходит из ближайшего цикла или switch — break;
418   Вызывает VKERRORCASE(VK_ERROR_FEATURE_NOT_PRESENT)
418   Выходит из ближайшего цикла или switch — break;
419   Вызывает VKERRORCASE(VK_ERROR_INCOMPATIBLE_DRIVER)
419   Выходит из ближайшего цикла или switch — break;
420   Вызывает VKERRORCASE(VK_ERROR_TOO_MANY_OBJECTS)
420   Выходит из ближайшего цикла или switch — break;
421   Вызывает VKERRORCASE(VK_ERROR_FORMAT_NOT_SUPPORTED)
421   Выходит из ближайшего цикла или switch — break;
422   Вызывает VKERRORCASE(VK_ERROR_SURFACE_LOST_KHR)
422   Выходит из ближайшего цикла или switch — break;
423   Вызывает VKERRORCASE(VK_ERROR_NATIVE_WINDOW_IN_USE_KHR)
423   Выходит из ближайшего цикла или switch — break;
424   Вызывает VKERRORCASE(VK_SUBOPTIMAL_KHR)
424   Выходит из ближайшего цикла или switch — break;
425   Вызывает VKERRORCASE(VK_ERROR_OUT_OF_DATE_KHR)
425   Выходит из ближайшего цикла или switch — break;
426   Вызывает VKERRORCASE(VK_ERROR_INCOMPATIBLE_DISPLAY_KHR)
426   Выходит из ближайшего цикла или switch — break;
427   Вызывает VKERRORCASE(VK_ERROR_VALIDATION_FAILED_EXT)
427   Выходит из ближайшего цикла или switch — break;
428   Вызывает VKERRORCASE(VK_ERROR_INVALID_SHADER_NV)
428   Выходит из ближайшего цикла или switch — break;
429   Вызывает VKERRORCASE(VK_ERROR_FRAGMENTED_POOL)
429   Выходит из ближайшего цикла или switch — break;
430   Вызывает VKERRORCASE(VK_ERROR_OUT_OF_POOL_MEMORY_KHR)
430   Выходит из ближайшего цикла или switch — break;
431   Вызывает VKERRORCASE(VK_ERROR_INVALID_EXTERNAL_HANDLE_KHR)
431   Выходит из ближайшего цикла или switch — break;
432   Вызывает VKERRORCASE(VK_ERROR_NOT_PERMITTED_EXT)
432   Выходит из ближайшего цикла или switch — break;
433   Операция — #undef VKERRORCASE
434   Ветка default
435     Записывает в ErrorString значение VK_TYPE_TO_STRING(VkResult, Result)
436     Выходит из ближайшего цикла или switch — break;
439 Объявляет — FString Message = FString::Printf(TEXT("%s failed, VkResult=%d\n at %s:%u \n with error %s"), ANSI_TO_TCHAR(VkFunction), (int32)Result, ANSI_TO_TCHAR(Filename), Line, *ErrorString);
440 Операция — #define VULKAN_PRINT_ERROR_MSG(Verbosity) UE_LOGF(LogVulkanRHI, Verbosity, "%ls", *Message)
442 Если (bIsGPUCrashed)
444   Если (GVulkanRHI->IsInInterruptThread())
452     Если (CrashCritSec.TryLock())
455       Вызывает VULKAN_PRINT_ERROR_MSG(Error)
459     Вызывает GVulkanRHI->TerminateOnGPUCrash(*Message)
461   Иначе
464     Вызывает CrashCritSec.Lock()
465     Вызывает VULKAN_PRINT_ERROR_MSG(Error)
469     Вызывает GVulkanRHI->ProcessInterruptQueueOnGPUCrash()
472 Иначе
474   Вызывает CrashCritSec.Lock()
476   Вызывает VULKAN_PRINT_ERROR_MSG(Error)
478   Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
479     Если (bDumpMemory)
481       Вызывает GVulkanRHI->DumpMemory()
486 Вызывает GLog->Panic()
488 Вызывает VULKAN_PRINT_ERROR_MSG(Fatal)
491 Вызывает FPlatformMisc::RequestExit(true, TEXT("VerifyVulkanResult"))
493 Операция — #undef VULKAN_PRINT_ERROR_MSG
```

<a id="sym-1600582"></a>

## FVulkanDynamicRHI::DumpCrashMarkers

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 498 · function

```
void FVulkanDynamicRHI::DumpCrashMarkers()
```

AST · строки 498–673

```
501 Объявляет — const uint32 DeviceIndex = 0;
505 Объявляет — FString ShaderDiagnostics;
507 Вызывает Device->ForEachQueue([&ShaderDiagnostics](FVulkanQueue& Queue) { FVulkanDiagnosticBuffer* DiagnosticBuffer = Queue.GetDiagnosticBuffer(); if (DiagnosticBuffer) { const EVulkanQueueType QueueType = Queue.GetQueueType(); const TCHAR* QueueName = GetVulkanQueueTypeName(QueueType); ShaderDiagnostics += DiagnosticBuffer->GetShaderDiagnosticMessages(DeviceIndex, (uint32)QueueType, QueueName); } })
519 Если (!ShaderDiagnostics.IsEmpty())
521   Вызывает UE_LOGF(LogVulkanRHI, Error, "Shader diagnostic messages and asserts:%ls\r\n", *ShaderDiagnostics)
525 Если (Device->GetOptionalExtensions().HasEXTDeviceFault)
527   Объявляет — const VkDevice DeviceHandle = Device->GetHandle();
528   Объявляет — VkResult Result;
530   Объявляет — VkDeviceFaultCountsEXT FaultCounts;
531   Вызывает ZeroVulkanStruct(FaultCounts, VK_STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT)
532   Записывает в Result значение VulkanRHI::vkGetDeviceFaultInfoEXT(DeviceHandle, &FaultCounts, nullptr)
533   Если (Result == VK_SUCCESS)
535     Объявляет — VkDeviceFaultInfoEXT FaultInfo;
536     Вызывает ZeroVulkanStruct(FaultInfo, VK_STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT)
538     Объявляет — TArray<VkDeviceFaultAddressInfoEXT> AddressInfos;
539     Вызывает AddressInfos.SetNumZeroed(FaultCounts.addressInfoCount)
540     Записывает в FaultInfo.pAddressInfos значение AddressInfos.GetData()
542     Объявляет — TArray<VkDeviceFaultVendorInfoEXT> VendorInfos;
543     Вызывает VendorInfos.SetNumZeroed(FaultCounts.vendorInfoCount)
544     Записывает в FaultInfo.pVendorInfos значение VendorInfos.GetData()
546     Объявляет — TArray<uint8> VendorBinaryData;
547     Вызывает VendorBinaryData.SetNumZeroed(FaultCounts.vendorBinarySize)
548     Записывает в FaultInfo.pVendorBinaryData значение VendorBinaryData.GetData()
550     Записывает в Result значение VulkanRHI::vkGetDeviceFaultInfoEXT(DeviceHandle, &FaultCounts, &FaultInfo)
551     Если (Result == VK_SUCCESS)
555       Объявляет — auto ReportAddrToStr = [&AddressInfos]() { FString AddrStr; for (const VkDeviceFaultAddressInfoEXT& AddrInfo : AddressInfos) { const uint64_t LowerAddress = (AddrInfo.reportedAddress & ~(AddrInfo.addressPrecision - 1)); const uint64_t UpperAddress = (AddrInfo.reportedAddress | (AddrInfo.addressPrecision - 1)); AddrStr += FString::Printf(TEXT("\n    - %s : 0x%016llX (range:0x%016llX-0x%016llX)"), VK_TYPE_TO_STRING(VkDeviceFaultAddressTypeEXT, AddrInfo.addressType), AddrInfo.reportedAddress, LowerAddress, UpperAddress); } return AddrStr; };
569       Объявляет — auto ReportVendorToStr = [&VendorInfos]() { FString VendorStr; for (const VkDeviceFaultVendorInfoEXT& VendorInfo : VendorInfos) { VendorStr += FString::Printf(TEXT("\n    - %s (code:0x%016llX data:0x%016llX)"), StringCast<TCHAR>((UTF8CHAR*)VendorInfo.description).Get(), VendorInfo.vendorFaultCode, VendorInfo.vendorFaultData); } return VendorStr; };
579       Вызывает UE_LOGF(LogVulkanRHI, Error, "\nDEVICE FAULT REPORT:\n" "* Description: %ls\n" "* Address Info: %ls\n" "* Vendor Info: %ls\n" "* Vendor Binary Size: %llu\n", StringCast<TCHAR>((UTF8CHAR*)FaultInfo.description).Get(), *ReportAddrToStr(), *ReportVendorToStr(), FaultCounts.vendorBinarySize )
589 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
592   Ветка препроцессора — #if NV_AFTERMATH
593     Если (Device->GetOptionalExtensions().HasNVDiagnosticCheckpoints)
595       Операция — struct FCheckpointDataNV : public VkCheckpointDataNV { FCheckpointDataNV() { ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV); } }
603       Вызывает Device->ForEachQueue([](FVulkanQueue& Queue) { TArray<FCheckpointDataNV> Checkpoints; uint32 Num = 0; const VkQueue QueueHandle = Queue.GetHandle(); VulkanDynamicAPI::vkGetQueueCheckpointDataNV(QueueHandle, &Num, nullptr); if (Num > 0) { Checkpoints.AddDefaulted(Num); VulkanDynamicAPI::vkGetQueueCheckpointDataNV(QueueHandle, &Num, &Checkpoints[0]); check(Num == Checkpoints.Num()); for (uint32 Index = 0; Index < Num; ++Index) { check(Checkpoints[Index].sType == VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV); FRHIBreadcrumbNode* Breadcrumb = (FRHIBreadcrumbNode*)Checkpoints[Index].pCheckpointMarker; UE_LOGF(LogVulkanRHI, Error, "[VK_NV_device_diagnostic_checkpoints] %i: Stage %ls (0x%08x), %ls", Index, VK_TYPE_TO_STRING(VkPipelineStageFlagBits, Checkpoints[Index].stage), Checkpoints[Index].stage, *Breadcrumb->GetFullPath()); } GLog->Panic(); } })
629   Если (UE::RHI::UseGPUCrashBreadcrumbs())
631     Объявляет — TMap<FRHIBreadcrumbState::FQueueID, TArray<FRHIBreadcrumbRange>> QueueRanges;
632     Объявляет — FRHIBreadcrumbState BreadcrumbState;
634     Вызывает Device->ForEachQueue([&QueueRanges, &BreadcrumbState, DeviceIndex](FVulkanQueue& Queue) { FVulkanDiagnosticBuffer* DiagnosticBuffer = Queue.GetDiagnosticBuffer(); if (DiagnosticBuffer) { const EVulkanQueueType QueueType = Queue.GetQueueType(); const TCHAR* QueueName = GetVulkanQueueTypeName(QueueType); ERHIPipeline Pipeline; switch (QueueType) { default: return; // Skip pipelines that the RHI doesn't handle case EVulkanQueueType::Graphics: Pipeline = ERHIPipeline::Graphics; break; case EVulkanQueueType::AsyncCompute: Pipeline = ERHIPipeline::AsyncCompute; break; } TArray<FRHIBreadcrumbRange>& Ranges = QueueRanges.Add({ DeviceIndex, Pipeline }); // Extract the breadcrumb ranges for the payloads still in the interrupt queue. for (FVulkanPayload* Payload : Queue.PendingInterrupt) { if (Payload->BreadcrumbRange) { Ranges.AddUnique(Payload->BreadcrumbRange); } } BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerOut = DiagnosticBuffer->ReadMarkerOut(); BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerIn = DiagnosticBuffer->ReadMarkerIn(); } })
667     Если (!QueueRanges.IsEmpty())
669       Вызывает BreadcrumbState.DumpActiveBreadcrumbs(QueueRanges)
```

<a id="sym-1600583"></a>

## FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650402

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 508 · function

```
FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650402(FVulkanQueue& Queue)
```

Лямбда AST · строки 508–517

```
507 Захват лямбды — [&ShaderDiagnostics]
509 Объявляет — FVulkanDiagnosticBuffer* DiagnosticBuffer = Queue.GetDiagnosticBuffer();
510 Если (DiagnosticBuffer)
512   Объявляет — const EVulkanQueueType QueueType = Queue.GetQueueType();
513   Объявляет — const TCHAR* QueueName = GetVulkanQueueTypeName(QueueType);
514   Обновляет ShaderDiagnostics операцией += с DiagnosticBuffer->GetShaderDiagnosticMessages(DeviceIndex, (uint32)QueueType, QueueName)
```

<a id="sym-1600584"></a>

## FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650502

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 555 · function

```
FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650502()
```

Лямбда AST · строки 555–567

```
555 Захват лямбды — [&AddressInfos]
556 Объявляет — FString AddrStr;
557 Перебор — for (const VkDeviceFaultAddressInfoEXT& AddrInfo : AddressInfos)
559   Объявляет — const uint64_t LowerAddress = (AddrInfo.reportedAddress & ~(AddrInfo.addressPrecision - 1));
560   Объявляет — const uint64_t UpperAddress = (AddrInfo.reportedAddress | (AddrInfo.addressPrecision - 1));
562   Обновляет AddrStr операцией += с FString::Printf(TEXT("\n    - %s : 0x%016llX (range:0x%016llX-0x%016llX)"), VK_TYPE_TO_STRING(VkDeviceFaultAddressTypeEXT, AddrInfo.addressType), AddrInfo.reportedAddress, LowerAddress, UpperAddress)
566 Возвращает AddrStr
```

<a id="sym-1600585"></a>

## FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650602

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 569 · function

```
FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650602()
```

Лямбда AST · строки 569–577

```
569 Захват лямбды — [&VendorInfos]
570 Объявляет — FString VendorStr;
571 Перебор — for (const VkDeviceFaultVendorInfoEXT& VendorInfo : VendorInfos)
573   Обновляет VendorStr операцией += с FString::Printf(TEXT("\n    - %s (code:0x%016llX data:0x%016llX)"), StringCast<TCHAR>((UTF8CHAR*)VendorInfo.description).Get(), VendorInfo.vendorFaultCode, VendorInfo.vendorFaultData)
576 Возвращает VendorStr
```

<a id="sym-1600586"></a>

## FVulkanDynamicRHI::DumpCrashMarkers::FCheckpointDataNV::FCheckpointDataNV

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 597 · function

```
FVulkanDynamicRHI::DumpCrashMarkers::FCheckpointDataNV::FCheckpointDataNV()
```

Передаёт управление ZeroVulkanStruct с аргументами *this, VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV. Сам вызов записан как отдельная инструкция.

AST · строки 597–600

```
599 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV)
```

<a id="sym-1600587"></a>

## FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650702

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 604 · function

```
FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650702(FVulkanQueue& Queue)
```

Лямбда AST · строки 604–624

```
603 Захват лямбды — []
605 Объявляет — TArray<FCheckpointDataNV> Checkpoints;
606 Объявляет — uint32 Num = 0;
607 Объявляет — const VkQueue QueueHandle = Queue.GetHandle();
608 Вызывает VulkanDynamicAPI::vkGetQueueCheckpointDataNV(QueueHandle, &Num, nullptr)
609 Если (Num > 0)
611   Вызывает Checkpoints.AddDefaulted(Num)
612   Вызывает VulkanDynamicAPI::vkGetQueueCheckpointDataNV(QueueHandle, &Num, &Checkpoints[0])
613   Вызывает check(Num == Checkpoints.Num())
614   Цикл — for (uint32 Index = 0; Index < Num; ++Index)
616     Вызывает check(Checkpoints[Index].sType == VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV)
617     Объявляет — FRHIBreadcrumbNode* Breadcrumb = (FRHIBreadcrumbNode*)Checkpoints[Index].pCheckpointMarker;
618     Вызывает UE_LOGF(LogVulkanRHI, Error, "[VK_NV_device_diagnostic_checkpoints] %i: Stage %ls (0x%08x), %ls", Index, VK_TYPE_TO_STRING(VkPipelineStageFlagBits, Checkpoints[Index].stage), Checkpoints[Index].stage, *Breadcrumb->GetFullPath())
622   Вызывает GLog->Panic()
```

<a id="sym-1600588"></a>

## FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650802

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 635 · function

```
FVulkanDynamicRHI::DumpCrashMarkers::__anon13a2d7650802(FVulkanQueue& Queue)
```

Лямбда AST · строки 635–664

```
634 Захват лямбды — [&QueueRanges, &BreadcrumbState, DeviceIndex]
636 Объявляет — FVulkanDiagnosticBuffer* DiagnosticBuffer = Queue.GetDiagnosticBuffer();
637 Если (DiagnosticBuffer)
639   Объявляет — const EVulkanQueueType QueueType = Queue.GetQueueType();
640   Объявляет — const TCHAR* QueueName = GetVulkanQueueTypeName(QueueType);
642   Объявляет — ERHIPipeline Pipeline;
643   Выбор ветви — switch (QueueType)
645     Ветка default
645       Завершает вызов без значения
646     Ветка EVulkanQueueType::Graphics
646       Записывает в Pipeline значение ERHIPipeline::Graphics
646       Выходит из ближайшего цикла или switch — break;
647     Ветка EVulkanQueueType::AsyncCompute
647       Записывает в Pipeline значение ERHIPipeline::AsyncCompute
647       Выходит из ближайшего цикла или switch — break;
650   Объявляет — TArray<FRHIBreadcrumbRange>& Ranges = QueueRanges.Add({ DeviceIndex, Pipeline });
653   Перебор — for (FVulkanPayload* Payload : Queue.PendingInterrupt)
655     Если (Payload->BreadcrumbRange)
657       Вызывает Ranges.AddUnique(Payload->BreadcrumbRange)
661   Записывает в BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerOut значение DiagnosticBuffer->ReadMarkerOut()
662   Записывает в BreadcrumbState.Devices[DeviceIndex].Pipelines[Pipeline].MarkerIn значение DiagnosticBuffer->ReadMarkerIn()
```

<a id="sym-1600589"></a>

## FVulkanDynamicRHI::TerminateOnGPUCrash

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 678 · function

```
void FVulkanDynamicRHI::TerminateOnGPUCrash(const TCHAR * Message)
```

AST · строки 678–706

```
680 Записывает в GIsGPUCrashed значение true
682 Вызывает DumpCrashMarkers()
685 Ветка препроцессора — #if NV_AFTERMATH
686   Объявляет — TArray<UE::RHICore::Nvidia::Aftermath::FCrashResult> AftermathResults;
687   Вызывает UE::RHICore::Nvidia::Aftermath::OnGPUCrash(AftermathResults)
690 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
691 Если (GameEngine)
693   Вызывает GameEngine->OnGPUCrash()
697 Если (FPlatformMisc::IsDebuggerPresent())
699   Вызывает UE_DEBUG_BREAK()
702 Вызывает FVulkanPlatform::OnGPUCrash(Message)
705 Вызывает FPlatformMisc::RequestExit(true, TEXT("FVulkanDynamicRHI.TerminateOnGPUCrash"))
```

<a id="sym-1600590"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 711 · prototype

```
DEFINE_STAT(STAT_VulkanNumPSOs)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
PSO Stats
```

<a id="sym-1600591"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 712 · prototype

```
DEFINE_STAT(STAT_VulkanNumGraphicsPSOs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600592"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 713 · prototype

```
DEFINE_STAT(STAT_VulkanNumPSOLRU)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600593"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 714 · prototype

```
DEFINE_STAT(STAT_VulkanNumPSOLRUSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600594"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 715 · prototype

```
DEFINE_STAT(STAT_VulkanPSOLookupTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600595"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 716 · prototype

```
DEFINE_STAT(STAT_VulkanPSOCreationTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600596"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 717 · prototype

```
DEFINE_STAT(STAT_VulkanPSOHeaderInitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600597"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 718 · prototype

```
DEFINE_STAT(STAT_VulkanPSOVulkanCreationTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600598"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 719 · prototype

```
DEFINE_STAT(STAT_VulkanNumComputePSOs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600599"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 720 · prototype

```
DEFINE_STAT(STAT_VulkanPSOKeyMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600600"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 724 · prototype

```
DEFINE_STAT(STAT_VulkanRegPSOCompileCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Graphic pipeline library stats
```

<a id="sym-1600601"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 725 · prototype

```
DEFINE_STAT(STAT_VulkanLibPSOCompileCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600602"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 726 · prototype

```
DEFINE_STAT(STAT_VulkanNumVertexInputLibs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600603"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 727 · prototype

```
DEFINE_STAT(STAT_VulkanNumVSLibs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600604"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 728 · prototype

```
DEFINE_STAT(STAT_VulkanNumMSLibs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600605"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 729 · prototype

```
DEFINE_STAT(STAT_VulkanNumPSLibs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600606"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 730 · prototype

```
DEFINE_STAT(STAT_VulkanNumFragOutputStateLibs)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600607"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 731 · prototype

```
DEFINE_STAT(STAT_VulkanNumShaderModule)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600608"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 735 · prototype

```
DEFINE_STAT(STAT_VulkanDrawCallTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
General Stats
```

<a id="sym-1600609"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 736 · prototype

```
DEFINE_STAT(STAT_VulkanDispatchCallTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600610"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 737 · prototype

```
DEFINE_STAT(STAT_VulkanDrawCallPrepareTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600611"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 738 · prototype

```
DEFINE_STAT(STAT_VulkanCustomPresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600612"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 739 · prototype

```
DEFINE_STAT(STAT_VulkanDispatchCallPrepareTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600613"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 740 · prototype

```
DEFINE_STAT(STAT_VulkanGetOrCreatePipeline)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600614"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 741 · prototype

```
DEFINE_STAT(STAT_VulkanGetDescriptorSet)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600615"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 742 · prototype

```
DEFINE_STAT(STAT_VulkanPipelineBind)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600616"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 743 · prototype

```
DEFINE_STAT(STAT_VulkanNumCmdBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600617"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 744 · prototype

```
DEFINE_STAT(STAT_VulkanNumRenderPasses)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600618"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 745 · prototype

```
DEFINE_STAT(STAT_VulkanNumFrameBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600619"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 746 · prototype

```
DEFINE_STAT(STAT_VulkanNumBufferViews)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600620"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 747 · prototype

```
DEFINE_STAT(STAT_VulkanNumImageViews)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600621"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 748 · prototype

```
DEFINE_STAT(STAT_VulkanNumPhysicalMemAllocations)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600622"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 749 · prototype

```
DEFINE_STAT(STAT_VulkanUniformBufferCreateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600623"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 750 · prototype

```
DEFINE_STAT(STAT_VulkanApplyPackedUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600624"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 751 · prototype

```
DEFINE_STAT(STAT_VulkanSRVUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600625"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 752 · prototype

```
DEFINE_STAT(STAT_VulkanUAVUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600626"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 753 · prototype

```
DEFINE_STAT(STAT_VulkanDeletionQueue)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600627"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 754 · prototype

```
DEFINE_STAT(STAT_VulkanQueueSubmit)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600628"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 755 · prototype

```
DEFINE_STAT(STAT_VulkanQueuePresent)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600629"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 756 · prototype

```
DEFINE_STAT(STAT_VulkanNumQueries)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600630"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 757 · prototype

```
DEFINE_STAT(STAT_VulkanNumQueryPools)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600631"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 758 · prototype

```
DEFINE_STAT(STAT_VulkanWaitFence)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600632"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 759 · prototype

```
DEFINE_STAT(STAT_VulkanWaitSwapchain)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600633"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 760 · prototype

```
DEFINE_STAT(STAT_VulkanAcquireBackBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600634"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 761 · prototype

```
DEFINE_STAT(STAT_VulkanStagingBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600635"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 762 · prototype

```
DEFINE_STAT(STAT_VulkanVkCreateDescriptorPool)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600636"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 763 · prototype

```
DEFINE_STAT(STAT_VulkanNumDescPools)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600637"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 764 · prototype

```
DEFINE_STAT(STAT_VulkanUpdateUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600638"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 765 · prototype

```
DEFINE_STAT(STAT_VulkanUpdateUniformBuffersRename)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600639"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 766 · prototype

```
DEFINE_STAT(STAT_VulkanNumPooledBarrierEvents)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600640"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 768 · prototype

```
DEFINE_STAT(STAT_VulkanBarrierTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600641"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 769 · prototype

```
DEFINE_STAT(STAT_VulkanUpdateDescriptorSets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600642"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 770 · prototype

```
DEFINE_STAT(STAT_VulkanNumUpdateDescriptors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600643"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 771 · prototype

```
DEFINE_STAT(STAT_VulkanNumDescSets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600644"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 772 · prototype

```
DEFINE_STAT(STAT_VulkanSetUniformBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600645"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 773 · prototype

```
DEFINE_STAT(STAT_VulkanVkUpdateDS)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600646"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 774 · prototype

```
DEFINE_STAT(STAT_VulkanBindVertexStreamsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600647"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanUtil.cpp, строка 776 · prototype

```
DEFINE_STAT(STAT_VulkanNumDescSetsTotal)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1600648"></a>

## FVulkanVertexDeclarationKey::FVulkanVertexDeclarationKey

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 17 · function

```
FVulkanVertexDeclarationKey::FVulkanVertexDeclarationKey(const FVertexDeclarationElementList & InElements)
```

AST · строки 17–32

```
18 Инициализирует — : VertexElements(InElements)
20 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(VertexElements.GetData(), VertexElements.Num()*sizeof(FVertexElement))
22 Объявляет — FVertexDeclarationElementList SortedElements = VertexElements;
23 Вызывает FPipelineCacheFileFormatPSO::SortVertexElements(SortedElements)
25 Записывает в HashNoStride значение 0
26 Цикл — for (int32 ElementIndex = 0; ElementIndex < SortedElements.Num(); ElementIndex++)
28   Объявляет — FVertexElement Element = SortedElements[ElementIndex];
29   Записывает в Element.Stride значение 0
30   Записывает в HashNoStride значение FCrc::MemCrc32(&Element, sizeof(Element), HashNoStride)
```

<a id="sym-1600649"></a>

## GetTypeHash

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 35 · function

```
uint32 GetTypeHash(const FVulkanVertexDeclarationKey & Key)
```

AST · строки 35–38

```
37 Возвращает Key.Hash
```

<a id="sym-1600650"></a>

## operator ==

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 40 · function

```
bool operator ==(const FVulkanVertexDeclarationKey & A,const FVulkanVertexDeclarationKey & B)
```

AST · строки 40–44

```
42 Возвращает (A.VertexElements.Num() == B.VertexElements.Num() && !memcmp(A.VertexElements.GetData(), B.VertexElements.GetData(), A.VertexElements.Num() * sizeof(FVertexElement)))
```

<a id="sym-1600651"></a>

## FVulkanVertexDeclaration::FVulkanVertexDeclaration

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 46 · function

```
FVulkanVertexDeclaration::FVulkanVertexDeclaration(const FVertexDeclarationElementList & InElements,uint32 InHash,uint32 InHashNoStrides)
```

AST · строки 46–51

```
47 Инициализирует — : Elements(InElements) , Hash(InHash) , HashNoStrides(InHashNoStrides)
50 Пустое тело функции.
```

<a id="sym-1600652"></a>

## FVulkanVertexDeclaration::EmptyCache

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 55 · function

```
void FVulkanVertexDeclaration::EmptyCache()
```

Передаёт управление GVertexDeclarationCache.Empty с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает GVertexDeclarationCache.Empty(0)
```

<a id="sym-1600653"></a>

## FVulkanDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 60 · function

```
FVertexDeclarationRHIRef FVulkanDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 60–76

```
62 Объявляет — FVulkanVertexDeclarationKey Key(Elements);
64 Объявляет — static FCriticalSection CS;
65 Объявляет — FScopeLock ScopeLock(&CS);
66 Объявляет — FVertexDeclarationRHIRef* VertexDeclarationRefPtr = GVertexDeclarationCache.Find(Key);
67 Если (VertexDeclarationRefPtr == nullptr)
69   Записывает в VertexDeclarationRefPtr значение &GVertexDeclarationCache.Add(Key, new FVulkanVertexDeclaration(Elements, Key.Hash, Key.HashNoStride))
72 Вызывает check(VertexDeclarationRefPtr)
73 Вызывает check(IsValidRef(*VertexDeclarationRefPtr))
75 Возвращает *VertexDeclarationRefPtr
```

<a id="sym-1600654"></a>

## FVulkanVertexInputStateInfo::~FVulkanVertexInputStateInfo

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 78 · function

```
FVulkanVertexInputStateInfo::~FVulkanVertexInputStateInfo()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1600655"></a>

## FVulkanVertexInputStateInfo::FVulkanVertexInputStateInfo

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 81 · function

```
FVulkanVertexInputStateInfo::FVulkanVertexInputStateInfo()
```

AST · строки 81–90

```
82 Инициализирует — : Hash(0) , BindingsNum(0) , BindingsMask(0) , AttributesNum(0)
87 Вызывает FMemory::Memzero(Info)
88 Вызывает FMemory::Memzero(Attributes)
89 Вызывает FMemory::Memzero(Bindings)
```

<a id="sym-1600656"></a>

## FVulkanVertexInputStateInfo::operator ==

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 92 · function

```
bool FVulkanVertexInputStateInfo::operator ==(const FVulkanVertexInputStateInfo & Other)
```

AST · строки 92–106

```
94 Если (AttributesNum != Other.AttributesNum)
96   Возвращает false
98 Цикл — for(uint32 i = 0; i < AttributesNum; ++i)
100   Если (0 != FMemory::Memcmp(&Attributes[i], &Other.Attributes[i], sizeof(Attributes[i])))
102     Возвращает false
105 Возвращает true
```

<a id="sym-1600657"></a>

## FVulkanVertexInputStateInfo::Generate

Source/Runtime/VulkanRHI/Private/VulkanVertexDeclaration.cpp, строка 108 · function

```
void FVulkanVertexInputStateInfo::Generate(FVulkanVertexDeclaration * VertexDeclaration,uint32 VertexHeaderInOutAttributeMask)
```

AST · строки 108–208

```
111 Вызывает check(Info.sType == 0)
114 Объявляет — const FVertexDeclarationElementList& VertexInput = VertexDeclaration->Elements;
117 Перебор — for (const FVertexElement& Element : VertexInput)
119   Если ((1<<Element.AttributeIndex) & VertexHeaderInOutAttributeMask)
121     Вызывает check(Element.StreamIndex < MaxVertexElementCount)
123     Объявляет — VkVertexInputBindingDescription& CurrBinding = Bindings[Element.StreamIndex];
124     Если ((BindingsMask & (1 << Element.StreamIndex)) != 0)
128       Вызывает check(CurrBinding.binding == Element.StreamIndex)
129       Вызывает check(CurrBinding.inputRate == Element.bUseInstanceIndex ? VK_VERTEX_INPUT_RATE_INSTANCE : VK_VERTEX_INPUT_RATE_VERTEX)
130       Вызывает check(CurrBinding.stride == Element.Stride)
132     Иначе
135       Вызывает check(CurrBinding.binding == 0 && CurrBinding.inputRate == 0 && CurrBinding.stride == 0)
136       Записывает в CurrBinding.binding значение Element.StreamIndex
137       Записывает в CurrBinding.inputRate значение Element.bUseInstanceIndex ? VK_VERTEX_INPUT_RATE_INSTANCE : VK_VERTEX_INPUT_RATE_VERTEX
138       Записывает в CurrBinding.stride значение Element.Stride
141       Обновляет BindingsMask операцией |= с 1 << Element.StreamIndex
147 Записывает в BindingsNum значение 0
148 Вызывает BindingToStream.Reset()
149 Вызывает StreamToBinding.Reset()
150 Цикл — for (int32 i=0; i<UE_ARRAY_COUNT(Bindings); i++)
152   Если (!((1<<i) & BindingsMask))
154     Переходит к следующей итерации — continue;
157   Вызывает BindingToStream.Add(BindingsNum, i)
158   Вызывает StreamToBinding.Add(i, BindingsNum)
159   Объявляет — VkVertexInputBindingDescription& CurrBinding = Bindings[BindingsNum];
160   Записывает в CurrBinding значение Bindings[i]
161   Записывает в CurrBinding.binding значение BindingsNum
162   Операция — BindingsNum++
166 Вызывает FMemory::Memset(Bindings + BindingsNum, 0, sizeof(Bindings[0]) * (UE_ARRAY_COUNT(Bindings)-BindingsNum))
169 Вызывает check(AttributesNum == 0)
170 Перебор — for (const FVertexElement& CurrElement : VertexInput)
173   Если ((!((1<<CurrElement.AttributeIndex) & VertexHeaderInOutAttributeMask)) || !StreamToBinding.Contains(CurrElement.StreamIndex))
176     Переходит к следующей итерации — continue;
179   Объявляет — VkVertexInputAttributeDescription& CurrAttribute = Attributes[AttributesNum++];
180   Вызывает check(CurrAttribute.location == 0 && CurrAttribute.binding == 0 && CurrAttribute.format == 0 && CurrAttribute.offset == 0)
182   Записывает в CurrAttribute.binding значение StreamToBinding.FindChecked(CurrElement.StreamIndex)
183   Записывает в CurrAttribute.location значение CurrElement.AttributeIndex
184   Записывает в CurrAttribute.format значение UEToVkBufferFormat(CurrElement.Type)
185   Записывает в CurrAttribute.offset значение CurrElement.Offset
189 Записывает в Info.sType значение VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO
192 Если (BindingsNum == 0)
194   Вызывает check(Hash == 0)
195   Завершает вызов без значения
198 Записывает в Info.vertexBindingDescriptionCount значение BindingsNum
199 Записывает в Info.pVertexBindingDescriptions значение Bindings
201 Вызывает check(AttributesNum > 0)
202 Записывает в Info.vertexAttributeDescriptionCount значение AttributesNum
203 Записывает в Info.pVertexAttributeDescriptions значение Attributes
205 Записывает в Hash значение FCrc::MemCrc32(Bindings, BindingsNum * sizeof(Bindings[0]))
206 Вызывает check(AttributesNum > 0)
207 Записывает в Hash значение FCrc::MemCrc32(Attributes, AttributesNum * sizeof(Attributes[0]), Hash)
```

<a id="sym-1600658"></a>

## FVulkanTextureViewDesc::GetHash

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 9 · function

```
uint32 FVulkanTextureViewDesc::GetHash() const
```

AST · строки 9–24

```
11 Объявляет — uint32 Hash = 0;
12 Записывает в Hash значение FCrc::TypeCrc32(ViewType, Hash)
13 Записывает в Hash значение FCrc::TypeCrc32(AspectFlags, Hash)
14 Записывает в Hash значение FCrc::TypeCrc32(UEFormat, Hash)
15 Записывает в Hash значение FCrc::TypeCrc32(Format, Hash)
16 Записывает в Hash значение FCrc::TypeCrc32(FirstMip, Hash)
17 Записывает в Hash значение FCrc::TypeCrc32(NumMips, Hash)
18 Записывает в Hash значение FCrc::TypeCrc32(ArraySliceIndex, Hash)
19 Записывает в Hash значение FCrc::TypeCrc32(NumArraySlices, Hash)
20 Записывает в Hash значение FCrc::TypeCrc32(bUseIdentitySwizzle, Hash)
21 Записывает в Hash значение FCrc::TypeCrc32(ImageUsageFlags, Hash)
22 Записывает в Hash значение FCrc::TypeCrc32(SamplerYcbcrConversion, Hash)
23 Возвращает Hash
```

<a id="sym-1600659"></a>

## FVulkanView::FVulkanView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 26 · function

```
FVulkanView::FVulkanView(FVulkanDevice & InDevice,ERHIDescriptorType InDescriptorType)
```

AST · строки 26–35

```
27 Инициализирует — : Device(InDevice) , DescriptorType(InDescriptorType)
31 Если (InDescriptorType != ERHIDescriptorType::Invalid)
33   Записывает в BindlessHandle значение Device.GetBindlessDescriptorManager()->AllocateDescriptor(InDescriptorType)
```

<a id="sym-1600660"></a>

## FVulkanView::~FVulkanView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 37 · function

```
FVulkanView::~FVulkanView()
```

AST · строки 37–46

```
39 Вызывает Invalidate()
41 Если (BindlessHandle.IsValid())
43   Вызывает Device.GetDeferredDeletionQueue().EnqueueBindlessHandle(BindlessHandle)
44   Записывает в BindlessHandle значение FRHIDescriptorHandle()
```

<a id="sym-1600661"></a>

## FVulkanView::Invalidate

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 48 · function

```
void FVulkanView::Invalidate()
```

AST · строки 48–80

```
51 Объявляет — const bool bIsInitialized = IsInitialized();
53 Выбор ветви — switch (GetViewType())
55   Ветка default
55     Вызывает checkNoEntry()
55     Операция — [[fallthrough]];
56   Ветка EType::Null
57     Выходит из ближайшего цикла или switch — break;
59   Ветка EType::TypedBuffer
60     Вызывает DEC_DWORD_STAT(STAT_VulkanNumBufferViews)
61     Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::BufferView, Storage.Get<FTypedBufferView>().View)
62     Выходит из ближайшего цикла или switch — break;
64   Ветка EType::Texture
65     Вызывает DEC_DWORD_STAT(STAT_VulkanNumImageViews)
66     Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::ImageView, Storage.Get<FTextureView>().View)
67     Выходит из ближайшего цикла или switch — break;
69   Ветка EType::StructuredBuffer
71     Выходит из ближайшего цикла или switch — break;
73   Ветка EType::AccelerationStructure
74     Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::AccelerationStructure, Storage.Get<FAccelerationStructureView>().Handle)
75     Выходит из ближайшего цикла или switch — break;
78 Вызывает Storage.Emplace<FInvalidatedState>()
79 Записывает в Storage.Get<FInvalidatedState>().bInitialized значение bIsInitialized
```

<a id="sym-1600662"></a>

## FVulkanView::InitAsTypedBufferView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 82 · function

```
void FVulkanView::InitAsTypedBufferView(const FVulkanContextArray & Contexts,FVulkanBuffer * Buffer,EPixelFormat UEFormat,uint32 InOffset,uint32 InSize)
```

AST · строки 82–131

```
85 Объявляет — const bool bImmediateUpdate = !IsInitialized();
87 Вызывает check(GetViewType() == EType::Null)
88 Вызывает Storage.Emplace<FTypedBufferView>()
89 Объявляет — FTypedBufferView& TBV = Storage.Get<FTypedBufferView>();
91 Объявляет — const uint32 TotalOffset = Buffer->GetOffset() + InOffset;
93 Вызывает check(UEFormat != PF_Unknown)
94 Объявляет — const VkFormat Format = GVulkanBufferFormat[UEFormat];
95 Вызывает check(Format != VK_FORMAT_UNDEFINED)
97 Объявляет — VkBufferViewCreateInfo ViewInfo;
98 Вызывает ZeroVulkanStruct(ViewInfo, VK_STRUCTURE_TYPE_BUFFER_VIEW_CREATE_INFO)
99 Записывает в ViewInfo.buffer значение Buffer->GetHandle()
100 Записывает в ViewInfo.offset значение TotalOffset
101 Записывает в ViewInfo.format значение Format
103 Объявляет — const uint32 TypeSize = VulkanRHI::GetNumBitsPerPixel(Format) / 8u;
111 Объявляет — const VkPhysicalDeviceLimits& Limits = Device.GetLimits();
112 Объявляет — const uint64 MaxSize = (uint64)Limits.maxTexelBufferElements * TypeSize;
113 Записывает в ViewInfo.range значение FMath::Min<uint64>(InSize, MaxSize)
116 Вызывает check(Buffer->GetBufferUsageFlags() & (VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT | VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT))
117 Вызывает check(IsAligned(InOffset, Limits.minTexelBufferOffsetAlignment))
119 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateBufferView(Device.GetHandle(), &ViewInfo, VULKAN_CPU_ALLOCATOR, &TBV.View))
121 Записывает в TBV.bVolatile значение Buffer->IsVolatile()
122 Если (!TBV.bVolatile && UseVulkanDescriptorCache())
124   Записывает в TBV.ViewId значение ++GVulkanBufferViewHandleIdCounter
127 Вызывает INC_DWORD_STAT(STAT_VulkanNumBufferViews)
130 Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, ViewInfo, bImmediateUpdate)
```

<a id="sym-1600663"></a>

## FVulkanView::InitAsTextureView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 133 · function

```
void FVulkanView::InitAsTextureView(const FVulkanContextArray & Contexts,VkImage InImage,const FVulkanTextureViewDesc & ViewDesc)
```

AST · строки 133–242

```
136 Объявляет — const bool bImmediateUpdate = !IsInitialized();
138 Вызывает check(GetViewType() == EType::Null)
139 Вызывает Storage.Emplace<FTextureView>()
140 Объявляет — FTextureView& TV = Storage.Get<FTextureView>();
142 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanTextures)
144 Объявляет — VkImageViewCreateInfo ViewInfo;
145 Вызывает ZeroVulkanStruct(ViewInfo, VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO)
146 Записывает в ViewInfo.image значение InImage
147 Записывает в ViewInfo.viewType значение ViewDesc.ViewType
148 Записывает в ViewInfo.format значение ViewDesc.Format
150 Ветка препроцессора — #if VULKAN_SUPPORTS_ASTC_DECODE_MODE
151   Объявляет — VkImageViewASTCDecodeModeEXT DecodeMode;
152   Если (Device.GetOptionalExtensions().HasEXTASTCDecodeMode && IsAstcLdrFormat(ViewDesc.Format) && !IsAstcSrgbFormat(ViewDesc.Format))
154     Вызывает ZeroVulkanStruct(DecodeMode, VK_STRUCTURE_TYPE_IMAGE_VIEW_ASTC_DECODE_MODE_EXT)
155     Записывает в DecodeMode.decodeMode значение VK_FORMAT_R8G8B8A8_UNORM
156     Записывает в DecodeMode.pNext значение ViewInfo.pNext
157     Записывает в ViewInfo.pNext значение &DecodeMode
161 Объявляет — VkSamplerYcbcrConversionInfo SamplerYcbcrConversionInfo;
162 Если (ViewDesc.SamplerYcbcrConversion)
164   Вызывает ZeroVulkanStruct(SamplerYcbcrConversionInfo, VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_INFO)
165   Записывает в SamplerYcbcrConversionInfo.conversion значение ViewDesc.SamplerYcbcrConversion
166   Записывает в SamplerYcbcrConversionInfo.pNext значение ViewInfo.pNext
167   Записывает в ViewInfo.pNext значение &SamplerYcbcrConversionInfo
170 Если (ViewDesc.bUseIdentitySwizzle)
172   Записывает в ViewInfo.components.a значение VK_COMPONENT_SWIZZLE_IDENTITY
173   Записывает в ViewInfo.components.r значение VK_COMPONENT_SWIZZLE_IDENTITY
174   Записывает в ViewInfo.components.g значение VK_COMPONENT_SWIZZLE_IDENTITY
175   Записывает в ViewInfo.components.b значение VK_COMPONENT_SWIZZLE_IDENTITY
177 Иначе
179   Записывает в ViewInfo.components значение Device.GetFormatComponentMapping(ViewDesc.UEFormat)
182 Записывает в ViewInfo.subresourceRange.aspectMask значение ViewDesc.AspectFlags
183 Записывает в ViewInfo.subresourceRange.baseMipLevel значение ViewDesc.FirstMip
184 Вызывает ensure(ViewDesc.NumMips != 0xFFFFFFFF)
185 Записывает в ViewInfo.subresourceRange.levelCount значение ViewDesc.NumMips
187 Вызывает ensure(ViewDesc.ArraySliceIndex != 0xFFFFFFFF)
188 Вызывает ensure(ViewDesc.NumArraySlices != 0xFFFFFFFF)
189 Записывает в ViewInfo.subresourceRange.baseArrayLayer значение ViewDesc.ArraySliceIndex
190 Записывает в ViewInfo.subresourceRange.layerCount значение ViewDesc.NumArraySlices
195 Если (ViewDesc.UEFormat == PF_X24_G8)
197   Вызывает ensure((ViewInfo.format == (VkFormat)GPixelFormats[PF_DepthStencil].PlatformFormat) && (ViewInfo.format != VK_FORMAT_UNDEFINED))
198   Записывает в ViewInfo.subresourceRange.aspectMask значение VK_IMAGE_ASPECT_STENCIL_BIT
202 Объявляет — VkImageViewUsageCreateInfo ImageViewUsageCreateInfo;
203 Если (ViewDesc.ImageUsageFlags != 0)
205   Вызывает ZeroVulkanStruct(ImageViewUsageCreateInfo, VK_STRUCTURE_TYPE_IMAGE_VIEW_USAGE_CREATE_INFO)
206   Записывает в ImageViewUsageCreateInfo.usage значение ViewDesc.ImageUsageFlags
208   Записывает в ImageViewUsageCreateInfo.pNext значение (void*)ViewInfo.pNext
209   Записывает в ViewInfo.pNext значение &ImageViewUsageCreateInfo
212 Вызывает INC_DWORD_STAT(STAT_VulkanNumImageViews)
213 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateImageView(Device.GetHandle(), &ViewInfo, VULKAN_CPU_ALLOCATOR, &TV.View))
215 Записывает в TV.Image значение InImage
217 Если (UseVulkanDescriptorCache())
219   Записывает в TV.ViewId значение ++GVulkanImageViewHandleIdCounter
222 Если (BindlessHandle.IsValid())
224   Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
226     Объявляет — const bool bIsDepthStencil = VKHasAnyFlags(ViewDesc.AspectFlags, (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT));
227     Объявляет — const VkImageDescriptorInfoEXT ImageDescriptorInfo = { .sType = VK_STRUCTURE_TYPE_IMAGE_DESCRIPTOR_INFO_EXT, .pNext = nullptr, .pView = &ViewInfo, .layout = (DescriptorType == ERHIDescriptorType::TextureUAV) ? VK_IMAGE_LAYOUT_GENERAL : bIsDepthStencil ? VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL : VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL };
234     Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, ImageDescriptorInfo, bImmediateUpdate)
236   Иначе
238     Объявляет — const bool bDepthOrStencilAspect = (ViewDesc.AspectFlags & (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT)) != 0;
239     Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, TV.View, bDepthOrStencilAspect, bImmediateUpdate)
```

<a id="sym-1600664"></a>

## FVulkanView::CreateTextureView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 244 · function

```
void FVulkanView::CreateTextureView(VkImage InImage,const FVulkanTextureViewDesc & ViewDesc)
```

Передаёт управление InitAsTextureView с аргументами {}, InImage, ViewDesc. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает InitAsTextureView({}, InImage, ViewDesc)
```

<a id="sym-1600665"></a>

## FVulkanView::UpdateTextureView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 249 · function

```
void FVulkanView::UpdateTextureView(const FVulkanContextArray & Contexts,VkImage InImage,const FVulkanTextureViewDesc & ViewDesc)
```

Передаёт управление InitAsTextureView с аргументами Contexts, InImage, ViewDesc. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает InitAsTextureView(Contexts, InImage, ViewDesc)
```

<a id="sym-1600666"></a>

## FVulkanView::InitAsStructuredBufferView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 254 · function

```
void FVulkanView::InitAsStructuredBufferView(const FVulkanContextArray & Contexts,FVulkanBuffer * Buffer,uint32 InOffset,uint32 InSize)
```

AST · строки 254–278

```
257 Объявляет — const bool bImmediateUpdate = !IsInitialized();
259 Вызывает check(GetViewType() == EType::Null)
260 Вызывает Storage.Emplace<FStructuredBufferView>()
261 Объявляет — FStructuredBufferView& SBV = Storage.Get<FStructuredBufferView>();
263 Объявляет — const uint32 TotalOffset = Buffer->GetOffset() + InOffset;
265 Записывает в SBV.Buffer значение Buffer->GetHandle()
266 Записывает в SBV.HandleId значение Buffer->GetCurrentAllocation().HandleId
267 Записывает в SBV.Offset значение TotalOffset
270 Если (Buffer->IsVolatile())
272   Записывает в InSize значение FMath::Min<uint64>(InSize, Buffer->GetCurrentSize())
275 Записывает в SBV.Size значение InSize
277 Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, Buffer->GetHandle(), TotalOffset, InSize, bImmediateUpdate)
```

<a id="sym-1600667"></a>

## FVulkanView::InitAsAccelerationStructureView

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 280 · function

```
void FVulkanView::InitAsAccelerationStructureView(const FVulkanContextArray & Contexts,FVulkanBuffer * Buffer,uint32 Offset,uint32 Size)
```

AST · строки 280–317

```
282 Вызывает check(GetViewType() == EType::Null)
283 Вызывает Storage.Emplace<FAccelerationStructureView>()
284 Объявляет — FAccelerationStructureView& ASV = Storage.Get<FAccelerationStructureView>();
286 Объявляет — const VkAccelerationStructureCreateInfoKHR CreateInfo = { .sType = VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR, .pNext = nullptr, .createFlags = 0, .buffer = Buffer->GetHandle(), .offset = Buffer->GetOffset() + Offset, .size = Size, .type = VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR, .deviceAddress = 0 };
296 Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkCreateAccelerationStructureKHR(Device.GetHandle(), &CreateInfo, VULKAN_CPU_ALLOCATOR, &ASV.Handle))
298 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
300   Объявляет — const VkAccelerationStructureDeviceAddressInfoKHR DeviceAddressInfo = { .sType = VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR, .pNext = nullptr, .accelerationStructure = ASV.Handle };
306   Объявляет — const VkDeviceAddressRangeEXT DeviceAddressRange = { .address = VulkanDynamicAPI::vkGetAccelerationStructureDeviceAddressKHR(Device.GetHandle(), &DeviceAddressInfo), .size = 0 };
311   Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, DeviceAddressRange, true)
313 Иначе
315   Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(Contexts, BindlessHandle, ASV.Handle, true)
```

<a id="sym-1600668"></a>

## FVulkanViewableResource::UpdateLinkedViews

Source/Runtime/VulkanRHI/Private/VulkanView.cpp, строка 322 · function

```
void FVulkanViewableResource::UpdateLinkedViews(const FVulkanContextArray & Contexts)
```

AST · строки 322–328

```
324 Цикл — for (FVulkanLinkedView* View = LinkedViews; View; View = View->Next())
326   Вызывает View->UpdateView(Contexts)
```

<a id="sym-1600669"></a>

## FVulkanBackBuffer::FVulkanBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 20 · function

```
FVulkanBackBuffer::FVulkanBackBuffer(FVulkanDevice & Device,FVulkanViewport * InViewport,EPixelFormat Format,uint32 SizeX,uint32 SizeY,ETextureCreateFlags UEFlags)
```

AST · строки 20–24

```
21 Инициализирует — : FVulkanTexture(Device, FRHITextureCreateDesc::Create2D(TEXT("FVulkanBackBuffer"), SizeX, SizeY, Format).SetFlags(UEFlags).SetInitialState(ERHIAccess::Present), VK_NULL_HANDLE, {}) , Viewport(InViewport)
23 Пустое тело функции.
```

<a id="sym-1600670"></a>

## FVulkanBackBuffer::ReleaseAcquiredImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 26 · function

```
void FVulkanBackBuffer::ReleaseAcquiredImage()
```

AST · строки 26–36

```
28 Если (DefaultView)
31   Записывает в DefaultView значение nullptr
32   Записывает в PartialView значение nullptr
35 Записывает в Image значение VK_NULL_HANDLE
```

<a id="sym-1600671"></a>

## FVulkanBackBuffer::ReleaseViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 38 · function

```
void FVulkanBackBuffer::ReleaseViewport()
```

AST · строки 38–42

```
40 Записывает в Viewport значение nullptr
41 Вызывает ReleaseAcquiredImage()
```

<a id="sym-1600672"></a>

## FVulkanBackBuffer::OnGetBackBufferImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 44 · function

```
void FVulkanBackBuffer::OnGetBackBufferImage(FRHICommandListImmediate & RHICmdList)
```

AST · строки 44–52

```
46 Вызывает check(Viewport)
47 Если (GVulkanDelayAcquireImage == EDelayAcquireImageType::None)
49   Объявляет — FVulkanCommandListContext& Context = (FVulkanCommandListContext&)RHICmdList.GetContext().GetLowestLevelContext();
50   Вызывает AcquireBackBufferImage(Context)
```

<a id="sym-1600673"></a>

## FVulkanBackBuffer::OnAdvanceBackBufferFrame

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 54 · function

```
void FVulkanBackBuffer::OnAdvanceBackBufferFrame(FRHICommandListImmediate & RHICmdList)
```

AST · строки 54–58

```
56 Вызывает check(Viewport)
57 Вызывает ReleaseAcquiredImage()
```

<a id="sym-1600674"></a>

## FVulkanBackBuffer::AcquireBackBufferImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 60 · function

```
void FVulkanBackBuffer::AcquireBackBufferImage(FVulkanCommandListContext & Context)
```

AST · строки 60–87

```
62 Вызывает check(Viewport)
64 Если (Image == VK_NULL_HANDLE)
66   Если (Viewport->TryAcquireImageIndex(Context))
68     Объявляет — const int32 AcquiredImageIndex = Viewport->AcquiredImageIndex;
69     Вызывает check(AcquiredImageIndex >= 0 && AcquiredImageIndex < Viewport->BackBufferData.Num())
71     Объявляет — FVulkanView* ImageView = Viewport->BackBufferData[AcquiredImageIndex].TextureView.Get();
73     Записывает в Image значение ImageView->GetTextureView().Image
74     Записывает в DefaultView значение ImageView
75     Записывает в PartialView значение ImageView
77   Иначе
80     Вызывает check(Viewport->RenderingBackBuffer)
81     Объявляет — FVulkanView* DummyView = Viewport->RenderingBackBuffer->DefaultView;
82     Записывает в Image значение DummyView->GetTextureView().Image
83     Записывает в DefaultView значение DummyView
84     Записывает в PartialView значение DummyView
```

<a id="sym-1600675"></a>

## FVulkanBackBuffer::~FVulkanBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 89 · function

```
FVulkanBackBuffer::~FVulkanBackBuffer()
```

AST · строки 89–95

```
91 Вызывает check(IsImageOwner() == false)
93 Записывает в ImageOwnerType значение EImageOwnerType::None
94 Вызывает ReleaseAcquiredImage()
```

<a id="sym-1600676"></a>

## FVulkanViewport::FVulkanViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 97 · function

```
FVulkanViewport::FVulkanViewport(FVulkanDevice & InDevice,void * InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InPreferredPixelFormat)
```

AST · строки 97–135

```
98 Инициализирует — : Device(InDevice) , SizeX(InSizeX) , SizeY(InSizeY) , bIsFullscreen(bInIsFullscreen) , PixelFormat(InPreferredPixelFormat) , AcquiredImageIndex(-1) , SwapChain(nullptr) , WindowHandle(InWindowHandle) , PresentCount(0)
108 Вызывает check(IsInGameThread())
110 Объявляет — static IConsoleVariable* CVarVsync = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
111 Записывает в LockToVsync значение CVarVsync->GetInt() != 0
113 Вызывает FVulkanDynamicRHI::Get().Viewports.Add(this)
116 Вызывает FVulkanDynamicRHI::Get().InitInstance()
118 Объявляет — FVulkanPlatformWindowContext WindowContext(InWindowHandle);
120 Вызывает ENQUEUE_RENDER_COMMAND(CreateSwapchain)( [&WindowContext, VulkanViewport = this](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([&WindowContext, VulkanViewport](FRHICommandListBase& ExecutingCmdList) { VulkanViewport->CreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), nullptr, WindowContext); }); RHICmdList.SubmitAndBlockUntilGPUIdle(); })
129 Вызывает FlushRenderingCommands()
131 Если (SupportsStandardSwapchain())
133   Вызывает FCoreDelegates::OnSystemResolutionChanged.AddRaw(this, &FVulkanViewport::OnSystemResolutionChanged)
```

<a id="sym-1600677"></a>

## FVulkanViewport::FVulkanViewport::__anon3f4187c70102

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 122 · function

```
FVulkanViewport::FVulkanViewport::__anon3f4187c70102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [&WindowContext, VulkanViewport = this]
123 Вызывает RHICmdList.EnqueueLambda([&WindowContext, VulkanViewport](FRHICommandListBase& ExecutingCmdList) { VulkanViewport->CreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), nullptr, WindowContext); })
127 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1600678"></a>

## FVulkanViewport::FVulkanViewport::__anon3f4187c70102::__anon3f4187c70202

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 124 · function

```
FVulkanViewport::FVulkanViewport::__anon3f4187c70102::__anon3f4187c70202(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&WindowContext, VulkanViewport]
125 Вызывает VulkanViewport->CreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), nullptr, WindowContext)
```

<a id="sym-1600679"></a>

## FVulkanViewport::~FVulkanViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 137 · function

```
FVulkanViewport::~FVulkanViewport()
```

AST · строки 137–172

```
139 Записывает в RenderingBackBuffer значение nullptr
141 Если (RHIBackBuffer)
143   Вызывает RHIBackBuffer->ReleaseViewport()
144   Записывает в RHIBackBuffer значение nullptr
147 Если (SupportsStandardSwapchain())
149   Цикл — for (int32 Index = 0; Index < BackBufferData.Num(); ++Index)
151     Объявляет — FBackbufferImageData& Data = BackBufferData[Index];
154     Если (Data.Texture.IsValid())
156       Вызывает Device.NotifyDeletedImage(Data.Texture->Image, true)
159   Вызывает BackBufferData.Empty()
161   Если (SwapChain)
163     Вызывает SwapChain->Destroy(nullptr)
164     Операция — delete SwapChain
165     Записывает в SwapChain значение nullptr
168   Вызывает FCoreDelegates::OnSystemResolutionChanged.RemoveAll(this)
171 Вызывает FVulkanDynamicRHI::Get().Viewports.Remove(this)
```

<a id="sym-1600680"></a>

## FVulkanViewport::DoCheckedSwapChainJob

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 174 · function

```
bool FVulkanViewport::DoCheckedSwapChainJob(FVulkanCommandListContext & Context)
```

AST · строки 174–234

```
176 Объявляет — FVulkanQueue* PresentQueue = Device.GetPresentQueue();
179 Объявляет — auto SwapChainJob = [PresentQueue, Viewport=this]() { // The swapchain may have been destroyed if the window was closed. if (!Viewport->SwapChain) { return (int32)FVulkanSwapChain::EStatus::Healthy; } // May happen if swapchain was recreated in DoCheckedSwapChainJob() if (Viewport->AcquiredImageIndex == -1) { // Skip present silently if image has not been acquired return (int32)FVulkanSwapChain::EStatus::Healthy; } return (int32)Viewport->SwapChain->Present(PresentQueue, Viewport->BackBufferData[Viewport->AcquiredImageIndex].RenderingDoneSemaphores); };
198 Объявляет — int32 AttemptsPending = FVulkanPlatform::RecreateSwapchainOnFail() ? 4 : 0;
199 Объявляет — int32 Status = SwapChainJob();
201 Цикл с условием — while (FVulkanPlatformWindowContext::CanCreateSwapchainOnDemand() && Status < 0 && AttemptsPending > 0)
204   Если (!FVulkanPlatform::IsWindowValid(WindowHandle))
206     Возвращает true
209   Если (Status == (int32)FVulkanSwapChain::EStatus::OutOfDate)
211     Вызывает UE_LOGF(LogVulkanRHI, Verbose, "Swapchain is out of date! Trying to recreate the swapchain.")
213   Иначе
213     Если (Status == (int32)FVulkanSwapChain::EStatus::SurfaceLost)
215       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Swapchain surface lost! Trying to recreate the swapchain.")
217     Иначе
219       Вызывает check(0)
222   Объявляет — FVulkanPlatformWindowContext WindowContext(WindowHandle);
223   Вызывает RecreateSwapchain(Context, WindowContext)
226   Вызывает Context.FlushCommands(EVulkanFlushFlags::WaitForCompletion)
228   Записывает в Status значение SwapChainJob()
230   Операция — --AttemptsPending
233 Возвращает Status >= 0
```

<a id="sym-1600681"></a>

## FVulkanViewport::DoCheckedSwapChainJob::__anon3f4187c70302

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 180 · function

```
FVulkanViewport::DoCheckedSwapChainJob::__anon3f4187c70302()
```

Лямбда AST · строки 180–195

```
179 Захват лямбды — [PresentQueue, Viewport=this]
182 Если (!Viewport->SwapChain)
184   Возвращает (int32)FVulkanSwapChain::EStatus::Healthy
188 Если (Viewport->AcquiredImageIndex == -1)
191   Возвращает (int32)FVulkanSwapChain::EStatus::Healthy
194 Возвращает (int32)Viewport->SwapChain->Present(PresentQueue, Viewport->BackBufferData[Viewport->AcquiredImageIndex].RenderingDoneSemaphores)
```

<a id="sym-1600682"></a>

## FVulkanViewport::TryAcquireImageIndex

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 236 · function

```
bool FVulkanViewport::TryAcquireImageIndex(FVulkanCommandListContext & Context)
```

AST · строки 236–273

```
238 Если (SwapChain && FVulkanPlatform::IsWindowValid(WindowHandle))
240   Объявляет — TRefCountPtr<FVulkanSemaphore> AcquiredSemaphore;
241   Объявляет — const int32 Result = SwapChain->AcquireImageIndex(&AcquiredSemaphore);
242   Если (Result >= 0)
244     Записывает в AcquiredImageIndex значение Result
247     Если (AcquiredSemaphore.IsValid())
249       Вызывает Context.AddWaitSemaphore(VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT | VK_PIPELINE_STAGE_TRANSFER_BIT, AcquiredSemaphore)
252     Если (BackBufferData[AcquiredImageIndex].bFirstUse)
254       Объявляет — FBackbufferImageData& Data = BackBufferData[AcquiredImageIndex];
255       Записывает в Data.bFirstUse значение false
257       Объявляет — VkClearColorValue ClearColor;
258       Вызывает FMemory::Memzero(ClearColor)
260       Объявляет — const VkImage BackbufferImage = Data.Texture->Image;
261       Объявляет — const VkImageSubresourceRange Range = FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT);
263       Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
264       Вызывает VulkanSetImageLayout(&CommandBuffer, BackbufferImage, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, Range)
265       Вызывает VulkanRHI::vkCmdClearColorImage(CommandBuffer.GetHandle(), BackbufferImage, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &ClearColor, 1, &Range)
266       Вызывает VulkanSetImageLayout(&CommandBuffer, BackbufferImage, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, Range)
269     Возвращает true
272 Возвращает false
```

<a id="sym-1600683"></a>

## FVulkanViewport::GetBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 275 · function

```
FTextureRHIRef FVulkanViewport::GetBackBuffer(FRHICommandListImmediate & RHICmdList)
```

AST · строки 275–295

```
277 Вызывает check(IsInRenderingThread())
280 Объявляет — FScopeLock LockSwapchain(&RecreatingSwapchain);
282 Если (SupportsStandardSwapchain() && GVulkanDelayAcquireImage != EDelayAcquireImageType::DelayAcquire)
284   Вызывает check(RHIBackBuffer)
286   Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& CmdList) { this->RHIBackBuffer->OnGetBackBufferImage(CmdList); })
291   Возвращает RHIBackBuffer.GetReference()
294 Возвращает RenderingBackBuffer.GetReference()
```

<a id="sym-1600684"></a>

## FVulkanViewport::GetBackBuffer::__anon3f4187c70402

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 287 · function

```
FVulkanViewport::GetBackBuffer::__anon3f4187c70402(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает this->RHIBackBuffer->OnGetBackBufferImage(CmdList)
```

<a id="sym-1600685"></a>

## FVulkanViewport::AdvanceBackBufferFrame

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 297 · function

```
void FVulkanViewport::AdvanceBackBufferFrame(FRHICommandListImmediate & RHICmdList,bool bPresent)
```

AST · строки 297–310

```
299 Вызывает check(IsInRenderingThread())
301 Если (SupportsStandardSwapchain() && GVulkanDelayAcquireImage != EDelayAcquireImageType::DelayAcquire && bPresent)
303   Вызывает check(RHIBackBuffer)
305   Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& CmdList) { this->RHIBackBuffer->OnAdvanceBackBufferFrame(CmdList); })
```

<a id="sym-1600686"></a>

## FVulkanViewport::AdvanceBackBufferFrame::__anon3f4187c70502

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 306 · function

```
FVulkanViewport::AdvanceBackBufferFrame::__anon3f4187c70502(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this]
307 Вызывает this->RHIBackBuffer->OnAdvanceBackBufferFrame(CmdList)
```

<a id="sym-1600687"></a>

## FVulkanViewport::WaitForFrameEventCompletion

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 312 · function

```
void FVulkanViewport::WaitForFrameEventCompletion()
```

AST · строки 312–327

```
314 Если (FVulkanPlatform::RequiresWaitingForFrameCompletionEvent())
316   Объявляет — static FCriticalSection CS;
317   Объявляет — FScopeLock ScopeLock(&CS);
318   Если (LastFrameSyncPoint.IsValid())
321     Если (!LastFrameSyncPoint->IsComplete())
323       Вызывает FVulkanDynamicRHI::Get().ProcessInterruptQueueUntil(LastFrameSyncPoint)
```

<a id="sym-1600688"></a>

## FVulkanViewport::IssueFrameEvent

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 329 · function

```
void FVulkanViewport::IssueFrameEvent()
```

AST · строки 329–337

```
331 Если (FVulkanPlatform::RequiresWaitingForFrameCompletionEvent())
333   Объявляет — FVulkanCommandListContext& ImmediateContext = Device.GetImmediateContext();
334   Записывает в LastFrameSyncPoint значение ImmediateContext.GetContextSyncPoint()
335   Вызывает ImmediateContext.FlushCommands()
```

<a id="sym-1600689"></a>

## FVulkanViewport::RecreateSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 341 · function

```
void FVulkanViewport::RecreateSwapchain(FVulkanCommandListContext & Context,FVulkanPlatformWindowContext & WindowContext)
```

AST · строки 341–353

```
344 Вызывает Context.FlushCommands(EVulkanFlushFlags::WaitForCompletion)
346 Объявляет — FScopeLock LockSwapchain(&RecreatingSwapchain);
348 Объявляет — FVulkanSwapChainRecreateInfo RecreateInfo = { VK_NULL_HANDLE, VK_NULL_HANDLE };
349 Вызывает DestroySwapchain(&RecreateInfo)
350 Вызывает CreateSwapchain(Context, &RecreateInfo, WindowContext)
351 Вызывает check(RecreateInfo.Surface == VK_NULL_HANDLE)
352 Вызывает check(RecreateInfo.SwapChain == VK_NULL_HANDLE)
```

<a id="sym-1600690"></a>

## FVulkanDynamicRHI::RHITick

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 355 · function

```
void FVulkanDynamicRHI::RHITick(float DeltaTime)
```

AST · строки 355–362

```
357 Вызывает check(IsInGameThread())
358 Перебор — for (FVulkanViewport* Viewport : Viewports)
360   Вызывает Viewport->CheckSwapChain()
```

<a id="sym-1600691"></a>

## FVulkanViewport::CheckSwapChain

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 364 · function

```
void FVulkanViewport::CheckSwapChain()
```

AST · строки 364–389

```
366 Вызывает check(IsInGameThread())
372 Объявляет — const bool bPlatformRequestsRecreate = FVulkanPlatform::TryConsumeSwapchainRecreateRequest(WindowHandle);
375 Объявляет — const bool bVsyncChanged = SwapChain && FPlatformAtomics::AtomicRead(&LockToVsync) != SwapChain->DoesLockToVsync();
378 Если (bPlatformRequestsRecreate || bVsyncChanged)
380   Объявляет — FVulkanPlatformWindowContext WindowContext(WindowHandle);
382   Вызывает ENQUEUE_RENDER_COMMAND(UpdateVsync)( [this, &WindowContext](FRHICommandListImmediate& RHICmdList) { RecreateSwapchainFromRT(RHICmdList, PixelFormat, WindowContext); })
387   Вызывает FlushRenderingCommands()
```

<a id="sym-1600692"></a>

## FVulkanViewport::CheckSwapChain::__anon3f4187c70602

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 384 · function

```
FVulkanViewport::CheckSwapChain::__anon3f4187c70602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [this, &WindowContext]
385 Вызывает RecreateSwapchainFromRT(RHICmdList, PixelFormat, WindowContext)
```

<a id="sym-1600693"></a>

## FVulkanViewport::Resize

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 391 · function

```
void FVulkanViewport::Resize(FRHICommandListImmediate & RHICmdList,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat,FVulkanPlatformWindowContext & WindowContext)
```

AST · строки 391–403

```
393 Вызывает check(IsInRenderingThread())
395 Вызывает RHICmdList.EnqueueLambda([this, InSizeX, InSizeY, bInIsFullscreen, PreferredPixelFormat](FRHICommandListBase& ExecutingCmdList) { SizeX = InSizeX; SizeY = InSizeY; bIsFullscreen = bInIsFullscreen; PixelFormat = PreferredPixelFormat; })
402 Вызывает RecreateSwapchainFromRT(RHICmdList, PreferredPixelFormat, WindowContext)
```

<a id="sym-1600694"></a>

## FVulkanViewport::Resize::__anon3f4187c70702

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 396 · function

```
FVulkanViewport::Resize::__anon3f4187c70702(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 396–401

```
395 Захват лямбды — [this, InSizeX, InSizeY, bInIsFullscreen, PreferredPixelFormat]
397 Записывает в SizeX значение InSizeX
398 Записывает в SizeY значение InSizeY
399 Записывает в bIsFullscreen значение bInIsFullscreen
400 Записывает в PixelFormat значение PreferredPixelFormat
```

<a id="sym-1600695"></a>

## FVulkanViewport::RecreateSwapchainFromRT

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 405 · function

```
void FVulkanViewport::RecreateSwapchainFromRT(FRHICommandListImmediate & RHICmdList,EPixelFormat PreferredPixelFormat,FVulkanPlatformWindowContext & WindowContext)
```

AST · строки 405–426

```
407 Вызывает check(IsInRenderingThread())
409 Вызывает RHICmdList.EnqueueLambda([this, PreferredPixelFormat, &WindowContext](FRHICommandListBase& ExecutingCmdList) { // Skip swapchain recreation if the window has been destroyed or is no longer valid. if (!FVulkanPlatform::IsWindowValid(WindowHandle)) { return; } FVulkanSwapChainRecreateInfo RecreateInfo = { VK_NULL_HANDLE, VK_NULL_HANDLE }; DestroySwapchain(&RecreateInfo); PixelFormat = PreferredPixelFormat; CreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), &RecreateInfo, WindowContext); check(RecreateInfo.Surface == VK_NULL_HANDLE); check(RecreateInfo.SwapChain == VK_NULL_HANDLE); })
425 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1600696"></a>

## FVulkanViewport::RecreateSwapchainFromRT::__anon3f4187c70802

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 410 · function

```
FVulkanViewport::RecreateSwapchainFromRT::__anon3f4187c70802(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 410–423

```
409 Захват лямбды — [this, PreferredPixelFormat, &WindowContext]
412 Если (!FVulkanPlatform::IsWindowValid(WindowHandle))
414   Завершает вызов без значения
417 Объявляет — FVulkanSwapChainRecreateInfo RecreateInfo = { VK_NULL_HANDLE, VK_NULL_HANDLE };
418 Вызывает DestroySwapchain(&RecreateInfo)
419 Записывает в PixelFormat значение PreferredPixelFormat
420 Вызывает CreateSwapchain(FVulkanCommandListContext::Get(ExecutingCmdList), &RecreateInfo, WindowContext)
421 Вызывает check(RecreateInfo.Surface == VK_NULL_HANDLE)
422 Вызывает check(RecreateInfo.SwapChain == VK_NULL_HANDLE)
```

<a id="sym-1600697"></a>

## FVulkanViewport::InitImages

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 428 · function

```
void FVulkanViewport::InitImages(TConstArrayView<VkImage> Images)
```

AST · строки 428–471

```
430 Объявляет — const FVulkanTextureViewDesc ViewDesc = { .ViewType = VK_IMAGE_VIEW_TYPE_2D, .AspectFlags = VK_IMAGE_ASPECT_COLOR_BIT, .UEFormat = PixelFormat, .Format = UEToVkTextureFormat(PixelFormat, false), .FirstMip = 0, .NumMips = 1, .ArraySliceIndex = 0, .NumArraySlices = 1 };
442 Вызывает BackBufferData.SetNum(Images.Num())
444 Цикл — for (int32 Index = 0; Index < Images.Num(); ++Index)
446   Объявляет — FBackbufferImageData& Data = BackBufferData[Index];
448   Записывает в Data.bFirstUse значение true
449   Если (!Data.RenderingDoneSemaphores.IsValid())
452     Записывает в Data.RenderingDoneSemaphores значение new FVulkanSemaphore(Device, EVulkanSemaphoreFlags::ExternallyWaited)
455   Объявляет — const VkSurfaceTransformFlagBitsKHR CachedSurfaceTransform = SwapChain->GetCachedSurfaceTransform();
456   Объявляет — const bool bSwapImageDimensions = (CachedSurfaceTransform == VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR || CachedSurfaceTransform == VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR);
457   Объявляет — const uint32 ImageSizeX = bSwapImageDimensions ? SizeY : SizeX;
458   Объявляет — const uint32 ImageSizeY = bSwapImageDimensions ? SizeX : SizeY;
459   Записывает в Data.Texture значение (FVulkanTexture*)FVulkanDynamicRHI::Get().RHICreateTexture2DFromResource(PixelFormat, ImageSizeX, ImageSizeY, 1, 1, Images[Index], ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::Presentable).GetReference()
461   Записывает в Data.TextureView значение MakeUnique<FVulkanView>(Device, ERHIDescriptorType::TextureSRV)
462   Вызывает Data.TextureView->CreateTextureView(Images[Index], ViewDesc)
464   Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
465     Если (Device.GetSetDebugName())
467       Вызывает VulkanRHI::SetDebugName(Device.GetSetDebugName(), Device.GetHandle(), Data.Texture->Image, "VulkanBackBuffer")
```

<a id="sym-1600698"></a>

## FVulkanViewport::CreateSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 473 · function

```
void FVulkanViewport::CreateSwapchain(FVulkanCommandListContext & Context,FVulkanSwapChainRecreateInfo * RecreateInfo,FVulkanPlatformWindowContext & WindowContext)
```

AST · строки 473–559

```
476 Записывает в RenderingBackBuffer значение nullptr
477 Записывает в RHIBackBuffer значение nullptr
479 Если (SupportsStandardSwapchain())
481   Вызывает check(SwapChain == nullptr)
483   Если (WindowContext.IsValid())
485     Объявляет — uint32 DesiredNumBackBuffers = NumRequestedSwapchainImages;
486     Объявляет — TArray<VkImage> Images;
487     Записывает в SwapChain значение FVulkanSwapChain::Create( FVulkanDynamicRHI::Get().Instance, Device, PixelFormat, SizeX, SizeY, bIsFullscreen, &DesiredNumBackBuffers, Images, LockToVsync, WindowContext, RecreateInfo )
497     Если (SwapChain)
499       Вызывает ensureMsgf(Images.Num() >= NumRequestedSwapchainImages, TEXT("SwapChain Images: Requested Count = %i images , actual count: %i , previous count: %i"), NumRequestedSwapchainImages, Images.Num(), BackBufferData.Num())
503       Вызывает InitImages(Images)
507   Записывает в RHIBackBuffer значение new FVulkanBackBuffer(Device, this, PixelFormat, SizeX, SizeY, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_ResolveTargetable)
509 Иначе
511   Записывает в PixelFormat значение GetPixelFormatForNonDefaultSwapchain()
514 Если (RecreateInfo != nullptr)
516   Если (RecreateInfo->SwapChain)
518     Вызывает FVulkanPlatform::DestroySwapchainKHR(Device.GetHandle(), RecreateInfo->SwapChain, VULKAN_CPU_ALLOCATOR)
519     Записывает в RecreateInfo->SwapChain значение VK_NULL_HANDLE
521   Если (RecreateInfo->Surface)
523     Вызывает FVulkanPlatform::DestroySurface(WindowContext.GetWindowId(), FVulkanDynamicRHI::Get().Instance, RecreateInfo->Surface)
524     Записывает в RecreateInfo->Surface значение VK_NULL_HANDLE
530 Объявляет — const uint32 BackBufferSizeX = RequiresRenderingBackBuffer() ? SizeX : 1;
531 Объявляет — const uint32 BackBufferSizeY = RequiresRenderingBackBuffer() ? SizeY : 1;
533 Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(GMaxRHIShaderPlatform);
535 Объявляет — const int kMultiViewCount = 2;
536 Объявляет — const FRHITextureCreateDesc CreateDesc = (Aspects.IsMobileMultiViewEnabled() ? FRHITextureCreateDesc::Create2DArray(TEXT("RenderingBackBufferArr"), BackBufferSizeX, BackBufferSizeY, kMultiViewCount, PixelFormat) : FRHITextureCreateDesc::Create2D(TEXT("RenderingBackBuffer"), BackBufferSizeX, BackBufferSizeY, PixelFormat)) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::ResolveTargetable) .SetInitialState(ERHIAccess::Present);
544 Записывает в RenderingBackBuffer значение FVulkanDynamicRHI::Get().CreateTextureInternal(CreateDesc, {})
546 Объявляет — FVulkanPipelineBarrier Barrier;
547 Вызывает Barrier.AddImageLayoutTransition(RenderingBackBuffer->Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT, 0, 1))
548 Вызывает Barrier.Execute(&Context.GetCommandBuffer())
550 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
551   Если (Device.GetSetDebugName())
553     Вызывает VulkanRHI::SetDebugName(Device.GetSetDebugName(), Device.GetHandle(), RenderingBackBuffer->Image, "RenderingBackBuffer")
558 Записывает в AcquiredImageIndex значение -1
```

<a id="sym-1600699"></a>

## FVulkanViewport::DestroySwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 561 · function

```
void FVulkanViewport::DestroySwapchain(FVulkanSwapChainRecreateInfo * RecreateInfo)
```

AST · строки 561–599

```
563 Вызывает Device.WaitUntilIdle()
568 Если (RHIBackBuffer)
570   Вызывает RHIBackBuffer->ReleaseAcquiredImage()
574 Если (SupportsStandardSwapchain() && SwapChain)
576   Цикл — for (int32 Index = 0; Index < BackBufferData.Num(); ++Index)
578     Объявляет — FBackbufferImageData& Data = BackBufferData[Index];
579     Если (Data.Texture.IsValid())
581       Вызывает Device.NotifyDeletedImage(Data.Texture->Image, true)
582       Записывает в Data.Texture значение nullptr
584     Записывает в Data.TextureView значение nullptr
587   Вызывает Device.GetDeferredDeletionQueue().ReleaseResources(true)
589   Вызывает SwapChain->Destroy(RecreateInfo)
590   Операция — delete SwapChain
591   Записывает в SwapChain значение nullptr
593   Вызывает Device.GetDeferredDeletionQueue().ReleaseResources(true)
595   Вызывает BackBufferData.Empty()
598 Записывает в AcquiredImageIndex значение -1
```

<a id="sym-1600700"></a>

## CopyImageToBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 601 · function

```
void CopyImageToBackBuffer(FVulkanCommandListContext & Context,FVulkanTexture & SrcSurface,FVulkanTexture & DstSurface,int32 SizeX,int32 SizeY,int32 WindowSizeX,int32 WindowSizeY,VkSurfaceTransformFlagBitsKHR CachedSurfaceTransform)
```

AST · строки 601–714

```
603 Объявляет — const bool bNeedsVulkanPreTransform = CachedSurfaceTransform != VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR;
605 Объявляет — FVulkanCommandBuffer* CmdBuffer = &Context.GetCommandBuffer();
606 Вызывает check(CmdBuffer->IsOutsideRenderPass())
608 Объявляет — const VkImageLayout SrcSurfaceLayout = bNeedsVulkanPreTransform ? VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL : VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;
609 Объявляет — const VkImageLayout DstSurfaceLayout = bNeedsVulkanPreTransform ? VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL : VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
612 Объявляет — FVulkanPipelineBarrier Barrier;
613 Вызывает Barrier.AddImageLayoutTransition(SrcSurface.Image, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, SrcSurfaceLayout, FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT, 0, 1))
614 Вызывает Barrier.AddImageLayoutTransition(DstSurface.Image, VK_IMAGE_LAYOUT_UNDEFINED, DstSurfaceLayout, FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT, 0, 1))
615 Вызывает Barrier.Execute(CmdBuffer)
618 Вызывает VulkanRHI::DebugHeavyWeightBarrier(CmdBuffer->GetHandle(), 32)
621 Если (bNeedsVulkanPreTransform)
623   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
625   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
626   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
627   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
629   Объявляет — TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> RHICmdList(&Context);
631   Вызывает RHICmdList.BeginRenderPass(FRHIRenderPassInfo(&DstSurface, ERenderTargetActions::DontLoad_Store), TEXT("SurfaceTransform"))
633   Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
634   Объявляет — TShaderMapRef<FImagePreTransformVS> VertexShader(ShaderMap);
635   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
637   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
638   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
639   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
640   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
641   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
642   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
644   Объявляет — FImagePreTransformVS::FParameters VSParameters;
645   Объявляет — FMatrix44f RenderPassTransformMatrix = FRotationMatrix44f(FRotator3f(0.0f, -180.0f * (FMath::Log2(static_cast<float>(CachedSurfaceTransform))) / 2, 0.0f));
646   Записывает в VSParameters.PreTransform.X значение RenderPassTransformMatrix.M[0][0]
647   Записывает в VSParameters.PreTransform.Y значение RenderPassTransformMatrix.M[0][1]
648   Записывает в VSParameters.PreTransform.Z значение RenderPassTransformMatrix.M[1][0]
649   Записывает в VSParameters.PreTransform.W значение RenderPassTransformMatrix.M[1][1]
651   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters)
652   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), &SrcSurface)
654   Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
656   Вызывает RHICmdList.EndRenderPass()
658 Иначе
660   Если (SizeX != WindowSizeX || SizeY != WindowSizeY)
662     Объявляет — VkImageBlit Region;
663     Вызывает FMemory::Memzero(Region)
664     Записывает в Region.srcOffsets[0].x значение 0
665     Записывает в Region.srcOffsets[0].y значение 0
666     Записывает в Region.srcOffsets[0].z значение 0
667     Записывает в Region.srcOffsets[1].x значение SizeX
668     Записывает в Region.srcOffsets[1].y значение SizeY
669     Записывает в Region.srcOffsets[1].z значение 1
670     Записывает в Region.srcSubresource.aspectMask значение VK_IMAGE_ASPECT_COLOR_BIT
671     Записывает в Region.srcSubresource.layerCount значение 1
672     Записывает в Region.dstOffsets[0].x значение 0
673     Записывает в Region.dstOffsets[0].y значение 0
674     Записывает в Region.dstOffsets[0].z значение 0
675     Записывает в Region.dstOffsets[1].x значение WindowSizeX
676     Записывает в Region.dstOffsets[1].y значение WindowSizeY
677     Записывает в Region.dstOffsets[1].z значение 1
678     Записывает в Region.dstSubresource.aspectMask значение VK_IMAGE_ASPECT_COLOR_BIT
679     Записывает в Region.dstSubresource.baseArrayLayer значение 0
680     Записывает в Region.dstSubresource.layerCount значение 1
681     Вызывает VulkanRHI::vkCmdBlitImage(CmdBuffer->GetHandle(), SrcSurface.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, DstSurface.Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &Region, VK_FILTER_LINEAR)
686   Иначе
688     Объявляет — VkImageCopy Region;
689     Вызывает FMemory::Memzero(Region)
690     Записывает в Region.extent.width значение SizeX
691     Записывает в Region.extent.height значение SizeY
692     Записывает в Region.extent.depth значение 1
693     Записывает в Region.srcSubresource.aspectMask значение VK_IMAGE_ASPECT_COLOR_BIT
695     Записывает в Region.srcSubresource.layerCount значение 1
697     Записывает в Region.dstSubresource.aspectMask значение VK_IMAGE_ASPECT_COLOR_BIT
699     Записывает в Region.dstSubresource.layerCount значение 1
701     Вызывает VulkanRHI::vkCmdCopyImage(CmdBuffer->GetHandle(), SrcSurface.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, DstSurface.Image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &Region)
709 Объявляет — FVulkanPipelineBarrier Barrier;
710 Вызывает Barrier.AddImageLayoutTransition(SrcSurface.Image, SrcSurfaceLayout, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT, 0, 1))
711 Вызывает Barrier.AddImageLayoutTransition(DstSurface.Image, DstSurfaceLayout, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT, 0, 1))
712 Вызывает Barrier.Execute(CmdBuffer)
```

<a id="sym-1600701"></a>

## FVulkanViewport::Present

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 716 · function

```
bool FVulkanViewport::Present(FVulkanCommandListContext & Context,const FRHIPresentArgs & InPresentArgs)
```

AST · строки 716–886

```
718 Вызывает check(Context.IsImmediate())
720 Ветка препроцессора — #if PLATFORM_ANDROID && USE_ANDROID_STANDALONE
721   Если (FVulkanPlatform::IsWaitingForWindowCreated())
723     Вызывает UE_LOGF(LogVulkanRHI, Log, "Present: skipping frame, waiting for WINDOW_CREATED")
724     Возвращает true
728 Если (!InPresentArgs.bPresent)
730   Возвращает false
733 Вызывает FPlatformAtomics::AtomicStore(&LockToVsync, InPresentArgs.bLockToVsync ? 1 : 0)
735 Если (PresentBeginLatencyCallback)
737   Вызывает PresentBeginLatencyCallback()
741 Если (SupportsStandardSwapchain())
743   Объявляет — bool bFailedToDelayAcquireBackbuffer = false;
745   Если (GVulkanDelayAcquireImage == EDelayAcquireImageType::DelayAcquire && RenderingBackBuffer)
747     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanAcquireBackBuffer)
749     Если (LIKELY(TryAcquireImageIndex(Context)))
751       Объявляет — const uint32 WindowSizeX = FMath::Min(SizeX, SwapChain->InternalWidth);
752       Объявляет — const uint32 WindowSizeY = FMath::Min(SizeY, SwapChain->InternalHeight);
754       Объявляет — FBackbufferImageData& Data = BackBufferData[AcquiredImageIndex];
755       Вызывает CopyImageToBackBuffer(Context, *RenderingBackBuffer.GetReference(), *Data.Texture.GetReference(), SizeX, SizeY, WindowSizeX, WindowSizeY, SwapChain->GetCachedSurfaceTransform())
757     Иначе
759       Записывает в bFailedToDelayAcquireBackbuffer значение true
762   Иначе
764     Если (AcquiredImageIndex != -1)
766       Объявляет — FBackbufferImageData& Data = BackBufferData[AcquiredImageIndex];
767       Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
768       Вызывает check(CommandBuffer.IsOutsideRenderPass())
769       Вызывает check(RHIBackBuffer != nullptr && RHIBackBuffer->Image == Data.Texture->Image)
770       Вызывает VulkanSetImageLayout(&CommandBuffer, Data.Texture->Image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, FVulkanPipelineBarrier::MakeSubresourceRange(VK_IMAGE_ASPECT_COLOR_BIT))
772     Иначе
775       Вызывает check(RHIBackBuffer != nullptr && RHIBackBuffer->Image == RenderingBackBuffer->Image)
779   Если (LIKELY(!bFailedToDelayAcquireBackbuffer))
781     Если (AcquiredImageIndex >= 0)
783       Вызывает Context.AddSignalSemaphore(BackBufferData[AcquiredImageIndex].RenderingDoneSemaphores)
786   Иначе
788     Если (FVulkanPlatformWindowContext::CanCreateSwapchainOnDemand())
791       Вызывает check(GVulkanDelayAcquireImage == EDelayAcquireImageType::DelayAcquire)
794       Если (!FVulkanPlatform::IsWindowValid(WindowHandle))
796         Возвращает true
799       Вызывает UE_LOGF(LogVulkanRHI, Log, "AcquireNextImage() failed due to the outdated swapchain, not even attempting to present.")
801       Объявляет — FVulkanPlatformWindowContext WindowContext(GetWindowHandle());
802       Вызывает RecreateSwapchain(Context, WindowContext)
805       Вызывает Context.FlushCommands(EVulkanFlushFlags::WaitForCompletion)
809     Возвращает (int32)FVulkanSwapChain::EStatus::Healthy
813 Объявляет — const bool bHasCustomPresent = IsValidRef(CustomPresent);
815 Если (bHasCustomPresent)
821   Вызывает Context.InsertEndFrameDebugLabel()
825 Вызывает Context.FlushCommands(EVulkanFlushFlags::WaitForSubmission)
828 Объявляет — int32 SyncInterval = 0;
829 Объявляет — bool bNeedNativePresent = true;
831 Если (bHasCustomPresent)
833   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanCustomPresentTime)
834   Записывает в bNeedNativePresent значение CustomPresent->Present(this, Context, SyncInterval)
837 Объявляет — bool bResult = false;
838 Если (bNeedNativePresent && (!SupportsStandardSwapchain() || GVulkanDelayAcquireImage == EDelayAcquireImageType::DelayAcquire || RHIBackBuffer != nullptr))
842   Если (!FVulkanPlatform::IsWindowValid(WindowHandle))
844     Записывает в AcquiredImageIndex значение -1
845     Если (SwapChain)
847       Вызывает SwapChain->ResetCurrentImageIndex()
849     Возвращает false
852   Если (SupportsStandardSwapchain() && !DoCheckedSwapChainJob(Context))
854     Вызывает UE_LOGF(LogVulkanRHI, Error, "Swapchain present failed!")
855     Записывает в bResult значение false
857   Иначе
859     Записывает в bResult значение true
862   Если (bHasCustomPresent)
864     Вызывает CustomPresent->PostPresent()
868 Если (PresentEndLatencyCallback)
870   Вызывает PresentEndLatencyCallback()
873 Если (FVulkanPlatform::RequiresWaitingForFrameCompletionEvent() && !bHasCustomPresent)
876   Вызывает WaitForFrameEventCompletion()
877   Вызывает IssueFrameEvent()
880 Записывает в AcquiredImageIndex значение -1
882 Операция — ++PresentCount
883 Операция — ++GVulkanRHI->TotalPresentCount
885 Возвращает bResult
```

<a id="sym-1600702"></a>

## FVulkanViewport::SupportsStandardSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 888 · function

```
bool FVulkanViewport::SupportsStandardSwapchain()
```

AST · строки 888–891

```
890 Возвращает !FVulkanDynamicRHI::Get().bIsStandaloneStereoDevice
```

<a id="sym-1600703"></a>

## FVulkanViewport::RequiresRenderingBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 893 · function

```
bool FVulkanViewport::RequiresRenderingBackBuffer()
```

AST · строки 893–896

```
895 Возвращает !FVulkanDynamicRHI::Get().bIsStandaloneStereoDevice
```

<a id="sym-1600704"></a>

## FVulkanViewport::GetPixelFormatForNonDefaultSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 898 · function

```
EPixelFormat FVulkanViewport::GetPixelFormatForNonDefaultSwapchain()
```

AST · строки 898–909

```
900 Если (FVulkanDynamicRHI::Get().bIsStandaloneStereoDevice)
902   Возвращает PF_R8G8B8A8
904 Иначе
906   Вызывает checkf(0, TEXT("Platform Requires Standard Swapchain!"))
907   Возвращает PF_Unknown
```

<a id="sym-1600705"></a>

## FVulkanViewport::OnSystemResolutionChanged

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 911 · function

```
void FVulkanViewport::OnSystemResolutionChanged(uint32 ResX,uint32 ResY)
```

AST · строки 911–933

```
913 Объявляет — EDeviceScreenOrientation CurrentOrientation = FPlatformMisc::GetDeviceOrientation();
917 Если ((CachedOrientation == EDeviceScreenOrientation::Portrait && CurrentOrientation == EDeviceScreenOrientation::PortraitUpsideDown) || (CachedOrientation == EDeviceScreenOrientation::PortraitUpsideDown && CurrentOrientation == EDeviceScreenOrientation::Portrait) || (CachedOrientation == EDeviceScreenOrientation::LandscapeRight && CurrentOrientation == EDeviceScreenOrientation::LandscapeLeft) || (CachedOrientation == EDeviceScreenOrientation::LandscapeLeft && CurrentOrientation == EDeviceScreenOrientation::LandscapeRight))
922   Вызывает check(IsInGameThread())
923   Объявляет — FVulkanPlatformWindowContext WindowContext(GetWindowHandle());
925   Вызывает ENQUEUE_RENDER_COMMAND(RecreateSwapchain)( [this,&WindowContext](FRHICommandListImmediate& RHICmdList) { RecreateSwapchainFromRT(RHICmdList, WindowContext); })
930   Вызывает FlushRenderingCommands()
932 Записывает в CachedOrientation значение CurrentOrientation
```

<a id="sym-1600706"></a>

## FVulkanViewport::OnSystemResolutionChanged::__anon3f4187c70902

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 927 · function

```
FVulkanViewport::OnSystemResolutionChanged::__anon3f4187c70902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — [this,&WindowContext]
928 Вызывает RecreateSwapchainFromRT(RHICmdList, WindowContext)
```

<a id="sym-1600707"></a>

## FVulkanDynamicRHI::RHICreateViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 938 · function

```
FViewportRHIRef FVulkanDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 938–942

```
940 Вызывает check(IsInGameThread())
941 Возвращает new FVulkanViewport(*Device, WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1600708"></a>

## FVulkanDynamicRHI::RHIResizeViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 944 · function

```
void FVulkanDynamicRHI::RHIResizeViewport(FRHIViewport * ViewportRHI,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 944–960

```
946 Вызывает check(IsInGameThread())
947 Объявляет — FVulkanViewport* Viewport = ResourceCast(ViewportRHI);
949 Если (Viewport->GetSizeXY() != FIntPoint(SizeX, SizeY) || Viewport->IsFullscreen() != bIsFullscreen || Viewport->PixelFormat != PixelFormat)
951   Объявляет — FVulkanPlatformWindowContext WindowContext(Viewport->WindowHandle);
953   Вызывает ENQUEUE_RENDER_COMMAND(ResizeViewport)( [Viewport, SizeX, SizeY, bIsFullscreen, PixelFormat, &WindowContext](FRHICommandListImmediate& RHICmdList) { Viewport->Resize(RHICmdList, SizeX, SizeY, bIsFullscreen, PixelFormat, WindowContext); })
958   Вызывает FlushRenderingCommands()
```

<a id="sym-1600709"></a>

## FVulkanDynamicRHI::RHIResizeViewport::__anon3f4187c70a02

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 955 · function

```
FVulkanDynamicRHI::RHIResizeViewport::__anon3f4187c70a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 955–957

```
954 Захват лямбды — [Viewport, SizeX, SizeY, bIsFullscreen, PixelFormat, &WindowContext]
956 Вызывает Viewport->Resize(RHICmdList, SizeX, SizeY, bIsFullscreen, PixelFormat, WindowContext)
```

<a id="sym-1600710"></a>

## FVulkanDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 962 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * ViewportRHI)
```

AST · строки 962–970

```
964 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
966 Вызывает check(ViewportRHI)
967 Объявляет — FVulkanViewport* Viewport = ResourceCast(ViewportRHI);
969 Возвращает Viewport->GetBackBuffer(RHICmdList)
```

<a id="sym-1600711"></a>

## FVulkanCommandListContext::RHISetViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 972 · function

```
void FVulkanCommandListContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

Передаёт управление PendingGfxState->SetViewport с аргументами MinX, MinY, MinZ, MaxX, MaxY, MaxZ. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает PendingGfxState->SetViewport(MinX, MinY, MinZ, MaxX, MaxY, MaxZ)
```

<a id="sym-1600712"></a>

## FVulkanCommandListContext::RHISetStereoViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 977 · function

```
void FVulkanCommandListContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 977–996

```
979 Объявляет — TStaticArray<VkViewport, 2> Viewports;
981 Записывает в Viewports[0].x значение FMath::FloorToInt(LeftMinX)
982 Записывает в Viewports[0].y значение FMath::FloorToInt(LeftMinY)
983 Записывает в Viewports[0].width значение FMath::CeilToInt(LeftMaxX - LeftMinX)
984 Записывает в Viewports[0].height значение FMath::CeilToInt(LeftMaxY - LeftMinY)
985 Записывает в Viewports[0].minDepth значение MinZ
986 Записывает в Viewports[0].maxDepth значение MaxZ
988 Записывает в Viewports[1].x значение FMath::FloorToInt(RightMinX)
989 Записывает в Viewports[1].y значение FMath::FloorToInt(RightMinY)
990 Записывает в Viewports[1].width значение FMath::CeilToInt(RightMaxX - RightMinX)
991 Записывает в Viewports[1].height значение FMath::CeilToInt(RightMaxY - RightMinY)
992 Записывает в Viewports[1].minDepth значение MinZ
993 Записывает в Viewports[1].maxDepth значение MaxZ
995 Вызывает PendingGfxState->SetMultiViewport(Viewports)
```

<a id="sym-1600713"></a>

## FVulkanCommandListContext::RHISetMultipleViewports

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 998 · function

```
void FVulkanCommandListContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

Передаёт управление VULKAN_SIGNAL_UNIMPLEMENTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 998–1001

```
1000 Вызывает VULKAN_SIGNAL_UNIMPLEMENTED()
```

<a id="sym-1600714"></a>

## FVulkanCommandListContext::RHISetScissorRect

Source/Runtime/VulkanRHI/Private/VulkanViewport.cpp, строка 1003 · function

```
void FVulkanCommandListContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

Передаёт управление PendingGfxState->SetScissor с аргументами bEnable, MinX, MinY, MaxX, MaxY. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает PendingGfxState->SetScissor(bEnable, MinX, MinY, MaxX, MaxY)
```

<a id="sym-1600715"></a>

## FVulkanBackBuffer::FVulkanBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 26 · prototype

```
FVulkanBackBuffer::FVulkanBackBuffer(FVulkanDevice & Device,FVulkanViewport * InViewport,EPixelFormat Format,uint32 SizeX,uint32 SizeY,ETextureCreateFlags UEFlags)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600669)

<a id="sym-1600716"></a>

## FVulkanBackBuffer::~FVulkanBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 27 · prototype

```
FVulkanBackBuffer::~FVulkanBackBuffer()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600675)

<a id="sym-1600717"></a>

## FVulkanBackBuffer::OnGetBackBufferImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 29 · prototype

```
void FVulkanBackBuffer::OnGetBackBufferImage(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600672)

<a id="sym-1600718"></a>

## FVulkanBackBuffer::OnAdvanceBackBufferFrame

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 30 · prototype

```
void FVulkanBackBuffer::OnAdvanceBackBufferFrame(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600673)

<a id="sym-1600719"></a>

## FVulkanBackBuffer::ReleaseViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 32 · prototype

```
void FVulkanBackBuffer::ReleaseViewport()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600671)

<a id="sym-1600720"></a>

## FVulkanBackBuffer::ReleaseAcquiredImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 33 · prototype

```
void FVulkanBackBuffer::ReleaseAcquiredImage()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600670)

<a id="sym-1600721"></a>

## FVulkanBackBuffer::AcquireBackBufferImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 36 · prototype

```
void FVulkanBackBuffer::AcquireBackBufferImage(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600674)

<a id="sym-1600722"></a>

## FVulkanViewport::FVulkanViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 46 · prototype

```
FVulkanViewport::FVulkanViewport(FVulkanDevice & InDevice,void * InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InPreferredPixelFormat)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600676)

<a id="sym-1600723"></a>

## FVulkanViewport::~FVulkanViewport

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 47 · prototype

```
FVulkanViewport::~FVulkanViewport()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600679)

<a id="sym-1600724"></a>

## FVulkanViewport::GetBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 49 · prototype

```
FTextureRHIRef FVulkanViewport::GetBackBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600683)

<a id="sym-1600725"></a>

## FVulkanViewport::AdvanceBackBufferFrame

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 50 · prototype

```
void FVulkanViewport::AdvanceBackBufferFrame(FRHICommandListImmediate & RHICmdList,bool bPresent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600685)

<a id="sym-1600726"></a>

## FVulkanViewport::WaitForFrameEventCompletion

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 52 · prototype

```
void FVulkanViewport::WaitForFrameEventCompletion()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600687)

<a id="sym-1600727"></a>

## FVulkanViewport::IssueFrameEvent

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 54 · prototype

```
void FVulkanViewport::IssueFrameEvent()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600688)

<a id="sym-1600728"></a>

## FVulkanViewport::GetSizeXY

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 56 · function

```
FIntPoint FVulkanViewport::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами SizeX, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FIntPoint(SizeX, SizeY)
```

<a id="sym-1600729"></a>

## FVulkanViewport::SetCustomPresent

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 61 · function

```
void FVulkanViewport::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

Выполняет присваивание CustomPresent из InCustomPresent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в CustomPresent значение InCustomPresent
```

<a id="sym-1600730"></a>

## FVulkanViewport::GetCustomPresent

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 66 · function

```
FRHICustomPresent * FVulkanViewport::GetCustomPresent() const
```

AST · строки 66–69

```
68 Возвращает CustomPresent
```

<a id="sym-1600731"></a>

## FVulkanViewport::CheckSwapChain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 71 · prototype

```
void FVulkanViewport::CheckSwapChain()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600691)

<a id="sym-1600732"></a>

## FVulkanViewport::Present

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 73 · prototype

```
bool FVulkanViewport::Present(FVulkanCommandListContext & Context,const FRHIPresentArgs & InPresentArgs)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600701)

<a id="sym-1600733"></a>

## FVulkanViewport::GetPresentCount

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 75 · function

```
uint32 FVulkanViewport::GetPresentCount() const
```

AST · строки 75–78

```
77 Возвращает PresentCount
```

<a id="sym-1600734"></a>

## FVulkanViewport::IsFullscreen

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 80 · function

```
bool FVulkanViewport::IsFullscreen() const
```

AST · строки 80–83

```
82 Возвращает bIsFullscreen
```

<a id="sym-1600735"></a>

## FVulkanViewport::GetBackBufferImageCount

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 85 · function

```
uint32 FVulkanViewport::GetBackBufferImageCount()
```

AST · строки 85–88

```
87 Возвращает (uint32)BackBufferData.Num()
```

<a id="sym-1600736"></a>

## FVulkanViewport::GetBackBufferImage

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 90 · function

```
VkImage FVulkanViewport::GetBackBufferImage(uint32 Index)
```

AST · строки 90–100

```
92 Если (BackBufferData.Num() > 0)
94   Возвращает BackBufferData[Index].Texture->Image
96 Иначе
98   Возвращает VK_NULL_HANDLE
```

<a id="sym-1600737"></a>

## FVulkanViewport::GetSwapChain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 102 · function

```
FVulkanSwapChain * FVulkanViewport::GetSwapChain()
```

AST · строки 102–105

```
104 Возвращает SwapChain
```

<a id="sym-1600738"></a>

## FVulkanViewport::GetWindowHandle

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 107 · function

```
void * FVulkanViewport::GetWindowHandle()
```

AST · строки 107–107

```
107 Возвращает WindowHandle
```

<a id="sym-1600739"></a>

## FVulkanViewport::DestroySwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 109 · prototype

```
void FVulkanViewport::DestroySwapchain(struct FVulkanSwapChainRecreateInfo * RecreateInfo)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600699)

<a id="sym-1600740"></a>

## FVulkanViewport::RecreateSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 110 · prototype

```
void FVulkanViewport::RecreateSwapchain(FVulkanCommandListContext & Context,FVulkanPlatformWindowContext & WindowContext)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600689)

<a id="sym-1600741"></a>

## FVulkanViewport::OnSystemResolutionChanged

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 150 · prototype

```
void FVulkanViewport::OnSystemResolutionChanged(uint32 ResX,uint32 ResY)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600705)

<a id="sym-1600742"></a>

## FVulkanViewport::CreateSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 152 · prototype

```
void FVulkanViewport::CreateSwapchain(FVulkanCommandListContext & Context,struct FVulkanSwapChainRecreateInfo * RecreateInfo,FVulkanPlatformWindowContext & WindowContext)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600698)

<a id="sym-1600743"></a>

## FVulkanViewport::TryAcquireImageIndex

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 153 · prototype

```
bool FVulkanViewport::TryAcquireImageIndex(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600682)

<a id="sym-1600744"></a>

## FVulkanViewport::InitImages

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 154 · prototype

```
void FVulkanViewport::InitImages(TConstArrayView<VkImage> Images)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600697)

<a id="sym-1600745"></a>

## FVulkanViewport::RecreateSwapchainFromRT

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 156 · prototype

```
void FVulkanViewport::RecreateSwapchainFromRT(FRHICommandListImmediate & RHICmdList,EPixelFormat PreferredPixelFormat,FVulkanPlatformWindowContext & WindowContext)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600695)

<a id="sym-1600746"></a>

## FVulkanViewport::RecreateSwapchainFromRT

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 157 · function

```
void FVulkanViewport::RecreateSwapchainFromRT(FRHICommandListImmediate & RHICmdList,FVulkanPlatformWindowContext & WindowContext)
```

Передаёт управление RecreateSwapchainFromRT с аргументами RHICmdList, PixelFormat, WindowContext. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает RecreateSwapchainFromRT(RHICmdList, PixelFormat, WindowContext)
```

<a id="sym-1600747"></a>

## FVulkanViewport::Resize

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 161 · prototype

```
void FVulkanViewport::Resize(FRHICommandListImmediate & RHICmdList,uint32 InSizeX,uint32 InSizeY,bool bIsFullscreen,EPixelFormat PreferredPixelFormat,FVulkanPlatformWindowContext & WindowContext)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600693)

<a id="sym-1600748"></a>

## FVulkanViewport::DoCheckedSwapChainJob

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 163 · prototype

```
bool FVulkanViewport::DoCheckedSwapChainJob(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600680)

<a id="sym-1600749"></a>

## FVulkanViewport::SupportsStandardSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 164 · prototype

```
bool FVulkanViewport::SupportsStandardSwapchain()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600702)

<a id="sym-1600750"></a>

## FVulkanViewport::RequiresRenderingBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 165 · prototype

```
bool FVulkanViewport::RequiresRenderingBackBuffer()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600703)

<a id="sym-1600751"></a>

## FVulkanViewport::GetPixelFormatForNonDefaultSwapchain

Source/Runtime/VulkanRHI/Private/VulkanViewport.h, строка 166 · prototype

```
EPixelFormat FVulkanViewport::GetPixelFormatForNonDefaultSwapchain()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600704)

<a id="sym-1600752"></a>

## ENUM_VK_ENTRYPOINTS_ALL

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.cpp, строка 27 · function

```
ENUM_VK_ENTRYPOINTS_ALL(DEFINE_VK_ENTRYPOINTS)
```

Границы Ctags · строки 27–95

```
34 Если (bAttemptedLoad)
36   Возвращает (GVulkanDLLModule != nullptr)
38 Записывает в bAttemptedLoad значение true
40 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
41   Объявляет — const FString VulkanSDK = FPlatformMisc::GetEnvironmentVariable(TEXT("VULKAN_SDK"));
42   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Found VULKAN_SDK=%ls", *VulkanSDK)
43   Объявляет — const bool bHasVulkanSDK = !VulkanSDK.IsEmpty();
44   Вызывает UE_LOGF(LogVulkanRHI, Display, "Registering provided Vulkan validation layers")
50   Объявляет — FString VarToUse = (bHasVulkanSDK) ? TEXT("VK_ADD_LAYER_PATH") : TEXT("VK_LAYER_PATH");
51   Объявляет — FString PreviousEnvVar = FPlatformMisc::GetEnvironmentVariable(*VarToUse);
52   Объявляет — FString UELayerPath = FPaths::EngineDir();
53   Вызывает UELayerPath.Append(TEXT("Binaries/ThirdParty/Vulkan/Win64"))
55   Если (!PreviousEnvVar.IsEmpty())
57     Вызывает PreviousEnvVar.Append(TEXT(";"))
60   Вызывает PreviousEnvVar.Append(*UELayerPath)
61   Вызывает FPlatformMisc::SetEnvironmentVar(*VarToUse, *PreviousEnvVar)
62   Вызывает UE_LOGF(LogVulkanRHI, Display, "Updated %ls=%ls", *VarToUse, *PreviousEnvVar)
66 Записывает в GVulkanDLLModule значение ::LoadLibraryW(TEXT("vulkan-1.dll"))
68 Если (GVulkanDLLModule)
70   Операция — #define GET_VK_ENTRYPOINTS(Type,Func) VulkanDynamicAPI::Func = (Type)FPlatformProcess::GetDllExport(GVulkanDLLModule, L""#Func);
71   Вызывает ENUM_VK_ENTRYPOINTS_BASE(GET_VK_ENTRYPOINTS)
73   Объявляет — bool bFoundAllEntryPoints = true;
74   Вызывает ENUM_VK_ENTRYPOINTS_BASE(CHECK_VK_ENTRYPOINTS)
75   Если (!bFoundAllEntryPoints)
77     Вызывает FreeVulkanLibrary()
78     Возвращает false
81   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_BASE(GET_VK_ENTRYPOINTS)
82   Ветка препроцессора — #if UE_BUILD_DEBUG
83     Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_BASE(CHECK_VK_ENTRYPOINTS)
86   Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_BASE(GET_VK_ENTRYPOINTS)
87   Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_BASE(CHECK_VK_ENTRYPOINTS)
89   Операция — #undef GET_VK_ENTRYPOINTS
91   Возвращает true
94 Возвращает false
```

<a id="sym-1600753"></a>

## FVulkanWindowsPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.cpp, строка 97 · function

```
bool FVulkanWindowsPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

AST · строки 97–146

```
99 Если (!GVulkanDLLModule)
101   Возвращает false
104 Записывает в GGetInstanceProcAddr значение (PFN_vkGetInstanceProcAddr)FPlatformProcess::GetDllExport(GVulkanDLLModule, TEXT("vkGetInstanceProcAddr"))
106 Если (!GGetInstanceProcAddr)
108   Возвращает false
111 Объявляет — bool bFoundAllEntryPoints = true;
112 Операция — #define CHECK_VK_ENTRYPOINTS(Type,Func) if (VulkanDynamicAPI::Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
115 Операция — #define GETINSTANCE_VK_ENTRYPOINTS(Type, Func) VulkanDynamicAPI::Func = (Type)VulkanDynamicAPI::vkGetInstanceProcAddr(inInstance, #Func);
116 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
117 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(CHECK_VK_ENTRYPOINTS)
118 Вызывает ENUM_VK_ENTRYPOINTS_SURFACE_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
119 Вызывает ENUM_VK_ENTRYPOINTS_SURFACE_INSTANCE(CHECK_VK_ENTRYPOINTS)
120 Если (!bFoundAllEntryPoints)
122   Вызывает FreeVulkanLibrary()
123   Возвращает false
126 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
127 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_PLATFORM_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
128 Ветка препроцессора — #if UE_BUILD_DEBUG
129   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(CHECK_VK_ENTRYPOINTS)
130   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_PLATFORM_INSTANCE(CHECK_VK_ENTRYPOINTS)
133 Объявляет — const bool bFoundRayTracingEntries = FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions(inInstance);
134 Если (!bFoundRayTracingEntries)
136   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Vulkan RHI ray tracing is enabled, but failed to load instance functions.")
139 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
140 Вызывает ENUM_VK_ENTRYPOINTS_PLATFORM_INSTANCE(CHECK_VK_ENTRYPOINTS)
142 Операция — #undef GETINSTANCE_VK_ENTRYPOINTS
143 Операция — #undef CHECK_VK_ENTRYPOINTS
145 Возвращает true
```

<a id="sym-1600754"></a>

## FVulkanWindowsPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.cpp, строка 149 · function

```
PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS void FVulkanWindowsPlatform::FreeVulkanLibrary()
```

AST · строки 149–157

```
151 Если (GVulkanDLLModule != nullptr)
153   Вызывает ::FreeLibrary(GVulkanDLLModule)
154   Записывает в GVulkanDLLModule значение nullptr
156 Записывает в bAttemptedLoad значение false
```

<a id="sym-1600755"></a>

## FVulkanWindowsPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.cpp, строка 161 · function

```
void FVulkanWindowsPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

AST · строки 161–165

```
163 Вызывает OutExtensions.Add(MakeUnique<FVulkanInstanceExtension>(VK_KHR_WIN32_SURFACE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
164 Вызывает OutExtensions.Add(MakeUnique<FVulkanInstanceExtension>(VK_KHR_GET_SURFACE_CAPABILITIES_2_EXTENSION_NAME, VULKAN_SUPPORTS_FULLSCREEN_EXCLUSIVE, VULKAN_EXTENSION_NOT_PROMOTED))
```

<a id="sym-1600756"></a>

## FVulkanWindowsPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.cpp, строка 168 · function

```
void FVulkanWindowsPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

AST · строки 168–175

```
170 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_EXT_FULL_SCREEN_EXCLUSIVE_EXTENSION_NAME, VULKAN_SUPPORTS_FULLSCREEN_EXCLUSIVE, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasEXTFullscreenExclusive)))
173 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_KHR_EXTERNAL_SEMAPHORE_WIN32_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
174 Вызывает OutExtensions.Add(MakeUnique<FVulkanDeviceExtension>(Device, VK_KHR_EXTERNAL_MEMORY_WIN32_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
```

<a id="sym-1600757"></a>

## FVulkanWindowsPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.cpp, строка 177 · function

```
void FVulkanWindowsPlatform::CreateSurface(FVulkanPlatformWindowContext & WindowContext,VkInstance Instance,VkSurfaceKHR * OutSurface)
```

AST · строки 177–184

```
179 Объявляет — VkWin32SurfaceCreateInfoKHR SurfaceCreateInfo;
180 Вызывает ZeroVulkanStruct(SurfaceCreateInfo, VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR)
181 Записывает в SurfaceCreateInfo.hinstance значение GetModuleHandle(nullptr)
182 Записывает в SurfaceCreateInfo.hwnd значение (HWND)WindowContext.GetWindowHandle()
183 Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkCreateWin32SurfaceKHR(Instance, &SurfaceCreateInfo, VULKAN_CPU_ALLOCATOR, OutSurface))
```

<a id="sym-1600758"></a>

## FVulkanWindowsPlatform::LoadVulkanLibrary

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 47 · prototype

```
bool FVulkanWindowsPlatform::LoadVulkanLibrary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1600759"></a>

## FVulkanWindowsPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 48 · prototype

```
bool FVulkanWindowsPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600753)

<a id="sym-1600760"></a>

## FVulkanWindowsPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 49 · prototype

```
void FVulkanWindowsPlatform::FreeVulkanLibrary()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122](symbols-1601.md#sym-1600753)

<a id="sym-1600761"></a>

## FVulkanWindowsPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 51 · prototype

```
void FVulkanWindowsPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600755)

<a id="sym-1600762"></a>

## FVulkanWindowsPlatform::GetInstanceLayers

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 52 · function

```
void FVulkanWindowsPlatform::GetInstanceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1600763"></a>

## FVulkanWindowsPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 53 · prototype

```
void FVulkanWindowsPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600756)

<a id="sym-1600764"></a>

## FVulkanWindowsPlatform::GetDeviceLayers

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 54 · function

```
void FVulkanWindowsPlatform::GetDeviceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1600765"></a>

## FVulkanWindowsPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 56 · prototype

```
void FVulkanWindowsPlatform::CreateSurface(FVulkanPlatformWindowContext & WindowContext,VkInstance Instance,VkSurfaceKHR * OutSurface)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600757)

<a id="sym-1600766"></a>

## FVulkanWindowsPlatform::GetTimeDomain

Source/Runtime/VulkanRHI/Private/Windows/VulkanWindowsPlatform.h, строка 58 · function

```
VkTimeDomainKHR FVulkanWindowsPlatform::GetTimeDomain()
```

AST · строки 58–58

```
58 Возвращает VK_TIME_DOMAIN_QUERY_PERFORMANCE_COUNTER_KHR
```

<a id="sym-1600767"></a>

## FVulkanRHIExternalDeviceExtensionBase::FVulkanRHIExternalDeviceExtensionBase

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 60 · function

```
FVulkanRHIExternalDeviceExtensionBase::FVulkanRHIExternalDeviceExtensionBase(const ANSICHAR * InExtensionName)
```

AST · строки 60–60

```
60 Инициализирует — : ExtensionName(InExtensionName)
60 Пустое тело функции.
```

<a id="sym-1600768"></a>

## FVulkanRHIExternalDeviceExtensionBase::~FVulkanRHIExternalDeviceExtensionBase

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 61 · function

```
FVulkanRHIExternalDeviceExtensionBase::~FVulkanRHIExternalDeviceExtensionBase()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1600769"></a>

## FVulkanRHIExternalDeviceExtensionBase::GetFeaturesStruct

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 64 · function

```
VkBaseOutStructure * FVulkanRHIExternalDeviceExtensionBase::GetFeaturesStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–64

```
64 Возвращает nullptr
```

<a id="sym-1600770"></a>

## FVulkanRHIExternalDeviceExtensionBase::FeaturesCallback

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 67 · function

```
bool FVulkanRHIExternalDeviceExtensionBase::FeaturesCallback()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1600771"></a>

## FVulkanRHIExternalDeviceExtensionBase::GetPropertiesStruct

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 70 · function

```
VkBaseOutStructure * FVulkanRHIExternalDeviceExtensionBase::GetPropertiesStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–70

```
70 Возвращает nullptr
```

<a id="sym-1600772"></a>

## FVulkanRHIExternalDeviceExtensionBase::PropertiesCallback

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 73 · function

```
bool FVulkanRHIExternalDeviceExtensionBase::PropertiesCallback()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-1600773"></a>

## FVulkanRHIExternalDeviceExtensionBase::DuplicateCallback

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 76 · function

```
void FVulkanRHIExternalDeviceExtensionBase::DuplicateCallback()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1600774"></a>

## IVulkanMemoryAllocator::~IVulkanMemoryAllocator

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 94 · function

```
IVulkanMemoryAllocator::~IVulkanMemoryAllocator()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1600775"></a>

## IVulkanMemoryAllocator::AllocateImageMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 96 · prototype

```
VkResult IVulkanMemoryAllocator::AllocateImageMemory(VkImage Image,VkMemoryPropertyFlags Flags,bool bForceDedicatedAllocation,AllocHandle * OutAllocHandle)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600776"></a>

## IVulkanMemoryAllocator::AllocateBufferMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 97 · prototype

```
VkResult IVulkanMemoryAllocator::AllocateBufferMemory(VkBuffer Buffer,VkMemoryPropertyFlags Flags,bool bForceDedicatedAllocation,AllocHandle * OutAllocHandle)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600777"></a>

## IVulkanMemoryAllocator::FreeMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 98 · prototype

```
void IVulkanMemoryAllocator::FreeMemory(const AllocHandle &)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600778"></a>

## IVulkanMemoryAllocator::GetAllocInfo

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 99 · prototype

```
FVulkanRHIAllocationInfo IVulkanMemoryAllocator::GetAllocInfo(const AllocHandle &)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600779"></a>

## IVulkanMemoryAllocator::MapMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 101 · prototype

```
void * IVulkanMemoryAllocator::MapMemory(const AllocHandle &)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600780"></a>

## IVulkanMemoryAllocator::UnmapMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 102 · prototype

```
void IVulkanMemoryAllocator::UnmapMemory(const AllocHandle &)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600781"></a>

## IVulkanMemoryAllocator::FlushMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 104 · prototype

```
void IVulkanMemoryAllocator::FlushMemory(const AllocHandle &,VkDeviceSize Offset,VkDeviceSize Size)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600782"></a>

## IVulkanMemoryAllocator::InvalidateMemory

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 105 · prototype

```
void IVulkanMemoryAllocator::InvalidateMemory(const AllocHandle &,VkDeviceSize Offset,VkDeviceSize Size)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600783"></a>

## IVulkanMemoryAllocator::GetMemoryStats

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 107 · prototype

```
FRHIMemoryStats IVulkanMemoryAllocator::GetMemoryStats()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600784"></a>

## IVulkanDynamicRHI::GetInterfaceType

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 112 · function

```
ERHIInterfaceType IVulkanDynamicRHI::GetInterfaceType() const
```

AST · строки 112–112

```
112 Возвращает ERHIInterfaceType::Vulkan
```

<a id="sym-1600785"></a>

## IVulkanDynamicRHI::RHIGetVulkanVersion

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 114 · prototype

```
uint32 IVulkanDynamicRHI::RHIGetVulkanVersion() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600786"></a>

## IVulkanDynamicRHI::RHIGetVkInstance

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 115 · prototype

```
VkInstance IVulkanDynamicRHI::RHIGetVkInstance() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600787"></a>

## IVulkanDynamicRHI::RHIGetVkDevice

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 116 · prototype

```
VkDevice IVulkanDynamicRHI::RHIGetVkDevice() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600788"></a>

## IVulkanDynamicRHI::RHIGetVulkanDeviceUUID

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 117 · prototype

```
const uint8 * IVulkanDynamicRHI::RHIGetVulkanDeviceUUID() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600789"></a>

## IVulkanDynamicRHI::RHIGetVkPhysicalDevice

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 118 · prototype

```
VkPhysicalDevice IVulkanDynamicRHI::RHIGetVkPhysicalDevice() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600790"></a>

## IVulkanDynamicRHI::RHIGetVkAllocationCallbacks

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 119 · prototype

```
const VkAllocationCallbacks * IVulkanDynamicRHI::RHIGetVkAllocationCallbacks()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600791"></a>

## IVulkanDynamicRHI::RHIGetVulkanMemoryAllocator

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 121 · prototype

```
IVulkanMemoryAllocator * IVulkanDynamicRHI::RHIGetVulkanMemoryAllocator()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600792"></a>

## IVulkanDynamicRHI::RHIGetGraphicsVkQueue

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 123 · prototype

```
VkQueue IVulkanDynamicRHI::RHIGetGraphicsVkQueue() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600793"></a>

## IVulkanDynamicRHI::RHIGetGraphicsQueueIndex

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 124 · prototype

```
uint32 IVulkanDynamicRHI::RHIGetGraphicsQueueIndex() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600794"></a>

## IVulkanDynamicRHI::RHIGetGraphicsQueueFamilyIndex

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 125 · prototype

```
uint32 IVulkanDynamicRHI::RHIGetGraphicsQueueFamilyIndex() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600795"></a>

## IVulkanDynamicRHI::RHIGetActiveVkCommandBuffer

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 128 · function

```
VkCommandBuffer IVulkanDynamicRHI::RHIGetActiveVkCommandBuffer()
```

AST · строки 128–132

```
130 Вызывает checkNoEntry()
131 Возвращает {}
```

<a id="sym-1600796"></a>

## IVulkanDynamicRHI::RHIGetVkCommandBuffer

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 138 · prototype

```
VkCommandBuffer IVulkanDynamicRHI::RHIGetVkCommandBuffer(FRHICommandListBase & ExecutingCmdList) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600797"></a>

## IVulkanDynamicRHI::RHIGetGraphicsAdapterLUID

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 140 · prototype

```
uint64 IVulkanDynamicRHI::RHIGetGraphicsAdapterLUID(VkPhysicalDevice InPhysicalDevice) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600798"></a>

## IVulkanDynamicRHI::RHIDoesAdapterMatchDevice

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 141 · prototype

```
bool IVulkanDynamicRHI::RHIDoesAdapterMatchDevice(const void * InAdapterId) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600799"></a>

## IVulkanDynamicRHI::RHIGetVkDeviceProcAddr

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 142 · prototype

```
void * IVulkanDynamicRHI::RHIGetVkDeviceProcAddr(const char * InName) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600800"></a>

## IVulkanDynamicRHI::RHIGetVkInstanceProcAddr

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 143 · prototype

```
void * IVulkanDynamicRHI::RHIGetVkInstanceProcAddr(const char * InName) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600801"></a>

## IVulkanDynamicRHI::RHIGetVkInstanceGlobalProcAddr

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 148 · prototype

```
void * IVulkanDynamicRHI::RHIGetVkInstanceGlobalProcAddr(const char * InName) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600802"></a>

## IVulkanDynamicRHI::RHIGetSwapChainVkFormat

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 149 · prototype

```
VkFormat IVulkanDynamicRHI::RHIGetSwapChainVkFormat(EPixelFormat InFormat) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600803"></a>

## IVulkanDynamicRHI::RHISupportsEXTFragmentDensityMap2

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 150 · prototype

```
bool IVulkanDynamicRHI::RHISupportsEXTFragmentDensityMap2() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600804"></a>

## IVulkanDynamicRHI::RHISetFDMOffsets

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 152 · prototype

```
void IVulkanDynamicRHI::RHISetFDMOffsets(const FVector2f GazePoint[2],FIntPoint FramebufferSize)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600805"></a>

## IVulkanDynamicRHI::RHIGetAllInstanceExtensions

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 154 · prototype

```
TArray<VkExtensionProperties> IVulkanDynamicRHI::RHIGetAllInstanceExtensions() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600806"></a>

## IVulkanDynamicRHI::RHIGetAllDeviceExtensions

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 155 · prototype

```
TArray<VkExtensionProperties> IVulkanDynamicRHI::RHIGetAllDeviceExtensions(VkPhysicalDevice InPhysicalDevice) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600807"></a>

## IVulkanDynamicRHI::RHIGetLoadedDeviceExtensions

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 156 · prototype

```
TArray<FAnsiString> IVulkanDynamicRHI::RHIGetLoadedDeviceExtensions() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600808"></a>

## IVulkanDynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 158 · prototype

```
FTextureRHIRef IVulkanDynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 NumMips,uint32 NumSamples,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent,const FVulkanRHIExternalImageDeleteCallbackInfo & ExternalImageDeleteCallbackInfo={})
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600809"></a>

## IVulkanDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 160 · prototype

```
FTextureRHIRef IVulkanDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer(AHardwareBuffer * HardwareBuffer)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600810"></a>

## IVulkanDynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 162 · prototype

```
FTextureRHIRef IVulkanDynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600811"></a>

## IVulkanDynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 163 · prototype

```
FTextureRHIRef IVulkanDynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,uint32 Size,bool bArray,uint32 ArraySize,uint32 NumMips,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600812"></a>

## IVulkanDynamicRHI::RHIGetVkImage

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 165 · prototype

```
VkImage IVulkanDynamicRHI::RHIGetVkImage(FRHITexture * InTexture) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600813"></a>

## IVulkanDynamicRHI::RHIGetViewVkFormat

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 166 · prototype

```
VkFormat IVulkanDynamicRHI::RHIGetViewVkFormat(FRHITexture * InTexture) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600814"></a>

## IVulkanDynamicRHI::RHIGetAllocationInfo

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 167 · prototype

```
FVulkanRHIAllocationInfo IVulkanDynamicRHI::RHIGetAllocationInfo(FRHITexture * InTexture) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600815"></a>

## IVulkanDynamicRHI::RHIGetImageViewInfo

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 168 · prototype

```
FVulkanRHIImageViewInfo IVulkanDynamicRHI::RHIGetImageViewInfo(FRHITexture * InTexture) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600816"></a>

## IVulkanDynamicRHI::RHIGetAllocationInfo

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 169 · prototype

```
FVulkanRHIAllocationInfo IVulkanDynamicRHI::RHIGetAllocationInfo(FRHIBuffer * InBuffer) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600817"></a>

## IVulkanDynamicRHI::RHIFinishExternalComputeWork

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 171 · prototype

```
void IVulkanDynamicRHI::RHIFinishExternalComputeWork(VkCommandBuffer InCommandBuffer)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600818"></a>

## IVulkanDynamicRHI::RHIVerifyResult

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 172 · prototype

```
void IVulkanDynamicRHI::RHIVerifyResult(VkResult Result,const ANSICHAR * VkFuntion,const ANSICHAR * Filename,uint32 Line)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600819"></a>

## IVulkanDynamicRHI::AddEnabledInstanceExtensionsAndLayers

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 174 · prototype

```
void IVulkanDynamicRHI::AddEnabledInstanceExtensionsAndLayers(TArrayView<const ANSICHAR * const> InInstanceExtensions,TArrayView<const ANSICHAR * const> InInstanceLayers)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598742)

<a id="sym-1600820"></a>

## IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 175 · function

```
void IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers(TArrayView<const ANSICHAR * const> InDeviceExtensions,TArrayView<const ANSICHAR * const> InDeviceLayers)
```

AST · строки 175–184

```
177 Объявляет — TArray<TSharedRef<FVulkanRHIExternalDeviceExtensionBase>> DeviceExtensions;
178 Вызывает DeviceExtensions.Reserve(InDeviceExtensions.Num())
179 Перебор — for (const ANSICHAR* const ExtensionName : InDeviceExtensions)
181   Вызывает DeviceExtensions.Add(MakeShared<FVulkanRHIExternalDeviceExtensionBase>(ExtensionName))
183 Вызывает AddEnabledDeviceExtensionsAndLayers(DeviceExtensions, InDeviceLayers)
```

<a id="sym-1600821"></a>

## IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 185 · prototype

```
void IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers(TArrayView<TSharedRef<FVulkanRHIExternalDeviceExtensionBase>> InDeviceExtensions,TArrayView<const ANSICHAR * const> InDeviceLayers)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598743)

<a id="sym-1600822"></a>

## IVulkanDynamicRHI::RHIRunOnQueue

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 189 · prototype

```
void IVulkanDynamicRHI::RHIRunOnQueue(EVulkanRHIRunOnQueueType QueueType,TFunction<void (VkQueue)> && CodeToRun,bool bWaitForSubmission)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1600823"></a>

## IVulkanDynamicRHI::RHIRegisterWork

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 192 · function

```
void IVulkanDynamicRHI::RHIRegisterWork(uint32 NumPrimitives)
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-1600824"></a>

## GetIVulkanDynamicRHI

Source/Runtime/VulkanRHI/Public/IVulkanDynamicRHI.h, строка 197 · function

```
IVulkanDynamicRHI * GetIVulkanDynamicRHI()
```

AST · строки 197–202

```
199 Вызывает checkf(GDynamicRHI, TEXT("Tried to fetch RHI too early"))
200 Вызывает check(GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Vulkan)
201 Возвращает GetDynamicRHI<IVulkanDynamicRHI>()
```

<a id="sym-1600825"></a>

## ShaderStage::GetStageForFrequency

Source/Runtime/VulkanRHI/Public/VulkanCommon.h, строка 55 · function

```
EStage ShaderStage::GetStageForFrequency(EShaderFrequency Stage)
```

AST · строки 55–75

```
57 Выбор ветви — switch (Stage)
59   Ветка SF_Vertex
59     Возвращает Vertex
60   Ветка SF_Mesh
60     Возвращает Mesh
61   Ветка SF_Amplification
61     Возвращает Task
62   Ветка SF_Pixel
62     Возвращает Pixel
63   Ветка SF_Geometry
63     Возвращает Geometry
64   Ветка SF_RayGen
64     Возвращает RayGen
65   Ветка SF_RayMiss
65     Возвращает RayMiss
66   Ветка SF_RayHitGroup
66     Возвращает RayHitGroup
67   Ветка SF_RayCallable
67     Возвращает RayCallable
68   Ветка SF_Compute
68     Возвращает Compute
69   Ветка default
70     Вызывает checkf(0, TEXT("Invalid shader Stage %d"), (int32)Stage)
71     Выходит из ближайшего цикла или switch — break;
74 Возвращает Invalid
```

<a id="sym-1600826"></a>

## ShaderStage::GetFrequencyForGfxStage

Source/Runtime/VulkanRHI/Public/VulkanCommon.h, строка 77 · function

```
EShaderFrequency ShaderStage::GetFrequencyForGfxStage(EStage Stage)
```

AST · строки 77–92

```
79 Выбор ветви — switch (Stage)
81   Ветка EStage::Vertex
81     Возвращает SF_Vertex
82   Ветка EStage::Pixel
82     Возвращает SF_Pixel
83   Ветка EStage::Geometry
83     Возвращает SF_Geometry
84   Ветка EStage::Mesh
84     Возвращает SF_Mesh
85   Ветка EStage::Task
85     Возвращает SF_Amplification
86   Ветка default
87     Вызывает checkf(0, TEXT("Invalid graphic shader stage: %d"), (int32)Stage)
88     Выходит из ближайшего цикла или switch — break;
91 Возвращает SF_NumFrequencies
```

<a id="sym-1600827"></a>

## VulkanBindless::GetOffsetForFrequency

Source/Runtime/VulkanRHI/Public/VulkanCommon.h, строка 126 · function

```
int32 VulkanBindless::GetOffsetForFrequency(EShaderFrequency Frequency)
```

AST · строки 126–155

```
133 Выбор ветви — switch (Frequency)
135   Ветка SF_Pixel
135     Возвращает 0
137   Ветка SF_Vertex
137     Возвращает MaxUniformBuffersPerStage
138   Ветка SF_Geometry
138     Возвращает -1
140   Ветка SF_Mesh
140     Возвращает MaxUniformBuffersPerStage
141   Ветка SF_Amplification
141     Возвращает -1
143   Ветка SF_Compute
143     Возвращает 0
145   Ветка SF_RayGen
146   Ветка SF_RayMiss
147   Ветка SF_RayHitGroup
148   Ветка SF_RayCallable
148     Возвращает 0
149   Ветка default
150     Вызывает checkf(false, TEXT("Invalid shader frequency %d"), (int32)Frequency)
151     Выходит из ближайшего цикла или switch — break;
154 Возвращает 0
```

<a id="sym-1600828"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/VulkanRHI/Public/VulkanCommon.h, строка 159 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVulkan,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1600829"></a>

## ZeroVulkanStruct

Source/Runtime/VulkanRHI/Public/VulkanCommon.h, строка 162 · function

```
void ZeroVulkanStruct(T & Struct,int32 VkStructureType)
```

AST · строки 162–170

```
164 Операция — static_assert(!TIsPointer<T>::Value, "Don't use a pointer!");
165 Операция — static_assert(STRUCT_OFFSET(T, sType) == 0, "Assumes sType is the first member in the Vulkan type!");
166 Операция — static_assert(sizeof(T::sType) == sizeof(int32), "Assumed sType is compatible with int32!");
168 Операция — (int32&)Struct.sType = VkStructureType
169 Вызывает FMemory::Memzero(((uint8*)&Struct) + sizeof(VkStructureType), sizeof(T) - sizeof(VkStructureType))
```

<a id="sym-1600830"></a>

## AddToPNext

Source/Runtime/VulkanRHI/Public/VulkanCommon.h, строка 173 · function

```
void AddToPNext(ExistingChainType & Existing,NewStructType & Added)
```

AST · строки 173–177

```
175 Записывает в Added.pNext значение (void*)Existing.pNext
176 Записывает в Existing.pNext значение (void*)&Added
```

<a id="sym-1600831"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/VulkanRHI/Public/VulkanConfiguration.h, строка 197 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVulkanRHI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1600832"></a>

## VulkanRHI::GetMemoryAllocator

Source/Runtime/VulkanRHI/Public/VulkanConfiguration.h, строка 226 · function

```
const VkAllocationCallbacks * VulkanRHI::GetMemoryAllocator(const VkAllocationCallbacks * Allocator)
```

AST · строки 226–234

```
228 Ветка препроцессора — #if VULKAN_CUSTOM_MEMORY_MANAGER_ENABLED
229   Объявляет — extern VkAllocationCallbacks GAllocationCallbacks;
230   Возвращает Allocator ? Allocator : &GAllocationCallbacks
231   Ветка препроцессора — #else
232     Возвращает Allocator
```

<a id="sym-1600833"></a>

## FVulkanShaderHeader::FVulkanShaderHeader

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 132 · prototype

```
FVulkanShaderHeader::FVulkanShaderHeader()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1600834"></a>

## FVulkanShaderHeader::FVulkanShaderHeader

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 137 · function

```
FVulkanShaderHeader::FVulkanShaderHeader(EInit)
```

AST · строки 137–140

```
138 Инициализирует — : InOutMask(0)
139 Пустое тело функции.
```

<a id="sym-1600835"></a>

## operator <<

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 143 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanShaderHeader::FBindingInfo & BindingInfo)
```

Границы Ctags · строки 143–150

```
145 Операция — Ar << BindingInfo.DescriptorType
146 Ветка препроцессора — #if VULKAN_ENABLE_BINDING_DEBUG_NAMES
147   Операция — Ar << BindingInfo.DebugName
149 Возвращает Ar
```

<a id="sym-1600836"></a>

## operator <<

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 152 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanShaderHeader::FUniformBufferInfo & Info)
```

Границы Ctags · строки 152–158

```
154 Операция — Ar << Info.LayoutHash
155 Операция — Ar << Info.bHasResources
156 Операция — Ar << Info.BindlessCBIndex
157 Возвращает Ar
```

<a id="sym-1600837"></a>

## operator <<

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 160 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanShaderHeader::FInputAttachmentInfo & Info)
```

Границы Ctags · строки 160–165

```
162 Операция — Ar << Info.BindingIndex
163 Операция — Ar << Info.Type
164 Возвращает Ar
```

<a id="sym-1600838"></a>

## operator <<

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 167 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanShaderHeader::FGlobalSamplerInfo & Info)
```

Границы Ctags · строки 167–172

```
169 Операция — Ar << Info.BindingIndex
170 Операция — Ar << Info.Type
171 Возвращает Ar
```

<a id="sym-1600839"></a>

## operator <<

Source/Runtime/VulkanRHI/Public/VulkanShaderResources.h, строка 174 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanShaderHeader & Header)
```

Границы Ctags · строки 174–194

```
176 Операция — Ar << Header.Bindings
177 Операция — Ar << Header.UniformBufferInfos
178 Операция — Ar << Header.InputAttachmentInfos
179 Операция — Ar << Header.GlobalSamplerInfos
180 Операция — Ar << Header.NumBoundUniformBuffers
181 Операция — Ar << Header.PackedGlobalsSize
182 Операция — Ar << Header.InputAttachmentsMask
183 Операция — Ar << Header.InOutMask
184 Операция — Ar << Header.RayTracingPayloadType
185 Операция — Ar << Header.RayTracingPayloadSize
186 Операция — Ar << Header.SpecializationConstantData
187 Операция — Ar << Header.CodeHash
188 Операция — Ar << Header.SpirvCRC
189 Операция — Ar << Header.WaveSize
190 Операция — Ar << Header.RayGroupAnyHit
191 Операция — Ar << Header.RayGroupIntersection
192 Операция — Ar << Header.DebugName
193 Возвращает Ar
```

<a id="sym-1600840"></a>

## VulkanRHI::VerifyVulkanResult

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 27 · prototype

```
void VulkanRHI::VerifyVulkanResult(VkResult Result,const ANSICHAR * VkFuntion,const ANSICHAR * Filename,uint32 Line)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600581)

Комментарий исходника

```
Checks that the given result isn't a failure.  If it is, the application exits with an appropriate error message.
@param	Result - The result code to check
@param	Code - The code which yielded the result.
@param	VkFunction - Tested function name.
@param	Filename - The filename of the source file containing Code.
@param	Line - The line number of Code within Filename.
```

<a id="sym-1600841"></a>

## VulkanRHI::CreateBuffer

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 29 · prototype

```
VkBuffer VulkanRHI::CreateBuffer(FVulkanDevice * InDevice,VkDeviceSize Size,VkBufferUsageFlags BufferUsageFlags,VkMemoryRequirements & OutMemoryRequirements)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600580)

<a id="sym-1600842"></a>

## SetVulkanResourceName

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 35 · prototype

```
void SetVulkanResourceName(FVulkanDevice * Device,FVulkanTexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600560)

<a id="sym-1600843"></a>

## CopyAndReturnNotEqual

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 38 · function

```
bool CopyAndReturnNotEqual(T & A,T B)
```

AST · строки 38–43

```
40 Объявляет — const bool bOut = A != B;
41 Записывает в A значение B
42 Возвращает bOut
```

<a id="sym-1600844"></a>

## TDataKeyBase::GetData

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 53 · function

```
void TDataKeyBase::GetData(DataReceiver && ReceiveData)
```

AST · строки 53–57

```
55 Объявляет — TArray<uint8> TempData;
56 Вызывает ReceiveData(TempData)
```

<a id="sym-1600845"></a>

## TDataKeyBase::SetData

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 59 · function

```
void TDataKeyBase::SetData(const void * InData,uint32 InSize)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1600846"></a>

## TDataKeyBase::CopyDataDeep

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 61 · function

```
void TDataKeyBase::CopyDataDeep(TDataKeyBase & Result) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1600847"></a>

## TDataKeyBase::CopyDataShallow

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 62 · function

```
void TDataKeyBase::CopyDataShallow(TDataKeyBase & Result) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1600848"></a>

## TDataKeyBase::IsDataEquals

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 63 · function

```
bool TDataKeyBase::IsDataEquals(const TDataKeyBase & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1600849"></a>

## TDataKeyBase::GetData

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 74 · function

```
void TDataKeyBase::GetData(DataReceiver && ReceiveData)
```

AST · строки 74–78

```
76 Вызывает EnsureDataStorage()
77 Вызывает ReceiveData(*Data)
```

<a id="sym-1600850"></a>

## TDataKeyBase::SetData

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 80 · function

```
void TDataKeyBase::SetData(const void * InData,uint32 InSize)
```

AST · строки 80–85

```
82 Вызывает EnsureDataStorage()
83 Вызывает Data->SetNum(InSize)
84 Вызывает FMemory::Memcpy(Data->GetData(), InData, InSize)
```

<a id="sym-1600851"></a>

## TDataKeyBase::CopyDataDeep

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 87 · function

```
void TDataKeyBase::CopyDataDeep(TDataKeyBase & Result) const
```

AST · строки 87–92

```
89 Вызывает check(Data)
90 Записывает в Result.DataStorage значение MakeUnique<TArray<uint8>>(*Data)
91 Записывает в Result.Data значение Result.DataStorage.Get()
```

<a id="sym-1600852"></a>

## TDataKeyBase::CopyDataShallow

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 94 · function

```
void TDataKeyBase::CopyDataShallow(TDataKeyBase & Result) const
```

AST · строки 94–98

```
96 Вызывает check(Data)
97 Записывает в Result.Data значение Data
```

<a id="sym-1600853"></a>

## TDataKeyBase::IsDataEquals

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 100 · function

```
bool TDataKeyBase::IsDataEquals(const TDataKeyBase & Other) const
```

AST · строки 100–106

```
102 Вызывает check(Data && Other.Data)
103 Вызывает check(Data->Num() == Other.Data->Num())
104 Вызывает check(FMemory::Memcmp(Data->GetData(), Other.Data->GetData(), Data->Num()) == 0)
105 Возвращает true
```

<a id="sym-1600854"></a>

## TDataKeyBase::GetDataRef

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 108 · function

```
TArray<uint8> & TDataKeyBase::GetDataRef()
```

Границы Ctags · строки 108–111

```
110 Возвращает *Data
```

<a id="sym-1600855"></a>

## TDataKeyBase::EnsureDataStorage

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 114 · function

```
void TDataKeyBase::EnsureDataStorage()
```

AST · строки 114–121

```
116 Если (!DataStorage)
118   Записывает в DataStorage значение MakeUnique<TArray<uint8>>()
119   Записывает в Data значение DataStorage.Get()
```

<a id="sym-1600856"></a>

## TDataKeyBase::IsDataEquals

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 134 · function

```
bool TDataKeyBase::IsDataEquals(const TDataKeyBase & Other) const
```

AST · строки 134–139

```
136 Вызывает check(Data && Other.Data)
137 Возвращает ((Data->Num() == Other.Data->Num()) && (FMemory::Memcmp(Data->GetData(), Other.Data->GetData(), Data->Num()) == 0))
```

<a id="sym-1600857"></a>

## TDataKey::GenerateFromArchive

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 147 · function

```
void TDataKey::GenerateFromArchive(ArchiveWriter && WriteToArchive,int32 DataReserve=0)
```

AST · строки 147–158

```
149 Вызывает this->GetData([&](TArray<uint8>& InData) { FMemoryWriter Ar(InData); InData.Reset(DataReserve); WriteToArchive(Ar); this->Hash = FCrc::MemCrc32(InData.GetData(), InData.Num()); })
```

<a id="sym-1600858"></a>

## TDataKey::GenerateFromArchive::__anon6b0ec88e0102

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 150 · function

```
TDataKey::GenerateFromArchive::__anon6b0ec88e0102(TArray<uint8>& InData)
```

Лямбда AST · строки 150–157

```
149 Захват лямбды — [&]
151 Объявляет — FMemoryWriter Ar(InData);
153 Вызывает InData.Reset(DataReserve)
154 Вызывает WriteToArchive(Ar)
156 Записывает в this->Hash значение FCrc::MemCrc32(InData.GetData(), InData.Num())
```

<a id="sym-1600859"></a>

## TDataKey::GenerateFromObject

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 161 · function

```
void TDataKey::GenerateFromObject(const ObjectType & Object)
```

AST · строки 161–164

```
163 Вызывает GenerateFromData(&Object, sizeof(Object))
```

<a id="sym-1600860"></a>

## TDataKey::GenerateFromData

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 166 · function

```
void TDataKey::GenerateFromData(const void * InData,uint32 InSize)
```

AST · строки 166–170

```
168 Вызывает this->SetData(InData, InSize)
169 Записывает в this->Hash значение FCrc::MemCrc32(InData, InSize)
```

<a id="sym-1600861"></a>

## TDataKey::GetHash

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 172 · function

```
uint32 TDataKey::GetHash() const
```

AST · строки 172–175

```
174 Возвращает this->Hash
```

<a id="sym-1600862"></a>

## TDataKey::CopyDeep

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 177 · function

```
Derived TDataKey::CopyDeep() const
```

AST · строки 177–183

```
179 Объявляет — Derived Result;
180 Записывает в Result.Hash значение this->Hash
181 Вызывает this->CopyDataDeep(Result)
182 Возвращает Result
```

<a id="sym-1600863"></a>

## TDataKey::CopyShallow

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 185 · function

```
Derived TDataKey::CopyShallow() const
```

AST · строки 185–191

```
187 Объявляет — Derived Result;
188 Записывает в Result.Hash значение this->Hash
189 Вызывает this->CopyDataShallow(Result)
190 Возвращает Result
```

<a id="sym-1600864"></a>

## GetTypeHash

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 193 · function

```
uint32 GetTypeHash(const Derived & Key)
```

AST · строки 193–196

```
195 Возвращает Key.Hash
```

<a id="sym-1600865"></a>

## operator ==

Source/Runtime/VulkanRHI/Public/VulkanUtil.h, строка 198 · function

```
bool operator ==(const Derived & A,const Derived & B)
```

AST · строки 198–201

```
200 Возвращает ((A.Hash == B.Hash) && A.IsDataEquals(B))
```

<a id="sym-1600866"></a>

## FAndroidCookieManager::FAndroidCookieManager

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 14 · function

```
FAndroidCookieManager::FAndroidCookieManager()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1600867"></a>

## FAndroidCookieManager::~FAndroidCookieManager

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 18 · function

```
FAndroidCookieManager::~FAndroidCookieManager()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1600868"></a>

## FAndroidCookieManager::SetCookie

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 22 · function

```
void FAndroidCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 22–51

```
24 Объявляет — bool bResult = false;
26 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
27 Если (Env)
29   Объявляет — static jmethodID SetCookieFunc = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_CookieManager_SetCookie", "(Ljava/lang/String;Ljava/lang/String;)Z", false);
30   Если (SetCookieFunc != nullptr)
32     Объявляет — FString CookieData = Cookie.Name + FString("=") + Cookie.Value;
33     Если (Cookie.bHasExpires)
35       Обновляет CookieData операцией += с FString(";expires") + Cookie.Expires.ToHttpDate() + FString(";")
38     Объявляет — jstring jUrl = Env->NewStringUTF(TCHAR_TO_UTF8(*URL));
39     Объявляет — jstring jCookieData = Env->NewStringUTF(TCHAR_TO_UTF8(*CookieData));
40     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, SetCookieFunc, jUrl, jCookieData)
41     Вызывает Env->DeleteLocalRef(jCookieData)
42     Вызывает Env->DeleteLocalRef(jUrl)
47 Если (Completed)
49   Вызывает Completed(bResult)
```

<a id="sym-1600869"></a>

## FAndroidCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 53 · function

```
void FAndroidCookieManager::DeleteCookies(const FString & URL,const FString & CookieName,TFunction<void (int)> Completed)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 53–74

```
55 Объявляет — bool bResult = false;
57 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
58 Если (Env)
60   Объявляет — static jmethodID RemoveCookiesFunc = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_CookieManager_RemoveCookies", "(Ljava/lang/String;)Z", false);
61   Если (RemoveCookiesFunc != nullptr)
63     Объявляет — jstring jUrl = Env->NewStringUTF(TCHAR_TO_UTF8(*URL));
64     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, RemoveCookiesFunc, jUrl)
65     Вызывает Env->DeleteLocalRef(jUrl)
70 Если (Completed)
72   Вызывает Completed(bResult)
```

<a id="sym-1600870"></a>

## FAndroidCookieManager::FAndroidCookieManager

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 78 · function

```
FAndroidCookieManager::FAndroidCookieManager()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1600871"></a>

## FAndroidCookieManager::~FAndroidCookieManager

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 82 · function

```
FAndroidCookieManager::~FAndroidCookieManager()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1600872"></a>

## FAndroidCookieManager::SetCookie

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 86 · function

```
void FAndroidCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

AST · строки 86–95

```
88 Объявляет — bool bResult = false;
91 Если (Completed)
93   Вызывает Completed(bResult)
```

<a id="sym-1600873"></a>

## FAndroidCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.cpp, строка 97 · function

```
void FAndroidCookieManager::DeleteCookies(const FString & URL,const FString & CookieName,TFunction<void (int)> Completed)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

AST · строки 97–106

```
99 Объявляет — bool bResult = false;
102 Если (Completed)
104   Вызывает Completed(bResult)
```

<a id="sym-1600874"></a>

## FAndroidCookieManager::SetCookie

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.h, строка 21 · prototype

```
void FAndroidCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1601.md#sym-1600868) · [вариант 2](symbols-1601.md#sym-1600872)

<a id="sym-1600875"></a>

## FAndroidCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.h, строка 22 · prototype

```
void FAndroidCookieManager::DeleteCookies(const FString & URL=TEXT (""),const FString & CookieName=TEXT (""),TFunction<void (int)> Completed=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1601.md#sym-1600869) · [вариант 2](symbols-1601.md#sym-1600873)

<a id="sym-1600876"></a>

## FAndroidCookieManager::FAndroidCookieManager

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.h, строка 26 · prototype

```
FAndroidCookieManager::FAndroidCookieManager()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1601.md#sym-1600866) · [вариант 2](symbols-1601.md#sym-1600870)

<a id="sym-1600877"></a>

## FAndroidCookieManager::~FAndroidCookieManager

Source/Runtime/WebBrowser/Private/Android/AndroidCookieManager.h, строка 27 · prototype

```
FAndroidCookieManager::~FAndroidCookieManager()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1601.md#sym-1600867) · [вариант 2](symbols-1601.md#sym-1600871)

<a id="sym-1600878"></a>

## FindField

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 23 · function

```
jfieldID FindField(JNIEnv * JEnv,jclass Class,const ANSICHAR * FieldName,const ANSICHAR * FieldType,bool bIsOptional)
```

AST · строки 23–28

```
25 Объявляет — jfieldID Field = Class == NULL ? NULL : JEnv->GetFieldID(Class, FieldName, FieldType);
26 Вызывает CHECK_JNI_RESULT(Field)
27 Возвращает Field
```

<a id="sym-1600879"></a>

## FJavaAndroidWebBrowser::FJavaAndroidWebBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 35 · function

```
FJavaAndroidWebBrowser::FJavaAndroidWebBrowser(bool swizzlePixels,bool vulkanRenderer,int32 width,int32 height,jlong widgetPtr,bool bEnableRemoteDebugging,bool bUseTransparency,bool bEnableDomStorage,bool bShouldUseBitmapRender,const FString & UserAgentApplication,bool bEnableFloatingCloseButton,bool bEnablePaymentRequest)
```

AST · строки 35–69

```
37 Инициализирует — : TClassObject{widgetPtr, width, height, swizzlePixels, vulkanRenderer, bEnableRemoteDebugging, bUseTransparency, bEnableDomStorage, bShouldUseBitmapRender, *FJavaHelper::ToJavaString(AndroidJavaEnv::GetJavaEnv(), UserAgentApplication), bEnableFloatingCloseButton, bEnablePaymentRequest} , ReleaseMethod(GetClassMethod("release", "()V")) , GetVideoLastFrameBitmapMethod(GetClassMethod("getVideoLastFrameBitmap", "()Lcom/epicgames/unreal/WebViewControl$FrameUpdateInfo;")) , GetVideoLastFrameDataMethod(GetClassMethod("getVideoLastFrameData", "()Lcom/epicgames/unreal/WebViewControl$FrameUpdateInfo;")) , GetVideoLastFrameMethod(GetClassMethod("getVideoLastFrame", "(I)Lcom/epicgames/unreal/WebViewControl$FrameUpdateInfo;")) , DidResolutionChangeMethod(GetClassMethod("didResolutionChange", "()Z")) , UpdateVideoFrameMethod(GetClassMethod("updateVideoFrame", "(I)Lcom/epicgames/unreal/WebViewControl$FrameUpdateInfo;")) , UpdateMethod(GetClassMethod("Update", "(IIII)V")) , ExecuteJavascriptMethod(GetClassMethod("ExecuteJavascript", "(Ljava/lang/String;)V")) , LoadURLMethod(GetClassMethod("LoadURL", "(Ljava/lang/String;)V")) , LoadStringMethod(GetClassMethod("LoadString", "(Ljava/lang/String;Ljava/lang/String;)V")) , StopLoadMethod(GetClassMethod("StopLoad", "()V")) , ReloadMethod(GetClassMethod("Reload", "()V")) , CloseMethod(GetClassMethod("Close", "()V")) , ShowFloatingCloseButtonMethod(GetClassMethod("ShowFloatingCloseButton", "(ZZ)V")) , GoBackOrForwardMethod(GetClassMethod("GoBackOrForward", "(I)V")) , SendTouchEventMethod(GetClassMethod("SendTouchEvent", "(IFF)V")) , SendKeyEventMethod(GetClassMethod("SendKeyEvent", "(ZI)Z")) , SetAndroid3DBrowserMethod(GetClassMethod("SetAndroid3DBrowser", "(Z)V")) , SetVisibilityMethod(GetClassMethod("SetVisibility", "(Z)V"))
58 Записывает в VideoTexture значение nullptr
59 Записывает в bVideoTextureValid значение false
61 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
64 Записывает в FrameUpdateInfoClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/WebViewControl$FrameUpdateInfo")
65 Записывает в FrameUpdateInfo_Buffer значение FindField(JEnv, FrameUpdateInfoClass, "Buffer", "Ljava/nio/Buffer;", false)
66 Записывает в FrameUpdateInfo_Bitmap значение FindField(JEnv, FrameUpdateInfoClass, "Bitmap", "Landroid/graphics/Bitmap;", false)
67 Записывает в FrameUpdateInfo_FrameReady значение FindField(JEnv, FrameUpdateInfoClass, "FrameReady", "Z", false)
68 Записывает в FrameUpdateInfo_RegionChanged значение FindField(JEnv, FrameUpdateInfoClass, "RegionChanged", "Z", false)
```

<a id="sym-1600880"></a>

## FJavaAndroidWebBrowser::~FJavaAndroidWebBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 71 · function

```
FJavaAndroidWebBrowser::~FJavaAndroidWebBrowser()
```

AST · строки 71–77

```
73 Если (auto Env = FAndroidApplication::GetJavaEnv())
75   Вызывает Env->DeleteGlobalRef(FrameUpdateInfoClass)
```

<a id="sym-1600881"></a>

## FJavaAndroidWebBrowser::Release

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 79 · function

```
void FJavaAndroidWebBrowser::Release()
```

AST · строки 79–82

```
81 Вызывает CallMethod<void>(ReleaseMethod)
```

<a id="sym-1600882"></a>

## FJavaAndroidWebBrowser::GetVideoLastFrameBitmap

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 84 · function

```
bool FJavaAndroidWebBrowser::GetVideoLastFrameBitmap(void * outPixels,int64 outCount)
```

AST · строки 84–142

```
87 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
88 Объявляет — auto Result = NewScopedJavaObject(JEnv, JEnv->CallObjectMethod(Object, GetVideoLastFrameBitmapMethod.Method));
89 Если (JEnv->ExceptionCheck())
91   Вызывает JEnv->ExceptionDescribe()
92   Вызывает JEnv->ExceptionClear()
93   Возвращает false
96 Если (!Result)
98   Возвращает false
101 Объявляет — auto bitmap = NewScopedJavaObject(JEnv, JEnv->GetObjectField(*Result, FrameUpdateInfo_Bitmap));
102 Если (bitmap)
104   Объявляет — AndroidBitmapInfo BitmapInfo;
106   Вызывает AndroidBitmap_getInfo(JEnv, *bitmap, &BitmapInfo)
107   Если (BitmapInfo.format != ANDROID_BITMAP_FORMAT_RGBA_8888)
109     Возвращает false
111   Объявляет — int32 BitmapBytes = BitmapInfo.stride * BitmapInfo.height;
113   Записывает в BitmapBytes значение FMath::Min(outCount, BitmapBytes)
114   Если (BitmapBytes > 0)
116     Объявляет — void* BitmapDataPtr;
118     Если (AndroidBitmap_lockPixels(JEnv, *bitmap, &BitmapDataPtr) >= 0)
122       Объявляет — int32 NumPixels = BitmapBytes >> 2;
123       Объявляет — uint8* SrcData = (uint8*)BitmapDataPtr;
124       Объявляет — uint8* DstData = (uint8*)outPixels;
125       Цикл с условием — while (NumPixels--)
127         Записывает в *DstData++ значение SrcData[2]
128         Записывает в *DstData++ значение SrcData[1]
129         Записывает в *DstData++ значение SrcData[0]
130         Записывает в *DstData++ значение SrcData[3]
131         Обновляет SrcData операцией += с 4
133       Вызывает AndroidBitmap_unlockPixels(JEnv, *bitmap)
134       Возвращает true
138   Возвращает false
141 Возвращает false
```

<a id="sym-1600883"></a>

## FJavaAndroidWebBrowser::GetVideoLastFrameData

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 144 · function

```
bool FJavaAndroidWebBrowser::GetVideoLastFrameData(void * & outPixels,int64 & outCount,bool * bRegionChanged)
```

AST · строки 144–175

```
147 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
148 Объявляет — auto Result = NewScopedJavaObject(JEnv, JEnv->CallObjectMethod(Object, GetVideoLastFrameDataMethod.Method));
149 Если (JEnv->ExceptionCheck())
151   Вызывает JEnv->ExceptionDescribe()
152   Вызывает JEnv->ExceptionClear()
153   Записывает в *bRegionChanged значение false
154   Возвращает false
157 Если (!Result)
159   Возвращает false
162 Объявляет — auto buffer = NewScopedJavaObject(JEnv, JEnv->GetObjectField(*Result, FrameUpdateInfo_Buffer));
163 Если (buffer)
165   Объявляет — bool bFrameReady = (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_FrameReady);
166   Записывает в *bRegionChanged значение (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_RegionChanged)
168   Записывает в outPixels значение JEnv->GetDirectBufferAddress(*buffer)
169   Записывает в outCount значение JEnv->GetDirectBufferCapacity(*buffer)
171   Возвращает !(nullptr == outPixels || 0 == outCount)
174 Возвращает false
```

<a id="sym-1600884"></a>

## FJavaAndroidWebBrowser::DidResolutionChange

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 177 · function

```
bool FJavaAndroidWebBrowser::DidResolutionChange()
```

AST · строки 177–180

```
179 Возвращает CallMethod<bool>(DidResolutionChangeMethod)
```

<a id="sym-1600885"></a>

## FJavaAndroidWebBrowser::UpdateVideoFrame

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 182 · function

```
bool FJavaAndroidWebBrowser::UpdateVideoFrame(int32 ExternalTextureId,bool * bRegionChanged)
```

AST · строки 182–205

```
185 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
186 Объявляет — auto Result = NewScopedJavaObject(JEnv, JEnv->CallObjectMethod(Object, UpdateVideoFrameMethod.Method, ExternalTextureId));
187 Если (JEnv->ExceptionCheck())
189   Вызывает JEnv->ExceptionDescribe()
190   Вызывает JEnv->ExceptionClear()
191   Записывает в *bRegionChanged значение false
192   Возвращает false
195 Если (!Result)
197   Записывает в *bRegionChanged значение false
198   Возвращает false
201 Объявляет — bool bFrameReady = (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_FrameReady);
202 Записывает в *bRegionChanged значение (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_RegionChanged)
204 Возвращает bFrameReady
```

<a id="sym-1600886"></a>

## FJavaAndroidWebBrowser::GetVideoLastFrame

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 207 · function

```
bool FJavaAndroidWebBrowser::GetVideoLastFrame(int32 destTexture)
```

AST · строки 207–227

```
210 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
211 Объявляет — auto Result = NewScopedJavaObject(JEnv, JEnv->CallObjectMethod(Object, GetVideoLastFrameMethod.Method, destTexture));
212 Если (JEnv->ExceptionCheck())
214   Вызывает JEnv->ExceptionDescribe()
215   Вызывает JEnv->ExceptionClear()
216   Возвращает false
219 Если (!Result)
221   Возвращает false
224 Объявляет — bool bFrameReady = (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_FrameReady);
226 Возвращает bFrameReady
```

<a id="sym-1600887"></a>

## FJavaAndroidWebBrowser::GetClassName

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 229 · function

```
FName FJavaAndroidWebBrowser::GetClassName()
```

Возвращает результат FName с аргументами "com/epicgames/unreal/WebViewControl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FName("com/epicgames/unreal/WebViewControl")
```

<a id="sym-1600888"></a>

## FJavaAndroidWebBrowser::Update

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 234 · function

```
void FJavaAndroidWebBrowser::Update(const int posX,const int posY,const int sizeX,const int sizeY)
```

AST · строки 234–237

```
236 Вызывает CallMethod<void>(UpdateMethod, posX, posY, sizeX, sizeY)
```

<a id="sym-1600889"></a>

## FJavaAndroidWebBrowser::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 239 · function

```
void FJavaAndroidWebBrowser::ExecuteJavascript(const FString & Script)
```

AST · строки 239–243

```
241 Объявляет — auto JString = FJavaClassObject::GetJString(Script);
242 Вызывает CallMethod<void>(ExecuteJavascriptMethod, *JString)
```

<a id="sym-1600890"></a>

## FJavaAndroidWebBrowser::LoadURL

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 245 · function

```
void FJavaAndroidWebBrowser::LoadURL(const FString & NewURL)
```

AST · строки 245–249

```
247 Объявляет — auto JString = FJavaClassObject::GetJString(NewURL);
248 Вызывает CallMethod<void>(LoadURLMethod, *JString)
```

<a id="sym-1600891"></a>

## FJavaAndroidWebBrowser::LoadString

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 251 · function

```
void FJavaAndroidWebBrowser::LoadString(const FString & Contents,const FString & BaseUrl)
```

AST · строки 251–256

```
253 Объявляет — auto JContents = FJavaClassObject::GetJString(Contents);
254 Объявляет — auto JUrl = FJavaClassObject::GetJString(BaseUrl);
255 Вызывает CallMethod<void>(LoadStringMethod, *JContents, *JUrl)
```

<a id="sym-1600892"></a>

## FJavaAndroidWebBrowser::StopLoad

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 258 · function

```
void FJavaAndroidWebBrowser::StopLoad()
```

AST · строки 258–261

```
260 Вызывает CallMethod<void>(StopLoadMethod)
```

<a id="sym-1600893"></a>

## FJavaAndroidWebBrowser::Reload

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 263 · function

```
void FJavaAndroidWebBrowser::Reload()
```

AST · строки 263–266

```
265 Вызывает CallMethod<void>(ReloadMethod)
```

<a id="sym-1600894"></a>

## FJavaAndroidWebBrowser::Close

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 268 · function

```
void FJavaAndroidWebBrowser::Close()
```

AST · строки 268–271

```
270 Вызывает CallMethod<void>(CloseMethod)
```

<a id="sym-1600895"></a>

## FJavaAndroidWebBrowser::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 273 · function

```
void FJavaAndroidWebBrowser::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

AST · строки 273–276

```
275 Вызывает CallMethod<void>(ShowFloatingCloseButtonMethod, bShow, bDraggable)
```

<a id="sym-1600896"></a>

## FJavaAndroidWebBrowser::GoBack

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 278 · function

```
void FJavaAndroidWebBrowser::GoBack()
```

AST · строки 278–281

```
280 Вызывает CallMethod<void>(GoBackOrForwardMethod, -1)
```

<a id="sym-1600897"></a>

## FJavaAndroidWebBrowser::GoForward

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 283 · function

```
void FJavaAndroidWebBrowser::GoForward()
```

AST · строки 283–286

```
285 Вызывает CallMethod<void>(GoBackOrForwardMethod, 1)
```

<a id="sym-1600898"></a>

## FJavaAndroidWebBrowser::SendTouchDown

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 288 · function

```
void FJavaAndroidWebBrowser::SendTouchDown(float x,float y)
```

AST · строки 288–291

```
290 Вызывает CallMethod<void>(SendTouchEventMethod, MOTIONEVENT_ACTION_DOWN, x, y)
```

<a id="sym-1600899"></a>

## FJavaAndroidWebBrowser::SendTouchUp

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 293 · function

```
void FJavaAndroidWebBrowser::SendTouchUp(float x,float y)
```

AST · строки 293–296

```
295 Вызывает CallMethod<void>(SendTouchEventMethod, MOTIONEVENT_ACTION_UP, x, y)
```

<a id="sym-1600900"></a>

## FJavaAndroidWebBrowser::SendTouchMove

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 298 · function

```
void FJavaAndroidWebBrowser::SendTouchMove(float x,float y)
```

AST · строки 298–301

```
300 Вызывает CallMethod<void>(SendTouchEventMethod, MOTIONEVENT_ACTION_MOVE, x, y)
```

<a id="sym-1600901"></a>

## FJavaAndroidWebBrowser::SendKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 303 · function

```
bool FJavaAndroidWebBrowser::SendKeyDown(int32 KeyCode)
```

AST · строки 303–306

```
305 Возвращает CallMethod<bool>(SendKeyEventMethod, true, KeyCode)
```

<a id="sym-1600902"></a>

## FJavaAndroidWebBrowser::SendKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 308 · function

```
bool FJavaAndroidWebBrowser::SendKeyUp(int32 KeyCode)
```

AST · строки 308–311

```
310 Возвращает CallMethod<bool>(SendKeyEventMethod, false, KeyCode)
```

<a id="sym-1600903"></a>

## FJavaAndroidWebBrowser::SetAndroid3DBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 313 · function

```
void FJavaAndroidWebBrowser::SetAndroid3DBrowser(bool InIsAndroid3DBrowser)
```

AST · строки 313–316

```
315 Вызывает CallMethod<void>(SetAndroid3DBrowserMethod, InIsAndroid3DBrowser)
```

<a id="sym-1600904"></a>

## FJavaAndroidWebBrowser::SetVisibility

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.cpp, строка 318 · function

```
void FJavaAndroidWebBrowser::SetVisibility(bool InIsVisible)
```

AST · строки 318–321

```
320 Вызывает CallMethod<void>(SetVisibilityMethod, InIsVisible)
```

<a id="sym-1600905"></a>

## FJavaAndroidWebBrowser::FJavaAndroidWebBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 19 · prototype

```
FJavaAndroidWebBrowser::FJavaAndroidWebBrowser(bool swizzlePixels,bool vulkanRenderer,int32 width,int32 height,jlong widgetPtr,bool bEnableRemoteDebugging,bool bUseTransparency,bool bEnableDomStorage,bool bShouldUseBitmapRender,const FString & UserAgentApplication,bool bEnableFloatingCloseButton,bool bEnablePaymentRequest)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600879)

<a id="sym-1600906"></a>

## FJavaAndroidWebBrowser::~FJavaAndroidWebBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 20 · prototype

```
FJavaAndroidWebBrowser::~FJavaAndroidWebBrowser()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600880)

<a id="sym-1600907"></a>

## FJavaAndroidWebBrowser::Release

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 21 · prototype

```
void FJavaAndroidWebBrowser::Release()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600881)

<a id="sym-1600908"></a>

## FJavaAndroidWebBrowser::GetVideoLastFrameBitmap

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 22 · prototype

```
bool FJavaAndroidWebBrowser::GetVideoLastFrameBitmap(void * outPixels,int64 outCount)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600882)

<a id="sym-1600909"></a>

## FJavaAndroidWebBrowser::GetVideoLastFrameData

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 23 · prototype

```
bool FJavaAndroidWebBrowser::GetVideoLastFrameData(void * & outPixels,int64 & outCount,bool * bRegionChanged)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600883)

<a id="sym-1600910"></a>

## FJavaAndroidWebBrowser::GetVideoLastFrame

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 24 · prototype

```
bool FJavaAndroidWebBrowser::GetVideoLastFrame(int32 destTexture)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600886)

<a id="sym-1600911"></a>

## FJavaAndroidWebBrowser::DidResolutionChange

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 25 · prototype

```
bool FJavaAndroidWebBrowser::DidResolutionChange()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600884)

<a id="sym-1600912"></a>

## FJavaAndroidWebBrowser::UpdateVideoFrame

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 26 · prototype

```
bool FJavaAndroidWebBrowser::UpdateVideoFrame(int32 ExternalTextureId,bool * bRegionChanged)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600885)

<a id="sym-1600913"></a>

## FJavaAndroidWebBrowser::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 27 · prototype

```
void FJavaAndroidWebBrowser::ExecuteJavascript(const FString & Script)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600889)

<a id="sym-1600914"></a>

## FJavaAndroidWebBrowser::LoadURL

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 28 · prototype

```
void FJavaAndroidWebBrowser::LoadURL(const FString & NewURL)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600890)

<a id="sym-1600915"></a>

## FJavaAndroidWebBrowser::LoadString

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 29 · prototype

```
void FJavaAndroidWebBrowser::LoadString(const FString & Contents,const FString & BaseUrl)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600891)

<a id="sym-1600916"></a>

## FJavaAndroidWebBrowser::StopLoad

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 30 · prototype

```
void FJavaAndroidWebBrowser::StopLoad()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600892)

<a id="sym-1600917"></a>

## FJavaAndroidWebBrowser::Reload

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 31 · prototype

```
void FJavaAndroidWebBrowser::Reload()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600893)

<a id="sym-1600918"></a>

## FJavaAndroidWebBrowser::Close

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 32 · prototype

```
void FJavaAndroidWebBrowser::Close()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600894)

<a id="sym-1600919"></a>

## FJavaAndroidWebBrowser::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 33 · prototype

```
void FJavaAndroidWebBrowser::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600895)

<a id="sym-1600920"></a>

## FJavaAndroidWebBrowser::GoBack

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 34 · prototype

```
void FJavaAndroidWebBrowser::GoBack()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600896)

<a id="sym-1600921"></a>

## FJavaAndroidWebBrowser::GoForward

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 35 · prototype

```
void FJavaAndroidWebBrowser::GoForward()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600897)

<a id="sym-1600922"></a>

## FJavaAndroidWebBrowser::SendTouchDown

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 36 · prototype

```
void FJavaAndroidWebBrowser::SendTouchDown(float x,float y)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600898)

<a id="sym-1600923"></a>

## FJavaAndroidWebBrowser::SendTouchUp

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 37 · prototype

```
void FJavaAndroidWebBrowser::SendTouchUp(float x,float y)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600899)

<a id="sym-1600924"></a>

## FJavaAndroidWebBrowser::SendTouchMove

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 38 · prototype

```
void FJavaAndroidWebBrowser::SendTouchMove(float x,float y)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600900)

<a id="sym-1600925"></a>

## FJavaAndroidWebBrowser::SendKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 39 · prototype

```
bool FJavaAndroidWebBrowser::SendKeyDown(int32 KeyCode)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600901)

<a id="sym-1600926"></a>

## FJavaAndroidWebBrowser::SendKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 40 · prototype

```
bool FJavaAndroidWebBrowser::SendKeyUp(int32 KeyCode)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600902)

<a id="sym-1600927"></a>

## FJavaAndroidWebBrowser::SetAndroid3DBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 41 · prototype

```
void FJavaAndroidWebBrowser::SetAndroid3DBrowser(bool InIsAndroid3DBrowser)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600903)

<a id="sym-1600928"></a>

## FJavaAndroidWebBrowser::SetVisibility

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 42 · prototype

```
void FJavaAndroidWebBrowser::SetVisibility(bool InIsVisible)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600904)

<a id="sym-1600929"></a>

## FJavaAndroidWebBrowser::Update

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 43 · prototype

```
void FJavaAndroidWebBrowser::Update(const int posX,const int posY,const int sizeX,const int sizeY)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600888)

<a id="sym-1600930"></a>

## FJavaAndroidWebBrowser::GetClassName

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 45 · prototype

```
FName FJavaAndroidWebBrowser::GetClassName()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600887)

<a id="sym-1600931"></a>

## FJavaAndroidWebBrowser::GetVideoTexture

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 78 · function

```
FTextureRHIRef FJavaAndroidWebBrowser::GetVideoTexture()
```

AST · строки 78–81

```
80 Возвращает VideoTexture
```

<a id="sym-1600932"></a>

## FJavaAndroidWebBrowser::SetVideoTexture

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 83 · function

```
void FJavaAndroidWebBrowser::SetVideoTexture(FTextureRHIRef Texture)
```

AST · строки 83–88

```
85 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: SetVideoTexture: %d"), Texture.IsValid())
87 Записывает в VideoTexture значение Texture
```

<a id="sym-1600933"></a>

## FJavaAndroidWebBrowser::SetVideoTextureValid

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 90 · function

```
void FJavaAndroidWebBrowser::SetVideoTextureValid(bool Condition)
```

Выполняет присваивание bVideoTextureValid из Condition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в bVideoTextureValid значение Condition
```

<a id="sym-1600934"></a>

## FJavaAndroidWebBrowser::IsVideoTextureValid

Source/Runtime/WebBrowser/Private/Android/AndroidJavaWebBrowser.h, строка 95 · function

```
bool FJavaAndroidWebBrowser::IsVideoTextureValid()
```

AST · строки 95–98

```
97 Возвращает bVideoTextureValid
```

<a id="sym-1600935"></a>

## UE::Jni::FWebViewControl::FViewClient::shouldInterceptRequestImpl

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 35 · prototype

```
Java::Lang::TArray<jbyte> * JNICALL UE::Jni::FWebViewControl::FViewClient::shouldInterceptRequestImpl(JNIEnv * env,jobject thiz,jstring JUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601006)

<a id="sym-1600936"></a>

## UE::Jni::FWebViewControl::FViewClient::shouldOverrideUrlLoading

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 36 · prototype

```
jboolean JNICALL UE::Jni::FWebViewControl::FViewClient::shouldOverrideUrlLoading(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jstring JUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601007)

<a id="sym-1600937"></a>

## UE::Jni::FWebViewControl::FViewClient::onPageLoad

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 37 · prototype

```
void JNICALL UE::Jni::FWebViewControl::FViewClient::onPageLoad(JNIEnv * env,jobject thiz,jstring JUrl,jboolean bIsLoading,jint HistorySize,jint HistoryPosition)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601008)

<a id="sym-1600938"></a>

## UE::Jni::FWebViewControl::FViewClient::onReceivedError

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 38 · prototype

```
void JNICALL UE::Jni::FWebViewControl::FViewClient::onReceivedError(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jint ErrorCode,jstring Description,jstring JUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601009)

<a id="sym-1600939"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsAlert

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 53 · prototype

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsAlert(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jstring JUrl,jstring Message,Android::WebKit::FJsResult * Result)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601010)

<a id="sym-1600940"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsBeforeUnload

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 54 · prototype

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsBeforeUnload(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jstring JUrl,jstring Message,Android::WebKit::FJsResult * Result)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601011)

<a id="sym-1600941"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsConfirm

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 55 · prototype

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsConfirm(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jstring JUrl,jstring Message,Android::WebKit::FJsResult * Result)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601012)

<a id="sym-1600942"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsPrompt

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 56 · prototype

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsPrompt(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jstring JUrl,jstring Message,jstring DefaultValue,Android::WebKit::FJsPromptResult * Result)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601013)

<a id="sym-1600943"></a>

## UE::Jni::FWebViewControl::FChromeClient::onReceivedTitle

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 57 · prototype

```
void JNICALL UE::Jni::FWebViewControl::FChromeClient::onReceivedTitle(JNIEnv * env,jobject thiz,Android::WebKit::FWebView *,jstring Title)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601014)

<a id="sym-1600944"></a>

## UE::Jni::FWebViewControl::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidJniWebViewControl.h, строка 73 · prototype

```
void JNICALL UE::Jni::FWebViewControl::FloatingCloseButtonPressed(JNIEnv * JEnv,jobject thiz)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601005)

<a id="sym-1600945"></a>

## __anonff54ff670111::GetFText

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.cpp, строка 14 · function

```
FText __anonff54ff670111::GetFText(jstring InString)
```

AST · строки 14–25

```
16 Если (InString == nullptr)
18   Возвращает FText::GetEmpty()
21 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
22 Объявляет — FString Temp = FJavaHelper::FStringFromParam(JEnv, InString);
23 Объявляет — FText Retval = FText::FromString(Temp);
24 Возвращает Retval
```

<a id="sym-1600946"></a>

## FAndroidWebBrowserDialog::FAndroidWebBrowserDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.cpp, строка 28 · function

```
FAndroidWebBrowserDialog::FAndroidWebBrowserDialog(jstring InMessageText,jstring InDefaultPrompt,jobject InCallback)
```

AST · строки 28–34

```
29 Инициализирует — : Type(EWebBrowserDialogType::Prompt) , MessageText(GetFText(InMessageText)) , DefaultPrompt(GetFText(InDefaultPrompt)) , Callback(InCallback)
33 Пустое тело функции.
```

<a id="sym-1600947"></a>

## FAndroidWebBrowserDialog::FAndroidWebBrowserDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.cpp, строка 36 · function

```
FAndroidWebBrowserDialog::FAndroidWebBrowserDialog(EWebBrowserDialogType InDialogType,jstring InMessageText,jobject InCallback)
```

AST · строки 36–42

```
37 Инициализирует — : Type(InDialogType) , MessageText(GetFText(InMessageText)) , DefaultPrompt() , Callback(InCallback)
41 Пустое тело функции.
```

<a id="sym-1600948"></a>

## FAndroidWebBrowserDialog::Continue

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.cpp, строка 44 · function

```
void FAndroidWebBrowserDialog::Continue(bool Success,const FText & UserResponse)
```

AST · строки 44–62

```
46 Вызывает check(Callback != nullptr)
47 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
48 Объявляет — const char* MethodName = Success?"confirm":"cancel";
49 Объявляет — const char* MethodSignature = (Success && Type==EWebBrowserDialogType::Prompt)?"(Ljava/lang/String;)V":"()V";
50 Объявляет — auto Class = NewScopedJavaObject(JEnv, JEnv->GetObjectClass(Callback));
51 Объявляет — jmethodID MethodId = JEnv->GetMethodID(*Class, MethodName, MethodSignature);
53 Если (Success && Type==EWebBrowserDialogType::Prompt)
55   Объявляет — auto JUserResponse = FJavaClassObject::GetJString(UserResponse.ToString());
56   Вызывает JEnv->CallVoidMethod(Callback, MethodId, *JUserResponse)
58 Иначе
60   Вызывает JEnv->CallVoidMethod(Callback, MethodId, nullptr)
```

<a id="sym-1600949"></a>

## FAndroidWebBrowserDialog::~FAndroidWebBrowserDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 19 · prototype

```
FAndroidWebBrowserDialog::~FAndroidWebBrowserDialog()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1600950"></a>

## FAndroidWebBrowserDialog::GetType

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 23 · function

```
EWebBrowserDialogType FAndroidWebBrowserDialog::GetType()
```

AST · строки 23–26

```
25 Возвращает Type
```

<a id="sym-1600951"></a>

## FAndroidWebBrowserDialog::GetMessageText

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 28 · function

```
const FText & FAndroidWebBrowserDialog::GetMessageText()
```

Границы Ctags · строки 28–31

```
30 Возвращает MessageText
```

<a id="sym-1600952"></a>

## FAndroidWebBrowserDialog::GetDefaultPrompt

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 33 · function

```
const FText & FAndroidWebBrowserDialog::GetDefaultPrompt()
```

Границы Ctags · строки 33–36

```
35 Возвращает DefaultPrompt
```

<a id="sym-1600953"></a>

## FAndroidWebBrowserDialog::IsReload

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 38 · function

```
bool FAndroidWebBrowserDialog::IsReload()
```

AST · строки 38–42

```
40 Вызывает check(Type == EWebBrowserDialogType::Unload)
41 Возвращает false
```

<a id="sym-1600954"></a>

## FAndroidWebBrowserDialog::Continue

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 44 · prototype

```
void FAndroidWebBrowserDialog::Continue(bool Success=true,const FText & UserResponse=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1601.md#sym-1600948)

<a id="sym-1600955"></a>

## FAndroidWebBrowserDialog::FAndroidWebBrowserDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 55 · prototype

```
FAndroidWebBrowserDialog::FAndroidWebBrowserDialog(jstring InMessageText,jstring InDefaultPrompt,jobject InCallback)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600946)

Комментарий исходника

```
Create a dialog from OnJSPrompt arguments
```

<a id="sym-1600956"></a>

## FAndroidWebBrowserDialog::FAndroidWebBrowserDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserDialog.h, строка 58 · prototype

```
FAndroidWebBrowserDialog::FAndroidWebBrowserDialog(EWebBrowserDialogType InDialogType,jstring InMessageText,jobject InCallback)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600947)

Комментарий исходника

```
Create a dialog from OnJSAlert|Confirm|BeforeUnload arguments
```

<a id="sym-1600957"></a>

## SAndroidWebBrowserWidget::GetWidgetPtr

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 35 · function

```
TSharedPtr<SAndroidWebBrowserWidget> SAndroidWebBrowserWidget::GetWidgetPtr(JNIEnv * JEnv,jobject Jobj)
```

AST · строки 35–47

```
37 Объявляет — FScopeLock L(&WebControlsCS);
39 Объявляет — auto Class = NewScopedJavaObject(JEnv, JEnv->GetObjectClass(Jobj));
40 Объявляет — jmethodID JMethod = JEnv->GetMethodID(*Class, "GetNativePtr", "()J");
41 Вызывает check(JMethod != nullptr)
43 Объявляет — int64 ObjAddr = JEnv->CallLongMethod(Jobj, JMethod);
45 Объявляет — TWeakPtr<SAndroidWebBrowserWidget> WebControl = AllWebControls.FindRef(ObjAddr);
46 Возвращает (WebControl.IsValid()) ? WebControl.Pin() : TSharedPtr<SAndroidWebBrowserWidget>()
```

<a id="sym-1600958"></a>

## SAndroidWebBrowserWidget::~SAndroidWebBrowserWidget

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 49 · function

```
SAndroidWebBrowserWidget::~SAndroidWebBrowserWidget()
```

AST · строки 49–108

```
51 Если (JavaWebBrowser.IsValid())
53   Если (GSupportsImageExternal && !FAndroidMisc::ShouldUseVulkan())
56     Объявляет — FTextureRHIRef VideoTexture = JavaWebBrowser->GetVideoTexture();
58     Вызывает JavaWebBrowser->SetVideoTexture(nullptr)
59     Вызывает JavaWebBrowser->Release()
61     Операция — struct FReleaseVideoResourcesParams { FTextureRHIRef VideoTexture; FGuid PlayerGuid; }
67     Объявляет — FReleaseVideoResourcesParams ReleaseVideoResourcesParams = { VideoTexture, WebBrowserTexture->GetExternalTextureGuid() };
69     Вызывает ENQUEUE_RENDER_COMMAND(AndroidWebBrowserWriteVideoSample)( [Params = ReleaseVideoResourcesParams](FRHICommandListImmediate& RHICmdList) { FExternalTextureRegistry::Get().UnregisterExternalTexture(Params.PlayerGuid); // @todo: this causes a crash // Params.VideoTexture->Release(); })
77   Иначе
79     Вызывает JavaWebBrowser->SetVideoTexture(nullptr)
80     Вызывает JavaWebBrowser->Release()
84 Операция — delete TextureSamplePool
85 Записывает в TextureSamplePool значение nullptr
87 Вызывает WebBrowserTextureSamplesQueue->RequestFlush()
89 Если (WebBrowserBrush.IsValid())
91   Вызывает WebBrowserBrush->SetResourceObject(nullptr)
94 Если (WebBrowserMaterial != nullptr)
96   Вызывает WebBrowserMaterial->RemoveFromRoot()
97   Записывает в WebBrowserMaterial значение nullptr
100 Если (WebBrowserTexture != nullptr)
102   Вызывает WebBrowserTexture->RemoveFromRoot()
103   Записывает в WebBrowserTexture значение nullptr
106 Объявляет — FScopeLock L(&WebControlsCS);
107 Вызывает AllWebControls.Remove(reinterpret_cast<int64>(this))
```

<a id="sym-1600959"></a>

## SAndroidWebBrowserWidget::~SAndroidWebBrowserWidget::__anon7997bbfb0102

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 71 · function

```
SAndroidWebBrowserWidget::~SAndroidWebBrowserWidget::__anon7997bbfb0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 71–75

```
70 Захват лямбды — [Params = ReleaseVideoResourcesParams]
72 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(Params.PlayerGuid)
```

<a id="sym-1600960"></a>

## SAndroidWebBrowserWidget::Construct

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 110 · function

```
void SAndroidWebBrowserWidget::Construct(const FArguments & Args)
```

AST · строки 110–184

```
113 Объявляет — FScopeLock L(&WebControlsCS);
114 Вызывает AllWebControls.Add(reinterpret_cast<int64>(this), StaticCastSharedRef<SAndroidWebBrowserWidget>(AsShared()))
117 Записывает в WebBrowserWindowPtr значение Args._WebBrowserWindow
118 Записывает в IsAndroid3DBrowser значение true
120 Записывает в bShouldUseBitmapRender значение false
121 Записывает в bMouseCapture значение false
123 Записывает в HistorySize значение 0
124 Записывает в HistoryPosition значение 0
127 Объявляет — bool bEnableDomStorage = false;
128 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bEnableDomStorage"), bEnableDomStorage, GEngineIni)
130 Объявляет — FIntPoint viewportSize = WebBrowserWindowPtr.Pin()->GetViewportSize();
131 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Construct viewport=%d x %d"), viewportSize.X, viewportSize.Y)
133 Объявляет — bool bEnableFloatingCloseButton = false;
134 Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bEnableFloatingCloseButton"), bEnableFloatingCloseButton, GEngineIni)
136 Записывает в JavaWebBrowser значение MakeShared<FJavaAndroidWebBrowser, ESPMode::ThreadSafe>(false, FAndroidMisc::ShouldUseVulkan(), viewportSize.X, viewportSize.Y, reinterpret_cast<jlong>(this), !(UE_BUILD_SHIPPING || UE_BUILD_TEST), Args._UseTransparency, bEnableDomStorage, bShouldUseBitmapRender, Args._UserAgentApplication, bEnableFloatingCloseButton, Args._EnablePaymentRequest)
139 Записывает в TextureSamplePool значение new FWebBrowserTextureSamplePool()
140 Записывает в WebBrowserTextureSamplesQueue значение MakeShared<FWebBrowserTextureSampleQueue, ESPMode::ThreadSafe>()
141 Записывает в WebBrowserTexture значение nullptr
142 Записывает в WebBrowserMaterial значение nullptr
143 Записывает в WebBrowserBrush значение nullptr
146 Записывает в WebBrowserTexture значение NewObject<UWebBrowserTexture>((UObject*)GetTransientPackage(), NAME_None, RF_Transient | RF_Public)
148 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Construct0"))
149 Если (WebBrowserTexture != nullptr)
151   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Construct01"))
153   Вызывает WebBrowserTexture->UpdateResource()
154   Вызывает WebBrowserTexture->AddToRoot()
158 Объявляет — IWebBrowserSingleton* WebBrowserSingleton = IWebBrowserModule::Get().GetSingleton();
160 Объявляет — UMaterialInterface* DefaultWBMaterial = Args._UseTransparency? WebBrowserSingleton->GetDefaultTranslucentMaterial(): WebBrowserSingleton->GetDefaultMaterial();
161 Если (WebBrowserSingleton && DefaultWBMaterial)
163   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Construct1"))
165   Записывает в WebBrowserMaterial значение UMaterialInstanceDynamic::Create(DefaultWBMaterial, nullptr)
167   Если (WebBrowserMaterial)
169     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Construct2"))
170     Вызывает WebBrowserMaterial->SetTextureParameterValue("SlateUI", WebBrowserTexture)
171     Вызывает WebBrowserMaterial->AddToRoot()
174     Записывает в WebBrowserBrush значение MakeShareable(new FSlateBrush())
176     Вызывает WebBrowserBrush->SetResourceObject(WebBrowserMaterial)
181 Вызывает check(JavaWebBrowser.IsValid())
183 Вызывает JavaWebBrowser->LoadURL(Args._InitialURL)
```

<a id="sym-1600961"></a>

## SAndroidWebBrowserWidget::Tick

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 186 · function

```
void SAndroidWebBrowserWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 186–463

```
188 Если (WebBrowserWindowPtr.IsValid())
190   Вызывает WebBrowserWindowPtr.Pin()->SetTickLastFrame()
191   Если (WebBrowserWindowPtr.Pin()->GetParentWindow().IsValid())
193     Объявляет — bool ShouldSetAndroid3DBrowser = WebBrowserWindowPtr.Pin()->GetParentWindow().Get()->IsVirtualWindow();
194     Если (IsAndroid3DBrowser != ShouldSetAndroid3DBrowser)
196       Записывает в IsAndroid3DBrowser значение ShouldSetAndroid3DBrowser
197       Вызывает JavaWebBrowser->SetAndroid3DBrowser(IsAndroid3DBrowser)
202 Если (!JavaWebBrowser.IsValid())
204   Завершает вызов без значения
207 Если (JavaWebBrowser->DidResolutionChange())
209   Вызывает JavaWebBrowser->SetVideoTextureValid(false)
213 Объявляет — FIntPoint viewportSize = WebBrowserWindowPtr.Pin()->GetViewportSize();
215 Если (IsAndroid3DBrowser)
226   Вызывает JavaWebBrowser->Update(0, 0, viewportSize.X, viewportSize.Y)
228 Иначе
232   Объявляет — float UIScale;
233   Объявляет — FPlatformRect ScreenRect = FAndroidWindow::GetScreenRect();
234   Объявляет — int32_t ScreenWidth, ScreenHeight;
235   Вызывает FAndroidWindow::CalculateSurfaceSize(ScreenWidth, ScreenHeight)
236   Если (ScreenWidth > ScreenHeight)
238     Записывает в UIScale значение (float)ScreenHeight / (ScreenRect.Bottom - ScreenRect.Top)
240   Иначе
242     Записывает в UIScale значение (float)ScreenHeight / (ScreenRect.Bottom - ScreenRect.Top)
245   Объявляет — FVector2D Position = AllottedGeometry.GetAccumulatedRenderTransform().GetTranslation() * UIScale;
246   Объявляет — FVector2D Size = TransformVector(AllottedGeometry.GetAccumulatedRenderTransform(), AllottedGeometry.GetLocalSize()) * UIScale;
249   Объявляет — FIntPoint IntPos(FMath::RoundToInt(Position.X), FMath::RoundToInt(Position.Y));
251   Объявляет — FIntPoint IntSize = FIntPoint(FMath::RoundToInt(Position.X + Size.X), FMath::RoundToInt(Size.Y + Position.Y)) - IntPos;
253   Вызывает JavaWebBrowser->Update(IntPos.X, IntPos.Y, IntSize.X, IntSize.Y)
256 Если (IsAndroid3DBrowser)
258   Если (WebBrowserTexture)
260     Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> WebBrowserTextureSample;
261     Вызывает WebBrowserTextureSamplesQueue->Peek(WebBrowserTextureSample)
263     Вызывает WebBrowserTexture->TickResource(WebBrowserTextureSample)
266   Если (FAndroidMisc::ShouldUseVulkan())
269     Объявляет — auto NewTextureSample = TextureSamplePool->AcquireShared();
271     Если (!NewTextureSample->Initialize(viewportSize))
273       Завершает вызов без значения
276     Объявляет — struct FWriteWebBrowserParams { TWeakPtr<FJavaAndroidWebBrowser, ESPMode::ThreadSafe> JavaWebBrowserPtr; TWeakPtr<FWebBrowserTextureSampleQueue, ESPMode::ThreadSafe> WebBrowserTextureSampleQueuePtr; TSharedRef<FWebBrowserTextureSample, ESPMode::ThreadSafe> NewTextureSamplePtr; int32 SampleCount; } WriteWebBrowserParams = { JavaWebBrowser, WebBrowserTextureSamplesQueue, NewTextureSample, (int32)(viewportSize.X * viewportSize.Y * sizeof(int32)) };
285     Если (bShouldUseBitmapRender)
287       Вызывает ENQUEUE_RENDER_COMMAND(WriteAndroidWebBrowser)( [Params = WriteWebBrowserParams](FRHICommandListImmediate& RHICmdList) { auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin(); auto PinnedSamples = Params.WebBrowserTextureSampleQueuePtr.Pin(); if (!PinnedJavaWebBrowser.IsValid() || !PinnedSamples.IsValid()) { return; } int32 SampleBufferSize = Params.NewTextureSamplePtr->InitializeBufferForCopy(); void* Buffer = (void*)Params.NewTextureSamplePtr->GetBuffer(); if (!PinnedJavaWebBrowser->GetVideoLastFrameBitmap(Buffer, SampleBufferSize)) { return; } PinnedSamples->RequestFlush(); PinnedSamples->Enqueue(Params.NewTextureSamplePtr); })
310     Иначе
312       Вызывает ENQUEUE_RENDER_COMMAND(WriteAndroidWebBrowser)( [Params = WriteWebBrowserParams](FRHICommandListImmediate& RHICmdList) { auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin(); auto PinnedSamples = Params.WebBrowserTextureSampleQueuePtr.Pin(); if (!PinnedJavaWebBrowser.IsValid() || !PinnedSamples.IsValid()) { return; } bool bRegionChanged = false; // write frame into buffer void* Buffer = nullptr; int64 SampleCount = 0; if (!PinnedJavaWebBrowser->GetVideoLastFrameData(Buffer, SampleCount, &bRegionChanged)) { //FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: ShouldUseVulkan couldn't get texture buffer")); return; } if (SampleCount != Params.SampleCount) { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Fetch: Sample count mismatch (Buffer=%llu, Available=%llu"), Params.SampleCount, SampleCount); } check(Params.SampleCount <= SampleCount); // must make a copy (buffer is owned by Java, not us!) Params.NewTextureSamplePtr->InitializeBuffer(Buffer, true); PinnedSamples->RequestFlush(); PinnedSamples->Enqueue(Params.NewTextureSamplePtr); })
349   Иначе
349     Если (GSupportsImageExternal && WebBrowserTexture != nullptr)
351       Операция — struct FWriteWebBrowserParams { TWeakPtr<FJavaAndroidWebBrowser, ESPMode::ThreadSafe> JavaWebBrowserPtr; FGuid PlayerGuid; FIntPoint Size; }
358       Объявляет — FWriteWebBrowserParams WriteWebBrowserParams = { JavaWebBrowser, WebBrowserTexture->GetExternalTextureGuid(), viewportSize };
359       Вызывает ENQUEUE_RENDER_COMMAND(WriteAndroidWebBrowser)( [Params = WriteWebBrowserParams](FRHICommandListImmediate& RHICmdList) { auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin(); if (!PinnedJavaWebBrowser.IsValid()) { return; } FTextureRHIRef VideoTexture = PinnedJavaWebBrowser->GetVideoTexture(); if (VideoTexture == nullptr) { const FIntPoint LocalSize = Params.Size; const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("VideoTexture"), LocalSize, PF_R8G8B8A8) .SetFlags(ETextureCreateFlags::External); VideoTexture = RHICmdList.CreateTexture(Desc); PinnedJavaWebBrowser->SetVideoTexture(VideoTexture); if (VideoTexture == nullptr) { UE_LOGF(LogAndroid, Warning, "CreateTexture failed!"); return; } PinnedJavaWebBrowser->SetVideoTextureValid(false); FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: Created VideoTexture: %d - %s (%d, %d)"), *reinterpret_cast<int32*>(VideoTexture->GetNativeResource()), *Params.PlayerGuid.ToString(), LocalSize.X, LocalSize.Y); } int32 TextureId = *reinterpret_cast<int32*>(VideoTexture->GetNativeResource()); bool bRegionChanged = false; if (PinnedJavaWebBrowser->UpdateVideoFrame(TextureId, &bRegionChanged)) { // if region changed, need to reregister UV scale/offset FPlatformMisc::LowLevelOutputDebugStringf(TEXT("UpdateVideoFrame RT: %s"), *Params.PlayerGuid.ToString()); if (bRegionChanged) { PinnedJavaWebBrowser->SetVideoTextureValid(false); FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: %s"), *Params.PlayerGuid.ToString()); } } if (!PinnedJavaWebBrowser->IsVideoTextureValid()) { FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp); FSamplerStateRHIRef SamplerStateRHI = RHICreateSamplerState(SamplerStateInitializer); FExternalTextureRegistry::Get().RegisterExternalTexture(Params.PlayerGuid, VideoTexture, SamplerStateRHI); FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: Register Guid: %s"), *Params.PlayerGuid.ToString()); PinnedJavaWebBrowser->SetVideoTextureValid(true); } })
415     Иначе
418       Объявляет — auto NewTextureSample = TextureSamplePool->AcquireShared();
420       Если (!NewTextureSample->Initialize(viewportSize))
422         Завершает вызов без значения
426       Объявляет — struct FWriteWebBrowserParams { TWeakPtr<FJavaAndroidWebBrowser, ESPMode::ThreadSafe> JavaWebBrowserPtr; TWeakPtr<FWebBrowserTextureSampleQueue, ESPMode::ThreadSafe> WebBrowserTextureSampleQueuePtr; TSharedRef<FWebBrowserTextureSample, ESPMode::ThreadSafe> NewTextureSamplePtr; int32 SampleCount; } WriteWebBrowserParams = { JavaWebBrowser, WebBrowserTextureSamplesQueue, NewTextureSample, (int32)(viewportSize.X * viewportSize.Y * sizeof(int32)) };
435       Вызывает ENQUEUE_RENDER_COMMAND(WriteAndroidWebBrowser)( [Params = WriteWebBrowserParams](FRHICommandListImmediate& RHICmdList) { auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin(); auto PinnedSamples = Params.WebBrowserTextureSampleQueuePtr.Pin(); if (!PinnedJavaWebBrowser.IsValid() || !PinnedSamples.IsValid()) { return; } // write frame into texture FRHITexture* Texture = Params.NewTextureSamplePtr->InitializeTexture(RHICmdList); if (Texture != nullptr) { int32 Resource = *reinterpret_cast<int32*>(Texture->GetNativeResource()); if (!PinnedJavaWebBrowser->GetVideoLastFrame(Resource)) { return; } } PinnedSamples->RequestFlush(); PinnedSamples->Enqueue(Params.NewTextureSamplePtr); })
```

<a id="sym-1600962"></a>

## SAndroidWebBrowserWidget::Tick::__anon7997bbfb0202

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 289 · function

```
SAndroidWebBrowserWidget::Tick::__anon7997bbfb0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 289–308

```
288 Захват лямбды — [Params = WriteWebBrowserParams]
290 Объявляет — auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin();
291 Объявляет — auto PinnedSamples = Params.WebBrowserTextureSampleQueuePtr.Pin();
293 Если (!PinnedJavaWebBrowser.IsValid() || !PinnedSamples.IsValid())
295   Завершает вызов без значения
298 Объявляет — int32 SampleBufferSize = Params.NewTextureSamplePtr->InitializeBufferForCopy();
299 Объявляет — void* Buffer = (void*)Params.NewTextureSamplePtr->GetBuffer();
301 Если (!PinnedJavaWebBrowser->GetVideoLastFrameBitmap(Buffer, SampleBufferSize))
303   Завершает вызов без значения
306 Вызывает PinnedSamples->RequestFlush()
307 Вызывает PinnedSamples->Enqueue(Params.NewTextureSamplePtr)
```

<a id="sym-1600963"></a>

## SAndroidWebBrowserWidget::Tick::__anon7997bbfb0302

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 314 · function

```
SAndroidWebBrowserWidget::Tick::__anon7997bbfb0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 314–346

```
313 Захват лямбды — [Params = WriteWebBrowserParams]
315 Объявляет — auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin();
316 Объявляет — auto PinnedSamples = Params.WebBrowserTextureSampleQueuePtr.Pin();
318 Если (!PinnedJavaWebBrowser.IsValid() || !PinnedSamples.IsValid())
320   Завершает вызов без значения
323 Объявляет — bool bRegionChanged = false;
326 Объявляет — void* Buffer = nullptr;
327 Объявляет — int64 SampleCount = 0;
329 Если (!PinnedJavaWebBrowser->GetVideoLastFrameData(Buffer, SampleCount, &bRegionChanged))
332   Завершает вызов без значения
335 Если (SampleCount != Params.SampleCount)
337   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SAndroidWebBrowserWidget::Fetch: Sample count mismatch (Buffer=%llu, Available=%llu"), Params.SampleCount, SampleCount)
339 Вызывает check(Params.SampleCount <= SampleCount)
342 Вызывает Params.NewTextureSamplePtr->InitializeBuffer(Buffer, true)
344 Вызывает PinnedSamples->RequestFlush()
345 Вызывает PinnedSamples->Enqueue(Params.NewTextureSamplePtr)
```

<a id="sym-1600964"></a>

## SAndroidWebBrowserWidget::Tick::__anon7997bbfb0402

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 361 · function

```
SAndroidWebBrowserWidget::Tick::__anon7997bbfb0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 361–413

```
360 Захват лямбды — [Params = WriteWebBrowserParams]
362 Объявляет — auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin();
364 Если (!PinnedJavaWebBrowser.IsValid())
366   Завершает вызов без значения
369 Объявляет — FTextureRHIRef VideoTexture = PinnedJavaWebBrowser->GetVideoTexture();
370 Если (VideoTexture == nullptr)
372   Объявляет — const FIntPoint LocalSize = Params.Size;
374   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("VideoTexture"), LocalSize, PF_R8G8B8A8) .SetFlags(ETextureCreateFlags::External);
378   Записывает в VideoTexture значение RHICmdList.CreateTexture(Desc)
379   Вызывает PinnedJavaWebBrowser->SetVideoTexture(VideoTexture)
381   Если (VideoTexture == nullptr)
383     Вызывает UE_LOGF(LogAndroid, Warning, "CreateTexture failed!")
384     Завершает вызов без значения
387   Вызывает PinnedJavaWebBrowser->SetVideoTextureValid(false)
388   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: Created VideoTexture: %d - %s (%d, %d)"), *reinterpret_cast<int32*>(VideoTexture->GetNativeResource()), *Params.PlayerGuid.ToString(), LocalSize.X, LocalSize.Y)
391 Объявляет — int32 TextureId = *reinterpret_cast<int32*>(VideoTexture->GetNativeResource());
392 Объявляет — bool bRegionChanged = false;
393 Если (PinnedJavaWebBrowser->UpdateVideoFrame(TextureId, &bRegionChanged))
396   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("UpdateVideoFrame RT: %s"), *Params.PlayerGuid.ToString())
397   Если (bRegionChanged)
399     Вызывает PinnedJavaWebBrowser->SetVideoTextureValid(false)
400     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: %s"), *Params.PlayerGuid.ToString())
404 Если (!PinnedJavaWebBrowser->IsVideoTextureValid())
406   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
407   Объявляет — FSamplerStateRHIRef SamplerStateRHI = RHICreateSamplerState(SamplerStateInitializer);
408   Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(Params.PlayerGuid, VideoTexture, SamplerStateRHI)
409   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Fetch RT: Register Guid: %s"), *Params.PlayerGuid.ToString())
411   Вызывает PinnedJavaWebBrowser->SetVideoTextureValid(true)
```

<a id="sym-1600965"></a>

## SAndroidWebBrowserWidget::Tick::__anon7997bbfb0502

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 437 · function

```
SAndroidWebBrowserWidget::Tick::__anon7997bbfb0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 437–460

```
436 Захват лямбды — [Params = WriteWebBrowserParams]
438 Объявляет — auto PinnedJavaWebBrowser = Params.JavaWebBrowserPtr.Pin();
439 Объявляет — auto PinnedSamples = Params.WebBrowserTextureSampleQueuePtr.Pin();
441 Если (!PinnedJavaWebBrowser.IsValid() || !PinnedSamples.IsValid())
443   Завершает вызов без значения
447 Объявляет — FRHITexture* Texture = Params.NewTextureSamplePtr->InitializeTexture(RHICmdList);
449 Если (Texture != nullptr)
451   Объявляет — int32 Resource = *reinterpret_cast<int32*>(Texture->GetNativeResource());
452   Если (!PinnedJavaWebBrowser->GetVideoLastFrame(Resource))
454     Завершает вызов без значения
458 Вызывает PinnedSamples->RequestFlush()
459 Вызывает PinnedSamples->Enqueue(Params.NewTextureSamplePtr)
```

<a id="sym-1600966"></a>

## SAndroidWebBrowserWidget::OnPaint

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 466 · function

```
int32 SAndroidWebBrowserWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 466–475

```
468 Объявляет — bool bIsVisible = !WebBrowserWindowPtr.IsValid() || WebBrowserWindowPtr.Pin()->IsVisible();
470 Если (bIsVisible && IsAndroid3DBrowser && WebBrowserBrush.IsValid())
472   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), WebBrowserBrush.Get(), ESlateDrawEffect::None)
474 Возвращает LayerId
```

<a id="sym-1600967"></a>

## SAndroidWebBrowserWidget::ComputeDesiredSize

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 477 · function

```
FVector2D SAndroidWebBrowserWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами 640, 480. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает FVector2D(640, 480)
```

<a id="sym-1600968"></a>

## SAndroidWebBrowserWidget::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 482 · function

```
void SAndroidWebBrowserWidget::ExecuteJavascript(const FString & Script)
```

Передаёт управление JavaWebBrowser->ExecuteJavascript с аргументами Script. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает JavaWebBrowser->ExecuteJavascript(Script)
```

<a id="sym-1600969"></a>

## SAndroidWebBrowserWidget::LoadURL

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 487 · function

```
void SAndroidWebBrowserWidget::LoadURL(const FString & NewURL)
```

Передаёт управление JavaWebBrowser->LoadURL с аргументами NewURL. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает JavaWebBrowser->LoadURL(NewURL)
```

<a id="sym-1600970"></a>

## SAndroidWebBrowserWidget::LoadString

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 492 · function

```
void SAndroidWebBrowserWidget::LoadString(const FString & Contents,const FString & BaseUrl)
```

Передаёт управление JavaWebBrowser->LoadString с аргументами Contents, BaseUrl. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает JavaWebBrowser->LoadString(Contents, BaseUrl)
```

<a id="sym-1600971"></a>

## SAndroidWebBrowserWidget::StopLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 497 · function

```
void SAndroidWebBrowserWidget::StopLoad()
```

Передаёт управление JavaWebBrowser->StopLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает JavaWebBrowser->StopLoad()
```

<a id="sym-1600972"></a>

## SAndroidWebBrowserWidget::Reload

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 502 · function

```
void SAndroidWebBrowserWidget::Reload()
```

Передаёт управление JavaWebBrowser->Reload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает JavaWebBrowser->Reload()
```

<a id="sym-1600973"></a>

## SAndroidWebBrowserWidget::Close

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 507 · function

```
void SAndroidWebBrowserWidget::Close()
```

AST · строки 507–511

```
509 Вызывает JavaWebBrowser->Release()
510 Вызывает WebBrowserWindowPtr.Reset()
```

<a id="sym-1600974"></a>

## SAndroidWebBrowserWidget::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 513 · function

```
void SAndroidWebBrowserWidget::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

Передаёт управление JavaWebBrowser->ShowFloatingCloseButton с аргументами bShow, bDraggable. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает JavaWebBrowser->ShowFloatingCloseButton(bShow, bDraggable)
```

<a id="sym-1600975"></a>

## SAndroidWebBrowserWidget::GoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 518 · function

```
void SAndroidWebBrowserWidget::GoBack()
```

Передаёт управление JavaWebBrowser->GoBack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает JavaWebBrowser->GoBack()
```

<a id="sym-1600976"></a>

## SAndroidWebBrowserWidget::GoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 523 · function

```
void SAndroidWebBrowserWidget::GoForward()
```

Передаёт управление JavaWebBrowser->GoForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает JavaWebBrowser->GoForward()
```

<a id="sym-1600977"></a>

## SAndroidWebBrowserWidget::CanGoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 528 · function

```
bool SAndroidWebBrowserWidget::CanGoBack()
```

Результат определяет оператор > для левого операнда HistoryPosition и правого операнда 1.

AST · строки 528–531

```
530 Возвращает HistoryPosition > 1
```

<a id="sym-1600978"></a>

## SAndroidWebBrowserWidget::CanGoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 533 · function

```
bool SAndroidWebBrowserWidget::CanGoForward()
```

AST · строки 533–536

```
535 Возвращает HistoryPosition < HistorySize-1
```

<a id="sym-1600979"></a>

## SAndroidWebBrowserWidget::SendTouchDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 538 · function

```
void SAndroidWebBrowserWidget::SendTouchDown(FVector2D Position)
```

AST · строки 538–542

```
540 Объявляет — FVector2D WidgetSize = GetCachedGeometry().GetLocalSize();
541 Вызывает JavaWebBrowser->SendTouchDown(Position.X / WidgetSize.X, Position.Y / WidgetSize.Y)
```

<a id="sym-1600980"></a>

## SAndroidWebBrowserWidget::SendTouchUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 544 · function

```
void SAndroidWebBrowserWidget::SendTouchUp(FVector2D Position)
```

AST · строки 544–548

```
546 Объявляет — FVector2D WidgetSize = GetCachedGeometry().GetLocalSize();
547 Вызывает JavaWebBrowser->SendTouchUp(Position.X / WidgetSize.X, Position.Y / WidgetSize.Y)
```

<a id="sym-1600981"></a>

## SAndroidWebBrowserWidget::SendTouchMove

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 550 · function

```
void SAndroidWebBrowserWidget::SendTouchMove(FVector2D Position)
```

AST · строки 550–554

```
552 Объявляет — FVector2D WidgetSize = GetCachedGeometry().GetLocalSize();
553 Вызывает JavaWebBrowser->SendTouchMove(Position.X / WidgetSize.X, Position.Y / WidgetSize.Y)
```

<a id="sym-1600982"></a>

## SAndroidWebBrowserWidget::ConvertMouseEventToLocal

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 556 · function

```
FVector2D SAndroidWebBrowserWidget::ConvertMouseEventToLocal(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 556–564

```
558 Объявляет — FGeometry MouseGeometry = MyGeometry;
560 Объявляет — float DPIScale = MouseGeometry.Scale;
561 Объявляет — FVector2D LocalPos = MouseGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()) * DPIScale;
563 Возвращает LocalPos
```

<a id="sym-1600983"></a>

## SAndroidWebBrowserWidget::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 566 · function

```
FReply SAndroidWebBrowserWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 566–584

```
568 Объявляет — FReply Reply = FReply::Unhandled();
570 Если (IsAndroid3DBrowser)
572   Объявляет — FKey Button = MouseEvent.GetEffectingButton();
573   Объявляет — bool bSupportedButton = (Button == EKeys::LeftMouseButton);
575   Если (bSupportedButton)
577     Записывает в Reply значение FReply::Handled()
578     Вызывает SendTouchDown(ConvertMouseEventToLocal(MyGeometry, MouseEvent))
579     Записывает в bMouseCapture значение true
583 Возвращает Reply
```

<a id="sym-1600984"></a>

## SAndroidWebBrowserWidget::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 586 · function

```
FReply SAndroidWebBrowserWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 586–604

```
588 Объявляет — FReply Reply = FReply::Unhandled();
590 Если (IsAndroid3DBrowser)
592   Объявляет — FKey Button = MouseEvent.GetEffectingButton();
593   Объявляет — bool bSupportedButton = (Button == EKeys::LeftMouseButton);
595   Если (bSupportedButton)
597     Записывает в Reply значение FReply::Handled()
598     Вызывает SendTouchUp(ConvertMouseEventToLocal(MyGeometry, MouseEvent))
599     Записывает в bMouseCapture значение false
603 Возвращает Reply
```

<a id="sym-1600985"></a>

## SAndroidWebBrowserWidget::OnMouseMove

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 606 · function

```
FReply SAndroidWebBrowserWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 606–617

```
608 Объявляет — FReply Reply = FReply::Unhandled();
610 Если (IsAndroid3DBrowser && bMouseCapture)
612   Записывает в Reply значение FReply::Handled()
613   Вызывает SendTouchMove(ConvertMouseEventToLocal(MyGeometry, MouseEvent))
616 Возвращает Reply
```

<a id="sym-1600986"></a>

## SAndroidWebBrowserWidget::OnKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 619 · function

```
FReply SAndroidWebBrowserWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 619–628

```
621 Если (!IsAndroid3DBrowser)
623   Возвращает FReply::Unhandled()
627 Возвращает JavaWebBrowser->SendKeyDown(InKeyEvent.GetCharacter()) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1600987"></a>

## SAndroidWebBrowserWidget::OnKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 630 · function

```
FReply SAndroidWebBrowserWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 630–639

```
632 Если (!IsAndroid3DBrowser)
634   Возвращает FReply::Unhandled()
638 Возвращает JavaWebBrowser->SendKeyUp(InKeyEvent.GetCharacter()) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1600988"></a>

## SAndroidWebBrowserWidget::OnKeyChar

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 641 · function

```
FReply SAndroidWebBrowserWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 641–653

```
644 Если (IsAndroid3DBrowser)
646   Если (JavaWebBrowser->SendKeyDown(InCharacterEvent.GetCharacter()))
648     Вызывает JavaWebBrowser->SendKeyUp(InCharacterEvent.GetCharacter())
649     Возвращает FReply::Handled()
652 Возвращает FReply::Unhandled()
```

<a id="sym-1600989"></a>

## SAndroidWebBrowserWidget::SetWebBrowserVisibility

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 655 · function

```
void SAndroidWebBrowserWidget::SetWebBrowserVisibility(bool InIsVisible)
```

Передаёт управление JavaWebBrowser->SetVisibility с аргументами InIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает JavaWebBrowser->SetVisibility(InIsVisible)
```

<a id="sym-1600990"></a>

## SAndroidWebBrowserWidget::HandleShouldInterceptRequest

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 660 · function

```
jbyteArray SAndroidWebBrowserWidget::HandleShouldInterceptRequest(jstring JUrl)
```

AST · строки 660–730

```
662 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
664 Объявляет — FString Url = FJavaHelper::FStringFromParam(JEnv, JUrl);
666 Объявляет — FString Response;
667 Объявляет — bool bOverrideResponse = false;
668 Объявляет — int32 Position = Url.Find(*FMobileJSScripting::JSMessageTag, ESearchCase::CaseSensitive);
669 Если (Position >= 0)
671   Вызывает AsyncTask(ENamedThreads::GameThread, [Url, Position, this]() { if (WebBrowserWindowPtr.IsValid()) { TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin(); if (BrowserWindow.IsValid()) { FString Origin = Url.Left(Position); FString Message = Url.RightChop(Position + FMobileJSScripting::JSMessageTag.Len()); TArray<FString> Params; Message.ParseIntoArray(Params, TEXT("/"), false); if (Params.Num() > 0) { for (int I = 0; I < Params.Num(); I++) { Params[I] = FPlatformHttp::UrlDecode(Params[I]); } FString Command = Params[0]; Params.RemoveAt(0, 1); BrowserWindow->OnJsMessageReceived(Command, Params, Origin); } else { GLog->Logf(ELogVerbosity::Error, TEXT("Invalid message from browser view: %s"), *Message); } } } })
701   Записывает в bOverrideResponse значение true
703 Иначе
705   Объявляет — FGraphEventRef OnLoadUrl = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { if (WebBrowserWindowPtr.IsValid()) { TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin(); if (BrowserWindow.IsValid() && BrowserWindow->OnLoadUrl().IsBound()) { FString Method; // We don't support passing anything but the requested URL bOverrideResponse = BrowserWindow->OnLoadUrl().Execute(Method, Url, Response); } } }, TStatId(), NULL, ENamedThreads::GameThread);
718   Объявляет — FAppEventManager::GameThreadTicker Ticker;
719   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnLoadUrl)
722 Если ( bOverrideResponse )
724   Объявляет — FTCHARToUTF8 Converter(*Response);
725   Объявляет — jbyteArray Buffer = JEnv->NewByteArray(Converter.Length());
726   Вызывает JEnv->SetByteArrayRegion(Buffer, 0, Converter.Length(), reinterpret_cast<const jbyte *>(Converter.Get()))
727   Возвращает Buffer
729 Возвращает nullptr
```

<a id="sym-1600991"></a>

## SAndroidWebBrowserWidget::HandleShouldInterceptRequest::__anon7997bbfb0602

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 672 · function

```
SAndroidWebBrowserWidget::HandleShouldInterceptRequest::__anon7997bbfb0602()
```

Лямбда AST · строки 672–700

```
671 Захват лямбды — [Url, Position, this]
673 Если (WebBrowserWindowPtr.IsValid())
675   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
676   Если (BrowserWindow.IsValid())
678     Объявляет — FString Origin = Url.Left(Position);
679     Объявляет — FString Message = Url.RightChop(Position + FMobileJSScripting::JSMessageTag.Len());
681     Объявляет — TArray<FString> Params;
682     Вызывает Message.ParseIntoArray(Params, TEXT("/"), false)
683     Если (Params.Num() > 0)
685       Цикл — for (int I = 0; I < Params.Num(); I++)
687         Записывает в Params[I] значение FPlatformHttp::UrlDecode(Params[I])
690       Объявляет — FString Command = Params[0];
691       Вызывает Params.RemoveAt(0, 1)
692       Вызывает BrowserWindow->OnJsMessageReceived(Command, Params, Origin)
694     Иначе
696       Вызывает GLog->Logf(ELogVerbosity::Error, TEXT("Invalid message from browser view: %s"), *Message)
```

<a id="sym-1600992"></a>

## SAndroidWebBrowserWidget::HandleShouldInterceptRequest::__anon7997bbfb0702

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 706 · function

```
SAndroidWebBrowserWidget::HandleShouldInterceptRequest::__anon7997bbfb0702()
```

Лямбда AST · строки 706–716

```
705 Захват лямбды — [&]
707 Если (WebBrowserWindowPtr.IsValid())
709   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
710   Если (BrowserWindow.IsValid() && BrowserWindow->OnLoadUrl().IsBound())
712     Объявляет — FString Method;
713     Записывает в bOverrideResponse значение BrowserWindow->OnLoadUrl().Execute(Method, Url, Response)
```

<a id="sym-1600993"></a>

## SAndroidWebBrowserWidget::HandleShouldOverrideUrlLoading

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 732 · function

```
bool SAndroidWebBrowserWidget::HandleShouldOverrideUrlLoading(jstring JUrl)
```

AST · строки 732–761

```
734 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
736 Объявляет — FString Url = FJavaHelper::FStringFromParam(JEnv, JUrl);
737 Объявляет — bool Retval = false;
738 Объявляет — FGraphEventRef OnBeforeBrowse = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { if (WebBrowserWindowPtr.IsValid()) { TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin(); if (BrowserWindow.IsValid()) { if (BrowserWindow->OnBeforeBrowse().IsBound()) { FWebNavigationRequest RequestDetails; RequestDetails.bIsRedirect = false; RequestDetails.bIsMainFrame = true; // shouldOverrideUrlLoading is only called on the main frame Retval = BrowserWindow->OnBeforeBrowse().Execute(Url, RequestDetails); } } } }, TStatId(), NULL, ENamedThreads::GameThread);
757 Объявляет — FAppEventManager::GameThreadTicker Ticker;
758 Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnBeforeBrowse)
760 Возвращает Retval
```

<a id="sym-1600994"></a>

## SAndroidWebBrowserWidget::HandleShouldOverrideUrlLoading::__anon7997bbfb0802

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 739 · function

```
SAndroidWebBrowserWidget::HandleShouldOverrideUrlLoading::__anon7997bbfb0802()
```

Лямбда AST · строки 739–755

```
738 Захват лямбды — [&]
740 Если (WebBrowserWindowPtr.IsValid())
742   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
743   Если (BrowserWindow.IsValid())
745     Если (BrowserWindow->OnBeforeBrowse().IsBound())
747       Объявляет — FWebNavigationRequest RequestDetails;
748       Записывает в RequestDetails.bIsRedirect значение false
749       Записывает в RequestDetails.bIsMainFrame значение true
751       Записывает в Retval значение BrowserWindow->OnBeforeBrowse().Execute(Url, RequestDetails)
```

<a id="sym-1600995"></a>

## SAndroidWebBrowserWidget::HandleJsDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 763 · function

```
bool SAndroidWebBrowserWidget::HandleJsDialog(TSharedPtr<IWebBrowserDialog> & Dialog)
```

AST · строки 763–800

```
765 Объявляет — bool Retval = false;
766 Объявляет — FGraphEventRef OnShowDialog = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { if (WebBrowserWindowPtr.IsValid()) { TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin(); if (BrowserWindow.IsValid() && BrowserWindow->OnShowDialog().IsBound()) { EWebBrowserDialogEventResponse EventResponse = BrowserWindow->OnShowDialog().Execute(TWeakPtr<IWebBrowserDialog>(Dialog)); switch (EventResponse) { case EWebBrowserDialogEventResponse::Handled: Retval = true; break; case EWebBrowserDialogEventResponse::Continue: Dialog->Continue(true, (Dialog->GetType() == EWebBrowserDialogType::Prompt) ? Dialog->GetDefaultPrompt() : FText::GetEmpty()); Retval = true; break; case EWebBrowserDialogEventResponse::Ignore: Dialog->Continue(false); Retval = true; break; case EWebBrowserDialogEventResponse::Unhandled: default: Retval = false; break; } } } }, TStatId(), NULL, ENamedThreads::GameThread);
796 Объявляет — FAppEventManager::GameThreadTicker Ticker;
797 Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnShowDialog)
799 Возвращает Retval
```

<a id="sym-1600996"></a>

## SAndroidWebBrowserWidget::HandleJsDialog::__anon7997bbfb0902

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 767 · function

```
SAndroidWebBrowserWidget::HandleJsDialog::__anon7997bbfb0902()
```

Лямбда AST · строки 767–794

```
766 Захват лямбды — [&]
768 Если (WebBrowserWindowPtr.IsValid())
770   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
771   Если (BrowserWindow.IsValid() && BrowserWindow->OnShowDialog().IsBound())
773     Объявляет — EWebBrowserDialogEventResponse EventResponse = BrowserWindow->OnShowDialog().Execute(TWeakPtr<IWebBrowserDialog>(Dialog));
774     Выбор ветви — switch (EventResponse)
776       Ветка EWebBrowserDialogEventResponse::Handled
777         Записывает в Retval значение true
778         Выходит из ближайшего цикла или switch — break;
779       Ветка EWebBrowserDialogEventResponse::Continue
780         Вызывает Dialog->Continue(true, (Dialog->GetType() == EWebBrowserDialogType::Prompt) ? Dialog->GetDefaultPrompt() : FText::GetEmpty())
781         Записывает в Retval значение true
782         Выходит из ближайшего цикла или switch — break;
783       Ветка EWebBrowserDialogEventResponse::Ignore
784         Вызывает Dialog->Continue(false)
785         Записывает в Retval значение true
786         Выходит из ближайшего цикла или switch — break;
787       Ветка EWebBrowserDialogEventResponse::Unhandled
788       Ветка default
789         Записывает в Retval значение false
790         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1600997"></a>

## SAndroidWebBrowserWidget::HandleReceivedTitle

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 802 · function

```
void SAndroidWebBrowserWidget::HandleReceivedTitle(jstring JTitle)
```

AST · строки 802–822

```
804 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
806 Объявляет — FString Title = FJavaHelper::FStringFromParam(JEnv, JTitle);
808 Если (WebBrowserWindowPtr.IsValid())
810   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
811   Если (BrowserWindow.IsValid())
813     Объявляет — FGraphEventRef OnSetTitle = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { BrowserWindow->SetTitle(Title); }, TStatId(), NULL, ENamedThreads::GameThread);
818     Объявляет — FAppEventManager::GameThreadTicker Ticker;
819     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnSetTitle)
```

<a id="sym-1600998"></a>

## SAndroidWebBrowserWidget::HandleReceivedTitle::__anon7997bbfb0a02

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 814 · function

```
SAndroidWebBrowserWidget::HandleReceivedTitle::__anon7997bbfb0a02()
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [&]
815 Вызывает BrowserWindow->SetTitle(Title)
```

<a id="sym-1600999"></a>

## SAndroidWebBrowserWidget::HandlePageLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 824 · function

```
void SAndroidWebBrowserWidget::HandlePageLoad(jstring JUrl,bool bIsLoading,int InHistorySize,int InHistoryPosition)
```

AST · строки 824–846

```
826 Записывает в HistorySize значение InHistorySize
827 Записывает в HistoryPosition значение InHistoryPosition
829 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
831 Объявляет — FString Url = FJavaHelper::FStringFromParam(JEnv, JUrl);
832 Если (WebBrowserWindowPtr.IsValid())
834   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
835   Если (BrowserWindow.IsValid())
837     Объявляет — FGraphEventRef OnNotifyDocumentLoadingStateChange = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { BrowserWindow->NotifyDocumentLoadingStateChange(Url, bIsLoading); }, TStatId(), NULL, ENamedThreads::GameThread);
842     Объявляет — FAppEventManager::GameThreadTicker Ticker;
843     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnNotifyDocumentLoadingStateChange)
```

<a id="sym-1601000"></a>

## SAndroidWebBrowserWidget::HandlePageLoad::__anon7997bbfb0b02

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 838 · function

```
SAndroidWebBrowserWidget::HandlePageLoad::__anon7997bbfb0b02()
```

Лямбда AST · строки 838–840

```
837 Захват лямбды — [&]
839 Вызывает BrowserWindow->NotifyDocumentLoadingStateChange(Url, bIsLoading)
```

