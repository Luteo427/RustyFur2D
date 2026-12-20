# Записи 1954001–1955000

[По модулям](README.md) · [Предыдущий том](symbols-1954.md) · [Следующий том](symbols-1956.md)

<a id="sym-1954001"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18261 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2(const ImageSubresource2 & subresource) const
```

AST · строки 18261–18274

```
18263 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout2 && "Function <vkGetImageSubresourceLayout2> requires <VK_EXT_host_image_copy> or <VK_EXT_image_compression_control> or <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
18267 Объявляет — SubresourceLayout2 layout;
18268 Вызывает getDispatcher()->vkGetImageSubresourceLayout2( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource2 *>( &subresource ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
18273 Возвращает layout
```

<a id="sym-1954002"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18280 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2(const ImageSubresource2 & subresource) const
```

AST · строки 18280–18294

```
18282 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout2 && "Function <vkGetImageSubresourceLayout2> requires <VK_EXT_host_image_copy> or <VK_EXT_image_compression_control> or <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
18286 Объявляет — StructureChain<X, Y, Z...> structureChain;
18287 Объявляет — SubresourceLayout2 & layout = structureChain.template get<SubresourceLayout2>();
18288 Вызывает getDispatcher()->vkGetImageSubresourceLayout2( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource2 *>( &subresource ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
18293 Возвращает structureChain
```

<a id="sym-1954003"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18297 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImage(const CopyMemoryToImageInfo & copyMemoryToImageInfo) const
```

AST · строки 18297–18306

```
18299 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyMemoryToImage && "Function <vkCopyMemoryToImage> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
18301 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyMemoryToImage( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCopyMemoryToImageInfo *>( &copyMemoryToImageInfo ) ) );
18303 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyMemoryToImage" )
18305 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954004"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18309 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemory(const CopyImageToMemoryInfo & copyImageToMemoryInfo) const
```

AST · строки 18309–18318

```
18311 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyImageToMemory && "Function <vkCopyImageToMemory> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
18313 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyImageToMemory( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCopyImageToMemoryInfo *>( &copyImageToMemoryInfo ) ) );
18315 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyImageToMemory" )
18317 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954005"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18321 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImage(const CopyImageToImageInfo & copyImageToImageInfo) const
```

AST · строки 18321–18330

```
18323 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyImageToImage && "Function <vkCopyImageToImage> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
18325 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyImageToImage( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCopyImageToImageInfo *>( &copyImageToImageInfo ) ) );
18327 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyImageToImage" )
18329 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954006"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18334 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayout(ArrayProxy<const HostImageLayoutTransitionInfo> const & transitions) const
```

AST · строки 18334–18344

```
18336 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkTransitionImageLayout && "Function <vkTransitionImageLayout> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
18339 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkTransitionImageLayout( static_cast<VkDevice>( m_device ), transitions.size(), reinterpret_cast<const VkHostImageLayoutTransitionInfo *>( transitions.data() ) ) );
18341 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::transitionImageLayout" )
18343 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954007"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18347 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,ArrayProxy<const WriteDescriptorSet> const & descriptorWrites) const
```

AST · строки 18347–18360

```
18352 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSet && "Function <vkCmdPushDescriptorSet> requires <VK_KHR_push_descriptor> or <VK_VERSION_1_4>" )
18354 Вызывает getDispatcher()->vkCmdPushDescriptorSet( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipelineLayout>( layout ), set, descriptorWrites.size(), reinterpret_cast<const VkWriteDescriptorSet *>( descriptorWrites.data() ) )
```

<a id="sym-1954008"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18365 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,DataType const & data) const
```

AST · строки 18365–18379

```
18370 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSetWithTemplate && "Function <vkCmdPushDescriptorSetWithTemplate> requires <VK_KHR_descriptor_update_template> or <VK_KHR_push_descriptor> or <VK_VERSION_1_4>" )
18374 Вызывает getDispatcher()->vkCmdPushDescriptorSetWithTemplate( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDescriptorUpdateTemplate>( descriptorUpdateTemplate ), static_cast<VkPipelineLayout>( layout ), set, reinterpret_cast<const void *>( &data ) )
```

<a id="sym-1954009"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18382 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2(const BindDescriptorSetsInfo & bindDescriptorSetsInfo) const
```

Границы Ctags · строки 18382–18389

```
18384 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindDescriptorSets2 && "Function <vkCmdBindDescriptorSets2> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
18387 Вызывает getDispatcher()->vkCmdBindDescriptorSets2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBindDescriptorSetsInfo *>( &bindDescriptorSetsInfo ) )
```

<a id="sym-1954010"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18392 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2(const PushConstantsInfo & pushConstantsInfo) const
```

Границы Ctags · строки 18392–18398

```
18394 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushConstants2 && "Function <vkCmdPushConstants2> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
18396 Вызывает getDispatcher()->vkCmdPushConstants2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushConstantsInfo *>( &pushConstantsInfo ) )
```

<a id="sym-1954011"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18401 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2(const PushDescriptorSetInfo & pushDescriptorSetInfo) const
```

Границы Ctags · строки 18401–18407

```
18403 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSet2 && "Function <vkCmdPushDescriptorSet2> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
18405 Вызывает getDispatcher()->vkCmdPushDescriptorSet2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushDescriptorSetInfo *>( &pushDescriptorSetInfo ) )
```

<a id="sym-1954012"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18412 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2(const PushDescriptorSetWithTemplateInfo & pushDescriptorSetWithTemplateInfo) const
```

AST · строки 18412–18419

```
18414 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSetWithTemplate2 && "Function <vkCmdPushDescriptorSetWithTemplate2> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
18417 Вызывает getDispatcher()->vkCmdPushDescriptorSetWithTemplate2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushDescriptorSetWithTemplateInfo *>( &pushDescriptorSetWithTemplateInfo ) )
```

<a id="sym-1954013"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStipple

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18422 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStipple(uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

Границы Ctags · строки 18422–18428

```
18424 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLineStipple && "Function <vkCmdSetLineStipple> requires <VK_EXT_line_rasterization> or <VK_KHR_line_rasterization> or <VK_VERSION_1_4>" )
18427 Вызывает getDispatcher()->vkCmdSetLineStipple( static_cast<VkCommandBuffer>( m_commandBuffer ), lineStippleFactor, lineStipplePattern )
```

<a id="sym-1954014"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18432 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,DeviceSize size,IndexType indexType) const
```

AST · строки 18432–18441

```
18434 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindIndexBuffer2 && "Function <vkCmdBindIndexBuffer2> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
18436 Вызывает getDispatcher()->vkCmdBindIndexBuffer2( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkDeviceSize>( size ), static_cast<VkIndexType>( indexType ) )
```

<a id="sym-1954015"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18445 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Extent2D VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularity(const RenderingAreaInfo & renderingAreaInfo) const
```

AST · строки 18445–18456

```
18447 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRenderingAreaGranularity && "Function <vkGetRenderingAreaGranularity> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
18450 Объявляет — Extent2D granularity;
18451 Вызывает getDispatcher()->vkGetRenderingAreaGranularity( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkRenderingAreaInfo *>( &renderingAreaInfo ), reinterpret_cast<VkExtent2D *>( &granularity ) )
18455 Возвращает granularity
```

<a id="sym-1954016"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18460 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations(const RenderingAttachmentLocationInfo & locationInfo) const
```

Границы Ctags · строки 18460–18467

```
18462 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRenderingAttachmentLocations && "Function <vkCmdSetRenderingAttachmentLocations> requires <VK_KHR_dynamic_rendering_local_read> or <VK_VERSION_1_4>" )
18465 Вызывает getDispatcher()->vkCmdSetRenderingAttachmentLocations( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingAttachmentLocationInfo *>( &locationInfo ) )
```

<a id="sym-1954017"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18472 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices(const RenderingInputAttachmentIndexInfo & inputAttachmentIndexInfo) const
```

AST · строки 18472–18479

```
18474 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRenderingInputAttachmentIndices && "Function <vkCmdSetRenderingInputAttachmentIndices> requires <VK_KHR_dynamic_rendering_local_read> or <VK_VERSION_1_4>" )
18477 Вызывает getDispatcher()->vkCmdSetRenderingInputAttachmentIndices( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingInputAttachmentIndexInfo *>( &inputAttachmentIndexInfo ) )
```

<a id="sym-1954018"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18486 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Bool32>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceSupportKHR(uint32_t queueFamilyIndex,VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 18486–18498

```
18488 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceSupportKHR && "Function <vkGetPhysicalDeviceSurfaceSupportKHR> requires <VK_KHR_surface>" )
18490 Объявляет — Bool32 supported;
18491 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceSupportKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, static_cast<VkSurfaceKHR>( surface ), reinterpret_cast<VkBool32 *>( &supported ) ) );
18495 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceSupportKHR" )
18497 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( supported ) )
```

<a id="sym-1954019"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18503 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilitiesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 18503–18516

```
18505 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilitiesKHR && "Function <vkGetPhysicalDeviceSurfaceCapabilitiesKHR> requires <VK_KHR_surface>" )
18508 Объявляет — SurfaceCapabilitiesKHR surfaceCapabilities;
18509 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilitiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), reinterpret_cast<VkSurfaceCapabilitiesKHR *>( &surfaceCapabilities ) ) );
18513 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceCapabilitiesKHR" )
18515 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( surfaceCapabilities ) )
```

<a id="sym-1954020"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormatsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18521 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<SurfaceFormatKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormatsKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 18521–18549

```
18523 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceFormatsKHR && "Function <vkGetPhysicalDeviceSurfaceFormatsKHR> requires <VK_KHR_surface>" )
18525 Объявляет — std::vector<SurfaceFormatKHR> surfaceFormats;
18526 Объявляет — uint32_t surfaceFormatCount;
18527 Объявляет — Result result;
18528 Тело цикла — do
18530   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceFormatsKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), &surfaceFormatCount, nullptr ) )
18532   Если ( ( result == Result::eSuccess ) && surfaceFormatCount )
18534     Вызывает surfaceFormats.resize( surfaceFormatCount )
18535     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceFormatsKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), &surfaceFormatCount, reinterpret_cast<VkSurfaceFormatKHR *>( surfaceFormats.data() ) ) )
18528 Условие продолжения — ( result == Result::eIncomplete )
18542 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceFormatsKHR" )
18543 Вызывает VULKAN_HPP_ASSERT( surfaceFormatCount <= surfaceFormats.size() )
18544 Если ( surfaceFormatCount < surfaceFormats.size() )
18546   Вызывает surfaceFormats.resize( surfaceFormatCount )
18548 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( surfaceFormats ) )
```

<a id="sym-1954021"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfacePresentModesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18554 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PresentModeKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfacePresentModesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 18554–18583

```
18556 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfacePresentModesKHR && "Function <vkGetPhysicalDeviceSurfacePresentModesKHR> requires <VK_KHR_surface>" )
18559 Объявляет — std::vector<PresentModeKHR> presentModes;
18560 Объявляет — uint32_t presentModeCount;
18561 Объявляет — Result result;
18562 Тело цикла — do
18564   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfacePresentModesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), &presentModeCount, nullptr ) )
18566   Если ( ( result == Result::eSuccess ) && presentModeCount )
18568     Вызывает presentModes.resize( presentModeCount )
18569     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfacePresentModesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), &presentModeCount, reinterpret_cast<VkPresentModeKHR *>( presentModes.data() ) ) )
18562 Условие продолжения — ( result == Result::eIncomplete )
18576 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfacePresentModesKHR" )
18577 Вызывает VULKAN_HPP_ASSERT( presentModeCount <= presentModes.size() )
18578 Если ( presentModeCount < presentModes.size() )
18580   Вызывает presentModes.resize( presentModeCount )
18582 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( presentModes ) )
```

<a id="sym-1954022"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18589 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SwapchainKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSwapchainKHR(SwapchainCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 18589–18601

```
18592 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSwapchainKHR && "Function <vkCreateSwapchainKHR> requires <VK_KHR_swapchain>" )
18594 Объявляет — VULKAN_HPP_NAMESPACE::SwapchainKHR swapchain;
18595 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSwapchainKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSwapchainCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSwapchainKHR *>( &swapchain ) ) );
18599 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSwapchainKHR" )
18600 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SwapchainKHR( *this, *reinterpret_cast<VkSwapchainKHR *>( &swapchain ), allocator ) )
```

<a id="sym-1954023"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getImages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18604 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<VULKAN_HPP_NAMESPACE::Image>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getImages() const
```

Границы Ctags · строки 18604–18631

```
18606 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSwapchainImagesKHR && "Function <vkGetSwapchainImagesKHR> requires <VK_KHR_swapchain>" )
18608 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Image> swapchainImages;
18609 Объявляет — uint32_t swapchainImageCount;
18610 Объявляет — Result result;
18611 Тело цикла — do
18613   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetSwapchainImagesKHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), &swapchainImageCount, nullptr ) )
18615   Если ( ( result == Result::eSuccess ) && swapchainImageCount )
18617     Вызывает swapchainImages.resize( swapchainImageCount )
18618     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetSwapchainImagesKHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), &swapchainImageCount, reinterpret_cast<VkImage *>( swapchainImages.data() ) ) )
18611 Условие продолжения — ( result == Result::eIncomplete )
18624 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getImages" )
18625 Вызывает VULKAN_HPP_ASSERT( swapchainImageCount <= swapchainImages.size() )
18626 Если ( swapchainImageCount < swapchainImages.size() )
18628   Вызывает swapchainImages.resize( swapchainImageCount )
18630 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( swapchainImages ) )
```

<a id="sym-1954024"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::acquireNextImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18635 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<uint32_t> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::acquireNextImage(uint64_t timeout,VULKAN_HPP_NAMESPACE::Semaphore semaphore,VULKAN_HPP_NAMESPACE::Fence fence) const
```

AST · строки 18635–18659

```
18637 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireNextImageKHR && "Function <vkAcquireNextImageKHR> requires <VK_KHR_swapchain>" )
18639 Объявляет — uint32_t imageIndex;
18640 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireNextImageKHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), timeout, static_cast<VkSemaphore>( semaphore ), static_cast<VkFence>( fence ), &imageIndex ) );
18647 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
18648   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::acquireNextImage", { Result::eSuccess, Result::eTimeout, Result::eNotReady, Result::eSuboptimalKHR, Result::eErrorOutOfDateKHR } )
18652   Ветка препроцессора — # else
18653     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::acquireNextImage", { Result::eSuccess, Result::eTimeout, Result::eNotReady, Result::eSuboptimalKHR } )
18658 Возвращает ResultValue<uint32_t>( result, std::move( imageIndex ) )
```

<a id="sym-1954025"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::presentKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18662 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::presentKHR(const PresentInfoKHR & presentInfo) const
```

AST · строки 18662–18677

```
18664 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueuePresentKHR && "Function <vkQueuePresentKHR> requires <VK_KHR_swapchain>" )
18666 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueuePresentKHR( static_cast<VkQueue>( m_queue ), reinterpret_cast<const VkPresentInfoKHR *>( &presentInfo ) ) );
18669 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
18670   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::presentKHR", { Result::eSuccess, Result::eSuboptimalKHR, Result::eErrorOutOfDateKHR } )
18672   Ветка препроцессора — # else
18673     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::presentKHR", { Result::eSuccess, Result::eSuboptimalKHR } )
18676 Возвращает static_cast<Result>( result )
```

<a id="sym-1954026"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPresentCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18681 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DeviceGroupPresentCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPresentCapabilitiesKHR() const
```

Границы Ctags · строки 18681–18692

```
18683 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceGroupPresentCapabilitiesKHR && "Function <vkGetDeviceGroupPresentCapabilitiesKHR> requires <VK_KHR_device_group> or <VK_KHR_swapchain>" )
18686 Объявляет — DeviceGroupPresentCapabilitiesKHR deviceGroupPresentCapabilities;
18687 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDeviceGroupPresentCapabilitiesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<VkDeviceGroupPresentCapabilitiesKHR *>( &deviceGroupPresentCapabilities ) ) );
18689 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getGroupPresentCapabilitiesKHR" )
18691 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( deviceGroupPresentCapabilities ) )
```

<a id="sym-1954027"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18697 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DeviceGroupPresentModeFlagsKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 18697–18708

```
18699 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceGroupSurfacePresentModesKHR && "Function <vkGetDeviceGroupSurfacePresentModesKHR> requires <VK_KHR_device_group> or <VK_KHR_swapchain>" )
18702 Объявляет — DeviceGroupPresentModeFlagsKHR modes;
18703 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDeviceGroupSurfacePresentModesKHR( static_cast<VkDevice>( m_device ), static_cast<VkSurfaceKHR>( surface ), reinterpret_cast<VkDeviceGroupPresentModeFlagsKHR *>( &modes ) ) );
18705 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getGroupSurfacePresentModesKHR" )
18707 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( modes ) )
```

<a id="sym-1954028"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getPresentRectanglesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18713 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Rect2D>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getPresentRectanglesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 18713–18741

```
18715 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDevicePresentRectanglesKHR && "Function <vkGetPhysicalDevicePresentRectanglesKHR> requires <VK_KHR_device_group> or <VK_KHR_swapchain>" )
18718 Объявляет — std::vector<Rect2D> rects;
18719 Объявляет — uint32_t rectCount;
18720 Объявляет — Result result;
18721 Тело цикла — do
18723   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDevicePresentRectanglesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), &rectCount, nullptr ) )
18725   Если ( ( result == Result::eSuccess ) && rectCount )
18727     Вызывает rects.resize( rectCount )
18728     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDevicePresentRectanglesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), &rectCount, reinterpret_cast<VkRect2D *>( rects.data() ) ) )
18721 Условие продолжения — ( result == Result::eIncomplete )
18734 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getPresentRectanglesKHR" )
18735 Вызывает VULKAN_HPP_ASSERT( rectCount <= rects.size() )
18736 Если ( rectCount < rects.size() )
18738   Вызывает rects.resize( rectCount )
18740 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( rects ) )
```

<a id="sym-1954029"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireNextImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18744 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<uint32_t> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireNextImage2KHR(const AcquireNextImageInfoKHR & acquireInfo) const
```

Границы Ctags · строки 18744–18764

```
18746 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireNextImage2KHR && "Function <vkAcquireNextImage2KHR> requires <VK_KHR_device_group> or <VK_KHR_swapchain>" )
18748 Объявляет — uint32_t imageIndex;
18749 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireNextImage2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAcquireNextImageInfoKHR *>( &acquireInfo ), &imageIndex ) );
18752 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
18753   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::acquireNextImage2KHR", { Result::eSuccess, Result::eTimeout, Result::eNotReady, Result::eSuboptimalKHR, Result::eErrorOutOfDateKHR } )
18757   Ветка препроцессора — # else
18758     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::acquireNextImage2KHR", { Result::eSuccess, Result::eTimeout, Result::eNotReady, Result::eSuboptimalKHR } )
18763 Возвращает ResultValue<uint32_t>( result, std::move( imageIndex ) )
```

<a id="sym-1954030"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18770 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayPropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPropertiesKHR() const
```

Границы Ctags · строки 18770–18796

```
18772 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceDisplayPropertiesKHR && "Function <vkGetPhysicalDeviceDisplayPropertiesKHR> requires <VK_KHR_display>" )
18775 Объявляет — std::vector<DisplayPropertiesKHR> properties;
18776 Объявляет — uint32_t propertyCount;
18777 Объявляет — Result result;
18778 Тело цикла — do
18780   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
18782   Если ( ( result == Result::eSuccess ) && propertyCount )
18784     Вызывает properties.resize( propertyCount )
18785     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkDisplayPropertiesKHR *>( properties.data() ) ) )
18778 Условие продолжения — ( result == Result::eIncomplete )
18789 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDisplayPropertiesKHR" )
18790 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
18791 Если ( propertyCount < properties.size() )
18793   Вызывает properties.resize( propertyCount )
18795 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954031"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlanePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18801 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayPlanePropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlanePropertiesKHR() const
```

AST · строки 18801–18827

```
18803 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceDisplayPlanePropertiesKHR && "Function <vkGetPhysicalDeviceDisplayPlanePropertiesKHR> requires <VK_KHR_display>" )
18806 Объявляет — std::vector<DisplayPlanePropertiesKHR> properties;
18807 Объявляет — uint32_t propertyCount;
18808 Объявляет — Result result;
18809 Тело цикла — do
18811   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayPlanePropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
18813   Если ( ( result == Result::eSuccess ) && propertyCount )
18815     Вызывает properties.resize( propertyCount )
18816     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayPlanePropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkDisplayPlanePropertiesKHR *>( properties.data() ) ) )
18809 Условие продолжения — ( result == Result::eIncomplete )
18820 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDisplayPlanePropertiesKHR" )
18821 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
18822 Если ( propertyCount < properties.size() )
18824   Вызывает properties.resize( propertyCount )
18826 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954032"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneSupportedDisplaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18832 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneSupportedDisplaysKHR(uint32_t planeIndex) const
```

AST · строки 18832–18862

```
18834 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDisplayPlaneSupportedDisplaysKHR && "Function <vkGetDisplayPlaneSupportedDisplaysKHR> requires <VK_KHR_display>" )
18837 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::DisplayKHR> displays;
18838 Объявляет — uint32_t displayCount;
18839 Объявляет — Result result;
18840 Тело цикла — do
18842   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayPlaneSupportedDisplaysKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), planeIndex, &displayCount, nullptr ) )
18844   Если ( ( result == Result::eSuccess ) && displayCount )
18846     Вызывает displays.resize( displayCount )
18847     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayPlaneSupportedDisplaysKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), planeIndex, &displayCount, reinterpret_cast<VkDisplayKHR *>( displays.data() ) ) )
18840 Условие продолжения — ( result == Result::eIncomplete )
18851 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDisplayPlaneSupportedDisplaysKHR" )
18852 Объявляет — std::vector<DisplayKHR> displaysRAII;
18853 Если ( result == Result::eSuccess )
18855   Вызывает displaysRAII.reserve( displays.size() )
18856   Перебор — for ( auto & display : displays )
18858     Вызывает displaysRAII.emplace_back( *this, *reinterpret_cast<VkDisplayKHR *>( &display ) )
18861 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( displaysRAII ) )
```

<a id="sym-1954033"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18866 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayModePropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties() const
```

Границы Ctags · строки 18866–18893

```
18868 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDisplayModePropertiesKHR && "Function <vkGetDisplayModePropertiesKHR> requires <VK_KHR_display>" )
18870 Объявляет — std::vector<DisplayModePropertiesKHR> properties;
18871 Объявляет — uint32_t propertyCount;
18872 Объявляет — Result result;
18873 Тело цикла — do
18875   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayModePropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), &propertyCount, nullptr ) )
18877   Если ( ( result == Result::eSuccess ) && propertyCount )
18879     Вызывает properties.resize( propertyCount )
18880     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayModePropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), &propertyCount, reinterpret_cast<VkDisplayModePropertiesKHR *>( properties.data() ) ) )
18873 Условие продолжения — ( result == Result::eIncomplete )
18886 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DisplayKHR::getModeProperties" )
18887 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
18888 Если ( propertyCount < properties.size() )
18890   Вызывает properties.resize( propertyCount )
18892 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954034"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::createMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18897 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DisplayModeKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::createMode(DisplayModeCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 18897–18910

```
18900 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDisplayModeKHR && "Function <vkCreateDisplayModeKHR> requires <VK_KHR_display>" )
18902 Объявляет — VULKAN_HPP_NAMESPACE::DisplayModeKHR mode;
18903 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDisplayModeKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), reinterpret_cast<const VkDisplayModeCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDisplayModeKHR *>( &mode ) ) );
18908 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DisplayKHR::createMode" )
18909 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DisplayModeKHR( *this, *reinterpret_cast<VkDisplayModeKHR *>( &mode ) ) )
```

<a id="sym-1954035"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::getDisplayPlaneCapabilities

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18915 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DisplayPlaneCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::getDisplayPlaneCapabilities(uint32_t planeIndex) const
```

AST · строки 18915–18928

```
18917 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDisplayPlaneCapabilitiesKHR && "Function <vkGetDisplayPlaneCapabilitiesKHR> requires <VK_KHR_display>" )
18919 Объявляет — DisplayPlaneCapabilitiesKHR capabilities;
18920 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDisplayPlaneCapabilitiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayModeKHR>( m_displayModeKHR ), planeIndex, reinterpret_cast<VkDisplayPlaneCapabilitiesKHR *>( &capabilities ) ) );
18925 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DisplayModeKHR::getDisplayPlaneCapabilities" )
18927 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( capabilities ) )
```

<a id="sym-1954036"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDisplayPlaneSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18933 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDisplayPlaneSurfaceKHR(DisplaySurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 18933–18946

```
18936 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDisplayPlaneSurfaceKHR && "Function <vkCreateDisplayPlaneSurfaceKHR> requires <VK_KHR_display>" )
18938 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
18939 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDisplayPlaneSurfaceKHR( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkDisplaySurfaceCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
18944 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createDisplayPlaneSurfaceKHR" )
18945 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954037"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18952 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<SwapchainKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainsKHR(ArrayProxy<SwapchainCreateInfoKHR> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 18952–18974

```
18954 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSharedSwapchainsKHR && "Function <vkCreateSharedSwapchainsKHR> requires <VK_KHR_display_swapchain>" )
18956 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::SwapchainKHR> swapchains( createInfos.size() );
18957 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSharedSwapchainsKHR( static_cast<VkDevice>( m_device ), createInfos.size(), reinterpret_cast<const VkSwapchainCreateInfoKHR *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSwapchainKHR *>( swapchains.data() ) ) );
18963 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSharedSwapchainsKHR" )
18964 Объявляет — std::vector<SwapchainKHR> swapchainsRAII;
18965 Если ( result == Result::eSuccess )
18967   Вызывает swapchainsRAII.reserve( swapchains.size() )
18968   Перебор — for ( auto & swapchain : swapchains )
18970     Вызывает swapchainsRAII.emplace_back( *this, *reinterpret_cast<VkSwapchainKHR *>( &swapchain ), allocator )
18973 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( swapchainsRAII ) )
```

<a id="sym-1954038"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18978 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SwapchainKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainKHR(SwapchainCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 18978–18991

```
18981 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSharedSwapchainsKHR && "Function <vkCreateSharedSwapchainsKHR> requires <VK_KHR_display_swapchain>" )
18983 Объявляет — VULKAN_HPP_NAMESPACE::SwapchainKHR swapchain;
18984 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSharedSwapchainsKHR( static_cast<VkDevice>( m_device ), 1, reinterpret_cast<const VkSwapchainCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSwapchainKHR *>( &swapchain ) ) );
18989 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSharedSwapchainKHR" )
18990 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SwapchainKHR( *this, *reinterpret_cast<VkSwapchainKHR *>( &swapchain ), allocator ) )
```

<a id="sym-1954039"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createXlibSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18998 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createXlibSurfaceKHR(XlibSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 18998–19010

```
19001 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateXlibSurfaceKHR && "Function <vkCreateXlibSurfaceKHR> requires <VK_KHR_xlib_surface>" )
19003 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
19004 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateXlibSurfaceKHR( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkXlibSurfaceCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
19008 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createXlibSurfaceKHR" )
19009 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954040"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXlibPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19014 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXlibPresentationSupportKHR(uint32_t queueFamilyIndex,Display & dpy,VisualID visualID) const
```

AST · строки 19014–19025

```
19018 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceXlibPresentationSupportKHR && "Function <vkGetPhysicalDeviceXlibPresentationSupportKHR> requires <VK_KHR_xlib_surface>" )
19021 Объявляет — VkBool32 result = getDispatcher()->vkGetPhysicalDeviceXlibPresentationSupportKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &dpy, visualID );
19024 Возвращает static_cast<Bool32>( result )
```

<a id="sym-1954041"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createXcbSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19033 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createXcbSurfaceKHR(XcbSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19033–19045

```
19036 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateXcbSurfaceKHR && "Function <vkCreateXcbSurfaceKHR> requires <VK_KHR_xcb_surface>" )
19038 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
19039 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateXcbSurfaceKHR( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkXcbSurfaceCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
19043 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createXcbSurfaceKHR" )
19044 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954042"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXcbPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19049 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXcbPresentationSupportKHR(uint32_t queueFamilyIndex,xcb_connection_t & connection,xcb_visualid_t visual_id) const
```

AST · строки 19049–19060

```
19053 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceXcbPresentationSupportKHR && "Function <vkGetPhysicalDeviceXcbPresentationSupportKHR> requires <VK_KHR_xcb_surface>" )
19056 Объявляет — VkBool32 result = getDispatcher()->vkGetPhysicalDeviceXcbPresentationSupportKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &connection, visual_id );
19059 Возвращает static_cast<Bool32>( result )
```

<a id="sym-1954043"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createWaylandSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19068 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createWaylandSurfaceKHR(WaylandSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19068–19080

```
19071 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateWaylandSurfaceKHR && "Function <vkCreateWaylandSurfaceKHR> requires <VK_KHR_wayland_surface>" )
19073 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
19074 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateWaylandSurfaceKHR( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkWaylandSurfaceCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
19078 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createWaylandSurfaceKHR" )
19079 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954044"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWaylandPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19084 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWaylandPresentationSupportKHR(uint32_t queueFamilyIndex,struct wl_display & display) const
```

AST · строки 19084–19094

```
19087 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceWaylandPresentationSupportKHR && "Function <vkGetPhysicalDeviceWaylandPresentationSupportKHR> requires <VK_KHR_wayland_surface>" )
19090 Объявляет — VkBool32 result = getDispatcher()->vkGetPhysicalDeviceWaylandPresentationSupportKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &display );
19093 Возвращает static_cast<Bool32>( result )
```

<a id="sym-1954045"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createAndroidSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19102 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createAndroidSurfaceKHR(AndroidSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19102–19114

```
19105 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateAndroidSurfaceKHR && "Function <vkCreateAndroidSurfaceKHR> requires <VK_KHR_android_surface>" )
19107 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
19108 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateAndroidSurfaceKHR( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkAndroidSurfaceCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
19112 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createAndroidSurfaceKHR" )
19113 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954046"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createWin32SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19122 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createWin32SurfaceKHR(Win32SurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19122–19134

```
19125 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateWin32SurfaceKHR && "Function <vkCreateWin32SurfaceKHR> requires <VK_KHR_win32_surface>" )
19127 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
19128 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateWin32SurfaceKHR( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkWin32SurfaceCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
19132 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createWin32SurfaceKHR" )
19133 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954047"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWin32PresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19138 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWin32PresentationSupportKHR(uint32_t queueFamilyIndex) const
```

AST · строки 19138–19146

```
19140 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceWin32PresentationSupportKHR && "Function <vkGetPhysicalDeviceWin32PresentationSupportKHR> requires <VK_KHR_win32_surface>" )
19143 Объявляет — VkBool32 result = getDispatcher()->vkGetPhysicalDeviceWin32PresentationSupportKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex );
19145 Возвращает static_cast<Bool32>( result )
```

<a id="sym-1954048"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19154 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DebugReportCallbackEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDebugReportCallbackEXT(DebugReportCallbackCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19154–19168

```
19157 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDebugReportCallbackEXT && "Function <vkCreateDebugReportCallbackEXT> requires <VK_EXT_debug_report>" )
19159 Объявляет — VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT callback;
19160 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDebugReportCallbackEXT( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkDebugReportCallbackCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDebugReportCallbackEXT *>( &callback ) ) );
19165 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createDebugReportCallbackEXT" )
19166 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DebugReportCallbackEXT( *this, *reinterpret_cast<VkDebugReportCallbackEXT *>( &callback ), allocator ) )
```

<a id="sym-1954049"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::debugReportMessageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19171 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::debugReportMessageEXT(DebugReportFlagsEXT flags,DebugReportObjectTypeEXT objectType_,uint64_t object,size_t location,int32_t messageCode,const std::string & layerPrefix,const std::string & message) const
```

AST · строки 19171–19189

```
19179 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDebugReportMessageEXT && "Function <vkDebugReportMessageEXT> requires <VK_EXT_debug_report>" )
19181 Вызывает getDispatcher()->vkDebugReportMessageEXT( static_cast<VkInstance>( m_instance ), static_cast<VkDebugReportFlagsEXT>( flags ), static_cast<VkDebugReportObjectTypeEXT>( objectType_ ), object, location, messageCode, layerPrefix.c_str(), message.c_str() )
```

<a id="sym-1954050"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19195 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectTagEXT(const DebugMarkerObjectTagInfoEXT & tagInfo) const
```

AST · строки 19195–19204

```
19197 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDebugMarkerSetObjectTagEXT && "Function <vkDebugMarkerSetObjectTagEXT> requires <VK_EXT_debug_marker>" )
19199 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkDebugMarkerSetObjectTagEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDebugMarkerObjectTagInfoEXT *>( &tagInfo ) ) );
19201 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::debugMarkerSetObjectTagEXT" )
19203 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954051"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19208 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectNameEXT(const DebugMarkerObjectNameInfoEXT & nameInfo) const
```

AST · строки 19208–19217

```
19210 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDebugMarkerSetObjectNameEXT && "Function <vkDebugMarkerSetObjectNameEXT> requires <VK_EXT_debug_marker>" )
19212 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkDebugMarkerSetObjectNameEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDebugMarkerObjectNameInfoEXT *>( &nameInfo ) ) );
19214 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::debugMarkerSetObjectNameEXT" )
19216 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954052"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerBeginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19220 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerBeginEXT(const DebugMarkerMarkerInfoEXT & markerInfo) const
```

Границы Ctags · строки 19220–19226

```
19222 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDebugMarkerBeginEXT && "Function <vkCmdDebugMarkerBeginEXT> requires <VK_EXT_debug_marker>" )
19224 Вызывает getDispatcher()->vkCmdDebugMarkerBeginEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDebugMarkerMarkerInfoEXT *>( &markerInfo ) )
```

<a id="sym-1954053"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerEndEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19229 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerEndEXT() const
```

Границы Ctags · строки 19229–19234

```
19231 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDebugMarkerEndEXT && "Function <vkCmdDebugMarkerEndEXT> requires <VK_EXT_debug_marker>" )
19233 Вызывает getDispatcher()->vkCmdDebugMarkerEndEXT( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1954054"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerInsertEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19237 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerInsertEXT(const DebugMarkerMarkerInfoEXT & markerInfo) const
```

Границы Ctags · строки 19237–19243

```
19239 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDebugMarkerInsertEXT && "Function <vkCmdDebugMarkerInsertEXT> requires <VK_EXT_debug_marker>" )
19241 Вызывает getDispatcher()->vkCmdDebugMarkerInsertEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDebugMarkerMarkerInfoEXT *>( &markerInfo ) )
```

<a id="sym-1954055"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19248 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR(const VideoProfileInfoKHR * pVideoProfile,VideoCapabilitiesKHR * pCapabilities) const
```

AST · строки 19248–19256

```
19251 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoCapabilitiesKHR && "Function <vkGetPhysicalDeviceVideoCapabilitiesKHR> requires <VK_KHR_video_queue>" )
19253 Возвращает static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoCapabilitiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkVideoProfileInfoKHR *>( pVideoProfile ), reinterpret_cast<VkVideoCapabilitiesKHR *>( pCapabilities ) ) )
```

<a id="sym-1954056"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19261 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<VideoCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR(const VideoProfileInfoKHR & videoProfile) const
```

AST · строки 19261–19274

```
19263 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoCapabilitiesKHR && "Function <vkGetPhysicalDeviceVideoCapabilitiesKHR> requires <VK_KHR_video_queue>" )
19266 Объявляет — VideoCapabilitiesKHR capabilities;
19267 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoCapabilitiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkVideoProfileInfoKHR *>( &videoProfile ), reinterpret_cast<VkVideoCapabilitiesKHR *>( &capabilities ) ) );
19271 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getVideoCapabilitiesKHR" )
19273 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( capabilities ) )
```

<a id="sym-1954057"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19280 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR(const VideoProfileInfoKHR & videoProfile) const
```

AST · строки 19280–19294

```
19282 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoCapabilitiesKHR && "Function <vkGetPhysicalDeviceVideoCapabilitiesKHR> requires <VK_KHR_video_queue>" )
19285 Объявляет — StructureChain<X, Y, Z...> structureChain;
19286 Объявляет — VideoCapabilitiesKHR & capabilities = structureChain.template get<VideoCapabilitiesKHR>();
19287 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoCapabilitiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkVideoProfileInfoKHR *>( &videoProfile ), reinterpret_cast<VkVideoCapabilitiesKHR *>( &capabilities ) ) );
19291 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getVideoCapabilitiesKHR" )
19293 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954058"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19299 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<VideoFormatPropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR(const PhysicalDeviceVideoFormatInfoKHR & videoFormatInfo) const
```

AST · строки 19299–19331

```
19301 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoFormatPropertiesKHR && "Function <vkGetPhysicalDeviceVideoFormatPropertiesKHR> requires <VK_KHR_video_queue>" )
19304 Объявляет — std::vector<VideoFormatPropertiesKHR> videoFormatProperties;
19305 Объявляет — uint32_t videoFormatPropertyCount;
19306 Объявляет — Result result;
19307 Тело цикла — do
19309   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoFormatPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoFormatInfoKHR *>( &videoFormatInfo ), &videoFormatPropertyCount, nullptr ) )
19314   Если ( ( result == Result::eSuccess ) && videoFormatPropertyCount )
19316     Вызывает videoFormatProperties.resize( videoFormatPropertyCount )
19317     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoFormatPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoFormatInfoKHR *>( &videoFormatInfo ), &videoFormatPropertyCount, reinterpret_cast<VkVideoFormatPropertiesKHR *>( videoFormatProperties.data() ) ) )
19307 Условие продолжения — ( result == Result::eIncomplete )
19324 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getVideoFormatPropertiesKHR" )
19325 Вызывает VULKAN_HPP_ASSERT( videoFormatPropertyCount <= videoFormatProperties.size() )
19326 Если ( videoFormatPropertyCount < videoFormatProperties.size() )
19328   Вызывает videoFormatProperties.resize( videoFormatPropertyCount )
19330 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( videoFormatProperties ) )
```

<a id="sym-1954059"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19337 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<StructureChain>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR(const PhysicalDeviceVideoFormatInfoKHR & videoFormatInfo) const
```

AST · строки 19337–19379

```
19339 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoFormatPropertiesKHR && "Function <vkGetPhysicalDeviceVideoFormatPropertiesKHR> requires <VK_KHR_video_queue>" )
19342 Объявляет — std::vector<StructureChain> structureChains;
19343 Объявляет — std::vector<VideoFormatPropertiesKHR> videoFormatProperties;
19344 Объявляет — uint32_t videoFormatPropertyCount;
19345 Объявляет — Result result;
19346 Тело цикла — do
19348   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoFormatPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoFormatInfoKHR *>( &videoFormatInfo ), &videoFormatPropertyCount, nullptr ) )
19353   Если ( ( result == Result::eSuccess ) && videoFormatPropertyCount )
19355     Вызывает structureChains.resize( videoFormatPropertyCount )
19356     Вызывает videoFormatProperties.resize( videoFormatPropertyCount )
19357     Цикл — for ( uint32_t i = 0; i < videoFormatPropertyCount; i++ )
19359       Записывает в videoFormatProperties[i].pNext значение structureChains[i].template get<VideoFormatPropertiesKHR>().pNext
19361     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoFormatPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoFormatInfoKHR *>( &videoFormatInfo ), &videoFormatPropertyCount, reinterpret_cast<VkVideoFormatPropertiesKHR *>( videoFormatProperties.data() ) ) )
19346 Условие продолжения — ( result == Result::eIncomplete )
19368 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getVideoFormatPropertiesKHR" )
19369 Вызывает VULKAN_HPP_ASSERT( videoFormatPropertyCount <= videoFormatProperties.size() )
19370 Если ( videoFormatPropertyCount < videoFormatProperties.size() )
19372   Вызывает structureChains.resize( videoFormatPropertyCount )
19374 Цикл — for ( uint32_t i = 0; i < videoFormatPropertyCount; i++ )
19376   Записывает в structureChains[i].template get<VideoFormatPropertiesKHR>() значение videoFormatProperties[i]
19378 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChains ) )
```

<a id="sym-1954060"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19383 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<VideoSessionKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionKHR(VideoSessionCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19383–19396

```
19386 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateVideoSessionKHR && "Function <vkCreateVideoSessionKHR> requires <VK_KHR_video_queue>" )
19388 Объявляет — VULKAN_HPP_NAMESPACE::VideoSessionKHR videoSession;
19389 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateVideoSessionKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkVideoSessionCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkVideoSessionKHR *>( &videoSession ) ) );
19393 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createVideoSessionKHR" )
19394 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, VideoSessionKHR( *this, *reinterpret_cast<VkVideoSessionKHR *>( &videoSession ), allocator ) )
```

<a id="sym-1954061"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19401 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<VideoSessionMemoryRequirementsKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getMemoryRequirements() const
```

AST · строки 19401–19430

```
19403 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetVideoSessionMemoryRequirementsKHR && "Function <vkGetVideoSessionMemoryRequirementsKHR> requires <VK_KHR_video_queue>" )
19406 Объявляет — std::vector<VideoSessionMemoryRequirementsKHR> memoryRequirements;
19407 Объявляет — uint32_t memoryRequirementsCount;
19408 Объявляет — Result result;
19409 Тело цикла — do
19411   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetVideoSessionMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), static_cast<VkVideoSessionKHR>( m_videoSessionKHR ), &memoryRequirementsCount, nullptr ) )
19413   Если ( ( result == Result::eSuccess ) && memoryRequirementsCount )
19415     Вызывает memoryRequirements.resize( memoryRequirementsCount )
19416     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetVideoSessionMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), static_cast<VkVideoSessionKHR>( m_videoSessionKHR ), &memoryRequirementsCount, reinterpret_cast<VkVideoSessionMemoryRequirementsKHR *>( memoryRequirements.data() ) ) )
19409 Условие продолжения — ( result == Result::eIncomplete )
19423 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::VideoSessionKHR::getMemoryRequirements" )
19424 Вызывает VULKAN_HPP_ASSERT( memoryRequirementsCount <= memoryRequirements.size() )
19425 Если ( memoryRequirementsCount < memoryRequirements.size() )
19427   Вызывает memoryRequirements.resize( memoryRequirementsCount )
19429 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( memoryRequirements ) )
```

<a id="sym-1954062"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::bindMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19434 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::bindMemory(ArrayProxy<const BindVideoSessionMemoryInfoKHR> const & bindSessionMemoryInfos) const
```

AST · строки 19434–19446

```
19436 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindVideoSessionMemoryKHR && "Function <vkBindVideoSessionMemoryKHR> requires <VK_KHR_video_queue>" )
19438 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindVideoSessionMemoryKHR( static_cast<VkDevice>( m_device ), static_cast<VkVideoSessionKHR>( m_videoSessionKHR ), bindSessionMemoryInfos.size(), reinterpret_cast<const VkBindVideoSessionMemoryInfoKHR *>( bindSessionMemoryInfos.data() ) ) );
19443 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::VideoSessionKHR::bindMemory" )
19445 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954063"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19451 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<VideoSessionParametersKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionParametersKHR(VideoSessionParametersCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19451–19465

```
19454 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateVideoSessionParametersKHR && "Function <vkCreateVideoSessionParametersKHR> requires <VK_KHR_video_queue>" )
19456 Объявляет — VULKAN_HPP_NAMESPACE::VideoSessionParametersKHR videoSessionParameters;
19457 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkVideoSessionParametersCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkVideoSessionParametersKHR *>( &videoSessionParameters ) ) );
19462 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createVideoSessionParametersKHR" )
19463 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, VideoSessionParametersKHR( *this, *reinterpret_cast<VkVideoSessionParametersKHR *>( &videoSessionParameters ), allocator ) )
```

<a id="sym-1954064"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::update

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19469 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::update(const VideoSessionParametersUpdateInfoKHR & updateInfo) const
```

AST · строки 19469–19480

```
19471 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUpdateVideoSessionParametersKHR && "Function <vkUpdateVideoSessionParametersKHR> requires <VK_KHR_video_queue>" )
19473 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkUpdateVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), static_cast<VkVideoSessionParametersKHR>( m_videoSessionParametersKHR ), reinterpret_cast<const VkVideoSessionParametersUpdateInfoKHR *>( &updateInfo ) ) );
19477 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::VideoSessionParametersKHR::update" )
19479 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954065"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19483 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginVideoCodingKHR(const VideoBeginCodingInfoKHR & beginInfo) const
```

Границы Ctags · строки 19483–19489

```
19485 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginVideoCodingKHR && "Function <vkCmdBeginVideoCodingKHR> requires <VK_KHR_video_queue>" )
19487 Вызывает getDispatcher()->vkCmdBeginVideoCodingKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkVideoBeginCodingInfoKHR *>( &beginInfo ) )
```

<a id="sym-1954066"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19492 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endVideoCodingKHR(const VideoEndCodingInfoKHR & endCodingInfo) const
```

Границы Ctags · строки 19492–19498

```
19494 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndVideoCodingKHR && "Function <vkCmdEndVideoCodingKHR> requires <VK_KHR_video_queue>" )
19496 Вызывает getDispatcher()->vkCmdEndVideoCodingKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkVideoEndCodingInfoKHR *>( &endCodingInfo ) )
```

<a id="sym-1954067"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::controlVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19501 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::controlVideoCodingKHR(const VideoCodingControlInfoKHR & codingControlInfo) const
```

Границы Ctags · строки 19501–19507

```
19503 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdControlVideoCodingKHR && "Function <vkCmdControlVideoCodingKHR> requires <VK_KHR_video_queue>" )
19505 Вызывает getDispatcher()->vkCmdControlVideoCodingKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkVideoCodingControlInfoKHR *>( &codingControlInfo ) )
```

<a id="sym-1954068"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19512 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decodeVideoKHR(const VideoDecodeInfoKHR & decodeInfo) const
```

Границы Ctags · строки 19512–19517

```
19514 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDecodeVideoKHR && "Function <vkCmdDecodeVideoKHR> requires <VK_KHR_video_decode_queue>" )
19516 Вызывает getDispatcher()->vkCmdDecodeVideoKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkVideoDecodeInfoKHR *>( &decodeInfo ) )
```

<a id="sym-1954069"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19523 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes) const
```

AST · строки 19523–19550

```
19528 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindTransformFeedbackBuffersEXT && "Function <vkCmdBindTransformFeedbackBuffersEXT> requires <VK_EXT_transform_feedback>" )
19530 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
19531   Вызывает VULKAN_HPP_ASSERT( buffers.size() == offsets.size() )
19532   Вызывает VULKAN_HPP_ASSERT( sizes.empty() || buffers.size() == sizes.size() )
19533   Ветка препроцессора — # else
19534     Если ( buffers.size() != offsets.size() )
19536       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindTransformFeedbackBuffersEXT: buffers.size() != offsets.size()" );
19538     Если ( !sizes.empty() && buffers.size() != sizes.size() )
19540       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindTransformFeedbackBuffersEXT: buffers.size() != sizes.size()" );
19544 Вызывает getDispatcher()->vkCmdBindTransformFeedbackBuffersEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstBinding, buffers.size(), reinterpret_cast<const VkBuffer *>( buffers.data() ), reinterpret_cast<const VkDeviceSize *>( offsets.data() ), reinterpret_cast<const VkDeviceSize *>( sizes.data() ) )
```

<a id="sym-1954070"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19554 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT(uint32_t firstCounterBuffer,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & counterBuffers,ArrayProxy<const DeviceSize> const & counterBufferOffsets) const
```

AST · строки 19554–19573

```
19558 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginTransformFeedbackEXT && "Function <vkCmdBeginTransformFeedbackEXT> requires <VK_EXT_transform_feedback>" )
19559 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
19560   Вызывает VULKAN_HPP_ASSERT( counterBufferOffsets.empty() || counterBuffers.size() == counterBufferOffsets.size() )
19561   Ветка препроцессора — # else
19562     Если ( !counterBufferOffsets.empty() && counterBuffers.size() != counterBufferOffsets.size() )
19564       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::beginTransformFeedbackEXT: counterBuffers.size() != counterBufferOffsets.size()" );
19568 Вызывает getDispatcher()->vkCmdBeginTransformFeedbackEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstCounterBuffer, counterBuffers.size(), reinterpret_cast<const VkBuffer *>( counterBuffers.data() ), reinterpret_cast<const VkDeviceSize *>( counterBufferOffsets.data() ) )
```

<a id="sym-1954071"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19577 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endTransformFeedbackEXT(uint32_t firstCounterBuffer,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & counterBuffers,ArrayProxy<const DeviceSize> const & counterBufferOffsets) const
```

AST · строки 19577–19596

```
19581 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndTransformFeedbackEXT && "Function <vkCmdEndTransformFeedbackEXT> requires <VK_EXT_transform_feedback>" )
19582 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
19583   Вызывает VULKAN_HPP_ASSERT( counterBufferOffsets.empty() || counterBuffers.size() == counterBufferOffsets.size() )
19584   Ветка препроцессора — # else
19585     Если ( !counterBufferOffsets.empty() && counterBuffers.size() != counterBufferOffsets.size() )
19587       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::endTransformFeedbackEXT: counterBuffers.size() != counterBufferOffsets.size()" );
19591 Вызывает getDispatcher()->vkCmdEndTransformFeedbackEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstCounterBuffer, counterBuffers.size(), reinterpret_cast<const VkBuffer *>( counterBuffers.data() ), reinterpret_cast<const VkDeviceSize *>( counterBufferOffsets.data() ) )
```

<a id="sym-1954072"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19599 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginQueryIndexedEXT(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query,QueryControlFlags flags,uint32_t index) const
```

AST · строки 19599–19608

```
19604 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginQueryIndexedEXT && "Function <vkCmdBeginQueryIndexedEXT> requires <VK_EXT_transform_feedback>" )
19606 Вызывает getDispatcher()->vkCmdBeginQueryIndexedEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkQueryPool>( queryPool ), query, static_cast<VkQueryControlFlags>( flags ), index )
```

<a id="sym-1954073"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19612 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQueryIndexedEXT(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query,uint32_t index) const
```

AST · строки 19612–19617

```
19614 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndQueryIndexedEXT && "Function <vkCmdEndQueryIndexedEXT> requires <VK_EXT_transform_feedback>" )
19616 Вызывает getDispatcher()->vkCmdEndQueryIndexedEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkQueryPool>( queryPool ), query, index )
```

<a id="sym-1954074"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectByteCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19621 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectByteCountEXT(uint32_t instanceCount,uint32_t firstInstance,VULKAN_HPP_NAMESPACE::Buffer counterBuffer,DeviceSize counterBufferOffset,uint32_t counterOffset,uint32_t vertexStride) const
```

AST · строки 19621–19637

```
19628 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndirectByteCountEXT && "Function <vkCmdDrawIndirectByteCountEXT> requires <VK_EXT_transform_feedback>" )
19630 Вызывает getDispatcher()->vkCmdDrawIndirectByteCountEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), instanceCount, firstInstance, static_cast<VkBuffer>( counterBuffer ), static_cast<VkDeviceSize>( counterBufferOffset ), counterOffset, vertexStride )
```

<a id="sym-1954075"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19643 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<CuModuleNVX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuModuleNVX(CuModuleCreateInfoNVX const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19643–19655

```
19646 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateCuModuleNVX && "Function <vkCreateCuModuleNVX> requires <VK_NVX_binary_import>" )
19648 Объявляет — VULKAN_HPP_NAMESPACE::CuModuleNVX module;
19649 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateCuModuleNVX( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCuModuleCreateInfoNVX *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkCuModuleNVX *>( &module ) ) );
19653 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createCuModuleNVX" )
19654 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, CuModuleNVX( *this, *reinterpret_cast<VkCuModuleNVX *>( &module ), allocator ) )
```

<a id="sym-1954076"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19659 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<CuFunctionNVX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuFunctionNVX(CuFunctionCreateInfoNVX const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19659–19672

```
19662 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateCuFunctionNVX && "Function <vkCreateCuFunctionNVX> requires <VK_NVX_binary_import>" )
19664 Объявляет — VULKAN_HPP_NAMESPACE::CuFunctionNVX function;
19665 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateCuFunctionNVX( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCuFunctionCreateInfoNVX *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkCuFunctionNVX *>( &function ) ) );
19669 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createCuFunctionNVX" )
19670 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, CuFunctionNVX( *this, *reinterpret_cast<VkCuFunctionNVX *>( &function ), allocator ) )
```

<a id="sym-1954077"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cuLaunchKernelNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19675 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cuLaunchKernelNVX(const CuLaunchInfoNVX & launchInfo) const
```

Границы Ctags · строки 19675–19680

```
19677 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCuLaunchKernelNVX && "Function <vkCmdCuLaunchKernelNVX> requires <VK_NVX_binary_import>" )
19679 Вызывает getDispatcher()->vkCmdCuLaunchKernelNVX( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCuLaunchInfoNVX *>( &launchInfo ) )
```

<a id="sym-1954078"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19685 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint32_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandleNVX(const ImageViewHandleInfoNVX & info) const
```

AST · строки 19685–19693

```
19687 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageViewHandleNVX && "Function <vkGetImageViewHandleNVX> requires <VK_NVX_image_view_handle>" )
19689 Объявляет — uint32_t result = getDispatcher()->vkGetImageViewHandleNVX( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageViewHandleInfoNVX *>( &info ) );
19692 Возвращает result
```

<a id="sym-1954079"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandle64NVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19696 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandle64NVX(const ImageViewHandleInfoNVX & info) const
```

AST · строки 19696–19704

```
19698 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageViewHandle64NVX && "Function <vkGetImageViewHandle64NVX> requires <VK_NVX_image_view_handle>" )
19700 Объявляет — uint64_t result = getDispatcher()->vkGetImageViewHandle64NVX( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageViewHandleInfoNVX *>( &info ) );
19703 Возвращает result
```

<a id="sym-1954080"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getAddressNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19707 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ImageViewAddressPropertiesNVX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getAddressNVX() const
```

Границы Ctags · строки 19707–19717

```
19709 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageViewAddressNVX && "Function <vkGetImageViewAddressNVX> requires <VK_NVX_image_view_handle>" )
19711 Объявляет — ImageViewAddressPropertiesNVX properties;
19712 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetImageViewAddressNVX( static_cast<VkDevice>( m_device ), static_cast<VkImageView>( m_imageView ), reinterpret_cast<VkImageViewAddressPropertiesNVX *>( &properties ) ) );
19714 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::ImageView::getAddressNVX" )
19716 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954081"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCombinedImageSamplerIndexNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19721 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCombinedImageSamplerIndexNVX(uint64_t imageViewIndex,uint64_t samplerIndex) const
```

AST · строки 19721–19730

```
19724 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceCombinedImageSamplerIndexNVX && "Function <vkGetDeviceCombinedImageSamplerIndexNVX> requires <VK_NVX_image_view_handle>" )
19727 Объявляет — uint64_t result = getDispatcher()->vkGetDeviceCombinedImageSamplerIndexNVX( static_cast<VkDevice>( m_device ), imageViewIndex, samplerIndex );
19729 Возвращает result
```

<a id="sym-1954082"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19735 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountAMD(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 19735–19752

```
19742 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndirectCountAMD && "Function <vkCmdDrawIndirectCountAMD> requires <VK_AMD_draw_indirect_count> or <VK_KHR_draw_indirect_count> or <VK_VERSION_1_2>" )
19745 Вызывает getDispatcher()->vkCmdDrawIndirectCountAMD( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1954083"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19756 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountAMD(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 19756–19774

```
19763 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndexedIndirectCountAMD && "Function <vkCmdDrawIndexedIndirectCountAMD> requires <VK_AMD_draw_indirect_count> or <VK_KHR_draw_indirect_count> or <VK_VERSION_1_2>" )
19767 Вызывает getDispatcher()->vkCmdDrawIndexedIndirectCountAMD( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1954084"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getShaderInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19779 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getShaderInfoAMD(ShaderStageFlagBits shaderStage,ShaderInfoTypeAMD infoType) const
```

Границы Ctags · строки 19779–19813

```
19782 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetShaderInfoAMD && "Function <vkGetShaderInfoAMD> requires <VK_AMD_shader_info>" )
19784 Объявляет — std::vector<uint8_t> info;
19785 Объявляет — size_t infoSize;
19786 Объявляет — Result result;
19787 Тело цикла — do
19789   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetShaderInfoAMD( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), static_cast<VkShaderStageFlagBits>( shaderStage ), static_cast<VkShaderInfoTypeAMD>( infoType ), &infoSize, nullptr ) )
19795   Если ( ( result == Result::eSuccess ) && infoSize )
19797     Вызывает info.resize( infoSize )
19798     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetShaderInfoAMD( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), static_cast<VkShaderStageFlagBits>( shaderStage ), static_cast<VkShaderInfoTypeAMD>( infoType ), &infoSize, reinterpret_cast<void *>( info.data() ) ) )
19787 Условие продолжения — ( result == Result::eIncomplete )
19806 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getShaderInfoAMD" )
19807 Вызывает VULKAN_HPP_ASSERT( infoSize <= info.size() )
19808 Если ( infoSize < info.size() )
19810   Вызывает info.resize( infoSize )
19812 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( info ) )
```

<a id="sym-1954085"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19818 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderingKHR(const RenderingInfo & renderingInfo) const
```

Границы Ctags · строки 19818–19824

```
19820 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginRenderingKHR && "Function <vkCmdBeginRenderingKHR> requires <VK_KHR_dynamic_rendering> or <VK_VERSION_1_3>" )
19823 Вызывает getDispatcher()->vkCmdBeginRenderingKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingInfo *>( &renderingInfo ) )
```

<a id="sym-1954086"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19827 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderingKHR() const
```

Границы Ctags · строки 19827–19832

```
19829 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRenderingKHR && "Function <vkCmdEndRenderingKHR> requires <VK_KHR_dynamic_rendering> or <VK_VERSION_1_3>" )
19831 Вызывает getDispatcher()->vkCmdEndRenderingKHR( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1954087"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createStreamDescriptorSurfaceGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19840 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createStreamDescriptorSurfaceGGP(StreamDescriptorSurfaceCreateInfoGGP const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 19840–19854

```
19843 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateStreamDescriptorSurfaceGGP && "Function <vkCreateStreamDescriptorSurfaceGGP> requires <VK_GGP_stream_descriptor_surface>" )
19846 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
19847 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateStreamDescriptorSurfaceGGP( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkStreamDescriptorSurfaceCreateInfoGGP *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
19852 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createStreamDescriptorSurfaceGGP" )
19853 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954088"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19862 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ExternalImageFormatPropertiesNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalImageFormatPropertiesNV(Format format,ImageType type,ImageTiling tiling,ImageUsageFlags usage,ImageCreateFlags flags,ExternalMemoryHandleTypeFlagsNV externalHandleType) const
```

AST · строки 19862–19885

```
19869 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalImageFormatPropertiesNV && "Function <vkGetPhysicalDeviceExternalImageFormatPropertiesNV> requires <VK_NV_external_memory_capabilities>" )
19872 Объявляет — ExternalImageFormatPropertiesNV externalImageFormatProperties;
19873 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceExternalImageFormatPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), static_cast<VkImageType>( type ), static_cast<VkImageTiling>( tiling ), static_cast<VkImageUsageFlags>( usage ), static_cast<VkImageCreateFlags>( flags ), static_cast<VkExternalMemoryHandleTypeFlagsNV>( externalHandleType ), reinterpret_cast<VkExternalImageFormatPropertiesNV *>( &externalImageFormatProperties ) ) );
19882 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getExternalImageFormatPropertiesNV" )
19884 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( externalImageFormatProperties ) )
```

<a id="sym-1954089"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getMemoryWin32HandleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19892 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getMemoryWin32HandleNV(ExternalMemoryHandleTypeFlagsNV handleType) const
```

AST · строки 19892–19904

```
19894 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryWin32HandleNV && "Function <vkGetMemoryWin32HandleNV> requires <VK_NV_external_memory_win32>" )
19896 Объявляет — HANDLE handle;
19897 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryWin32HandleNV( static_cast<VkDevice>( m_device ), static_cast<VkDeviceMemory>( m_deviceMemory ), static_cast<VkExternalMemoryHandleTypeFlagsNV>( handleType ), &handle ) );
19901 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DeviceMemory::getMemoryWin32HandleNV" )
19903 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( handle ) )
```

<a id="sym-1954090"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19911 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceFeatures2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR() const
```

AST · строки 19911–19921

```
19913 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFeatures2KHR && "Function <vkGetPhysicalDeviceFeatures2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
19916 Объявляет — PhysicalDeviceFeatures2 features;
19917 Вызывает getDispatcher()->vkGetPhysicalDeviceFeatures2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceFeatures2 *>( &features ) )
19920 Возвращает features
```

<a id="sym-1954091"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19926 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR() const
```

Границы Ctags · строки 19926–19937

```
19928 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFeatures2KHR && "Function <vkGetPhysicalDeviceFeatures2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
19931 Объявляет — StructureChain<X, Y, Z...> structureChain;
19932 Объявляет — PhysicalDeviceFeatures2 & features = structureChain.template get<PhysicalDeviceFeatures2>();
19933 Вызывает getDispatcher()->vkGetPhysicalDeviceFeatures2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceFeatures2 *>( &features ) )
19936 Возвращает structureChain
```

<a id="sym-1954092"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19941 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR() const
```

AST · строки 19941–19951

```
19943 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceProperties2KHR && "Function <vkGetPhysicalDeviceProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
19946 Объявляет — PhysicalDeviceProperties2 properties;
19947 Вызывает getDispatcher()->vkGetPhysicalDeviceProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceProperties2 *>( &properties ) )
19950 Возвращает properties
```

<a id="sym-1954093"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19956 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR() const
```

Границы Ctags · строки 19956–19967

```
19958 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceProperties2KHR && "Function <vkGetPhysicalDeviceProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
19961 Объявляет — StructureChain<X, Y, Z...> structureChain;
19962 Объявляет — PhysicalDeviceProperties2 & properties = structureChain.template get<PhysicalDeviceProperties2>();
19963 Вызывает getDispatcher()->vkGetPhysicalDeviceProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceProperties2 *>( &properties ) )
19966 Возвращает structureChain
```

<a id="sym-1954094"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19971 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE FormatProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR(Format format) const
```

AST · строки 19971–19981

```
19973 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFormatProperties2KHR && "Function <vkGetPhysicalDeviceFormatProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
19976 Объявляет — FormatProperties2 formatProperties;
19977 Вызывает getDispatcher()->vkGetPhysicalDeviceFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), reinterpret_cast<VkFormatProperties2 *>( &formatProperties ) )
19980 Возвращает formatProperties
```

<a id="sym-1954095"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 19986 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR(Format format) const
```

Границы Ctags · строки 19986–19997

```
19988 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFormatProperties2KHR && "Function <vkGetPhysicalDeviceFormatProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
19991 Объявляет — StructureChain<X, Y, Z...> structureChain;
19992 Объявляет — FormatProperties2 & formatProperties = structureChain.template get<FormatProperties2>();
19993 Вызывает getDispatcher()->vkGetPhysicalDeviceFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), reinterpret_cast<VkFormatProperties2 *>( &formatProperties ) )
19996 Возвращает structureChain
```

<a id="sym-1954096"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20001 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR(const PhysicalDeviceImageFormatInfo2 * pImageFormatInfo,ImageFormatProperties2 * pImageFormatProperties) const
```

AST · строки 20001–20010

```
20004 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2KHR && "Function <vkGetPhysicalDeviceImageFormatProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20006 Возвращает static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceImageFormatInfo2 *>( pImageFormatInfo ), reinterpret_cast<VkImageFormatProperties2 *>( pImageFormatProperties ) ) )
```

<a id="sym-1954097"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20015 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ImageFormatProperties2>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

AST · строки 20015–20028

```
20017 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2KHR && "Function <vkGetPhysicalDeviceImageFormatProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20020 Объявляет — ImageFormatProperties2 imageFormatProperties;
20021 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceImageFormatInfo2 *>( &imageFormatInfo ), reinterpret_cast<VkImageFormatProperties2 *>( &imageFormatProperties ) ) );
20025 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getImageFormatProperties2KHR" )
20027 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( imageFormatProperties ) )
```

<a id="sym-1954098"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20034 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

AST · строки 20034–20048

```
20036 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2KHR && "Function <vkGetPhysicalDeviceImageFormatProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20039 Объявляет — StructureChain<X, Y, Z...> structureChain;
20040 Объявляет — ImageFormatProperties2 & imageFormatProperties = structureChain.template get<ImageFormatProperties2>();
20041 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceImageFormatInfo2 *>( &imageFormatInfo ), reinterpret_cast<VkImageFormatProperties2 *>( &imageFormatProperties ) ) );
20045 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getImageFormatProperties2KHR" )
20047 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954099"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20052 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<QueueFamilyProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR() const
```

Границы Ctags · строки 20052–20071

```
20054 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2KHR && "Function <vkGetPhysicalDeviceQueueFamilyProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20057 Объявляет — std::vector<QueueFamilyProperties2> queueFamilyProperties;
20058 Объявляет — uint32_t queueFamilyPropertyCount;
20059 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, nullptr )
20060 Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
20061 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, reinterpret_cast<VkQueueFamilyProperties2 *>( queueFamilyProperties.data() ) )
20065 Вызывает VULKAN_HPP_ASSERT( queueFamilyPropertyCount <= queueFamilyProperties.size() )
20066 Если ( queueFamilyPropertyCount < queueFamilyProperties.size() )
20068   Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
20070 Возвращает queueFamilyProperties
```

<a id="sym-1954100"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20076 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<StructureChain> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR() const
```

Границы Ctags · строки 20076–20105

```
20078 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2KHR && "Function <vkGetPhysicalDeviceQueueFamilyProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20081 Объявляет — std::vector<StructureChain> structureChains;
20082 Объявляет — std::vector<QueueFamilyProperties2> queueFamilyProperties;
20083 Объявляет — uint32_t queueFamilyPropertyCount;
20084 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, nullptr )
20085 Вызывает structureChains.resize( queueFamilyPropertyCount )
20086 Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
20087 Цикл — for ( uint32_t i = 0; i < queueFamilyPropertyCount; i++ )
20089   Записывает в queueFamilyProperties[i].pNext значение structureChains[i].template get<QueueFamilyProperties2>().pNext
20091 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, reinterpret_cast<VkQueueFamilyProperties2 *>( queueFamilyProperties.data() ) )
20095 Вызывает VULKAN_HPP_ASSERT( queueFamilyPropertyCount <= queueFamilyProperties.size() )
20096 Если ( queueFamilyPropertyCount < queueFamilyProperties.size() )
20098   Вызывает structureChains.resize( queueFamilyPropertyCount )
20100 Цикл — for ( uint32_t i = 0; i < queueFamilyPropertyCount; i++ )
20102   Записывает в structureChains[i].template get<QueueFamilyProperties2>() значение queueFamilyProperties[i]
20104 Возвращает structureChains
```

<a id="sym-1954101"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20109 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceMemoryProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR() const
```

AST · строки 20109–20119

```
20111 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceMemoryProperties2KHR && "Function <vkGetPhysicalDeviceMemoryProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20114 Объявляет — PhysicalDeviceMemoryProperties2 memoryProperties;
20115 Вызывает getDispatcher()->vkGetPhysicalDeviceMemoryProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceMemoryProperties2 *>( &memoryProperties ) )
20118 Возвращает memoryProperties
```

<a id="sym-1954102"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20124 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR() const
```

Границы Ctags · строки 20124–20135

```
20126 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceMemoryProperties2KHR && "Function <vkGetPhysicalDeviceMemoryProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20129 Объявляет — StructureChain<X, Y, Z...> structureChain;
20130 Объявляет — PhysicalDeviceMemoryProperties2 & memoryProperties = structureChain.template get<PhysicalDeviceMemoryProperties2>();
20131 Вызывает getDispatcher()->vkGetPhysicalDeviceMemoryProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceMemoryProperties2 *>( &memoryProperties ) )
20134 Возвращает structureChain
```

<a id="sym-1954103"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20140 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageFormatProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2KHR(const PhysicalDeviceSparseImageFormatInfo2 & formatInfo) const
```

AST · строки 20140–20164

```
20142 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties2KHR && "Function <vkGetPhysicalDeviceSparseImageFormatProperties2KHR> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
20146 Объявляет — std::vector<SparseImageFormatProperties2> properties;
20147 Объявляет — uint32_t propertyCount;
20148 Вызывает getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSparseImageFormatInfo2 *>( &formatInfo ), &propertyCount, nullptr )
20152 Вызывает properties.resize( propertyCount )
20153 Вызывает getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSparseImageFormatInfo2 *>( &formatInfo ), &propertyCount, reinterpret_cast<VkSparseImageFormatProperties2 *>( properties.data() ) )
20158 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
20159 Если ( propertyCount < properties.size() )
20161   Вызывает properties.resize( propertyCount )
20163 Возвращает properties
```

<a id="sym-1954104"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20170 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PeerMemoryFeatureFlags VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeaturesKHR(uint32_t heapIndex,uint32_t localDeviceIndex,uint32_t remoteDeviceIndex) const
```

AST · строки 20170–20185

```
20174 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceGroupPeerMemoryFeaturesKHR && "Function <vkGetDeviceGroupPeerMemoryFeaturesKHR> requires <VK_KHR_device_group> or <VK_VERSION_1_1>" )
20177 Объявляет — PeerMemoryFeatureFlags peerMemoryFeatures;
20178 Вызывает getDispatcher()->vkGetDeviceGroupPeerMemoryFeaturesKHR( static_cast<VkDevice>( m_device ), heapIndex, localDeviceIndex, remoteDeviceIndex, reinterpret_cast<VkPeerMemoryFeatureFlags *>( &peerMemoryFeatures ) )
20184 Возвращает peerMemoryFeatures
```

<a id="sym-1954105"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMaskKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20188 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMaskKHR(uint32_t deviceMask) const
```

Границы Ctags · строки 20188–20193

```
20190 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDeviceMaskKHR && "Function <vkCmdSetDeviceMaskKHR> requires <VK_KHR_device_group> or <VK_VERSION_1_1>" )
20192 Вызывает getDispatcher()->vkCmdSetDeviceMaskKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), deviceMask )
```

<a id="sym-1954106"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBaseKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20196 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBaseKHR(uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

AST · строки 20196–20207

```
20203 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchBaseKHR && "Function <vkCmdDispatchBaseKHR> requires <VK_KHR_device_group> or <VK_VERSION_1_1>" )
20205 Вызывает getDispatcher()->vkCmdDispatchBaseKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), baseGroupX, baseGroupY, baseGroupZ, groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1954107"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createViSurfaceNN

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20214 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createViSurfaceNN(ViSurfaceCreateInfoNN const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 20214–20226

```
20217 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateViSurfaceNN && "Function <vkCreateViSurfaceNN> requires <VK_NN_vi_surface>" )
20219 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
20220 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateViSurfaceNN( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkViSurfaceCreateInfoNN *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
20224 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createViSurfaceNN" )
20225 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954108"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::trimKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20232 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::trimKHR(CommandPoolTrimFlags flags) const
```

Границы Ctags · строки 20232–20238

```
20234 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkTrimCommandPoolKHR && "Function <vkTrimCommandPoolKHR> requires <VK_KHR_maintenance1> or <VK_VERSION_1_1>" )
20236 Вызывает getDispatcher()->vkTrimCommandPoolKHR( static_cast<VkDevice>( m_device ), static_cast<VkCommandPool>( m_commandPool ), static_cast<VkCommandPoolTrimFlags>( flags ) )
```

<a id="sym-1954109"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::enumeratePhysicalDeviceGroupsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20245 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PhysicalDeviceGroupProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::enumeratePhysicalDeviceGroupsKHR() const
```

AST · строки 20245–20273

```
20247 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumeratePhysicalDeviceGroupsKHR && "Function <vkEnumeratePhysicalDeviceGroupsKHR> requires <VK_KHR_device_group_creation> or <VK_VERSION_1_1>" )
20250 Объявляет — std::vector<PhysicalDeviceGroupProperties> physicalDeviceGroupProperties;
20251 Объявляет — uint32_t physicalDeviceGroupCount;
20252 Объявляет — Result result;
20253 Тело цикла — do
20255   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceGroupsKHR( static_cast<VkInstance>( m_instance ), &physicalDeviceGroupCount, nullptr ) )
20257   Если ( ( result == Result::eSuccess ) && physicalDeviceGroupCount )
20259     Вызывает physicalDeviceGroupProperties.resize( physicalDeviceGroupCount )
20260     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceGroupsKHR( static_cast<VkInstance>( m_instance ), &physicalDeviceGroupCount, reinterpret_cast<VkPhysicalDeviceGroupProperties *>( physicalDeviceGroupProperties.data() ) ) )
20253 Условие продолжения — ( result == Result::eIncomplete )
20266 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::enumeratePhysicalDeviceGroupsKHR" )
20267 Вызывает VULKAN_HPP_ASSERT( physicalDeviceGroupCount <= physicalDeviceGroupProperties.size() )
20268 Если ( physicalDeviceGroupCount < physicalDeviceGroupProperties.size() )
20270   Вызывает physicalDeviceGroupProperties.resize( physicalDeviceGroupCount )
20272 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( physicalDeviceGroupProperties ) )
```

<a id="sym-1954110"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20280 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalBufferProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferPropertiesKHR(const PhysicalDeviceExternalBufferInfo & externalBufferInfo) const
```

AST · строки 20280–20291

```
20282 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalBufferPropertiesKHR && "Function <vkGetPhysicalDeviceExternalBufferPropertiesKHR> requires <VK_KHR_external_memory_capabilities> or <VK_VERSION_1_1>" )
20285 Объявляет — ExternalBufferProperties externalBufferProperties;
20286 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalBufferPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalBufferInfo *>( &externalBufferInfo ), reinterpret_cast<VkExternalBufferProperties *>( &externalBufferProperties ) )
20290 Возвращает externalBufferProperties
```

<a id="sym-1954111"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20298 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandleKHR(const MemoryGetWin32HandleInfoKHR & getWin32HandleInfo) const
```

AST · строки 20298–20308

```
20300 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryWin32HandleKHR && "Function <vkGetMemoryWin32HandleKHR> requires <VK_KHR_external_memory_win32>" )
20302 Объявляет — HANDLE handle;
20303 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryWin32HandleKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetWin32HandleInfoKHR *>( &getWin32HandleInfo ), &handle ) );
20305 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryWin32HandleKHR" )
20307 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( handle ) )
```

<a id="sym-1954112"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandlePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20313 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MemoryWin32HandlePropertiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandlePropertiesKHR(ExternalMemoryHandleTypeFlagBits handleType,HANDLE handle) const
```

AST · строки 20313–20327

```
20315 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryWin32HandlePropertiesKHR && "Function <vkGetMemoryWin32HandlePropertiesKHR> requires <VK_KHR_external_memory_win32>" )
20318 Объявляет — MemoryWin32HandlePropertiesKHR memoryWin32HandleProperties;
20319 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryWin32HandlePropertiesKHR( static_cast<VkDevice>( m_device ), static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), handle, reinterpret_cast<VkMemoryWin32HandlePropertiesKHR *>( &memoryWin32HandleProperties ) ) );
20324 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryWin32HandlePropertiesKHR" )
20326 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( memoryWin32HandleProperties ) )
```

<a id="sym-1954113"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20333 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<int>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdKHR(const MemoryGetFdInfoKHR & getFdInfo) const
```

Границы Ctags · строки 20333–20343

```
20335 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryFdKHR && "Function <vkGetMemoryFdKHR> requires <VK_KHR_external_memory_fd>" )
20337 Объявляет — int fd;
20338 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryFdKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetFdInfoKHR *>( &getFdInfo ), &fd ) );
20340 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryFdKHR" )
20342 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( fd ) )
```

<a id="sym-1954114"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20347 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MemoryFdPropertiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdPropertiesKHR(ExternalMemoryHandleTypeFlagBits handleType,int fd) const
```

AST · строки 20347–20359

```
20349 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryFdPropertiesKHR && "Function <vkGetMemoryFdPropertiesKHR> requires <VK_KHR_external_memory_fd>" )
20351 Объявляет — MemoryFdPropertiesKHR memoryFdProperties;
20352 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryFdPropertiesKHR( static_cast<VkDevice>( m_device ), static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), fd, reinterpret_cast<VkMemoryFdPropertiesKHR *>( &memoryFdProperties ) ) );
20356 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryFdPropertiesKHR" )
20358 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( memoryFdProperties ) )
```

<a id="sym-1954115"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphorePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20366 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalSemaphoreProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphorePropertiesKHR(const PhysicalDeviceExternalSemaphoreInfo & externalSemaphoreInfo) const
```

AST · строки 20366–20378

```
20368 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalSemaphorePropertiesKHR && "Function <vkGetPhysicalDeviceExternalSemaphorePropertiesKHR> requires <VK_KHR_external_semaphore_capabilities> or <VK_VERSION_1_1>" )
20371 Объявляет — ExternalSemaphoreProperties externalSemaphoreProperties;
20372 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalSemaphorePropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalSemaphoreInfo *>( &externalSemaphoreInfo ), reinterpret_cast<VkExternalSemaphoreProperties *>( &externalSemaphoreProperties ) )
20377 Возвращает externalSemaphoreProperties
```

<a id="sym-1954116"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20386 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreWin32HandleKHR(const ImportSemaphoreWin32HandleInfoKHR & importSemaphoreWin32HandleInfo) const
```

AST · строки 20386–20396

```
20388 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkImportSemaphoreWin32HandleKHR && "Function <vkImportSemaphoreWin32HandleKHR> requires <VK_KHR_external_semaphore_win32>" )
20391 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkImportSemaphoreWin32HandleKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImportSemaphoreWin32HandleInfoKHR *>( &importSemaphoreWin32HandleInfo ) ) );
20393 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::importSemaphoreWin32HandleKHR" )
20395 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954117"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20401 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreWin32HandleKHR(const SemaphoreGetWin32HandleInfoKHR & getWin32HandleInfo) const
```

AST · строки 20401–20412

```
20403 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSemaphoreWin32HandleKHR && "Function <vkGetSemaphoreWin32HandleKHR> requires <VK_KHR_external_semaphore_win32>" )
20406 Объявляет — HANDLE handle;
20407 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSemaphoreWin32HandleKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreGetWin32HandleInfoKHR *>( &getWin32HandleInfo ), &handle ) );
20409 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getSemaphoreWin32HandleKHR" )
20411 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( handle ) )
```

<a id="sym-1954118"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20418 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreFdKHR(const ImportSemaphoreFdInfoKHR & importSemaphoreFdInfo) const
```

AST · строки 20418–20427

```
20420 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkImportSemaphoreFdKHR && "Function <vkImportSemaphoreFdKHR> requires <VK_KHR_external_semaphore_fd>" )
20422 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkImportSemaphoreFdKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImportSemaphoreFdInfoKHR *>( &importSemaphoreFdInfo ) ) );
20424 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::importSemaphoreFdKHR" )
20426 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954119"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20430 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<int>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreFdKHR(const SemaphoreGetFdInfoKHR & getFdInfo) const
```

Границы Ctags · строки 20430–20440

```
20432 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSemaphoreFdKHR && "Function <vkGetSemaphoreFdKHR> requires <VK_KHR_external_semaphore_fd>" )
20434 Объявляет — int fd;
20435 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSemaphoreFdKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreGetFdInfoKHR *>( &getFdInfo ), &fd ) );
20437 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getSemaphoreFdKHR" )
20439 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( fd ) )
```

<a id="sym-1954120"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20445 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetKHR(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,ArrayProxy<const WriteDescriptorSet> const & descriptorWrites) const
```

AST · строки 20445–20459

```
20450 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSetKHR && "Function <vkCmdPushDescriptorSetKHR> requires <VK_KHR_push_descriptor> or <VK_VERSION_1_4>" )
20453 Вызывает getDispatcher()->vkCmdPushDescriptorSetKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipelineLayout>( layout ), set, descriptorWrites.size(), reinterpret_cast<const VkWriteDescriptorSet *>( descriptorWrites.data() ) )
```

<a id="sym-1954121"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20464 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,DataType const & data) const
```

AST · строки 20464–20478

```
20469 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSetWithTemplateKHR && "Function <vkCmdPushDescriptorSetWithTemplateKHR> requires <VK_KHR_descriptor_update_template> or <VK_KHR_push_descriptor> or <VK_VERSION_1_4>" )
20473 Вызывает getDispatcher()->vkCmdPushDescriptorSetWithTemplateKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDescriptorUpdateTemplate>( descriptorUpdateTemplate ), static_cast<VkPipelineLayout>( layout ), set, reinterpret_cast<const void *>( &data ) )
```

<a id="sym-1954122"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20485 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT(const ConditionalRenderingBeginInfoEXT & conditionalRenderingBegin) const
```

AST · строки 20485–20492

```
20487 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginConditionalRenderingEXT && "Function <vkCmdBeginConditionalRenderingEXT> requires <VK_EXT_conditional_rendering>" )
20490 Вызывает getDispatcher()->vkCmdBeginConditionalRenderingEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkConditionalRenderingBeginInfoEXT *>( &conditionalRenderingBegin ) )
```

<a id="sym-1954123"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20496 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endConditionalRenderingEXT() const
```

Границы Ctags · строки 20496–20502

```
20498 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndConditionalRenderingEXT && "Function <vkCmdEndConditionalRenderingEXT> requires <VK_EXT_conditional_rendering>" )
20501 Вызывает getDispatcher()->vkCmdEndConditionalRenderingEXT( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1954124"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20509 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DescriptorUpdateTemplate>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplateKHR(DescriptorUpdateTemplateCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 20509–20524

```
20512 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDescriptorUpdateTemplateKHR && "Function <vkCreateDescriptorUpdateTemplateKHR> requires <VK_KHR_descriptor_update_template> or <VK_VERSION_1_1>" )
20515 Объявляет — VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate;
20516 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDescriptorUpdateTemplateKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorUpdateTemplateCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDescriptorUpdateTemplate *>( &descriptorUpdateTemplate ) ) );
20521 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDescriptorUpdateTemplateKHR" )
20522 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DescriptorUpdateTemplate( *this, *reinterpret_cast<VkDescriptorUpdateTemplate *>( &descriptorUpdateTemplate ), allocator ) )
```

<a id="sym-1954125"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::destroyDescriptorUpdateTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20528 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::destroyDescriptorUpdateTemplateKHR(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,Optional<const AllocationCallbacks> allocator) const
```

Границы Ctags · строки 20528–20537

```
20531 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDestroyDescriptorUpdateTemplateKHR && "Function <vkDestroyDescriptorUpdateTemplateKHR> requires <VK_KHR_descriptor_update_template> or <VK_VERSION_1_1>" )
20534 Вызывает getDispatcher()->vkDestroyDescriptorUpdateTemplateKHR( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorUpdateTemplate>( descriptorUpdateTemplate ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1954126"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20542 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplateKHR(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,DataType const & data) const
```

Границы Ctags · строки 20542–20552

```
20545 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUpdateDescriptorSetWithTemplateKHR && "Function <vkUpdateDescriptorSetWithTemplateKHR> requires <VK_KHR_descriptor_update_template> or <VK_VERSION_1_1>" )
20548 Вызывает getDispatcher()->vkUpdateDescriptorSetWithTemplateKHR( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorSet>( m_descriptorSet ), static_cast<VkDescriptorUpdateTemplate>( descriptorUpdateTemplate ), reinterpret_cast<const void *>( &data ) )
```

<a id="sym-1954127"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20557 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingNV(uint32_t firstViewport,ArrayProxy<const ViewportWScalingNV> const & viewportWScalings) const
```

Границы Ctags · строки 20557–20566

```
20560 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewportWScalingNV && "Function <vkCmdSetViewportWScalingNV> requires <VK_NV_clip_space_w_scaling>" )
20562 Вызывает getDispatcher()->vkCmdSetViewportWScalingNV( static_cast<VkCommandBuffer>( m_commandBuffer ), firstViewport, viewportWScalings.size(), reinterpret_cast<const VkViewportWScalingNV *>( viewportWScalings.data() ) )
```

<a id="sym-1954128"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireXlibDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20572 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireXlibDisplayEXT(Display & dpy,VULKAN_HPP_NAMESPACE::DisplayKHR display) const
```

AST · строки 20572–20582

```
20575 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireXlibDisplayEXT && "Function <vkAcquireXlibDisplayEXT> requires <VK_EXT_acquire_xlib_display>" )
20577 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireXlibDisplayEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), &dpy, static_cast<VkDisplayKHR>( display ) ) );
20579 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::acquireXlibDisplayEXT" )
20581 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954129"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getRandROutputDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20586 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DisplayKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getRandROutputDisplayEXT(Display & dpy,RROutput rrOutput) const
```

AST · строки 20586–20595

```
20588 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRandROutputDisplayEXT && "Function <vkGetRandROutputDisplayEXT> requires <VK_EXT_acquire_xlib_display>" )
20590 Объявляет — VULKAN_HPP_NAMESPACE::DisplayKHR display;
20591 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRandROutputDisplayEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), &dpy, rrOutput, reinterpret_cast<VkDisplayKHR *>( &display ) ) );
20593 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getRandROutputDisplayEXT" )
20594 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DisplayKHR( *this, *reinterpret_cast<VkDisplayKHR *>( &display ) ) )
```

<a id="sym-1954130"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20603 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceCapabilities2EXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2EXT(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

AST · строки 20603–20616

```
20605 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2EXT && "Function <vkGetPhysicalDeviceSurfaceCapabilities2EXT> requires <VK_EXT_display_surface_counter>" )
20608 Объявляет — SurfaceCapabilities2EXT surfaceCapabilities;
20609 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2EXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSurfaceKHR>( surface ), reinterpret_cast<VkSurfaceCapabilities2EXT *>( &surfaceCapabilities ) ) );
20613 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceCapabilities2EXT" )
20615 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( surfaceCapabilities ) )
```

<a id="sym-1954131"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::displayPowerControlEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20621 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::displayPowerControlEXT(VULKAN_HPP_NAMESPACE::DisplayKHR display,const DisplayPowerInfoEXT & displayPowerInfo) const
```

AST · строки 20621–20631

```
20624 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDisplayPowerControlEXT && "Function <vkDisplayPowerControlEXT> requires <VK_EXT_display_control>" )
20626 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkDisplayPowerControlEXT( static_cast<VkDevice>( m_device ), static_cast<VkDisplayKHR>( display ), reinterpret_cast<const VkDisplayPowerInfoEXT *>( &displayPowerInfo ) ) );
20628 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::displayPowerControlEXT" )
20630 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954132"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerEventEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20635 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Fence>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerEventEXT(DeviceEventInfoEXT const & deviceEventInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 20635–20647

```
20638 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkRegisterDeviceEventEXT && "Function <vkRegisterDeviceEventEXT> requires <VK_EXT_display_control>" )
20640 Объявляет — VULKAN_HPP_NAMESPACE::Fence fence;
20641 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkRegisterDeviceEventEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceEventInfoEXT *>( &deviceEventInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkFence *>( &fence ) ) );
20645 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::registerEventEXT" )
20646 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Fence( *this, *reinterpret_cast<VkFence *>( &fence ), allocator ) )
```

<a id="sym-1954133"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerDisplayEventEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20651 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Fence>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerDisplayEventEXT(DisplayKHR const & display,DisplayEventInfoEXT const & displayEventInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 20651–20665

```
20655 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkRegisterDisplayEventEXT && "Function <vkRegisterDisplayEventEXT> requires <VK_EXT_display_control>" )
20657 Объявляет — VULKAN_HPP_NAMESPACE::Fence fence;
20658 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkRegisterDisplayEventEXT( static_cast<VkDevice>( m_device ), static_cast<VkDisplayKHR>( *display ), reinterpret_cast<const VkDisplayEventInfoEXT *>( &displayEventInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkFence *>( &fence ) ) );
20663 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::registerDisplayEventEXT" )
20664 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Fence( *this, *reinterpret_cast<VkFence *>( &fence ), allocator ) )
```

<a id="sym-1954134"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getCounterEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20674 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<uint64_t> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getCounterEXT(SurfaceCounterFlagBitsEXT counter) const
```

AST · строки 20674–20696

```
20676 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSwapchainCounterEXT && "Function <vkGetSwapchainCounterEXT> requires <VK_EXT_display_control>" )
20678 Объявляет — uint64_t counterValue;
20679 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSwapchainCounterEXT( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), static_cast<VkSurfaceCounterFlagBitsEXT>( counter ), &counterValue ) );
20684 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
20685   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getCounterEXT", { Result::eSuccess, Result::eErrorOutOfDateKHR } )
20687   Ветка препроцессора — # else
20688     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getCounterEXT" )
20691 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
20692   Возвращает ResultValue<uint64_t>( result, std::move( counterValue ) )
20693   Ветка препроцессора — # else
20694     Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( counterValue ) )
```

<a id="sym-1954135"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getRefreshCycleDurationGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20702 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<RefreshCycleDurationGOOGLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getRefreshCycleDurationGOOGLE() const
```

Границы Ctags · строки 20702–20714

```
20704 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRefreshCycleDurationGOOGLE && "Function <vkGetRefreshCycleDurationGOOGLE> requires <VK_GOOGLE_display_timing>" )
20706 Объявляет — RefreshCycleDurationGOOGLE displayTimingProperties;
20707 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRefreshCycleDurationGOOGLE( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<VkRefreshCycleDurationGOOGLE *>( &displayTimingProperties ) ) );
20711 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getRefreshCycleDurationGOOGLE" )
20713 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( displayTimingProperties ) )
```

<a id="sym-1954136"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getPastPresentationTimingGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20724 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<std::vector<PastPresentationTimingGOOGLE>> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getPastPresentationTimingGOOGLE() const
```

AST · строки 20724–20766

```
20726 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPastPresentationTimingGOOGLE && "Function <vkGetPastPresentationTimingGOOGLE> requires <VK_GOOGLE_display_timing>" )
20729 Объявляет — std::vector<PastPresentationTimingGOOGLE> presentationTimings;
20730 Объявляет — uint32_t presentationTimingCount;
20731 Объявляет — Result result;
20732 Тело цикла — do
20734   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPastPresentationTimingGOOGLE( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), &presentationTimingCount, nullptr ) )
20736   Если ( ( result == Result::eSuccess ) && presentationTimingCount )
20738     Вызывает presentationTimings.resize( presentationTimingCount )
20739     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPastPresentationTimingGOOGLE( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), &presentationTimingCount, reinterpret_cast<VkPastPresentationTimingGOOGLE *>( presentationTimings.data() ) ) )
20732 Условие продолжения — ( result == Result::eIncomplete )
20747 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
20748   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getPastPresentationTimingGOOGLE", { Result::eSuccess, Result::eIncomplete, Result::eErrorOutOfDateKHR } )
20751   Ветка препроцессора — # else
20752     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getPastPresentationTimingGOOGLE" )
20755 Вызывает VULKAN_HPP_ASSERT( presentationTimingCount <= presentationTimings.size() )
20756 Если ( presentationTimingCount < presentationTimings.size() )
20758   Вызывает presentationTimings.resize( presentationTimingCount )
20761 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
20762   Возвращает ResultValue<std::vector<PastPresentationTimingGOOGLE>>( result, std::move( presentationTimings ) )
20763   Ветка препроцессора — # else
20764     Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( presentationTimings ) )
```

<a id="sym-1954137"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20771 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEXT(uint32_t firstDiscardRectangle,ArrayProxy<const Rect2D> const & discardRectangles) const
```

Границы Ctags · строки 20771–20780

```
20774 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDiscardRectangleEXT && "Function <vkCmdSetDiscardRectangleEXT> requires <VK_EXT_discard_rectangles>" )
20776 Вызывает getDispatcher()->vkCmdSetDiscardRectangleEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstDiscardRectangle, discardRectangles.size(), reinterpret_cast<const VkRect2D *>( discardRectangles.data() ) )
```

<a id="sym-1954138"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20784 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEnableEXT(Bool32 discardRectangleEnable) const
```

Границы Ctags · строки 20784–20790

```
20786 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDiscardRectangleEnableEXT && "Function <vkCmdSetDiscardRectangleEnableEXT> requires <VK_EXT_discard_rectangles>" )
20789 Вызывает getDispatcher()->vkCmdSetDiscardRectangleEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( discardRectangleEnable ) )
```

<a id="sym-1954139"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20794 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleModeEXT(DiscardRectangleModeEXT discardRectangleMode) const
```

Границы Ctags · строки 20794–20801

```
20796 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDiscardRectangleModeEXT && "Function <vkCmdSetDiscardRectangleModeEXT> requires <VK_EXT_discard_rectangles>" )
20799 Вызывает getDispatcher()->vkCmdSetDiscardRectangleModeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDiscardRectangleModeEXT>( discardRectangleMode ) )
```

<a id="sym-1954140"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setHdrMetadataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20806 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setHdrMetadataEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::SwapchainKHR> const & swapchains,ArrayProxy<const HdrMetadataEXT> const & metadata) const
```

AST · строки 20806–20823

```
20809 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetHdrMetadataEXT && "Function <vkSetHdrMetadataEXT> requires <VK_EXT_hdr_metadata>" )
20810 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
20811   Вызывает VULKAN_HPP_ASSERT( swapchains.size() == metadata.size() )
20812   Ветка препроцессора — # else
20813     Если ( swapchains.size() != metadata.size() )
20815       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Device::setHdrMetadataEXT: swapchains.size() != metadata.size()" );
20819 Вызывает getDispatcher()->vkSetHdrMetadataEXT( static_cast<VkDevice>( m_device ), swapchains.size(), reinterpret_cast<const VkSwapchainKHR *>( swapchains.data() ), reinterpret_cast<const VkHdrMetadataEXT *>( metadata.data() ) )
```

<a id="sym-1954141"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20829 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<RenderPass>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2KHR(RenderPassCreateInfo2 const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 20829–20842

```
20832 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRenderPass2KHR && "Function <vkCreateRenderPass2KHR> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
20835 Объявляет — VULKAN_HPP_NAMESPACE::RenderPass renderPass;
20836 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRenderPass2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkRenderPassCreateInfo2 *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkRenderPass *>( &renderPass ) ) );
20840 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRenderPass2KHR" )
20841 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, RenderPass( *this, *reinterpret_cast<VkRenderPass *>( &renderPass ), allocator ) )
```

<a id="sym-1954142"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20845 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2KHR(const RenderPassBeginInfo & renderPassBegin,const SubpassBeginInfo & subpassBeginInfo) const
```

Границы Ctags · строки 20845–20854

```
20848 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginRenderPass2KHR && "Function <vkCmdBeginRenderPass2KHR> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
20851 Вызывает getDispatcher()->vkCmdBeginRenderPass2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderPassBeginInfo *>( &renderPassBegin ), reinterpret_cast<const VkSubpassBeginInfo *>( &subpassBeginInfo ) )
```

<a id="sym-1954143"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20857 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2KHR(const SubpassBeginInfo & subpassBeginInfo,const SubpassEndInfo & subpassEndInfo) const
```

Границы Ctags · строки 20857–20865

```
20860 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdNextSubpass2KHR && "Function <vkCmdNextSubpass2KHR> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
20862 Вызывает getDispatcher()->vkCmdNextSubpass2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkSubpassBeginInfo *>( &subpassBeginInfo ), reinterpret_cast<const VkSubpassEndInfo *>( &subpassEndInfo ) )
```

<a id="sym-1954144"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20868 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2KHR(const SubpassEndInfo & subpassEndInfo) const
```

Границы Ctags · строки 20868–20874

```
20870 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRenderPass2KHR && "Function <vkCmdEndRenderPass2KHR> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
20873 Вызывает getDispatcher()->vkCmdEndRenderPass2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkSubpassEndInfo *>( &subpassEndInfo ) )
```

<a id="sym-1954145"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20879 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getStatus() const
```

AST · строки 20879–20895

```
20881 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSwapchainStatusKHR && "Function <vkGetSwapchainStatusKHR> requires <VK_KHR_shared_presentable_image>" )
20883 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSwapchainStatusKHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ) ) );
20886 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
20887   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getStatus", { Result::eSuccess, Result::eSuboptimalKHR, Result::eErrorOutOfDateKHR } )
20889   Ветка препроцессора — # else
20890     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getStatus", { Result::eSuccess, Result::eSuboptimalKHR } )
20894 Возвращает static_cast<Result>( result )
```

<a id="sym-1954146"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFencePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20902 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalFenceProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFencePropertiesKHR(const PhysicalDeviceExternalFenceInfo & externalFenceInfo) const
```

AST · строки 20902–20913

```
20904 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalFencePropertiesKHR && "Function <vkGetPhysicalDeviceExternalFencePropertiesKHR> requires <VK_KHR_external_fence_capabilities> or <VK_VERSION_1_1>" )
20907 Объявляет — ExternalFenceProperties externalFenceProperties;
20908 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalFencePropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalFenceInfo *>( &externalFenceInfo ), reinterpret_cast<VkExternalFenceProperties *>( &externalFenceProperties ) )
20912 Возвращает externalFenceProperties
```

<a id="sym-1954147"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20920 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceWin32HandleKHR(const ImportFenceWin32HandleInfoKHR & importFenceWin32HandleInfo) const
```

AST · строки 20920–20929

```
20922 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkImportFenceWin32HandleKHR && "Function <vkImportFenceWin32HandleKHR> requires <VK_KHR_external_fence_win32>" )
20924 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkImportFenceWin32HandleKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImportFenceWin32HandleInfoKHR *>( &importFenceWin32HandleInfo ) ) );
20926 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::importFenceWin32HandleKHR" )
20928 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954148"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20933 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceWin32HandleKHR(const FenceGetWin32HandleInfoKHR & getWin32HandleInfo) const
```

AST · строки 20933–20943

```
20935 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetFenceWin32HandleKHR && "Function <vkGetFenceWin32HandleKHR> requires <VK_KHR_external_fence_win32>" )
20937 Объявляет — HANDLE handle;
20938 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetFenceWin32HandleKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkFenceGetWin32HandleInfoKHR *>( &getWin32HandleInfo ), &handle ) );
20940 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getFenceWin32HandleKHR" )
20942 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( handle ) )
```

<a id="sym-1954149"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20949 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceFdKHR(const ImportFenceFdInfoKHR & importFenceFdInfo) const
```

AST · строки 20949–20958

```
20951 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkImportFenceFdKHR && "Function <vkImportFenceFdKHR> requires <VK_KHR_external_fence_fd>" )
20953 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkImportFenceFdKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImportFenceFdInfoKHR *>( &importFenceFdInfo ) ) );
20955 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::importFenceFdKHR" )
20957 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954150"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20961 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<int>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceFdKHR(const FenceGetFdInfoKHR & getFdInfo) const
```

Границы Ctags · строки 20961–20971

```
20963 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetFenceFdKHR && "Function <vkGetFenceFdKHR> requires <VK_KHR_external_fence_fd>" )
20965 Объявляет — int fd;
20966 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetFenceFdKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkFenceGetFdInfoKHR *>( &getFdInfo ), &fd ) );
20968 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getFenceFdKHR" )
20970 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( fd ) )
```

<a id="sym-1954151"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceQueryCountersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 20979 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<std::vector<PerformanceCounterKHR>,std::vector<PerformanceCounterDescriptionKHR>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceQueryCountersKHR(uint32_t queueFamilyIndex) const
```

AST · строки 20979–21013

```
20981 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR && "Function <vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR> requires <VK_KHR_performance_query>" )
20984 Объявляет — std::pair<std::vector<PerformanceCounterKHR>, std::vector<PerformanceCounterDescriptionKHR>> data_;
20985 Объявляет — std::vector<PerformanceCounterKHR> & counters = data_.first;
20986 Объявляет — std::vector<PerformanceCounterDescriptionKHR> & counterDescriptions = data_.second;
20987 Объявляет — uint32_t counterCount;
20988 Объявляет — Result result;
20989 Тело цикла — do
20991   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &counterCount, nullptr, nullptr ) )
20993   Если ( ( result == Result::eSuccess ) && counterCount )
20995     Вызывает counters.resize( counterCount )
20996     Вызывает counterDescriptions.resize( counterCount )
20997     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &counterCount, reinterpret_cast<VkPerformanceCounterKHR *>( counters.data() ), reinterpret_cast<VkPerformanceCounterDescriptionKHR *>( counterDescriptions.data() ) ) )
20989 Условие продолжения — ( result == Result::eIncomplete )
21005 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::enumerateQueueFamilyPerformanceQueryCountersKHR" )
21006 Вызывает VULKAN_HPP_ASSERT( counterCount <= counters.size() )
21007 Если ( counterCount < counters.size() )
21009   Вызывает counters.resize( counterCount )
21010   Вызывает counterDescriptions.resize( counterCount )
21012 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954152"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyPerformanceQueryPassesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21018 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint32_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyPerformanceQueryPassesKHR(const QueryPoolPerformanceCreateInfoKHR & performanceQueryCreateInfo) const
```

AST · строки 21018–21030

```
21020 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR && "Function <vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR> requires <VK_KHR_performance_query>" )
21023 Объявляет — uint32_t numPasses;
21024 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkQueryPoolPerformanceCreateInfoKHR *>( &performanceQueryCreateInfo ), &numPasses )
21029 Возвращает numPasses
```

<a id="sym-1954153"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireProfilingLockKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21033 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireProfilingLockKHR(const AcquireProfilingLockInfoKHR & info) const
```

AST · строки 21033–21042

```
21035 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireProfilingLockKHR && "Function <vkAcquireProfilingLockKHR> requires <VK_KHR_performance_query>" )
21037 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireProfilingLockKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAcquireProfilingLockInfoKHR *>( &info ) ) );
21039 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::acquireProfilingLockKHR" )
21041 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954154"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseProfilingLockKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21045 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseProfilingLockKHR() const
```

Границы Ctags · строки 21045–21050

```
21047 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkReleaseProfilingLockKHR && "Function <vkReleaseProfilingLockKHR> requires <VK_KHR_performance_query>" )
21049 Вызывает getDispatcher()->vkReleaseProfilingLockKHR( static_cast<VkDevice>( m_device ) )
```

<a id="sym-1954155"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21055 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR(const PhysicalDeviceSurfaceInfo2KHR * pSurfaceInfo,SurfaceCapabilities2KHR * pSurfaceCapabilities) const
```

AST · строки 21055–21064

```
21058 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2KHR && "Function <vkGetPhysicalDeviceSurfaceCapabilities2KHR> requires <VK_KHR_get_surface_capabilities2>" )
21060 Возвращает static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( pSurfaceInfo ), reinterpret_cast<VkSurfaceCapabilities2KHR *>( pSurfaceCapabilities ) ) )
```

<a id="sym-1954156"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21069 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceCapabilities2KHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

AST · строки 21069–21082

```
21071 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2KHR && "Function <vkGetPhysicalDeviceSurfaceCapabilities2KHR> requires <VK_KHR_get_surface_capabilities2>" )
21074 Объявляет — SurfaceCapabilities2KHR surfaceCapabilities;
21075 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), reinterpret_cast<VkSurfaceCapabilities2KHR *>( &surfaceCapabilities ) ) );
21079 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceCapabilities2KHR" )
21081 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( surfaceCapabilities ) )
```

<a id="sym-1954157"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21088 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

AST · строки 21088–21102

```
21090 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2KHR && "Function <vkGetPhysicalDeviceSurfaceCapabilities2KHR> requires <VK_KHR_get_surface_capabilities2>" )
21093 Объявляет — StructureChain<X, Y, Z...> structureChain;
21094 Объявляет — SurfaceCapabilities2KHR & surfaceCapabilities = structureChain.template get<SurfaceCapabilities2KHR>();
21095 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceCapabilities2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), reinterpret_cast<VkSurfaceCapabilities2KHR *>( &surfaceCapabilities ) ) );
21099 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceCapabilities2KHR" )
21101 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954158"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21107 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<SurfaceFormat2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

AST · строки 21107–21139

```
21109 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceFormats2KHR && "Function <vkGetPhysicalDeviceSurfaceFormats2KHR> requires <VK_KHR_get_surface_capabilities2>" )
21112 Объявляет — std::vector<SurfaceFormat2KHR> surfaceFormats;
21113 Объявляет — uint32_t surfaceFormatCount;
21114 Объявляет — Result result;
21115 Тело цикла — do
21117   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceFormats2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), &surfaceFormatCount, nullptr ) )
21122   Если ( ( result == Result::eSuccess ) && surfaceFormatCount )
21124     Вызывает surfaceFormats.resize( surfaceFormatCount )
21125     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceFormats2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), &surfaceFormatCount, reinterpret_cast<VkSurfaceFormat2KHR *>( surfaceFormats.data() ) ) )
21115 Условие продолжения — ( result == Result::eIncomplete )
21132 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceFormats2KHR" )
21133 Вызывает VULKAN_HPP_ASSERT( surfaceFormatCount <= surfaceFormats.size() )
21134 Если ( surfaceFormatCount < surfaceFormats.size() )
21136   Вызывает surfaceFormats.resize( surfaceFormatCount )
21138 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( surfaceFormats ) )
```

<a id="sym-1954159"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21145 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<StructureChain>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

AST · строки 21145–21187

```
21147 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfaceFormats2KHR && "Function <vkGetPhysicalDeviceSurfaceFormats2KHR> requires <VK_KHR_get_surface_capabilities2>" )
21150 Объявляет — std::vector<StructureChain> structureChains;
21151 Объявляет — std::vector<SurfaceFormat2KHR> surfaceFormats;
21152 Объявляет — uint32_t surfaceFormatCount;
21153 Объявляет — Result result;
21154 Тело цикла — do
21156   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceFormats2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), &surfaceFormatCount, nullptr ) )
21161   Если ( ( result == Result::eSuccess ) && surfaceFormatCount )
21163     Вызывает structureChains.resize( surfaceFormatCount )
21164     Вызывает surfaceFormats.resize( surfaceFormatCount )
21165     Цикл — for ( uint32_t i = 0; i < surfaceFormatCount; i++ )
21167       Записывает в surfaceFormats[i].pNext значение structureChains[i].template get<SurfaceFormat2KHR>().pNext
21169     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfaceFormats2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), &surfaceFormatCount, reinterpret_cast<VkSurfaceFormat2KHR *>( surfaceFormats.data() ) ) )
21154 Условие продолжения — ( result == Result::eIncomplete )
21176 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfaceFormats2KHR" )
21177 Вызывает VULKAN_HPP_ASSERT( surfaceFormatCount <= surfaceFormats.size() )
21178 Если ( surfaceFormatCount < surfaceFormats.size() )
21180   Вызывает structureChains.resize( surfaceFormatCount )
21182 Цикл — for ( uint32_t i = 0; i < surfaceFormatCount; i++ )
21184   Записывает в structureChains[i].template get<SurfaceFormat2KHR>() значение surfaceFormats[i]
21186 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChains ) )
```

<a id="sym-1954160"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21193 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayProperties2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayProperties2KHR() const
```

Границы Ctags · строки 21193–21219

```
21195 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceDisplayProperties2KHR && "Function <vkGetPhysicalDeviceDisplayProperties2KHR> requires <VK_KHR_get_display_properties2>" )
21198 Объявляет — std::vector<DisplayProperties2KHR> properties;
21199 Объявляет — uint32_t propertyCount;
21200 Объявляет — Result result;
21201 Тело цикла — do
21203   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
21205   Если ( ( result == Result::eSuccess ) && propertyCount )
21207     Вызывает properties.resize( propertyCount )
21208     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkDisplayProperties2KHR *>( properties.data() ) ) )
21201 Условие продолжения — ( result == Result::eIncomplete )
21212 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDisplayProperties2KHR" )
21213 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
21214 Если ( propertyCount < properties.size() )
21216   Вызывает properties.resize( propertyCount )
21218 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954161"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21224 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayPlaneProperties2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneProperties2KHR() const
```

AST · строки 21224–21250

```
21226 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceDisplayPlaneProperties2KHR && "Function <vkGetPhysicalDeviceDisplayPlaneProperties2KHR> requires <VK_KHR_get_display_properties2>" )
21229 Объявляет — std::vector<DisplayPlaneProperties2KHR> properties;
21230 Объявляет — uint32_t propertyCount;
21231 Объявляет — Result result;
21232 Тело цикла — do
21234   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayPlaneProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
21236   Если ( ( result == Result::eSuccess ) && propertyCount )
21238     Вызывает properties.resize( propertyCount )
21239     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceDisplayPlaneProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkDisplayPlaneProperties2KHR *>( properties.data() ) ) )
21232 Условие продолжения — ( result == Result::eIncomplete )
21243 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDisplayPlaneProperties2KHR" )
21244 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
21245 Если ( propertyCount < properties.size() )
21247   Вызывает properties.resize( propertyCount )
21249 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954162"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21254 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DisplayModeProperties2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2() const
```

Границы Ctags · строки 21254–21283

```
21256 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDisplayModeProperties2KHR && "Function <vkGetDisplayModeProperties2KHR> requires <VK_KHR_get_display_properties2>" )
21259 Объявляет — std::vector<DisplayModeProperties2KHR> properties;
21260 Объявляет — uint32_t propertyCount;
21261 Объявляет — Result result;
21262 Тело цикла — do
21264   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayModeProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), &propertyCount, nullptr ) )
21266   Если ( ( result == Result::eSuccess ) && propertyCount )
21268     Вызывает properties.resize( propertyCount )
21269     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayModeProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), &propertyCount, reinterpret_cast<VkDisplayModeProperties2KHR *>( properties.data() ) ) )
21262 Условие продолжения — ( result == Result::eIncomplete )
21276 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DisplayKHR::getModeProperties2" )
21277 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
21278 Если ( propertyCount < properties.size() )
21280   Вызывает properties.resize( propertyCount )
21282 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954163"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21288 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<StructureChain>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2() const
```

Границы Ctags · строки 21288–21327

```
21290 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDisplayModeProperties2KHR && "Function <vkGetDisplayModeProperties2KHR> requires <VK_KHR_get_display_properties2>" )
21293 Объявляет — std::vector<StructureChain> structureChains;
21294 Объявляет — std::vector<DisplayModeProperties2KHR> properties;
21295 Объявляет — uint32_t propertyCount;
21296 Объявляет — Result result;
21297 Тело цикла — do
21299   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayModeProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), &propertyCount, nullptr ) )
21301   Если ( ( result == Result::eSuccess ) && propertyCount )
21303     Вызывает structureChains.resize( propertyCount )
21304     Вызывает properties.resize( propertyCount )
21305     Цикл — for ( uint32_t i = 0; i < propertyCount; i++ )
21307       Записывает в properties[i].pNext значение structureChains[i].template get<DisplayModeProperties2KHR>().pNext
21309     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDisplayModeProperties2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ), &propertyCount, reinterpret_cast<VkDisplayModeProperties2KHR *>( properties.data() ) ) )
21297 Условие продолжения — ( result == Result::eIncomplete )
21316 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DisplayKHR::getModeProperties2" )
21317 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
21318 Если ( propertyCount < properties.size() )
21320   Вызывает structureChains.resize( propertyCount )
21322 Цикл — for ( uint32_t i = 0; i < propertyCount; i++ )
21324   Записывает в structureChains[i].template get<DisplayModeProperties2KHR>() значение properties[i]
21326 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChains ) )
```

<a id="sym-1954164"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21332 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DisplayPlaneCapabilities2KHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneCapabilities2KHR(const DisplayPlaneInfo2KHR & displayPlaneInfo) const
```

AST · строки 21332–21345

```
21334 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDisplayPlaneCapabilities2KHR && "Function <vkGetDisplayPlaneCapabilities2KHR> requires <VK_KHR_get_display_properties2>" )
21337 Объявляет — DisplayPlaneCapabilities2KHR capabilities;
21338 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDisplayPlaneCapabilities2KHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkDisplayPlaneInfo2KHR *>( &displayPlaneInfo ), reinterpret_cast<VkDisplayPlaneCapabilities2KHR *>( &capabilities ) ) );
21342 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDisplayPlaneCapabilities2KHR" )
21344 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( capabilities ) )
```

<a id="sym-1954165"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createIOSSurfaceMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21352 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createIOSSurfaceMVK(IOSSurfaceCreateInfoMVK const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 21352–21364

```
21355 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateIOSSurfaceMVK && "Function <vkCreateIOSSurfaceMVK> requires <VK_MVK_ios_surface>" )
21357 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
21358 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateIOSSurfaceMVK( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkIOSSurfaceCreateInfoMVK *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
21362 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createIOSSurfaceMVK" )
21363 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954166"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createMacOSSurfaceMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21372 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createMacOSSurfaceMVK(MacOSSurfaceCreateInfoMVK const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 21372–21384

```
21375 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateMacOSSurfaceMVK && "Function <vkCreateMacOSSurfaceMVK> requires <VK_MVK_macos_surface>" )
21377 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
21378 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateMacOSSurfaceMVK( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkMacOSSurfaceCreateInfoMVK *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
21382 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createMacOSSurfaceMVK" )
21383 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954167"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21391 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT(const DebugUtilsObjectNameInfoEXT & nameInfo) const
```

AST · строки 21391–21400

```
21393 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetDebugUtilsObjectNameEXT && "Function <vkSetDebugUtilsObjectNameEXT> requires <VK_EXT_debug_utils>" )
21395 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetDebugUtilsObjectNameEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDebugUtilsObjectNameInfoEXT *>( &nameInfo ) ) );
21397 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::setDebugUtilsObjectNameEXT" )
21399 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954168"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21405 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT(HandleType const & handle,std::string const & name) const
```

AST · строки 21405–21414

```
21407 Вызывает VULKAN_HPP_STATIC_ASSERT( VULKAN_HPP_NAMESPACE::isVulkanHandleType<HandleType>::value, "HandleType must be a Vulkan handle type" )
21409 Объявляет — VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT nameInfo;
21410 Записывает в nameInfo.objectType значение handle.objectType
21411 Записывает в nameInfo.objectHandle значение reinterpret_cast<uint64_t>( static_cast<typename HandleType::CType>( handle ) )
21412 Записывает в nameInfo.pObjectName значение name.c_str()
21413 Возвращает setDebugUtilsObjectNameEXT( nameInfo )
```

<a id="sym-1954169"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21417 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT(const DebugUtilsObjectTagInfoEXT & tagInfo) const
```

AST · строки 21417–21426

```
21419 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetDebugUtilsObjectTagEXT && "Function <vkSetDebugUtilsObjectTagEXT> requires <VK_EXT_debug_utils>" )
21421 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetDebugUtilsObjectTagEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDebugUtilsObjectTagInfoEXT *>( &tagInfo ) ) );
21423 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::setDebugUtilsObjectTagEXT" )
21425 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954170"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21432 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT(HandleType const & handle,uint64_t name,TagType const & tag) const
```

AST · строки 21432–21443

```
21434 Вызывает VULKAN_HPP_STATIC_ASSERT( VULKAN_HPP_NAMESPACE::isVulkanHandleType<HandleType>::value, "HandleType must be a Vulkan handle type" )
21436 Объявляет — VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT tagInfo;
21437 Записывает в tagInfo.objectType значение handle.objectType
21438 Записывает в tagInfo.objectHandle значение reinterpret_cast<uint64_t>( static_cast<typename HandleType::CType>( handle ) )
21439 Записывает в tagInfo.tagName значение name
21440 Записывает в tagInfo.tagSize значение sizeof( TagType )
21441 Записывает в tagInfo.pTag значение &tag
21442 Возвращает setDebugUtilsObjectTagEXT( tagInfo )
```

<a id="sym-1954171"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::beginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21447 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::beginDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Границы Ctags · строки 21447–21452

```
21449 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueBeginDebugUtilsLabelEXT && "Function <vkQueueBeginDebugUtilsLabelEXT> requires <VK_EXT_debug_utils>" )
21451 Вызывает getDispatcher()->vkQueueBeginDebugUtilsLabelEXT( static_cast<VkQueue>( m_queue ), reinterpret_cast<const VkDebugUtilsLabelEXT *>( &labelInfo ) )
```

<a id="sym-1954172"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::endDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21456 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::endDebugUtilsLabelEXT() const
```

Границы Ctags · строки 21456–21461

```
21458 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueEndDebugUtilsLabelEXT && "Function <vkQueueEndDebugUtilsLabelEXT> requires <VK_EXT_debug_utils>" )
21460 Вызывает getDispatcher()->vkQueueEndDebugUtilsLabelEXT( static_cast<VkQueue>( m_queue ) )
```

<a id="sym-1954173"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::insertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21465 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::insertDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Границы Ctags · строки 21465–21470

```
21467 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueInsertDebugUtilsLabelEXT && "Function <vkQueueInsertDebugUtilsLabelEXT> requires <VK_EXT_debug_utils>" )
21469 Вызывает getDispatcher()->vkQueueInsertDebugUtilsLabelEXT( static_cast<VkQueue>( m_queue ), reinterpret_cast<const VkDebugUtilsLabelEXT *>( &labelInfo ) )
```

<a id="sym-1954174"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21474 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Границы Ctags · строки 21474–21480

```
21476 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginDebugUtilsLabelEXT && "Function <vkCmdBeginDebugUtilsLabelEXT> requires <VK_EXT_debug_utils>" )
21478 Вызывает getDispatcher()->vkCmdBeginDebugUtilsLabelEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDebugUtilsLabelEXT *>( &labelInfo ) )
```

<a id="sym-1954175"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21483 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endDebugUtilsLabelEXT() const
```

Границы Ctags · строки 21483–21488

```
21485 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndDebugUtilsLabelEXT && "Function <vkCmdEndDebugUtilsLabelEXT> requires <VK_EXT_debug_utils>" )
21487 Вызывает getDispatcher()->vkCmdEndDebugUtilsLabelEXT( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1954176"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21492 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Границы Ctags · строки 21492–21498

```
21494 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdInsertDebugUtilsLabelEXT && "Function <vkCmdInsertDebugUtilsLabelEXT> requires <VK_EXT_debug_utils>" )
21496 Вызывает getDispatcher()->vkCmdInsertDebugUtilsLabelEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDebugUtilsLabelEXT *>( &labelInfo ) )
```

<a id="sym-1954177"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21503 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DebugUtilsMessengerEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDebugUtilsMessengerEXT(DebugUtilsMessengerCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 21503–21517

```
21506 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDebugUtilsMessengerEXT && "Function <vkCreateDebugUtilsMessengerEXT> requires <VK_EXT_debug_utils>" )
21508 Объявляет — VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT messenger;
21509 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDebugUtilsMessengerEXT( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkDebugUtilsMessengerCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDebugUtilsMessengerEXT *>( &messenger ) ) );
21514 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createDebugUtilsMessengerEXT" )
21515 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DebugUtilsMessengerEXT( *this, *reinterpret_cast<VkDebugUtilsMessengerEXT *>( &messenger ), allocator ) )
```

<a id="sym-1954178"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::submitDebugUtilsMessageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21521 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::submitDebugUtilsMessageEXT(DebugUtilsMessageSeverityFlagBitsEXT messageSeverity,DebugUtilsMessageTypeFlagsEXT messageTypes,const DebugUtilsMessengerCallbackDataEXT & callbackData) const
```

AST · строки 21521–21531

```
21525 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSubmitDebugUtilsMessageEXT && "Function <vkSubmitDebugUtilsMessageEXT> requires <VK_EXT_debug_utils>" )
21527 Вызывает getDispatcher()->vkSubmitDebugUtilsMessageEXT( static_cast<VkInstance>( m_instance ), static_cast<VkDebugUtilsMessageSeverityFlagBitsEXT>( messageSeverity ), static_cast<VkDebugUtilsMessageTypeFlagsEXT>( messageTypes ), reinterpret_cast<const VkDebugUtilsMessengerCallbackDataEXT *>( &callbackData ) )
```

<a id="sym-1954179"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21537 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID(const struct AHardwareBuffer * buffer,AndroidHardwareBufferPropertiesANDROID * pProperties) const
```

AST · строки 21537–21544

```
21540 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAndroidHardwareBufferPropertiesANDROID && "Function <vkGetAndroidHardwareBufferPropertiesANDROID> requires <VK_ANDROID_external_memory_android_hardware_buffer>" )
21542 Возвращает static_cast<Result>( getDispatcher()->vkGetAndroidHardwareBufferPropertiesANDROID( static_cast<VkDevice>( m_device ), buffer, reinterpret_cast<VkAndroidHardwareBufferPropertiesANDROID *>( pProperties ) ) )
```

<a id="sym-1954180"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21549 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<AndroidHardwareBufferPropertiesANDROID>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID(const struct AHardwareBuffer & buffer) const
```

AST · строки 21549–21560

```
21551 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAndroidHardwareBufferPropertiesANDROID && "Function <vkGetAndroidHardwareBufferPropertiesANDROID> requires <VK_ANDROID_external_memory_android_hardware_buffer>" )
21554 Объявляет — AndroidHardwareBufferPropertiesANDROID properties;
21555 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetAndroidHardwareBufferPropertiesANDROID( static_cast<VkDevice>( m_device ), &buffer, reinterpret_cast<VkAndroidHardwareBufferPropertiesANDROID *>( &properties ) ) );
21557 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getAndroidHardwareBufferPropertiesANDROID" )
21559 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954181"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21566 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID(const struct AHardwareBuffer & buffer) const
```

AST · строки 21566–21578

```
21568 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAndroidHardwareBufferPropertiesANDROID && "Function <vkGetAndroidHardwareBufferPropertiesANDROID> requires <VK_ANDROID_external_memory_android_hardware_buffer>" )
21571 Объявляет — StructureChain<X, Y, Z...> structureChain;
21572 Объявляет — AndroidHardwareBufferPropertiesANDROID & properties = structureChain.template get<AndroidHardwareBufferPropertiesANDROID>();
21573 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetAndroidHardwareBufferPropertiesANDROID( static_cast<VkDevice>( m_device ), &buffer, reinterpret_cast<VkAndroidHardwareBufferPropertiesANDROID *>( &properties ) ) );
21575 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getAndroidHardwareBufferPropertiesANDROID" )
21577 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954182"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryAndroidHardwareBufferANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21583 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<struct AHardwareBuffer * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryAndroidHardwareBufferANDROID(const MemoryGetAndroidHardwareBufferInfoANDROID & info) const
```

AST · строки 21583–21594

```
21585 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryAndroidHardwareBufferANDROID && "Function <vkGetMemoryAndroidHardwareBufferANDROID> requires <VK_ANDROID_external_memory_android_hardware_buffer>" )
21588 Объявляет — struct AHardwareBuffer * buffer;
21589 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryAndroidHardwareBufferANDROID( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetAndroidHardwareBufferInfoANDROID *>( &info ), &buffer ) );
21591 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryAndroidHardwareBufferANDROID" )
21593 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( buffer ) )
```

<a id="sym-1954183"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelinesAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21603 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelinesAMDX(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<ExecutionGraphPipelineCreateInfoAMDX> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 21603–21630

```
21607 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateExecutionGraphPipelinesAMDX && "Function <vkCreateExecutionGraphPipelinesAMDX> requires <VK_AMDX_shader_enqueue>" )
21610 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Pipeline> pipelines( createInfos.size() );
21611 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateExecutionGraphPipelinesAMDX( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, createInfos.size(), reinterpret_cast<const VkExecutionGraphPipelineCreateInfoAMDX *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( pipelines.data() ) ) );
21618 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createExecutionGraphPipelinesAMDX", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
21620 Объявляет — std::vector<Pipeline> pipelinesRAII;
21621 Если ( result == Result::eSuccess )
21623   Вызывает pipelinesRAII.reserve( pipelines.size() )
21624   Перебор — for ( auto & pipeline : pipelines )
21626     Вызывает pipelinesRAII.emplace_back( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result )
21629 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelinesRAII ) )
```

<a id="sym-1954184"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelineAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21635 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelineAMDX(Optional<const PipelineCache> const & pipelineCache,ExecutionGraphPipelineCreateInfoAMDX const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 21635–21653

```
21639 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateExecutionGraphPipelinesAMDX && "Function <vkCreateExecutionGraphPipelinesAMDX> requires <VK_AMDX_shader_enqueue>" )
21642 Объявляет — VULKAN_HPP_NAMESPACE::Pipeline pipeline;
21643 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateExecutionGraphPipelinesAMDX( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, 1, reinterpret_cast<const VkExecutionGraphPipelineCreateInfoAMDX *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( &pipeline ) ) );
21650 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createExecutionGraphPipelineAMDX", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
21652 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Pipeline( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result ) )
```

<a id="sym-1954185"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphScratchSizeAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21658 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ExecutionGraphPipelineScratchSizeAMDX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphScratchSizeAMDX() const
```

AST · строки 21658–21669

```
21660 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetExecutionGraphPipelineScratchSizeAMDX && "Function <vkGetExecutionGraphPipelineScratchSizeAMDX> requires <VK_AMDX_shader_enqueue>" )
21663 Объявляет — ExecutionGraphPipelineScratchSizeAMDX sizeInfo;
21664 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetExecutionGraphPipelineScratchSizeAMDX( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), reinterpret_cast<VkExecutionGraphPipelineScratchSizeAMDX *>( &sizeInfo ) ) );
21666 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getExecutionGraphScratchSizeAMDX" )
21668 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( sizeInfo ) )
```

<a id="sym-1954186"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphNodeIndexAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21674 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<uint32_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphNodeIndexAMDX(const PipelineShaderStageNodeCreateInfoAMDX & nodeInfo) const
```

AST · строки 21674–21688

```
21676 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetExecutionGraphPipelineNodeIndexAMDX && "Function <vkGetExecutionGraphPipelineNodeIndexAMDX> requires <VK_AMDX_shader_enqueue>" )
21679 Объявляет — uint32_t nodeIndex;
21680 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetExecutionGraphPipelineNodeIndexAMDX( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), reinterpret_cast<const VkPipelineShaderStageNodeCreateInfoAMDX *>( &nodeInfo ), &nodeIndex ) );
21685 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getExecutionGraphNodeIndexAMDX" )
21687 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( nodeIndex ) )
```

<a id="sym-1954187"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::initializeGraphScratchMemoryAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21692 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::initializeGraphScratchMemoryAMDX(VULKAN_HPP_NAMESPACE::Pipeline executionGraph,DeviceAddress scratch,DeviceSize scratchSize) const
```

AST · строки 21692–21703

```
21696 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdInitializeGraphScratchMemoryAMDX && "Function <vkCmdInitializeGraphScratchMemoryAMDX> requires <VK_AMDX_shader_enqueue>" )
21699 Вызывает getDispatcher()->vkCmdInitializeGraphScratchMemoryAMDX( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipeline>( executionGraph ), static_cast<VkDeviceAddress>( scratch ), static_cast<VkDeviceSize>( scratchSize ) )
```

<a id="sym-1954188"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21707 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX & countInfo) const
```

AST · строки 21707–21715

```
21709 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchGraphAMDX && "Function <vkCmdDispatchGraphAMDX> requires <VK_AMDX_shader_enqueue>" )
21711 Вызывает getDispatcher()->vkCmdDispatchGraphAMDX( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( scratch ), static_cast<VkDeviceSize>( scratchSize ), reinterpret_cast<const VkDispatchGraphCountInfoAMDX *>( &countInfo ) )
```

<a id="sym-1954189"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21719 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX & countInfo) const
```

AST · строки 21719–21729

```
21723 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchGraphIndirectAMDX && "Function <vkCmdDispatchGraphIndirectAMDX> requires <VK_AMDX_shader_enqueue>" )
21725 Вызывает getDispatcher()->vkCmdDispatchGraphIndirectAMDX( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( scratch ), static_cast<VkDeviceSize>( scratchSize ), reinterpret_cast<const VkDispatchGraphCountInfoAMDX *>( &countInfo ) )
```

<a id="sym-1954190"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectCountAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21734 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectCountAMDX(DeviceAddress scratch,DeviceSize scratchSize,DeviceAddress countInfo) const
```

AST · строки 21734–21743

```
21736 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchGraphIndirectCountAMDX && "Function <vkCmdDispatchGraphIndirectCountAMDX> requires <VK_AMDX_shader_enqueue>" )
21739 Вызывает getDispatcher()->vkCmdDispatchGraphIndirectCountAMDX( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( scratch ), static_cast<VkDeviceSize>( scratchSize ), static_cast<VkDeviceAddress>( countInfo ) )
```

<a id="sym-1954191"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeSamplerDescriptorsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21750 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeSamplerDescriptorsEXT(ArrayProxy<const SamplerCreateInfo> const & samplers,ArrayProxy<const HostAddressRangeEXT> const & descriptors) const
```

AST · строки 21750–21771

```
21753 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWriteSamplerDescriptorsEXT && "Function <vkWriteSamplerDescriptorsEXT> requires <VK_EXT_descriptor_heap>" )
21754 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
21755   Вызывает VULKAN_HPP_ASSERT( samplers.size() == descriptors.size() )
21756   Ветка препроцессора — # else
21757     Если ( samplers.size() != descriptors.size() )
21759       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Device::writeSamplerDescriptorsEXT: samplers.size() != descriptors.size()" );
21763 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWriteSamplerDescriptorsEXT( static_cast<VkDevice>( m_device ), samplers.size(), reinterpret_cast<const VkSamplerCreateInfo *>( samplers.data() ), reinterpret_cast<const VkHostAddressRangeEXT *>( descriptors.data() ) ) );
21768 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::writeSamplerDescriptorsEXT" )
21770 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954192"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeResourceDescriptorsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21776 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeResourceDescriptorsEXT(ArrayProxy<const ResourceDescriptorInfoEXT> const & resources,ArrayProxy<const HostAddressRangeEXT> const & descriptors) const
```

AST · строки 21776–21797

```
21779 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWriteResourceDescriptorsEXT && "Function <vkWriteResourceDescriptorsEXT> requires <VK_EXT_descriptor_heap>" )
21780 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
21781   Вызывает VULKAN_HPP_ASSERT( resources.size() == descriptors.size() )
21782   Ветка препроцессора — # else
21783     Если ( resources.size() != descriptors.size() )
21785       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Device::writeResourceDescriptorsEXT: resources.size() != descriptors.size()" );
21789 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWriteResourceDescriptorsEXT( static_cast<VkDevice>( m_device ), resources.size(), reinterpret_cast<const VkResourceDescriptorInfoEXT *>( resources.data() ), reinterpret_cast<const VkHostAddressRangeEXT *>( descriptors.data() ) ) );
21794 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::writeResourceDescriptorsEXT" )
21796 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954193"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindSamplerHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21800 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindSamplerHeapEXT(const BindHeapInfoEXT & bindInfo) const
```

Границы Ctags · строки 21800–21805

```
21802 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindSamplerHeapEXT && "Function <vkCmdBindSamplerHeapEXT> requires <VK_EXT_descriptor_heap>" )
21804 Вызывает getDispatcher()->vkCmdBindSamplerHeapEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBindHeapInfoEXT *>( &bindInfo ) )
```

<a id="sym-1954194"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindResourceHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21808 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindResourceHeapEXT(const BindHeapInfoEXT & bindInfo) const
```

Границы Ctags · строки 21808–21813

```
21810 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindResourceHeapEXT && "Function <vkCmdBindResourceHeapEXT> requires <VK_EXT_descriptor_heap>" )
21812 Вызывает getDispatcher()->vkCmdBindResourceHeapEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBindHeapInfoEXT *>( &bindInfo ) )
```

<a id="sym-1954195"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21816 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDataEXT(const PushDataInfoEXT & pushDataInfo) const
```

Границы Ctags · строки 21816–21821

```
21818 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDataEXT && "Function <vkCmdPushDataEXT> requires <VK_EXT_descriptor_heap>" )
21820 Вызывает getDispatcher()->vkCmdPushDataEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushDataInfoEXT *>( &pushDataInfo ) )
```

<a id="sym-1954196"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21826 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<HostAddressRangeEXT>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::Image> const & images) const
```

AST · строки 21826–21838

```
21828 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageOpaqueCaptureDataEXT && "Function <vkGetImageOpaqueCaptureDataEXT> requires <VK_EXT_descriptor_heap>" )
21830 Объявляет — std::vector<HostAddressRangeEXT> datas( images.size() );
21831 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetImageOpaqueCaptureDataEXT( static_cast<VkDevice>( m_device ), images.size(), reinterpret_cast<const VkImage *>( images.data() ), reinterpret_cast<VkHostAddressRangeEXT *>( datas.data() ) ) );
21835 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getImageOpaqueCaptureDataEXT" )
21837 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( datas ) )
```

<a id="sym-1954197"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21843 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<HostAddressRangeEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT(const VULKAN_HPP_NAMESPACE::Image & image) const
```

AST · строки 21843–21853

```
21845 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageOpaqueCaptureDataEXT && "Function <vkGetImageOpaqueCaptureDataEXT> requires <VK_EXT_descriptor_heap>" )
21847 Объявляет — HostAddressRangeEXT data;
21848 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetImageOpaqueCaptureDataEXT( static_cast<VkDevice>( m_device ), 1, reinterpret_cast<const VkImage *>( &image ), reinterpret_cast<VkHostAddressRangeEXT *>( &data ) ) );
21850 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getImageOpaqueCaptureDataEXT" )
21852 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954198"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDescriptorSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21857 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDescriptorSizeEXT(DescriptorType descriptorType) const
```

AST · строки 21857–21866

```
21859 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceDescriptorSizeEXT && "Function <vkGetPhysicalDeviceDescriptorSizeEXT> requires <VK_EXT_descriptor_heap>" )
21862 Объявляет — VkDeviceSize result = getDispatcher()->vkGetPhysicalDeviceDescriptorSizeEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDescriptorType>( descriptorType ) );
21865 Возвращает static_cast<DeviceSize>( result )
```

<a id="sym-1954199"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerCustomBorderColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21871 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<uint32_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerCustomBorderColorEXT(const SamplerCustomBorderColorCreateInfoEXT & borderColor,Bool32 requestIndex) const
```

AST · строки 21871–21884

```
21873 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkRegisterCustomBorderColorEXT && "Function <vkRegisterCustomBorderColorEXT> requires <VK_EXT_descriptor_heap>" )
21875 Объявляет — uint32_t index;
21876 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkRegisterCustomBorderColorEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSamplerCustomBorderColorCreateInfoEXT *>( &borderColor ), static_cast<VkBool32>( requestIndex ), &index ) );
21881 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::registerCustomBorderColorEXT" )
21883 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( index ) )
```

<a id="sym-1954200"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unregisterCustomBorderColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21888 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unregisterCustomBorderColorEXT(uint32_t index) const
```

Границы Ctags · строки 21888–21893

```
21890 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUnregisterCustomBorderColorEXT && "Function <vkUnregisterCustomBorderColorEXT> requires <VK_EXT_descriptor_heap>" )
21892 Вызывает getDispatcher()->vkUnregisterCustomBorderColorEXT( static_cast<VkDevice>( m_device ), index )
```

<a id="sym-1954201"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21898 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<HostAddressRangeEXT>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM(ArrayProxy<const VULKAN_HPP_NAMESPACE::TensorARM> const & tensors) const
```

AST · строки 21898–21910

```
21900 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetTensorOpaqueCaptureDataARM && "Function <vkGetTensorOpaqueCaptureDataARM> requires <VK_EXT_descriptor_heap>" )
21902 Объявляет — std::vector<HostAddressRangeEXT> datas( tensors.size() );
21903 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetTensorOpaqueCaptureDataARM( static_cast<VkDevice>( m_device ), tensors.size(), reinterpret_cast<const VkTensorARM *>( tensors.data() ), reinterpret_cast<VkHostAddressRangeEXT *>( datas.data() ) ) );
21907 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getTensorOpaqueCaptureDataARM" )
21909 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( datas ) )
```

<a id="sym-1954202"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21915 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<HostAddressRangeEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM(const VULKAN_HPP_NAMESPACE::TensorARM & tensor) const
```

AST · строки 21915–21925

```
21917 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetTensorOpaqueCaptureDataARM && "Function <vkGetTensorOpaqueCaptureDataARM> requires <VK_EXT_descriptor_heap>" )
21919 Объявляет — HostAddressRangeEXT data;
21920 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetTensorOpaqueCaptureDataARM( static_cast<VkDevice>( m_device ), 1, reinterpret_cast<const VkTensorARM *>( &tensor ), reinterpret_cast<VkHostAddressRangeEXT *>( &data ) ) );
21922 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getTensorOpaqueCaptureDataARM" )
21924 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954203"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21930 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEXT(const SampleLocationsInfoEXT & sampleLocationsInfo) const
```

Границы Ctags · строки 21930–21936

```
21932 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetSampleLocationsEXT && "Function <vkCmdSetSampleLocationsEXT> requires <VK_EXT_sample_locations>" )
21934 Вызывает getDispatcher()->vkCmdSetSampleLocationsEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkSampleLocationsInfoEXT *>( &sampleLocationsInfo ) )
```

<a id="sym-1954204"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMultisamplePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21941 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MultisamplePropertiesEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMultisamplePropertiesEXT(SampleCountFlagBits samples) const
```

AST · строки 21941–21952

```
21943 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceMultisamplePropertiesEXT && "Function <vkGetPhysicalDeviceMultisamplePropertiesEXT> requires <VK_EXT_sample_locations>" )
21946 Объявляет — MultisamplePropertiesEXT multisampleProperties;
21947 Вызывает getDispatcher()->vkGetPhysicalDeviceMultisamplePropertiesEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkSampleCountFlagBits>( samples ), reinterpret_cast<VkMultisamplePropertiesEXT *>( &multisampleProperties ) )
21951 Возвращает multisampleProperties
```

<a id="sym-1954205"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21959 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR(const ImageMemoryRequirementsInfo2 & info) const
```

AST · строки 21959–21970

```
21961 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageMemoryRequirements2KHR && "Function <vkGetImageMemoryRequirements2KHR> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
21964 Объявляет — MemoryRequirements2 memoryRequirements;
21965 Вызывает getDispatcher()->vkGetImageMemoryRequirements2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
21969 Возвращает memoryRequirements
```

<a id="sym-1954206"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21976 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR(const ImageMemoryRequirementsInfo2 & info) const
```

AST · строки 21976–21988

```
21978 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageMemoryRequirements2KHR && "Function <vkGetImageMemoryRequirements2KHR> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
21981 Объявляет — StructureChain<X, Y, Z...> structureChain;
21982 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
21983 Вызывает getDispatcher()->vkGetImageMemoryRequirements2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
21987 Возвращает structureChain
```

<a id="sym-1954207"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 21993 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR(const BufferMemoryRequirementsInfo2 & info) const
```

AST · строки 21993–22004

```
21995 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferMemoryRequirements2KHR && "Function <vkGetBufferMemoryRequirements2KHR> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
21998 Объявляет — MemoryRequirements2 memoryRequirements;
21999 Вызывает getDispatcher()->vkGetBufferMemoryRequirements2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
22003 Возвращает memoryRequirements
```

<a id="sym-1954208"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22010 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR(const BufferMemoryRequirementsInfo2 & info) const
```

AST · строки 22010–22022

```
22012 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferMemoryRequirements2KHR && "Function <vkGetBufferMemoryRequirements2KHR> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
22015 Объявляет — StructureChain<X, Y, Z...> structureChain;
22016 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
22017 Вызывает getDispatcher()->vkGetBufferMemoryRequirements2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
22021 Возвращает structureChain
```

<a id="sym-1954209"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22027 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2KHR(const ImageSparseMemoryRequirementsInfo2 & info) const
```

AST · строки 22027–22048

```
22029 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSparseMemoryRequirements2KHR && "Function <vkGetImageSparseMemoryRequirements2KHR> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
22032 Объявляет — std::vector<SparseImageMemoryRequirements2> sparseMemoryRequirements;
22033 Объявляет — uint32_t sparseMemoryRequirementCount;
22034 Вызывает getDispatcher()->vkGetImageSparseMemoryRequirements2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageSparseMemoryRequirementsInfo2 *>( &info ), &sparseMemoryRequirementCount, nullptr )
22036 Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
22037 Вызывает getDispatcher()->vkGetImageSparseMemoryRequirements2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageSparseMemoryRequirementsInfo2 *>( &info ), &sparseMemoryRequirementCount, reinterpret_cast<VkSparseImageMemoryRequirements2 *>( sparseMemoryRequirements.data() ) )
22042 Вызывает VULKAN_HPP_ASSERT( sparseMemoryRequirementCount <= sparseMemoryRequirements.size() )
22043 Если ( sparseMemoryRequirementCount < sparseMemoryRequirements.size() )
22045   Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
22047 Возвращает sparseMemoryRequirements
```

<a id="sym-1954210"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22055 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<AccelerationStructureKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureKHR(AccelerationStructureCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22055–22070

```
22058 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateAccelerationStructureKHR && "Function <vkCreateAccelerationStructureKHR> requires <VK_KHR_acceleration_structure>" )
22061 Объявляет — VULKAN_HPP_NAMESPACE::AccelerationStructureKHR accelerationStructure;
22062 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateAccelerationStructureKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkAccelerationStructureKHR *>( &accelerationStructure ) ) );
22067 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createAccelerationStructureKHR" )
22068 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, AccelerationStructureKHR( *this, *reinterpret_cast<VkAccelerationStructureKHR *>( &accelerationStructure ), allocator ) )
```

<a id="sym-1954211"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22075 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR(ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const AccelerationStructureBuildRangeInfoKHR * const> const & pBuildRangeInfos) const
```

AST · строки 22075–22094

```
22078 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBuildAccelerationStructuresKHR && "Function <vkCmdBuildAccelerationStructuresKHR> requires <VK_KHR_acceleration_structure>" )
22080 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
22081   Вызывает VULKAN_HPP_ASSERT( infos.size() == pBuildRangeInfos.size() )
22082   Ветка препроцессора — # else
22083     Если ( infos.size() != pBuildRangeInfos.size() )
22085       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::buildAccelerationStructuresKHR: infos.size() != pBuildRangeInfos.size()" );
22089 Вызывает getDispatcher()->vkCmdBuildAccelerationStructuresKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), infos.size(), reinterpret_cast<const VkAccelerationStructureBuildGeometryInfoKHR *>( infos.data() ), reinterpret_cast<const VkAccelerationStructureBuildRangeInfoKHR * const *>( pBuildRangeInfos.data() ) )
```

<a id="sym-1954212"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22098 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR(ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const DeviceAddress> const & indirectDeviceAddresses,ArrayProxy<const uint32_t> const & indirectStrides,ArrayProxy<const uint32_t * const> const & pMaxPrimitiveCounts) const
```

AST · строки 22098–22131

```
22103 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBuildAccelerationStructuresIndirectKHR && "Function <vkCmdBuildAccelerationStructuresIndirectKHR> requires <VK_KHR_acceleration_structure>" )
22105 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
22106   Вызывает VULKAN_HPP_ASSERT( infos.size() == indirectDeviceAddresses.size() )
22107   Вызывает VULKAN_HPP_ASSERT( infos.size() == indirectStrides.size() )
22108   Вызывает VULKAN_HPP_ASSERT( infos.size() == pMaxPrimitiveCounts.size() )
22109   Ветка препроцессора — # else
22110     Если ( infos.size() != indirectDeviceAddresses.size() )
22112       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::buildAccelerationStructuresIndirectKHR: infos.size() != indirectDeviceAddresses.size()" );
22115     Если ( infos.size() != indirectStrides.size() )
22117       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::buildAccelerationStructuresIndirectKHR: infos.size() != indirectStrides.size()" );
22119     Если ( infos.size() != pMaxPrimitiveCounts.size() )
22121       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::buildAccelerationStructuresIndirectKHR: infos.size() != pMaxPrimitiveCounts.size()" );
22125 Вызывает getDispatcher()->vkCmdBuildAccelerationStructuresIndirectKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), infos.size(), reinterpret_cast<const VkAccelerationStructureBuildGeometryInfoKHR *>( infos.data() ), reinterpret_cast<const VkDeviceAddress *>( indirectDeviceAddresses.data() ), indirectStrides.data(), pMaxPrimitiveCounts.data() )
```

<a id="sym-1954213"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22136 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildAccelerationStructuresKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const AccelerationStructureBuildRangeInfoKHR * const> const & pBuildRangeInfos) const
```

AST · строки 22136–22162

```
22140 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBuildAccelerationStructuresKHR && "Function <vkBuildAccelerationStructuresKHR> requires <VK_KHR_acceleration_structure>" )
22142 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
22143   Вызывает VULKAN_HPP_ASSERT( infos.size() == pBuildRangeInfos.size() )
22144   Ветка препроцессора — # else
22145     Если ( infos.size() != pBuildRangeInfos.size() )
22147       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Device::buildAccelerationStructuresKHR: infos.size() != pBuildRangeInfos.size()" );
22151 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBuildAccelerationStructuresKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), infos.size(), reinterpret_cast<const VkAccelerationStructureBuildGeometryInfoKHR *>( infos.data() ), reinterpret_cast<const VkAccelerationStructureBuildRangeInfoKHR * const *>( pBuildRangeInfos.data() ) ) );
22157 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::buildAccelerationStructuresKHR", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
22161 Возвращает static_cast<Result>( result )
```

<a id="sym-1954214"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22166 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyAccelerationStructureInfoKHR & info) const
```

AST · строки 22166–22181

```
22169 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyAccelerationStructureKHR && "Function <vkCopyAccelerationStructureKHR> requires <VK_KHR_acceleration_structure>" )
22172 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyAccelerationStructureKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), reinterpret_cast<const VkCopyAccelerationStructureInfoKHR *>( &info ) ) );
22176 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyAccelerationStructureKHR", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
22180 Возвращает static_cast<Result>( result )
```

<a id="sym-1954215"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22185 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureToMemoryKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyAccelerationStructureToMemoryInfoKHR & info) const
```

AST · строки 22185–22200

```
22188 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyAccelerationStructureToMemoryKHR && "Function <vkCopyAccelerationStructureToMemoryKHR> requires <VK_KHR_acceleration_structure>" )
22191 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyAccelerationStructureToMemoryKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), reinterpret_cast<const VkCopyAccelerationStructureToMemoryInfoKHR *>( &info ) ) );
22195 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyAccelerationStructureToMemoryKHR", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
22199 Возвращает static_cast<Result>( result )
```

<a id="sym-1954216"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22204 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToAccelerationStructureKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMemoryToAccelerationStructureInfoKHR & info) const
```

AST · строки 22204–22219

```
22207 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyMemoryToAccelerationStructureKHR && "Function <vkCopyMemoryToAccelerationStructureKHR> requires <VK_KHR_acceleration_structure>" )
22210 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyMemoryToAccelerationStructureKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), reinterpret_cast<const VkCopyMemoryToAccelerationStructureInfoKHR *>( &info ) ) );
22214 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyMemoryToAccelerationStructureKHR", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
22218 Возвращает static_cast<Result>( result )
```

<a id="sym-1954217"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22225 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertiesKHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,size_t dataSize,size_t stride) const
```

AST · строки 22225–22246

```
22230 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWriteAccelerationStructuresPropertiesKHR && "Function <vkWriteAccelerationStructuresPropertiesKHR> requires <VK_KHR_acceleration_structure>" )
22233 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
22234 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
22235 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWriteAccelerationStructuresPropertiesKHR( static_cast<VkDevice>( m_device ), accelerationStructures.size(), reinterpret_cast<const VkAccelerationStructureKHR *>( accelerationStructures.data() ), static_cast<VkQueryType>( queryType ), data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ), stride ) );
22243 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::writeAccelerationStructuresPropertiesKHR" )
22245 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954218"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22251 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertyKHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,size_t stride) const
```

Границы Ctags · строки 22251–22269

```
22254 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWriteAccelerationStructuresPropertiesKHR && "Function <vkWriteAccelerationStructuresPropertiesKHR> requires <VK_KHR_acceleration_structure>" )
22257 Объявляет — DataType data;
22258 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWriteAccelerationStructuresPropertiesKHR( static_cast<VkDevice>( m_device ), accelerationStructures.size(), reinterpret_cast<const VkAccelerationStructureKHR *>( accelerationStructures.data() ), static_cast<VkQueryType>( queryType ), sizeof( DataType ), reinterpret_cast<void *>( &data ), stride ) );
22266 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::writeAccelerationStructuresPropertyKHR" )
22268 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954219"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22273 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR(const CopyAccelerationStructureInfoKHR & info) const
```

Границы Ctags · строки 22273–22280

```
22275 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyAccelerationStructureKHR && "Function <vkCmdCopyAccelerationStructureKHR> requires <VK_KHR_acceleration_structure>" )
22278 Вызывает getDispatcher()->vkCmdCopyAccelerationStructureKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyAccelerationStructureInfoKHR *>( &info ) )
```

<a id="sym-1954220"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22285 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR(const CopyAccelerationStructureToMemoryInfoKHR & info) const
```

AST · строки 22285–22292

```
22287 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyAccelerationStructureToMemoryKHR && "Function <vkCmdCopyAccelerationStructureToMemoryKHR> requires <VK_KHR_acceleration_structure>" )
22290 Вызывает getDispatcher()->vkCmdCopyAccelerationStructureToMemoryKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyAccelerationStructureToMemoryInfoKHR *>( &info ) )
```

<a id="sym-1954221"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22297 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR(const CopyMemoryToAccelerationStructureInfoKHR & info) const
```

AST · строки 22297–22304

```
22299 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMemoryToAccelerationStructureKHR && "Function <vkCmdCopyMemoryToAccelerationStructureKHR> requires <VK_KHR_acceleration_structure>" )
22302 Вызывает getDispatcher()->vkCmdCopyMemoryToAccelerationStructureKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyMemoryToAccelerationStructureInfoKHR *>( &info ) )
```

<a id="sym-1954222"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22309 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureAddressKHR(const AccelerationStructureDeviceAddressInfoKHR & info) const
```

AST · строки 22309–22318

```
22311 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureDeviceAddressKHR && "Function <vkGetAccelerationStructureDeviceAddressKHR> requires <VK_KHR_acceleration_structure>" )
22314 Объявляет — VkDeviceAddress result = getDispatcher()->vkGetAccelerationStructureDeviceAddressKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureDeviceAddressInfoKHR *>( &info ) );
22317 Возвращает static_cast<DeviceAddress>( result )
```

<a id="sym-1954223"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22323 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery) const
```

AST · строки 22323–22337

```
22328 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteAccelerationStructuresPropertiesKHR && "Function <vkCmdWriteAccelerationStructuresPropertiesKHR> requires <VK_KHR_acceleration_structure>" )
22331 Вызывает getDispatcher()->vkCmdWriteAccelerationStructuresPropertiesKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), accelerationStructures.size(), reinterpret_cast<const VkAccelerationStructureKHR *>( accelerationStructures.data() ), static_cast<VkQueryType>( queryType ), static_cast<VkQueryPool>( queryPool ), firstQuery )
```

<a id="sym-1954224"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22342 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE AccelerationStructureCompatibilityKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureCompatibilityKHR(const AccelerationStructureVersionInfoKHR & versionInfo) const
```

AST · строки 22342–22353

```
22344 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceAccelerationStructureCompatibilityKHR && "Function <vkGetDeviceAccelerationStructureCompatibilityKHR> requires <VK_KHR_acceleration_structure>" )
22347 Объявляет — AccelerationStructureCompatibilityKHR compatibility;
22348 Вызывает getDispatcher()->vkGetDeviceAccelerationStructureCompatibilityKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureVersionInfoKHR *>( &versionInfo ), reinterpret_cast<VkAccelerationStructureCompatibilityKHR *>( &compatibility ) )
22352 Возвращает compatibility
```

<a id="sym-1954225"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureBuildSizesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22358 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE AccelerationStructureBuildSizesInfoKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureBuildSizesKHR(AccelerationStructureBuildTypeKHR buildType,const AccelerationStructureBuildGeometryInfoKHR & buildInfo,ArrayProxy<const uint32_t> const & maxPrimitiveCounts) const
```

AST · строки 22358–22381

```
22362 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureBuildSizesKHR && "Function <vkGetAccelerationStructureBuildSizesKHR> requires <VK_KHR_acceleration_structure>" )
22364 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
22365   Вызывает VULKAN_HPP_ASSERT( maxPrimitiveCounts.size() == buildInfo.geometryCount )
22366   Ветка препроцессора — # else
22367     Если ( maxPrimitiveCounts.size() != buildInfo.geometryCount )
22369       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::Device::getAccelerationStructureBuildSizesKHR: maxPrimitiveCounts.size() != buildInfo.geometryCount" );
22373 Объявляет — AccelerationStructureBuildSizesInfoKHR sizeInfo;
22374 Вызывает getDispatcher()->vkGetAccelerationStructureBuildSizesKHR( static_cast<VkDevice>( m_device ), static_cast<VkAccelerationStructureBuildTypeKHR>( buildType ), reinterpret_cast<const VkAccelerationStructureBuildGeometryInfoKHR *>( &buildInfo ), maxPrimitiveCounts.data(), reinterpret_cast<VkAccelerationStructureBuildSizesInfoKHR *>( &sizeInfo ) )
22380 Возвращает sizeInfo
```

<a id="sym-1954226"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22386 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysKHR(const StridedDeviceAddressRegionKHR & raygenShaderBindingTable,const StridedDeviceAddressRegionKHR & missShaderBindingTable,const StridedDeviceAddressRegionKHR & hitShaderBindingTable,const StridedDeviceAddressRegionKHR & callableShaderBindingTable,uint32_t width,uint32_t height,uint32_t depth) const
```

AST · строки 22386–22404

```
22394 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdTraceRaysKHR && "Function <vkCmdTraceRaysKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22396 Вызывает getDispatcher()->vkCmdTraceRaysKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &raygenShaderBindingTable ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &missShaderBindingTable ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &hitShaderBindingTable ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &callableShaderBindingTable ), width, height, depth )
```

<a id="sym-1954227"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22409 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesKHR(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<RayTracingPipelineCreateInfoKHR> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22409–22440

```
22414 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRayTracingPipelinesKHR && "Function <vkCreateRayTracingPipelinesKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22417 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Pipeline> pipelines( createInfos.size() );
22418 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRayTracingPipelinesKHR( static_cast<VkDevice>( m_device ), deferredOperation ? static_cast<VkDeferredOperationKHR>( **deferredOperation ) : 0, pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, createInfos.size(), reinterpret_cast<const VkRayTracingPipelineCreateInfoKHR *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( pipelines.data() ) ) );
22426 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRayTracingPipelinesKHR", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR, Result::ePipelineCompileRequiredEXT } )
22430 Объявляет — std::vector<Pipeline> pipelinesRAII;
22431 Если ( result == Result::eSuccess )
22433   Вызывает pipelinesRAII.reserve( pipelines.size() )
22434   Перебор — for ( auto & pipeline : pipelines )
22436     Вызывает pipelinesRAII.emplace_back( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result )
22439 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelinesRAII ) )
```

<a id="sym-1954228"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22445 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineKHR(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,RayTracingPipelineCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22445–22467

```
22450 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRayTracingPipelinesKHR && "Function <vkCreateRayTracingPipelinesKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22453 Объявляет — VULKAN_HPP_NAMESPACE::Pipeline pipeline;
22454 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRayTracingPipelinesKHR( static_cast<VkDevice>( m_device ), deferredOperation ? static_cast<VkDeferredOperationKHR>( **deferredOperation ) : 0, pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, 1, reinterpret_cast<const VkRayTracingPipelineCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( &pipeline ) ) );
22462 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRayTracingPipelineKHR", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR, Result::ePipelineCompileRequiredEXT } )
22466 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Pipeline( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result ) )
```

<a id="sym-1954229"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22473 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesKHR(uint32_t firstGroup,uint32_t groupCount,size_t dataSize) const
```

AST · строки 22473–22489

```
22475 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingShaderGroupHandlesKHR && "Function <vkGetRayTracingShaderGroupHandlesKHR> requires <VK_KHR_ray_tracing_pipeline> or <VK_NV_ray_tracing>" )
22478 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
22479 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
22480 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRayTracingShaderGroupHandlesKHR( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), firstGroup, groupCount, data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ) ) );
22486 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getRayTracingShaderGroupHandlesKHR" )
22488 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954230"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22494 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleKHR(uint32_t firstGroup,uint32_t groupCount) const
```

Границы Ctags · строки 22494–22510

```
22497 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingShaderGroupHandlesKHR && "Function <vkGetRayTracingShaderGroupHandlesKHR> requires <VK_KHR_ray_tracing_pipeline> or <VK_NV_ray_tracing>" )
22500 Объявляет — DataType data;
22501 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRayTracingShaderGroupHandlesKHR( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), firstGroup, groupCount, sizeof( DataType ), reinterpret_cast<void *>( &data ) ) );
22507 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getRayTracingShaderGroupHandleKHR" )
22509 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954231"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandlesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22516 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandlesKHR(uint32_t firstGroup,uint32_t groupCount,size_t dataSize) const
```

AST · строки 22516–22532

```
22518 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingCaptureReplayShaderGroupHandlesKHR && "Function <vkGetRayTracingCaptureReplayShaderGroupHandlesKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22521 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
22522 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
22523 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRayTracingCaptureReplayShaderGroupHandlesKHR( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), firstGroup, groupCount, data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ) ) );
22529 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getRayTracingCaptureReplayShaderGroupHandlesKHR" )
22531 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954232"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22538 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandleKHR(uint32_t firstGroup,uint32_t groupCount) const
```

AST · строки 22538–22553

```
22540 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingCaptureReplayShaderGroupHandlesKHR && "Function <vkGetRayTracingCaptureReplayShaderGroupHandlesKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22543 Объявляет — DataType data;
22544 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRayTracingCaptureReplayShaderGroupHandlesKHR( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), firstGroup, groupCount, sizeof( DataType ), reinterpret_cast<void *>( &data ) ) );
22550 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getRayTracingCaptureReplayShaderGroupHandleKHR" )
22552 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954233"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22556 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirectKHR(const StridedDeviceAddressRegionKHR & raygenShaderBindingTable,const StridedDeviceAddressRegionKHR & missShaderBindingTable,const StridedDeviceAddressRegionKHR & hitShaderBindingTable,const StridedDeviceAddressRegionKHR & callableShaderBindingTable,DeviceAddress indirectDeviceAddress) const
```

AST · строки 22556–22570

```
22562 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdTraceRaysIndirectKHR && "Function <vkCmdTraceRaysIndirectKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22564 Вызывает getDispatcher()->vkCmdTraceRaysIndirectKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &raygenShaderBindingTable ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &missShaderBindingTable ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &hitShaderBindingTable ), reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( &callableShaderBindingTable ), static_cast<VkDeviceAddress>( indirectDeviceAddress ) )
```

<a id="sym-1954234"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22575 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupStackSizeKHR(uint32_t group,ShaderGroupShaderKHR groupShader) const
```

AST · строки 22575–22584

```
22577 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingShaderGroupStackSizeKHR && "Function <vkGetRayTracingShaderGroupStackSizeKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22580 Объявляет — VkDeviceSize result = getDispatcher()->vkGetRayTracingShaderGroupStackSizeKHR( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), group, static_cast<VkShaderGroupShaderKHR>( groupShader ) );
22583 Возвращает static_cast<DeviceSize>( result )
```

<a id="sym-1954235"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRayTracingPipelineStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22588 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRayTracingPipelineStackSizeKHR(uint32_t pipelineStackSize) const
```

Границы Ctags · строки 22588–22594

```
22590 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRayTracingPipelineStackSizeKHR && "Function <vkCmdSetRayTracingPipelineStackSizeKHR> requires <VK_KHR_ray_tracing_pipeline>" )
22593 Вызывает getDispatcher()->vkCmdSetRayTracingPipelineStackSizeKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), pipelineStackSize )
```

<a id="sym-1954236"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22601 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SamplerYcbcrConversion>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversionKHR(SamplerYcbcrConversionCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22601–22616

```
22604 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSamplerYcbcrConversionKHR && "Function <vkCreateSamplerYcbcrConversionKHR> requires <VK_KHR_sampler_ycbcr_conversion> or <VK_VERSION_1_1>" )
22607 Объявляет — VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion ycbcrConversion;
22608 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSamplerYcbcrConversionKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSamplerYcbcrConversionCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSamplerYcbcrConversion *>( &ycbcrConversion ) ) );
22613 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSamplerYcbcrConversionKHR" )
22614 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SamplerYcbcrConversion( *this, *reinterpret_cast<VkSamplerYcbcrConversion *>( &ycbcrConversion ), allocator ) )
```

<a id="sym-1954237"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::destroySamplerYcbcrConversionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22620 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::destroySamplerYcbcrConversionKHR(VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion ycbcrConversion,Optional<const AllocationCallbacks> allocator) const
```

Границы Ctags · строки 22620–22629

```
22623 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDestroySamplerYcbcrConversionKHR && "Function <vkDestroySamplerYcbcrConversionKHR> requires <VK_KHR_sampler_ycbcr_conversion> or <VK_VERSION_1_1>" )
22626 Вызывает getDispatcher()->vkDestroySamplerYcbcrConversionKHR( static_cast<VkDevice>( m_device ), static_cast<VkSamplerYcbcrConversion>( ycbcrConversion ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1954238"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22634 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2KHR(ArrayProxy<const BindBufferMemoryInfo> const & bindInfos) const
```

AST · строки 22634–22643

```
22636 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindBufferMemory2KHR && "Function <vkBindBufferMemory2KHR> requires <VK_KHR_bind_memory2> or <VK_VERSION_1_1>" )
22638 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindBufferMemory2KHR( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindBufferMemoryInfo *>( bindInfos.data() ) ) );
22640 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindBufferMemory2KHR" )
22642 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954239"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22646 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2KHR(ArrayProxy<const BindImageMemoryInfo> const & bindInfos) const
```

AST · строки 22646–22655

```
22648 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindImageMemory2KHR && "Function <vkBindImageMemory2KHR> requires <VK_KHR_bind_memory2> or <VK_VERSION_1_1>" )
22650 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindImageMemory2KHR( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindImageMemoryInfo *>( bindInfos.data() ) ) );
22652 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindImageMemory2KHR" )
22654 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954240"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDrmFormatModifierPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22661 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ImageDrmFormatModifierPropertiesEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDrmFormatModifierPropertiesEXT() const
```

Границы Ctags · строки 22661–22672

```
22663 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageDrmFormatModifierPropertiesEXT && "Function <vkGetImageDrmFormatModifierPropertiesEXT> requires <VK_EXT_image_drm_format_modifier>" )
22666 Объявляет — ImageDrmFormatModifierPropertiesEXT properties;
22667 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetImageDrmFormatModifierPropertiesEXT( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<VkImageDrmFormatModifierPropertiesEXT *>( &properties ) ) );
22669 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Image::getDrmFormatModifierPropertiesEXT" )
22671 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954241"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22678 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ValidationCacheEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createValidationCacheEXT(ValidationCacheCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22678–22691

```
22681 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateValidationCacheEXT && "Function <vkCreateValidationCacheEXT> requires <VK_EXT_validation_cache>" )
22683 Объявляет — VULKAN_HPP_NAMESPACE::ValidationCacheEXT validationCache;
22684 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateValidationCacheEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkValidationCacheCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkValidationCacheEXT *>( &validationCache ) ) );
22688 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createValidationCacheEXT" )
22689 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, ValidationCacheEXT( *this, *reinterpret_cast<VkValidationCacheEXT *>( &validationCache ), allocator ) )
```

<a id="sym-1954242"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::merge

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22695 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::merge(ArrayProxy<const VULKAN_HPP_NAMESPACE::ValidationCacheEXT> const & srcCaches) const
```

AST · строки 22695–22706

```
22697 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkMergeValidationCachesEXT && "Function <vkMergeValidationCachesEXT> requires <VK_EXT_validation_cache>" )
22699 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkMergeValidationCachesEXT( static_cast<VkDevice>( m_device ), static_cast<VkValidationCacheEXT>( m_validationCacheEXT ), srcCaches.size(), reinterpret_cast<const VkValidationCacheEXT *>( srcCaches.data() ) ) );
22703 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::ValidationCacheEXT::merge" )
22705 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954243"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22709 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getData() const
```

Границы Ctags · строки 22709–22736

```
22711 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetValidationCacheDataEXT && "Function <vkGetValidationCacheDataEXT> requires <VK_EXT_validation_cache>" )
22713 Объявляет — std::vector<uint8_t> data;
22714 Объявляет — size_t dataSize;
22715 Объявляет — Result result;
22716 Тело цикла — do
22718   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetValidationCacheDataEXT( static_cast<VkDevice>( m_device ), static_cast<VkValidationCacheEXT>( m_validationCacheEXT ), &dataSize, nullptr ) )
22720   Если ( ( result == Result::eSuccess ) && dataSize )
22722     Вызывает data.resize( dataSize )
22723     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetValidationCacheDataEXT( static_cast<VkDevice>( m_device ), static_cast<VkValidationCacheEXT>( m_validationCacheEXT ), &dataSize, reinterpret_cast<void *>( data.data() ) ) )
22716 Условие продолжения — ( result == Result::eIncomplete )
22729 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::ValidationCacheEXT::getData" )
22730 Вызывает VULKAN_HPP_ASSERT( dataSize <= data.size() )
22731 Если ( dataSize < data.size() )
22733   Вызывает data.resize( dataSize )
22735 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954244"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadingRateImageNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22741 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadingRateImageNV(VULKAN_HPP_NAMESPACE::ImageView imageView,ImageLayout imageLayout) const
```

Границы Ctags · строки 22741–22747

```
22743 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindShadingRateImageNV && "Function <vkCmdBindShadingRateImageNV> requires <VK_NV_shading_rate_image>" )
22745 Вызывает getDispatcher()->vkCmdBindShadingRateImageNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImageView>( imageView ), static_cast<VkImageLayout>( imageLayout ) )
```

<a id="sym-1954245"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22752 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV(uint32_t firstViewport,ArrayProxy<const ShadingRatePaletteNV> const & shadingRatePalettes) const
```

AST · строки 22752–22762

```
22755 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewportShadingRatePaletteNV && "Function <vkCmdSetViewportShadingRatePaletteNV> requires <VK_NV_shading_rate_image>" )
22758 Вызывает getDispatcher()->vkCmdSetViewportShadingRatePaletteNV( static_cast<VkCommandBuffer>( m_commandBuffer ), firstViewport, shadingRatePalettes.size(), reinterpret_cast<const VkShadingRatePaletteNV *>( shadingRatePalettes.data() ) )
```

<a id="sym-1954246"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22766 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV(CoarseSampleOrderTypeNV sampleOrderType,ArrayProxy<const CoarseSampleOrderCustomNV> const & customSampleOrders) const
```

AST · строки 22766–22775

```
22769 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoarseSampleOrderNV && "Function <vkCmdSetCoarseSampleOrderNV> requires <VK_NV_shading_rate_image>" )
22771 Вызывает getDispatcher()->vkCmdSetCoarseSampleOrderNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCoarseSampleOrderTypeNV>( sampleOrderType ), customSampleOrders.size(), reinterpret_cast<const VkCoarseSampleOrderCustomNV *>( customSampleOrders.data() ) )
```

<a id="sym-1954247"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22782 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<AccelerationStructureNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureNV(AccelerationStructureCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22782–22796

```
22785 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateAccelerationStructureNV && "Function <vkCreateAccelerationStructureNV> requires <VK_NV_ray_tracing>" )
22787 Объявляет — VULKAN_HPP_NAMESPACE::AccelerationStructureNV accelerationStructure;
22788 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateAccelerationStructureNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkAccelerationStructureNV *>( &accelerationStructure ) ) );
22793 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createAccelerationStructureNV" )
22794 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, AccelerationStructureNV( *this, *reinterpret_cast<VkAccelerationStructureNV *>( &accelerationStructure ), allocator ) )
```

<a id="sym-1954248"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22801 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2KHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV(const AccelerationStructureMemoryRequirementsInfoNV & info) const
```

AST · строки 22801–22812

```
22803 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureMemoryRequirementsNV && "Function <vkGetAccelerationStructureMemoryRequirementsNV> requires <VK_NV_ray_tracing>" )
22806 Объявляет — MemoryRequirements2KHR memoryRequirements;
22807 Вызывает getDispatcher()->vkGetAccelerationStructureMemoryRequirementsNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureMemoryRequirementsInfoNV *>( &info ), reinterpret_cast<VkMemoryRequirements2KHR *>( &memoryRequirements ) )
22811 Возвращает memoryRequirements
```

<a id="sym-1954249"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22818 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV(const AccelerationStructureMemoryRequirementsInfoNV & info) const
```

AST · строки 22818–22830

```
22820 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureMemoryRequirementsNV && "Function <vkGetAccelerationStructureMemoryRequirementsNV> requires <VK_NV_ray_tracing>" )
22823 Объявляет — StructureChain<X, Y, Z...> structureChain;
22824 Объявляет — MemoryRequirements2KHR & memoryRequirements = structureChain.template get<MemoryRequirements2KHR>();
22825 Вызывает getDispatcher()->vkGetAccelerationStructureMemoryRequirementsNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureMemoryRequirementsInfoNV *>( &info ), reinterpret_cast<VkMemoryRequirements2KHR *>( &memoryRequirements ) )
22829 Возвращает structureChain
```

<a id="sym-1954250"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindAccelerationStructureMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22835 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindAccelerationStructureMemoryNV(ArrayProxy<const BindAccelerationStructureMemoryInfoNV> const & bindInfos) const
```

AST · строки 22835–22845

```
22837 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindAccelerationStructureMemoryNV && "Function <vkBindAccelerationStructureMemoryNV> requires <VK_NV_ray_tracing>" )
22840 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindAccelerationStructureMemoryNV( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindAccelerationStructureMemoryInfoNV *>( bindInfos.data() ) ) );
22842 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindAccelerationStructureMemoryNV" )
22844 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954251"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22849 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructureNV(const AccelerationStructureInfoNV & info,VULKAN_HPP_NAMESPACE::Buffer instanceData,DeviceSize instanceOffset,Bool32 update,VULKAN_HPP_NAMESPACE::AccelerationStructureNV dst,VULKAN_HPP_NAMESPACE::AccelerationStructureNV src,VULKAN_HPP_NAMESPACE::Buffer scratch,DeviceSize scratchOffset) const
```

AST · строки 22849–22869

```
22858 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBuildAccelerationStructureNV && "Function <vkCmdBuildAccelerationStructureNV> requires <VK_NV_ray_tracing>" )
22860 Вызывает getDispatcher()->vkCmdBuildAccelerationStructureNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkAccelerationStructureInfoNV *>( &info ), static_cast<VkBuffer>( instanceData ), static_cast<VkDeviceSize>( instanceOffset ), static_cast<VkBool32>( update ), static_cast<VkAccelerationStructureNV>( dst ), static_cast<VkAccelerationStructureNV>( src ), static_cast<VkBuffer>( scratch ), static_cast<VkDeviceSize>( scratchOffset ) )
```

<a id="sym-1954252"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22873 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureNV(VULKAN_HPP_NAMESPACE::AccelerationStructureNV dst,VULKAN_HPP_NAMESPACE::AccelerationStructureNV src,CopyAccelerationStructureModeKHR mode) const
```

AST · строки 22873–22883

```
22877 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyAccelerationStructureNV && "Function <vkCmdCopyAccelerationStructureNV> requires <VK_NV_ray_tracing>" )
22879 Вызывает getDispatcher()->vkCmdCopyAccelerationStructureNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkAccelerationStructureNV>( dst ), static_cast<VkAccelerationStructureNV>( src ), static_cast<VkCopyAccelerationStructureModeKHR>( mode ) )
```

<a id="sym-1954253"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22886 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysNV(VULKAN_HPP_NAMESPACE::Buffer raygenShaderBindingTableBuffer,DeviceSize raygenShaderBindingOffset,VULKAN_HPP_NAMESPACE::Buffer missShaderBindingTableBuffer,DeviceSize missShaderBindingOffset,DeviceSize missShaderBindingStride,VULKAN_HPP_NAMESPACE::Buffer hitShaderBindingTableBuffer,DeviceSize hitShaderBindingOffset,DeviceSize hitShaderBindingStride,VULKAN_HPP_NAMESPACE::Buffer callableShaderBindingTableBuffer,DeviceSize callableShaderBindingOffset,DeviceSize callableShaderBindingStride,uint32_t width,uint32_t height,uint32_t depth) const
```

AST · строки 22886–22918

```
22901 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdTraceRaysNV && "Function <vkCmdTraceRaysNV> requires <VK_NV_ray_tracing>" )
22903 Вызывает getDispatcher()->vkCmdTraceRaysNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( raygenShaderBindingTableBuffer ), static_cast<VkDeviceSize>( raygenShaderBindingOffset ), static_cast<VkBuffer>( missShaderBindingTableBuffer ), static_cast<VkDeviceSize>( missShaderBindingOffset ), static_cast<VkDeviceSize>( missShaderBindingStride ), static_cast<VkBuffer>( hitShaderBindingTableBuffer ), static_cast<VkDeviceSize>( hitShaderBindingOffset ), static_cast<VkDeviceSize>( hitShaderBindingStride ), static_cast<VkBuffer>( callableShaderBindingTableBuffer ), static_cast<VkDeviceSize>( callableShaderBindingOffset ), static_cast<VkDeviceSize>( callableShaderBindingStride ), width, height, depth )
```

<a id="sym-1954254"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22923 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesNV(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<RayTracingPipelineCreateInfoNV> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22923–22949

```
22927 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRayTracingPipelinesNV && "Function <vkCreateRayTracingPipelinesNV> requires <VK_NV_ray_tracing>" )
22929 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Pipeline> pipelines( createInfos.size() );
22930 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRayTracingPipelinesNV( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, createInfos.size(), reinterpret_cast<const VkRayTracingPipelineCreateInfoNV *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( pipelines.data() ) ) );
22937 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRayTracingPipelinesNV", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
22939 Объявляет — std::vector<Pipeline> pipelinesRAII;
22940 Если ( result == Result::eSuccess )
22942   Вызывает pipelinesRAII.reserve( pipelines.size() )
22943   Перебор — for ( auto & pipeline : pipelines )
22945     Вызывает pipelinesRAII.emplace_back( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result )
22948 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelinesRAII ) )
```

<a id="sym-1954255"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22954 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineNV(Optional<const PipelineCache> const & pipelineCache,RayTracingPipelineCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 22954–22971

```
22958 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRayTracingPipelinesNV && "Function <vkCreateRayTracingPipelinesNV> requires <VK_NV_ray_tracing>" )
22960 Объявляет — VULKAN_HPP_NAMESPACE::Pipeline pipeline;
22961 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRayTracingPipelinesNV( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, 1, reinterpret_cast<const VkRayTracingPipelineCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( &pipeline ) ) );
22968 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRayTracingPipelineNV", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
22970 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Pipeline( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result ) )
```

<a id="sym-1954256"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22977 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesNV(uint32_t firstGroup,uint32_t groupCount,size_t dataSize) const
```

AST · строки 22977–22993

```
22979 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingShaderGroupHandlesNV && "Function <vkGetRayTracingShaderGroupHandlesNV> requires <VK_KHR_ray_tracing_pipeline> or <VK_NV_ray_tracing>" )
22982 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
22983 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
22984 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRayTracingShaderGroupHandlesNV( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), firstGroup, groupCount, data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ) ) );
22990 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getRayTracingShaderGroupHandlesNV" )
22992 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954257"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 22998 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleNV(uint32_t firstGroup,uint32_t groupCount) const
```

Границы Ctags · строки 22998–23014

```
23001 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRayTracingShaderGroupHandlesNV && "Function <vkGetRayTracingShaderGroupHandlesNV> requires <VK_KHR_ray_tracing_pipeline> or <VK_NV_ray_tracing>" )
23004 Объявляет — DataType data;
23005 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetRayTracingShaderGroupHandlesNV( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), firstGroup, groupCount, sizeof( DataType ), reinterpret_cast<void *>( &data ) ) );
23011 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::getRayTracingShaderGroupHandleNV" )
23013 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954258"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23019 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle(size_t dataSize) const
```

Границы Ctags · строки 23019–23033

```
23021 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureHandleNV && "Function <vkGetAccelerationStructureHandleNV> requires <VK_NV_ray_tracing>" )
23023 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
23024 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
23025 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetAccelerationStructureHandleNV( static_cast<VkDevice>( m_device ), static_cast<VkAccelerationStructureNV>( m_accelerationStructureNV ), data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ) ) );
23030 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::AccelerationStructureNV::getHandle" )
23032 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954259"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23038 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle() const
```

Границы Ctags · строки 23038–23051

```
23040 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureHandleNV && "Function <vkGetAccelerationStructureHandleNV> requires <VK_NV_ray_tracing>" )
23042 Объявляет — DataType data;
23043 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetAccelerationStructureHandleNV( static_cast<VkDevice>( m_device ), static_cast<VkAccelerationStructureNV>( m_accelerationStructureNV ), sizeof( DataType ), reinterpret_cast<void *>( &data ) ) );
23048 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::AccelerationStructureNV::getHandle" )
23050 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954260"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23056 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureNV> const & accelerationStructures,QueryType queryType,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery) const
```

AST · строки 23056–23070

```
23061 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteAccelerationStructuresPropertiesNV && "Function <vkCmdWriteAccelerationStructuresPropertiesNV> requires <VK_NV_ray_tracing>" )
23064 Вызывает getDispatcher()->vkCmdWriteAccelerationStructuresPropertiesNV( static_cast<VkCommandBuffer>( m_commandBuffer ), accelerationStructures.size(), reinterpret_cast<const VkAccelerationStructureNV *>( accelerationStructures.data() ), static_cast<VkQueryType>( queryType ), static_cast<VkQueryPool>( queryPool ), firstQuery )
```

<a id="sym-1954261"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::compileDeferredNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23073 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::compileDeferredNV(uint32_t shader) const
```

AST · строки 23073–23082

```
23075 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCompileDeferredNV && "Function <vkCompileDeferredNV> requires <VK_NV_ray_tracing>" )
23077 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCompileDeferredNV( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), shader ) );
23079 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Pipeline::compileDeferredNV" )
23081 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954262"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23089 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DescriptorSetLayoutSupport VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR(const DescriptorSetLayoutCreateInfo & createInfo) const
```

AST · строки 23089–23100

```
23091 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutSupportKHR && "Function <vkGetDescriptorSetLayoutSupportKHR> requires <VK_KHR_maintenance3> or <VK_VERSION_1_1>" )
23094 Объявляет — DescriptorSetLayoutSupport support;
23095 Вызывает getDispatcher()->vkGetDescriptorSetLayoutSupportKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetLayoutCreateInfo *>( &createInfo ), reinterpret_cast<VkDescriptorSetLayoutSupport *>( &support ) )
23099 Возвращает support
```

<a id="sym-1954263"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23106 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR(const DescriptorSetLayoutCreateInfo & createInfo) const
```

AST · строки 23106–23118

```
23108 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutSupportKHR && "Function <vkGetDescriptorSetLayoutSupportKHR> requires <VK_KHR_maintenance3> or <VK_VERSION_1_1>" )
23111 Объявляет — StructureChain<X, Y, Z...> structureChain;
23112 Объявляет — DescriptorSetLayoutSupport & support = structureChain.template get<DescriptorSetLayoutSupport>();
23113 Вызывает getDispatcher()->vkGetDescriptorSetLayoutSupportKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetLayoutCreateInfo *>( &createInfo ), reinterpret_cast<VkDescriptorSetLayoutSupport *>( &support ) )
23117 Возвращает structureChain
```

<a id="sym-1954264"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23123 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountKHR(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 23123–23140

```
23130 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndirectCountKHR && "Function <vkCmdDrawIndirectCountKHR> requires <VK_AMD_draw_indirect_count> or <VK_KHR_draw_indirect_count> or <VK_VERSION_1_2>" )
23133 Вызывает getDispatcher()->vkCmdDrawIndirectCountKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1954265"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23144 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountKHR(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 23144–23162

```
23151 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndexedIndirectCountKHR && "Function <vkCmdDrawIndexedIndirectCountKHR> requires <VK_AMD_draw_indirect_count> or <VK_KHR_draw_indirect_count> or <VK_VERSION_1_2>" )
23155 Вызывает getDispatcher()->vkCmdDrawIndexedIndirectCountKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1954266"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryHostPointerPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23169 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MemoryHostPointerPropertiesEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryHostPointerPropertiesEXT(ExternalMemoryHandleTypeFlagBits handleType,const void * pHostPointer) const
```

AST · строки 23169–23183

```
23171 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryHostPointerPropertiesEXT && "Function <vkGetMemoryHostPointerPropertiesEXT> requires <VK_EXT_external_memory_host>" )
23174 Объявляет — MemoryHostPointerPropertiesEXT memoryHostPointerProperties;
23175 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryHostPointerPropertiesEXT( static_cast<VkDevice>( m_device ), static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), pHostPointer, reinterpret_cast<VkMemoryHostPointerPropertiesEXT *>( &memoryHostPointerProperties ) ) );
23180 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryHostPointerPropertiesEXT" )
23182 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( memoryHostPointerProperties ) )
```

<a id="sym-1954267"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarkerAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23188 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarkerAMD(PipelineStageFlagBits pipelineStage,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,uint32_t marker) const
```

AST · строки 23188–23200

```
23193 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteBufferMarkerAMD && "Function <vkCmdWriteBufferMarkerAMD> requires <VK_AMD_buffer_marker>" )
23195 Вызывает getDispatcher()->vkCmdWriteBufferMarkerAMD( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineStageFlagBits>( pipelineStage ), static_cast<VkBuffer>( dstBuffer ), static_cast<VkDeviceSize>( dstOffset ), marker )
```

<a id="sym-1954268"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarker2AMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23203 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarker2AMD(PipelineStageFlags2 stage,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,uint32_t marker) const
```

AST · строки 23203–23215

```
23208 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteBufferMarker2AMD && "Function <vkCmdWriteBufferMarker2AMD> requires <VK_AMD_buffer_marker>" )
23210 Вызывает getDispatcher()->vkCmdWriteBufferMarker2AMD( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineStageFlags2>( stage ), static_cast<VkBuffer>( dstBuffer ), static_cast<VkDeviceSize>( dstOffset ), marker )
```

<a id="sym-1954269"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23221 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<TimeDomainKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsEXT() const
```

Границы Ctags · строки 23221–23248

```
23223 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceCalibrateableTimeDomainsEXT && "Function <vkGetPhysicalDeviceCalibrateableTimeDomainsEXT> requires <VK_EXT_calibrated_timestamps> or <VK_KHR_calibrated_timestamps>" )
23227 Объявляет — std::vector<TimeDomainKHR> timeDomains;
23228 Объявляет — uint32_t timeDomainCount;
23229 Объявляет — Result result;
23230 Тело цикла — do
23232   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCalibrateableTimeDomainsEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), &timeDomainCount, nullptr ) )
23234   Если ( ( result == Result::eSuccess ) && timeDomainCount )
23236     Вызывает timeDomains.resize( timeDomainCount )
23237     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCalibrateableTimeDomainsEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), &timeDomainCount, reinterpret_cast<VkTimeDomainKHR *>( timeDomains.data() ) ) )
23230 Условие продолжения — ( result == Result::eIncomplete )
23241 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getCalibrateableTimeDomainsEXT" )
23242 Вызывает VULKAN_HPP_ASSERT( timeDomainCount <= timeDomains.size() )
23243 Если ( timeDomainCount < timeDomains.size() )
23245   Вызывает timeDomains.resize( timeDomainCount )
23247 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( timeDomains ) )
```

<a id="sym-1954270"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23253 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<std::vector<uint64_t>,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsEXT(ArrayProxy<const CalibratedTimestampInfoKHR> const & timestampInfos) const
```

AST · строки 23253–23270

```
23255 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetCalibratedTimestampsEXT && "Function <vkGetCalibratedTimestampsEXT> requires <VK_EXT_calibrated_timestamps> or <VK_KHR_calibrated_timestamps>" )
23258 Объявляет — std::pair<std::vector<uint64_t>, uint64_t> data_( std::piecewise_construct, std::forward_as_tuple( timestampInfos.size() ), std::forward_as_tuple( 0 ) );
23259 Объявляет — std::vector<uint64_t> & timestamps = data_.first;
23260 Объявляет — uint64_t & maxDeviation = data_.second;
23261 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetCalibratedTimestampsEXT( static_cast<VkDevice>( m_device ), timestampInfos.size(), reinterpret_cast<const VkCalibratedTimestampInfoKHR *>( timestampInfos.data() ), timestamps.data(), &maxDeviation ) );
23267 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getCalibratedTimestampsEXT" )
23269 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954271"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23275 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<uint64_t,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampEXT(const CalibratedTimestampInfoKHR & timestampInfo) const
```

AST · строки 23275–23288

```
23277 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetCalibratedTimestampsEXT && "Function <vkGetCalibratedTimestampsEXT> requires <VK_EXT_calibrated_timestamps> or <VK_KHR_calibrated_timestamps>" )
23280 Объявляет — std::pair<uint64_t, uint64_t> data_;
23281 Объявляет — uint64_t & timestamp = data_.first;
23282 Объявляет — uint64_t & maxDeviation = data_.second;
23283 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetCalibratedTimestampsEXT( static_cast<VkDevice>( m_device ), 1, reinterpret_cast<const VkCalibratedTimestampInfoKHR *>( &timestampInfo ), &timestamp, &maxDeviation ) );
23285 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getCalibratedTimestampEXT" )
23287 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954272"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23293 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksNV(uint32_t taskCount,uint32_t firstTask) const
```

Границы Ctags · строки 23293–23298

```
23295 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMeshTasksNV && "Function <vkCmdDrawMeshTasksNV> requires <VK_NV_mesh_shader>" )
23297 Вызывает getDispatcher()->vkCmdDrawMeshTasksNV( static_cast<VkCommandBuffer>( m_commandBuffer ), taskCount, firstTask )
```

<a id="sym-1954273"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23302 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectNV(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 23302–23311

```
23307 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMeshTasksIndirectNV && "Function <vkCmdDrawMeshTasksIndirectNV> requires <VK_NV_mesh_shader>" )
23309 Вызывает getDispatcher()->vkCmdDrawMeshTasksIndirectNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), drawCount, stride )
```

<a id="sym-1954274"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23315 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountNV(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 23315–23331

```
23322 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMeshTasksIndirectCountNV && "Function <vkCmdDrawMeshTasksIndirectCountNV> requires <VK_NV_mesh_shader>" )
23324 Вызывает getDispatcher()->vkCmdDrawMeshTasksIndirectCountNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1954275"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23337 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV(uint32_t firstExclusiveScissor,ArrayProxy<const Bool32> const & exclusiveScissorEnables) const
```

Границы Ctags · строки 23337–23347

```
23340 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetExclusiveScissorEnableNV && "Function <vkCmdSetExclusiveScissorEnableNV> requires <VK_NV_scissor_exclusive>" )
23343 Вызывает getDispatcher()->vkCmdSetExclusiveScissorEnableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), firstExclusiveScissor, exclusiveScissorEnables.size(), reinterpret_cast<const VkBool32 *>( exclusiveScissorEnables.data() ) )
```

<a id="sym-1954276"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23350 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorNV(uint32_t firstExclusiveScissor,ArrayProxy<const Rect2D> const & exclusiveScissors) const
```

Границы Ctags · строки 23350–23359

```
23353 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetExclusiveScissorNV && "Function <vkCmdSetExclusiveScissorNV> requires <VK_NV_scissor_exclusive>" )
23355 Вызывает getDispatcher()->vkCmdSetExclusiveScissorNV( static_cast<VkCommandBuffer>( m_commandBuffer ), firstExclusiveScissor, exclusiveScissors.size(), reinterpret_cast<const VkRect2D *>( exclusiveScissors.data() ) )
```

<a id="sym-1954277"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCheckpointNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23365 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCheckpointNV(CheckpointMarkerType const & checkpointMarker) const
```

Границы Ctags · строки 23365–23370

```
23367 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCheckpointNV && "Function <vkCmdSetCheckpointNV> requires <VK_NV_device_diagnostic_checkpoints>" )
23369 Вызывает getDispatcher()->vkCmdSetCheckpointNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const void *>( &checkpointMarker ) )
```

<a id="sym-1954278"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23373 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<CheckpointDataNV> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointDataNV() const
```

Границы Ctags · строки 23373–23391

```
23375 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetQueueCheckpointDataNV && "Function <vkGetQueueCheckpointDataNV> requires <VK_NV_device_diagnostic_checkpoints>" )
23378 Объявляет — std::vector<CheckpointDataNV> checkpointData;
23379 Объявляет — uint32_t checkpointDataCount;
23380 Вызывает getDispatcher()->vkGetQueueCheckpointDataNV( static_cast<VkQueue>( m_queue ), &checkpointDataCount, nullptr )
23381 Вызывает checkpointData.resize( checkpointDataCount )
23382 Вызывает getDispatcher()->vkGetQueueCheckpointDataNV( static_cast<VkQueue>( m_queue ), &checkpointDataCount, reinterpret_cast<VkCheckpointDataNV *>( checkpointData.data() ) )
23385 Вызывает VULKAN_HPP_ASSERT( checkpointDataCount <= checkpointData.size() )
23386 Если ( checkpointDataCount < checkpointData.size() )
23388   Вызывает checkpointData.resize( checkpointDataCount )
23390 Возвращает checkpointData
```

<a id="sym-1954279"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointData2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23394 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<CheckpointData2NV> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointData2NV() const
```

Границы Ctags · строки 23394–23412

```
23396 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetQueueCheckpointData2NV && "Function <vkGetQueueCheckpointData2NV> requires <VK_NV_device_diagnostic_checkpoints>" )
23399 Объявляет — std::vector<CheckpointData2NV> checkpointData;
23400 Объявляет — uint32_t checkpointDataCount;
23401 Вызывает getDispatcher()->vkGetQueueCheckpointData2NV( static_cast<VkQueue>( m_queue ), &checkpointDataCount, nullptr )
23402 Вызывает checkpointData.resize( checkpointDataCount )
23403 Вызывает getDispatcher()->vkGetQueueCheckpointData2NV( static_cast<VkQueue>( m_queue ), &checkpointDataCount, reinterpret_cast<VkCheckpointData2NV *>( checkpointData.data() ) )
23406 Вызывает VULKAN_HPP_ASSERT( checkpointDataCount <= checkpointData.size() )
23407 Если ( checkpointDataCount < checkpointData.size() )
23409   Вызывает checkpointData.resize( checkpointDataCount )
23411 Возвращает checkpointData
```

<a id="sym-1954280"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValueKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23418 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<uint64_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValueKHR() const
```

Границы Ctags · строки 23418–23429

```
23420 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSemaphoreCounterValueKHR && "Function <vkGetSemaphoreCounterValueKHR> requires <VK_KHR_timeline_semaphore> or <VK_VERSION_1_2>" )
23423 Объявляет — uint64_t value;
23424 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSemaphoreCounterValueKHR( static_cast<VkDevice>( m_device ), static_cast<VkSemaphore>( m_semaphore ), &value ) );
23426 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Semaphore::getCounterValueKHR" )
23428 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( value ) )
```

<a id="sym-1954281"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphoresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23432 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphoresKHR(const SemaphoreWaitInfo & waitInfo,uint64_t timeout) const
```

AST · строки 23432–23442

```
23434 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWaitSemaphoresKHR && "Function <vkWaitSemaphoresKHR> requires <VK_KHR_timeline_semaphore> or <VK_VERSION_1_2>" )
23436 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWaitSemaphoresKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreWaitInfo *>( &waitInfo ), timeout ) );
23438 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::waitSemaphoresKHR", { Result::eSuccess, Result::eTimeout } )
23441 Возвращает static_cast<Result>( result )
```

<a id="sym-1954282"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphoreKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23445 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphoreKHR(const SemaphoreSignalInfo & signalInfo) const
```

AST · строки 23445–23454

```
23447 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSignalSemaphoreKHR && "Function <vkSignalSemaphoreKHR> requires <VK_KHR_timeline_semaphore> or <VK_VERSION_1_2>" )
23449 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSignalSemaphoreKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreSignalInfo *>( &signalInfo ) ) );
23451 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::signalSemaphoreKHR" )
23453 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954283"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setPresentTimingQueueSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23460 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setPresentTimingQueueSizeEXT(uint32_t size) const
```

AST · строки 23460–23471

```
23462 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetSwapchainPresentTimingQueueSizeEXT && "Function <vkSetSwapchainPresentTimingQueueSizeEXT> requires <VK_EXT_present_timing>" )
23465 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetSwapchainPresentTimingQueueSizeEXT( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), size ) );
23467 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::setPresentTimingQueueSizeEXT", { Result::eSuccess, Result::eNotReady } )
23470 Возвращает static_cast<Result>( result )
```

<a id="sym-1954284"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23475 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<std::pair<SwapchainTimingPropertiesEXT,uint64_t>> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimingPropertiesEXT() const
```

Границы Ctags · строки 23475–23492

```
23477 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSwapchainTimingPropertiesEXT && "Function <vkGetSwapchainTimingPropertiesEXT> requires <VK_EXT_present_timing>" )
23480 Объявляет — std::pair<SwapchainTimingPropertiesEXT, uint64_t> data_;
23481 Объявляет — SwapchainTimingPropertiesEXT & swapchainTimingProperties = data_.first;
23482 Объявляет — uint64_t & swapchainTimingPropertiesCounter = data_.second;
23483 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSwapchainTimingPropertiesEXT( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<VkSwapchainTimingPropertiesEXT *>( &swapchainTimingProperties ), &swapchainTimingPropertiesCounter ) );
23488 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::getTimingPropertiesEXT", { Result::eSuccess, Result::eNotReady } )
23491 Возвращает ResultValue<std::pair<SwapchainTimingPropertiesEXT, uint64_t>>( result, std::move( data_ ) )
```

<a id="sym-1954285"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimeDomainPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23496 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimeDomainPropertiesEXT(SwapchainTimeDomainPropertiesEXT * pSwapchainTimeDomainProperties,uint64_t * pTimeDomainsCounter) const
```

AST · строки 23496–23506

```
23499 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSwapchainTimeDomainPropertiesEXT && "Function <vkGetSwapchainTimeDomainPropertiesEXT> requires <VK_EXT_present_timing>" )
23501 Возвращает static_cast<Result>( getDispatcher()->vkGetSwapchainTimeDomainPropertiesEXT( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<VkSwapchainTimeDomainPropertiesEXT *>( pSwapchainTimeDomainProperties ), pTimeDomainsCounter ) )
```

<a id="sym-1954286"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPastPresentationTimingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23510 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPastPresentationTimingEXT(const PastPresentationTimingInfoEXT * pPastPresentationTimingInfo,PastPresentationTimingPropertiesEXT * pPastPresentationTimingProperties) const
```

AST · строки 23510–23518

```
23513 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPastPresentationTimingEXT && "Function <vkGetPastPresentationTimingEXT> requires <VK_EXT_present_timing>" )
23514 Возвращает static_cast<Result>( getDispatcher()->vkGetPastPresentationTimingEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPastPresentationTimingInfoEXT *>( pPastPresentationTimingInfo ), reinterpret_cast<VkPastPresentationTimingPropertiesEXT *>( pPastPresentationTimingProperties ) ) )
```

<a id="sym-1954287"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::initializePerformanceApiINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23525 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::initializePerformanceApiINTEL(const InitializePerformanceApiInfoINTEL & initializeInfo) const
```

AST · строки 23525–23535

```
23527 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkInitializePerformanceApiINTEL && "Function <vkInitializePerformanceApiINTEL> requires <VK_INTEL_performance_query>" )
23530 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkInitializePerformanceApiINTEL( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkInitializePerformanceApiInfoINTEL *>( &initializeInfo ) ) );
23532 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::initializePerformanceApiINTEL" )
23534 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954288"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::uninitializePerformanceApiINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23539 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::uninitializePerformanceApiINTEL() const
```

Границы Ctags · строки 23539–23545

```
23541 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUninitializePerformanceApiINTEL && "Function <vkUninitializePerformanceApiINTEL> requires <VK_INTEL_performance_query>" )
23544 Вызывает getDispatcher()->vkUninitializePerformanceApiINTEL( static_cast<VkDevice>( m_device ) )
```

<a id="sym-1954289"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23549 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL(const PerformanceMarkerInfoINTEL & markerInfo) const
```

AST · строки 23549–23558

```
23551 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPerformanceMarkerINTEL && "Function <vkCmdSetPerformanceMarkerINTEL> requires <VK_INTEL_performance_query>" )
23553 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCmdSetPerformanceMarkerINTEL( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPerformanceMarkerInfoINTEL *>( &markerInfo ) ) );
23555 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandBuffer::setPerformanceMarkerINTEL" )
23557 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954290"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23563 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL(const PerformanceStreamMarkerInfoINTEL & markerInfo) const
```

AST · строки 23563–23573

```
23565 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPerformanceStreamMarkerINTEL && "Function <vkCmdSetPerformanceStreamMarkerINTEL> requires <VK_INTEL_performance_query>" )
23568 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCmdSetPerformanceStreamMarkerINTEL( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPerformanceStreamMarkerInfoINTEL *>( &markerInfo ) ) );
23570 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandBuffer::setPerformanceStreamMarkerINTEL" )
23572 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954291"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23577 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL(const PerformanceOverrideInfoINTEL & overrideInfo) const
```

AST · строки 23577–23587

```
23579 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPerformanceOverrideINTEL && "Function <vkCmdSetPerformanceOverrideINTEL> requires <VK_INTEL_performance_query>" )
23582 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCmdSetPerformanceOverrideINTEL( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPerformanceOverrideInfoINTEL *>( &overrideInfo ) ) );
23584 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandBuffer::setPerformanceOverrideINTEL" )
23586 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954292"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquirePerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23592 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PerformanceConfigurationINTEL>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquirePerformanceConfigurationINTEL(PerformanceConfigurationAcquireInfoINTEL const & acquireInfo) const
```

AST · строки 23592–23605

```
23594 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquirePerformanceConfigurationINTEL && "Function <vkAcquirePerformanceConfigurationINTEL> requires <VK_INTEL_performance_query>" )
23597 Объявляет — VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL configuration;
23598 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquirePerformanceConfigurationINTEL( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPerformanceConfigurationAcquireInfoINTEL *>( &acquireInfo ), reinterpret_cast<VkPerformanceConfigurationINTEL *>( &configuration ) ) );
23602 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::acquirePerformanceConfigurationINTEL" )
23603 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, PerformanceConfigurationINTEL( *this, *reinterpret_cast<VkPerformanceConfigurationINTEL *>( &configuration ) ) )
```

<a id="sym-1954293"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::setPerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23610 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::setPerformanceConfigurationINTEL(VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL configuration) const
```

AST · строки 23610–23620

```
23612 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueSetPerformanceConfigurationINTEL && "Function <vkQueueSetPerformanceConfigurationINTEL> requires <VK_INTEL_performance_query>" )
23615 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueueSetPerformanceConfigurationINTEL( static_cast<VkQueue>( m_queue ), static_cast<VkPerformanceConfigurationINTEL>( configuration ) ) );
23617 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::setPerformanceConfigurationINTEL" )
23619 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954294"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPerformanceParameterINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23625 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PerformanceValueINTEL>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPerformanceParameterINTEL(PerformanceParameterTypeINTEL parameter) const
```

AST · строки 23625–23635

```
23627 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPerformanceParameterINTEL && "Function <vkGetPerformanceParameterINTEL> requires <VK_INTEL_performance_query>" )
23629 Объявляет — PerformanceValueINTEL value;
23630 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPerformanceParameterINTEL( static_cast<VkDevice>( m_device ), static_cast<VkPerformanceParameterTypeINTEL>( parameter ), reinterpret_cast<VkPerformanceValueINTEL *>( &value ) ) );
23632 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPerformanceParameterINTEL" )
23634 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( value ) )
```

<a id="sym-1954295"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLocalDimmingAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23640 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLocalDimmingAMD(Bool32 localDimmingEnable) const
```

Границы Ctags · строки 23640–23646

```
23642 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetLocalDimmingAMD && "Function <vkSetLocalDimmingAMD> requires <VK_AMD_display_native_hdr>" )
23644 Вызывает getDispatcher()->vkSetLocalDimmingAMD( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), static_cast<VkBool32>( localDimmingEnable ) )
```

<a id="sym-1954296"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createImagePipeSurfaceFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23654 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createImagePipeSurfaceFUCHSIA(ImagePipeSurfaceCreateInfoFUCHSIA const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 23654–23668

```
23657 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateImagePipeSurfaceFUCHSIA && "Function <vkCreateImagePipeSurfaceFUCHSIA> requires <VK_FUCHSIA_imagepipe_surface>" )
23660 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
23661 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateImagePipeSurfaceFUCHSIA( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkImagePipeSurfaceCreateInfoFUCHSIA *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
23666 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createImagePipeSurfaceFUCHSIA" )
23667 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954297"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createMetalSurfaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23676 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createMetalSurfaceEXT(MetalSurfaceCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 23676–23688

```
23679 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateMetalSurfaceEXT && "Function <vkCreateMetalSurfaceEXT> requires <VK_EXT_metal_surface>" )
23681 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
23682 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateMetalSurfaceEXT( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkMetalSurfaceCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
23686 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createMetalSurfaceEXT" )
23687 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954298"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFragmentShadingRatesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23696 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PhysicalDeviceFragmentShadingRateKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFragmentShadingRatesKHR() const
```

AST · строки 23696–23724

```
23698 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFragmentShadingRatesKHR && "Function <vkGetPhysicalDeviceFragmentShadingRatesKHR> requires <VK_KHR_fragment_shading_rate>" )
23701 Объявляет — std::vector<PhysicalDeviceFragmentShadingRateKHR> fragmentShadingRates;
23702 Объявляет — uint32_t fragmentShadingRateCount;
23703 Объявляет — Result result;
23704 Тело цикла — do
23706   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceFragmentShadingRatesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &fragmentShadingRateCount, nullptr ) )
23708   Если ( ( result == Result::eSuccess ) && fragmentShadingRateCount )
23710     Вызывает fragmentShadingRates.resize( fragmentShadingRateCount )
23711     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceFragmentShadingRatesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &fragmentShadingRateCount, reinterpret_cast<VkPhysicalDeviceFragmentShadingRateKHR *>( fragmentShadingRates.data() ) ) )
23704 Условие продолжения — ( result == Result::eIncomplete )
23717 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getFragmentShadingRatesKHR" )
23718 Вызывает VULKAN_HPP_ASSERT( fragmentShadingRateCount <= fragmentShadingRates.size() )
23719 Если ( fragmentShadingRateCount < fragmentShadingRates.size() )
23721   Вызывает fragmentShadingRates.resize( fragmentShadingRateCount )
23723 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( fragmentShadingRates ) )
```

<a id="sym-1954299"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23728 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR(const Extent2D & fragmentSize,const FragmentShadingRateCombinerOpKHR combinerOps[2]) const
```

Границы Ctags · строки 23728–23737

```
23731 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetFragmentShadingRateKHR && "Function <vkCmdSetFragmentShadingRateKHR> requires <VK_KHR_fragment_shading_rate>" )
23734 Вызывает getDispatcher()->vkCmdSetFragmentShadingRateKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkExtent2D *>( &fragmentSize ), reinterpret_cast<const VkFragmentShadingRateCombinerOpKHR *>( combinerOps ) )
```

<a id="sym-1954300"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23743 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR(const RenderingAttachmentLocationInfo & locationInfo) const
```

Границы Ctags · строки 23743–23750

```
23745 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRenderingAttachmentLocationsKHR && "Function <vkCmdSetRenderingAttachmentLocationsKHR> requires <VK_KHR_dynamic_rendering_local_read> or <VK_VERSION_1_4>" )
23748 Вызывает getDispatcher()->vkCmdSetRenderingAttachmentLocationsKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingAttachmentLocationInfo *>( &locationInfo ) )
```

<a id="sym-1954301"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23755 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR(const RenderingInputAttachmentIndexInfo & inputAttachmentIndexInfo) const
```

AST · строки 23755–23762

```
23757 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRenderingInputAttachmentIndicesKHR && "Function <vkCmdSetRenderingInputAttachmentIndicesKHR> requires <VK_KHR_dynamic_rendering_local_read> or <VK_VERSION_1_4>" )
23760 Вызывает getDispatcher()->vkCmdSetRenderingInputAttachmentIndicesKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingInputAttachmentIndexInfo *>( &inputAttachmentIndexInfo ) )
```

<a id="sym-1954302"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23767 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressEXT(const BufferDeviceAddressInfo & info) const
```

AST · строки 23767–23777

```
23769 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferDeviceAddressEXT && "Function <vkGetBufferDeviceAddressEXT> requires <VK_EXT_buffer_device_address> or <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
23773 Объявляет — VkDeviceAddress result = getDispatcher()->vkGetBufferDeviceAddressEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferDeviceAddressInfo *>( &info ) );
23776 Возвращает static_cast<DeviceAddress>( result )
```

<a id="sym-1954303"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23784 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PhysicalDeviceToolProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolPropertiesEXT() const
```

AST · строки 23784–23810

```
23786 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceToolPropertiesEXT && "Function <vkGetPhysicalDeviceToolPropertiesEXT> requires <VK_EXT_tooling_info> or <VK_VERSION_1_3>" )
23789 Объявляет — std::vector<PhysicalDeviceToolProperties> toolProperties;
23790 Объявляет — uint32_t toolCount;
23791 Объявляет — Result result;
23792 Тело цикла — do
23794   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceToolPropertiesEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), &toolCount, nullptr ) )
23796   Если ( ( result == Result::eSuccess ) && toolCount )
23798     Вызывает toolProperties.resize( toolCount )
23799     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceToolPropertiesEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), &toolCount, reinterpret_cast<VkPhysicalDeviceToolProperties *>( toolProperties.data() ) ) )
23792 Условие продолжения — ( result == Result::eIncomplete )
23803 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getToolPropertiesEXT" )
23804 Вызывает VULKAN_HPP_ASSERT( toolCount <= toolProperties.size() )
23805 Если ( toolCount < toolProperties.size() )
23807   Вызывает toolProperties.resize( toolCount )
23809 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( toolProperties ) )
```

<a id="sym-1954304"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23815 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent(uint64_t presentId,uint64_t timeout) const
```

AST · строки 23815–23832

```
23817 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWaitForPresentKHR && "Function <vkWaitForPresentKHR> requires <VK_KHR_present_wait>" )
23819 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWaitForPresentKHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), presentId, timeout ) );
23822 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
23823   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::waitForPresent", { Result::eSuccess, Result::eTimeout, Result::eSuboptimalKHR, Result::eErrorOutOfDateKHR } )
23826   Ветка препроцессора — # else
23827     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::waitForPresent", { Result::eSuccess, Result::eTimeout, Result::eSuboptimalKHR } )
23831 Возвращает static_cast<Result>( result )
```

<a id="sym-1954305"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23839 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CooperativeMatrixPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesNV() const
```

AST · строки 23839–23865

```
23841 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixPropertiesNV && "Function <vkGetPhysicalDeviceCooperativeMatrixPropertiesNV> requires <VK_NV_cooperative_matrix>" )
23844 Объявляет — std::vector<CooperativeMatrixPropertiesNV> properties;
23845 Объявляет — uint32_t propertyCount;
23846 Объявляет — Result result;
23847 Тело цикла — do
23849   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
23851   Если ( ( result == Result::eSuccess ) && propertyCount )
23853     Вызывает properties.resize( propertyCount )
23854     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkCooperativeMatrixPropertiesNV *>( properties.data() ) ) )
23847 Условие продолжения — ( result == Result::eIncomplete )
23858 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getCooperativeMatrixPropertiesNV" )
23859 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
23860 Если ( propertyCount < properties.size() )
23862   Вызывает properties.resize( propertyCount )
23864 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954306"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSupportedFramebufferMixedSamplesCombinationsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23872 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<FramebufferMixedSamplesCombinationNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSupportedFramebufferMixedSamplesCombinationsNV() const
```

AST · строки 23872–23901

```
23874 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV && "Function <vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV> requires <VK_NV_coverage_reduction_mode>" )
23877 Объявляет — std::vector<FramebufferMixedSamplesCombinationNV> combinations;
23878 Объявляет — uint32_t combinationCount;
23879 Объявляет — Result result;
23880 Тело цикла — do
23882   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &combinationCount, nullptr ) )
23884   Если ( ( result == Result::eSuccess ) && combinationCount )
23886     Вызывает combinations.resize( combinationCount )
23887     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &combinationCount, reinterpret_cast<VkFramebufferMixedSamplesCombinationNV *>( combinations.data() ) ) )
23880 Условие продолжения — ( result == Result::eIncomplete )
23893 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSupportedFramebufferMixedSamplesCombinationsNV" )
23895 Вызывает VULKAN_HPP_ASSERT( combinationCount <= combinations.size() )
23896 Если ( combinationCount < combinations.size() )
23898   Вызывает combinations.resize( combinationCount )
23900 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( combinations ) )
```

<a id="sym-1954307"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfacePresentModes2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23909 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PresentModeKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfacePresentModes2EXT(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

AST · строки 23909–23941

```
23911 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSurfacePresentModes2EXT && "Function <vkGetPhysicalDeviceSurfacePresentModes2EXT> requires <VK_EXT_full_screen_exclusive>" )
23914 Объявляет — std::vector<PresentModeKHR> presentModes;
23915 Объявляет — uint32_t presentModeCount;
23916 Объявляет — Result result;
23917 Тело цикла — do
23919   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfacePresentModes2EXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), &presentModeCount, nullptr ) )
23924   Если ( ( result == Result::eSuccess ) && presentModeCount )
23926     Вызывает presentModes.resize( presentModeCount )
23927     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceSurfacePresentModes2EXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), &presentModeCount, reinterpret_cast<VkPresentModeKHR *>( presentModes.data() ) ) )
23917 Условие продолжения — ( result == Result::eIncomplete )
23934 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getSurfacePresentModes2EXT" )
23935 Вызывает VULKAN_HPP_ASSERT( presentModeCount <= presentModes.size() )
23936 Если ( presentModeCount < presentModes.size() )
23938   Вызывает presentModes.resize( presentModeCount )
23940 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( presentModes ) )
```

<a id="sym-1954308"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::acquireFullScreenExclusiveModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23945 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::acquireFullScreenExclusiveModeEXT() const
```

AST · строки 23945–23955

```
23947 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireFullScreenExclusiveModeEXT && "Function <vkAcquireFullScreenExclusiveModeEXT> requires <VK_EXT_full_screen_exclusive>" )
23950 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireFullScreenExclusiveModeEXT( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ) ) );
23952 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::acquireFullScreenExclusiveModeEXT" )
23954 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954309"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::releaseFullScreenExclusiveModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23959 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::releaseFullScreenExclusiveModeEXT() const
```

AST · строки 23959–23969

```
23961 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkReleaseFullScreenExclusiveModeEXT && "Function <vkReleaseFullScreenExclusiveModeEXT> requires <VK_EXT_full_screen_exclusive>" )
23964 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkReleaseFullScreenExclusiveModeEXT( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ) ) );
23966 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::releaseFullScreenExclusiveModeEXT" )
23968 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954310"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModes2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23974 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DeviceGroupPresentModeFlagsKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModes2EXT(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

AST · строки 23974–23987

```
23976 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceGroupSurfacePresentModes2EXT && "Function <vkGetDeviceGroupSurfacePresentModes2EXT> requires <VK_EXT_full_screen_exclusive>" )
23979 Объявляет — DeviceGroupPresentModeFlagsKHR modes;
23980 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDeviceGroupSurfacePresentModes2EXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPhysicalDeviceSurfaceInfo2KHR *>( &surfaceInfo ), reinterpret_cast<VkDeviceGroupPresentModeFlagsKHR *>( &modes ) ) );
23984 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getGroupSurfacePresentModes2EXT" )
23986 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( modes ) )
```

<a id="sym-1954311"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createHeadlessSurfaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 23994 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createHeadlessSurfaceEXT(HeadlessSurfaceCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 23994–24006

```
23997 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateHeadlessSurfaceEXT && "Function <vkCreateHeadlessSurfaceEXT> requires <VK_EXT_headless_surface>" )
23999 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
24000 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateHeadlessSurfaceEXT( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkHeadlessSurfaceCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
24004 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createHeadlessSurfaceEXT" )
24005 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954312"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24011 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressKHR(const BufferDeviceAddressInfo & info) const
```

AST · строки 24011–24021

```
24013 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferDeviceAddressKHR && "Function <vkGetBufferDeviceAddressKHR> requires <VK_EXT_buffer_device_address> or <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
24017 Объявляет — VkDeviceAddress result = getDispatcher()->vkGetBufferDeviceAddressKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferDeviceAddressInfo *>( &info ) );
24020 Возвращает static_cast<DeviceAddress>( result )
```

<a id="sym-1954313"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24025 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddressKHR(const BufferDeviceAddressInfo & info) const
```

AST · строки 24025–24034

```
24027 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferOpaqueCaptureAddressKHR && "Function <vkGetBufferOpaqueCaptureAddressKHR> requires <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
24030 Объявляет — uint64_t result = getDispatcher()->vkGetBufferOpaqueCaptureAddressKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferDeviceAddressInfo *>( &info ) );
24033 Возвращает result
```

<a id="sym-1954314"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24039 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddressKHR(const DeviceMemoryOpaqueCaptureAddressInfo & info) const
```

AST · строки 24039–24048

```
24041 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceMemoryOpaqueCaptureAddressKHR && "Function <vkGetDeviceMemoryOpaqueCaptureAddressKHR> requires <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
24044 Объявляет — uint64_t result = getDispatcher()->vkGetDeviceMemoryOpaqueCaptureAddressKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceMemoryOpaqueCaptureAddressInfo *>( &info ) );
24047 Возвращает result
```

<a id="sym-1954315"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24053 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEXT(uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

Границы Ctags · строки 24053–24059

```
24055 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLineStippleEXT && "Function <vkCmdSetLineStippleEXT> requires <VK_EXT_line_rasterization> or <VK_KHR_line_rasterization> or <VK_VERSION_1_4>" )
24058 Вызывает getDispatcher()->vkCmdSetLineStippleEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), lineStippleFactor, lineStipplePattern )
```

<a id="sym-1954316"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::resetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24064 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::resetEXT(uint32_t firstQuery,uint32_t queryCount) const
```

Границы Ctags · строки 24064–24069

```
24066 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetQueryPoolEXT && "Function <vkResetQueryPoolEXT> requires <VK_EXT_host_query_reset> or <VK_VERSION_1_2>" )
24068 Вызывает getDispatcher()->vkResetQueryPoolEXT( static_cast<VkDevice>( m_device ), static_cast<VkQueryPool>( m_queryPool ), firstQuery, queryCount )
```

<a id="sym-1954317"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCullModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24074 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCullModeEXT(CullModeFlags cullMode) const
```

Границы Ctags · строки 24074–24080

```
24076 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCullModeEXT && "Function <vkCmdSetCullModeEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24079 Вызывает getDispatcher()->vkCmdSetCullModeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCullModeFlags>( cullMode ) )
```

<a id="sym-1954318"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24083 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFaceEXT(FrontFace frontFace) const
```

Границы Ctags · строки 24083–24089

```
24085 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetFrontFaceEXT && "Function <vkCmdSetFrontFaceEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24088 Вызывает getDispatcher()->vkCmdSetFrontFaceEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkFrontFace>( frontFace ) )
```

<a id="sym-1954319"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopologyEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24093 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopologyEXT(PrimitiveTopology primitiveTopology) const
```

Границы Ctags · строки 24093–24099

```
24095 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPrimitiveTopologyEXT && "Function <vkCmdSetPrimitiveTopologyEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24098 Вызывает getDispatcher()->vkCmdSetPrimitiveTopologyEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPrimitiveTopology>( primitiveTopology ) )
```

<a id="sym-1954320"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24103 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCountEXT(ArrayProxy<const Viewport> const & viewports) const
```

Границы Ctags · строки 24103–24110

```
24105 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewportWithCountEXT && "Function <vkCmdSetViewportWithCountEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24108 Вызывает getDispatcher()->vkCmdSetViewportWithCountEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), viewports.size(), reinterpret_cast<const VkViewport *>( viewports.data() ) )
```

<a id="sym-1954321"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24113 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCountEXT(ArrayProxy<const Rect2D> const & scissors) const
```

Границы Ctags · строки 24113–24120

```
24115 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetScissorWithCountEXT && "Function <vkCmdSetScissorWithCountEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24118 Вызывает getDispatcher()->vkCmdSetScissorWithCountEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), scissors.size(), reinterpret_cast<const VkRect2D *>( scissors.data() ) )
```

<a id="sym-1954322"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24123 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes,ArrayProxy<const DeviceSize> const & strides) const
```

AST · строки 24123–24157

```
24129 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindVertexBuffers2EXT && "Function <vkCmdBindVertexBuffers2EXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24131 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
24132   Вызывает VULKAN_HPP_ASSERT( buffers.size() == offsets.size() )
24133   Вызывает VULKAN_HPP_ASSERT( sizes.empty() || buffers.size() == sizes.size() )
24134   Вызывает VULKAN_HPP_ASSERT( strides.empty() || buffers.size() == strides.size() )
24135   Ветка препроцессора — # else
24136     Если ( buffers.size() != offsets.size() )
24138       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers2EXT: buffers.size() != offsets.size()" );
24140     Если ( !sizes.empty() && buffers.size() != sizes.size() )
24142       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers2EXT: buffers.size() != sizes.size()" );
24144     Если ( !strides.empty() && buffers.size() != strides.size() )
24146       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers2EXT: buffers.size() != strides.size()" );
24150 Вызывает getDispatcher()->vkCmdBindVertexBuffers2EXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstBinding, buffers.size(), reinterpret_cast<const VkBuffer *>( buffers.data() ), reinterpret_cast<const VkDeviceSize *>( offsets.data() ), reinterpret_cast<const VkDeviceSize *>( sizes.data() ), reinterpret_cast<const VkDeviceSize *>( strides.data() ) )
```

<a id="sym-1954323"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24160 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnableEXT(Bool32 depthTestEnable) const
```

Границы Ctags · строки 24160–24166

```
24162 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthTestEnableEXT && "Function <vkCmdSetDepthTestEnableEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24165 Вызывает getDispatcher()->vkCmdSetDepthTestEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthTestEnable ) )
```

<a id="sym-1954324"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24169 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnableEXT(Bool32 depthWriteEnable) const
```

Границы Ctags · строки 24169–24175

```
24171 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthWriteEnableEXT && "Function <vkCmdSetDepthWriteEnableEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24174 Вызывает getDispatcher()->vkCmdSetDepthWriteEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthWriteEnable ) )
```

<a id="sym-1954325"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24178 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOpEXT(CompareOp depthCompareOp) const
```

Границы Ctags · строки 24178–24184

```
24180 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthCompareOpEXT && "Function <vkCmdSetDepthCompareOpEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24183 Вызывает getDispatcher()->vkCmdSetDepthCompareOpEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCompareOp>( depthCompareOp ) )
```

<a id="sym-1954326"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24188 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnableEXT(Bool32 depthBoundsTestEnable) const
```

Границы Ctags · строки 24188–24194

```
24190 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBoundsTestEnableEXT && "Function <vkCmdSetDepthBoundsTestEnableEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24193 Вызывает getDispatcher()->vkCmdSetDepthBoundsTestEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthBoundsTestEnable ) )
```

<a id="sym-1954327"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24198 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnableEXT(Bool32 stencilTestEnable) const
```

Границы Ctags · строки 24198–24204

```
24200 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilTestEnableEXT && "Function <vkCmdSetStencilTestEnableEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24203 Вызывает getDispatcher()->vkCmdSetStencilTestEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( stencilTestEnable ) )
```

<a id="sym-1954328"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24207 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOpEXT(StencilFaceFlags faceMask,StencilOp failOp,StencilOp passOp,StencilOp depthFailOp,CompareOp compareOp) const
```

Границы Ctags · строки 24207–24219

```
24210 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilOpEXT && "Function <vkCmdSetStencilOpEXT> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
24213 Вызывает getDispatcher()->vkCmdSetStencilOpEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkStencilFaceFlags>( faceMask ), static_cast<VkStencilOp>( failOp ), static_cast<VkStencilOp>( passOp ), static_cast<VkStencilOp>( depthFailOp ), static_cast<VkCompareOp>( compareOp ) )
```

<a id="sym-1954329"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24226 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DeferredOperationKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDeferredOperationKHR(Optional<const AllocationCallbacks> allocator) const
```

AST · строки 24226–24238

```
24228 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDeferredOperationKHR && "Function <vkCreateDeferredOperationKHR> requires <VK_KHR_deferred_host_operations>" )
24231 Объявляет — VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation;
24232 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDeferredOperationKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDeferredOperationKHR *>( &deferredOperation ) ) );
24235 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDeferredOperationKHR" )
24236 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DeferredOperationKHR( *this, *reinterpret_cast<VkDeferredOperationKHR *>( &deferredOperation ), allocator ) )
```

<a id="sym-1954330"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getMaxConcurrency

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24242 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint32_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getMaxConcurrency() const
```

Границы Ctags · строки 24242–24251

```
24244 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeferredOperationMaxConcurrencyKHR && "Function <vkGetDeferredOperationMaxConcurrencyKHR> requires <VK_KHR_deferred_host_operations>" )
24247 Объявляет — uint32_t result = getDispatcher()->vkGetDeferredOperationMaxConcurrencyKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( m_deferredOperationKHR ) );
24250 Возвращает result
```

<a id="sym-1954331"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getResult

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24255 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getResult() const
```

AST · строки 24255–24266

```
24257 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeferredOperationResultKHR && "Function <vkGetDeferredOperationResultKHR> requires <VK_KHR_deferred_host_operations>" )
24260 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDeferredOperationResultKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( m_deferredOperationKHR ) ) );
24262 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DeferredOperationKHR::getResult", { Result::eSuccess, Result::eNotReady } )
24265 Возвращает static_cast<Result>( result )
```

<a id="sym-1954332"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::join

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24269 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::join() const
```

AST · строки 24269–24279

```
24271 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDeferredOperationJoinKHR && "Function <vkDeferredOperationJoinKHR> requires <VK_KHR_deferred_host_operations>" )
24273 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkDeferredOperationJoinKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( m_deferredOperationKHR ) ) );
24275 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DeferredOperationKHR::join", { Result::eSuccess, Result::eThreadDoneKHR, Result::eThreadIdleKHR } )
24278 Возвращает static_cast<Result>( result )
```

<a id="sym-1954333"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutablePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24286 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PipelineExecutablePropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutablePropertiesKHR(const PipelineInfoKHR & pipelineInfo) const
```

AST · строки 24286–24315

```
24288 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineExecutablePropertiesKHR && "Function <vkGetPipelineExecutablePropertiesKHR> requires <VK_KHR_pipeline_executable_properties>" )
24291 Объявляет — std::vector<PipelineExecutablePropertiesKHR> properties;
24292 Объявляет — uint32_t executableCount;
24293 Объявляет — Result result;
24294 Тело цикла — do
24296   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineExecutablePropertiesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineInfoKHR *>( &pipelineInfo ), &executableCount, nullptr ) )
24298   Если ( ( result == Result::eSuccess ) && executableCount )
24300     Вызывает properties.resize( executableCount )
24301     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineExecutablePropertiesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineInfoKHR *>( &pipelineInfo ), &executableCount, reinterpret_cast<VkPipelineExecutablePropertiesKHR *>( properties.data() ) ) )
24294 Условие продолжения — ( result == Result::eIncomplete )
24308 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPipelineExecutablePropertiesKHR" )
24309 Вызывает VULKAN_HPP_ASSERT( executableCount <= properties.size() )
24310 Если ( executableCount < properties.size() )
24312   Вызывает properties.resize( executableCount )
24314 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954334"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableStatisticsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24320 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PipelineExecutableStatisticKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableStatisticsKHR(const PipelineExecutableInfoKHR & executableInfo) const
```

AST · строки 24320–24349

```
24322 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineExecutableStatisticsKHR && "Function <vkGetPipelineExecutableStatisticsKHR> requires <VK_KHR_pipeline_executable_properties>" )
24325 Объявляет — std::vector<PipelineExecutableStatisticKHR> statistics;
24326 Объявляет — uint32_t statisticCount;
24327 Объявляет — Result result;
24328 Тело цикла — do
24330   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineExecutableStatisticsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineExecutableInfoKHR *>( &executableInfo ), &statisticCount, nullptr ) )
24332   Если ( ( result == Result::eSuccess ) && statisticCount )
24334     Вызывает statistics.resize( statisticCount )
24335     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineExecutableStatisticsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineExecutableInfoKHR *>( &executableInfo ), &statisticCount, reinterpret_cast<VkPipelineExecutableStatisticKHR *>( statistics.data() ) ) )
24328 Условие продолжения — ( result == Result::eIncomplete )
24342 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPipelineExecutableStatisticsKHR" )
24343 Вызывает VULKAN_HPP_ASSERT( statisticCount <= statistics.size() )
24344 Если ( statisticCount < statistics.size() )
24346   Вызывает statistics.resize( statisticCount )
24348 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( statistics ) )
```

<a id="sym-1954335"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableInternalRepresentationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24354 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PipelineExecutableInternalRepresentationKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableInternalRepresentationsKHR(const PipelineExecutableInfoKHR & executableInfo) const
```

AST · строки 24354–24386

```
24356 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineExecutableInternalRepresentationsKHR && "Function <vkGetPipelineExecutableInternalRepresentationsKHR> requires <VK_KHR_pipeline_executable_properties>" )
24359 Объявляет — std::vector<PipelineExecutableInternalRepresentationKHR> internalRepresentations;
24360 Объявляет — uint32_t internalRepresentationCount;
24361 Объявляет — Result result;
24362 Тело цикла — do
24364   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineExecutableInternalRepresentationsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineExecutableInfoKHR *>( &executableInfo ), &internalRepresentationCount, nullptr ) )
24369   Если ( ( result == Result::eSuccess ) && internalRepresentationCount )
24371     Вызывает internalRepresentations.resize( internalRepresentationCount )
24372     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineExecutableInternalRepresentationsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineExecutableInfoKHR *>( &executableInfo ), &internalRepresentationCount, reinterpret_cast<VkPipelineExecutableInternalRepresentationKHR *>( internalRepresentations.data() ) ) )
24362 Условие продолжения — ( result == Result::eIncomplete )
24379 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPipelineExecutableInternalRepresentationsKHR" )
24380 Вызывает VULKAN_HPP_ASSERT( internalRepresentationCount <= internalRepresentations.size() )
24381 Если ( internalRepresentationCount < internalRepresentations.size() )
24383   Вызывает internalRepresentations.resize( internalRepresentationCount )
24385 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( internalRepresentations ) )
```

<a id="sym-1954336"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24391 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImageEXT(const CopyMemoryToImageInfo & copyMemoryToImageInfo) const
```

AST · строки 24391–24400

```
24393 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyMemoryToImageEXT && "Function <vkCopyMemoryToImageEXT> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
24395 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyMemoryToImageEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCopyMemoryToImageInfo *>( &copyMemoryToImageInfo ) ) );
24397 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyMemoryToImageEXT" )
24399 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954337"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24403 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemoryEXT(const CopyImageToMemoryInfo & copyImageToMemoryInfo) const
```

AST · строки 24403–24412

```
24405 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyImageToMemoryEXT && "Function <vkCopyImageToMemoryEXT> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
24407 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyImageToMemoryEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCopyImageToMemoryInfo *>( &copyImageToMemoryInfo ) ) );
24409 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyImageToMemoryEXT" )
24411 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954338"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24415 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImageEXT(const CopyImageToImageInfo & copyImageToImageInfo) const
```

AST · строки 24415–24424

```
24417 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyImageToImageEXT && "Function <vkCopyImageToImageEXT> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
24419 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyImageToImageEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCopyImageToImageInfo *>( &copyImageToImageInfo ) ) );
24421 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyImageToImageEXT" )
24423 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954339"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24428 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayoutEXT(ArrayProxy<const HostImageLayoutTransitionInfo> const & transitions) const
```

AST · строки 24428–24438

```
24430 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkTransitionImageLayoutEXT && "Function <vkTransitionImageLayoutEXT> requires <VK_EXT_host_image_copy> or <VK_VERSION_1_4>" )
24433 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkTransitionImageLayoutEXT( static_cast<VkDevice>( m_device ), transitions.size(), reinterpret_cast<const VkHostImageLayoutTransitionInfo *>( transitions.data() ) ) );
24435 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::transitionImageLayoutEXT" )
24437 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954340"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24442 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT(const ImageSubresource2 & subresource) const
```

AST · строки 24442–24455

```
24444 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout2EXT && "Function <vkGetImageSubresourceLayout2EXT> requires <VK_EXT_host_image_copy> or <VK_EXT_image_compression_control> or <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
24448 Объявляет — SubresourceLayout2 layout;
24449 Вызывает getDispatcher()->vkGetImageSubresourceLayout2EXT( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource2 *>( &subresource ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
24454 Возвращает layout
```

<a id="sym-1954341"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24461 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT(const ImageSubresource2 & subresource) const
```

AST · строки 24461–24475

```
24463 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout2EXT && "Function <vkGetImageSubresourceLayout2EXT> requires <VK_EXT_host_image_copy> or <VK_EXT_image_compression_control> or <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
24467 Объявляет — StructureChain<X, Y, Z...> structureChain;
24468 Объявляет — SubresourceLayout2 & layout = structureChain.template get<SubresourceLayout2>();
24469 Вызывает getDispatcher()->vkGetImageSubresourceLayout2EXT( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource2 *>( &subresource ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
24474 Возвращает structureChain
```

<a id="sym-1954342"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24480 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2KHR(const MemoryMapInfo & memoryMapInfo) const
```

Границы Ctags · строки 24480–24490

```
24482 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkMapMemory2KHR && "Function <vkMapMemory2KHR> requires <VK_KHR_map_memory2> or <VK_VERSION_1_4>" )
24484 Объявляет — void * pData;
24485 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkMapMemory2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryMapInfo *>( &memoryMapInfo ), &pData ) );
24487 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::mapMemory2KHR" )
24489 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pData ) )
```

<a id="sym-1954343"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24493 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2KHR(const MemoryUnmapInfo & memoryUnmapInfo) const
```

AST · строки 24493–24502

```
24495 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUnmapMemory2KHR && "Function <vkUnmapMemory2KHR> requires <VK_KHR_map_memory2> or <VK_VERSION_1_4>" )
24497 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkUnmapMemory2KHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryUnmapInfo *>( &memoryUnmapInfo ) ) );
24499 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::unmapMemory2KHR" )
24501 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954344"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24507 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesEXT(const ReleaseSwapchainImagesInfoKHR & releaseInfo) const
```

AST · строки 24507–24517

```
24509 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkReleaseSwapchainImagesEXT && "Function <vkReleaseSwapchainImagesEXT> requires <VK_EXT_swapchain_maintenance1> or <VK_KHR_swapchain_maintenance1>" )
24512 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkReleaseSwapchainImagesEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkReleaseSwapchainImagesInfoKHR *>( &releaseInfo ) ) );
24514 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::releaseSwapchainImagesEXT" )
24516 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954345"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24524 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV(const GeneratedCommandsMemoryRequirementsInfoNV & info) const
```

AST · строки 24524–24535

```
24526 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsNV && "Function <vkGetGeneratedCommandsMemoryRequirementsNV> requires <VK_NV_device_generated_commands>" )
24529 Объявляет — MemoryRequirements2 memoryRequirements;
24530 Вызывает getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoNV *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
24534 Возвращает memoryRequirements
```

<a id="sym-1954346"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24541 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV(const GeneratedCommandsMemoryRequirementsInfoNV & info) const
```

AST · строки 24541–24553

```
24543 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsNV && "Function <vkGetGeneratedCommandsMemoryRequirementsNV> requires <VK_NV_device_generated_commands>" )
24546 Объявляет — StructureChain<X, Y, Z...> structureChain;
24547 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
24548 Вызывает getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoNV *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
24552 Возвращает structureChain
```

<a id="sym-1954347"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24557 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV(const GeneratedCommandsInfoNV & generatedCommandsInfo) const
```

Границы Ctags · строки 24557–24564

```
24559 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPreprocessGeneratedCommandsNV && "Function <vkCmdPreprocessGeneratedCommandsNV> requires <VK_NV_device_generated_commands>" )
24562 Вызывает getDispatcher()->vkCmdPreprocessGeneratedCommandsNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkGeneratedCommandsInfoNV *>( &generatedCommandsInfo ) )
```

<a id="sym-1954348"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24568 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV(Bool32 isPreprocessed,const GeneratedCommandsInfoNV & generatedCommandsInfo) const
```

Границы Ctags · строки 24568–24577

```
24571 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdExecuteGeneratedCommandsNV && "Function <vkCmdExecuteGeneratedCommandsNV> requires <VK_NV_device_generated_commands>" )
24574 Вызывает getDispatcher()->vkCmdExecuteGeneratedCommandsNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( isPreprocessed ), reinterpret_cast<const VkGeneratedCommandsInfoNV *>( &generatedCommandsInfo ) )
```

<a id="sym-1954349"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipelineShaderGroupNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24581 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipelineShaderGroupNV(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::Pipeline pipeline,uint32_t groupIndex) const
```

AST · строки 24581–24592

```
24585 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindPipelineShaderGroupNV && "Function <vkCmdBindPipelineShaderGroupNV> requires <VK_NV_device_generated_commands>" )
24588 Вызывает getDispatcher()->vkCmdBindPipelineShaderGroupNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipeline>( pipeline ), groupIndex )
```

<a id="sym-1954350"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24597 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<IndirectCommandsLayoutNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutNV(IndirectCommandsLayoutCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 24597–24612

```
24600 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateIndirectCommandsLayoutNV && "Function <vkCreateIndirectCommandsLayoutNV> requires <VK_NV_device_generated_commands>" )
24603 Объявляет — VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutNV indirectCommandsLayout;
24604 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateIndirectCommandsLayoutNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkIndirectCommandsLayoutNV *>( &indirectCommandsLayout ) ) );
24609 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createIndirectCommandsLayoutNV" )
24610 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, IndirectCommandsLayoutNV( *this, *reinterpret_cast<VkIndirectCommandsLayoutNV *>( &indirectCommandsLayout ), allocator ) )
```

<a id="sym-1954351"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24617 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias2EXT(const DepthBiasInfoEXT & depthBiasInfo) const
```

Границы Ctags · строки 24617–24622

```
24619 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBias2EXT && "Function <vkCmdSetDepthBias2EXT> requires <VK_EXT_depth_bias_control>" )
24621 Вызывает getDispatcher()->vkCmdSetDepthBias2EXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDepthBiasInfoEXT *>( &depthBiasInfo ) )
```

<a id="sym-1954352"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireDrmDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24627 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireDrmDisplayEXT(int32_t drmFd,VULKAN_HPP_NAMESPACE::DisplayKHR display) const
```

AST · строки 24627–24636

```
24629 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireDrmDisplayEXT && "Function <vkAcquireDrmDisplayEXT> requires <VK_EXT_acquire_drm_display>" )
24631 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireDrmDisplayEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), drmFd, static_cast<VkDisplayKHR>( display ) ) );
24633 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::acquireDrmDisplayEXT" )
24635 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954353"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDrmDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24640 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DisplayKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDrmDisplayEXT(int32_t drmFd,uint32_t connectorId) const
```

AST · строки 24640–24649

```
24642 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDrmDisplayEXT && "Function <vkGetDrmDisplayEXT> requires <VK_EXT_acquire_drm_display>" )
24644 Объявляет — VULKAN_HPP_NAMESPACE::DisplayKHR display;
24645 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDrmDisplayEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), drmFd, connectorId, reinterpret_cast<VkDisplayKHR *>( &display ) ) );
24647 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getDrmDisplayEXT" )
24648 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DisplayKHR( *this, *reinterpret_cast<VkDisplayKHR *>( &display ) ) )
```

<a id="sym-1954354"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlotEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24655 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PrivateDataSlot>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlotEXT(PrivateDataSlotCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 24655–24669

```
24658 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreatePrivateDataSlotEXT && "Function <vkCreatePrivateDataSlotEXT> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
24661 Объявляет — VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot;
24662 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreatePrivateDataSlotEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPrivateDataSlotCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPrivateDataSlot *>( &privateDataSlot ) ) );
24666 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createPrivateDataSlotEXT" )
24667 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, PrivateDataSlot( *this, *reinterpret_cast<VkPrivateDataSlot *>( &privateDataSlot ), allocator ) )
```

<a id="sym-1954355"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::destroyPrivateDataSlotEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24672 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::destroyPrivateDataSlotEXT(VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot,Optional<const AllocationCallbacks> allocator) const
```

Границы Ctags · строки 24672–24681

```
24675 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDestroyPrivateDataSlotEXT && "Function <vkDestroyPrivateDataSlotEXT> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
24678 Вызывает getDispatcher()->vkDestroyPrivateDataSlotEXT( static_cast<VkDevice>( m_device ), static_cast<VkPrivateDataSlot>( privateDataSlot ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1954356"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24685 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateDataEXT(ObjectType objectType_,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot,uint64_t data) const
```

AST · строки 24685–24694

```
24687 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetPrivateDataEXT && "Function <vkSetPrivateDataEXT> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
24689 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetPrivateDataEXT( static_cast<VkDevice>( m_device ), static_cast<VkObjectType>( objectType_ ), objectHandle, static_cast<VkPrivateDataSlot>( privateDataSlot ), data ) );
24691 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::setPrivateDataEXT" )
24693 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954357"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24697 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateDataEXT(ObjectType objectType_,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot) const
```

AST · строки 24697–24708

```
24701 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPrivateDataEXT && "Function <vkGetPrivateDataEXT> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
24703 Объявляет — uint64_t data;
24704 Вызывает getDispatcher()->vkGetPrivateDataEXT( static_cast<VkDevice>( m_device ), static_cast<VkObjectType>( objectType_ ), objectHandle, static_cast<VkPrivateDataSlot>( privateDataSlot ), &data )
24707 Возвращает data
```

<a id="sym-1954358"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24714 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR(const PhysicalDeviceVideoEncodeQualityLevelInfoKHR * pQualityLevelInfo,VideoEncodeQualityLevelPropertiesKHR * pQualityLevelProperties) const
```

AST · строки 24714–24723

```
24717 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR && "Function <vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR> requires <VK_KHR_video_encode_queue>" )
24719 Возвращает static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( pQualityLevelInfo ), reinterpret_cast<VkVideoEncodeQualityLevelPropertiesKHR *>( pQualityLevelProperties ) ) )
```

<a id="sym-1954359"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24728 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<VideoEncodeQualityLevelPropertiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR(const PhysicalDeviceVideoEncodeQualityLevelInfoKHR & qualityLevelInfo) const
```

AST · строки 24728–24741

```
24730 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR && "Function <vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR> requires <VK_KHR_video_encode_queue>" )
24733 Объявляет — VideoEncodeQualityLevelPropertiesKHR qualityLevelProperties;
24734 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( &qualityLevelInfo ), reinterpret_cast<VkVideoEncodeQualityLevelPropertiesKHR *>( &qualityLevelProperties ) ) );
24738 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR" )
24740 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( qualityLevelProperties ) )
```

<a id="sym-1954360"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24747 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR(const PhysicalDeviceVideoEncodeQualityLevelInfoKHR & qualityLevelInfo) const
```

AST · строки 24747–24761

```
24749 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR && "Function <vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR> requires <VK_KHR_video_encode_queue>" )
24752 Объявляет — StructureChain<X, Y, Z...> structureChain;
24753 Объявляет — VideoEncodeQualityLevelPropertiesKHR & qualityLevelProperties = structureChain.template get<VideoEncodeQualityLevelPropertiesKHR>();
24754 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( &qualityLevelInfo ), reinterpret_cast<VkVideoEncodeQualityLevelPropertiesKHR *>( &qualityLevelProperties ) ) );
24758 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR" )
24760 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954361"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24766 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<VideoEncodeSessionParametersFeedbackInfoKHR,std::vector<uint8_t>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR(const VideoEncodeSessionParametersGetInfoKHR & videoSessionParametersInfo) const
```

AST · строки 24766–24798

```
24768 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetEncodedVideoSessionParametersKHR && "Function <vkGetEncodedVideoSessionParametersKHR> requires <VK_KHR_video_encode_queue>" )
24771 Объявляет — std::pair<VideoEncodeSessionParametersFeedbackInfoKHR, std::vector<uint8_t>> data_;
24772 Объявляет — VideoEncodeSessionParametersFeedbackInfoKHR & feedbackInfo = data_.first;
24773 Объявляет — std::vector<uint8_t> & data = data_.second;
24774 Объявляет — size_t dataSize;
24775 Объявляет — Result result;
24776 Тело цикла — do
24778   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetEncodedVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkVideoEncodeSessionParametersGetInfoKHR *>( &videoSessionParametersInfo ), reinterpret_cast<VkVideoEncodeSessionParametersFeedbackInfoKHR *>( &feedbackInfo ), &dataSize, nullptr ) )
24784   Если ( ( result == Result::eSuccess ) && dataSize )
24786     Вызывает data.resize( dataSize )
24787     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetEncodedVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkVideoEncodeSessionParametersGetInfoKHR *>( &videoSessionParametersInfo ), reinterpret_cast<VkVideoEncodeSessionParametersFeedbackInfoKHR *>( &feedbackInfo ), &dataSize, reinterpret_cast<void *>( data.data() ) ) )
24776 Условие продолжения — ( result == Result::eIncomplete )
24795 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getEncodedVideoSessionParametersKHR" )
24797 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954362"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24804 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<StructureChain<X,Y,Z...>,std::vector<uint8_t>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR(const VideoEncodeSessionParametersGetInfoKHR & videoSessionParametersInfo) const
```

AST · строки 24804–24836

```
24806 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetEncodedVideoSessionParametersKHR && "Function <vkGetEncodedVideoSessionParametersKHR> requires <VK_KHR_video_encode_queue>" )
24809 Объявляет — std::pair<StructureChain<X, Y, Z...>, std::vector<uint8_t>> data_;
24810 Объявляет — VideoEncodeSessionParametersFeedbackInfoKHR & feedbackInfo = data_.first.template get<VideoEncodeSessionParametersFeedbackInfoKHR>();
24811 Объявляет — std::vector<uint8_t> & data = data_.second;
24812 Объявляет — size_t dataSize;
24813 Объявляет — Result result;
24814 Тело цикла — do
24816   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetEncodedVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkVideoEncodeSessionParametersGetInfoKHR *>( &videoSessionParametersInfo ), reinterpret_cast<VkVideoEncodeSessionParametersFeedbackInfoKHR *>( &feedbackInfo ), &dataSize, nullptr ) )
24822   Если ( ( result == Result::eSuccess ) && dataSize )
24824     Вызывает data.resize( dataSize )
24825     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetEncodedVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkVideoEncodeSessionParametersGetInfoKHR *>( &videoSessionParametersInfo ), reinterpret_cast<VkVideoEncodeSessionParametersFeedbackInfoKHR *>( &feedbackInfo ), &dataSize, reinterpret_cast<void *>( data.data() ) ) )
24814 Условие продолжения — ( result == Result::eIncomplete )
24833 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getEncodedVideoSessionParametersKHR" )
24835 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954363"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::encodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24839 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::encodeVideoKHR(const VideoEncodeInfoKHR & encodeInfo) const
```

Границы Ctags · строки 24839–24844

```
24841 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEncodeVideoKHR && "Function <vkCmdEncodeVideoKHR> requires <VK_KHR_video_encode_queue>" )
24843 Вызывает getDispatcher()->vkCmdEncodeVideoKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkVideoEncodeInfoKHR *>( &encodeInfo ) )
```

<a id="sym-1954364"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24851 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<CudaModuleNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaModuleNV(CudaModuleCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 24851–24863

```
24854 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateCudaModuleNV && "Function <vkCreateCudaModuleNV> requires <VK_NV_cuda_kernel_launch>" )
24856 Объявляет — VULKAN_HPP_NAMESPACE::CudaModuleNV module;
24857 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateCudaModuleNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCudaModuleCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkCudaModuleNV *>( &module ) ) );
24861 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createCudaModuleNV" )
24862 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, CudaModuleNV( *this, *reinterpret_cast<VkCudaModuleNV *>( &module ), allocator ) )
```

<a id="sym-1954365"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24866 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getCache() const
```

Границы Ctags · строки 24866–24891

```
24868 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetCudaModuleCacheNV && "Function <vkGetCudaModuleCacheNV> requires <VK_NV_cuda_kernel_launch>" )
24870 Объявляет — std::vector<uint8_t> cacheData;
24871 Объявляет — size_t cacheSize;
24872 Объявляет — Result result;
24873 Тело цикла — do
24875   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetCudaModuleCacheNV( static_cast<VkDevice>( m_device ), static_cast<VkCudaModuleNV>( m_cudaModuleNV ), &cacheSize, nullptr ) )
24877   Если ( ( result == Result::eSuccess ) && cacheSize )
24879     Вызывает cacheData.resize( cacheSize )
24880     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetCudaModuleCacheNV( static_cast<VkDevice>( m_device ), static_cast<VkCudaModuleNV>( m_cudaModuleNV ), &cacheSize, reinterpret_cast<void *>( cacheData.data() ) ) )
24873 Условие продолжения — ( result == Result::eIncomplete )
24884 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CudaModuleNV::getCache" )
24885 Вызывает VULKAN_HPP_ASSERT( cacheSize <= cacheData.size() )
24886 Если ( cacheSize < cacheData.size() )
24888   Вызывает cacheData.resize( cacheSize )
24890 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( cacheData ) )
```

<a id="sym-1954366"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24895 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<CudaFunctionNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaFunctionNV(CudaFunctionCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 24895–24908

```
24898 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateCudaFunctionNV && "Function <vkCreateCudaFunctionNV> requires <VK_NV_cuda_kernel_launch>" )
24900 Объявляет — VULKAN_HPP_NAMESPACE::CudaFunctionNV function;
24901 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateCudaFunctionNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCudaFunctionCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkCudaFunctionNV *>( &function ) ) );
24905 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createCudaFunctionNV" )
24906 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, CudaFunctionNV( *this, *reinterpret_cast<VkCudaFunctionNV *>( &function ), allocator ) )
```

<a id="sym-1954367"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cudaLaunchKernelNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24911 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cudaLaunchKernelNV(const CudaLaunchInfoNV & launchInfo) const
```

Границы Ctags · строки 24911–24916

```
24913 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCudaLaunchKernelNV && "Function <vkCmdCudaLaunchKernelNV> requires <VK_NV_cuda_kernel_launch>" )
24915 Вызывает getDispatcher()->vkCmdCudaLaunchKernelNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCudaLaunchInfoNV *>( &launchInfo ) )
```

<a id="sym-1954368"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchTileQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24922 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchTileQCOM(const DispatchTileInfoQCOM & dispatchTileInfo) const
```

Границы Ctags · строки 24922–24928

```
24924 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchTileQCOM && "Function <vkCmdDispatchTileQCOM> requires <VK_QCOM_tile_shading>" )
24926 Вызывает getDispatcher()->vkCmdDispatchTileQCOM( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDispatchTileInfoQCOM *>( &dispatchTileInfo ) )
```

<a id="sym-1954369"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24932 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM(const PerTileBeginInfoQCOM & perTileBeginInfo) const
```

Границы Ctags · строки 24932–24938

```
24934 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginPerTileExecutionQCOM && "Function <vkCmdBeginPerTileExecutionQCOM> requires <VK_QCOM_tile_shading>" )
24936 Вызывает getDispatcher()->vkCmdBeginPerTileExecutionQCOM( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPerTileBeginInfoQCOM *>( &perTileBeginInfo ) )
```

<a id="sym-1954370"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24942 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM(const PerTileEndInfoQCOM & perTileEndInfo) const
```

Границы Ctags · строки 24942–24948

```
24944 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndPerTileExecutionQCOM && "Function <vkCmdEndPerTileExecutionQCOM> requires <VK_QCOM_tile_shading>" )
24946 Вызывает getDispatcher()->vkCmdEndPerTileExecutionQCOM( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPerTileEndInfoQCOM *>( &perTileEndInfo ) )
```

<a id="sym-1954371"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::exportMetalObjectsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24954 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::exportMetalObjectsEXT(ExportMetalObjectsInfoEXT & metalObjectsInfo) const
```

Границы Ctags · строки 24954–24959

```
24956 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkExportMetalObjectsEXT && "Function <vkExportMetalObjectsEXT> requires <VK_EXT_metal_objects>" )
24958 Вызывает getDispatcher()->vkExportMetalObjectsEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<VkExportMetalObjectsInfoEXT *>( &metalObjectsInfo ) )
```

<a id="sym-1954372"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24965 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2KHR(VULKAN_HPP_NAMESPACE::Event event,const DependencyInfo & dependencyInfo) const
```

Границы Ctags · строки 24965–24971

```
24967 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetEvent2KHR && "Function <vkCmdSetEvent2KHR> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
24969 Вызывает getDispatcher()->vkCmdSetEvent2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkEvent>( event ), reinterpret_cast<const VkDependencyInfo *>( &dependencyInfo ) )
```

<a id="sym-1954373"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetEvent2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24974 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetEvent2KHR(VULKAN_HPP_NAMESPACE::Event event,PipelineStageFlags2 stageMask) const
```

Границы Ctags · строки 24974–24980

```
24976 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResetEvent2KHR && "Function <vkCmdResetEvent2KHR> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
24978 Вызывает getDispatcher()->vkCmdResetEvent2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkEvent>( event ), static_cast<VkPipelineStageFlags2>( stageMask ) )
```

<a id="sym-1954374"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 24983 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2KHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::Event> const & events,ArrayProxy<const DependencyInfo> const & dependencyInfos) const
```

AST · строки 24983–25000

```
24986 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWaitEvents2KHR && "Function <vkCmdWaitEvents2KHR> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
24987 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
24988   Вызывает VULKAN_HPP_ASSERT( events.size() == dependencyInfos.size() )
24989   Ветка препроцессора — # else
24990     Если ( events.size() != dependencyInfos.size() )
24992       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::waitEvents2KHR: events.size() != dependencyInfos.size()" );
24996 Вызывает getDispatcher()->vkCmdWaitEvents2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), events.size(), reinterpret_cast<const VkEvent *>( events.data() ), reinterpret_cast<const VkDependencyInfo *>( dependencyInfos.data() ) )
```

<a id="sym-1954375"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25003 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2KHR(const DependencyInfo & dependencyInfo) const
```

Границы Ctags · строки 25003–25010

```
25005 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPipelineBarrier2KHR && "Function <vkCmdPipelineBarrier2KHR> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
25008 Вызывает getDispatcher()->vkCmdPipelineBarrier2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDependencyInfo *>( &dependencyInfo ) )
```

<a id="sym-1954376"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25014 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2KHR(PipelineStageFlags2 stage,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

AST · строки 25014–25021

```
25016 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteTimestamp2KHR && "Function <vkCmdWriteTimestamp2KHR> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
25019 Вызывает getDispatcher()->vkCmdWriteTimestamp2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineStageFlags2>( stage ), static_cast<VkQueryPool>( queryPool ), query )
```

<a id="sym-1954377"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::submit2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25024 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::submit2KHR(ArrayProxy<const SubmitInfo2> const & submits,VULKAN_HPP_NAMESPACE::Fence fence) const
```

AST · строки 25024–25034

```
25027 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueSubmit2KHR && "Function <vkQueueSubmit2KHR> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
25029 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueueSubmit2KHR( static_cast<VkQueue>( m_queue ), submits.size(), reinterpret_cast<const VkSubmitInfo2 *>( submits.data() ), static_cast<VkFence>( fence ) ) );
25031 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::submit2KHR" )
25033 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954378"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25040 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getSizeEXT() const
```

Границы Ctags · строки 25040–25050

```
25042 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutSizeEXT && "Function <vkGetDescriptorSetLayoutSizeEXT> requires <VK_EXT_descriptor_buffer>" )
25044 Объявляет — DeviceSize layoutSizeInBytes;
25045 Вызывает getDispatcher()->vkGetDescriptorSetLayoutSizeEXT( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorSetLayout>( m_descriptorSetLayout ), reinterpret_cast<VkDeviceSize *>( &layoutSizeInBytes ) )
25049 Возвращает layoutSizeInBytes
```

<a id="sym-1954379"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getBindingOffsetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25054 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getBindingOffsetEXT(uint32_t binding) const
```

Границы Ctags · строки 25054–25064

```
25056 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutBindingOffsetEXT && "Function <vkGetDescriptorSetLayoutBindingOffsetEXT> requires <VK_EXT_descriptor_buffer>" )
25059 Объявляет — DeviceSize offset;
25060 Вызывает getDispatcher()->vkGetDescriptorSetLayoutBindingOffsetEXT( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorSetLayout>( m_descriptorSetLayout ), binding, reinterpret_cast<VkDeviceSize *>( &offset ) )
25063 Возвращает offset
```

<a id="sym-1954380"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25068 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT(const DescriptorGetInfoEXT & descriptorInfo,size_t dataSize,void * pDescriptor) const
```

AST · строки 25068–25074

```
25070 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorEXT && "Function <vkGetDescriptorEXT> requires <VK_EXT_descriptor_buffer>" )
25072 Вызывает getDispatcher()->vkGetDescriptorEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorGetInfoEXT *>( &descriptorInfo ), dataSize, pDescriptor )
```

<a id="sym-1954381"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25078 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DescriptorType VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT(const DescriptorGetInfoEXT & descriptorInfo) const
```

AST · строки 25078–25089

```
25080 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorEXT && "Function <vkGetDescriptorEXT> requires <VK_EXT_descriptor_buffer>" )
25082 Объявляет — DescriptorType descriptor;
25083 Вызывает getDispatcher()->vkGetDescriptorEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorGetInfoEXT *>( &descriptorInfo ), sizeof( DescriptorType ), reinterpret_cast<void *>( &descriptor ) )
25088 Возвращает descriptor
```

<a id="sym-1954382"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25094 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT(ArrayProxy<const DescriptorBufferBindingInfoEXT> const & bindingInfos) const
```

AST · строки 25094–25101

```
25096 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindDescriptorBuffersEXT && "Function <vkCmdBindDescriptorBuffersEXT> requires <VK_EXT_descriptor_buffer>" )
25098 Вызывает getDispatcher()->vkCmdBindDescriptorBuffersEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), bindingInfos.size(), reinterpret_cast<const VkDescriptorBufferBindingInfoEXT *>( bindingInfos.data() ) )
```

<a id="sym-1954383"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25105 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t firstSet,ArrayProxy<const uint32_t> const & bufferIndices,ArrayProxy<const DeviceSize> const & offsets) const
```

AST · строки 25105–25129

```
25111 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDescriptorBufferOffsetsEXT && "Function <vkCmdSetDescriptorBufferOffsetsEXT> requires <VK_EXT_descriptor_buffer>" )
25113 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
25114   Вызывает VULKAN_HPP_ASSERT( bufferIndices.size() == offsets.size() )
25115   Ветка препроцессора — # else
25116     Если ( bufferIndices.size() != offsets.size() )
25118       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::setDescriptorBufferOffsetsEXT: bufferIndices.size() != offsets.size()" );
25122 Вызывает getDispatcher()->vkCmdSetDescriptorBufferOffsetsEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipelineLayout>( layout ), firstSet, bufferIndices.size(), bufferIndices.data(), reinterpret_cast<const VkDeviceSize *>( offsets.data() ) )
```

<a id="sym-1954384"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25133 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplersEXT(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set) const
```

AST · строки 25133–25142

```
25137 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindDescriptorBufferEmbeddedSamplersEXT && "Function <vkCmdBindDescriptorBufferEmbeddedSamplersEXT> requires <VK_EXT_descriptor_buffer>" )
25140 Вызывает getDispatcher()->vkCmdBindDescriptorBufferEmbeddedSamplersEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipelineLayout>( layout ), set )
```

<a id="sym-1954385"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25148 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureDescriptorDataEXT(const BufferCaptureDescriptorDataInfoEXT & info) const
```

AST · строки 25148–25159

```
25150 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferOpaqueCaptureDescriptorDataEXT && "Function <vkGetBufferOpaqueCaptureDescriptorDataEXT> requires <VK_EXT_descriptor_buffer>" )
25153 Объявляет — DataType data;
25154 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetBufferOpaqueCaptureDescriptorDataEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferCaptureDescriptorDataInfoEXT *>( &info ), &data ) );
25156 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getBufferOpaqueCaptureDescriptorDataEXT" )
25158 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954386"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25165 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDescriptorDataEXT(const ImageCaptureDescriptorDataInfoEXT & info) const
```

AST · строки 25165–25176

```
25167 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageOpaqueCaptureDescriptorDataEXT && "Function <vkGetImageOpaqueCaptureDescriptorDataEXT> requires <VK_EXT_descriptor_buffer>" )
25170 Объявляет — DataType data;
25171 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetImageOpaqueCaptureDescriptorDataEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageCaptureDescriptorDataInfoEXT *>( &info ), &data ) );
25173 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getImageOpaqueCaptureDescriptorDataEXT" )
25175 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954387"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25182 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewOpaqueCaptureDescriptorDataEXT(const ImageViewCaptureDescriptorDataInfoEXT & info) const
```

AST · строки 25182–25193

```
25184 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageViewOpaqueCaptureDescriptorDataEXT && "Function <vkGetImageViewOpaqueCaptureDescriptorDataEXT> requires <VK_EXT_descriptor_buffer>" )
25187 Объявляет — DataType data;
25188 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetImageViewOpaqueCaptureDescriptorDataEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageViewCaptureDescriptorDataInfoEXT *>( &info ), &data ) );
25190 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getImageViewOpaqueCaptureDescriptorDataEXT" )
25192 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954388"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSamplerOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25199 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSamplerOpaqueCaptureDescriptorDataEXT(const SamplerCaptureDescriptorDataInfoEXT & info) const
```

AST · строки 25199–25210

```
25201 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSamplerOpaqueCaptureDescriptorDataEXT && "Function <vkGetSamplerOpaqueCaptureDescriptorDataEXT> requires <VK_EXT_descriptor_buffer>" )
25204 Объявляет — DataType data;
25205 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSamplerOpaqueCaptureDescriptorDataEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSamplerCaptureDescriptorDataInfoEXT *>( &info ), &data ) );
25207 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getSamplerOpaqueCaptureDescriptorDataEXT" )
25209 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954389"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25216 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureOpaqueCaptureDescriptorDataEXT(const AccelerationStructureCaptureDescriptorDataInfoEXT & info) const
```

AST · строки 25216–25227

```
25218 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT && "Function <vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT> requires <VK_EXT_descriptor_buffer>" )
25221 Объявляет — DataType data;
25222 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAccelerationStructureCaptureDescriptorDataInfoEXT *>( &info ), &data ) );
25224 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getAccelerationStructureOpaqueCaptureDescriptorDataEXT" )
25226 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954390"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateEnumNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25233 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateEnumNV(FragmentShadingRateNV shadingRate,const FragmentShadingRateCombinerOpKHR combinerOps[2]) const
```

Границы Ctags · строки 25233–25242

```
25236 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetFragmentShadingRateEnumNV && "Function <vkCmdSetFragmentShadingRateEnumNV> requires <VK_NV_fragment_shading_rate_enums>" )
25239 Вызывает getDispatcher()->vkCmdSetFragmentShadingRateEnumNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkFragmentShadingRateNV>( shadingRate ), reinterpret_cast<const VkFragmentShadingRateCombinerOpKHR *>( combinerOps ) )
```

<a id="sym-1954391"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25247 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksEXT(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Границы Ctags · строки 25247–25252

```
25249 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMeshTasksEXT && "Function <vkCmdDrawMeshTasksEXT> requires <VK_EXT_mesh_shader>" )
25251 Вызывает getDispatcher()->vkCmdDrawMeshTasksEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1954392"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25256 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectEXT(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 25256–25265

```
25261 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMeshTasksIndirectEXT && "Function <vkCmdDrawMeshTasksIndirectEXT> requires <VK_EXT_mesh_shader>" )
25263 Вызывает getDispatcher()->vkCmdDrawMeshTasksIndirectEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), drawCount, stride )
```

<a id="sym-1954393"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25269 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountEXT(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 25269–25285

```
25276 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMeshTasksIndirectCountEXT && "Function <vkCmdDrawMeshTasksIndirectCountEXT> requires <VK_EXT_mesh_shader>" )
25278 Вызывает getDispatcher()->vkCmdDrawMeshTasksIndirectCountEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1954394"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25290 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2KHR(const CopyBufferInfo2 & copyBufferInfo) const
```

Границы Ctags · строки 25290–25295

```
25292 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyBuffer2KHR && "Function <vkCmdCopyBuffer2KHR> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
25294 Вызывает getDispatcher()->vkCmdCopyBuffer2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyBufferInfo2 *>( &copyBufferInfo ) )
```

<a id="sym-1954395"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25298 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2KHR(const CopyImageInfo2 & copyImageInfo) const
```

Границы Ctags · строки 25298–25303

```
25300 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyImage2KHR && "Function <vkCmdCopyImage2KHR> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
25302 Вызывает getDispatcher()->vkCmdCopyImage2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyImageInfo2 *>( &copyImageInfo ) )
```

<a id="sym-1954396"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25306 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2KHR(const CopyBufferToImageInfo2 & copyBufferToImageInfo) const
```

Границы Ctags · строки 25306–25313

```
25308 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyBufferToImage2KHR && "Function <vkCmdCopyBufferToImage2KHR> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
25311 Вызывает getDispatcher()->vkCmdCopyBufferToImage2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyBufferToImageInfo2 *>( &copyBufferToImageInfo ) )
```

<a id="sym-1954397"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25316 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR(const CopyImageToBufferInfo2 & copyImageToBufferInfo) const
```

Границы Ctags · строки 25316–25323

```
25318 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyImageToBuffer2KHR && "Function <vkCmdCopyImageToBuffer2KHR> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
25321 Вызывает getDispatcher()->vkCmdCopyImageToBuffer2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyImageToBufferInfo2 *>( &copyImageToBufferInfo ) )
```

<a id="sym-1954398"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25326 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2KHR(const BlitImageInfo2 & blitImageInfo) const
```

Границы Ctags · строки 25326–25331

```
25328 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBlitImage2KHR && "Function <vkCmdBlitImage2KHR> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
25330 Вызывает getDispatcher()->vkCmdBlitImage2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBlitImageInfo2 *>( &blitImageInfo ) )
```

<a id="sym-1954399"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25334 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2KHR(const ResolveImageInfo2 & resolveImageInfo) const
```

Границы Ctags · строки 25334–25340

```
25336 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResolveImage2KHR && "Function <vkCmdResolveImage2KHR> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
25338 Вызывает getDispatcher()->vkCmdResolveImage2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkResolveImageInfo2 *>( &resolveImageInfo ) )
```

<a id="sym-1954400"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFaultInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25344 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFaultInfoEXT(DeviceFaultCountsEXT * pFaultCounts,DeviceFaultInfoEXT * pFaultInfo) const
```

AST · строки 25344–25351

```
25347 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceFaultInfoEXT && "Function <vkGetDeviceFaultInfoEXT> requires <VK_EXT_device_fault>" )
25348 Возвращает static_cast<Result>( getDispatcher()->vkGetDeviceFaultInfoEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<VkDeviceFaultCountsEXT *>( pFaultCounts ), reinterpret_cast<VkDeviceFaultInfoEXT *>( pFaultInfo ) ) )
```

<a id="sym-1954401"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::acquireWinrtNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25356 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::acquireWinrtNV() const
```

AST · строки 25356–25365

```
25358 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAcquireWinrtDisplayNV && "Function <vkAcquireWinrtDisplayNV> requires <VK_NV_acquire_winrt_display>" )
25360 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAcquireWinrtDisplayNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ) ) );
25362 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DisplayKHR::acquireWinrtNV" )
25364 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954402"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWinrtDisplayNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25369 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DisplayKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWinrtDisplayNV(uint32_t deviceRelativeId) const
```

AST · строки 25369–25378

```
25371 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetWinrtDisplayNV && "Function <vkGetWinrtDisplayNV> requires <VK_NV_acquire_winrt_display>" )
25373 Объявляет — VULKAN_HPP_NAMESPACE::DisplayKHR display;
25374 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetWinrtDisplayNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), deviceRelativeId, reinterpret_cast<VkDisplayKHR *>( &display ) ) );
25376 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getWinrtDisplayNV" )
25377 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DisplayKHR( *this, *reinterpret_cast<VkDisplayKHR *>( &display ) ) )
```

<a id="sym-1954403"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDirectFBSurfaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25386 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createDirectFBSurfaceEXT(DirectFBSurfaceCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 25386–25398

```
25389 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDirectFBSurfaceEXT && "Function <vkCreateDirectFBSurfaceEXT> requires <VK_EXT_directfb_surface>" )
25391 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
25392 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDirectFBSurfaceEXT( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkDirectFBSurfaceCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
25396 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createDirectFBSurfaceEXT" )
25397 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954404"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDirectFBPresentationSupportEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25402 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDirectFBPresentationSupportEXT(uint32_t queueFamilyIndex,IDirectFB & dfb) const
```

AST · строки 25402–25412

```
25405 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceDirectFBPresentationSupportEXT && "Function <vkGetPhysicalDeviceDirectFBPresentationSupportEXT> requires <VK_EXT_directfb_surface>" )
25408 Объявляет — VkBool32 result = getDispatcher()->vkGetPhysicalDeviceDirectFBPresentationSupportEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &dfb );
25411 Возвращает static_cast<Bool32>( result )
```

<a id="sym-1954405"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setVertexInputEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25419 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setVertexInputEXT(ArrayProxy<const VertexInputBindingDescription2EXT> const & vertexBindingDescriptions,ArrayProxy<const VertexInputAttributeDescription2EXT> const & vertexAttributeDescriptions) const
```

AST · строки 25419–25430

```
25422 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetVertexInputEXT && "Function <vkCmdSetVertexInputEXT> requires <VK_EXT_shader_object> or <VK_EXT_vertex_input_dynamic_state>" )
25425 Вызывает getDispatcher()->vkCmdSetVertexInputEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), vertexBindingDescriptions.size(), reinterpret_cast<const VkVertexInputBindingDescription2EXT *>( vertexBindingDescriptions.data() ), vertexAttributeDescriptions.size(), reinterpret_cast<const VkVertexInputAttributeDescription2EXT *>( vertexAttributeDescriptions.data() ) )
```

<a id="sym-1954406"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandleFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25438 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<zx_handle_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandleFUCHSIA(const MemoryGetZirconHandleInfoFUCHSIA & getZirconHandleInfo) const
```

AST · строки 25438–25448

```
25440 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryZirconHandleFUCHSIA && "Function <vkGetMemoryZirconHandleFUCHSIA> requires <VK_FUCHSIA_external_memory>" )
25442 Объявляет — zx_handle_t zirconHandle;
25443 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryZirconHandleFUCHSIA( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetZirconHandleInfoFUCHSIA *>( &getZirconHandleInfo ), &zirconHandle ) );
25445 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryZirconHandleFUCHSIA" )
25447 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( zirconHandle ) )
```

<a id="sym-1954407"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandlePropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25453 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MemoryZirconHandlePropertiesFUCHSIA>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandlePropertiesFUCHSIA(ExternalMemoryHandleTypeFlagBits handleType,zx_handle_t zirconHandle) const
```

AST · строки 25453–25467

```
25455 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryZirconHandlePropertiesFUCHSIA && "Function <vkGetMemoryZirconHandlePropertiesFUCHSIA> requires <VK_FUCHSIA_external_memory>" )
25458 Объявляет — MemoryZirconHandlePropertiesFUCHSIA memoryZirconHandleProperties;
25459 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryZirconHandlePropertiesFUCHSIA( static_cast<VkDevice>( m_device ), static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), zirconHandle, reinterpret_cast<VkMemoryZirconHandlePropertiesFUCHSIA *>( &memoryZirconHandleProperties ) ) );
25464 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryZirconHandlePropertiesFUCHSIA" )
25466 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( memoryZirconHandleProperties ) )
```

<a id="sym-1954408"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreZirconHandleFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25476 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreZirconHandleFUCHSIA(const ImportSemaphoreZirconHandleInfoFUCHSIA & importSemaphoreZirconHandleInfo) const
```

AST · строки 25476–25486

```
25478 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkImportSemaphoreZirconHandleFUCHSIA && "Function <vkImportSemaphoreZirconHandleFUCHSIA> requires <VK_FUCHSIA_external_semaphore>" )
25481 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkImportSemaphoreZirconHandleFUCHSIA( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImportSemaphoreZirconHandleInfoFUCHSIA *>( &importSemaphoreZirconHandleInfo ) ) );
25483 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::importSemaphoreZirconHandleFUCHSIA" )
25485 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954409"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreZirconHandleFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25491 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<zx_handle_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreZirconHandleFUCHSIA(const SemaphoreGetZirconHandleInfoFUCHSIA & getZirconHandleInfo) const
```

AST · строки 25491–25502

```
25493 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSemaphoreZirconHandleFUCHSIA && "Function <vkGetSemaphoreZirconHandleFUCHSIA> requires <VK_FUCHSIA_external_semaphore>" )
25496 Объявляет — zx_handle_t zirconHandle;
25497 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSemaphoreZirconHandleFUCHSIA( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreGetZirconHandleInfoFUCHSIA *>( &getZirconHandleInfo ), &zirconHandle ) );
25499 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getSemaphoreZirconHandleFUCHSIA" )
25501 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( zirconHandle ) )
```

<a id="sym-1954410"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25511 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<BufferCollectionFUCHSIA>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferCollectionFUCHSIA(BufferCollectionCreateInfoFUCHSIA const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 25511–25526

```
25514 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateBufferCollectionFUCHSIA && "Function <vkCreateBufferCollectionFUCHSIA> requires <VK_FUCHSIA_buffer_collection>" )
25517 Объявляет — VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA collection;
25518 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateBufferCollectionFUCHSIA( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferCollectionCreateInfoFUCHSIA *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkBufferCollectionFUCHSIA *>( &collection ) ) );
25523 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createBufferCollectionFUCHSIA" )
25524 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, BufferCollectionFUCHSIA( *this, *reinterpret_cast<VkBufferCollectionFUCHSIA *>( &collection ), allocator ) )
```

<a id="sym-1954411"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setImageConstraints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25531 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setImageConstraints(const ImageConstraintsInfoFUCHSIA & imageConstraintsInfo) const
```

AST · строки 25531–25543

```
25533 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetBufferCollectionImageConstraintsFUCHSIA && "Function <vkSetBufferCollectionImageConstraintsFUCHSIA> requires <VK_FUCHSIA_buffer_collection>" )
25536 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetBufferCollectionImageConstraintsFUCHSIA( static_cast<VkDevice>( m_device ), static_cast<VkBufferCollectionFUCHSIA>( m_bufferCollectionFUCHSIA ), reinterpret_cast<const VkImageConstraintsInfoFUCHSIA *>( &imageConstraintsInfo ) ) );
25540 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::BufferCollectionFUCHSIA::setImageConstraints" )
25542 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954412"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setBufferConstraints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25548 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setBufferConstraints(const BufferConstraintsInfoFUCHSIA & bufferConstraintsInfo) const
```

AST · строки 25548–25560

```
25550 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetBufferCollectionBufferConstraintsFUCHSIA && "Function <vkSetBufferCollectionBufferConstraintsFUCHSIA> requires <VK_FUCHSIA_buffer_collection>" )
25553 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetBufferCollectionBufferConstraintsFUCHSIA( static_cast<VkDevice>( m_device ), static_cast<VkBufferCollectionFUCHSIA>( m_bufferCollectionFUCHSIA ), reinterpret_cast<const VkBufferConstraintsInfoFUCHSIA *>( &bufferConstraintsInfo ) ) );
25557 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::BufferCollectionFUCHSIA::setBufferConstraints" )
25559 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954413"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25564 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<BufferCollectionPropertiesFUCHSIA>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getProperties() const
```

Границы Ctags · строки 25564–25577

```
25566 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferCollectionPropertiesFUCHSIA && "Function <vkGetBufferCollectionPropertiesFUCHSIA> requires <VK_FUCHSIA_buffer_collection>" )
25569 Объявляет — BufferCollectionPropertiesFUCHSIA properties;
25570 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetBufferCollectionPropertiesFUCHSIA( static_cast<VkDevice>( m_device ), static_cast<VkBufferCollectionFUCHSIA>( m_bufferCollectionFUCHSIA ), reinterpret_cast<VkBufferCollectionPropertiesFUCHSIA *>( &properties ) ) );
25574 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::BufferCollectionFUCHSIA::getProperties" )
25576 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954414"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getSubpassShadingMaxWorkgroupSizeHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25584 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Extent2D>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getSubpassShadingMaxWorkgroupSizeHUAWEI() const
```

Границы Ctags · строки 25584–25595

```
25586 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI && "Function <vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI> requires <VK_HUAWEI_subpass_shading>" )
25589 Объявляет — Extent2D maxWorkgroupSize;
25590 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI( static_cast<VkDevice>( m_device ), static_cast<VkRenderPass>( m_renderPass ), reinterpret_cast<VkExtent2D *>( &maxWorkgroupSize ) ) );
25592 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::RenderPass::getSubpassShadingMaxWorkgroupSizeHUAWEI" )
25594 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( maxWorkgroupSize ) )
```

<a id="sym-1954415"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::subpassShadingHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25598 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::subpassShadingHUAWEI() const
```

Границы Ctags · строки 25598–25603

```
25600 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSubpassShadingHUAWEI && "Function <vkCmdSubpassShadingHUAWEI> requires <VK_HUAWEI_subpass_shading>" )
25602 Вызывает getDispatcher()->vkCmdSubpassShadingHUAWEI( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1954416"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindInvocationMaskHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25609 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindInvocationMaskHUAWEI(VULKAN_HPP_NAMESPACE::ImageView imageView,ImageLayout imageLayout) const
```

Границы Ctags · строки 25609–25616

```
25612 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindInvocationMaskHUAWEI && "Function <vkCmdBindInvocationMaskHUAWEI> requires <VK_HUAWEI_invocation_mask>" )
25614 Вызывает getDispatcher()->vkCmdBindInvocationMaskHUAWEI( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImageView>( imageView ), static_cast<VkImageLayout>( imageLayout ) )
```

<a id="sym-1954417"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryRemoteAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25622 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<RemoteAddressNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryRemoteAddressNV(const MemoryGetRemoteAddressInfoNV & memoryGetRemoteAddressInfo) const
```

AST · строки 25622–25634

```
25624 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryRemoteAddressNV && "Function <vkGetMemoryRemoteAddressNV> requires <VK_NV_external_memory_rdma>" )
25626 Объявляет — RemoteAddressNV address;
25627 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryRemoteAddressNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetRemoteAddressInfoNV *>( &memoryGetRemoteAddressInfo ), reinterpret_cast<VkRemoteAddressNV *>( &address ) ) );
25631 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryRemoteAddressNV" )
25633 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( address ) )
```

<a id="sym-1954418"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelinePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25640 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<BaseOutStructure>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelinePropertiesEXT(const PipelineInfoEXT & pipelineInfo) const
```

AST · строки 25640–25651

```
25642 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelinePropertiesEXT && "Function <vkGetPipelinePropertiesEXT> requires <VK_EXT_pipeline_properties>" )
25644 Объявляет — BaseOutStructure pipelineProperties;
25645 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPipelinePropertiesEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineInfoEXT *>( &pipelineInfo ), reinterpret_cast<VkBaseOutStructure *>( &pipelineProperties ) ) );
25648 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPipelinePropertiesEXT" )
25650 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelineProperties ) )
```

<a id="sym-1954419"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPatchControlPointsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25657 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPatchControlPointsEXT(uint32_t patchControlPoints) const
```

Границы Ctags · строки 25657–25663

```
25659 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPatchControlPointsEXT && "Function <vkCmdSetPatchControlPointsEXT> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object>" )
25662 Вызывает getDispatcher()->vkCmdSetPatchControlPointsEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), patchControlPoints )
```

<a id="sym-1954420"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25667 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnableEXT(Bool32 rasterizerDiscardEnable) const
```

Границы Ctags · строки 25667–25674

```
25669 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRasterizerDiscardEnableEXT && "Function <vkCmdSetRasterizerDiscardEnableEXT> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
25673 Вызывает getDispatcher()->vkCmdSetRasterizerDiscardEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( rasterizerDiscardEnable ) )
```

<a id="sym-1954421"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25677 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnableEXT(Bool32 depthBiasEnable) const
```

Границы Ctags · строки 25677–25683

```
25679 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBiasEnableEXT && "Function <vkCmdSetDepthBiasEnableEXT> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
25682 Вызывает getDispatcher()->vkCmdSetDepthBiasEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthBiasEnable ) )
```

<a id="sym-1954422"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25686 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEXT(LogicOp logicOp) const
```

Границы Ctags · строки 25686–25692

```
25688 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLogicOpEXT && "Function <vkCmdSetLogicOpEXT> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object>" )
25691 Вызывает getDispatcher()->vkCmdSetLogicOpEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkLogicOp>( logicOp ) )
```

<a id="sym-1954423"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25696 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnableEXT(Bool32 primitiveRestartEnable) const
```

Границы Ctags · строки 25696–25703

```
25698 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPrimitiveRestartEnableEXT && "Function <vkCmdSetPrimitiveRestartEnableEXT> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
25702 Вызывает getDispatcher()->vkCmdSetPrimitiveRestartEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( primitiveRestartEnable ) )
```

<a id="sym-1954424"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createScreenSurfaceQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25710 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createScreenSurfaceQNX(ScreenSurfaceCreateInfoQNX const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 25710–25722

```
25713 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateScreenSurfaceQNX && "Function <vkCreateScreenSurfaceQNX> requires <VK_QNX_screen_surface>" )
25715 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
25716 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateScreenSurfaceQNX( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkScreenSurfaceCreateInfoQNX *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
25720 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createScreenSurfaceQNX" )
25721 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954425"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getScreenPresentationSupportQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25726 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getScreenPresentationSupportQNX(uint32_t queueFamilyIndex,struct _screen_window & window) const
```

AST · строки 25726–25736

```
25729 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceScreenPresentationSupportQNX && "Function <vkGetPhysicalDeviceScreenPresentationSupportQNX> requires <VK_QNX_screen_surface>" )
25732 Объявляет — VkBool32 result = getDispatcher()->vkGetPhysicalDeviceScreenPresentationSupportQNX( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &window );
25735 Возвращает static_cast<Bool32>( result )
```

<a id="sym-1954426"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25742 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteEnableEXT(ArrayProxy<const Bool32> const & colorWriteEnables) const
```

Границы Ctags · строки 25742–25748

```
25744 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetColorWriteEnableEXT && "Function <vkCmdSetColorWriteEnableEXT> requires <VK_EXT_color_write_enable>" )
25746 Вызывает getDispatcher()->vkCmdSetColorWriteEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), colorWriteEnables.size(), reinterpret_cast<const VkBool32 *>( colorWriteEnables.data() ) )
```

<a id="sym-1954427"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirect2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25753 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirect2KHR(DeviceAddress indirectDeviceAddress) const
```

Границы Ctags · строки 25753–25758

```
25755 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdTraceRaysIndirect2KHR && "Function <vkCmdTraceRaysIndirect2KHR> requires <VK_KHR_ray_tracing_maintenance1>" )
25757 Вызывает getDispatcher()->vkCmdTraceRaysIndirect2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( indirectDeviceAddress ) )
```

<a id="sym-1954428"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25763 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiEXT(StridedArrayProxy<const MultiDrawInfoEXT> const & vertexInfo,uint32_t instanceCount,uint32_t firstInstance) const
```

AST · строки 25763–25775

```
25767 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMultiEXT && "Function <vkCmdDrawMultiEXT> requires <VK_EXT_multi_draw>" )
25769 Вызывает getDispatcher()->vkCmdDrawMultiEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), vertexInfo.size(), reinterpret_cast<const VkMultiDrawInfoEXT *>( vertexInfo.data() ), instanceCount, firstInstance, vertexInfo.stride() )
```

<a id="sym-1954429"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25778 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiIndexedEXT(StridedArrayProxy<const MultiDrawIndexedInfoEXT> const & indexInfo,uint32_t instanceCount,uint32_t firstInstance,Optional<const int32_t> vertexOffset) const
```

AST · строки 25778–25792

```
25783 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawMultiIndexedEXT && "Function <vkCmdDrawMultiIndexedEXT> requires <VK_EXT_multi_draw>" )
25785 Вызывает getDispatcher()->vkCmdDrawMultiIndexedEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), indexInfo.size(), reinterpret_cast<const VkMultiDrawIndexedInfoEXT *>( indexInfo.data() ), instanceCount, firstInstance, indexInfo.stride(), vertexOffset.get() )
```

<a id="sym-1954430"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25798 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MicromapEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createMicromapEXT(MicromapCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 25798–25810

```
25801 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateMicromapEXT && "Function <vkCreateMicromapEXT> requires <VK_EXT_opacity_micromap>" )
25803 Объявляет — VULKAN_HPP_NAMESPACE::MicromapEXT micromap;
25804 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateMicromapEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMicromapCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkMicromapEXT *>( &micromap ) ) );
25808 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createMicromapEXT" )
25809 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, MicromapEXT( *this, *reinterpret_cast<VkMicromapEXT *>( &micromap ), allocator ) )
```

<a id="sym-1954431"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildMicromapsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25813 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildMicromapsEXT(ArrayProxy<const MicromapBuildInfoEXT> const & infos) const
```

Границы Ctags · строки 25813–25819

```
25815 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBuildMicromapsEXT && "Function <vkCmdBuildMicromapsEXT> requires <VK_EXT_opacity_micromap>" )
25817 Вызывает getDispatcher()->vkCmdBuildMicromapsEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), infos.size(), reinterpret_cast<const VkMicromapBuildInfoEXT *>( infos.data() ) )
```

<a id="sym-1954432"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildMicromapsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25822 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildMicromapsEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,ArrayProxy<const MicromapBuildInfoEXT> const & infos) const
```

AST · строки 25822–25836

```
25825 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBuildMicromapsEXT && "Function <vkBuildMicromapsEXT> requires <VK_EXT_opacity_micromap>" )
25827 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBuildMicromapsEXT( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), infos.size(), reinterpret_cast<const VkMicromapBuildInfoEXT *>( infos.data() ) ) );
25831 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::buildMicromapsEXT", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
25835 Возвращает static_cast<Result>( result )
```

<a id="sym-1954433"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25839 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMicromapInfoEXT & info) const
```

AST · строки 25839–25852

```
25842 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyMicromapEXT && "Function <vkCopyMicromapEXT> requires <VK_EXT_opacity_micromap>" )
25844 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyMicromapEXT( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), reinterpret_cast<const VkCopyMicromapInfoEXT *>( &info ) ) );
25847 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyMicromapEXT", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
25851 Возвращает static_cast<Result>( result )
```

<a id="sym-1954434"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25855 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapToMemoryEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMicromapToMemoryInfoEXT & info) const
```

AST · строки 25855–25868

```
25858 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyMicromapToMemoryEXT && "Function <vkCopyMicromapToMemoryEXT> requires <VK_EXT_opacity_micromap>" )
25860 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyMicromapToMemoryEXT( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), reinterpret_cast<const VkCopyMicromapToMemoryInfoEXT *>( &info ) ) );
25863 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyMicromapToMemoryEXT", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
25867 Возвращает static_cast<Result>( result )
```

<a id="sym-1954435"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25871 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToMicromapEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMemoryToMicromapInfoEXT & info) const
```

AST · строки 25871–25884

```
25874 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCopyMemoryToMicromapEXT && "Function <vkCopyMemoryToMicromapEXT> requires <VK_EXT_opacity_micromap>" )
25876 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCopyMemoryToMicromapEXT( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( deferredOperation ), reinterpret_cast<const VkCopyMemoryToMicromapInfoEXT *>( &info ) ) );
25879 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::copyMemoryToMicromapEXT", { Result::eSuccess, Result::eOperationDeferredKHR, Result::eOperationNotDeferredKHR } )
25883 Возвращает static_cast<Result>( result )
```

<a id="sym-1954436"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25889 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertiesEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::MicromapEXT> const & micromaps,QueryType queryType,size_t dataSize,size_t stride) const
```

Границы Ctags · строки 25889–25906

```
25892 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWriteMicromapsPropertiesEXT && "Function <vkWriteMicromapsPropertiesEXT> requires <VK_EXT_opacity_micromap>" )
25894 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
25895 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
25896 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWriteMicromapsPropertiesEXT( static_cast<VkDevice>( m_device ), micromaps.size(), reinterpret_cast<const VkMicromapEXT *>( micromaps.data() ), static_cast<VkQueryType>( queryType ), data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ), stride ) );
25903 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::writeMicromapsPropertiesEXT" )
25905 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954437"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertyEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25912 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertyEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::MicromapEXT> const & micromaps,QueryType queryType,size_t stride) const
```

AST · строки 25912–25927

```
25914 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWriteMicromapsPropertiesEXT && "Function <vkWriteMicromapsPropertiesEXT> requires <VK_EXT_opacity_micromap>" )
25916 Объявляет — DataType data;
25917 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWriteMicromapsPropertiesEXT( static_cast<VkDevice>( m_device ), micromaps.size(), reinterpret_cast<const VkMicromapEXT *>( micromaps.data() ), static_cast<VkQueryType>( queryType ), sizeof( DataType ), reinterpret_cast<void *>( &data ), stride ) );
25924 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::writeMicromapsPropertyEXT" )
25926 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954438"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25930 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapEXT(const CopyMicromapInfoEXT & info) const
```

Границы Ctags · строки 25930–25935

```
25932 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMicromapEXT && "Function <vkCmdCopyMicromapEXT> requires <VK_EXT_opacity_micromap>" )
25934 Вызывает getDispatcher()->vkCmdCopyMicromapEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyMicromapInfoEXT *>( &info ) )
```

<a id="sym-1954439"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25939 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT(const CopyMicromapToMemoryInfoEXT & info) const
```

Границы Ctags · строки 25939–25945

```
25941 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMicromapToMemoryEXT && "Function <vkCmdCopyMicromapToMemoryEXT> requires <VK_EXT_opacity_micromap>" )
25943 Вызывает getDispatcher()->vkCmdCopyMicromapToMemoryEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyMicromapToMemoryInfoEXT *>( &info ) )
```

<a id="sym-1954440"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25949 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT(const CopyMemoryToMicromapInfoEXT & info) const
```

Границы Ctags · строки 25949–25955

```
25951 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMemoryToMicromapEXT && "Function <vkCmdCopyMemoryToMicromapEXT> requires <VK_EXT_opacity_micromap>" )
25953 Вызывает getDispatcher()->vkCmdCopyMemoryToMicromapEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyMemoryToMicromapInfoEXT *>( &info ) )
```

<a id="sym-1954441"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25959 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::MicromapEXT> const & micromaps,QueryType queryType,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery) const
```

AST · строки 25959–25973

```
25964 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteMicromapsPropertiesEXT && "Function <vkCmdWriteMicromapsPropertiesEXT> requires <VK_EXT_opacity_micromap>" )
25967 Вызывает getDispatcher()->vkCmdWriteMicromapsPropertiesEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), micromaps.size(), reinterpret_cast<const VkMicromapEXT *>( micromaps.data() ), static_cast<VkQueryType>( queryType ), static_cast<VkQueryPool>( queryPool ), firstQuery )
```

<a id="sym-1954442"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapCompatibilityEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25978 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE AccelerationStructureCompatibilityKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapCompatibilityEXT(const MicromapVersionInfoEXT & versionInfo) const
```

AST · строки 25978–25989

```
25980 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceMicromapCompatibilityEXT && "Function <vkGetDeviceMicromapCompatibilityEXT> requires <VK_EXT_opacity_micromap>" )
25983 Объявляет — AccelerationStructureCompatibilityKHR compatibility;
25984 Вызывает getDispatcher()->vkGetDeviceMicromapCompatibilityEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMicromapVersionInfoEXT *>( &versionInfo ), reinterpret_cast<VkAccelerationStructureCompatibilityKHR *>( &compatibility ) )
25988 Возвращает compatibility
```

<a id="sym-1954443"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapBuildSizesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 25993 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MicromapBuildSizesInfoEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapBuildSizesEXT(AccelerationStructureBuildTypeKHR buildType,const MicromapBuildInfoEXT & buildInfo) const
```

AST · строки 25993–26004

```
25995 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMicromapBuildSizesEXT && "Function <vkGetMicromapBuildSizesEXT> requires <VK_EXT_opacity_micromap>" )
25997 Объявляет — MicromapBuildSizesInfoEXT sizeInfo;
25998 Вызывает getDispatcher()->vkGetMicromapBuildSizesEXT( static_cast<VkDevice>( m_device ), static_cast<VkAccelerationStructureBuildTypeKHR>( buildType ), reinterpret_cast<const VkMicromapBuildInfoEXT *>( &buildInfo ), reinterpret_cast<VkMicromapBuildSizesInfoEXT *>( &sizeInfo ) )
26003 Возвращает sizeInfo
```

<a id="sym-1954444"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26009 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterHUAWEI(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Границы Ctags · строки 26009–26014

```
26011 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawClusterHUAWEI && "Function <vkCmdDrawClusterHUAWEI> requires <VK_HUAWEI_cluster_culling_shader>" )
26013 Вызывает getDispatcher()->vkCmdDrawClusterHUAWEI( static_cast<VkCommandBuffer>( m_commandBuffer ), groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1954445"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterIndirectHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26018 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterIndirectHUAWEI(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset) const
```

Границы Ctags · строки 26018–26025

```
26020 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawClusterIndirectHUAWEI && "Function <vkCmdDrawClusterIndirectHUAWEI> requires <VK_HUAWEI_cluster_culling_shader>" )
26023 Вызывает getDispatcher()->vkCmdDrawClusterIndirectHUAWEI( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ) )
```

<a id="sym-1954446"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::setPriorityEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26031 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::setPriorityEXT(float priority) const
```

Границы Ctags · строки 26031–26037

```
26033 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetDeviceMemoryPriorityEXT && "Function <vkSetDeviceMemoryPriorityEXT> requires <VK_EXT_pageable_device_local_memory>" )
26036 Вызывает getDispatcher()->vkSetDeviceMemoryPriorityEXT( static_cast<VkDevice>( m_device ), static_cast<VkDeviceMemory>( m_deviceMemory ), priority )
```

<a id="sym-1954447"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26044 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR(const DeviceBufferMemoryRequirements & info) const
```

AST · строки 26044–26055

```
26046 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceBufferMemoryRequirementsKHR && "Function <vkGetDeviceBufferMemoryRequirementsKHR> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
26049 Объявляет — MemoryRequirements2 memoryRequirements;
26050 Вызывает getDispatcher()->vkGetDeviceBufferMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceBufferMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26054 Возвращает memoryRequirements
```

<a id="sym-1954448"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26061 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR(const DeviceBufferMemoryRequirements & info) const
```

AST · строки 26061–26073

```
26063 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceBufferMemoryRequirementsKHR && "Function <vkGetDeviceBufferMemoryRequirementsKHR> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
26066 Объявляет — StructureChain<X, Y, Z...> structureChain;
26067 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
26068 Вызывает getDispatcher()->vkGetDeviceBufferMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceBufferMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26072 Возвращает structureChain
```

<a id="sym-1954449"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26078 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR(const DeviceImageMemoryRequirements & info) const
```

AST · строки 26078–26089

```
26080 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageMemoryRequirementsKHR && "Function <vkGetDeviceImageMemoryRequirementsKHR> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
26083 Объявляет — MemoryRequirements2 memoryRequirements;
26084 Вызывает getDispatcher()->vkGetDeviceImageMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26088 Возвращает memoryRequirements
```

<a id="sym-1954450"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26095 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR(const DeviceImageMemoryRequirements & info) const
```

AST · строки 26095–26107

```
26097 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageMemoryRequirementsKHR && "Function <vkGetDeviceImageMemoryRequirementsKHR> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
26100 Объявляет — StructureChain<X, Y, Z...> structureChain;
26101 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
26102 Вызывает getDispatcher()->vkGetDeviceImageMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26106 Возвращает structureChain
```

<a id="sym-1954451"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26112 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirementsKHR(const DeviceImageMemoryRequirements & info) const
```

AST · строки 26112–26133

```
26114 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageSparseMemoryRequirementsKHR && "Function <vkGetDeviceImageSparseMemoryRequirementsKHR> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
26117 Объявляет — std::vector<SparseImageMemoryRequirements2> sparseMemoryRequirements;
26118 Объявляет — uint32_t sparseMemoryRequirementCount;
26119 Вызывает getDispatcher()->vkGetDeviceImageSparseMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), &sparseMemoryRequirementCount, nullptr )
26121 Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
26122 Вызывает getDispatcher()->vkGetDeviceImageSparseMemoryRequirementsKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), &sparseMemoryRequirementCount, reinterpret_cast<VkSparseImageMemoryRequirements2 *>( sparseMemoryRequirements.data() ) )
26127 Вызывает VULKAN_HPP_ASSERT( sparseMemoryRequirementCount <= sparseMemoryRequirements.size() )
26128 Если ( sparseMemoryRequirementCount < sparseMemoryRequirements.size() )
26130   Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
26132 Возвращает sparseMemoryRequirements
```

<a id="sym-1954452"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutHostMappingInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26140 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DescriptorSetLayoutHostMappingInfoVALVE VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutHostMappingInfoVALVE(const DescriptorSetBindingReferenceVALVE & bindingReference) const
```

AST · строки 26140–26151

```
26142 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutHostMappingInfoVALVE && "Function <vkGetDescriptorSetLayoutHostMappingInfoVALVE> requires <VK_VALVE_descriptor_set_host_mapping>" )
26145 Объявляет — DescriptorSetLayoutHostMappingInfoVALVE hostMapping;
26146 Вызывает getDispatcher()->vkGetDescriptorSetLayoutHostMappingInfoVALVE( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetBindingReferenceVALVE *>( &bindingReference ), reinterpret_cast<VkDescriptorSetLayoutHostMappingInfoVALVE *>( &hostMapping ) )
26150 Возвращает hostMapping
```

<a id="sym-1954453"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getHostMappingVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26155 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE void * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getHostMappingVALVE() const
```

AST · строки 26155–26164

```
26157 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetHostMappingVALVE && "Function <vkGetDescriptorSetHostMappingVALVE> requires <VK_VALVE_descriptor_set_host_mapping>" )
26160 Объявляет — void * pData;
26161 Вызывает getDispatcher()->vkGetDescriptorSetHostMappingVALVE( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorSet>( m_descriptorSet ), &pData )
26163 Возвращает pData
```

<a id="sym-1954454"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26169 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectNV(DeviceAddress copyBufferAddress,uint32_t copyCount,uint32_t stride) const
```

Границы Ctags · строки 26169–26175

```
26171 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMemoryIndirectNV && "Function <vkCmdCopyMemoryIndirectNV> requires <VK_NV_copy_memory_indirect>" )
26173 Вызывает getDispatcher()->vkCmdCopyMemoryIndirectNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( copyBufferAddress ), copyCount, stride )
```

<a id="sym-1954455"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26180 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV(DeviceAddress copyBufferAddress,uint32_t stride,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageSubresourceLayers> const & imageSubresources) const
```

AST · строки 26180–26196

```
26186 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMemoryToImageIndirectNV && "Function <vkCmdCopyMemoryToImageIndirectNV> requires <VK_NV_copy_memory_indirect>" )
26189 Вызывает getDispatcher()->vkCmdCopyMemoryToImageIndirectNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( copyBufferAddress ), imageSubresources.size(), stride, static_cast<VkImage>( dstImage ), static_cast<VkImageLayout>( dstImageLayout ), reinterpret_cast<const VkImageSubresourceLayers *>( imageSubresources.data() ) )
```

<a id="sym-1954456"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26202 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryNV(ArrayProxy<const DecompressMemoryRegionNV> const & decompressMemoryRegions) const
```

AST · строки 26202–26209

```
26204 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDecompressMemoryNV && "Function <vkCmdDecompressMemoryNV> requires <VK_NV_memory_decompression>" )
26206 Вызывает getDispatcher()->vkCmdDecompressMemoryNV( static_cast<VkCommandBuffer>( m_commandBuffer ), decompressMemoryRegions.size(), reinterpret_cast<const VkDecompressMemoryRegionNV *>( decompressMemoryRegions.data() ) )
```

<a id="sym-1954457"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26213 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountNV(DeviceAddress indirectCommandsAddress,DeviceAddress indirectCommandsCountAddress,uint32_t stride) const
```

AST · строки 26213–26224

```
26217 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDecompressMemoryIndirectCountNV && "Function <vkCmdDecompressMemoryIndirectCountNV> requires <VK_NV_memory_decompression>" )
26220 Вызывает getDispatcher()->vkCmdDecompressMemoryIndirectCountNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDeviceAddress>( indirectCommandsAddress ), static_cast<VkDeviceAddress>( indirectCommandsCountAddress ), stride )
```

<a id="sym-1954458"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26231 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV(const ComputePipelineCreateInfo & createInfo) const
```

AST · строки 26231–26242

```
26233 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineIndirectMemoryRequirementsNV && "Function <vkGetPipelineIndirectMemoryRequirementsNV> requires <VK_NV_device_generated_commands_compute>" )
26236 Объявляет — MemoryRequirements2 memoryRequirements;
26237 Вызывает getDispatcher()->vkGetPipelineIndirectMemoryRequirementsNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkComputePipelineCreateInfo *>( &createInfo ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26241 Возвращает memoryRequirements
```

<a id="sym-1954459"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26248 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV(const ComputePipelineCreateInfo & createInfo) const
```

AST · строки 26248–26260

```
26250 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineIndirectMemoryRequirementsNV && "Function <vkGetPipelineIndirectMemoryRequirementsNV> requires <VK_NV_device_generated_commands_compute>" )
26253 Объявляет — StructureChain<X, Y, Z...> structureChain;
26254 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
26255 Вызывает getDispatcher()->vkGetPipelineIndirectMemoryRequirementsNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkComputePipelineCreateInfo *>( &createInfo ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26259 Возвращает structureChain
```

<a id="sym-1954460"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updatePipelineIndirectBufferNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26264 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updatePipelineIndirectBufferNV(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::Pipeline pipeline) const
```

Границы Ctags · строки 26264–26272

```
26267 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdUpdatePipelineIndirectBufferNV && "Function <vkCmdUpdatePipelineIndirectBufferNV> requires <VK_NV_device_generated_commands_compute>" )
26270 Вызывает getDispatcher()->vkCmdUpdatePipelineIndirectBufferNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipeline>( pipeline ) )
```

<a id="sym-1954461"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26277 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectAddressNV(const PipelineIndirectDeviceAddressInfoNV & info) const
```

AST · строки 26277–26286

```
26279 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineIndirectDeviceAddressNV && "Function <vkGetPipelineIndirectDeviceAddressNV> requires <VK_NV_device_generated_commands_compute>" )
26282 Объявляет — VkDeviceAddress result = getDispatcher()->vkGetPipelineIndirectDeviceAddressNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineIndirectDeviceAddressInfoNV *>( &info ) );
26285 Возвращает static_cast<DeviceAddress>( result )
```

<a id="sym-1954462"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26292 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS(const struct OH_NativeBuffer * buffer,NativeBufferPropertiesOHOS * pProperties) const
```

AST · строки 26292–26298

```
26295 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetNativeBufferPropertiesOHOS && "Function <vkGetNativeBufferPropertiesOHOS> requires <VK_OHOS_external_memory>" )
26296 Возвращает static_cast<Result>( getDispatcher()->vkGetNativeBufferPropertiesOHOS( static_cast<VkDevice>( m_device ), buffer, reinterpret_cast<VkNativeBufferPropertiesOHOS *>( pProperties ) ) )
```

<a id="sym-1954463"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26303 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<NativeBufferPropertiesOHOS>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS(const struct OH_NativeBuffer & buffer) const
```

AST · строки 26303–26313

```
26305 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetNativeBufferPropertiesOHOS && "Function <vkGetNativeBufferPropertiesOHOS> requires <VK_OHOS_external_memory>" )
26307 Объявляет — NativeBufferPropertiesOHOS properties;
26308 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetNativeBufferPropertiesOHOS( static_cast<VkDevice>( m_device ), &buffer, reinterpret_cast<VkNativeBufferPropertiesOHOS *>( &properties ) ) );
26310 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getNativeBufferPropertiesOHOS" )
26312 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954464"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26319 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS(const struct OH_NativeBuffer & buffer) const
```

AST · строки 26319–26330

```
26321 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetNativeBufferPropertiesOHOS && "Function <vkGetNativeBufferPropertiesOHOS> requires <VK_OHOS_external_memory>" )
26323 Объявляет — StructureChain<X, Y, Z...> structureChain;
26324 Объявляет — NativeBufferPropertiesOHOS & properties = structureChain.template get<NativeBufferPropertiesOHOS>();
26325 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetNativeBufferPropertiesOHOS( static_cast<VkDevice>( m_device ), &buffer, reinterpret_cast<VkNativeBufferPropertiesOHOS *>( &properties ) ) );
26327 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getNativeBufferPropertiesOHOS" )
26329 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954465"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryNativeBufferOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26334 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<struct OH_NativeBuffer * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryNativeBufferOHOS(const MemoryGetNativeBufferInfoOHOS & info) const
```

AST · строки 26334–26344

```
26336 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryNativeBufferOHOS && "Function <vkGetMemoryNativeBufferOHOS> requires <VK_OHOS_external_memory>" )
26338 Объявляет — struct OH_NativeBuffer * buffer;
26339 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryNativeBufferOHOS( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetNativeBufferInfoOHOS *>( &info ), &buffer ) );
26341 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryNativeBufferOHOS" )
26343 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( buffer ) )
```

<a id="sym-1954466"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26350 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampEnableEXT(Bool32 depthClampEnable) const
```

Границы Ctags · строки 26350–26356

```
26352 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthClampEnableEXT && "Function <vkCmdSetDepthClampEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26355 Вызывает getDispatcher()->vkCmdSetDepthClampEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthClampEnable ) )
```

<a id="sym-1954467"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPolygonModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26359 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPolygonModeEXT(PolygonMode polygonMode) const
```

Границы Ctags · строки 26359–26365

```
26361 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPolygonModeEXT && "Function <vkCmdSetPolygonModeEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26364 Вызывает getDispatcher()->vkCmdSetPolygonModeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPolygonMode>( polygonMode ) )
```

<a id="sym-1954468"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationSamplesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26369 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationSamplesEXT(SampleCountFlagBits rasterizationSamples) const
```

Границы Ctags · строки 26369–26376

```
26371 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRasterizationSamplesEXT && "Function <vkCmdSetRasterizationSamplesEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26374 Вызывает getDispatcher()->vkCmdSetRasterizationSamplesEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkSampleCountFlagBits>( rasterizationSamples ) )
```

<a id="sym-1954469"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26379 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleMaskEXT(SampleCountFlagBits samples,ArrayProxy<const SampleMask> const & sampleMask) const
```

AST · строки 26379–26396

```
26381 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetSampleMaskEXT && "Function <vkCmdSetSampleMaskEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26383 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
26384   Вызывает VULKAN_HPP_ASSERT( sampleMask.size() == ( static_cast<uint32_t>( samples ) + 31 ) / 32 )
26385   Ветка препроцессора — # else
26386     Если ( sampleMask.size() != ( static_cast<uint32_t>( samples ) + 31 ) / 32 )
26388       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::setSampleMaskEXT: sampleMask.size() != ( static_cast<uint32_t>( samples ) + 31 ) / 32" );
26393 Вызывает getDispatcher()->vkCmdSetSampleMaskEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkSampleCountFlagBits>( samples ), reinterpret_cast<const VkSampleMask *>( sampleMask.data() ) )
```

<a id="sym-1954470"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToCoverageEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26400 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToCoverageEnableEXT(Bool32 alphaToCoverageEnable) const
```

Границы Ctags · строки 26400–26406

```
26402 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetAlphaToCoverageEnableEXT && "Function <vkCmdSetAlphaToCoverageEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26405 Вызывает getDispatcher()->vkCmdSetAlphaToCoverageEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( alphaToCoverageEnable ) )
```

<a id="sym-1954471"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToOneEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26409 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToOneEnableEXT(Bool32 alphaToOneEnable) const
```

Границы Ctags · строки 26409–26415

```
26411 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetAlphaToOneEnableEXT && "Function <vkCmdSetAlphaToOneEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26414 Вызывает getDispatcher()->vkCmdSetAlphaToOneEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( alphaToOneEnable ) )
```

<a id="sym-1954472"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26418 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEnableEXT(Bool32 logicOpEnable) const
```

Границы Ctags · строки 26418–26424

```
26420 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLogicOpEnableEXT && "Function <vkCmdSetLogicOpEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26423 Вызывает getDispatcher()->vkCmdSetLogicOpEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( logicOpEnable ) )
```

<a id="sym-1954473"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26427 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEnableEXT(uint32_t firstAttachment,ArrayProxy<const Bool32> const & colorBlendEnables) const
```

Границы Ctags · строки 26427–26437

```
26430 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetColorBlendEnableEXT && "Function <vkCmdSetColorBlendEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26433 Вызывает getDispatcher()->vkCmdSetColorBlendEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstAttachment, colorBlendEnables.size(), reinterpret_cast<const VkBool32 *>( colorBlendEnables.data() ) )
```

<a id="sym-1954474"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26442 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEquationEXT(uint32_t firstAttachment,ArrayProxy<const ColorBlendEquationEXT> const & colorBlendEquations) const
```

AST · строки 26442–26452

```
26445 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetColorBlendEquationEXT && "Function <vkCmdSetColorBlendEquationEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26448 Вызывает getDispatcher()->vkCmdSetColorBlendEquationEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstAttachment, colorBlendEquations.size(), reinterpret_cast<const VkColorBlendEquationEXT *>( colorBlendEquations.data() ) )
```

<a id="sym-1954475"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26455 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteMaskEXT(uint32_t firstAttachment,ArrayProxy<const ColorComponentFlags> const & colorWriteMasks) const
```

Границы Ctags · строки 26455–26465

```
26458 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetColorWriteMaskEXT && "Function <vkCmdSetColorWriteMaskEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26461 Вызывает getDispatcher()->vkCmdSetColorWriteMaskEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstAttachment, colorWriteMasks.size(), reinterpret_cast<const VkColorComponentFlags *>( colorWriteMasks.data() ) )
```

<a id="sym-1954476"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setTessellationDomainOriginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26469 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setTessellationDomainOriginEXT(TessellationDomainOrigin domainOrigin) const
```

Границы Ctags · строки 26469–26476

```
26471 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetTessellationDomainOriginEXT && "Function <vkCmdSetTessellationDomainOriginEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26474 Вызывает getDispatcher()->vkCmdSetTessellationDomainOriginEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkTessellationDomainOrigin>( domainOrigin ) )
```

<a id="sym-1954477"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationStreamEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26480 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationStreamEXT(uint32_t rasterizationStream) const
```

Границы Ctags · строки 26480–26486

```
26482 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRasterizationStreamEXT && "Function <vkCmdSetRasterizationStreamEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26485 Вызывает getDispatcher()->vkCmdSetRasterizationStreamEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), rasterizationStream )
```

<a id="sym-1954478"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setConservativeRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26491 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setConservativeRasterizationModeEXT(ConservativeRasterizationModeEXT conservativeRasterizationMode) const
```

AST · строки 26491–26498

```
26493 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetConservativeRasterizationModeEXT && "Function <vkCmdSetConservativeRasterizationModeEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26496 Вызывает getDispatcher()->vkCmdSetConservativeRasterizationModeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkConservativeRasterizationModeEXT>( conservativeRasterizationMode ) )
```

<a id="sym-1954479"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExtraPrimitiveOverestimationSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26502 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExtraPrimitiveOverestimationSizeEXT(float extraPrimitiveOverestimationSize) const
```

Границы Ctags · строки 26502–26508

```
26504 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetExtraPrimitiveOverestimationSizeEXT && "Function <vkCmdSetExtraPrimitiveOverestimationSizeEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26507 Вызывает getDispatcher()->vkCmdSetExtraPrimitiveOverestimationSizeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), extraPrimitiveOverestimationSize )
```

<a id="sym-1954480"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26511 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipEnableEXT(Bool32 depthClipEnable) const
```

Границы Ctags · строки 26511–26517

```
26513 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthClipEnableEXT && "Function <vkCmdSetDepthClipEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26516 Вызывает getDispatcher()->vkCmdSetDepthClipEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthClipEnable ) )
```

<a id="sym-1954481"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26521 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEnableEXT(Bool32 sampleLocationsEnable) const
```

Границы Ctags · строки 26521–26527

```
26523 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetSampleLocationsEnableEXT && "Function <vkCmdSetSampleLocationsEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26526 Вызывает getDispatcher()->vkCmdSetSampleLocationsEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( sampleLocationsEnable ) )
```

<a id="sym-1954482"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26532 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT(uint32_t firstAttachment,ArrayProxy<const ColorBlendAdvancedEXT> const & colorBlendAdvanced) const
```

AST · строки 26532–26542

```
26535 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetColorBlendAdvancedEXT && "Function <vkCmdSetColorBlendAdvancedEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26538 Вызывает getDispatcher()->vkCmdSetColorBlendAdvancedEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), firstAttachment, colorBlendAdvanced.size(), reinterpret_cast<const VkColorBlendAdvancedEXT *>( colorBlendAdvanced.data() ) )
```

<a id="sym-1954483"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setProvokingVertexModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26546 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setProvokingVertexModeEXT(ProvokingVertexModeEXT provokingVertexMode) const
```

Границы Ctags · строки 26546–26553

```
26548 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetProvokingVertexModeEXT && "Function <vkCmdSetProvokingVertexModeEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26551 Вызывает getDispatcher()->vkCmdSetProvokingVertexModeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkProvokingVertexModeEXT>( provokingVertexMode ) )
```

<a id="sym-1954484"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26557 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineRasterizationModeEXT(LineRasterizationModeEXT lineRasterizationMode) const
```

Границы Ctags · строки 26557–26564

```
26559 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLineRasterizationModeEXT && "Function <vkCmdSetLineRasterizationModeEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26562 Вызывает getDispatcher()->vkCmdSetLineRasterizationModeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkLineRasterizationModeEXT>( lineRasterizationMode ) )
```

<a id="sym-1954485"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26568 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEnableEXT(Bool32 stippledLineEnable) const
```

Границы Ctags · строки 26568–26574

```
26570 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLineStippleEnableEXT && "Function <vkCmdSetLineStippleEnableEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26573 Вызывает getDispatcher()->vkCmdSetLineStippleEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( stippledLineEnable ) )
```

<a id="sym-1954486"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipNegativeOneToOneEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26578 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipNegativeOneToOneEXT(Bool32 negativeOneToOne) const
```

Границы Ctags · строки 26578–26584

```
26580 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthClipNegativeOneToOneEXT && "Function <vkCmdSetDepthClipNegativeOneToOneEXT> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26583 Вызывает getDispatcher()->vkCmdSetDepthClipNegativeOneToOneEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( negativeOneToOne ) )
```

<a id="sym-1954487"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26588 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingEnableNV(Bool32 viewportWScalingEnable) const
```

Границы Ctags · строки 26588–26594

```
26590 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewportWScalingEnableNV && "Function <vkCmdSetViewportWScalingEnableNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26593 Вызывает getDispatcher()->vkCmdSetViewportWScalingEnableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( viewportWScalingEnable ) )
```

<a id="sym-1954488"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportSwizzleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26597 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportSwizzleNV(uint32_t firstViewport,ArrayProxy<const ViewportSwizzleNV> const & viewportSwizzles) const
```

Границы Ctags · строки 26597–26607

```
26600 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewportSwizzleNV && "Function <vkCmdSetViewportSwizzleNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26603 Вызывает getDispatcher()->vkCmdSetViewportSwizzleNV( static_cast<VkCommandBuffer>( m_commandBuffer ), firstViewport, viewportSwizzles.size(), reinterpret_cast<const VkViewportSwizzleNV *>( viewportSwizzles.data() ) )
```

<a id="sym-1954489"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26611 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorEnableNV(Bool32 coverageToColorEnable) const
```

Границы Ctags · строки 26611–26617

```
26613 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoverageToColorEnableNV && "Function <vkCmdSetCoverageToColorEnableNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26616 Вызывает getDispatcher()->vkCmdSetCoverageToColorEnableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( coverageToColorEnable ) )
```

<a id="sym-1954490"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorLocationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26621 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorLocationNV(uint32_t coverageToColorLocation) const
```

Границы Ctags · строки 26621–26627

```
26623 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoverageToColorLocationNV && "Function <vkCmdSetCoverageToColorLocationNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26626 Вызывает getDispatcher()->vkCmdSetCoverageToColorLocationNV( static_cast<VkCommandBuffer>( m_commandBuffer ), coverageToColorLocation )
```

<a id="sym-1954491"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26631 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationModeNV(CoverageModulationModeNV coverageModulationMode) const
```

Границы Ctags · строки 26631–26638

```
26633 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoverageModulationModeNV && "Function <vkCmdSetCoverageModulationModeNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26636 Вызывает getDispatcher()->vkCmdSetCoverageModulationModeNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCoverageModulationModeNV>( coverageModulationMode ) )
```

<a id="sym-1954492"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26642 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableEnableNV(Bool32 coverageModulationTableEnable) const
```

Границы Ctags · строки 26642–26649

```
26644 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoverageModulationTableEnableNV && "Function <vkCmdSetCoverageModulationTableEnableNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26647 Вызывает getDispatcher()->vkCmdSetCoverageModulationTableEnableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( coverageModulationTableEnable ) )
```

<a id="sym-1954493"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26653 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableNV(ArrayProxy<const float> const & coverageModulationTable) const
```

Границы Ctags · строки 26653–26660

```
26655 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoverageModulationTableNV && "Function <vkCmdSetCoverageModulationTableNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26658 Вызывает getDispatcher()->vkCmdSetCoverageModulationTableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), coverageModulationTable.size(), coverageModulationTable.data() )
```

<a id="sym-1954494"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setShadingRateImageEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26664 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setShadingRateImageEnableNV(Bool32 shadingRateImageEnable) const
```

Границы Ctags · строки 26664–26670

```
26666 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetShadingRateImageEnableNV && "Function <vkCmdSetShadingRateImageEnableNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26669 Вызывает getDispatcher()->vkCmdSetShadingRateImageEnableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( shadingRateImageEnable ) )
```

<a id="sym-1954495"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRepresentativeFragmentTestEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26674 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRepresentativeFragmentTestEnableNV(Bool32 representativeFragmentTestEnable) const
```

Границы Ctags · строки 26674–26681

```
26676 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRepresentativeFragmentTestEnableNV && "Function <vkCmdSetRepresentativeFragmentTestEnableNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26679 Вызывает getDispatcher()->vkCmdSetRepresentativeFragmentTestEnableNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( representativeFragmentTestEnable ) )
```

<a id="sym-1954496"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageReductionModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26685 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageReductionModeNV(CoverageReductionModeNV coverageReductionMode) const
```

Границы Ctags · строки 26685–26692

```
26687 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCoverageReductionModeNV && "Function <vkCmdSetCoverageReductionModeNV> requires <VK_EXT_extended_dynamic_state3> or <VK_EXT_shader_object>" )
26690 Вызывает getDispatcher()->vkCmdSetCoverageReductionModeNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCoverageReductionModeNV>( coverageReductionMode ) )
```

<a id="sym-1954497"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26698 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<TensorARM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorARM(TensorCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 26698–26710

```
26701 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateTensorARM && "Function <vkCreateTensorARM> requires <VK_ARM_tensors>" )
26703 Объявляет — VULKAN_HPP_NAMESPACE::TensorARM tensor;
26704 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateTensorARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkTensorCreateInfoARM *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkTensorARM *>( &tensor ) ) );
26708 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createTensorARM" )
26709 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, TensorARM( *this, *reinterpret_cast<VkTensorARM *>( &tensor ), allocator ) )
```

<a id="sym-1954498"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26714 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<TensorViewARM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorViewARM(TensorViewCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 26714–26726

```
26717 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateTensorViewARM && "Function <vkCreateTensorViewARM> requires <VK_ARM_tensors>" )
26719 Объявляет — VULKAN_HPP_NAMESPACE::TensorViewARM view;
26720 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateTensorViewARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkTensorViewCreateInfoARM *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkTensorViewARM *>( &view ) ) );
26724 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createTensorViewARM" )
26725 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, TensorViewARM( *this, *reinterpret_cast<VkTensorViewARM *>( &view ), allocator ) )
```

<a id="sym-1954499"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26731 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const TensorMemoryRequirementsInfoARM & info) const
```

AST · строки 26731–26741

```
26733 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetTensorMemoryRequirementsARM && "Function <vkGetTensorMemoryRequirementsARM> requires <VK_ARM_tensors>" )
26735 Объявляет — MemoryRequirements2 memoryRequirements;
26736 Вызывает getDispatcher()->vkGetTensorMemoryRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkTensorMemoryRequirementsInfoARM *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26740 Возвращает memoryRequirements
```

<a id="sym-1954500"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26747 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const TensorMemoryRequirementsInfoARM & info) const
```

AST · строки 26747–26758

```
26749 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetTensorMemoryRequirementsARM && "Function <vkGetTensorMemoryRequirementsARM> requires <VK_ARM_tensors>" )
26751 Объявляет — StructureChain<X, Y, Z...> structureChain;
26752 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
26753 Вызывает getDispatcher()->vkGetTensorMemoryRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkTensorMemoryRequirementsInfoARM *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26757 Возвращает structureChain
```

<a id="sym-1954501"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindTensorMemoryARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26761 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindTensorMemoryARM(ArrayProxy<const BindTensorMemoryInfoARM> const & bindInfos) const
```

AST · строки 26761–26770

```
26763 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindTensorMemoryARM && "Function <vkBindTensorMemoryARM> requires <VK_ARM_tensors>" )
26765 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindTensorMemoryARM( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindTensorMemoryInfoARM *>( bindInfos.data() ) ) );
26767 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindTensorMemoryARM" )
26769 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954502"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26775 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const DeviceTensorMemoryRequirementsARM & info) const
```

AST · строки 26775–26786

```
26777 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceTensorMemoryRequirementsARM && "Function <vkGetDeviceTensorMemoryRequirementsARM> requires <VK_ARM_tensors>" )
26780 Объявляет — MemoryRequirements2 memoryRequirements;
26781 Вызывает getDispatcher()->vkGetDeviceTensorMemoryRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceTensorMemoryRequirementsARM *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26785 Возвращает memoryRequirements
```

<a id="sym-1954503"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26792 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const DeviceTensorMemoryRequirementsARM & info) const
```

AST · строки 26792–26804

```
26794 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceTensorMemoryRequirementsARM && "Function <vkGetDeviceTensorMemoryRequirementsARM> requires <VK_ARM_tensors>" )
26797 Объявляет — StructureChain<X, Y, Z...> structureChain;
26798 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
26799 Вызывает getDispatcher()->vkGetDeviceTensorMemoryRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceTensorMemoryRequirementsARM *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
26803 Возвращает structureChain
```

<a id="sym-1954504"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26807 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyTensorARM(const CopyTensorInfoARM & copyTensorInfo) const
```

Границы Ctags · строки 26807–26812

```
26809 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyTensorARM && "Function <vkCmdCopyTensorARM> requires <VK_ARM_tensors>" )
26811 Вызывает getDispatcher()->vkCmdCopyTensorARM( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyTensorInfoARM *>( &copyTensorInfo ) )
```

<a id="sym-1954505"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalTensorPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26817 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalTensorPropertiesARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalTensorPropertiesARM(const PhysicalDeviceExternalTensorInfoARM & externalTensorInfo) const
```

AST · строки 26817–26828

```
26819 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalTensorPropertiesARM && "Function <vkGetPhysicalDeviceExternalTensorPropertiesARM> requires <VK_ARM_tensors>" )
26822 Объявляет — ExternalTensorPropertiesARM externalTensorProperties;
26823 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalTensorPropertiesARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalTensorInfoARM *>( &externalTensorInfo ), reinterpret_cast<VkExternalTensorPropertiesARM *>( &externalTensorProperties ) )
26827 Возвращает externalTensorProperties
```

<a id="sym-1954506"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDescriptorDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26834 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDescriptorDataARM(const TensorCaptureDescriptorDataInfoARM & info) const
```

AST · строки 26834–26845

```
26836 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetTensorOpaqueCaptureDescriptorDataARM && "Function <vkGetTensorOpaqueCaptureDescriptorDataARM> requires <VK_ARM_tensors>" )
26839 Объявляет — DataType data;
26840 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetTensorOpaqueCaptureDescriptorDataARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkTensorCaptureDescriptorDataInfoARM *>( &info ), &data ) );
26842 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getTensorOpaqueCaptureDescriptorDataARM" )
26844 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954507"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorViewOpaqueCaptureDescriptorDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26851 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorViewOpaqueCaptureDescriptorDataARM(const TensorViewCaptureDescriptorDataInfoARM & info) const
```

AST · строки 26851–26862

```
26853 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetTensorViewOpaqueCaptureDescriptorDataARM && "Function <vkGetTensorViewOpaqueCaptureDescriptorDataARM> requires <VK_ARM_tensors>" )
26856 Объявляет — DataType data;
26857 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetTensorViewOpaqueCaptureDescriptorDataARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkTensorViewCaptureDescriptorDataInfoARM *>( &info ), &data ) );
26859 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getTensorViewOpaqueCaptureDescriptorDataARM" )
26861 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954508"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26868 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ShaderModuleIdentifierEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getIdentifierEXT() const
```

AST · строки 26868–26878

```
26870 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetShaderModuleIdentifierEXT && "Function <vkGetShaderModuleIdentifierEXT> requires <VK_EXT_shader_module_identifier>" )
26873 Объявляет — ShaderModuleIdentifierEXT identifier;
26874 Вызывает getDispatcher()->vkGetShaderModuleIdentifierEXT( static_cast<VkDevice>( m_device ), static_cast<VkShaderModule>( m_shaderModule ), reinterpret_cast<VkShaderModuleIdentifierEXT *>( &identifier ) )
26877 Возвращает identifier
```

<a id="sym-1954509"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getShaderModuleCreateInfoIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26883 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ShaderModuleIdentifierEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getShaderModuleCreateInfoIdentifierEXT(const ShaderModuleCreateInfo & createInfo) const
```

AST · строки 26883–26894

```
26885 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetShaderModuleCreateInfoIdentifierEXT && "Function <vkGetShaderModuleCreateInfoIdentifierEXT> requires <VK_EXT_shader_module_identifier>" )
26888 Объявляет — ShaderModuleIdentifierEXT identifier;
26889 Вызывает getDispatcher()->vkGetShaderModuleCreateInfoIdentifierEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkShaderModuleCreateInfo *>( &createInfo ), reinterpret_cast<VkShaderModuleIdentifierEXT *>( &identifier ) )
26893 Возвращает identifier
```

<a id="sym-1954510"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getOpticalFlowImageFormatsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26901 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<OpticalFlowImageFormatPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getOpticalFlowImageFormatsNV(const OpticalFlowImageFormatInfoNV & opticalFlowImageFormatInfo) const
```

AST · строки 26901–26933

```
26903 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceOpticalFlowImageFormatsNV && "Function <vkGetPhysicalDeviceOpticalFlowImageFormatsNV> requires <VK_NV_optical_flow>" )
26906 Объявляет — std::vector<OpticalFlowImageFormatPropertiesNV> imageFormatProperties;
26907 Объявляет — uint32_t formatCount;
26908 Объявляет — Result result;
26909 Тело цикла — do
26911   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceOpticalFlowImageFormatsNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkOpticalFlowImageFormatInfoNV *>( &opticalFlowImageFormatInfo ), &formatCount, nullptr ) )
26916   Если ( ( result == Result::eSuccess ) && formatCount )
26918     Вызывает imageFormatProperties.resize( formatCount )
26919     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceOpticalFlowImageFormatsNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkOpticalFlowImageFormatInfoNV *>( &opticalFlowImageFormatInfo ), &formatCount, reinterpret_cast<VkOpticalFlowImageFormatPropertiesNV *>( imageFormatProperties.data() ) ) )
26909 Условие продолжения — ( result == Result::eIncomplete )
26926 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getOpticalFlowImageFormatsNV" )
26927 Вызывает VULKAN_HPP_ASSERT( formatCount <= imageFormatProperties.size() )
26928 Если ( formatCount < imageFormatProperties.size() )
26930   Вызывает imageFormatProperties.resize( formatCount )
26932 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( imageFormatProperties ) )
```

<a id="sym-1954511"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createOpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26938 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<OpticalFlowSessionNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createOpticalFlowSessionNV(OpticalFlowSessionCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 26938–26952

```
26941 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateOpticalFlowSessionNV && "Function <vkCreateOpticalFlowSessionNV> requires <VK_NV_optical_flow>" )
26943 Объявляет — VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV session;
26944 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateOpticalFlowSessionNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkOpticalFlowSessionCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkOpticalFlowSessionNV *>( &session ) ) );
26949 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createOpticalFlowSessionNV" )
26950 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, OpticalFlowSessionNV( *this, *reinterpret_cast<VkOpticalFlowSessionNV *>( &session ), allocator ) )
```

<a id="sym-1954512"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::bindImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26957 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::bindImage(OpticalFlowSessionBindingPointNV bindingPoint,VULKAN_HPP_NAMESPACE::ImageView view,ImageLayout layout) const
```

AST · строки 26957–26969

```
26959 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindOpticalFlowSessionImageNV && "Function <vkBindOpticalFlowSessionImageNV> requires <VK_NV_optical_flow>" )
26961 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindOpticalFlowSessionImageNV( static_cast<VkDevice>( m_device ), static_cast<VkOpticalFlowSessionNV>( m_opticalFlowSessionNV ), static_cast<VkOpticalFlowSessionBindingPointNV>( bindingPoint ), static_cast<VkImageView>( view ), static_cast<VkImageLayout>( layout ) ) );
26966 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::OpticalFlowSessionNV::bindImage" )
26968 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954513"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::opticalFlowExecuteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26972 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::opticalFlowExecuteNV(VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV session,const OpticalFlowExecuteInfoNV & executeInfo) const
```

Границы Ctags · строки 26972–26980

```
26975 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdOpticalFlowExecuteNV && "Function <vkCmdOpticalFlowExecuteNV> requires <VK_NV_optical_flow>" )
26977 Вызывает getDispatcher()->vkCmdOpticalFlowExecuteNV( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkOpticalFlowSessionNV>( session ), reinterpret_cast<const VkOpticalFlowExecuteInfoNV *>( &executeInfo ) )
```

<a id="sym-1954514"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 26985 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2KHR(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,DeviceSize size,IndexType indexType) const
```

AST · строки 26985–26998

```
26990 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindIndexBuffer2KHR && "Function <vkCmdBindIndexBuffer2KHR> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
26993 Вызывает getDispatcher()->vkCmdBindIndexBuffer2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkDeviceSize>( size ), static_cast<VkIndexType>( indexType ) )
```

<a id="sym-1954515"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27003 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Extent2D VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularityKHR(const RenderingAreaInfo & renderingAreaInfo) const
```

AST · строки 27003–27014

```
27005 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRenderingAreaGranularityKHR && "Function <vkGetRenderingAreaGranularityKHR> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
27008 Объявляет — Extent2D granularity;
27009 Вызывает getDispatcher()->vkGetRenderingAreaGranularityKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkRenderingAreaInfo *>( &renderingAreaInfo ), reinterpret_cast<VkExtent2D *>( &granularity ) )
27013 Возвращает granularity
```

<a id="sym-1954516"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27019 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR(const DeviceImageSubresourceInfo & info) const
```

AST · строки 27019–27030

```
27021 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageSubresourceLayoutKHR && "Function <vkGetDeviceImageSubresourceLayoutKHR> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
27024 Объявляет — SubresourceLayout2 layout;
27025 Вызывает getDispatcher()->vkGetDeviceImageSubresourceLayoutKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageSubresourceInfo *>( &info ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
27029 Возвращает layout
```

<a id="sym-1954517"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27036 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR(const DeviceImageSubresourceInfo & info) const
```

AST · строки 27036–27048

```
27038 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageSubresourceLayoutKHR && "Function <vkGetDeviceImageSubresourceLayoutKHR> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
27041 Объявляет — StructureChain<X, Y, Z...> structureChain;
27042 Объявляет — SubresourceLayout2 & layout = structureChain.template get<SubresourceLayout2>();
27043 Вызывает getDispatcher()->vkGetDeviceImageSubresourceLayoutKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageSubresourceInfo *>( &info ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
27047 Возвращает structureChain
```

<a id="sym-1954518"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27052 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR(const ImageSubresource2 & subresource) const
```

AST · строки 27052–27065

```
27054 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout2KHR && "Function <vkGetImageSubresourceLayout2KHR> requires <VK_EXT_host_image_copy> or <VK_EXT_image_compression_control> or <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
27058 Объявляет — SubresourceLayout2 layout;
27059 Вызывает getDispatcher()->vkGetImageSubresourceLayout2KHR( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource2 *>( &subresource ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
27064 Возвращает layout
```

<a id="sym-1954519"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27071 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR(const ImageSubresource2 & subresource) const
```

AST · строки 27071–27085

```
27073 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout2KHR && "Function <vkGetImageSubresourceLayout2KHR> requires <VK_EXT_host_image_copy> or <VK_EXT_image_compression_control> or <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
27077 Объявляет — StructureChain<X, Y, Z...> structureChain;
27078 Объявляет — SubresourceLayout2 & layout = structureChain.template get<SubresourceLayout2>();
27079 Вызывает getDispatcher()->vkGetImageSubresourceLayout2KHR( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource2 *>( &subresource ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
27084 Возвращает structureChain
```

<a id="sym-1954520"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::antiLagUpdateAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27090 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::antiLagUpdateAMD(const AntiLagDataAMD & data) const
```

Границы Ctags · строки 27090–27095

```
27092 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAntiLagUpdateAMD && "Function <vkAntiLagUpdateAMD> requires <VK_AMD_anti_lag>" )
27094 Вызывает getDispatcher()->vkAntiLagUpdateAMD( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAntiLagDataAMD *>( &data ) )
```

<a id="sym-1954521"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27100 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent2(const PresentWait2InfoKHR & presentWait2Info) const
```

AST · строки 27100–27118

```
27102 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWaitForPresent2KHR && "Function <vkWaitForPresent2KHR> requires <VK_KHR_present_wait2>" )
27104 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWaitForPresent2KHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<const VkPresentWait2InfoKHR *>( &presentWait2Info ) ) );
27108 Ветка препроцессора — # if defined( VULKAN_HPP_HANDLE_ERROR_OUT_OF_DATE_AS_SUCCESS )
27109   Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::waitForPresent2", { Result::eSuccess, Result::eTimeout, Result::eSuboptimalKHR, Result::eErrorOutOfDateKHR } )
27112   Ветка препроцессора — # else
27113     Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::waitForPresent2", { Result::eSuccess, Result::eTimeout, Result::eSuboptimalKHR } )
27117 Возвращает static_cast<Result>( result )
```

<a id="sym-1954522"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShadersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27124 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<ShaderEXT>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShadersEXT(ArrayProxy<ShaderCreateInfoEXT> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27124–27146

```
27126 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateShadersEXT && "Function <vkCreateShadersEXT> requires <VK_EXT_shader_object>" )
27128 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::ShaderEXT> shaders( createInfos.size() );
27129 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateShadersEXT( static_cast<VkDevice>( m_device ), createInfos.size(), reinterpret_cast<const VkShaderCreateInfoEXT *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkShaderEXT *>( shaders.data() ) ) );
27134 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createShadersEXT", { Result::eSuccess, Result::eIncompatibleShaderBinaryEXT } )
27136 Объявляет — std::vector<ShaderEXT> shadersRAII;
27137 Если ( result == Result::eSuccess )
27139   Вызывает shadersRAII.reserve( shaders.size() )
27140   Перебор — for ( auto & shader : shaders )
27142     Вызывает shadersRAII.emplace_back( *this, *reinterpret_cast<VkShaderEXT *>( &shader ), allocator, result )
27145 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( shadersRAII ) )
```

<a id="sym-1954523"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27150 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ShaderEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderEXT(ShaderCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27150–27164

```
27153 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateShadersEXT && "Function <vkCreateShadersEXT> requires <VK_EXT_shader_object>" )
27155 Объявляет — VULKAN_HPP_NAMESPACE::ShaderEXT shader;
27156 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateShadersEXT( static_cast<VkDevice>( m_device ), 1, reinterpret_cast<const VkShaderCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkShaderEXT *>( &shader ) ) );
27161 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createShaderEXT", { Result::eSuccess, Result::eIncompatibleShaderBinaryEXT } )
27163 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, ShaderEXT( *this, *reinterpret_cast<VkShaderEXT *>( &shader ), allocator, result ) )
```

<a id="sym-1954524"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getBinaryData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27167 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getBinaryData() const
```

Границы Ctags · строки 27167–27192

```
27169 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetShaderBinaryDataEXT && "Function <vkGetShaderBinaryDataEXT> requires <VK_EXT_shader_object>" )
27171 Объявляет — std::vector<uint8_t> data;
27172 Объявляет — size_t dataSize;
27173 Объявляет — Result result;
27174 Тело цикла — do
27176   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetShaderBinaryDataEXT( static_cast<VkDevice>( m_device ), static_cast<VkShaderEXT>( m_shaderEXT ), &dataSize, nullptr ) )
27178   Если ( ( result == Result::eSuccess ) && dataSize )
27180     Вызывает data.resize( dataSize )
27181     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetShaderBinaryDataEXT( static_cast<VkDevice>( m_device ), static_cast<VkShaderEXT>( m_shaderEXT ), &dataSize, reinterpret_cast<void *>( data.data() ) ) )
27174 Условие продолжения — ( result == Result::eIncomplete )
27185 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::ShaderEXT::getBinaryData" )
27186 Вызывает VULKAN_HPP_ASSERT( dataSize <= data.size() )
27187 Если ( dataSize < data.size() )
27189   Вызывает data.resize( dataSize )
27191 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1954525"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27195 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadersEXT(ArrayProxy<const ShaderStageFlagBits> const & stages,ArrayProxy<const VULKAN_HPP_NAMESPACE::ShaderEXT> const & shaders) const
```

AST · строки 27195–27212

```
27198 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindShadersEXT && "Function <vkCmdBindShadersEXT> requires <VK_EXT_shader_object>" )
27199 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
27200   Вызывает VULKAN_HPP_ASSERT( stages.size() == shaders.size() )
27201   Ветка препроцессора — # else
27202     Если ( stages.size() != shaders.size() )
27204       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindShadersEXT: stages.size() != shaders.size()" );
27208 Вызывает getDispatcher()->vkCmdBindShadersEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), stages.size(), reinterpret_cast<const VkShaderStageFlagBits *>( stages.data() ), reinterpret_cast<const VkShaderEXT *>( shaders.data() ) )
```

<a id="sym-1954526"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27215 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampRangeEXT(DepthClampModeEXT depthClampMode,Optional<const DepthClampRangeEXT> depthClampRange) const
```

Границы Ctags · строки 27215–27224

```
27218 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthClampRangeEXT && "Function <vkCmdSetDepthClampRangeEXT> requires <VK_EXT_depth_clamp_control> or <VK_EXT_shader_object>" )
27221 Вызывает getDispatcher()->vkCmdSetDepthClampRangeEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDepthClampModeEXT>( depthClampMode ), reinterpret_cast<const VkDepthClampRangeEXT *>( depthClampRange.get() ) )
```

<a id="sym-1954527"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineBinariesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27230 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PipelineBinaryKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineBinariesKHR(PipelineBinaryCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27230–27279

```
27232 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreatePipelineBinariesKHR && "Function <vkCreatePipelineBinariesKHR> requires <VK_KHR_pipeline_binary>" )
27234 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::PipelineBinaryKHR> pipelineBinaries;
27235 Объявляет — PipelineBinaryHandlesInfoKHR binaries;
27236 Объявляет — Result result;
27237 Если ( createInfo.pKeysAndDataInfo )
27239   Вызывает VULKAN_HPP_ASSERT( !createInfo.pipeline && !createInfo.pPipelineCreateInfo )
27240   Вызывает pipelineBinaries.resize( createInfo.pKeysAndDataInfo->binaryCount )
27241   Записывает в binaries.pipelineBinaryCount значение createInfo.pKeysAndDataInfo->binaryCount
27242   Записывает в binaries.pPipelineBinaries значение pipelineBinaries.data()
27243   Записывает в result значение static_cast<Result>( getDispatcher()->vkCreatePipelineBinariesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineBinaryCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipelineBinaryHandlesInfoKHR *>( &binaries ) ) )
27248 Иначе
27250   Вызывает VULKAN_HPP_ASSERT( !createInfo.pipeline ^ !createInfo.pPipelineCreateInfo )
27251   Записывает в result значение static_cast<Result>( getDispatcher()->vkCreatePipelineBinariesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineBinaryCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipelineBinaryHandlesInfoKHR *>( &binaries ) ) )
27255   Если ( result == Result::eSuccess )
27257     Вызывает pipelineBinaries.resize( binaries.pipelineBinaryCount )
27258     Записывает в binaries.pPipelineBinaries значение pipelineBinaries.data()
27259     Записывает в result значение static_cast<Result>( getDispatcher()->vkCreatePipelineBinariesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineBinaryCreateInfoKHR *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipelineBinaryHandlesInfoKHR *>( &binaries ) ) )
27266 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createPipelineBinariesKHR", { Result::eSuccess, Result::eIncomplete, Result::ePipelineBinaryMissingKHR } )
27269 Объявляет — std::vector<PipelineBinaryKHR> pipelineBinariesRAII;
27270 Если ( result == Result::eSuccess )
27272   Вызывает pipelineBinariesRAII.reserve( pipelineBinaries.size() )
27273   Перебор — for ( auto & pipelineBinary : pipelineBinaries )
27275     Вызывает pipelineBinariesRAII.emplace_back( *this, *reinterpret_cast<VkPipelineBinaryKHR *>( &pipelineBinary ), allocator, result )
27278 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelineBinariesRAII ) )
```

<a id="sym-1954528"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineKeyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27283 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PipelineBinaryKeyKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineKeyKHR(Optional<const PipelineCreateInfoKHR> pipelineCreateInfo) const
```

AST · строки 27283–27294

```
27285 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineKeyKHR && "Function <vkGetPipelineKeyKHR> requires <VK_KHR_pipeline_binary>" )
27287 Объявляет — PipelineBinaryKeyKHR pipelineKey;
27288 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPipelineKeyKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineCreateInfoKHR *>( pipelineCreateInfo.get() ), reinterpret_cast<VkPipelineBinaryKeyKHR *>( &pipelineKey ) ) );
27291 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPipelineKeyKHR" )
27293 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelineKey ) )
```

<a id="sym-1954529"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineBinaryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27298 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<PipelineBinaryKeyKHR,std::vector<uint8_t>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineBinaryDataKHR(const PipelineBinaryDataInfoKHR & info) const
```

AST · строки 27298–27324

```
27300 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineBinaryDataKHR && "Function <vkGetPipelineBinaryDataKHR> requires <VK_KHR_pipeline_binary>" )
27302 Объявляет — std::pair<PipelineBinaryKeyKHR, std::vector<uint8_t>> data_;
27303 Объявляет — PipelineBinaryKeyKHR & pipelineBinaryKey = data_.first;
27304 Объявляет — std::vector<uint8_t> & pipelineBinaryData = data_.second;
27305 Объявляет — size_t pipelineBinaryDataSize;
27306 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPipelineBinaryDataKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineBinaryDataInfoKHR *>( &info ), reinterpret_cast<VkPipelineBinaryKeyKHR *>( &pipelineBinaryKey ), &pipelineBinaryDataSize, nullptr ) );
27311 Если ( result == Result::eSuccess )
27313   Вызывает pipelineBinaryData.resize( pipelineBinaryDataSize )
27314   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineBinaryDataKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineBinaryDataInfoKHR *>( &info ), reinterpret_cast<VkPipelineBinaryKeyKHR *>( &pipelineBinaryKey ), &pipelineBinaryDataSize, reinterpret_cast<void *>( pipelineBinaryData.data() ) ) )
27321 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getPipelineBinaryDataKHR" )
27323 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954530"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseCapturedPipelineDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27328 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseCapturedPipelineDataKHR(const ReleaseCapturedPipelineDataInfoKHR & info,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27328–27340

```
27331 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkReleaseCapturedPipelineDataKHR && "Function <vkReleaseCapturedPipelineDataKHR> requires <VK_KHR_pipeline_binary>" )
27333 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkReleaseCapturedPipelineDataKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkReleaseCapturedPipelineDataInfoKHR *>( &info ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) ) );
27337 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::releaseCapturedPipelineDataKHR" )
27339 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954531"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getTilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27346 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<TilePropertiesQCOM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getTilePropertiesQCOM() const
```

Границы Ctags · строки 27346–27374

```
27348 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetFramebufferTilePropertiesQCOM && "Function <vkGetFramebufferTilePropertiesQCOM> requires <VK_QCOM_tile_properties>" )
27351 Объявляет — std::vector<TilePropertiesQCOM> properties;
27352 Объявляет — uint32_t propertiesCount;
27353 Объявляет — Result result;
27354 Тело цикла — do
27356   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetFramebufferTilePropertiesQCOM( static_cast<VkDevice>( m_device ), static_cast<VkFramebuffer>( m_framebuffer ), &propertiesCount, nullptr ) )
27358   Если ( ( result == Result::eSuccess ) && propertiesCount )
27360     Вызывает properties.resize( propertiesCount )
27361     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetFramebufferTilePropertiesQCOM( static_cast<VkDevice>( m_device ), static_cast<VkFramebuffer>( m_framebuffer ), &propertiesCount, reinterpret_cast<VkTilePropertiesQCOM *>( properties.data() ) ) )
27354 Условие продолжения — ( result == Result::eIncomplete )
27367 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Framebuffer::getTilePropertiesQCOM" )
27368 Вызывает VULKAN_HPP_ASSERT( propertiesCount <= properties.size() )
27369 Если ( propertiesCount < properties.size() )
27371   Вызывает properties.resize( propertiesCount )
27373 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954532"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDynamicRenderingTilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27379 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<TilePropertiesQCOM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDynamicRenderingTilePropertiesQCOM(const RenderingInfo & renderingInfo) const
```

AST · строки 27379–27392

```
27381 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDynamicRenderingTilePropertiesQCOM && "Function <vkGetDynamicRenderingTilePropertiesQCOM> requires <VK_QCOM_tile_properties>" )
27384 Объявляет — TilePropertiesQCOM properties;
27385 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetDynamicRenderingTilePropertiesQCOM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkRenderingInfo *>( &renderingInfo ), reinterpret_cast<VkTilePropertiesQCOM *>( &properties ) ) );
27389 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getDynamicRenderingTilePropertiesQCOM" )
27391 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954533"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27397 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesKHR(const ReleaseSwapchainImagesInfoKHR & releaseInfo) const
```

AST · строки 27397–27407

```
27399 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkReleaseSwapchainImagesKHR && "Function <vkReleaseSwapchainImagesKHR> requires <VK_EXT_swapchain_maintenance1> or <VK_KHR_swapchain_maintenance1>" )
27402 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkReleaseSwapchainImagesKHR( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkReleaseSwapchainImagesInfoKHR *>( &releaseInfo ) ) );
27404 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::releaseSwapchainImagesKHR" )
27406 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954534"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeVectorPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27414 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CooperativeVectorPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeVectorPropertiesNV() const
```

AST · строки 27414–27440

```
27416 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceCooperativeVectorPropertiesNV && "Function <vkGetPhysicalDeviceCooperativeVectorPropertiesNV> requires <VK_NV_cooperative_vector>" )
27419 Объявляет — std::vector<CooperativeVectorPropertiesNV> properties;
27420 Объявляет — uint32_t propertyCount;
27421 Объявляет — Result result;
27422 Тело цикла — do
27424   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeVectorPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
27426   Если ( ( result == Result::eSuccess ) && propertyCount )
27428     Вызывает properties.resize( propertyCount )
27429     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeVectorPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkCooperativeVectorPropertiesNV *>( properties.data() ) ) )
27422 Условие продолжения — ( result == Result::eIncomplete )
27433 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getCooperativeVectorPropertiesNV" )
27434 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
27435 Если ( propertyCount < properties.size() )
27437   Вызывает properties.resize( propertyCount )
27439 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954535"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::convertCooperativeVectorMatrixNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27444 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::convertCooperativeVectorMatrixNV(const ConvertCooperativeVectorMatrixInfoNV & info) const
```

AST · строки 27444–27455

```
27446 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkConvertCooperativeVectorMatrixNV && "Function <vkConvertCooperativeVectorMatrixNV> requires <VK_NV_cooperative_vector>" )
27449 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkConvertCooperativeVectorMatrixNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkConvertCooperativeVectorMatrixInfoNV *>( &info ) ) );
27451 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::convertCooperativeVectorMatrixNV", { Result::eSuccess, Result::eIncomplete } )
27454 Возвращает static_cast<Result>( result )
```

<a id="sym-1954536"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27460 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV(ArrayProxy<const ConvertCooperativeVectorMatrixInfoNV> const & infos) const
```

AST · строки 27460–27467

```
27462 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdConvertCooperativeVectorMatrixNV && "Function <vkCmdConvertCooperativeVectorMatrixNV> requires <VK_NV_cooperative_vector>" )
27465 Вызывает getDispatcher()->vkCmdConvertCooperativeVectorMatrixNV( static_cast<VkCommandBuffer>( m_commandBuffer ), infos.size(), reinterpret_cast<const VkConvertCooperativeVectorMatrixInfoNV *>( infos.data() ) )
```

<a id="sym-1954537"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencySleepModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27472 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencySleepModeNV(const LatencySleepModeInfoNV & sleepModeInfo) const
```

AST · строки 27472–27482

```
27474 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetLatencySleepModeNV && "Function <vkSetLatencySleepModeNV> requires <VK_NV_low_latency2>" )
27476 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetLatencySleepModeNV( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<const VkLatencySleepModeInfoNV *>( &sleepModeInfo ) ) );
27479 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::setLatencySleepModeNV" )
27481 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954538"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::latencySleepNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27485 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::latencySleepNV(const LatencySleepInfoNV & sleepInfo) const
```

AST · строки 27485–27494

```
27487 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkLatencySleepNV && "Function <vkLatencySleepNV> requires <VK_NV_low_latency2>" )
27489 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkLatencySleepNV( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<const VkLatencySleepInfoNV *>( &sleepInfo ) ) );
27491 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::SwapchainKHR::latencySleepNV" )
27493 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954539"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencyMarkerNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27497 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencyMarkerNV(const SetLatencyMarkerInfoNV & latencyMarkerInfo) const
```

Границы Ctags · строки 27497–27504

```
27499 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetLatencyMarkerNV && "Function <vkSetLatencyMarkerNV> requires <VK_NV_low_latency2>" )
27501 Вызывает getDispatcher()->vkSetLatencyMarkerNV( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<const VkSetLatencyMarkerInfoNV *>( &latencyMarkerInfo ) )
```

<a id="sym-1954540"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getLatencyTimingsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27507 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getLatencyTimingsNV() const
```

Границы Ctags · строки 27507–27521

```
27509 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetLatencyTimingsNV && "Function <vkGetLatencyTimingsNV> requires <VK_NV_low_latency2>" )
27511 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV> timings;
27512 Объявляет — GetLatencyMarkerInfoNV latencyMarkerInfo;
27513 Вызывает getDispatcher()->vkGetLatencyTimingsNV( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<VkGetLatencyMarkerInfoNV *>( &latencyMarkerInfo ) )
27515 Вызывает timings.resize( latencyMarkerInfo.timingCount )
27516 Записывает в latencyMarkerInfo.pTimings значение timings.data()
27517 Вызывает getDispatcher()->vkGetLatencyTimingsNV( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<VkGetLatencyMarkerInfoNV *>( &latencyMarkerInfo ) )
27520 Возвращает timings
```

<a id="sym-1954541"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::notifyOutOfBandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27524 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::notifyOutOfBandNV(const OutOfBandQueueTypeInfoNV & queueTypeInfo) const
```

Границы Ctags · строки 27524–27529

```
27526 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueNotifyOutOfBandNV && "Function <vkQueueNotifyOutOfBandNV> requires <VK_NV_low_latency2>" )
27528 Вызывает getDispatcher()->vkQueueNotifyOutOfBandNV( static_cast<VkQueue>( m_queue ), reinterpret_cast<const VkOutOfBandQueueTypeInfoNV *>( &queueTypeInfo ) )
```

<a id="sym-1954542"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27536 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CooperativeMatrixPropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesKHR() const
```

AST · строки 27536–27562

```
27538 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR && "Function <vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR> requires <VK_KHR_cooperative_matrix>" )
27541 Объявляет — std::vector<CooperativeMatrixPropertiesKHR> properties;
27542 Объявляет — uint32_t propertyCount;
27543 Объявляет — Result result;
27544 Тело цикла — do
27546   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
27548   Если ( ( result == Result::eSuccess ) && propertyCount )
27550     Вызывает properties.resize( propertyCount )
27551     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkCooperativeMatrixPropertiesKHR *>( properties.data() ) ) )
27544 Условие продолжения — ( result == Result::eIncomplete )
27555 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getCooperativeMatrixPropertiesKHR" )
27556 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
27557 Если ( propertyCount < properties.size() )
27559   Вызывает properties.resize( propertyCount )
27561 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954543"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelinesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27569 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelinesARM(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<DataGraphPipelineCreateInfoARM> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27569–27597

```
27574 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDataGraphPipelinesARM && "Function <vkCreateDataGraphPipelinesARM> requires <VK_ARM_data_graph>" )
27576 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Pipeline> pipelines( createInfos.size() );
27577 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDataGraphPipelinesARM( static_cast<VkDevice>( m_device ), deferredOperation ? static_cast<VkDeferredOperationKHR>( **deferredOperation ) : 0, pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, createInfos.size(), reinterpret_cast<const VkDataGraphPipelineCreateInfoARM *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( pipelines.data() ) ) );
27585 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDataGraphPipelinesARM", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
27587 Объявляет — std::vector<Pipeline> pipelinesRAII;
27588 Если ( result == Result::eSuccess )
27590   Вызывает pipelinesRAII.reserve( pipelines.size() )
27591   Перебор — for ( auto & pipeline : pipelines )
27593     Вызывает pipelinesRAII.emplace_back( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result )
27596 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelinesRAII ) )
```

<a id="sym-1954544"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27602 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineARM(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,DataGraphPipelineCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27602–27621

```
27607 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDataGraphPipelinesARM && "Function <vkCreateDataGraphPipelinesARM> requires <VK_ARM_data_graph>" )
27609 Объявляет — VULKAN_HPP_NAMESPACE::Pipeline pipeline;
27610 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDataGraphPipelinesARM( static_cast<VkDevice>( m_device ), deferredOperation ? static_cast<VkDeferredOperationKHR>( **deferredOperation ) : 0, pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, 1, reinterpret_cast<const VkDataGraphPipelineCreateInfoARM *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( &pipeline ) ) );
27618 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDataGraphPipelineARM", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
27620 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Pipeline( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result ) )
```

<a id="sym-1954545"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27626 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DataGraphPipelineSessionARM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineSessionARM(DataGraphPipelineSessionCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 27626–27641

```
27629 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDataGraphPipelineSessionARM && "Function <vkCreateDataGraphPipelineSessionARM> requires <VK_ARM_data_graph>" )
27632 Объявляет — VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM session;
27633 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDataGraphPipelineSessionARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineSessionCreateInfoARM *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDataGraphPipelineSessionARM *>( &session ) ) );
27638 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDataGraphPipelineSessionARM" )
27639 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DataGraphPipelineSessionARM( *this, *reinterpret_cast<VkDataGraphPipelineSessionARM *>( &session ), allocator ) )
```

<a id="sym-1954546"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionBindPointRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27646 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataGraphPipelineSessionBindPointRequirementARM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionBindPointRequirementsARM(const DataGraphPipelineSessionBindPointRequirementsInfoARM & info) const
```

AST · строки 27646–27678

```
27648 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDataGraphPipelineSessionBindPointRequirementsARM && "Function <vkGetDataGraphPipelineSessionBindPointRequirementsARM> requires <VK_ARM_data_graph>" )
27651 Объявляет — std::vector<DataGraphPipelineSessionBindPointRequirementARM> bindPointRequirements;
27652 Объявляет — uint32_t bindPointRequirementCount;
27653 Объявляет — Result result;
27654 Тело цикла — do
27656   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDataGraphPipelineSessionBindPointRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineSessionBindPointRequirementsInfoARM *>( &info ), &bindPointRequirementCount, nullptr ) )
27661   Если ( ( result == Result::eSuccess ) && bindPointRequirementCount )
27663     Вызывает bindPointRequirements.resize( bindPointRequirementCount )
27664     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDataGraphPipelineSessionBindPointRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineSessionBindPointRequirementsInfoARM *>( &info ), &bindPointRequirementCount, reinterpret_cast<VkDataGraphPipelineSessionBindPointRequirementARM *>( bindPointRequirements.data() ) ) )
27654 Условие продолжения — ( result == Result::eIncomplete )
27671 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getDataGraphPipelineSessionBindPointRequirementsARM" )
27672 Вызывает VULKAN_HPP_ASSERT( bindPointRequirementCount <= bindPointRequirements.size() )
27673 Если ( bindPointRequirementCount < bindPointRequirements.size() )
27675   Вызывает bindPointRequirements.resize( bindPointRequirementCount )
27677 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( bindPointRequirements ) )
```

<a id="sym-1954547"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27683 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM(const DataGraphPipelineSessionMemoryRequirementsInfoARM & info) const
```

AST · строки 27683–27695

```
27685 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDataGraphPipelineSessionMemoryRequirementsARM && "Function <vkGetDataGraphPipelineSessionMemoryRequirementsARM> requires <VK_ARM_data_graph>" )
27688 Объявляет — MemoryRequirements2 memoryRequirements;
27689 Вызывает getDispatcher()->vkGetDataGraphPipelineSessionMemoryRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineSessionMemoryRequirementsInfoARM *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
27694 Возвращает memoryRequirements
```

<a id="sym-1954548"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27701 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM(const DataGraphPipelineSessionMemoryRequirementsInfoARM & info) const
```

AST · строки 27701–27714

```
27703 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDataGraphPipelineSessionMemoryRequirementsARM && "Function <vkGetDataGraphPipelineSessionMemoryRequirementsARM> requires <VK_ARM_data_graph>" )
27706 Объявляет — StructureChain<X, Y, Z...> structureChain;
27707 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
27708 Вызывает getDispatcher()->vkGetDataGraphPipelineSessionMemoryRequirementsARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineSessionMemoryRequirementsInfoARM *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
27713 Возвращает structureChain
```

<a id="sym-1954549"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindDataGraphPipelineSessionMemoryARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27719 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindDataGraphPipelineSessionMemoryARM(ArrayProxy<const BindDataGraphPipelineSessionMemoryInfoARM> const & bindInfos) const
```

AST · строки 27719–27729

```
27721 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindDataGraphPipelineSessionMemoryARM && "Function <vkBindDataGraphPipelineSessionMemoryARM> requires <VK_ARM_data_graph>" )
27724 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindDataGraphPipelineSessionMemoryARM( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindDataGraphPipelineSessionMemoryInfoARM *>( bindInfos.data() ) ) );
27726 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindDataGraphPipelineSessionMemoryARM" )
27728 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1954550"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchDataGraphARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27732 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchDataGraphARM(VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM session,Optional<const DataGraphPipelineDispatchInfoARM> info) const
```

Границы Ctags · строки 27732–27740

```
27735 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchDataGraphARM && "Function <vkCmdDispatchDataGraphARM> requires <VK_ARM_data_graph>" )
27737 Вызывает getDispatcher()->vkCmdDispatchDataGraphARM( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkDataGraphPipelineSessionARM>( session ), reinterpret_cast<const VkDataGraphPipelineDispatchInfoARM *>( info.get() ) )
```

<a id="sym-1954551"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineAvailablePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27745 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DataGraphPipelinePropertyARM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineAvailablePropertiesARM(const DataGraphPipelineInfoARM & pipelineInfo) const
```

AST · строки 27745–27774

```
27747 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDataGraphPipelineAvailablePropertiesARM && "Function <vkGetDataGraphPipelineAvailablePropertiesARM> requires <VK_ARM_data_graph>" )
27750 Объявляет — std::vector<DataGraphPipelinePropertyARM> properties;
27751 Объявляет — uint32_t propertiesCount;
27752 Объявляет — Result result;
27753 Тело цикла — do
27755   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDataGraphPipelineAvailablePropertiesARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineInfoARM *>( &pipelineInfo ), &propertiesCount, nullptr ) )
27757   Если ( ( result == Result::eSuccess ) && propertiesCount )
27759     Вызывает properties.resize( propertiesCount )
27760     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetDataGraphPipelineAvailablePropertiesARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineInfoARM *>( &pipelineInfo ), &propertiesCount, reinterpret_cast<VkDataGraphPipelinePropertyARM *>( properties.data() ) ) )
27753 Условие продолжения — ( result == Result::eIncomplete )
27767 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getDataGraphPipelineAvailablePropertiesARM" )
27768 Вызывает VULKAN_HPP_ASSERT( propertiesCount <= properties.size() )
27769 Если ( propertiesCount < properties.size() )
27771   Вызывает properties.resize( propertiesCount )
27773 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954552"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelinePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27779 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelinePropertiesARM(const DataGraphPipelineInfoARM * pPipelineInfo,uint32_t propertiesCount,DataGraphPipelinePropertyQueryResultARM * pProperties) const
```

AST · строки 27779–27790

```
27783 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDataGraphPipelinePropertiesARM && "Function <vkGetDataGraphPipelinePropertiesARM> requires <VK_ARM_data_graph>" )
27785 Возвращает static_cast<Result>( getDispatcher()->vkGetDataGraphPipelinePropertiesARM( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDataGraphPipelineInfoARM *>( pPipelineInfo ), propertiesCount, reinterpret_cast<VkDataGraphPipelinePropertyQueryResultARM *>( pProperties ) ) )
```

<a id="sym-1954553"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27795 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<QueueFamilyDataGraphPropertiesARM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphPropertiesARM(uint32_t queueFamilyIndex) const
```

AST · строки 27795–27824

```
27797 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyDataGraphPropertiesARM && "Function <vkGetPhysicalDeviceQueueFamilyDataGraphPropertiesARM> requires <VK_ARM_data_graph>" )
27800 Объявляет — std::vector<QueueFamilyDataGraphPropertiesARM> queueFamilyDataGraphProperties;
27801 Объявляет — uint32_t queueFamilyDataGraphPropertyCount;
27802 Объявляет — Result result;
27803 Тело цикла — do
27805   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceQueueFamilyDataGraphPropertiesARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &queueFamilyDataGraphPropertyCount, nullptr ) )
27807   Если ( ( result == Result::eSuccess ) && queueFamilyDataGraphPropertyCount )
27809     Вызывает queueFamilyDataGraphProperties.resize( queueFamilyDataGraphPropertyCount )
27810     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceQueueFamilyDataGraphPropertiesARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &queueFamilyDataGraphPropertyCount, reinterpret_cast<VkQueueFamilyDataGraphPropertiesARM *>( queueFamilyDataGraphProperties.data() ) ) )
27803 Условие продолжения — ( result == Result::eIncomplete )
27817 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getQueueFamilyDataGraphPropertiesARM" )
27818 Вызывает VULKAN_HPP_ASSERT( queueFamilyDataGraphPropertyCount <= queueFamilyDataGraphProperties.size() )
27819 Если ( queueFamilyDataGraphPropertyCount < queueFamilyDataGraphProperties.size() )
27821   Вызывает queueFamilyDataGraphProperties.resize( queueFamilyDataGraphPropertyCount )
27823 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( queueFamilyDataGraphProperties ) )
```

<a id="sym-1954554"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphProcessingEnginePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27829 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE QueueFamilyDataGraphProcessingEnginePropertiesARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphProcessingEnginePropertiesARM(const PhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM & queueFamilyDataGraphProcessingEngineInfo) const
```

AST · строки 27829–27842

```
27832 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM && "Function <vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM> requires <VK_ARM_data_graph>" )
27835 Объявляет — QueueFamilyDataGraphProcessingEnginePropertiesARM queueFamilyDataGraphProcessingEngineProperties;
27836 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM *>( &queueFamilyDataGraphProcessingEngineInfo ), reinterpret_cast<VkQueueFamilyDataGraphProcessingEnginePropertiesARM *>( &queueFamilyDataGraphProcessingEngineProperties ) )
27841 Возвращает queueFamilyDataGraphProcessingEngineProperties
```

<a id="sym-1954555"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAttachmentFeedbackLoopEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27848 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAttachmentFeedbackLoopEnableEXT(ImageAspectFlags aspectMask) const
```

Границы Ctags · строки 27848–27855

```
27850 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetAttachmentFeedbackLoopEnableEXT && "Function <vkCmdSetAttachmentFeedbackLoopEnableEXT> requires <VK_EXT_attachment_feedback_loop_dynamic_state>" )
27853 Вызывает getDispatcher()->vkCmdSetAttachmentFeedbackLoopEnableEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImageAspectFlags>( aspectMask ) )
```

<a id="sym-1954556"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27861 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX(const struct _screen_buffer * buffer,ScreenBufferPropertiesQNX * pProperties) const
```

AST · строки 27861–27868

```
27864 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetScreenBufferPropertiesQNX && "Function <vkGetScreenBufferPropertiesQNX> requires <VK_QNX_external_memory_screen_buffer>" )
27866 Возвращает static_cast<Result>( getDispatcher()->vkGetScreenBufferPropertiesQNX( static_cast<VkDevice>( m_device ), buffer, reinterpret_cast<VkScreenBufferPropertiesQNX *>( pProperties ) ) )
```

<a id="sym-1954557"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27873 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ScreenBufferPropertiesQNX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX(const struct _screen_buffer & buffer) const
```

AST · строки 27873–27884

```
27875 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetScreenBufferPropertiesQNX && "Function <vkGetScreenBufferPropertiesQNX> requires <VK_QNX_external_memory_screen_buffer>" )
27878 Объявляет — ScreenBufferPropertiesQNX properties;
27879 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetScreenBufferPropertiesQNX( static_cast<VkDevice>( m_device ), &buffer, reinterpret_cast<VkScreenBufferPropertiesQNX *>( &properties ) ) );
27881 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getScreenBufferPropertiesQNX" )
27883 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954558"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27890 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX(const struct _screen_buffer & buffer) const
```

AST · строки 27890–27902

```
27892 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetScreenBufferPropertiesQNX && "Function <vkGetScreenBufferPropertiesQNX> requires <VK_QNX_external_memory_screen_buffer>" )
27895 Объявляет — StructureChain<X, Y, Z...> structureChain;
27896 Объявляет — ScreenBufferPropertiesQNX & properties = structureChain.template get<ScreenBufferPropertiesQNX>();
27897 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetScreenBufferPropertiesQNX( static_cast<VkDevice>( m_device ), &buffer, reinterpret_cast<VkScreenBufferPropertiesQNX *>( &properties ) ) );
27899 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getScreenBufferPropertiesQNX" )
27901 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1954559"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27908 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleKHR(uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

Границы Ctags · строки 27908–27914

```
27910 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLineStippleKHR && "Function <vkCmdSetLineStippleKHR> requires <VK_EXT_line_rasterization> or <VK_KHR_line_rasterization> or <VK_VERSION_1_4>" )
27913 Вызывает getDispatcher()->vkCmdSetLineStippleKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), lineStippleFactor, lineStipplePattern )
```

<a id="sym-1954560"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27920 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<TimeDomainKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsKHR() const
```

Границы Ctags · строки 27920–27947

```
27922 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceCalibrateableTimeDomainsKHR && "Function <vkGetPhysicalDeviceCalibrateableTimeDomainsKHR> requires <VK_EXT_calibrated_timestamps> or <VK_KHR_calibrated_timestamps>" )
27926 Объявляет — std::vector<TimeDomainKHR> timeDomains;
27927 Объявляет — uint32_t timeDomainCount;
27928 Объявляет — Result result;
27929 Тело цикла — do
27931   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCalibrateableTimeDomainsKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &timeDomainCount, nullptr ) )
27933   Если ( ( result == Result::eSuccess ) && timeDomainCount )
27935     Вызывает timeDomains.resize( timeDomainCount )
27936     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCalibrateableTimeDomainsKHR( static_cast<VkPhysicalDevice>( m_physicalDevice ), &timeDomainCount, reinterpret_cast<VkTimeDomainKHR *>( timeDomains.data() ) ) )
27929 Условие продолжения — ( result == Result::eIncomplete )
27940 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getCalibrateableTimeDomainsKHR" )
27941 Вызывает VULKAN_HPP_ASSERT( timeDomainCount <= timeDomains.size() )
27942 Если ( timeDomainCount < timeDomains.size() )
27944   Вызывает timeDomains.resize( timeDomainCount )
27946 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( timeDomains ) )
```

<a id="sym-1954561"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27952 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<std::vector<uint64_t>,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsKHR(ArrayProxy<const CalibratedTimestampInfoKHR> const & timestampInfos) const
```

AST · строки 27952–27969

```
27954 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetCalibratedTimestampsKHR && "Function <vkGetCalibratedTimestampsKHR> requires <VK_EXT_calibrated_timestamps> or <VK_KHR_calibrated_timestamps>" )
27957 Объявляет — std::pair<std::vector<uint64_t>, uint64_t> data_( std::piecewise_construct, std::forward_as_tuple( timestampInfos.size() ), std::forward_as_tuple( 0 ) );
27958 Объявляет — std::vector<uint64_t> & timestamps = data_.first;
27959 Объявляет — uint64_t & maxDeviation = data_.second;
27960 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetCalibratedTimestampsKHR( static_cast<VkDevice>( m_device ), timestampInfos.size(), reinterpret_cast<const VkCalibratedTimestampInfoKHR *>( timestampInfos.data() ), timestamps.data(), &maxDeviation ) );
27966 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getCalibratedTimestampsKHR" )
27968 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954562"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27974 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<uint64_t,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampKHR(const CalibratedTimestampInfoKHR & timestampInfo) const
```

AST · строки 27974–27987

```
27976 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetCalibratedTimestampsKHR && "Function <vkGetCalibratedTimestampsKHR> requires <VK_EXT_calibrated_timestamps> or <VK_KHR_calibrated_timestamps>" )
27979 Объявляет — std::pair<uint64_t, uint64_t> data_;
27980 Объявляет — uint64_t & timestamp = data_.first;
27981 Объявляет — uint64_t & maxDeviation = data_.second;
27982 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetCalibratedTimestampsKHR( static_cast<VkDevice>( m_device ), 1, reinterpret_cast<const VkCalibratedTimestampInfoKHR *>( &timestampInfo ), &timestamp, &maxDeviation ) );
27984 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getCalibratedTimestampKHR" )
27986 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954563"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 27992 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR(const BindDescriptorSetsInfo & bindDescriptorSetsInfo) const
```

Границы Ctags · строки 27992–27999

```
27994 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindDescriptorSets2KHR && "Function <vkCmdBindDescriptorSets2KHR> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
27997 Вызывает getDispatcher()->vkCmdBindDescriptorSets2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBindDescriptorSetsInfo *>( &bindDescriptorSetsInfo ) )
```

<a id="sym-1954564"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28002 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2KHR(const PushConstantsInfo & pushConstantsInfo) const
```

Границы Ctags · строки 28002–28008

```
28004 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushConstants2KHR && "Function <vkCmdPushConstants2KHR> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
28006 Вызывает getDispatcher()->vkCmdPushConstants2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushConstantsInfo *>( &pushConstantsInfo ) )
```

<a id="sym-1954565"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28011 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR(const PushDescriptorSetInfo & pushDescriptorSetInfo) const
```

Границы Ctags · строки 28011–28018

```
28013 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSet2KHR && "Function <vkCmdPushDescriptorSet2KHR> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
28016 Вызывает getDispatcher()->vkCmdPushDescriptorSet2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushDescriptorSetInfo *>( &pushDescriptorSetInfo ) )
```

<a id="sym-1954566"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28023 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR(const PushDescriptorSetWithTemplateInfo & pushDescriptorSetWithTemplateInfo) const
```

AST · строки 28023–28030

```
28025 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushDescriptorSetWithTemplate2KHR && "Function <vkCmdPushDescriptorSetWithTemplate2KHR> requires <VK_KHR_maintenance6> or <VK_VERSION_1_4>" )
28028 Вызывает getDispatcher()->vkCmdPushDescriptorSetWithTemplate2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkPushDescriptorSetWithTemplateInfo *>( &pushDescriptorSetWithTemplateInfo ) )
```

<a id="sym-1954567"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28035 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT(const SetDescriptorBufferOffsetsInfoEXT & setDescriptorBufferOffsetsInfo) const
```

AST · строки 28035–28042

```
28037 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDescriptorBufferOffsets2EXT && "Function <vkCmdSetDescriptorBufferOffsets2EXT> requires <VK_KHR_maintenance6>" )
28040 Вызывает getDispatcher()->vkCmdSetDescriptorBufferOffsets2EXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkSetDescriptorBufferOffsetsInfoEXT *>( &setDescriptorBufferOffsetsInfo ) )
```

<a id="sym-1954568"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28046 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT(const BindDescriptorBufferEmbeddedSamplersInfoEXT & bindDescriptorBufferEmbeddedSamplersInfo) const
```

Границы Ctags · строки 28046–28055

```
28049 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindDescriptorBufferEmbeddedSamplers2EXT && "Function <vkCmdBindDescriptorBufferEmbeddedSamplers2EXT> requires <VK_KHR_maintenance6>" )
28052 Вызывает getDispatcher()->vkCmdBindDescriptorBufferEmbeddedSamplers2EXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBindDescriptorBufferEmbeddedSamplersInfoEXT *>( &bindDescriptorBufferEmbeddedSamplersInfo ) )
```

<a id="sym-1954569"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTileMemoryQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28060 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTileMemoryQCOM(Optional<const TileMemoryBindInfoQCOM> tileMemoryBindInfo) const
```

Границы Ctags · строки 28060–28066

```
28062 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindTileMemoryQCOM && "Function <vkCmdBindTileMemoryQCOM> requires <VK_QCOM_tile_memory_heap>" )
28064 Вызывает getDispatcher()->vkCmdBindTileMemoryQCOM( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkTileMemoryBindInfoQCOM *>( tileMemoryBindInfo.get() ) )
```

<a id="sym-1954570"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28071 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR(const CopyMemoryIndirectInfoKHR & copyMemoryIndirectInfo) const
```

Границы Ctags · строки 28071–28077

```
28073 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMemoryIndirectKHR && "Function <vkCmdCopyMemoryIndirectKHR> requires <VK_KHR_copy_memory_indirect>" )
28075 Вызывает getDispatcher()->vkCmdCopyMemoryIndirectKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyMemoryIndirectInfoKHR *>( &copyMemoryIndirectInfo ) )
```

<a id="sym-1954571"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28082 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR(const CopyMemoryToImageIndirectInfoKHR & copyMemoryToImageIndirectInfo) const
```

AST · строки 28082–28089

```
28084 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyMemoryToImageIndirectKHR && "Function <vkCmdCopyMemoryToImageIndirectKHR> requires <VK_KHR_copy_memory_indirect>" )
28087 Вызывает getDispatcher()->vkCmdCopyMemoryToImageIndirectKHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyMemoryToImageIndirectInfoKHR *>( &copyMemoryToImageIndirectInfo ) )
```

<a id="sym-1954572"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28094 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryEXT(const DecompressMemoryInfoEXT & decompressMemoryInfoEXT) const
```

Границы Ctags · строки 28094–28100

```
28096 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDecompressMemoryEXT && "Function <vkCmdDecompressMemoryEXT> requires <VK_EXT_memory_decompression>" )
28098 Вызывает getDispatcher()->vkCmdDecompressMemoryEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDecompressMemoryInfoEXT *>( &decompressMemoryInfoEXT ) )
```

<a id="sym-1954573"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28104 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountEXT(MemoryDecompressionMethodFlagsEXT decompressionMethod,DeviceAddress indirectCommandsAddress,DeviceAddress indirectCommandsCountAddress,uint32_t maxDecompressionCount,uint32_t stride) const
```

AST · строки 28104–28119

```
28110 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDecompressMemoryIndirectCountEXT && "Function <vkCmdDecompressMemoryIndirectCountEXT> requires <VK_EXT_memory_decompression>" )
28113 Вызывает getDispatcher()->vkCmdDecompressMemoryIndirectCountEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkMemoryDecompressionMethodFlagsEXT>( decompressionMethod ), static_cast<VkDeviceAddress>( indirectCommandsAddress ), static_cast<VkDeviceAddress>( indirectCommandsCountAddress ), maxDecompressionCount, stride )
```

<a id="sym-1954574"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28126 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ExternalComputeQueueNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExternalComputeQueueNV(ExternalComputeQueueCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 28126–28141

```
28129 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateExternalComputeQueueNV && "Function <vkCreateExternalComputeQueueNV> requires <VK_NV_external_compute_queue>" )
28132 Объявляет — VULKAN_HPP_NAMESPACE::ExternalComputeQueueNV externalQueue;
28133 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateExternalComputeQueueNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkExternalComputeQueueCreateInfoNV *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkExternalComputeQueueNV *>( &externalQueue ) ) );
28138 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createExternalComputeQueueNV" )
28139 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, ExternalComputeQueueNV( *this, *reinterpret_cast<VkExternalComputeQueueNV *>( &externalQueue ), allocator ) )
```

<a id="sym-1954575"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28146 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::pair<ExternalComputeQueueDataParamsNV,DataType> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getData() const
```

Границы Ctags · строки 28146–28158

```
28148 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetExternalComputeQueueDataNV && "Function <vkGetExternalComputeQueueDataNV> requires <VK_NV_external_compute_queue>" )
28151 Объявляет — std::pair<ExternalComputeQueueDataParamsNV, DataType> data_;
28152 Объявляет — ExternalComputeQueueDataParamsNV & arams = data_.first;
28153 Объявляет — DataType & data = data_.second;
28154 Вызывает getDispatcher()->vkGetExternalComputeQueueDataNV( static_cast<VkExternalComputeQueueNV>( m_externalComputeQueueNV ), reinterpret_cast<VkExternalComputeQueueDataParamsNV *>( &arams ), &data )
28157 Возвращает data_
```

<a id="sym-1954576"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getClusterAccelerationStructureBuildSizesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28165 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE AccelerationStructureBuildSizesInfoKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getClusterAccelerationStructureBuildSizesNV(const ClusterAccelerationStructureInputInfoNV & info) const
```

AST · строки 28165–28176

```
28167 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetClusterAccelerationStructureBuildSizesNV && "Function <vkGetClusterAccelerationStructureBuildSizesNV> requires <VK_NV_cluster_acceleration_structure>" )
28170 Объявляет — AccelerationStructureBuildSizesInfoKHR sizeInfo;
28171 Вызывает getDispatcher()->vkGetClusterAccelerationStructureBuildSizesNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkClusterAccelerationStructureInputInfoNV *>( &info ), reinterpret_cast<VkAccelerationStructureBuildSizesInfoKHR *>( &sizeInfo ) )
28175 Возвращает sizeInfo
```

<a id="sym-1954577"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28181 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV(const ClusterAccelerationStructureCommandsInfoNV & commandInfos) const
```

AST · строки 28181–28188

```
28183 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBuildClusterAccelerationStructureIndirectNV && "Function <vkCmdBuildClusterAccelerationStructureIndirectNV> requires <VK_NV_cluster_acceleration_structure>" )
28186 Вызывает getDispatcher()->vkCmdBuildClusterAccelerationStructureIndirectNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkClusterAccelerationStructureCommandsInfoNV *>( &commandInfos ) )
```

<a id="sym-1954578"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPartitionedAccelerationStructuresBuildSizesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28195 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE AccelerationStructureBuildSizesInfoKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPartitionedAccelerationStructuresBuildSizesNV(const PartitionedAccelerationStructureInstancesInputNV & info) const
```

AST · строки 28195–28207

```
28197 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPartitionedAccelerationStructuresBuildSizesNV && "Function <vkGetPartitionedAccelerationStructuresBuildSizesNV> requires <VK_NV_partitioned_acceleration_structure>" )
28200 Объявляет — AccelerationStructureBuildSizesInfoKHR sizeInfo;
28201 Вызывает getDispatcher()->vkGetPartitionedAccelerationStructuresBuildSizesNV( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPartitionedAccelerationStructureInstancesInputNV *>( &info ), reinterpret_cast<VkAccelerationStructureBuildSizesInfoKHR *>( &sizeInfo ) )
28206 Возвращает sizeInfo
```

<a id="sym-1954579"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28212 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV(const BuildPartitionedAccelerationStructureInfoNV & buildInfo) const
```

AST · строки 28212–28219

```
28214 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBuildPartitionedAccelerationStructuresNV && "Function <vkCmdBuildPartitionedAccelerationStructuresNV> requires <VK_NV_partitioned_acceleration_structure>" )
28217 Вызывает getDispatcher()->vkCmdBuildPartitionedAccelerationStructuresNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBuildPartitionedAccelerationStructureInfoNV *>( &buildInfo ) )
```

<a id="sym-1954580"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28226 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT(const GeneratedCommandsMemoryRequirementsInfoEXT & info) const
```

AST · строки 28226–28237

```
28228 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsEXT && "Function <vkGetGeneratedCommandsMemoryRequirementsEXT> requires <VK_EXT_device_generated_commands>" )
28231 Объявляет — MemoryRequirements2 memoryRequirements;
28232 Вызывает getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoEXT *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
28236 Возвращает memoryRequirements
```

<a id="sym-1954581"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28243 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT(const GeneratedCommandsMemoryRequirementsInfoEXT & info) const
```

AST · строки 28243–28255

```
28245 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsEXT && "Function <vkGetGeneratedCommandsMemoryRequirementsEXT> requires <VK_EXT_device_generated_commands>" )
28248 Объявляет — StructureChain<X, Y, Z...> structureChain;
28249 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
28250 Вызывает getDispatcher()->vkGetGeneratedCommandsMemoryRequirementsEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoEXT *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
28254 Возвращает structureChain
```

<a id="sym-1954582"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28259 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT(const GeneratedCommandsInfoEXT & generatedCommandsInfo,VULKAN_HPP_NAMESPACE::CommandBuffer stateCommandBuffer) const
```

Границы Ctags · строки 28259–28268

```
28262 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPreprocessGeneratedCommandsEXT && "Function <vkCmdPreprocessGeneratedCommandsEXT> requires <VK_EXT_device_generated_commands>" )
28265 Вызывает getDispatcher()->vkCmdPreprocessGeneratedCommandsEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkGeneratedCommandsInfoEXT *>( &generatedCommandsInfo ), static_cast<VkCommandBuffer>( stateCommandBuffer ) )
```

<a id="sym-1954583"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28272 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT(Bool32 isPreprocessed,const GeneratedCommandsInfoEXT & generatedCommandsInfo) const
```

Границы Ctags · строки 28272–28281

```
28275 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdExecuteGeneratedCommandsEXT && "Function <vkCmdExecuteGeneratedCommandsEXT> requires <VK_EXT_device_generated_commands>" )
28278 Вызывает getDispatcher()->vkCmdExecuteGeneratedCommandsEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( isPreprocessed ), reinterpret_cast<const VkGeneratedCommandsInfoEXT *>( &generatedCommandsInfo ) )
```

<a id="sym-1954584"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28286 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<IndirectCommandsLayoutEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutEXT(IndirectCommandsLayoutCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 28286–28301

```
28289 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateIndirectCommandsLayoutEXT && "Function <vkCreateIndirectCommandsLayoutEXT> requires <VK_EXT_device_generated_commands>" )
28292 Объявляет — VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutEXT indirectCommandsLayout;
28293 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateIndirectCommandsLayoutEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkIndirectCommandsLayoutEXT *>( &indirectCommandsLayout ) ) );
28298 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createIndirectCommandsLayoutEXT" )
28299 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, IndirectCommandsLayoutEXT( *this, *reinterpret_cast<VkIndirectCommandsLayoutEXT *>( &indirectCommandsLayout ), allocator ) )
```

<a id="sym-1954585"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28306 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<IndirectExecutionSetEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectExecutionSetEXT(IndirectExecutionSetCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 28306–28321

```
28309 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateIndirectExecutionSetEXT && "Function <vkCreateIndirectExecutionSetEXT> requires <VK_EXT_device_generated_commands>" )
28312 Объявляет — VULKAN_HPP_NAMESPACE::IndirectExecutionSetEXT indirectExecutionSet;
28313 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateIndirectExecutionSetEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkIndirectExecutionSetCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkIndirectExecutionSetEXT *>( &indirectExecutionSet ) ) );
28318 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createIndirectExecutionSetEXT" )
28319 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, IndirectExecutionSetEXT( *this, *reinterpret_cast<VkIndirectExecutionSetEXT *>( &indirectExecutionSet ), allocator ) )
```

<a id="sym-1954586"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updatePipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28326 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updatePipeline(ArrayProxy<const WriteIndirectExecutionSetPipelineEXT> const & executionSetWrites) const
```

AST · строки 28326–28335

```
28328 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUpdateIndirectExecutionSetPipelineEXT && "Function <vkUpdateIndirectExecutionSetPipelineEXT> requires <VK_EXT_device_generated_commands>" )
28331 Вызывает getDispatcher()->vkUpdateIndirectExecutionSetPipelineEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( m_indirectExecutionSetEXT ), executionSetWrites.size(), reinterpret_cast<const VkWriteIndirectExecutionSetPipelineEXT *>( executionSetWrites.data() ) )
```

<a id="sym-1954587"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updateShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28340 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updateShader(ArrayProxy<const WriteIndirectExecutionSetShaderEXT> const & executionSetWrites) const
```

AST · строки 28340–28349

```
28342 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUpdateIndirectExecutionSetShaderEXT && "Function <vkUpdateIndirectExecutionSetShaderEXT> requires <VK_EXT_device_generated_commands>" )
28345 Вызывает getDispatcher()->vkUpdateIndirectExecutionSetShaderEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( m_indirectExecutionSetEXT ), executionSetWrites.size(), reinterpret_cast<const VkWriteIndirectExecutionSetShaderEXT *>( executionSetWrites.data() ) )
```

<a id="sym-1954588"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createSurfaceOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28356 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::createSurfaceOHOS(SurfaceCreateInfoOHOS const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 28356–28368

```
28359 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSurfaceOHOS && "Function <vkCreateSurfaceOHOS> requires <VK_OHOS_surface>" )
28361 Объявляет — VULKAN_HPP_NAMESPACE::SurfaceKHR surface;
28362 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSurfaceOHOS( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkSurfaceCreateInfoOHOS *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
28366 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::createSurfaceOHOS" )
28367 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SurfaceKHR( *this, *reinterpret_cast<VkSurfaceKHR *>( &surface ), allocator ) )
```

<a id="sym-1954589"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28376 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV() const
```

AST · строки 28376–28405

```
28378 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV && "Function <vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV> requires <VK_NV_cooperative_matrix2>" )
28381 Объявляет — std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV> properties;
28382 Объявляет — uint32_t propertyCount;
28383 Объявляет — Result result;
28384 Тело цикла — do
28386   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
28388   Если ( ( result == Result::eSuccess ) && propertyCount )
28390     Вызывает properties.resize( propertyCount )
28391     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkCooperativeMatrixFlexibleDimensionsPropertiesNV *>( properties.data() ) ) )
28384 Условие продолжения — ( result == Result::eIncomplete )
28397 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV" )
28399 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
28400 Если ( propertyCount < properties.size() )
28402   Вызывает properties.resize( propertyCount )
28404 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1954590"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28412 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandleEXT(const MemoryGetMetalHandleInfoEXT & getMetalHandleInfo) const
```

AST · строки 28412–28422

```
28414 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryMetalHandleEXT && "Function <vkGetMemoryMetalHandleEXT> requires <VK_EXT_external_memory_metal>" )
28416 Объявляет — void * handle;
28417 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryMetalHandleEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetMetalHandleInfoEXT *>( &getMetalHandleInfo ), &handle ) );
28419 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryMetalHandleEXT" )
28421 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( handle ) )
```

<a id="sym-1954591"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28428 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MemoryMetalHandlePropertiesEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT(ExternalMemoryHandleTypeFlagBits handleType,HandleType const & handle) const
```

AST · строки 28428–28442

```
28430 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetMemoryMetalHandlePropertiesEXT && "Function <vkGetMemoryMetalHandlePropertiesEXT> requires <VK_EXT_external_memory_metal>" )
28433 Объявляет — MemoryMetalHandlePropertiesEXT memoryMetalHandleProperties;
28434 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetMemoryMetalHandlePropertiesEXT( static_cast<VkDevice>( m_device ), static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), reinterpret_cast<const void *>( &handle ), reinterpret_cast<VkMemoryMetalHandlePropertiesEXT *>( &memoryMetalHandleProperties ) ) );
28439 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::getMemoryMetalHandlePropertiesEXT" )
28441 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( memoryMetalHandleProperties ) )
```

<a id="sym-1954592"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28451 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<std::vector<PerformanceCounterARM>,std::vector<PerformanceCounterDescriptionARM>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM(uint32_t queueFamilyIndex) const
```

AST · строки 28451–28486

```
28453 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM && "Function <vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM> requires <VK_ARM_performance_counters_by_region>" )
28456 Объявляет — std::pair<std::vector<PerformanceCounterARM>, std::vector<PerformanceCounterDescriptionARM>> data_;
28457 Объявляет — std::vector<PerformanceCounterARM> & counters = data_.first;
28458 Объявляет — std::vector<PerformanceCounterDescriptionARM> & counterDescriptions = data_.second;
28459 Объявляет — uint32_t counterCount;
28460 Объявляет — Result result;
28461 Тело цикла — do
28463   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &counterCount, nullptr, nullptr ) )
28465   Если ( ( result == Result::eSuccess ) && counterCount )
28467     Вызывает counters.resize( counterCount )
28468     Вызывает counterDescriptions.resize( counterCount )
28469     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, &counterCount, reinterpret_cast<VkPerformanceCounterARM *>( counters.data() ), reinterpret_cast<VkPerformanceCounterDescriptionARM *>( counterDescriptions.data() ) ) )
28461 Условие продолжения — ( result == Result::eIncomplete )
28477 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM" )
28479 Вызывает VULKAN_HPP_ASSERT( counterCount <= counters.size() )
28480 Если ( counterCount < counters.size() )
28482   Вызывает counters.resize( counterCount )
28483   Вызывает counterDescriptions.resize( counterCount )
28485 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1954593"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28491 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2EXT(Optional<const RenderingEndInfoKHR> renderingEndInfo) const
```

Границы Ctags · строки 28491–28498

```
28493 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRendering2EXT && "Function <vkCmdEndRendering2EXT> requires <VK_EXT_fragment_density_map_offset> or <VK_KHR_maintenance10>" )
28496 Вызывает getDispatcher()->vkCmdEndRendering2EXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingEndInfoKHR *>( renderingEndInfo.get() ) )
```

<a id="sym-1954594"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginCustomResolveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28503 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginCustomResolveEXT(Optional<const BeginCustomResolveInfoEXT> beginCustomResolveInfo) const
```

Границы Ctags · строки 28503–28509

```
28505 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginCustomResolveEXT && "Function <vkCmdBeginCustomResolveEXT> requires <VK_EXT_custom_resolve>" )
28507 Вызывает getDispatcher()->vkCmdBeginCustomResolveEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBeginCustomResolveInfoEXT *>( beginCustomResolveInfo.get() ) )
```

<a id="sym-1954595"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28514 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2KHR(Optional<const RenderingEndInfoKHR> renderingEndInfo) const
```

Границы Ctags · строки 28514–28521

```
28516 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRendering2KHR && "Function <vkCmdEndRendering2KHR> requires <VK_EXT_fragment_density_map_offset> or <VK_KHR_maintenance10>" )
28519 Вызывает getDispatcher()->vkCmdEndRendering2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingEndInfoKHR *>( renderingEndInfo.get() ) )
```

<a id="sym-1954596"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28527 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV(const ComputeOccupancyPriorityParametersNV & parameters) const
```

Границы Ctags · строки 28527–28534

```
28529 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetComputeOccupancyPriorityNV && "Function <vkCmdSetComputeOccupancyPriorityNV> requires <VK_NV_compute_occupancy_priority>" )
28532 Вызывает getDispatcher()->vkCmdSetComputeOccupancyPriorityNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkComputeOccupancyPriorityParametersNV *>( &parameters ) )
```

<a id="sym-1954597"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::filterCppTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28541 · function

```
std::vector<typename RAIIType::CppType> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::filterCppTypes(std::vector<RAIIType> const & raiiTypes)
```

AST · строки 28541–28546

```
28543 Объявляет — std::vector<typename RAIIType::CppType> cppTypes( raiiTypes.size() );
28544 Вызывает std::transform( raiiTypes.begin(), raiiTypes.end(), cppTypes.begin(), []( RAIIType const & d ) { return *d; } )
28545 Возвращает cppTypes
```

<a id="sym-1954598"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::filterCppTypes::__anon0550675d0102

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28544 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::filterCppTypes::__anon0550675d0102( RAIIType const & d )
```

Лямбда AST · строки 28544–28544

```
28544 Захват лямбды — []
28544 Возвращает *d
```

<a id="sym-1954599"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::filterCppTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 28549 · function

```
std::vector<typename RAIIType::CppType> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::filterCppTypes(std::vector<RAIIType> const & raiiTypes,UnaryPredicate p)
```

AST · строки 28549–28560

```
28551 Объявляет — std::vector<typename RAIIType::CppType> cppTypes;
28552 Перебор — for ( auto const & t : raiiTypes )
28554   Если ( p( t ) )
28556     Вызывает cppTypes.push_back( *t )
28559 Возвращает cppTypes
```

<a id="sym-1954600"></a>

## vkCreateScreenSurfaceQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_screen.h, строка 40 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateScreenSurfaceQNX(VkInstance instance,const VkScreenSurfaceCreateInfoQNX * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954601"></a>

## vkGetPhysicalDeviceScreenPresentationSupportQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_screen.h, строка 48 · prototype

```
VKAPI_ATTR VkBool32 VKAPI_CALL vkGetPhysicalDeviceScreenPresentationSupportQNX(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex,struct _screen_window * window)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954602"></a>

## vkGetScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_screen.h, строка 103 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkGetScreenBufferPropertiesQNX(VkDevice device,const struct _screen_buffer * buffer,VkScreenBufferPropertiesQNX * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954603"></a>

## VULKAN_HPP_NAMESPACE::SharedHeader::SharedHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 87 · function

```
VULKAN_HPP_NAMESPACE::SharedHeader::SharedHeader(SharedHandle<DestructorType> parent,Deleter deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (Deleter ()))
```

AST · строки 87–91

```
88 Инициализирует — : parent( std::move( parent ) ) , deleter( std::move( deleter ) )
90 Пустое тело функции.
```

<a id="sym-1954604"></a>

## VULKAN_HPP_NAMESPACE::SharedHeader::SharedHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 100 · function

```
VULKAN_HPP_NAMESPACE::SharedHeader::SharedHeader(Deleter deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (Deleter ()))
```

AST · строки 100–100

```
100 Инициализирует — : deleter( std::move( deleter ) )
100 Пустое тело функции.
```

<a id="sym-1954605"></a>

## VULKAN_HPP_NAMESPACE::ReferenceCounter::ReferenceCounter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 112 · function

```
VULKAN_HPP_NAMESPACE::ReferenceCounter::ReferenceCounter(Args &&...control_args)
```

AST · строки 112–114

```
112 Инициализирует — : m_header( std::forward<Args>( control_args )... )
113 Пустое тело функции.
```

<a id="sym-1954606"></a>

## VULKAN_HPP_NAMESPACE::ReferenceCounter::ReferenceCounter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 116 · prototype

```
VULKAN_HPP_NAMESPACE::ReferenceCounter::ReferenceCounter(const ReferenceCounter &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1954607"></a>

## VULKAN_HPP_NAMESPACE::ReferenceCounter::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 117 · prototype

```
ReferenceCounter & VULKAN_HPP_NAMESPACE::ReferenceCounter::operator =(const ReferenceCounter &)
```

Явное объявление · строки 117–117

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1954608"></a>

## VULKAN_HPP_NAMESPACE::ReferenceCounter::addRef

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 120 · function

```
size_t VULKAN_HPP_NAMESPACE::ReferenceCounter::addRef()
```

Возвращает результат m_ref_cnt.fetch_add с аргументами  1, std::memory_order_relaxed . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–124

```
123 Возвращает m_ref_cnt.fetch_add( 1, std::memory_order_relaxed )
```

<a id="sym-1954609"></a>

## VULKAN_HPP_NAMESPACE::ReferenceCounter::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 126 · function

```
size_t VULKAN_HPP_NAMESPACE::ReferenceCounter::release()
```

Возвращает результат m_ref_cnt.fetch_sub с аргументами  1, std::memory_order_release . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–130

```
129 Возвращает m_ref_cnt.fetch_sub( 1, std::memory_order_release )
```

<a id="sym-1954610"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 143 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954611"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 146 · function

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase(HandleType handle,Args &&...control_args)
```

AST · строки 146–149

```
147 Инициализирует — : m_control( new ReferenceCounter<HeaderType>( std::forward<Args>( control_args )... ) ), m_handle( handle )
148 Пустое тело функции.
```

<a id="sym-1954612"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 151 · function

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase(const SharedHandleBase & o)
```

AST · строки 151–156

```
153 Вызывает o.addRef()
154 Записывает в m_handle значение o.m_handle
155 Записывает в m_control значение o.m_control
```

<a id="sym-1954613"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 158 · function

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::SharedHandleBase(SharedHandleBase && o)
```

AST · строки 158–164

```
159 Инициализирует — : m_control( o.m_control ) , m_handle( o.m_handle )
162 Записывает в o.m_handle значение nullptr
163 Записывает в o.m_control значение nullptr
```

<a id="sym-1954614"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 166 · function

```
SharedHandleBase & VULKAN_HPP_NAMESPACE::SharedHandleBase::operator =(const SharedHandleBase & o)
```

Границы Ctags · строки 166–170

```
168 Вызывает SharedHandleBase( o ).swap( *this )
169 Возвращает *this
```

<a id="sym-1954615"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 172 · function

```
SharedHandleBase & VULKAN_HPP_NAMESPACE::SharedHandleBase::operator =(SharedHandleBase && o)
```

Границы Ctags · строки 172–176

```
174 Вызывает SharedHandleBase( std::move( o ) ).swap( *this )
175 Возвращает *this
```

<a id="sym-1954616"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::~SharedHandleBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 178 · function

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::~SharedHandleBase()
```

AST · строки 178–191

```
182 Если ( m_control && ( m_control->release() == 1 ) )
187   Вызывает std::atomic_thread_fence( std::memory_order_acquire )
188   Вызывает ForwardType::internalDestroy( getHeader(), m_handle )
189   Операция — delete m_control
```

<a id="sym-1954617"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 194 · function

```
HandleType VULKAN_HPP_NAMESPACE::SharedHandleBase::get() const
```

Границы Ctags · строки 194–197

```
196 Возвращает m_handle
```

<a id="sym-1954618"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 199 · function

```
HandleType VULKAN_HPP_NAMESPACE::SharedHandleBase::operator *() const
```

Границы Ctags · строки 199–202

```
201 Возвращает m_handle
```

<a id="sym-1954619"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 204 · function

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::operator bool() const
```

Возвращает результат bool с аргументами  m_handle . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–207

```
206 Возвращает bool( m_handle )
```

<a id="sym-1954620"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator HandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 210 · function

```
VULKAN_HPP_NAMESPACE::SharedHandleBase::operator HandleType() const
```

Границы Ctags · строки 210–213

```
212 Возвращает m_handle
```

<a id="sym-1954621"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator ->

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 216 · function

```
const HandleType * VULKAN_HPP_NAMESPACE::SharedHandleBase::operator ->() const
```

Применяет унарный оператор & к m_handle и возвращает результат.

Границы Ctags · строки 216–219

```
218 Возвращает &m_handle
```

<a id="sym-1954622"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::operator ->

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 221 · function

```
HandleType * VULKAN_HPP_NAMESPACE::SharedHandleBase::operator ->()
```

Применяет унарный оператор & к m_handle и возвращает результат.

Границы Ctags · строки 221–224

```
223 Возвращает &m_handle
```

<a id="sym-1954623"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 226 · function

```
void VULKAN_HPP_NAMESPACE::SharedHandleBase::reset()
```

Границы Ctags · строки 226–229

```
228 Вызывает SharedHandleBase().swap( *this )
```

<a id="sym-1954624"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 231 · function

```
void VULKAN_HPP_NAMESPACE::SharedHandleBase::swap(SharedHandleBase & o)
```

AST · строки 231–235

```
233 Вызывает std::swap( m_handle, o.m_handle )
234 Вызывает std::swap( m_control, o.m_control )
```

<a id="sym-1954625"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::getDestructorType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 238 · function

```
std::enable_if<HasDestructor<T>::value,const SharedHandle<DestructorTypeOf<HandleType>> &>::type VULKAN_HPP_NAMESPACE::SharedHandleBase::getDestructorType() const
```

AST · строки 238–241

```
240 Возвращает getHeader().parent
```

<a id="sym-1954626"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::internalDestroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 245 · function

```
std::enable_if<!HasDestructor<T>::value,void>::type VULKAN_HPP_NAMESPACE::SharedHandleBase::internalDestroy(const HeaderType & control,HandleType handle)
```

Передаёт управление control.deleter.destroy с аргументами  handle . Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает control.deleter.destroy( handle )
```

<a id="sym-1954627"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::internalDestroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 251 · function

```
std::enable_if<HasDestructor<T>::value,void>::type VULKAN_HPP_NAMESPACE::SharedHandleBase::internalDestroy(const HeaderType & control,HandleType handle)
```

AST · строки 251–254

```
253 Вызывает control.deleter.destroy( control.parent.get(), handle )
```

<a id="sym-1954628"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::getHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 256 · function

```
const HeaderType & VULKAN_HPP_NAMESPACE::SharedHandleBase::getHeader() const
```

Границы Ctags · строки 256–259

```
258 Возвращает m_control->m_header
```

<a id="sym-1954629"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBase::addRef

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 262 · function

```
void VULKAN_HPP_NAMESPACE::SharedHandleBase::addRef() const
```

Границы Ctags · строки 262–266

```
264 Если ( m_control )
265   Вызывает m_control->addRef()
```

<a id="sym-1954630"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 282 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954631"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 285 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(HandleType handle,SharedHandle<DestructorTypeOf<HandleType>> parent,DeleterType deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (DeleterType ()))
```

AST · строки 285–290

```
288 Инициализирует — : BaseType( handle, std::move( parent ), std::move( deleter ) )
289 Пустое тело функции.
```

<a id="sym-1954632"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 295 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(HandleType handle,SharedHandle<DestructorTypeOf<HandleType>> parent,SharedHandle<typename GetPoolType<HandleType>::type> pool,const Dispatcher & dispatch VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT)
```

AST · строки 295–301

```
299 Инициализирует — : BaseType( handle, std::move( parent ), DeleterType{ std::move( pool ), dispatch } )
300 Пустое тело функции.
```

<a id="sym-1954633"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 304 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(HandleType handle,DeleterType deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (DeleterType ()))
```

AST · строки 304–307

```
305 Инициализирует — : BaseType( handle, std::move( deleter ) )
306 Пустое тело функции.
```

<a id="sym-1954634"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectDestroyShared::ObjectDestroyShared

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 337 · function

```
VULKAN_HPP_NAMESPACE::detail::ObjectDestroyShared::ObjectDestroyShared(Optional<const AllocationCallbacks> allocationCallbacks VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),const Dispatcher & dispatch VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT)
```

AST · строки 337–343

```
339 Инициализирует — : m_destroy( reinterpret_cast<decltype( m_destroy )>( static_cast<DestroyFunctionPointerType>( &SelectorType::destroy ) ) ) , m_dispatch( &dispatch ) , m_allocationCallbacks( allocationCallbacks )
342 Пустое тело функции.
```

<a id="sym-1954635"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectDestroyShared::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 347 · function

```
std::enable_if<HasDestructor<T>::value,void>::type VULKAN_HPP_NAMESPACE::detail::ObjectDestroyShared::destroy(DestructorType parent,HandleType handle) const
```

AST · строки 347–351

```
349 Вызывает VULKAN_HPP_ASSERT( m_destroy && m_dispatch )
350 Вызывает ( parent.*m_destroy )( handle, m_allocationCallbacks, *m_dispatch )
```

<a id="sym-1954636"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectDestroyShared::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 354 · function

```
std::enable_if<!HasDestructor<T>::value,void>::type VULKAN_HPP_NAMESPACE::detail::ObjectDestroyShared::destroy(HandleType handle) const
```

AST · строки 354–358

```
356 Вызывает VULKAN_HPP_ASSERT( m_destroy && m_dispatch )
357 Вызывает ( handle.*m_destroy )( m_allocationCallbacks, *m_dispatch )
```

<a id="sym-1954637"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectFreeShared::ObjectFreeShared

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 374 · function

```
VULKAN_HPP_NAMESPACE::detail::ObjectFreeShared::ObjectFreeShared(Optional<const AllocationCallbacks> allocationCallbacks VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),const Dispatcher & dispatch VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT)
```

AST · строки 374–380

```
376 Инициализирует — : m_destroy( reinterpret_cast<decltype( m_destroy )>( static_cast<DestroyFunctionPointerType>( &DestructorType::free ) ) ) , m_dispatch( &dispatch ) , m_allocationCallbacks( allocationCallbacks )
379 Пустое тело функции.
```

<a id="sym-1954638"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectFreeShared::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 383 · function

```
void VULKAN_HPP_NAMESPACE::detail::ObjectFreeShared::destroy(DestructorType parent,HandleType handle) const
```

AST · строки 383–387

```
385 Вызывает VULKAN_HPP_ASSERT( m_destroy && m_dispatch )
386 Вызывает ( parent.*m_destroy )( handle, m_allocationCallbacks, *m_dispatch )
```

<a id="sym-1954639"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectReleaseShared::ObjectReleaseShared

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 403 · function

```
VULKAN_HPP_NAMESPACE::detail::ObjectReleaseShared::ObjectReleaseShared(const Dispatcher & dispatch VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT)
```

AST · строки 403–406

```
404 Инициализирует — : m_destroy( reinterpret_cast<decltype( m_destroy )>( static_cast<DestroyFunctionPointerType>( &DestructorType::release ) ) ), m_dispatch( &dispatch )
405 Пустое тело функции.
```

<a id="sym-1954640"></a>

## VULKAN_HPP_NAMESPACE::detail::ObjectReleaseShared::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 409 · function

```
void VULKAN_HPP_NAMESPACE::detail::ObjectReleaseShared::destroy(DestructorType parent,HandleType handle) const
```

AST · строки 409–413

```
411 Вызывает VULKAN_HPP_ASSERT( m_destroy && m_dispatch )
412 Вызывает ( parent.*m_destroy )( handle, *m_dispatch )
```

<a id="sym-1954641"></a>

## VULKAN_HPP_NAMESPACE::detail::PoolFreeShared::PoolFreeShared

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 432 · prototype

```
VULKAN_HPP_NAMESPACE::detail::PoolFreeShared::PoolFreeShared()
```

Явное объявление · строки 432–432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954642"></a>

## VULKAN_HPP_NAMESPACE::detail::PoolFreeShared::PoolFreeShared

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 434 · function

```
VULKAN_HPP_NAMESPACE::detail::PoolFreeShared::PoolFreeShared(SharedHandle<PoolType> pool,const Dispatcher & dispatch VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT)
```

AST · строки 434–439

```
435 Инициализирует — : m_destroy( reinterpret_cast<decltype( m_destroy )>( static_cast<DestroyFunctionPointerType>( &DestructorType::free ) ) ) , m_dispatch( &dispatch ) , m_pool( std::move( pool ) )
438 Пустое тело функции.
```

<a id="sym-1954643"></a>

## VULKAN_HPP_NAMESPACE::detail::PoolFreeShared::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 442 · function

```
void VULKAN_HPP_NAMESPACE::detail::PoolFreeShared::destroy(DestructorType parent,HandleType handle) const
```

AST · строки 442–446

```
444 Вызывает VULKAN_HPP_ASSERT( m_destroy && m_dispatch && m_pool )
445 Вызывает ( parent.*m_destroy )( m_pool.get(), 1u, &handle, *m_dispatch )
```

<a id="sym-1954644"></a>

## VULKAN_HPP_NAMESPACE::ImageHeader::ImageHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1048 · function

```
VULKAN_HPP_NAMESPACE::ImageHeader::ImageHeader(SharedHandle<DestructorTypeOf<Image>> parent,typename SharedHandleTraits<Image>::deleter deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (typename SharedHandleTraits<Image>::deleter ()),SwapchainOwns swapchainOwned=SwapchainOwns::no)
```

AST · строки 1048–1054

```
1051 Инициализирует — : SharedHeader<DestructorTypeOf<Image>, typename SharedHandleTraits<Image>::deleter>( std::move( parent ), std::move( deleter ) ) , swapchainOwned( swapchainOwned )
1053 Пустое тело функции.
```

<a id="sym-1954645"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1067 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle()
```

Явное объявление · строки 1067–1067

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954646"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1069 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(Image handle,SharedHandle<DestructorTypeOf<Image>> parent,SwapchainOwns swapchain_owned VULKAN_HPP_DEFAULT_ASSIGNMENT (SwapchainOwns::no),DeleterType deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (DeleterType ()))
```

AST · строки 1069–1075

```
1073 Инициализирует — : BaseType( handle, std::move( parent ), std::move( deleter ), swapchain_owned )
1074 Пустое тело функции.
```

<a id="sym-1954647"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::internalDestroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1078 · function

```
void VULKAN_HPP_NAMESPACE::SharedHandle::internalDestroy(const ImageHeader & control,Image handle)
```

AST · строки 1078–1084

```
1080 Если ( control.swapchainOwned == SwapchainOwns::no )
1082   Вызывает control.deleter.destroy( control.parent.get(), handle )
```

<a id="sym-1954648"></a>

## VULKAN_HPP_NAMESPACE::SwapchainHeader::SwapchainHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1089 · function

```
VULKAN_HPP_NAMESPACE::SwapchainHeader::SwapchainHeader(SharedHandle<SurfaceKHR> surface,SharedHandle<DestructorTypeOf<SwapchainKHR>> parent,typename SharedHandleTraits<SwapchainKHR>::deleter deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (typename SharedHandleTraits<SwapchainKHR>::deleter ()))
```

AST · строки 1089–1097

```
1093 Инициализирует — : surface( std::move( surface ) ) , parent( std::move( parent ) ) , deleter( std::move( deleter ) )
1096 Пустое тело функции.
```

<a id="sym-1954649"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1112 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle()
```

Явное объявление · строки 1112–1112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954650"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1114 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(SwapchainKHR handle,SharedHandle<DestructorTypeOf<SwapchainKHR>> parent,SharedHandle<SurfaceKHR> surface,DeleterType deleter VULKAN_HPP_DEFAULT_ASSIGNMENT (DeleterType ()))
```

AST · строки 1114–1120

```
1118 Инициализирует — : BaseType( handle, std::move( surface ), std::move( parent ), std::move( deleter ) )
1119 Пустое тело функции.
```

<a id="sym-1954651"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::getSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1123 · function

```
const SharedHandle<SurfaceKHR> & VULKAN_HPP_NAMESPACE::SharedHandle::getSurface() const
```

Границы Ctags · строки 1123–1126

```
1125 Возвращает getHeader().surface
```

<a id="sym-1954652"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBaseNoDestroy::getDestructorType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1138 · function

```
const DestructorType & VULKAN_HPP_NAMESPACE::SharedHandleBaseNoDestroy::getDestructorType() const
```

Границы Ctags · строки 1138–1141

```
1140 Возвращает SharedHandleBase<HandleType, DestructorType>::getHeader()
```

<a id="sym-1954653"></a>

## VULKAN_HPP_NAMESPACE::SharedHandleBaseNoDestroy::internalDestroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1144 · function

```
void VULKAN_HPP_NAMESPACE::SharedHandleBaseNoDestroy::internalDestroy(const DestructorType &,HandleType)
```

AST · строки 1144–1144

```
1144 Пустое тело функции.
```

<a id="sym-1954654"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1155 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle()
```

Явное объявление · строки 1155–1155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954655"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1157 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(PhysicalDevice handle,SharedInstance parent)
```

AST · строки 1157–1160

```
1158 Инициализирует — : SharedHandleBaseNoDestroy<PhysicalDevice, SharedInstance>( handle, std::move( parent ) )
1159 Пустое тело функции.
```

<a id="sym-1954656"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1171 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle()
```

Явное объявление · строки 1171–1171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954657"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1173 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(Queue handle,SharedDevice parent)
```

AST · строки 1173–1173

```
1173 Инициализирует — : SharedHandleBaseNoDestroy<Queue, SharedDevice>( handle, std::move( parent ) )
1173 Пустое тело функции.
```

<a id="sym-1954658"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1186 · prototype

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle()
```

Явное объявление · строки 1186–1186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1954659"></a>

## VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_shared.hpp, строка 1188 · function

```
VULKAN_HPP_NAMESPACE::SharedHandle::SharedHandle(DisplayModeKHR handle,SharedDisplayKHR parent)
```

AST · строки 1188–1191

```
1189 Инициализирует — : SharedHandleBaseNoDestroy<DisplayModeKHR, SharedDisplayKHR>( handle, std::move( parent ) )
1190 Пустое тело функции.
```

<a id="sym-1954660"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::AabbPositionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 32 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AabbPositionsKHR::AabbPositionsKHR(float minX_={},float minY_={},float minZ_={},float maxX_={},float maxY_={},float maxZ_={} )
```

AST · строки 32–40

```
33 Инициализирует — : minX{ minX_ } , minY{ minY_ } , minZ{ minZ_ } , maxX{ maxX_ } , maxY{ maxY_ } , maxZ{ maxZ_ }
39 Пустое тело функции.
```

<a id="sym-1954661"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::AabbPositionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 42 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AabbPositionsKHR::AabbPositionsKHR(AabbPositionsKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954662"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::AabbPositionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 44 · function

```
VULKAN_HPP_NAMESPACE::AabbPositionsKHR::AabbPositionsKHR(VkAabbPositionsKHR const & rhs)
```

AST · строки 44–44

```
44 Инициализирует — : AabbPositionsKHR( *reinterpret_cast<AabbPositionsKHR const *>( &rhs ) )
44 Пустое тело функции.
```

<a id="sym-1954663"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 46 · prototype

```
AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator =(AabbPositionsKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954664"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 49 · function

```
AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator =(VkAabbPositionsKHR const & rhs)
```

Границы Ctags · строки 49–53

```
51 Записывает в *this значение *reinterpret_cast<AabbPositionsKHR const *>( &rhs )
52 Возвращает *this
```

<a id="sym-1954665"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinX(float minX_)
```

Границы Ctags · строки 56–60

```
58 Записывает в minX значение minX_
59 Возвращает *this
```

<a id="sym-1954666"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR && VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinX(float minX_)
```

Границы Ctags · строки 62–66

```
64 Записывает в minX значение minX_
65 Возвращает std::move( *this )
```

<a id="sym-1954667"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinY(float minY_)
```

Границы Ctags · строки 68–72

```
70 Записывает в minY значение minY_
71 Возвращает *this
```

<a id="sym-1954668"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 74 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR && VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinY(float minY_)
```

Границы Ctags · строки 74–78

```
76 Записывает в minY значение minY_
77 Возвращает std::move( *this )
```

<a id="sym-1954669"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 80 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinZ(float minZ_)
```

Границы Ctags · строки 80–84

```
82 Записывает в minZ значение minZ_
83 Возвращает *this
```

<a id="sym-1954670"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR && VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMinZ(float minZ_)
```

Границы Ctags · строки 86–90

```
88 Записывает в minZ значение minZ_
89 Возвращает std::move( *this )
```

<a id="sym-1954671"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxX(float maxX_)
```

Границы Ctags · строки 92–96

```
94 Записывает в maxX значение maxX_
95 Возвращает *this
```

<a id="sym-1954672"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR && VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxX(float maxX_)
```

Границы Ctags · строки 98–102

```
100 Записывает в maxX значение maxX_
101 Возвращает std::move( *this )
```

<a id="sym-1954673"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 104 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxY(float maxY_)
```

Границы Ctags · строки 104–108

```
106 Записывает в maxY значение maxY_
107 Возвращает *this
```

<a id="sym-1954674"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 110 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR && VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxY(float maxY_)
```

Границы Ctags · строки 110–114

```
112 Записывает в maxY значение maxY_
113 Возвращает std::move( *this )
```

<a id="sym-1954675"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 116 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR & VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxZ(float maxZ_)
```

Границы Ctags · строки 116–120

```
118 Записывает в maxZ значение maxZ_
119 Возвращает *this
```

<a id="sym-1954676"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 122 · function

```
VULKAN_HPP_CONSTEXPR_14 AabbPositionsKHR && VULKAN_HPP_NAMESPACE::AabbPositionsKHR::setMaxZ(float maxZ_)
```

Границы Ctags · строки 122–126

```
124 Записывает в maxZ значение maxZ_
125 Возвращает std::move( *this )
```

<a id="sym-1954677"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 129 · function

```
VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR const&() const
```

Границы Ctags · строки 129–132

```
131 Возвращает *reinterpret_cast<const VkAabbPositionsKHR *>( this )
```

<a id="sym-1954678"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 134 · function

```
VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR&()
```

Границы Ctags · строки 134–137

```
136 Возвращает *reinterpret_cast<VkAabbPositionsKHR *>( this )
```

<a id="sym-1954679"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 139 · function

```
VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR const*() const
```

Границы Ctags · строки 139–142

```
141 Возвращает reinterpret_cast<const VkAabbPositionsKHR *>( this )
```

<a id="sym-1954680"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144 · function

```
VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator VkAabbPositionsKHR*()
```

Границы Ctags · строки 144–147

```
146 Возвращает reinterpret_cast<VkAabbPositionsKHR *>( this )
```

<a id="sym-1954681"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150 · function

```
std::tuple<float const &,float const &,float const &,float const &,float const &,float const &> VULKAN_HPP_NAMESPACE::AabbPositionsKHR::reflect() const
```

Возвращает результат std::tie с аргументами  minX, minY, minZ, maxX, maxY, maxZ . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–153

```
152 Возвращает std::tie( minX, minY, minZ, maxX, maxY, maxZ )
```

<a id="sym-1954682"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 157 · prototype

```
auto VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator <=>(AabbPositionsKHR const &) const
```

Явное объявление · строки 157–157

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954683"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159 · function

```
bool VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator ==(AabbPositionsKHR const & rhs) const
```

AST · строки 159–166

```
161 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
162   Возвращает this->reflect() == rhs.reflect()
163   Ветка препроцессора — # else
164     Возвращает ( minX == rhs.minX ) && ( minY == rhs.minY ) && ( minZ == rhs.minZ ) && ( maxX == rhs.maxX ) && ( maxY == rhs.maxY ) && ( maxZ == rhs.maxZ )
```

<a id="sym-1954684"></a>

## VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 168 · function

```
bool VULKAN_HPP_NAMESPACE::AabbPositionsKHR::operator !=(AabbPositionsKHR const & rhs) const
```

AST · строки 168–171

```
170 Возвращает !operator==( rhs )
```

<a id="sym-1954685"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::DeviceOrHostAddressConstKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 197 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::DeviceOrHostAddressConstKHR(DeviceAddress deviceAddress_={} )
```

Границы Ctags · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1954686"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::DeviceOrHostAddressConstKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 199 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::DeviceOrHostAddressConstKHR(const void * hostAddress_)
```

Границы Ctags · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1954687"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 203 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressConstKHR & VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 203–207

```
205 Записывает в deviceAddress значение deviceAddress_
206 Возвращает *this
```

<a id="sym-1954688"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 209 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressConstKHR && VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 209–213

```
211 Записывает в deviceAddress значение deviceAddress_
212 Возвращает std::move( *this )
```

<a id="sym-1954689"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setHostAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 215 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressConstKHR & VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setHostAddress(const void * hostAddress_)
```

Границы Ctags · строки 215–219

```
217 Записывает в hostAddress значение hostAddress_
218 Возвращает *this
```

<a id="sym-1954690"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setHostAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 221 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressConstKHR && VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::setHostAddress(const void * hostAddress_)
```

Границы Ctags · строки 221–225

```
223 Записывает в hostAddress значение hostAddress_
224 Возвращает std::move( *this )
```

<a id="sym-1954691"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::operator VkDeviceOrHostAddressConstKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 228 · function

```
VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::operator VkDeviceOrHostAddressConstKHR const&() const
```

Границы Ctags · строки 228–231

```
230 Возвращает *reinterpret_cast<const VkDeviceOrHostAddressConstKHR *>( this )
```

<a id="sym-1954692"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::operator VkDeviceOrHostAddressConstKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 233 · function

```
VULKAN_HPP_NAMESPACE::DeviceOrHostAddressConstKHR::operator VkDeviceOrHostAddressConstKHR&()
```

Границы Ctags · строки 233–236

```
235 Возвращает *reinterpret_cast<VkDeviceOrHostAddressConstKHR *>( this )
```

<a id="sym-1954693"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::AccelerationStructureGeometryTrianglesDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 265 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::AccelerationStructureGeometryTrianglesDataKHR(Format vertexFormat_=Format::eUndefined,DeviceOrHostAddressConstKHR vertexData_={},DeviceSize vertexStride_={},uint32_t maxVertex_={},IndexType indexType_=IndexType::eUint16,DeviceOrHostAddressConstKHR indexData_={},DeviceOrHostAddressConstKHR transformData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 265–282

```
281 Пустое тело функции.
```

<a id="sym-1954694"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::AccelerationStructureGeometryTrianglesDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 285 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::AccelerationStructureGeometryTrianglesDataKHR(AccelerationStructureGeometryTrianglesDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954695"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::AccelerationStructureGeometryTrianglesDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 287 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::AccelerationStructureGeometryTrianglesDataKHR(VkAccelerationStructureGeometryTrianglesDataKHR const & rhs)
```

AST · строки 287–290

```
288 Инициализирует — : AccelerationStructureGeometryTrianglesDataKHR( *reinterpret_cast<AccelerationStructureGeometryTrianglesDataKHR const *>( &rhs ) )
289 Пустое тело функции.
```

<a id="sym-1954696"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 292 · prototype

```
AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator =(AccelerationStructureGeometryTrianglesDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954697"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 295 · function

```
AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator =(VkAccelerationStructureGeometryTrianglesDataKHR const & rhs)
```

Границы Ctags · строки 295–299

```
297 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometryTrianglesDataKHR const *>( &rhs )
298 Возвращает *this
```

<a id="sym-1954698"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 302 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 302–306

```
304 Записывает в pNext значение pNext_
305 Возвращает *this
```

<a id="sym-1954699"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 308 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 308–312

```
310 Записывает в pNext значение pNext_
311 Возвращает std::move( *this )
```

<a id="sym-1954700"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 314 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 314–318

```
316 Записывает в vertexFormat значение vertexFormat_
317 Возвращает *this
```

<a id="sym-1954701"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 320 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 320–324

```
322 Записывает в vertexFormat значение vertexFormat_
323 Возвращает std::move( *this )
```

<a id="sym-1954702"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 326 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 326–331

```
329 Записывает в vertexData значение vertexData_
330 Возвращает *this
```

<a id="sym-1954703"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 333 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 333–338

```
336 Записывает в vertexData значение vertexData_
337 Возвращает std::move( *this )
```

<a id="sym-1954704"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 340 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 340–344

```
342 Записывает в vertexStride значение vertexStride_
343 Возвращает *this
```

<a id="sym-1954705"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 346 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 346–350

```
348 Записывает в vertexStride значение vertexStride_
349 Возвращает std::move( *this )
```

<a id="sym-1954706"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setMaxVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 352 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setMaxVertex(uint32_t maxVertex_)
```

Границы Ctags · строки 352–356

```
354 Записывает в maxVertex значение maxVertex_
355 Возвращает *this
```

<a id="sym-1954707"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setMaxVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 358 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setMaxVertex(uint32_t maxVertex_)
```

Границы Ctags · строки 358–362

```
360 Записывает в maxVertex значение maxVertex_
361 Возвращает std::move( *this )
```

<a id="sym-1954708"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 364 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 364–368

```
366 Записывает в indexType значение indexType_
367 Возвращает *this
```

<a id="sym-1954709"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 370 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 370–374

```
372 Записывает в indexType значение indexType_
373 Возвращает std::move( *this )
```

<a id="sym-1954710"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 376 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexData(DeviceOrHostAddressConstKHR const & indexData_)
```

Границы Ctags · строки 376–380

```
378 Записывает в indexData значение indexData_
379 Возвращает *this
```

<a id="sym-1954711"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 382 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setIndexData(DeviceOrHostAddressConstKHR const & indexData_)
```

Границы Ctags · строки 382–387

```
385 Записывает в indexData значение indexData_
386 Возвращает std::move( *this )
```

<a id="sym-1954712"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setTransformData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 389 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setTransformData(DeviceOrHostAddressConstKHR const & transformData_)
```

Границы Ctags · строки 389–394

```
392 Записывает в transformData значение transformData_
393 Возвращает *this
```

<a id="sym-1954713"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setTransformData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 396 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryTrianglesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::setTransformData(DeviceOrHostAddressConstKHR const & transformData_)
```

Границы Ctags · строки 396–401

```
399 Записывает в transformData значение transformData_
400 Возвращает std::move( *this )
```

<a id="sym-1954714"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 404 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR const&() const
```

Границы Ctags · строки 404–407

```
406 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryTrianglesDataKHR *>( this )
```

<a id="sym-1954715"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 409 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR&()
```

Границы Ctags · строки 409–412

```
411 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryTrianglesDataKHR *>( this )
```

<a id="sym-1954716"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 414 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR const*() const
```

Границы Ctags · строки 414–417

```
416 Возвращает reinterpret_cast<const VkAccelerationStructureGeometryTrianglesDataKHR *>( this )
```

<a id="sym-1954717"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 419 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::operator VkAccelerationStructureGeometryTrianglesDataKHR*()
```

Границы Ctags · строки 419–422

```
421 Возвращает reinterpret_cast<VkAccelerationStructureGeometryTrianglesDataKHR *>( this )
```

<a id="sym-1954718"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 434 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryTrianglesDataKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexFormat, vertexData, vertexStride, maxVertex, indexType, indexData, transformData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает std::tie( sType, pNext, vertexFormat, vertexData, vertexStride, maxVertex, indexType, indexData, transformData )
```

<a id="sym-1954719"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::AccelerationStructureGeometryAabbsDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 476 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::AccelerationStructureGeometryAabbsDataKHR(DeviceOrHostAddressConstKHR data_={},DeviceSize stride_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 476–483

```
482 Пустое тело функции.
```

<a id="sym-1954720"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::AccelerationStructureGeometryAabbsDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 485 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::AccelerationStructureGeometryAabbsDataKHR(AccelerationStructureGeometryAabbsDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954721"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::AccelerationStructureGeometryAabbsDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 487 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::AccelerationStructureGeometryAabbsDataKHR(VkAccelerationStructureGeometryAabbsDataKHR const & rhs)
```

AST · строки 487–490

```
488 Инициализирует — : AccelerationStructureGeometryAabbsDataKHR( *reinterpret_cast<AccelerationStructureGeometryAabbsDataKHR const *>( &rhs ) )
489 Пустое тело функции.
```

<a id="sym-1954722"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 492 · prototype

```
AccelerationStructureGeometryAabbsDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator =(AccelerationStructureGeometryAabbsDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954723"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 495 · function

```
AccelerationStructureGeometryAabbsDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator =(VkAccelerationStructureGeometryAabbsDataKHR const & rhs)
```

Границы Ctags · строки 495–499

```
497 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometryAabbsDataKHR const *>( &rhs )
498 Возвращает *this
```

<a id="sym-1954724"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 502 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryAabbsDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 502–506

```
504 Записывает в pNext значение pNext_
505 Возвращает *this
```

<a id="sym-1954725"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 508 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryAabbsDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 508–512

```
510 Записывает в pNext значение pNext_
511 Возвращает std::move( *this )
```

<a id="sym-1954726"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 514 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryAabbsDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setData(DeviceOrHostAddressConstKHR const & data_)
```

Границы Ctags · строки 514–518

```
516 Записывает в data значение data_
517 Возвращает *this
```

<a id="sym-1954727"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 520 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryAabbsDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setData(DeviceOrHostAddressConstKHR const & data_)
```

Границы Ctags · строки 520–524

```
522 Записывает в data значение data_
523 Возвращает std::move( *this )
```

<a id="sym-1954728"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 526 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryAabbsDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setStride(DeviceSize stride_)
```

Границы Ctags · строки 526–530

```
528 Записывает в stride значение stride_
529 Возвращает *this
```

<a id="sym-1954729"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 532 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryAabbsDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::setStride(DeviceSize stride_)
```

Границы Ctags · строки 532–536

```
534 Записывает в stride значение stride_
535 Возвращает std::move( *this )
```

<a id="sym-1954730"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 539 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR const&() const
```

Границы Ctags · строки 539–542

```
541 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryAabbsDataKHR *>( this )
```

<a id="sym-1954731"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 544 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR&()
```

Границы Ctags · строки 544–547

```
546 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryAabbsDataKHR *>( this )
```

<a id="sym-1954732"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 549 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR const*() const
```

Границы Ctags · строки 549–552

```
551 Возвращает reinterpret_cast<const VkAccelerationStructureGeometryAabbsDataKHR *>( this )
```

<a id="sym-1954733"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 554 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::operator VkAccelerationStructureGeometryAabbsDataKHR*()
```

Границы Ctags · строки 554–557

```
556 Возвращает reinterpret_cast<VkAccelerationStructureGeometryAabbsDataKHR *>( this )
```

<a id="sym-1954734"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 560 · function

```
std::tuple<StructureType const &,const void * const &,DeviceOrHostAddressConstKHR const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryAabbsDataKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, data, stride . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 560–563

```
562 Возвращает std::tie( sType, pNext, data, stride )
```

<a id="sym-1954735"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::AccelerationStructureGeometryInstancesDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 597 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::AccelerationStructureGeometryInstancesDataKHR(Bool32 arrayOfPointers_={},DeviceOrHostAddressConstKHR data_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 597–604

```
603 Пустое тело функции.
```

<a id="sym-1954736"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::AccelerationStructureGeometryInstancesDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 607 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::AccelerationStructureGeometryInstancesDataKHR(AccelerationStructureGeometryInstancesDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954737"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::AccelerationStructureGeometryInstancesDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 609 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::AccelerationStructureGeometryInstancesDataKHR(VkAccelerationStructureGeometryInstancesDataKHR const & rhs)
```

AST · строки 609–612

```
610 Инициализирует — : AccelerationStructureGeometryInstancesDataKHR( *reinterpret_cast<AccelerationStructureGeometryInstancesDataKHR const *>( &rhs ) )
611 Пустое тело функции.
```

<a id="sym-1954738"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 614 · prototype

```
AccelerationStructureGeometryInstancesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator =(AccelerationStructureGeometryInstancesDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954739"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 617 · function

```
AccelerationStructureGeometryInstancesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator =(VkAccelerationStructureGeometryInstancesDataKHR const & rhs)
```

Границы Ctags · строки 617–621

```
619 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometryInstancesDataKHR const *>( &rhs )
620 Возвращает *this
```

<a id="sym-1954740"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 624 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryInstancesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 624–628

```
626 Записывает в pNext значение pNext_
627 Возвращает *this
```

<a id="sym-1954741"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 630 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryInstancesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 630–634

```
632 Записывает в pNext значение pNext_
633 Возвращает std::move( *this )
```

<a id="sym-1954742"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setArrayOfPointers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 636 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryInstancesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setArrayOfPointers(Bool32 arrayOfPointers_)
```

Границы Ctags · строки 636–640

```
638 Записывает в arrayOfPointers значение arrayOfPointers_
639 Возвращает *this
```

<a id="sym-1954743"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setArrayOfPointers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 642 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryInstancesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setArrayOfPointers(Bool32 arrayOfPointers_)
```

Границы Ctags · строки 642–646

```
644 Записывает в arrayOfPointers значение arrayOfPointers_
645 Возвращает std::move( *this )
```

<a id="sym-1954744"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 648 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryInstancesDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setData(DeviceOrHostAddressConstKHR const & data_)
```

Границы Ctags · строки 648–652

```
650 Записывает в data значение data_
651 Возвращает *this
```

<a id="sym-1954745"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 654 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryInstancesDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::setData(DeviceOrHostAddressConstKHR const & data_)
```

Границы Ctags · строки 654–658

```
656 Записывает в data значение data_
657 Возвращает std::move( *this )
```

<a id="sym-1954746"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 661 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR const&() const
```

Границы Ctags · строки 661–664

```
663 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryInstancesDataKHR *>( this )
```

<a id="sym-1954747"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 666 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR&()
```

Границы Ctags · строки 666–669

```
668 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryInstancesDataKHR *>( this )
```

<a id="sym-1954748"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 671 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR const*() const
```

Границы Ctags · строки 671–674

```
673 Возвращает reinterpret_cast<const VkAccelerationStructureGeometryInstancesDataKHR *>( this )
```

<a id="sym-1954749"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 676 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::operator VkAccelerationStructureGeometryInstancesDataKHR*()
```

Границы Ctags · строки 676–679

```
678 Возвращает reinterpret_cast<VkAccelerationStructureGeometryInstancesDataKHR *>( this )
```

<a id="sym-1954750"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 682 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,DeviceOrHostAddressConstKHR const &> VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryInstancesDataKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, arrayOfPointers, data . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 682–685

```
684 Возвращает std::tie( sType, pNext, arrayOfPointers, data )
```

<a id="sym-1954751"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::AccelerationStructureGeometryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 714 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::AccelerationStructureGeometryDataKHR(AccelerationStructureGeometryTrianglesDataKHR triangles_={} )
```

Границы Ctags · строки 714–714

```
714 Пустое тело функции.
```

<a id="sym-1954752"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::AccelerationStructureGeometryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 716 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::AccelerationStructureGeometryDataKHR(AccelerationStructureGeometryAabbsDataKHR aabbs_)
```

Границы Ctags · строки 716–716

```
716 Пустое тело функции.
```

<a id="sym-1954753"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::AccelerationStructureGeometryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 718 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::AccelerationStructureGeometryDataKHR(AccelerationStructureGeometryInstancesDataKHR instances_)
```

Границы Ctags · строки 718–718

```
718 Пустое тело функции.
```

<a id="sym-1954754"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setTriangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 722 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setTriangles(AccelerationStructureGeometryTrianglesDataKHR const & triangles_)
```

Границы Ctags · строки 722–727

```
725 Записывает в triangles значение triangles_
726 Возвращает *this
```

<a id="sym-1954755"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setTriangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 729 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setTriangles(AccelerationStructureGeometryTrianglesDataKHR const & triangles_)
```

Границы Ctags · строки 729–734

```
732 Записывает в triangles значение triangles_
733 Возвращает std::move( *this )
```

<a id="sym-1954756"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setAabbs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 736 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setAabbs(AccelerationStructureGeometryAabbsDataKHR const & aabbs_)
```

Границы Ctags · строки 736–740

```
738 Записывает в aabbs значение aabbs_
739 Возвращает *this
```

<a id="sym-1954757"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setAabbs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 742 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setAabbs(AccelerationStructureGeometryAabbsDataKHR const & aabbs_)
```

Границы Ctags · строки 742–746

```
744 Записывает в aabbs значение aabbs_
745 Возвращает std::move( *this )
```

<a id="sym-1954758"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setInstances

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 748 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryDataKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setInstances(AccelerationStructureGeometryInstancesDataKHR const & instances_)
```

Границы Ctags · строки 748–753

```
751 Записывает в instances значение instances_
752 Возвращает *this
```

<a id="sym-1954759"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setInstances

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 755 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryDataKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::setInstances(AccelerationStructureGeometryInstancesDataKHR const & instances_)
```

Границы Ctags · строки 755–760

```
758 Записывает в instances значение instances_
759 Возвращает std::move( *this )
```

<a id="sym-1954760"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::operator VkAccelerationStructureGeometryDataKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 763 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::operator VkAccelerationStructureGeometryDataKHR const&() const
```

Границы Ctags · строки 763–766

```
765 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryDataKHR *>( this )
```

<a id="sym-1954761"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::operator VkAccelerationStructureGeometryDataKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 768 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryDataKHR::operator VkAccelerationStructureGeometryDataKHR&()
```

Границы Ctags · строки 768–771

```
770 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryDataKHR *>( this )
```

<a id="sym-1954762"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::AccelerationStructureGeometryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 802 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::AccelerationStructureGeometryKHR(GeometryTypeKHR geometryType_=GeometryTypeKHR::eTriangles,AccelerationStructureGeometryDataKHR geometry_={},GeometryFlagsKHR flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 802–811

```
810 Пустое тело функции.
```

<a id="sym-1954763"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::AccelerationStructureGeometryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 813 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::AccelerationStructureGeometryKHR(AccelerationStructureGeometryKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954764"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::AccelerationStructureGeometryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 815 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::AccelerationStructureGeometryKHR(VkAccelerationStructureGeometryKHR const & rhs)
```

AST · строки 815–818

```
816 Инициализирует — : AccelerationStructureGeometryKHR( *reinterpret_cast<AccelerationStructureGeometryKHR const *>( &rhs ) )
817 Пустое тело функции.
```

<a id="sym-1954765"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 820 · prototype

```
AccelerationStructureGeometryKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator =(AccelerationStructureGeometryKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954766"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 823 · function

```
AccelerationStructureGeometryKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator =(VkAccelerationStructureGeometryKHR const & rhs)
```

Границы Ctags · строки 823–827

```
825 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometryKHR const *>( &rhs )
826 Возвращает *this
```

<a id="sym-1954767"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 830 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 830–834

```
832 Записывает в pNext значение pNext_
833 Возвращает *this
```

<a id="sym-1954768"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 836 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 836–840

```
838 Записывает в pNext значение pNext_
839 Возвращает std::move( *this )
```

<a id="sym-1954769"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 842 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometryType(GeometryTypeKHR geometryType_)
```

Границы Ctags · строки 842–846

```
844 Записывает в geometryType значение geometryType_
845 Возвращает *this
```

<a id="sym-1954770"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 848 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometryType(GeometryTypeKHR geometryType_)
```

Границы Ctags · строки 848–852

```
850 Записывает в geometryType значение geometryType_
851 Возвращает std::move( *this )
```

<a id="sym-1954771"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometry

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 854 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometry(AccelerationStructureGeometryDataKHR const & geometry_)
```

Границы Ctags · строки 854–858

```
856 Записывает в geometry значение geometry_
857 Возвращает *this
```

<a id="sym-1954772"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometry

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 860 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setGeometry(AccelerationStructureGeometryDataKHR const & geometry_)
```

Границы Ctags · строки 860–864

```
862 Записывает в geometry значение geometry_
863 Возвращает std::move( *this )
```

<a id="sym-1954773"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 866 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setFlags(GeometryFlagsKHR flags_)
```

Границы Ctags · строки 866–870

```
868 Записывает в flags значение flags_
869 Возвращает *this
```

<a id="sym-1954774"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 872 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::setFlags(GeometryFlagsKHR flags_)
```

Границы Ctags · строки 872–876

```
874 Записывает в flags значение flags_
875 Возвращает std::move( *this )
```

<a id="sym-1954775"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 879 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR const&() const
```

Границы Ctags · строки 879–882

```
881 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryKHR *>( this )
```

<a id="sym-1954776"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 884 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR&()
```

Границы Ctags · строки 884–887

```
886 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryKHR *>( this )
```

<a id="sym-1954777"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 889 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR const*() const
```

Границы Ctags · строки 889–892

```
891 Возвращает reinterpret_cast<const VkAccelerationStructureGeometryKHR *>( this )
```

<a id="sym-1954778"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 894 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::operator VkAccelerationStructureGeometryKHR*()
```

Границы Ctags · строки 894–897

```
896 Возвращает reinterpret_cast<VkAccelerationStructureGeometryKHR *>( this )
```

<a id="sym-1954779"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 901 · function

```
std::tuple<StructureType const &,const void * const &,GeometryTypeKHR const &,AccelerationStructureGeometryDataKHR const &,GeometryFlagsKHR const &> VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, geometryType, geometry, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает std::tie( sType, pNext, geometryType, geometry, flags )
```

<a id="sym-1954780"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::DeviceOrHostAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 934 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::DeviceOrHostAddressKHR(DeviceAddress deviceAddress_={} )
```

Границы Ctags · строки 934–934

```
934 Пустое тело функции.
```

<a id="sym-1954781"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::DeviceOrHostAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 936 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::DeviceOrHostAddressKHR(void * hostAddress_)
```

Границы Ctags · строки 936–936

```
936 Пустое тело функции.
```

<a id="sym-1954782"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 940 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressKHR & VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 940–944

```
942 Записывает в deviceAddress значение deviceAddress_
943 Возвращает *this
```

<a id="sym-1954783"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 946 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressKHR && VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 946–950

```
948 Записывает в deviceAddress значение deviceAddress_
949 Возвращает std::move( *this )
```

<a id="sym-1954784"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setHostAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 952 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressKHR & VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setHostAddress(void * hostAddress_)
```

Границы Ctags · строки 952–956

```
954 Записывает в hostAddress значение hostAddress_
955 Возвращает *this
```

<a id="sym-1954785"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setHostAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 958 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceOrHostAddressKHR && VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::setHostAddress(void * hostAddress_)
```

Границы Ctags · строки 958–962

```
960 Записывает в hostAddress значение hostAddress_
961 Возвращает std::move( *this )
```

<a id="sym-1954786"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::operator VkDeviceOrHostAddressKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 965 · function

```
VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::operator VkDeviceOrHostAddressKHR const&() const
```

Границы Ctags · строки 965–968

```
967 Возвращает *reinterpret_cast<const VkDeviceOrHostAddressKHR *>( this )
```

<a id="sym-1954787"></a>

## VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::operator VkDeviceOrHostAddressKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 970 · function

```
VULKAN_HPP_NAMESPACE::DeviceOrHostAddressKHR::operator VkDeviceOrHostAddressKHR&()
```

Границы Ctags · строки 970–973

```
972 Возвращает *reinterpret_cast<VkDeviceOrHostAddressKHR *>( this )
```

<a id="sym-1954788"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1002 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR(AccelerationStructureTypeKHR type_=AccelerationStructureTypeKHR::eTopLevel,BuildAccelerationStructureFlagsKHR flags_={},BuildAccelerationStructureModeKHR mode_=BuildAccelerationStructureModeKHR::eBuild,AccelerationStructureKHR srcAccelerationStructure_={},AccelerationStructureKHR dstAccelerationStructure_={},uint32_t geometryCount_={},const AccelerationStructureGeometryKHR * pGeometries_={},const AccelerationStructureGeometryKHR * const * ppGeometries_={},DeviceOrHostAddressKHR scratchData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 1002–1023

```
1022 Пустое тело функции.
```

<a id="sym-1954789"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1025 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR(AccelerationStructureBuildGeometryInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954790"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1027 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR(VkAccelerationStructureBuildGeometryInfoKHR const & rhs)
```

AST · строки 1027–1030

```
1028 Инициализирует — : AccelerationStructureBuildGeometryInfoKHR( *reinterpret_cast<AccelerationStructureBuildGeometryInfoKHR const *>( &rhs ) )
1029 Пустое тело функции.
```

<a id="sym-1954791"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1033 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR(AccelerationStructureTypeKHR type_,BuildAccelerationStructureFlagsKHR flags_,BuildAccelerationStructureModeKHR mode_,AccelerationStructureKHR srcAccelerationStructure_,AccelerationStructureKHR dstAccelerationStructure_,ArrayProxyNoTemporaries<const AccelerationStructureGeometryKHR> const & geometries_,ArrayProxyNoTemporaries<const AccelerationStructureGeometryKHR * const> const & pGeometries_={},DeviceOrHostAddressKHR scratchData_={},const void * pNext_=nullptr)
```

AST · строки 1033–1063

```
1042 Инициализирует — : pNext( pNext_ ) , type( type_ ) , flags( flags_ ) , mode( mode_ ) , srcAccelerationStructure( srcAccelerationStructure_ ) , dstAccelerationStructure( dstAccelerationStructure_ ) , geometryCount( static_cast<uint32_t>( !geometries_.empty() ? geometries_.size() : pGeometries_.size() ) ) , pGeometries( geometries_.data() ) , ppGeometries( pGeometries_.data() ) , scratchData( scratchData_ )
1053 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
1054   Вызывает VULKAN_HPP_ASSERT( ( !geometries_.empty() + !pGeometries_.empty() ) <= 1 )
1055   Ветка препроцессора — # else
1056     Если ( 1 < ( !geometries_.empty() + !pGeometries_.empty() ) )
1058       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::AccelerationStructureBuildGeometryInfoKHR::AccelerationStructureBuildGeometryInfoKHR: 1 < ( !geometries_.empty() + !pGeometries_.empty() )" );
```

<a id="sym-1954792"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1066 · prototype

```
AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator =(AccelerationStructureBuildGeometryInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954793"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1069 · function

```
AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator =(VkAccelerationStructureBuildGeometryInfoKHR const & rhs)
```

Границы Ctags · строки 1069–1073

```
1071 Записывает в *this значение *reinterpret_cast<AccelerationStructureBuildGeometryInfoKHR const *>( &rhs )
1072 Возвращает *this
```

<a id="sym-1954794"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1076 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 1076–1080

```
1078 Записывает в pNext значение pNext_
1079 Возвращает *this
```

<a id="sym-1954795"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1082 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 1082–1086

```
1084 Записывает в pNext значение pNext_
1085 Возвращает std::move( *this )
```

<a id="sym-1954796"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1088 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setType(AccelerationStructureTypeKHR type_)
```

Границы Ctags · строки 1088–1092

```
1090 Записывает в type значение type_
1091 Возвращает *this
```

<a id="sym-1954797"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1094 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setType(AccelerationStructureTypeKHR type_)
```

Границы Ctags · строки 1094–1098

```
1096 Записывает в type значение type_
1097 Возвращает std::move( *this )
```

<a id="sym-1954798"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1100 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setFlags(BuildAccelerationStructureFlagsKHR flags_)
```

Границы Ctags · строки 1100–1104

```
1102 Записывает в flags значение flags_
1103 Возвращает *this
```

<a id="sym-1954799"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1106 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setFlags(BuildAccelerationStructureFlagsKHR flags_)
```

Границы Ctags · строки 1106–1110

```
1108 Записывает в flags значение flags_
1109 Возвращает std::move( *this )
```

<a id="sym-1954800"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1112 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setMode(BuildAccelerationStructureModeKHR mode_)
```

Границы Ctags · строки 1112–1116

```
1114 Записывает в mode значение mode_
1115 Возвращает *this
```

<a id="sym-1954801"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1118 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setMode(BuildAccelerationStructureModeKHR mode_)
```

Границы Ctags · строки 1118–1122

```
1120 Записывает в mode значение mode_
1121 Возвращает std::move( *this )
```

<a id="sym-1954802"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setSrcAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1124 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setSrcAccelerationStructure(AccelerationStructureKHR srcAccelerationStructure_)
```

Границы Ctags · строки 1124–1129

```
1127 Записывает в srcAccelerationStructure значение srcAccelerationStructure_
1128 Возвращает *this
```

<a id="sym-1954803"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setSrcAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1131 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setSrcAccelerationStructure(AccelerationStructureKHR srcAccelerationStructure_)
```

Границы Ctags · строки 1131–1136

```
1134 Записывает в srcAccelerationStructure значение srcAccelerationStructure_
1135 Возвращает std::move( *this )
```

<a id="sym-1954804"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setDstAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1138 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setDstAccelerationStructure(AccelerationStructureKHR dstAccelerationStructure_)
```

Границы Ctags · строки 1138–1143

```
1141 Записывает в dstAccelerationStructure значение dstAccelerationStructure_
1142 Возвращает *this
```

<a id="sym-1954805"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setDstAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1145 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setDstAccelerationStructure(AccelerationStructureKHR dstAccelerationStructure_)
```

Границы Ctags · строки 1145–1150

```
1148 Записывает в dstAccelerationStructure значение dstAccelerationStructure_
1149 Возвращает std::move( *this )
```

<a id="sym-1954806"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setGeometryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1152 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setGeometryCount(uint32_t geometryCount_)
```

Границы Ctags · строки 1152–1156

```
1154 Записывает в geometryCount значение geometryCount_
1155 Возвращает *this
```

<a id="sym-1954807"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setGeometryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1158 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setGeometryCount(uint32_t geometryCount_)
```

Границы Ctags · строки 1158–1162

```
1160 Записывает в geometryCount значение geometryCount_
1161 Возвращает std::move( *this )
```

<a id="sym-1954808"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1164 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPGeometries(const AccelerationStructureGeometryKHR * pGeometries_)
```

Границы Ctags · строки 1164–1169

```
1167 Записывает в pGeometries значение pGeometries_
1168 Возвращает *this
```

<a id="sym-1954809"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1171 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPGeometries(const AccelerationStructureGeometryKHR * pGeometries_)
```

Границы Ctags · строки 1171–1176

```
1174 Записывает в pGeometries значение pGeometries_
1175 Возвращает std::move( *this )
```

<a id="sym-1954810"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1180 · function

```
AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setGeometries(ArrayProxyNoTemporaries<const AccelerationStructureGeometryKHR> const & geometries_)
```

AST · строки 1180–1185

```
1182 Записывает в geometryCount значение static_cast<uint32_t>( geometries_.size() )
1183 Записывает в pGeometries значение geometries_.data()
1184 Возвращает *this
```

<a id="sym-1954811"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPpGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1188 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPpGeometries(const AccelerationStructureGeometryKHR * const * ppGeometries_)
```

Границы Ctags · строки 1188–1193

```
1191 Записывает в ppGeometries значение ppGeometries_
1192 Возвращает *this
```

<a id="sym-1954812"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPpGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1195 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPpGeometries(const AccelerationStructureGeometryKHR * const * ppGeometries_)
```

Границы Ctags · строки 1195–1200

```
1198 Записывает в ppGeometries значение ppGeometries_
1199 Возвращает std::move( *this )
```

<a id="sym-1954813"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1204 · function

```
AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setPGeometries(ArrayProxyNoTemporaries<const AccelerationStructureGeometryKHR * const> const & pGeometries_)
```

AST · строки 1204–1209

```
1206 Записывает в geometryCount значение static_cast<uint32_t>( pGeometries_.size() )
1207 Записывает в ppGeometries значение pGeometries_.data()
1208 Возвращает *this
```

<a id="sym-1954814"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1212 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setScratchData(DeviceOrHostAddressKHR const & scratchData_)
```

Границы Ctags · строки 1212–1216

```
1214 Записывает в scratchData значение scratchData_
1215 Возвращает *this
```

<a id="sym-1954815"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1218 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildGeometryInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::setScratchData(DeviceOrHostAddressKHR const & scratchData_)
```

Границы Ctags · строки 1218–1222

```
1220 Записывает в scratchData значение scratchData_
1221 Возвращает std::move( *this )
```

<a id="sym-1954816"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1225 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR const&() const
```

Границы Ctags · строки 1225–1228

```
1227 Возвращает *reinterpret_cast<const VkAccelerationStructureBuildGeometryInfoKHR *>( this )
```

<a id="sym-1954817"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1230 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR&()
```

Границы Ctags · строки 1230–1233

```
1232 Возвращает *reinterpret_cast<VkAccelerationStructureBuildGeometryInfoKHR *>( this )
```

<a id="sym-1954818"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1235 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR const*() const
```

Границы Ctags · строки 1235–1238

```
1237 Возвращает reinterpret_cast<const VkAccelerationStructureBuildGeometryInfoKHR *>( this )
```

<a id="sym-1954819"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1240 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::operator VkAccelerationStructureBuildGeometryInfoKHR*()
```

Границы Ctags · строки 1240–1243

```
1242 Возвращает reinterpret_cast<VkAccelerationStructureBuildGeometryInfoKHR *>( this )
```

<a id="sym-1954820"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1257 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildGeometryInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, flags, mode, srcAccelerationStructure, dstAccelerationStructure, geometryCount, pGeometries, ppGeometries, scratchData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1257–1261

```
1259 Возвращает std::tie( sType, pNext, type, flags, mode, srcAccelerationStructure, dstAccelerationStructure, geometryCount, pGeometries, ppGeometries, scratchData )
```

<a id="sym-1954821"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::AccelerationStructureBuildRangeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1299 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::AccelerationStructureBuildRangeInfoKHR(uint32_t primitiveCount_={},uint32_t primitiveOffset_={},uint32_t firstVertex_={},uint32_t transformOffset_={} )
```

Границы Ctags · строки 1299–1308

```
1307 Пустое тело функции.
```

<a id="sym-1954822"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::AccelerationStructureBuildRangeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1310 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::AccelerationStructureBuildRangeInfoKHR(AccelerationStructureBuildRangeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954823"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::AccelerationStructureBuildRangeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1312 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::AccelerationStructureBuildRangeInfoKHR(VkAccelerationStructureBuildRangeInfoKHR const & rhs)
```

AST · строки 1312–1315

```
1313 Инициализирует — : AccelerationStructureBuildRangeInfoKHR( *reinterpret_cast<AccelerationStructureBuildRangeInfoKHR const *>( &rhs ) )
1314 Пустое тело функции.
```

<a id="sym-1954824"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1317 · prototype

```
AccelerationStructureBuildRangeInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator =(AccelerationStructureBuildRangeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954825"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1320 · function

```
AccelerationStructureBuildRangeInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator =(VkAccelerationStructureBuildRangeInfoKHR const & rhs)
```

Границы Ctags · строки 1320–1324

```
1322 Записывает в *this значение *reinterpret_cast<AccelerationStructureBuildRangeInfoKHR const *>( &rhs )
1323 Возвращает *this
```

<a id="sym-1954826"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1327 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveCount(uint32_t primitiveCount_)
```

Границы Ctags · строки 1327–1331

```
1329 Записывает в primitiveCount значение primitiveCount_
1330 Возвращает *this
```

<a id="sym-1954827"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1333 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveCount(uint32_t primitiveCount_)
```

Границы Ctags · строки 1333–1337

```
1335 Записывает в primitiveCount значение primitiveCount_
1336 Возвращает std::move( *this )
```

<a id="sym-1954828"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1339 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveOffset(uint32_t primitiveOffset_)
```

Границы Ctags · строки 1339–1343

```
1341 Записывает в primitiveOffset значение primitiveOffset_
1342 Возвращает *this
```

<a id="sym-1954829"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1345 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setPrimitiveOffset(uint32_t primitiveOffset_)
```

Границы Ctags · строки 1345–1349

```
1347 Записывает в primitiveOffset значение primitiveOffset_
1348 Возвращает std::move( *this )
```

<a id="sym-1954830"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setFirstVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1351 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setFirstVertex(uint32_t firstVertex_)
```

Границы Ctags · строки 1351–1355

```
1353 Записывает в firstVertex значение firstVertex_
1354 Возвращает *this
```

<a id="sym-1954831"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setFirstVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1357 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setFirstVertex(uint32_t firstVertex_)
```

Границы Ctags · строки 1357–1361

```
1359 Записывает в firstVertex значение firstVertex_
1360 Возвращает std::move( *this )
```

<a id="sym-1954832"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setTransformOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1363 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setTransformOffset(uint32_t transformOffset_)
```

Границы Ctags · строки 1363–1367

```
1365 Записывает в transformOffset значение transformOffset_
1366 Возвращает *this
```

<a id="sym-1954833"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setTransformOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1369 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureBuildRangeInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::setTransformOffset(uint32_t transformOffset_)
```

Границы Ctags · строки 1369–1373

```
1371 Записывает в transformOffset значение transformOffset_
1372 Возвращает std::move( *this )
```

<a id="sym-1954834"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1376 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR const&() const
```

Границы Ctags · строки 1376–1379

```
1378 Возвращает *reinterpret_cast<const VkAccelerationStructureBuildRangeInfoKHR *>( this )
```

<a id="sym-1954835"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1381 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR&()
```

Границы Ctags · строки 1381–1384

```
1383 Возвращает *reinterpret_cast<VkAccelerationStructureBuildRangeInfoKHR *>( this )
```

<a id="sym-1954836"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1386 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR const*() const
```

Границы Ctags · строки 1386–1389

```
1388 Возвращает reinterpret_cast<const VkAccelerationStructureBuildRangeInfoKHR *>( this )
```

<a id="sym-1954837"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1391 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator VkAccelerationStructureBuildRangeInfoKHR*()
```

Границы Ctags · строки 1391–1394

```
1393 Возвращает reinterpret_cast<VkAccelerationStructureBuildRangeInfoKHR *>( this )
```

<a id="sym-1954838"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1397 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  primitiveCount, primitiveOffset, firstVertex, transformOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1397–1400

```
1399 Возвращает std::tie( primitiveCount, primitiveOffset, firstVertex, transformOffset )
```

<a id="sym-1954839"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1404 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator <=>(AccelerationStructureBuildRangeInfoKHR const &) const
```

Явное объявление · строки 1404–1404

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954840"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1406 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator ==(AccelerationStructureBuildRangeInfoKHR const & rhs) const
```

AST · строки 1406–1414

```
1408 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
1409   Возвращает this->reflect() == rhs.reflect()
1410   Ветка препроцессора — # else
1411     Возвращает ( primitiveCount == rhs.primitiveCount ) && ( primitiveOffset == rhs.primitiveOffset ) && ( firstVertex == rhs.firstVertex ) && ( transformOffset == rhs.transformOffset )
```

<a id="sym-1954841"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1416 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureBuildRangeInfoKHR::operator !=(AccelerationStructureBuildRangeInfoKHR const & rhs) const
```

AST · строки 1416–1419

```
1418 Возвращает !operator==( rhs )
```

<a id="sym-1954842"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::AccelerationStructureBuildSizesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1447 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::AccelerationStructureBuildSizesInfoKHR(DeviceSize accelerationStructureSize_={},DeviceSize updateScratchSize_={},DeviceSize buildScratchSize_={},void * pNext_=nullptr)
```

Границы Ctags · строки 1447–1456

```
1455 Пустое тело функции.
```

<a id="sym-1954843"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::AccelerationStructureBuildSizesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1458 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::AccelerationStructureBuildSizesInfoKHR(AccelerationStructureBuildSizesInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954844"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::AccelerationStructureBuildSizesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1460 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::AccelerationStructureBuildSizesInfoKHR(VkAccelerationStructureBuildSizesInfoKHR const & rhs)
```

AST · строки 1460–1463

```
1461 Инициализирует — : AccelerationStructureBuildSizesInfoKHR( *reinterpret_cast<AccelerationStructureBuildSizesInfoKHR const *>( &rhs ) )
1462 Пустое тело функции.
```

<a id="sym-1954845"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1465 · prototype

```
AccelerationStructureBuildSizesInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator =(AccelerationStructureBuildSizesInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954846"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1468 · function

```
AccelerationStructureBuildSizesInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator =(VkAccelerationStructureBuildSizesInfoKHR const & rhs)
```

Границы Ctags · строки 1468–1472

```
1470 Записывает в *this значение *reinterpret_cast<AccelerationStructureBuildSizesInfoKHR const *>( &rhs )
1471 Возвращает *this
```

<a id="sym-1954847"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1474 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR const&() const
```

Границы Ctags · строки 1474–1477

```
1476 Возвращает *reinterpret_cast<const VkAccelerationStructureBuildSizesInfoKHR *>( this )
```

<a id="sym-1954848"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1479 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR&()
```

Границы Ctags · строки 1479–1482

```
1481 Возвращает *reinterpret_cast<VkAccelerationStructureBuildSizesInfoKHR *>( this )
```

<a id="sym-1954849"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1484 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR const*() const
```

Границы Ctags · строки 1484–1487

```
1486 Возвращает reinterpret_cast<const VkAccelerationStructureBuildSizesInfoKHR *>( this )
```

<a id="sym-1954850"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1489 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator VkAccelerationStructureBuildSizesInfoKHR*()
```

Границы Ctags · строки 1489–1492

```
1491 Возвращает reinterpret_cast<VkAccelerationStructureBuildSizesInfoKHR *>( this )
```

<a id="sym-1954851"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1495 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructureSize, updateScratchSize, buildScratchSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1495–1498

```
1497 Возвращает std::tie( sType, pNext, accelerationStructureSize, updateScratchSize, buildScratchSize )
```

<a id="sym-1954852"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1502 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator <=>(AccelerationStructureBuildSizesInfoKHR const &) const
```

Явное объявление · строки 1502–1502

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954853"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1504 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator ==(AccelerationStructureBuildSizesInfoKHR const & rhs) const
```

AST · строки 1504–1512

```
1506 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
1507   Возвращает this->reflect() == rhs.reflect()
1508   Ветка препроцессора — # else
1509     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructureSize == rhs.accelerationStructureSize ) && ( updateScratchSize == rhs.updateScratchSize ) && ( buildScratchSize == rhs.buildScratchSize )
```

<a id="sym-1954854"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1514 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureBuildSizesInfoKHR::operator !=(AccelerationStructureBuildSizesInfoKHR const & rhs) const
```

AST · строки 1514–1517

```
1516 Возвращает !operator==( rhs )
```

<a id="sym-1954855"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::AccelerationStructureCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1552 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::AccelerationStructureCaptureDescriptorDataInfoEXT(AccelerationStructureKHR accelerationStructure_={},AccelerationStructureNV accelerationStructureNV_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 1552–1559

```
1558 Пустое тело функции.
```

<a id="sym-1954856"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::AccelerationStructureCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1562 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::AccelerationStructureCaptureDescriptorDataInfoEXT(AccelerationStructureCaptureDescriptorDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954857"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::AccelerationStructureCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1564 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::AccelerationStructureCaptureDescriptorDataInfoEXT(VkAccelerationStructureCaptureDescriptorDataInfoEXT const & rhs)
```

AST · строки 1564–1567

```
1565 Инициализирует — : AccelerationStructureCaptureDescriptorDataInfoEXT( *reinterpret_cast<AccelerationStructureCaptureDescriptorDataInfoEXT const *>( &rhs ) )
1566 Пустое тело функции.
```

<a id="sym-1954858"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1570 · prototype

```
AccelerationStructureCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator =(AccelerationStructureCaptureDescriptorDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954859"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1573 · function

```
AccelerationStructureCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator =(VkAccelerationStructureCaptureDescriptorDataInfoEXT const & rhs)
```

Границы Ctags · строки 1573–1577

```
1575 Записывает в *this значение *reinterpret_cast<AccelerationStructureCaptureDescriptorDataInfoEXT const *>( &rhs )
1576 Возвращает *this
```

<a id="sym-1954860"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1580 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 1580–1584

```
1582 Записывает в pNext значение pNext_
1583 Возвращает *this
```

<a id="sym-1954861"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1586 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 1586–1590

```
1588 Записывает в pNext значение pNext_
1589 Возвращает std::move( *this )
```

<a id="sym-1954862"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1592 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructure(AccelerationStructureKHR accelerationStructure_)
```

Границы Ctags · строки 1592–1597

```
1595 Записывает в accelerationStructure значение accelerationStructure_
1596 Возвращает *this
```

<a id="sym-1954863"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1599 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructure(AccelerationStructureKHR accelerationStructure_)
```

Границы Ctags · строки 1599–1604

```
1602 Записывает в accelerationStructure значение accelerationStructure_
1603 Возвращает std::move( *this )
```

<a id="sym-1954864"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1606 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructureNV(AccelerationStructureNV accelerationStructureNV_)
```

Границы Ctags · строки 1606–1611

```
1609 Записывает в accelerationStructureNV значение accelerationStructureNV_
1610 Возвращает *this
```

<a id="sym-1954865"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1614 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::setAccelerationStructureNV(AccelerationStructureNV accelerationStructureNV_)
```

AST · строки 1614–1619

```
1617 Записывает в accelerationStructureNV значение accelerationStructureNV_
1618 Возвращает std::move( *this )
```

<a id="sym-1954866"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1622 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT const&() const
```

Границы Ctags · строки 1622–1625

```
1624 Возвращает *reinterpret_cast<const VkAccelerationStructureCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1954867"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1627 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT&()
```

Границы Ctags · строки 1627–1630

```
1629 Возвращает *reinterpret_cast<VkAccelerationStructureCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1954868"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1632 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT const*() const
```

Границы Ctags · строки 1632–1635

```
1634 Возвращает reinterpret_cast<const VkAccelerationStructureCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1954869"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1637 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator VkAccelerationStructureCaptureDescriptorDataInfoEXT*()
```

Границы Ctags · строки 1637–1640

```
1639 Возвращает reinterpret_cast<VkAccelerationStructureCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1954870"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1644 · function

```
std::tuple<StructureType const &,const void * const &,AccelerationStructureKHR const &,AccelerationStructureNV const &> VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructure, accelerationStructureNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1644–1647

```
1646 Возвращает std::tie( sType, pNext, accelerationStructure, accelerationStructureNV )
```

<a id="sym-1954871"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1651 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator <=>(AccelerationStructureCaptureDescriptorDataInfoEXT const &) const
```

Явное объявление · строки 1651–1651

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954872"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1653 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator ==(AccelerationStructureCaptureDescriptorDataInfoEXT const & rhs) const
```

AST · строки 1653–1661

```
1655 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
1656   Возвращает this->reflect() == rhs.reflect()
1657   Ветка препроцессора — # else
1658     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructure == rhs.accelerationStructure ) && ( accelerationStructureNV == rhs.accelerationStructureNV )
```

<a id="sym-1954873"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1663 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureCaptureDescriptorDataInfoEXT::operator !=(AccelerationStructureCaptureDescriptorDataInfoEXT const & rhs) const
```

AST · строки 1663–1666

```
1665 Возвращает !operator==( rhs )
```

<a id="sym-1954874"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::AccelerationStructureCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1700 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::AccelerationStructureCreateInfoKHR(AccelerationStructureCreateFlagsKHR createFlags_={},Buffer buffer_={},DeviceSize offset_={},DeviceSize size_={},AccelerationStructureTypeKHR type_=AccelerationStructureTypeKHR::eTopLevel,DeviceAddress deviceAddress_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 1700–1715

```
1714 Пустое тело функции.
```

<a id="sym-1954875"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::AccelerationStructureCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1717 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::AccelerationStructureCreateInfoKHR(AccelerationStructureCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954876"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::AccelerationStructureCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1719 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::AccelerationStructureCreateInfoKHR(VkAccelerationStructureCreateInfoKHR const & rhs)
```

AST · строки 1719–1722

```
1720 Инициализирует — : AccelerationStructureCreateInfoKHR( *reinterpret_cast<AccelerationStructureCreateInfoKHR const *>( &rhs ) )
1721 Пустое тело функции.
```

<a id="sym-1954877"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1724 · prototype

```
AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator =(AccelerationStructureCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954878"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1727 · function

```
AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator =(VkAccelerationStructureCreateInfoKHR const & rhs)
```

Границы Ctags · строки 1727–1731

```
1729 Записывает в *this значение *reinterpret_cast<AccelerationStructureCreateInfoKHR const *>( &rhs )
1730 Возвращает *this
```

<a id="sym-1954879"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1734 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 1734–1738

```
1736 Записывает в pNext значение pNext_
1737 Возвращает *this
```

<a id="sym-1954880"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1740 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 1740–1744

```
1742 Записывает в pNext значение pNext_
1743 Возвращает std::move( *this )
```

<a id="sym-1954881"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1746 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setCreateFlags(AccelerationStructureCreateFlagsKHR createFlags_)
```

Границы Ctags · строки 1746–1750

```
1748 Записывает в createFlags значение createFlags_
1749 Возвращает *this
```

<a id="sym-1954882"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1752 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setCreateFlags(AccelerationStructureCreateFlagsKHR createFlags_)
```

Границы Ctags · строки 1752–1756

```
1754 Записывает в createFlags значение createFlags_
1755 Возвращает std::move( *this )
```

<a id="sym-1954883"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1758 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 1758–1762

```
1760 Записывает в buffer значение buffer_
1761 Возвращает *this
```

<a id="sym-1954884"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1764 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 1764–1768

```
1766 Записывает в buffer значение buffer_
1767 Возвращает std::move( *this )
```

<a id="sym-1954885"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1770 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 1770–1774

```
1772 Записывает в offset значение offset_
1773 Возвращает *this
```

<a id="sym-1954886"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1776 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 1776–1780

```
1778 Записывает в offset значение offset_
1779 Возвращает std::move( *this )
```

<a id="sym-1954887"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1782 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setSize(DeviceSize size_)
```

Границы Ctags · строки 1782–1786

```
1784 Записывает в size значение size_
1785 Возвращает *this
```

<a id="sym-1954888"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1788 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setSize(DeviceSize size_)
```

Границы Ctags · строки 1788–1792

```
1790 Записывает в size значение size_
1791 Возвращает std::move( *this )
```

<a id="sym-1954889"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1794 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setType(AccelerationStructureTypeKHR type_)
```

Границы Ctags · строки 1794–1798

```
1796 Записывает в type значение type_
1797 Возвращает *this
```

<a id="sym-1954890"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1800 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setType(AccelerationStructureTypeKHR type_)
```

Границы Ctags · строки 1800–1804

```
1802 Записывает в type значение type_
1803 Возвращает std::move( *this )
```

<a id="sym-1954891"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1806 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 1806–1810

```
1808 Записывает в deviceAddress значение deviceAddress_
1809 Возвращает *this
```

<a id="sym-1954892"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1812 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 1812–1816

```
1814 Записывает в deviceAddress значение deviceAddress_
1815 Возвращает std::move( *this )
```

<a id="sym-1954893"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1819 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR const&() const
```

Границы Ctags · строки 1819–1822

```
1821 Возвращает *reinterpret_cast<const VkAccelerationStructureCreateInfoKHR *>( this )
```

<a id="sym-1954894"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1824 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR&()
```

Границы Ctags · строки 1824–1827

```
1826 Возвращает *reinterpret_cast<VkAccelerationStructureCreateInfoKHR *>( this )
```

<a id="sym-1954895"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1829 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR const*() const
```

Границы Ctags · строки 1829–1832

```
1831 Возвращает reinterpret_cast<const VkAccelerationStructureCreateInfoKHR *>( this )
```

<a id="sym-1954896"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1834 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator VkAccelerationStructureCreateInfoKHR*()
```

Границы Ctags · строки 1834–1837

```
1836 Возвращает reinterpret_cast<VkAccelerationStructureCreateInfoKHR *>( this )
```

<a id="sym-1954897"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1848 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, createFlags, buffer, offset, size, type, deviceAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1848–1851

```
1850 Возвращает std::tie( sType, pNext, createFlags, buffer, offset, size, type, deviceAddress )
```

<a id="sym-1954898"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1855 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator <=>(AccelerationStructureCreateInfoKHR const &) const
```

Явное объявление · строки 1855–1855

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954899"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1857 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator ==(AccelerationStructureCreateInfoKHR const & rhs) const
```

AST · строки 1857–1865

```
1859 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
1860   Возвращает this->reflect() == rhs.reflect()
1861   Ветка препроцессора — # else
1862     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( createFlags == rhs.createFlags ) && ( buffer == rhs.buffer ) && ( offset == rhs.offset ) && ( size == rhs.size ) && ( type == rhs.type ) && ( deviceAddress == rhs.deviceAddress )
```

<a id="sym-1954900"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1867 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoKHR::operator !=(AccelerationStructureCreateInfoKHR const & rhs) const
```

AST · строки 1867–1870

```
1869 Возвращает !operator==( rhs )
```

<a id="sym-1954901"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::GeometryTrianglesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1907 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::GeometryTrianglesNV(Buffer vertexData_={},DeviceSize vertexOffset_={},uint32_t vertexCount_={},DeviceSize vertexStride_={},Format vertexFormat_=Format::eUndefined,Buffer indexData_={},DeviceSize indexOffset_={},uint32_t indexCount_={},IndexType indexType_=IndexType::eUint16,Buffer transformData_={},DeviceSize transformOffset_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 1907–1932

```
1931 Пустое тело функции.
```

<a id="sym-1954902"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::GeometryTrianglesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1934 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::GeometryTrianglesNV(GeometryTrianglesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954903"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::GeometryTrianglesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1936 · function

```
VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::GeometryTrianglesNV(VkGeometryTrianglesNV const & rhs)
```

AST · строки 1936–1938

```
1936 Инициализирует — : GeometryTrianglesNV( *reinterpret_cast<GeometryTrianglesNV const *>( &rhs ) )
1937 Пустое тело функции.
```

<a id="sym-1954904"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1940 · prototype

```
GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator =(GeometryTrianglesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954905"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1943 · function

```
GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator =(VkGeometryTrianglesNV const & rhs)
```

Границы Ctags · строки 1943–1947

```
1945 Записывает в *this значение *reinterpret_cast<GeometryTrianglesNV const *>( &rhs )
1946 Возвращает *this
```

<a id="sym-1954906"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1950 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 1950–1954

```
1952 Записывает в pNext значение pNext_
1953 Возвращает *this
```

<a id="sym-1954907"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1956 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 1956–1960

```
1958 Записывает в pNext значение pNext_
1959 Возвращает std::move( *this )
```

<a id="sym-1954908"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1962 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexData(Buffer vertexData_)
```

Границы Ctags · строки 1962–1966

```
1964 Записывает в vertexData значение vertexData_
1965 Возвращает *this
```

<a id="sym-1954909"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1968 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexData(Buffer vertexData_)
```

Границы Ctags · строки 1968–1972

```
1970 Записывает в vertexData значение vertexData_
1971 Возвращает std::move( *this )
```

<a id="sym-1954910"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1974 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexOffset(DeviceSize vertexOffset_)
```

Границы Ctags · строки 1974–1978

```
1976 Записывает в vertexOffset значение vertexOffset_
1977 Возвращает *this
```

<a id="sym-1954911"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1980 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexOffset(DeviceSize vertexOffset_)
```

Границы Ctags · строки 1980–1984

```
1982 Записывает в vertexOffset значение vertexOffset_
1983 Возвращает std::move( *this )
```

<a id="sym-1954912"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1986 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 1986–1990

```
1988 Записывает в vertexCount значение vertexCount_
1989 Возвращает *this
```

<a id="sym-1954913"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1992 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 1992–1996

```
1994 Записывает в vertexCount значение vertexCount_
1995 Возвращает std::move( *this )
```

<a id="sym-1954914"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 1998 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 1998–2002

```
2000 Записывает в vertexStride значение vertexStride_
2001 Возвращает *this
```

<a id="sym-1954915"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2004 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 2004–2008

```
2006 Записывает в vertexStride значение vertexStride_
2007 Возвращает std::move( *this )
```

<a id="sym-1954916"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2010 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 2010–2014

```
2012 Записывает в vertexFormat значение vertexFormat_
2013 Возвращает *this
```

<a id="sym-1954917"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2016 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 2016–2020

```
2018 Записывает в vertexFormat значение vertexFormat_
2019 Возвращает std::move( *this )
```

<a id="sym-1954918"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2022 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexData(Buffer indexData_)
```

Границы Ctags · строки 2022–2026

```
2024 Записывает в indexData значение indexData_
2025 Возвращает *this
```

<a id="sym-1954919"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2028 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexData(Buffer indexData_)
```

Границы Ctags · строки 2028–2032

```
2030 Записывает в indexData значение indexData_
2031 Возвращает std::move( *this )
```

<a id="sym-1954920"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2034 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexOffset(DeviceSize indexOffset_)
```

Границы Ctags · строки 2034–2038

```
2036 Записывает в indexOffset значение indexOffset_
2037 Возвращает *this
```

<a id="sym-1954921"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2040 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexOffset(DeviceSize indexOffset_)
```

Границы Ctags · строки 2040–2044

```
2042 Записывает в indexOffset значение indexOffset_
2043 Возвращает std::move( *this )
```

<a id="sym-1954922"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2046 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexCount(uint32_t indexCount_)
```

Границы Ctags · строки 2046–2050

```
2048 Записывает в indexCount значение indexCount_
2049 Возвращает *this
```

<a id="sym-1954923"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2052 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexCount(uint32_t indexCount_)
```

Границы Ctags · строки 2052–2056

```
2054 Записывает в indexCount значение indexCount_
2055 Возвращает std::move( *this )
```

<a id="sym-1954924"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2058 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 2058–2062

```
2060 Записывает в indexType значение indexType_
2061 Возвращает *this
```

<a id="sym-1954925"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2064 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 2064–2068

```
2066 Записывает в indexType значение indexType_
2067 Возвращает std::move( *this )
```

<a id="sym-1954926"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2070 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformData(Buffer transformData_)
```

Границы Ctags · строки 2070–2074

```
2072 Записывает в transformData значение transformData_
2073 Возвращает *this
```

<a id="sym-1954927"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2076 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformData(Buffer transformData_)
```

Границы Ctags · строки 2076–2080

```
2078 Записывает в transformData значение transformData_
2079 Возвращает std::move( *this )
```

<a id="sym-1954928"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2082 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV & VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformOffset(DeviceSize transformOffset_)
```

Границы Ctags · строки 2082–2086

```
2084 Записывает в transformOffset значение transformOffset_
2085 Возвращает *this
```

<a id="sym-1954929"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2088 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryTrianglesNV && VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::setTransformOffset(DeviceSize transformOffset_)
```

Границы Ctags · строки 2088–2092

```
2090 Записывает в transformOffset значение transformOffset_
2091 Возвращает std::move( *this )
```

<a id="sym-1954930"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2095 · function

```
VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV const&() const
```

Границы Ctags · строки 2095–2098

```
2097 Возвращает *reinterpret_cast<const VkGeometryTrianglesNV *>( this )
```

<a id="sym-1954931"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2100 · function

```
VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV&()
```

Границы Ctags · строки 2100–2103

```
2102 Возвращает *reinterpret_cast<VkGeometryTrianglesNV *>( this )
```

<a id="sym-1954932"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2105 · function

```
VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV const*() const
```

Границы Ctags · строки 2105–2108

```
2107 Возвращает reinterpret_cast<const VkGeometryTrianglesNV *>( this )
```

<a id="sym-1954933"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2110 · function

```
VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator VkGeometryTrianglesNV*()
```

Границы Ctags · строки 2110–2113

```
2112 Возвращает reinterpret_cast<VkGeometryTrianglesNV *>( this )
```

<a id="sym-1954934"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2129 · function

```
VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexData, vertexOffset, vertexCount, vertexStride, vertexFormat, indexData, indexOffset, indexCount, indexType, transformData, transformOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2129–2144

```
2131 Возвращает std::tie( sType, pNext, vertexData, vertexOffset, vertexCount, vertexStride, vertexFormat, indexData, indexOffset, indexCount, indexType, transformData, transformOffset )
```

<a id="sym-1954935"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2148 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator <=>(GeometryTrianglesNV const &) const
```

Явное объявление · строки 2148–2148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954936"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2150 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator ==(GeometryTrianglesNV const & rhs) const
```

AST · строки 2150–2160

```
2152 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
2153   Возвращает this->reflect() == rhs.reflect()
2154   Ветка препроцессора — # else
2155     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( vertexData == rhs.vertexData ) && ( vertexOffset == rhs.vertexOffset ) && ( vertexCount == rhs.vertexCount ) && ( vertexStride == rhs.vertexStride ) && ( vertexFormat == rhs.vertexFormat ) && ( indexData == rhs.indexData ) && ( indexOffset == rhs.indexOffset ) && ( indexCount == rhs.indexCount ) && ( indexType == rhs.indexType ) && ( transformData == rhs.transformData ) && ( transformOffset == rhs.transformOffset )
```

<a id="sym-1954937"></a>

## VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2162 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryTrianglesNV::operator !=(GeometryTrianglesNV const & rhs) const
```

AST · строки 2162–2165

```
2164 Возвращает !operator==( rhs )
```

<a id="sym-1954938"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::GeometryAABBNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2207 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryAABBNV::GeometryAABBNV(Buffer aabbData_={},uint32_t numAABBs_={},uint32_t stride_={},DeviceSize offset_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 2207–2215

```
2214 Пустое тело функции.
```

<a id="sym-1954939"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::GeometryAABBNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2217 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryAABBNV::GeometryAABBNV(GeometryAABBNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954940"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::GeometryAABBNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2219 · function

```
VULKAN_HPP_NAMESPACE::GeometryAABBNV::GeometryAABBNV(VkGeometryAABBNV const & rhs)
```

AST · строки 2219–2219

```
2219 Инициализирует — : GeometryAABBNV( *reinterpret_cast<GeometryAABBNV const *>( &rhs ) )
2219 Пустое тело функции.
```

<a id="sym-1954941"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2221 · prototype

```
GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator =(GeometryAABBNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954942"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2224 · function

```
GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator =(VkGeometryAABBNV const & rhs)
```

Границы Ctags · строки 2224–2228

```
2226 Записывает в *this значение *reinterpret_cast<GeometryAABBNV const *>( &rhs )
2227 Возвращает *this
```

<a id="sym-1954943"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2231 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2231–2235

```
2233 Записывает в pNext значение pNext_
2234 Возвращает *this
```

<a id="sym-1954944"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2237 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV && VULKAN_HPP_NAMESPACE::GeometryAABBNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2237–2241

```
2239 Записывает в pNext значение pNext_
2240 Возвращает std::move( *this )
```

<a id="sym-1954945"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setAabbData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2243 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::setAabbData(Buffer aabbData_)
```

Границы Ctags · строки 2243–2247

```
2245 Записывает в aabbData значение aabbData_
2246 Возвращает *this
```

<a id="sym-1954946"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setAabbData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2249 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV && VULKAN_HPP_NAMESPACE::GeometryAABBNV::setAabbData(Buffer aabbData_)
```

Границы Ctags · строки 2249–2253

```
2251 Записывает в aabbData значение aabbData_
2252 Возвращает std::move( *this )
```

<a id="sym-1954947"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setNumAABBs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2255 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::setNumAABBs(uint32_t numAABBs_)
```

Границы Ctags · строки 2255–2259

```
2257 Записывает в numAABBs значение numAABBs_
2258 Возвращает *this
```

<a id="sym-1954948"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setNumAABBs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2261 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV && VULKAN_HPP_NAMESPACE::GeometryAABBNV::setNumAABBs(uint32_t numAABBs_)
```

Границы Ctags · строки 2261–2265

```
2263 Записывает в numAABBs значение numAABBs_
2264 Возвращает std::move( *this )
```

<a id="sym-1954949"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2267 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::setStride(uint32_t stride_)
```

Границы Ctags · строки 2267–2271

```
2269 Записывает в stride значение stride_
2270 Возвращает *this
```

<a id="sym-1954950"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2273 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV && VULKAN_HPP_NAMESPACE::GeometryAABBNV::setStride(uint32_t stride_)
```

Границы Ctags · строки 2273–2277

```
2275 Записывает в stride значение stride_
2276 Возвращает std::move( *this )
```

<a id="sym-1954951"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2279 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV & VULKAN_HPP_NAMESPACE::GeometryAABBNV::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 2279–2283

```
2281 Записывает в offset значение offset_
2282 Возвращает *this
```

<a id="sym-1954952"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2285 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryAABBNV && VULKAN_HPP_NAMESPACE::GeometryAABBNV::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 2285–2289

```
2287 Записывает в offset значение offset_
2288 Возвращает std::move( *this )
```

<a id="sym-1954953"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2292 · function

```
VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV const&() const
```

Границы Ctags · строки 2292–2295

```
2294 Возвращает *reinterpret_cast<const VkGeometryAABBNV *>( this )
```

<a id="sym-1954954"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2297 · function

```
VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV&()
```

Границы Ctags · строки 2297–2300

```
2299 Возвращает *reinterpret_cast<VkGeometryAABBNV *>( this )
```

<a id="sym-1954955"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2302 · function

```
VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV const*() const
```

Границы Ctags · строки 2302–2305

```
2304 Возвращает reinterpret_cast<const VkGeometryAABBNV *>( this )
```

<a id="sym-1954956"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2307 · function

```
VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator VkGeometryAABBNV*()
```

Границы Ctags · строки 2307–2310

```
2309 Возвращает reinterpret_cast<VkGeometryAABBNV *>( this )
```

<a id="sym-1954957"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2314 · function

```
std::tuple<StructureType const &,const void * const &,Buffer const &,uint32_t const &,uint32_t const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::GeometryAABBNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, aabbData, numAABBs, stride, offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2314–2317

```
2316 Возвращает std::tie( sType, pNext, aabbData, numAABBs, stride, offset )
```

<a id="sym-1954958"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2321 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator <=>(GeometryAABBNV const &) const
```

Явное объявление · строки 2321–2321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954959"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2323 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator ==(GeometryAABBNV const & rhs) const
```

AST · строки 2323–2331

```
2325 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
2326   Возвращает this->reflect() == rhs.reflect()
2327   Ветка препроцессора — # else
2328     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( aabbData == rhs.aabbData ) && ( numAABBs == rhs.numAABBs ) && ( stride == rhs.stride ) && ( offset == rhs.offset )
```

<a id="sym-1954960"></a>

## VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2333 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryAABBNV::operator !=(GeometryAABBNV const & rhs) const
```

AST · строки 2333–2336

```
2335 Возвращает !operator==( rhs )
```

<a id="sym-1954961"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::GeometryDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2368 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryDataNV::GeometryDataNV(GeometryTrianglesNV triangles_={},GeometryAABBNV aabbs_={} )
```

Границы Ctags · строки 2368–2372

```
2371 Пустое тело функции.
```

<a id="sym-1954962"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::GeometryDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2374 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryDataNV::GeometryDataNV(GeometryDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954963"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::GeometryDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2376 · function

```
VULKAN_HPP_NAMESPACE::GeometryDataNV::GeometryDataNV(VkGeometryDataNV const & rhs)
```

AST · строки 2376–2376

```
2376 Инициализирует — : GeometryDataNV( *reinterpret_cast<GeometryDataNV const *>( &rhs ) )
2376 Пустое тело функции.
```

<a id="sym-1954964"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2378 · prototype

```
GeometryDataNV & VULKAN_HPP_NAMESPACE::GeometryDataNV::operator =(GeometryDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954965"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2381 · function

```
GeometryDataNV & VULKAN_HPP_NAMESPACE::GeometryDataNV::operator =(VkGeometryDataNV const & rhs)
```

Границы Ctags · строки 2381–2385

```
2383 Записывает в *this значение *reinterpret_cast<GeometryDataNV const *>( &rhs )
2384 Возвращает *this
```

<a id="sym-1954966"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::setTriangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2388 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryDataNV & VULKAN_HPP_NAMESPACE::GeometryDataNV::setTriangles(GeometryTrianglesNV const & triangles_)
```

Границы Ctags · строки 2388–2392

```
2390 Записывает в triangles значение triangles_
2391 Возвращает *this
```

<a id="sym-1954967"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::setTriangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2394 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryDataNV && VULKAN_HPP_NAMESPACE::GeometryDataNV::setTriangles(GeometryTrianglesNV const & triangles_)
```

Границы Ctags · строки 2394–2398

```
2396 Записывает в triangles значение triangles_
2397 Возвращает std::move( *this )
```

<a id="sym-1954968"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::setAabbs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2400 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryDataNV & VULKAN_HPP_NAMESPACE::GeometryDataNV::setAabbs(GeometryAABBNV const & aabbs_)
```

Границы Ctags · строки 2400–2404

```
2402 Записывает в aabbs значение aabbs_
2403 Возвращает *this
```

<a id="sym-1954969"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::setAabbs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2406 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryDataNV && VULKAN_HPP_NAMESPACE::GeometryDataNV::setAabbs(GeometryAABBNV const & aabbs_)
```

Границы Ctags · строки 2406–2410

```
2408 Записывает в aabbs значение aabbs_
2409 Возвращает std::move( *this )
```

<a id="sym-1954970"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2413 · function

```
VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV const&() const
```

Границы Ctags · строки 2413–2416

```
2415 Возвращает *reinterpret_cast<const VkGeometryDataNV *>( this )
```

<a id="sym-1954971"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2418 · function

```
VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV&()
```

Границы Ctags · строки 2418–2421

```
2420 Возвращает *reinterpret_cast<VkGeometryDataNV *>( this )
```

<a id="sym-1954972"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2423 · function

```
VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV const*() const
```

Границы Ctags · строки 2423–2426

```
2425 Возвращает reinterpret_cast<const VkGeometryDataNV *>( this )
```

<a id="sym-1954973"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2428 · function

```
VULKAN_HPP_NAMESPACE::GeometryDataNV::operator VkGeometryDataNV*()
```

Границы Ctags · строки 2428–2431

```
2430 Возвращает reinterpret_cast<VkGeometryDataNV *>( this )
```

<a id="sym-1954974"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2434 · function

```
std::tuple<GeometryTrianglesNV const &,GeometryAABBNV const &> VULKAN_HPP_NAMESPACE::GeometryDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  triangles, aabbs . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2434–2437

```
2436 Возвращает std::tie( triangles, aabbs )
```

<a id="sym-1954975"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2441 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeometryDataNV::operator <=>(GeometryDataNV const &) const
```

Явное объявление · строки 2441–2441

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954976"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2443 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryDataNV::operator ==(GeometryDataNV const & rhs) const
```

AST · строки 2443–2450

```
2445 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
2446   Возвращает this->reflect() == rhs.reflect()
2447   Ветка препроцессора — # else
2448     Возвращает ( triangles == rhs.triangles ) && ( aabbs == rhs.aabbs )
```

<a id="sym-1954977"></a>

## VULKAN_HPP_NAMESPACE::GeometryDataNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2452 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryDataNV::operator !=(GeometryDataNV const & rhs) const
```

AST · строки 2452–2455

```
2454 Возвращает !operator==( rhs )
```

<a id="sym-1954978"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::GeometryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2480 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryNV::GeometryNV(GeometryTypeKHR geometryType_=GeometryTypeKHR::eTriangles,GeometryDataNV geometry_={},GeometryFlagsKHR flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 2480–2489

```
2488 Пустое тело функции.
```

<a id="sym-1954979"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::GeometryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2491 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeometryNV::GeometryNV(GeometryNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954980"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::GeometryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2493 · function

```
VULKAN_HPP_NAMESPACE::GeometryNV::GeometryNV(VkGeometryNV const & rhs)
```

AST · строки 2493–2493

```
2493 Инициализирует — : GeometryNV( *reinterpret_cast<GeometryNV const *>( &rhs ) )
2493 Пустое тело функции.
```

<a id="sym-1954981"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2495 · prototype

```
GeometryNV & VULKAN_HPP_NAMESPACE::GeometryNV::operator =(GeometryNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1954982"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2498 · function

```
GeometryNV & VULKAN_HPP_NAMESPACE::GeometryNV::operator =(VkGeometryNV const & rhs)
```

Границы Ctags · строки 2498–2502

```
2500 Записывает в *this значение *reinterpret_cast<GeometryNV const *>( &rhs )
2501 Возвращает *this
```

<a id="sym-1954983"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2505 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV & VULKAN_HPP_NAMESPACE::GeometryNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2505–2509

```
2507 Записывает в pNext значение pNext_
2508 Возвращает *this
```

<a id="sym-1954984"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2511 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV && VULKAN_HPP_NAMESPACE::GeometryNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2511–2515

```
2513 Записывает в pNext значение pNext_
2514 Возвращает std::move( *this )
```

<a id="sym-1954985"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setGeometryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2517 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV & VULKAN_HPP_NAMESPACE::GeometryNV::setGeometryType(GeometryTypeKHR geometryType_)
```

Границы Ctags · строки 2517–2521

```
2519 Записывает в geometryType значение geometryType_
2520 Возвращает *this
```

<a id="sym-1954986"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setGeometryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2523 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV && VULKAN_HPP_NAMESPACE::GeometryNV::setGeometryType(GeometryTypeKHR geometryType_)
```

Границы Ctags · строки 2523–2527

```
2525 Записывает в geometryType значение geometryType_
2526 Возвращает std::move( *this )
```

<a id="sym-1954987"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setGeometry

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2529 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV & VULKAN_HPP_NAMESPACE::GeometryNV::setGeometry(GeometryDataNV const & geometry_)
```

Границы Ctags · строки 2529–2533

```
2531 Записывает в geometry значение geometry_
2532 Возвращает *this
```

<a id="sym-1954988"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setGeometry

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2535 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV && VULKAN_HPP_NAMESPACE::GeometryNV::setGeometry(GeometryDataNV const & geometry_)
```

Границы Ctags · строки 2535–2539

```
2537 Записывает в geometry значение geometry_
2538 Возвращает std::move( *this )
```

<a id="sym-1954989"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2541 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV & VULKAN_HPP_NAMESPACE::GeometryNV::setFlags(GeometryFlagsKHR flags_)
```

Границы Ctags · строки 2541–2545

```
2543 Записывает в flags значение flags_
2544 Возвращает *this
```

<a id="sym-1954990"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2547 · function

```
VULKAN_HPP_CONSTEXPR_14 GeometryNV && VULKAN_HPP_NAMESPACE::GeometryNV::setFlags(GeometryFlagsKHR flags_)
```

Границы Ctags · строки 2547–2551

```
2549 Записывает в flags значение flags_
2550 Возвращает std::move( *this )
```

<a id="sym-1954991"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2554 · function

```
VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV const&() const
```

Границы Ctags · строки 2554–2557

```
2556 Возвращает *reinterpret_cast<const VkGeometryNV *>( this )
```

<a id="sym-1954992"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2559 · function

```
VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV&()
```

Границы Ctags · строки 2559–2562

```
2561 Возвращает *reinterpret_cast<VkGeometryNV *>( this )
```

<a id="sym-1954993"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2564 · function

```
VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV const*() const
```

Границы Ctags · строки 2564–2567

```
2566 Возвращает reinterpret_cast<const VkGeometryNV *>( this )
```

<a id="sym-1954994"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2569 · function

```
VULKAN_HPP_NAMESPACE::GeometryNV::operator VkGeometryNV*()
```

Границы Ctags · строки 2569–2572

```
2571 Возвращает reinterpret_cast<VkGeometryNV *>( this )
```

<a id="sym-1954995"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2576 · function

```
std::tuple<StructureType const &,const void * const &,GeometryTypeKHR const &,GeometryDataNV const &,GeometryFlagsKHR const &> VULKAN_HPP_NAMESPACE::GeometryNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, geometryType, geometry, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2576–2579

```
2578 Возвращает std::tie( sType, pNext, geometryType, geometry, flags )
```

<a id="sym-1954996"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2583 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeometryNV::operator <=>(GeometryNV const &) const
```

Явное объявление · строки 2583–2583

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1954997"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2585 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryNV::operator ==(GeometryNV const & rhs) const
```

AST · строки 2585–2592

```
2587 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
2588   Возвращает this->reflect() == rhs.reflect()
2589   Ветка препроцессора — # else
2590     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( geometryType == rhs.geometryType ) && ( geometry == rhs.geometry ) && ( flags == rhs.flags )
```

<a id="sym-1954998"></a>

## VULKAN_HPP_NAMESPACE::GeometryNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2594 · function

```
bool VULKAN_HPP_NAMESPACE::GeometryNV::operator !=(GeometryNV const & rhs) const
```

AST · строки 2594–2597

```
2596 Возвращает !operator==( rhs )
```

<a id="sym-1954999"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2631 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV(AccelerationStructureTypeNV type_={},BuildAccelerationStructureFlagsNV flags_={},uint32_t instanceCount_={},uint32_t geometryCount_={},const GeometryNV * pGeometries_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 2631–2644

```
2643 Пустое тело функции.
```

<a id="sym-1955000"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2646 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV(AccelerationStructureInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

