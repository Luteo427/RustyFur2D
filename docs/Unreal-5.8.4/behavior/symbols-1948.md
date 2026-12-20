# Записи 1947001–1948000

[По модулям](README.md) · [Предыдущий том](symbols-1947.md) · [Следующий том](symbols-1949.md)

<a id="sym-1947001"></a>

## VULKAN_HPP_NAMESPACE::Device::createIndirectCommandsLayoutEXTUnique

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32007 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<UniqueHandle<IndirectCommandsLayoutEXT,Dispatch>>::type VULKAN_HPP_NAMESPACE::Device::createIndirectCommandsLayoutEXTUnique(const IndirectCommandsLayoutCreateInfoEXT & createInfo,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32007–32025

```
32011 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32012 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32013   Вызывает VULKAN_HPP_ASSERT( d.vkCreateIndirectCommandsLayoutEXT && "Function <vkCreateIndirectCommandsLayoutEXT> requires <VK_EXT_device_generated_commands>" )
32016 Объявляет — IndirectCommandsLayoutEXT indirectCommandsLayout;
32017 Объявляет — Result result = static_cast<Result>( d.vkCreateIndirectCommandsLayoutEXT( m_device, reinterpret_cast<const VkIndirectCommandsLayoutCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkIndirectCommandsLayoutEXT *>( &indirectCommandsLayout ) ) );
32021 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Device::createIndirectCommandsLayoutEXTUnique" )
32023 Возвращает detail::createResultValueType( result, UniqueHandle<IndirectCommandsLayoutEXT, Dispatch>( indirectCommandsLayout, detail::ObjectDestroy<Device, Dispatch>( *this, allocator, d ) ) )
```

<a id="sym-1947002"></a>

## VULKAN_HPP_NAMESPACE::Device::destroyIndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32032 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroyIndirectCommandsLayoutEXT(IndirectCommandsLayoutEXT indirectCommandsLayout,const AllocationCallbacks * pAllocator,Dispatch const & d) const
```

AST · строки 32032–32040

```
32036 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32037 Вызывает d.vkDestroyIndirectCommandsLayoutEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectCommandsLayoutEXT>( indirectCommandsLayout ), reinterpret_cast<const VkAllocationCallbacks *>( pAllocator ) )
```

<a id="sym-1947003"></a>

## VULKAN_HPP_NAMESPACE::Device::destroyIndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32046 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroyIndirectCommandsLayoutEXT(IndirectCommandsLayoutEXT indirectCommandsLayout,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32046–32057

```
32050 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32051 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32052   Вызывает VULKAN_HPP_ASSERT( d.vkDestroyIndirectCommandsLayoutEXT && "Function <vkDestroyIndirectCommandsLayoutEXT> requires <VK_EXT_device_generated_commands>" )
32055 Вызывает d.vkDestroyIndirectCommandsLayoutEXT( m_device, static_cast<VkIndirectCommandsLayoutEXT>( indirectCommandsLayout ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1947004"></a>

## VULKAN_HPP_NAMESPACE::Device::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32064 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroy(IndirectCommandsLayoutEXT indirectCommandsLayout,const AllocationCallbacks * pAllocator,Dispatch const & d) const
```

AST · строки 32064–32070

```
32066 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32067 Вызывает d.vkDestroyIndirectCommandsLayoutEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectCommandsLayoutEXT>( indirectCommandsLayout ), reinterpret_cast<const VkAllocationCallbacks *>( pAllocator ) )
```

<a id="sym-1947005"></a>

## VULKAN_HPP_NAMESPACE::Device::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32076 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroy(IndirectCommandsLayoutEXT indirectCommandsLayout,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

Границы Ctags · строки 32076–32087

```
32080 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32081 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32082   Вызывает VULKAN_HPP_ASSERT( d.vkDestroyIndirectCommandsLayoutEXT && "Function <vkDestroyIndirectCommandsLayoutEXT> requires <VK_EXT_device_generated_commands>" )
32085 Вызывает d.vkDestroyIndirectCommandsLayoutEXT( m_device, static_cast<VkIndirectCommandsLayoutEXT>( indirectCommandsLayout ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1947006"></a>

## VULKAN_HPP_NAMESPACE::Device::createIndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32093 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::Device::createIndirectExecutionSetEXT(const IndirectExecutionSetCreateInfoEXT * pCreateInfo,const AllocationCallbacks * pAllocator,IndirectExecutionSetEXT * pIndirectExecutionSet,Dispatch const & d) const
```

AST · строки 32093–32103

```
32098 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32099 Возвращает static_cast<Result>( d.vkCreateIndirectExecutionSetEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkIndirectExecutionSetCreateInfoEXT *>( pCreateInfo ), reinterpret_cast<const VkAllocationCallbacks *>( pAllocator ), reinterpret_cast<VkIndirectExecutionSetEXT *>( pIndirectExecutionSet ) ) )
```

<a id="sym-1947007"></a>

## VULKAN_HPP_NAMESPACE::Device::createIndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32109 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<IndirectExecutionSetEXT>::type VULKAN_HPP_NAMESPACE::Device::createIndirectExecutionSetEXT(const IndirectExecutionSetCreateInfoEXT & createInfo,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

Границы Ctags · строки 32109–32125

```
32112 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32113 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32114   Вызывает VULKAN_HPP_ASSERT( d.vkCreateIndirectExecutionSetEXT && "Function <vkCreateIndirectExecutionSetEXT> requires <VK_EXT_device_generated_commands>" )
32117 Объявляет — IndirectExecutionSetEXT indirectExecutionSet;
32118 Объявляет — Result result = static_cast<Result>( d.vkCreateIndirectExecutionSetEXT( m_device, reinterpret_cast<const VkIndirectExecutionSetCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkIndirectExecutionSetEXT *>( &indirectExecutionSet ) ) );
32122 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Device::createIndirectExecutionSetEXT" )
32124 Возвращает detail::createResultValueType( result, std::move( indirectExecutionSet ) )
```

<a id="sym-1947008"></a>

## VULKAN_HPP_NAMESPACE::Device::createIndirectExecutionSetEXTUnique

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32132 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<UniqueHandle<IndirectExecutionSetEXT,Dispatch>>::type VULKAN_HPP_NAMESPACE::Device::createIndirectExecutionSetEXTUnique(const IndirectExecutionSetCreateInfoEXT & createInfo,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32132–32150

```
32136 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32137 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32138   Вызывает VULKAN_HPP_ASSERT( d.vkCreateIndirectExecutionSetEXT && "Function <vkCreateIndirectExecutionSetEXT> requires <VK_EXT_device_generated_commands>" )
32141 Объявляет — IndirectExecutionSetEXT indirectExecutionSet;
32142 Объявляет — Result result = static_cast<Result>( d.vkCreateIndirectExecutionSetEXT( m_device, reinterpret_cast<const VkIndirectExecutionSetCreateInfoEXT *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkIndirectExecutionSetEXT *>( &indirectExecutionSet ) ) );
32146 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Device::createIndirectExecutionSetEXTUnique" )
32148 Возвращает detail::createResultValueType( result, UniqueHandle<IndirectExecutionSetEXT, Dispatch>( indirectExecutionSet, detail::ObjectDestroy<Device, Dispatch>( *this, allocator, d ) ) )
```

<a id="sym-1947009"></a>

## VULKAN_HPP_NAMESPACE::Device::destroyIndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32157 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroyIndirectExecutionSetEXT(IndirectExecutionSetEXT indirectExecutionSet,const AllocationCallbacks * pAllocator,Dispatch const & d) const
```

Границы Ctags · строки 32157–32165

```
32161 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32162 Вызывает d.vkDestroyIndirectExecutionSetEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), reinterpret_cast<const VkAllocationCallbacks *>( pAllocator ) )
```

<a id="sym-1947010"></a>

## VULKAN_HPP_NAMESPACE::Device::destroyIndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32171 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroyIndirectExecutionSetEXT(IndirectExecutionSetEXT indirectExecutionSet,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32171–32182

```
32175 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32176 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32177   Вызывает VULKAN_HPP_ASSERT( d.vkDestroyIndirectExecutionSetEXT && "Function <vkDestroyIndirectExecutionSetEXT> requires <VK_EXT_device_generated_commands>" )
32180 Вызывает d.vkDestroyIndirectExecutionSetEXT( m_device, static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1947011"></a>

## VULKAN_HPP_NAMESPACE::Device::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32189 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroy(IndirectExecutionSetEXT indirectExecutionSet,const AllocationCallbacks * pAllocator,Dispatch const & d) const
```

AST · строки 32189–32195

```
32191 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32192 Вызывает d.vkDestroyIndirectExecutionSetEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), reinterpret_cast<const VkAllocationCallbacks *>( pAllocator ) )
```

<a id="sym-1947012"></a>

## VULKAN_HPP_NAMESPACE::Device::destroy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32202 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::destroy(IndirectExecutionSetEXT indirectExecutionSet,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32202–32211

```
32204 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32205 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32206   Вызывает VULKAN_HPP_ASSERT( d.vkDestroyIndirectExecutionSetEXT && "Function <vkDestroyIndirectExecutionSetEXT> requires <VK_EXT_device_generated_commands>" )
32209 Вызывает d.vkDestroyIndirectExecutionSetEXT( m_device, static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ) )
```

<a id="sym-1947013"></a>

## VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetPipelineEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32217 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetPipelineEXT(IndirectExecutionSetEXT indirectExecutionSet,uint32_t executionSetWriteCount,const WriteIndirectExecutionSetPipelineEXT * pExecutionSetWrites,Dispatch const & d) const
```

AST · строки 32217–32227

```
32222 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32223 Вызывает d.vkUpdateIndirectExecutionSetPipelineEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), executionSetWriteCount, reinterpret_cast<const VkWriteIndirectExecutionSetPipelineEXT *>( pExecutionSetWrites ) )
```

<a id="sym-1947014"></a>

## VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetPipelineEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32233 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetPipelineEXT(IndirectExecutionSetEXT indirectExecutionSet,ArrayProxy<const WriteIndirectExecutionSetPipelineEXT> const & executionSetWrites,Dispatch const & d) const
```

AST · строки 32233–32247

```
32237 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32238 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32239   Вызывает VULKAN_HPP_ASSERT( d.vkUpdateIndirectExecutionSetPipelineEXT && "Function <vkUpdateIndirectExecutionSetPipelineEXT> requires <VK_EXT_device_generated_commands>" )
32243 Вызывает d.vkUpdateIndirectExecutionSetPipelineEXT( m_device, static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), executionSetWrites.size(), reinterpret_cast<const VkWriteIndirectExecutionSetPipelineEXT *>( executionSetWrites.data() ) )
```

<a id="sym-1947015"></a>

## VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32253 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetShaderEXT(IndirectExecutionSetEXT indirectExecutionSet,uint32_t executionSetWriteCount,const WriteIndirectExecutionSetShaderEXT * pExecutionSetWrites,Dispatch const & d) const
```

AST · строки 32253–32263

```
32258 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32259 Вызывает d.vkUpdateIndirectExecutionSetShaderEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), executionSetWriteCount, reinterpret_cast<const VkWriteIndirectExecutionSetShaderEXT *>( pExecutionSetWrites ) )
```

<a id="sym-1947016"></a>

## VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32269 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::Device::updateIndirectExecutionSetShaderEXT(IndirectExecutionSetEXT indirectExecutionSet,ArrayProxy<const WriteIndirectExecutionSetShaderEXT> const & executionSetWrites,Dispatch const & d) const
```

AST · строки 32269–32283

```
32273 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32274 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32275   Вызывает VULKAN_HPP_ASSERT( d.vkUpdateIndirectExecutionSetShaderEXT && "Function <vkUpdateIndirectExecutionSetShaderEXT> requires <VK_EXT_device_generated_commands>" )
32279 Вызывает d.vkUpdateIndirectExecutionSetShaderEXT( m_device, static_cast<VkIndirectExecutionSetEXT>( indirectExecutionSet ), executionSetWrites.size(), reinterpret_cast<const VkWriteIndirectExecutionSetShaderEXT *>( executionSetWrites.data() ) )
```

<a id="sym-1947017"></a>

## VULKAN_HPP_NAMESPACE::Instance::createSurfaceOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32291 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::Instance::createSurfaceOHOS(const SurfaceCreateInfoOHOS * pCreateInfo,const AllocationCallbacks * pAllocator,SurfaceKHR * pSurface,Dispatch const & d) const
```

AST · строки 32291–32301

```
32296 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32297 Возвращает static_cast<Result>( d.vkCreateSurfaceOHOS( static_cast<VkInstance>( m_instance ), reinterpret_cast<const VkSurfaceCreateInfoOHOS *>( pCreateInfo ), reinterpret_cast<const VkAllocationCallbacks *>( pAllocator ), reinterpret_cast<VkSurfaceKHR *>( pSurface ) ) )
```

<a id="sym-1947018"></a>

## VULKAN_HPP_NAMESPACE::Instance::createSurfaceOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32307 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SurfaceKHR>::type VULKAN_HPP_NAMESPACE::Instance::createSurfaceOHOS(const SurfaceCreateInfoOHOS & createInfo,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32307–32322

```
32309 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32310 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32311   Вызывает VULKAN_HPP_ASSERT( d.vkCreateSurfaceOHOS && "Function <vkCreateSurfaceOHOS> requires <VK_OHOS_surface>" )
32314 Объявляет — SurfaceKHR surface;
32315 Объявляет — Result result = static_cast<Result>( d.vkCreateSurfaceOHOS( m_instance, reinterpret_cast<const VkSurfaceCreateInfoOHOS *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
32319 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Instance::createSurfaceOHOS" )
32321 Возвращает detail::createResultValueType( result, std::move( surface ) )
```

<a id="sym-1947019"></a>

## VULKAN_HPP_NAMESPACE::Instance::createSurfaceOHOSUnique

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32328 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<UniqueHandle<SurfaceKHR,Dispatch>>::type VULKAN_HPP_NAMESPACE::Instance::createSurfaceOHOSUnique(const SurfaceCreateInfoOHOS & createInfo,Optional<const AllocationCallbacks> allocator,Dispatch const & d) const
```

AST · строки 32328–32344

```
32330 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32331 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32332   Вызывает VULKAN_HPP_ASSERT( d.vkCreateSurfaceOHOS && "Function <vkCreateSurfaceOHOS> requires <VK_OHOS_surface>" )
32335 Объявляет — SurfaceKHR surface;
32336 Объявляет — Result result = static_cast<Result>( d.vkCreateSurfaceOHOS( m_instance, reinterpret_cast<const VkSurfaceCreateInfoOHOS *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSurfaceKHR *>( &surface ) ) );
32340 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Instance::createSurfaceOHOSUnique" )
32342 Возвращает detail::createResultValueType( result, UniqueHandle<SurfaceKHR, Dispatch>( surface, detail::ObjectDestroy<Instance, Dispatch>( *this, allocator, d ) ) )
```

<a id="sym-1947020"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32354 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV(uint32_t * pPropertyCount,CooperativeMatrixFlexibleDimensionsPropertiesNV * pProperties,Dispatch const & d) const
```

AST · строки 32354–32362

```
32357 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32358 Возвращает static_cast<Result>( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( static_cast<VkPhysicalDevice>( m_physicalDevice ), pPropertyCount, reinterpret_cast<VkCooperativeMatrixFlexibleDimensionsPropertiesNV *>( pProperties ) ) )
```

<a id="sym-1947021"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32375 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV,CooperativeMatrixFlexibleDimensionsPropertiesNVAllocator>>::type VULKAN_HPP_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV(Dispatch const & d) const
```

AST · строки 32375–32403

```
32377 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32378 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32379   Вызывает VULKAN_HPP_ASSERT( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV && "Function <vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV> requires <VK_NV_cooperative_matrix2>" )
32383 Объявляет — std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV, CooperativeMatrixFlexibleDimensionsPropertiesNVAllocator> properties;
32384 Объявляет — uint32_t propertyCount;
32385 Объявляет — Result result;
32386 Тело цикла — do
32388   Записывает в result значение static_cast<Result>( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( m_physicalDevice, &propertyCount, nullptr ) )
32389   Если ( ( result == Result::eSuccess ) && propertyCount )
32391     Вызывает properties.resize( propertyCount )
32392     Записывает в result значение static_cast<Result>( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( m_physicalDevice, &propertyCount, reinterpret_cast<VkCooperativeMatrixFlexibleDimensionsPropertiesNV *>( properties.data() ) ) )
32386 Условие продолжения — ( result == Result::eIncomplete )
32396 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV" )
32397 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
32398 Если ( propertyCount < properties.size() )
32400   Вызывает properties.resize( propertyCount )
32402 Возвращает detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1947022"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32415 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV,CooperativeMatrixFlexibleDimensionsPropertiesNVAllocator>>::type VULKAN_HPP_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV(CooperativeMatrixFlexibleDimensionsPropertiesNVAllocator const & cooperativeMatrixFlexibleDimensionsPropertiesNVAllocator,Dispatch const & d) const
```

AST · строки 32415–32445

```
32418 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32419 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32420   Вызывает VULKAN_HPP_ASSERT( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV && "Function <vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV> requires <VK_NV_cooperative_matrix2>" )
32424 Объявляет — std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV, CooperativeMatrixFlexibleDimensionsPropertiesNVAllocator> properties( cooperativeMatrixFlexibleDimensionsPropertiesNVAllocator );
32426 Объявляет — uint32_t propertyCount;
32427 Объявляет — Result result;
32428 Тело цикла — do
32430   Записывает в result значение static_cast<Result>( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( m_physicalDevice, &propertyCount, nullptr ) )
32431   Если ( ( result == Result::eSuccess ) && propertyCount )
32433     Вызывает properties.resize( propertyCount )
32434     Записывает в result значение static_cast<Result>( d.vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV( m_physicalDevice, &propertyCount, reinterpret_cast<VkCooperativeMatrixFlexibleDimensionsPropertiesNV *>( properties.data() ) ) )
32428 Условие продолжения — ( result == Result::eIncomplete )
32438 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV" )
32439 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
32440 Если ( propertyCount < properties.size() )
32442   Вызывает properties.resize( propertyCount )
32444 Возвращает detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1947023"></a>

## VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32453 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandleEXT(const MemoryGetMetalHandleInfoEXT * pGetMetalHandleInfo,void ** pHandle,Dispatch const & d) const
```

AST · строки 32453–32460

```
32457 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32458 Возвращает static_cast<Result>( d.vkGetMemoryMetalHandleEXT( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryGetMetalHandleInfoEXT *>( pGetMetalHandleInfo ), pHandle ) )
```

<a id="sym-1947024"></a>

## VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32466 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandleEXT(const MemoryGetMetalHandleInfoEXT & getMetalHandleInfo,Dispatch const & d) const
```

AST · строки 32466–32479

```
32468 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32469 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32470   Вызывает VULKAN_HPP_ASSERT( d.vkGetMemoryMetalHandleEXT && "Function <vkGetMemoryMetalHandleEXT> requires <VK_EXT_external_memory_metal>" )
32473 Объявляет — void * handle;
32474 Объявляет — Result result = static_cast<Result>( d.vkGetMemoryMetalHandleEXT( m_device, reinterpret_cast<const VkMemoryGetMetalHandleInfoEXT *>( &getMetalHandleInfo ), &handle ) );
32476 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Device::getMemoryMetalHandleEXT" )
32478 Возвращает detail::createResultValueType( result, std::move( handle ) )
```

<a id="sym-1947025"></a>

## VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32485 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT(ExternalMemoryHandleTypeFlagBits handleType,const void * pHandle,MemoryMetalHandlePropertiesEXT * pMemoryMetalHandleProperties,Dispatch const & d) const
```

AST · строки 32485–32495

```
32490 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32491 Возвращает static_cast<Result>( d.vkGetMemoryMetalHandlePropertiesEXT( static_cast<VkDevice>( m_device ), static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), pHandle, reinterpret_cast<VkMemoryMetalHandlePropertiesEXT *>( pMemoryMetalHandleProperties ) ) )
```

<a id="sym-1947026"></a>

## VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32502 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<MemoryMetalHandlePropertiesEXT>::type VULKAN_HPP_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT(ExternalMemoryHandleTypeFlagBits handleType,HandleType const & handle,Dispatch const & d) const
```

AST · строки 32502–32518

```
32504 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32505 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32506   Вызывает VULKAN_HPP_ASSERT( d.vkGetMemoryMetalHandlePropertiesEXT && "Function <vkGetMemoryMetalHandlePropertiesEXT> requires <VK_EXT_external_memory_metal>" )
32509 Объявляет — MemoryMetalHandlePropertiesEXT memoryMetalHandleProperties;
32510 Объявляет — Result result = static_cast<Result>( d.vkGetMemoryMetalHandlePropertiesEXT( m_device, static_cast<VkExternalMemoryHandleTypeFlagBits>( handleType ), reinterpret_cast<const void *>( &handle ), reinterpret_cast<VkMemoryMetalHandlePropertiesEXT *>( &memoryMetalHandleProperties ) ) );
32515 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::Device::getMemoryMetalHandlePropertiesEXT" )
32517 Возвращает detail::createResultValueType( result, std::move( memoryMetalHandleProperties ) )
```

<a id="sym-1947027"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32528 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM(uint32_t queueFamilyIndex,uint32_t * pCounterCount,PerformanceCounterARM * pCounters,PerformanceCounterDescriptionARM * pCounterDescriptions,Dispatch const & d) const
```

AST · строки 32528–32541

```
32534 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32535 Возвращает static_cast<Result>( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( static_cast<VkPhysicalDevice>( m_physicalDevice ), queueFamilyIndex, pCounterCount, reinterpret_cast<VkPerformanceCounterARM *>( pCounters ), reinterpret_cast<VkPerformanceCounterDescriptionARM *>( pCounterDescriptions ) ) )
```

<a id="sym-1947028"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32556 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<std::vector<PerformanceCounterARM,PerformanceCounterARMAllocator>,std::vector<PerformanceCounterDescriptionARM,PerformanceCounterDescriptionARMAllocator>>>::type VULKAN_HPP_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM(uint32_t queueFamilyIndex,Dispatch const & d) const
```

AST · строки 32556–32595

```
32558 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32559 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32560   Вызывает VULKAN_HPP_ASSERT( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM && "Function <vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM> requires <VK_ARM_performance_counters_by_region>" )
32564 Объявляет — std::pair<std::vector<PerformanceCounterARM, PerformanceCounterARMAllocator>, std::vector<PerformanceCounterDescriptionARM, PerformanceCounterDescriptionARMAllocator>> data_;
32567 Объявляет — std::vector<PerformanceCounterARM, PerformanceCounterARMAllocator> & counters = data_.first;
32568 Объявляет — std::vector<PerformanceCounterDescriptionARM, PerformanceCounterDescriptionARMAllocator> & counterDescriptions = data_.second;
32569 Объявляет — uint32_t counterCount;
32570 Объявляет — Result result;
32571 Тело цикла — do
32573   Записывает в result значение static_cast<Result>( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( m_physicalDevice, queueFamilyIndex, &counterCount, nullptr, nullptr ) )
32575   Если ( ( result == Result::eSuccess ) && counterCount )
32577     Вызывает counters.resize( counterCount )
32578     Вызывает counterDescriptions.resize( counterCount )
32579     Записывает в result значение static_cast<Result>( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( m_physicalDevice, queueFamilyIndex, &counterCount, reinterpret_cast<VkPerformanceCounterARM *>( counters.data() ), reinterpret_cast<VkPerformanceCounterDescriptionARM *>( counterDescriptions.data() ) ) )
32571 Условие продолжения — ( result == Result::eIncomplete )
32587 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM" )
32588 Вызывает VULKAN_HPP_ASSERT( counterCount <= counters.size() )
32589 Если ( counterCount < counters.size() )
32591   Вызывает counters.resize( counterCount )
32592   Вызывает counterDescriptions.resize( counterCount )
32594 Возвращает detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1947029"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32609 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::pair<std::vector<PerformanceCounterARM,PerformanceCounterARMAllocator>,std::vector<PerformanceCounterDescriptionARM,PerformanceCounterDescriptionARMAllocator>>>::type VULKAN_HPP_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM(uint32_t queueFamilyIndex,PerformanceCounterARMAllocator const & performanceCounterARMAllocator,PerformanceCounterDescriptionARMAllocator const & performanceCounterDescriptionARMAllocator,Dispatch const & d) const
```

AST · строки 32609–32653

```
32615 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32616 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32617   Вызывает VULKAN_HPP_ASSERT( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM && "Function <vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM> requires <VK_ARM_performance_counters_by_region>" )
32621 Объявляет — std::pair<std::vector<PerformanceCounterARM, PerformanceCounterARMAllocator>, std::vector<PerformanceCounterDescriptionARM, PerformanceCounterDescriptionARMAllocator>> data_( std::piecewise_construct, std::forward_as_tuple( performanceCounterARMAllocator ), std::forward_as_tuple( performanceCounterDescriptionARMAllocator ) );
32625 Объявляет — std::vector<PerformanceCounterARM, PerformanceCounterARMAllocator> & counters = data_.first;
32626 Объявляет — std::vector<PerformanceCounterDescriptionARM, PerformanceCounterDescriptionARMAllocator> & counterDescriptions = data_.second;
32627 Объявляет — uint32_t counterCount;
32628 Объявляет — Result result;
32629 Тело цикла — do
32631   Записывает в result значение static_cast<Result>( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( m_physicalDevice, queueFamilyIndex, &counterCount, nullptr, nullptr ) )
32633   Если ( ( result == Result::eSuccess ) && counterCount )
32635     Вызывает counters.resize( counterCount )
32636     Вызывает counterDescriptions.resize( counterCount )
32637     Записывает в result значение static_cast<Result>( d.vkEnumeratePhysicalDeviceQueueFamilyPerformanceCountersByRegionARM( m_physicalDevice, queueFamilyIndex, &counterCount, reinterpret_cast<VkPerformanceCounterARM *>( counters.data() ), reinterpret_cast<VkPerformanceCounterDescriptionARM *>( counterDescriptions.data() ) ) )
32629 Условие продолжения — ( result == Result::eIncomplete )
32645 Вызывает detail::resultCheck( result, VULKAN_HPP_NAMESPACE_STRING "::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM" )
32646 Вызывает VULKAN_HPP_ASSERT( counterCount <= counters.size() )
32647 Если ( counterCount < counters.size() )
32649   Вызывает counters.resize( counterCount )
32650   Вызывает counterDescriptions.resize( counterCount )
32652 Возвращает detail::createResultValueType( result, std::move( data_ ) )
```

<a id="sym-1947030"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32660 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT(const RenderingEndInfoKHR * pRenderingEndInfo,Dispatch const & d) const
```

Границы Ctags · строки 32660–32664

```
32662 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32663 Вызывает d.vkCmdEndRendering2EXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingEndInfoKHR *>( pRenderingEndInfo ) )
```

<a id="sym-1947031"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32669 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT(Optional<const RenderingEndInfoKHR> renderingEndInfo,Dispatch const & d) const
```

Границы Ctags · строки 32669–32677

```
32671 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32672 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32673   Вызывает VULKAN_HPP_ASSERT( d.vkCmdEndRendering2EXT && "Function <vkCmdEndRendering2EXT> requires <VK_EXT_fragment_density_map_offset> or <VK_KHR_maintenance10>" )
32676 Вызывает d.vkCmdEndRendering2EXT( m_commandBuffer, reinterpret_cast<const VkRenderingEndInfoKHR *>( renderingEndInfo.get() ) )
```

<a id="sym-1947032"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32684 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT(const BeginCustomResolveInfoEXT * pBeginCustomResolveInfo,Dispatch const & d) const
```

Границы Ctags · строки 32684–32690

```
32687 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32688 Вызывает d.vkCmdBeginCustomResolveEXT( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBeginCustomResolveInfoEXT *>( pBeginCustomResolveInfo ) )
```

<a id="sym-1947033"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32695 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT(Optional<const BeginCustomResolveInfoEXT> beginCustomResolveInfo,Dispatch const & d) const
```

Границы Ctags · строки 32695–32704

```
32698 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32699 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32700   Вызывает VULKAN_HPP_ASSERT( d.vkCmdBeginCustomResolveEXT && "Function <vkCmdBeginCustomResolveEXT> requires <VK_EXT_custom_resolve>" )
32703 Вызывает d.vkCmdBeginCustomResolveEXT( m_commandBuffer, reinterpret_cast<const VkBeginCustomResolveInfoEXT *>( beginCustomResolveInfo.get() ) )
```

<a id="sym-1947034"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32711 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR(const RenderingEndInfoKHR * pRenderingEndInfo,Dispatch const & d) const
```

Границы Ctags · строки 32711–32715

```
32713 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32714 Вызывает d.vkCmdEndRendering2KHR( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingEndInfoKHR *>( pRenderingEndInfo ) )
```

<a id="sym-1947035"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32720 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR(Optional<const RenderingEndInfoKHR> renderingEndInfo,Dispatch const & d) const
```

Границы Ctags · строки 32720–32728

```
32722 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32723 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32724   Вызывает VULKAN_HPP_ASSERT( d.vkCmdEndRendering2KHR && "Function <vkCmdEndRendering2KHR> requires <VK_EXT_fragment_density_map_offset> or <VK_KHR_maintenance10>" )
32727 Вызывает d.vkCmdEndRendering2KHR( m_commandBuffer, reinterpret_cast<const VkRenderingEndInfoKHR *>( renderingEndInfo.get() ) )
```

<a id="sym-1947036"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32736 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV(const ComputeOccupancyPriorityParametersNV * pParameters,Dispatch const & d) const
```

Границы Ctags · строки 32736–32742

```
32739 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32740 Вызывает d.vkCmdSetComputeOccupancyPriorityNV( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkComputeOccupancyPriorityParametersNV *>( pParameters ) )
```

<a id="sym-1947037"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_funcs.hpp, строка 32748 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV(const ComputeOccupancyPriorityParametersNV & parameters,Dispatch const & d) const
```

Границы Ctags · строки 32748–32757

```
32751 Вызывает VULKAN_HPP_ASSERT( d.getVkHeaderVersion() == VK_HEADER_VERSION )
32752 Ветка препроцессора — # if ( VULKAN_HPP_DISPATCH_LOADER_DYNAMIC == 1 )
32753   Вызывает VULKAN_HPP_ASSERT( d.vkCmdSetComputeOccupancyPriorityNV && "Function <vkCmdSetComputeOccupancyPriorityNV> requires <VK_NV_compute_occupancy_priority>" )
32756 Вызывает d.vkCmdSetComputeOccupancyPriorityNV( m_commandBuffer, reinterpret_cast<const VkComputeOccupancyPriorityParametersNV *>( &parameters ) )
```

<a id="sym-1947038"></a>

## vkCreateStreamDescriptorSurfaceGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_ggp.h, строка 38 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateStreamDescriptorSurfaceGGP(VkInstance instance,const VkStreamDescriptorSurfaceCreateInfoGGP * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1947039"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3004 · function

```
VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR()
```

Границы Ctags · строки 3004–3004

```
3004 Пустое тело функции.
```

<a id="sym-1947040"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3006 · prototype

```
VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR(SurfaceKHR const & rhs)
```

Явное объявление · строки 3006–3006

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947041"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3007 · prototype

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =(SurfaceKHR const & rhs)
```

Явное объявление · строки 3007–3007

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947042"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3010 · prototype

```
VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR(SurfaceKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947044)

<a id="sym-1947043"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3011 · prototype

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =(SurfaceKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947045)

<a id="sym-1947044"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3013 · function

```
VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR(SurfaceKHR && rhs)
```

AST · строки 3013–3013

```
3013 Инициализирует — : m_surfaceKHR( exchange( rhs.m_surfaceKHR, {} ) )
3013 Пустое тело функции.
```

<a id="sym-1947045"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3015 · function

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =(SurfaceKHR && rhs)
```

Границы Ctags · строки 3015–3019

```
3017 Записывает в m_surfaceKHR значение exchange( rhs.m_surfaceKHR, {} )
3018 Возвращает *this
```

<a id="sym-1947046"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3022 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR(std::nullptr_t)
```

AST · строки 3022–3022

```
3022 Пустое тело функции.
```

<a id="sym-1947047"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3024 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::SurfaceKHR::SurfaceKHR(VkSurfaceKHR surfaceKHR)
```

Границы Ctags · строки 3024–3024

```
3024 Пустое тело функции.
```

<a id="sym-1947048"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3027 · function

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =(VkSurfaceKHR surfaceKHR)
```

Границы Ctags · строки 3027–3031

```
3029 Записывает в m_surfaceKHR значение surfaceKHR
3030 Возвращает *this
```

<a id="sym-1947049"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3034 · function

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::SurfaceKHR::operator =(std::nullptr_t)
```

Границы Ctags · строки 3034–3038

```
3036 Записывает в m_surfaceKHR значение {}
3037 Возвращает *this
```

<a id="sym-1947050"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator VkSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3040 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::SurfaceKHR::operator VkSurfaceKHR() const
```

Границы Ctags · строки 3040–3043

```
3042 Возвращает m_surfaceKHR
```

<a id="sym-1947051"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3045 · function

```
VULKAN_HPP_NAMESPACE::SurfaceKHR::operator bool() const
```

Результат определяет оператор != для левого операнда m_surfaceKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3045–3048

```
3047 Возвращает m_surfaceKHR != VK_NULL_HANDLE
```

<a id="sym-1947052"></a>

## VULKAN_HPP_NAMESPACE::SurfaceKHR::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3050 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceKHR::operator !() const
```

Результат определяет оператор == для левого операнда m_surfaceKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3050–3053

```
3052 Возвращает m_surfaceKHR == VK_NULL_HANDLE
```

<a id="sym-1947053"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3096 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT()
```

Границы Ctags · строки 3096–3096

```
3096 Пустое тело функции.
```

<a id="sym-1947054"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3098 · prototype

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(DebugReportCallbackEXT const & rhs)
```

Явное объявление · строки 3098–3098

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947055"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3099 · prototype

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =(DebugReportCallbackEXT const & rhs)
```

Явное объявление · строки 3099–3099

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947056"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3102 · prototype

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(DebugReportCallbackEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947058)

<a id="sym-1947057"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3103 · prototype

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =(DebugReportCallbackEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947059)

<a id="sym-1947058"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3105 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(DebugReportCallbackEXT && rhs)
```

AST · строки 3105–3105

```
3105 Инициализирует — : m_debugReportCallbackEXT( exchange( rhs.m_debugReportCallbackEXT, {} ) )
3105 Пустое тело функции.
```

<a id="sym-1947059"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3107 · function

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =(DebugReportCallbackEXT && rhs)
```

Границы Ctags · строки 3107–3111

```
3109 Записывает в m_debugReportCallbackEXT значение exchange( rhs.m_debugReportCallbackEXT, {} )
3110 Возвращает *this
```

<a id="sym-1947060"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3114 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(std::nullptr_t)
```

AST · строки 3114–3114

```
3114 Пустое тело функции.
```

<a id="sym-1947061"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3116 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(VkDebugReportCallbackEXT debugReportCallbackEXT)
```

Границы Ctags · строки 3116–3119

```
3118 Пустое тело функции.
```

<a id="sym-1947062"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3122 · function

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =(VkDebugReportCallbackEXT debugReportCallbackEXT)
```

Границы Ctags · строки 3122–3126

```
3124 Записывает в m_debugReportCallbackEXT значение debugReportCallbackEXT
3125 Возвращает *this
```

<a id="sym-1947063"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3129 · function

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator =(std::nullptr_t)
```

Границы Ctags · строки 3129–3133

```
3131 Записывает в m_debugReportCallbackEXT значение {}
3132 Возвращает *this
```

<a id="sym-1947064"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator VkDebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3135 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator VkDebugReportCallbackEXT() const
```

Границы Ctags · строки 3135–3138

```
3137 Возвращает m_debugReportCallbackEXT
```

<a id="sym-1947065"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3140 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator bool() const
```

Результат определяет оператор != для левого операнда m_debugReportCallbackEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3140–3143

```
3142 Возвращает m_debugReportCallbackEXT != VK_NULL_HANDLE
```

<a id="sym-1947066"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3145 · function

```
bool VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT::operator !() const
```

Результат определяет оператор == для левого операнда m_debugReportCallbackEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3145–3148

```
3147 Возвращает m_debugReportCallbackEXT == VK_NULL_HANDLE
```

<a id="sym-1947067"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3191 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT()
```

Границы Ctags · строки 3191–3191

```
3191 Пустое тело функции.
```

<a id="sym-1947068"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3193 · prototype

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(DebugUtilsMessengerEXT const & rhs)
```

Явное объявление · строки 3193–3193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947069"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3194 · prototype

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =(DebugUtilsMessengerEXT const & rhs)
```

Явное объявление · строки 3194–3194

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947070"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3197 · prototype

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(DebugUtilsMessengerEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947072)

<a id="sym-1947071"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3198 · prototype

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =(DebugUtilsMessengerEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947073)

<a id="sym-1947072"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3200 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(DebugUtilsMessengerEXT && rhs)
```

AST · строки 3200–3200

```
3200 Инициализирует — : m_debugUtilsMessengerEXT( exchange( rhs.m_debugUtilsMessengerEXT, {} ) )
3200 Пустое тело функции.
```

<a id="sym-1947073"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3202 · function

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =(DebugUtilsMessengerEXT && rhs)
```

Границы Ctags · строки 3202–3206

```
3204 Записывает в m_debugUtilsMessengerEXT значение exchange( rhs.m_debugUtilsMessengerEXT, {} )
3205 Возвращает *this
```

<a id="sym-1947074"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3209 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(std::nullptr_t)
```

AST · строки 3209–3209

```
3209 Пустое тело функции.
```

<a id="sym-1947075"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3211 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(VkDebugUtilsMessengerEXT debugUtilsMessengerEXT)
```

Границы Ctags · строки 3211–3214

```
3213 Пустое тело функции.
```

<a id="sym-1947076"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3217 · function

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =(VkDebugUtilsMessengerEXT debugUtilsMessengerEXT)
```

Границы Ctags · строки 3217–3221

```
3219 Записывает в m_debugUtilsMessengerEXT значение debugUtilsMessengerEXT
3220 Возвращает *this
```

<a id="sym-1947077"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3224 · function

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator =(std::nullptr_t)
```

Границы Ctags · строки 3224–3228

```
3226 Записывает в m_debugUtilsMessengerEXT значение {}
3227 Возвращает *this
```

<a id="sym-1947078"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator VkDebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3230 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator VkDebugUtilsMessengerEXT() const
```

Границы Ctags · строки 3230–3233

```
3232 Возвращает m_debugUtilsMessengerEXT
```

<a id="sym-1947079"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3235 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator bool() const
```

Результат определяет оператор != для левого операнда m_debugUtilsMessengerEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3235–3238

```
3237 Возвращает m_debugUtilsMessengerEXT != VK_NULL_HANDLE
```

<a id="sym-1947080"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3240 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT::operator !() const
```

Результат определяет оператор == для левого операнда m_debugUtilsMessengerEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3240–3243

```
3242 Возвращает m_debugUtilsMessengerEXT == VK_NULL_HANDLE
```

<a id="sym-1947081"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3280 · function

```
VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR()
```

Границы Ctags · строки 3280–3280

```
3280 Пустое тело функции.
```

<a id="sym-1947082"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3282 · prototype

```
VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR(DisplayKHR const & rhs)
```

Явное объявление · строки 3282–3282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947083"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3283 · prototype

```
DisplayKHR & VULKAN_HPP_NAMESPACE::DisplayKHR::operator =(DisplayKHR const & rhs)
```

Явное объявление · строки 3283–3283

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947084"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3286 · prototype

```
VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR(DisplayKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947086)

<a id="sym-1947085"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3287 · prototype

```
DisplayKHR & VULKAN_HPP_NAMESPACE::DisplayKHR::operator =(DisplayKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947087)

<a id="sym-1947086"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3289 · function

```
VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR(DisplayKHR && rhs)
```

AST · строки 3289–3289

```
3289 Инициализирует — : m_displayKHR( exchange( rhs.m_displayKHR, {} ) )
3289 Пустое тело функции.
```

<a id="sym-1947087"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3291 · function

```
DisplayKHR & VULKAN_HPP_NAMESPACE::DisplayKHR::operator =(DisplayKHR && rhs)
```

Границы Ctags · строки 3291–3295

```
3293 Записывает в m_displayKHR значение exchange( rhs.m_displayKHR, {} )
3294 Возвращает *this
```

<a id="sym-1947088"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3298 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR(std::nullptr_t)
```

AST · строки 3298–3298

```
3298 Пустое тело функции.
```

<a id="sym-1947089"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3300 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DisplayKHR::DisplayKHR(VkDisplayKHR displayKHR)
```

Границы Ctags · строки 3300–3300

```
3300 Пустое тело функции.
```

<a id="sym-1947090"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3303 · function

```
DisplayKHR & VULKAN_HPP_NAMESPACE::DisplayKHR::operator =(VkDisplayKHR displayKHR)
```

Границы Ctags · строки 3303–3307

```
3305 Записывает в m_displayKHR значение displayKHR
3306 Возвращает *this
```

<a id="sym-1947091"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3310 · function

```
DisplayKHR & VULKAN_HPP_NAMESPACE::DisplayKHR::operator =(std::nullptr_t)
```

Границы Ctags · строки 3310–3314

```
3312 Записывает в m_displayKHR значение {}
3313 Возвращает *this
```

<a id="sym-1947092"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator VkDisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3316 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DisplayKHR::operator VkDisplayKHR() const
```

Границы Ctags · строки 3316–3319

```
3318 Возвращает m_displayKHR
```

<a id="sym-1947093"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3321 · function

```
VULKAN_HPP_NAMESPACE::DisplayKHR::operator bool() const
```

Результат определяет оператор != для левого операнда m_displayKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3321–3324

```
3323 Возвращает m_displayKHR != VK_NULL_HANDLE
```

<a id="sym-1947094"></a>

## VULKAN_HPP_NAMESPACE::DisplayKHR::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3326 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayKHR::operator !() const
```

Результат определяет оператор == для левого операнда m_displayKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3326–3329

```
3328 Возвращает m_displayKHR == VK_NULL_HANDLE
```

<a id="sym-1947095"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3372 · function

```
VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR()
```

Границы Ctags · строки 3372–3372

```
3372 Пустое тело функции.
```

<a id="sym-1947096"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3374 · prototype

```
VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR(SwapchainKHR const & rhs)
```

Явное объявление · строки 3374–3374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947097"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3375 · prototype

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =(SwapchainKHR const & rhs)
```

Явное объявление · строки 3375–3375

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947098"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3378 · prototype

```
VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR(SwapchainKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947100)

<a id="sym-1947099"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3379 · prototype

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =(SwapchainKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947101)

<a id="sym-1947100"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3381 · function

```
VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR(SwapchainKHR && rhs)
```

AST · строки 3381–3381

```
3381 Инициализирует — : m_swapchainKHR( exchange( rhs.m_swapchainKHR, {} ) )
3381 Пустое тело функции.
```

<a id="sym-1947101"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3383 · function

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =(SwapchainKHR && rhs)
```

Границы Ctags · строки 3383–3387

```
3385 Записывает в m_swapchainKHR значение exchange( rhs.m_swapchainKHR, {} )
3386 Возвращает *this
```

<a id="sym-1947102"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3390 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR(std::nullptr_t)
```

AST · строки 3390–3390

```
3390 Пустое тело функции.
```

<a id="sym-1947103"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3392 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::SwapchainKHR::SwapchainKHR(VkSwapchainKHR swapchainKHR)
```

Границы Ctags · строки 3392–3392

```
3392 Пустое тело функции.
```

<a id="sym-1947104"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3395 · function

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =(VkSwapchainKHR swapchainKHR)
```

Границы Ctags · строки 3395–3399

```
3397 Записывает в m_swapchainKHR значение swapchainKHR
3398 Возвращает *this
```

<a id="sym-1947105"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3402 · function

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::SwapchainKHR::operator =(std::nullptr_t)
```

Границы Ctags · строки 3402–3406

```
3404 Записывает в m_swapchainKHR значение {}
3405 Возвращает *this
```

<a id="sym-1947106"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator VkSwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3408 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::SwapchainKHR::operator VkSwapchainKHR() const
```

Границы Ctags · строки 3408–3411

```
3410 Возвращает m_swapchainKHR
```

<a id="sym-1947107"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3413 · function

```
VULKAN_HPP_NAMESPACE::SwapchainKHR::operator bool() const
```

Результат определяет оператор != для левого операнда m_swapchainKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3413–3416

```
3415 Возвращает m_swapchainKHR != VK_NULL_HANDLE
```

<a id="sym-1947108"></a>

## VULKAN_HPP_NAMESPACE::SwapchainKHR::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3418 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainKHR::operator !() const
```

Результат определяет оператор == для левого операнда m_swapchainKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3418–3421

```
3420 Возвращает m_swapchainKHR == VK_NULL_HANDLE
```

<a id="sym-1947109"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3464 · function

```
VULKAN_HPP_NAMESPACE::Semaphore::Semaphore()
```

Границы Ctags · строки 3464–3464

```
3464 Пустое тело функции.
```

<a id="sym-1947110"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3466 · prototype

```
VULKAN_HPP_NAMESPACE::Semaphore::Semaphore(Semaphore const & rhs)
```

Явное объявление · строки 3466–3466

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947111"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3467 · prototype

```
Semaphore & VULKAN_HPP_NAMESPACE::Semaphore::operator =(Semaphore const & rhs)
```

Явное объявление · строки 3467–3467

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947112"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3470 · prototype

```
VULKAN_HPP_NAMESPACE::Semaphore::Semaphore(Semaphore && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947114)

<a id="sym-1947113"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3471 · prototype

```
Semaphore & VULKAN_HPP_NAMESPACE::Semaphore::operator =(Semaphore && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947115)

<a id="sym-1947114"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3473 · function

```
VULKAN_HPP_NAMESPACE::Semaphore::Semaphore(Semaphore && rhs)
```

AST · строки 3473–3473

```
3473 Инициализирует — : m_semaphore( exchange( rhs.m_semaphore, {} ) )
3473 Пустое тело функции.
```

<a id="sym-1947115"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3475 · function

```
Semaphore & VULKAN_HPP_NAMESPACE::Semaphore::operator =(Semaphore && rhs)
```

Границы Ctags · строки 3475–3479

```
3477 Записывает в m_semaphore значение exchange( rhs.m_semaphore, {} )
3478 Возвращает *this
```

<a id="sym-1947116"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3482 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Semaphore::Semaphore(std::nullptr_t)
```

AST · строки 3482–3482

```
3482 Пустое тело функции.
```

<a id="sym-1947117"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3484 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Semaphore::Semaphore(VkSemaphore semaphore)
```

Границы Ctags · строки 3484–3484

```
3484 Пустое тело функции.
```

<a id="sym-1947118"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3487 · function

```
Semaphore & VULKAN_HPP_NAMESPACE::Semaphore::operator =(VkSemaphore semaphore)
```

Границы Ctags · строки 3487–3491

```
3489 Записывает в m_semaphore значение semaphore
3490 Возвращает *this
```

<a id="sym-1947119"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3494 · function

```
Semaphore & VULKAN_HPP_NAMESPACE::Semaphore::operator =(std::nullptr_t)
```

Границы Ctags · строки 3494–3498

```
3496 Записывает в m_semaphore значение {}
3497 Возвращает *this
```

<a id="sym-1947120"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator VkSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3500 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Semaphore::operator VkSemaphore() const
```

Границы Ctags · строки 3500–3503

```
3502 Возвращает m_semaphore
```

<a id="sym-1947121"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3505 · function

```
VULKAN_HPP_NAMESPACE::Semaphore::operator bool() const
```

Результат определяет оператор != для левого операнда m_semaphore и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3505–3508

```
3507 Возвращает m_semaphore != VK_NULL_HANDLE
```

<a id="sym-1947122"></a>

## VULKAN_HPP_NAMESPACE::Semaphore::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3510 · function

```
bool VULKAN_HPP_NAMESPACE::Semaphore::operator !() const
```

Результат определяет оператор == для левого операнда m_semaphore и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3510–3513

```
3512 Возвращает m_semaphore == VK_NULL_HANDLE
```

<a id="sym-1947123"></a>

## VULKAN_HPP_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3556 · function

```
VULKAN_HPP_NAMESPACE::Fence::Fence()
```

Границы Ctags · строки 3556–3556

```
3556 Пустое тело функции.
```

<a id="sym-1947124"></a>

## VULKAN_HPP_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3558 · prototype

```
VULKAN_HPP_NAMESPACE::Fence::Fence(Fence const & rhs)
```

Явное объявление · строки 3558–3558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947125"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3559 · prototype

```
Fence & VULKAN_HPP_NAMESPACE::Fence::operator =(Fence const & rhs)
```

Явное объявление · строки 3559–3559

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947126"></a>

## VULKAN_HPP_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3562 · prototype

```
VULKAN_HPP_NAMESPACE::Fence::Fence(Fence && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947128)

<a id="sym-1947127"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3563 · prototype

```
Fence & VULKAN_HPP_NAMESPACE::Fence::operator =(Fence && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947129)

<a id="sym-1947128"></a>

## VULKAN_HPP_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3565 · function

```
VULKAN_HPP_NAMESPACE::Fence::Fence(Fence && rhs)
```

AST · строки 3565–3565

```
3565 Инициализирует — : m_fence( exchange( rhs.m_fence, {} ) )
3565 Пустое тело функции.
```

<a id="sym-1947129"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3567 · function

```
Fence & VULKAN_HPP_NAMESPACE::Fence::operator =(Fence && rhs)
```

Границы Ctags · строки 3567–3571

```
3569 Записывает в m_fence значение exchange( rhs.m_fence, {} )
3570 Возвращает *this
```

<a id="sym-1947130"></a>

## VULKAN_HPP_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3574 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Fence::Fence(std::nullptr_t)
```

AST · строки 3574–3574

```
3574 Пустое тело функции.
```

<a id="sym-1947131"></a>

## VULKAN_HPP_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3576 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Fence::Fence(VkFence fence)
```

Границы Ctags · строки 3576–3576

```
3576 Пустое тело функции.
```

<a id="sym-1947132"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3579 · function

```
Fence & VULKAN_HPP_NAMESPACE::Fence::operator =(VkFence fence)
```

Границы Ctags · строки 3579–3583

```
3581 Записывает в m_fence значение fence
3582 Возвращает *this
```

<a id="sym-1947133"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3586 · function

```
Fence & VULKAN_HPP_NAMESPACE::Fence::operator =(std::nullptr_t)
```

Границы Ctags · строки 3586–3590

```
3588 Записывает в m_fence значение {}
3589 Возвращает *this
```

<a id="sym-1947134"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator VkFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3592 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Fence::operator VkFence() const
```

Границы Ctags · строки 3592–3595

```
3594 Возвращает m_fence
```

<a id="sym-1947135"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3597 · function

```
VULKAN_HPP_NAMESPACE::Fence::operator bool() const
```

Результат определяет оператор != для левого операнда m_fence и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3597–3600

```
3599 Возвращает m_fence != VK_NULL_HANDLE
```

<a id="sym-1947136"></a>

## VULKAN_HPP_NAMESPACE::Fence::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3602 · function

```
bool VULKAN_HPP_NAMESPACE::Fence::operator !() const
```

Результат определяет оператор == для левого операнда m_fence и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3602–3605

```
3604 Возвращает m_fence == VK_NULL_HANDLE
```

<a id="sym-1947137"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3649 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL()
```

Границы Ctags · строки 3649–3649

```
3649 Пустое тело функции.
```

<a id="sym-1947138"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3651 · prototype

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(PerformanceConfigurationINTEL const & rhs)
```

Явное объявление · строки 3651–3651

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947139"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3652 · prototype

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =(PerformanceConfigurationINTEL const & rhs)
```

Явное объявление · строки 3652–3652

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947140"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3655 · prototype

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(PerformanceConfigurationINTEL && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947142)

<a id="sym-1947141"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3656 · prototype

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =(PerformanceConfigurationINTEL && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947143)

<a id="sym-1947142"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3658 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(PerformanceConfigurationINTEL && rhs)
```

AST · строки 3658–3661

```
3659 Инициализирует — : m_performanceConfigurationINTEL( exchange( rhs.m_performanceConfigurationINTEL, {} ) )
3660 Пустое тело функции.
```

<a id="sym-1947143"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3663 · function

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =(PerformanceConfigurationINTEL && rhs)
```

Границы Ctags · строки 3663–3667

```
3665 Записывает в m_performanceConfigurationINTEL значение exchange( rhs.m_performanceConfigurationINTEL, {} )
3666 Возвращает *this
```

<a id="sym-1947144"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3670 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(std::nullptr_t)
```

AST · строки 3670–3670

```
3670 Пустое тело функции.
```

<a id="sym-1947145"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3672 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(VkPerformanceConfigurationINTEL performanceConfigurationINTEL)
```

Границы Ctags · строки 3672–3675

```
3674 Пустое тело функции.
```

<a id="sym-1947146"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3678 · function

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =(VkPerformanceConfigurationINTEL performanceConfigurationINTEL)
```

Границы Ctags · строки 3678–3682

```
3680 Записывает в m_performanceConfigurationINTEL значение performanceConfigurationINTEL
3681 Возвращает *this
```

<a id="sym-1947147"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3685 · function

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator =(std::nullptr_t)
```

Границы Ctags · строки 3685–3689

```
3687 Записывает в m_performanceConfigurationINTEL значение {}
3688 Возвращает *this
```

<a id="sym-1947148"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator VkPerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3691 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator VkPerformanceConfigurationINTEL() const
```

Границы Ctags · строки 3691–3694

```
3693 Возвращает m_performanceConfigurationINTEL
```

<a id="sym-1947149"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3696 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator bool() const
```

Результат определяет оператор != для левого операнда m_performanceConfigurationINTEL и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3696–3699

```
3698 Возвращает m_performanceConfigurationINTEL != VK_NULL_HANDLE
```

<a id="sym-1947150"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3701 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL::operator !() const
```

Результат определяет оператор == для левого операнда m_performanceConfigurationINTEL и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3701–3704

```
3703 Возвращает m_performanceConfigurationINTEL == VK_NULL_HANDLE
```

<a id="sym-1947151"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3741 · function

```
VULKAN_HPP_NAMESPACE::QueryPool::QueryPool()
```

Границы Ctags · строки 3741–3741

```
3741 Пустое тело функции.
```

<a id="sym-1947152"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3743 · prototype

```
VULKAN_HPP_NAMESPACE::QueryPool::QueryPool(QueryPool const & rhs)
```

Явное объявление · строки 3743–3743

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947153"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3744 · prototype

```
QueryPool & VULKAN_HPP_NAMESPACE::QueryPool::operator =(QueryPool const & rhs)
```

Явное объявление · строки 3744–3744

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947154"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3747 · prototype

```
VULKAN_HPP_NAMESPACE::QueryPool::QueryPool(QueryPool && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947156)

<a id="sym-1947155"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3748 · prototype

```
QueryPool & VULKAN_HPP_NAMESPACE::QueryPool::operator =(QueryPool && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947157)

<a id="sym-1947156"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3750 · function

```
VULKAN_HPP_NAMESPACE::QueryPool::QueryPool(QueryPool && rhs)
```

AST · строки 3750–3750

```
3750 Инициализирует — : m_queryPool( exchange( rhs.m_queryPool, {} ) )
3750 Пустое тело функции.
```

<a id="sym-1947157"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3752 · function

```
QueryPool & VULKAN_HPP_NAMESPACE::QueryPool::operator =(QueryPool && rhs)
```

Границы Ctags · строки 3752–3756

```
3754 Записывает в m_queryPool значение exchange( rhs.m_queryPool, {} )
3755 Возвращает *this
```

<a id="sym-1947158"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3759 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPool::QueryPool(std::nullptr_t)
```

AST · строки 3759–3759

```
3759 Пустое тело функции.
```

<a id="sym-1947159"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3761 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::QueryPool::QueryPool(VkQueryPool queryPool)
```

Границы Ctags · строки 3761–3761

```
3761 Пустое тело функции.
```

<a id="sym-1947160"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3764 · function

```
QueryPool & VULKAN_HPP_NAMESPACE::QueryPool::operator =(VkQueryPool queryPool)
```

Границы Ctags · строки 3764–3768

```
3766 Записывает в m_queryPool значение queryPool
3767 Возвращает *this
```

<a id="sym-1947161"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3771 · function

```
QueryPool & VULKAN_HPP_NAMESPACE::QueryPool::operator =(std::nullptr_t)
```

Границы Ctags · строки 3771–3775

```
3773 Записывает в m_queryPool значение {}
3774 Возвращает *this
```

<a id="sym-1947162"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator VkQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3777 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::QueryPool::operator VkQueryPool() const
```

Границы Ctags · строки 3777–3780

```
3779 Возвращает m_queryPool
```

<a id="sym-1947163"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3782 · function

```
VULKAN_HPP_NAMESPACE::QueryPool::operator bool() const
```

Результат определяет оператор != для левого операнда m_queryPool и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3782–3785

```
3784 Возвращает m_queryPool != VK_NULL_HANDLE
```

<a id="sym-1947164"></a>

## VULKAN_HPP_NAMESPACE::QueryPool::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3787 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPool::operator !() const
```

Результат определяет оператор == для левого операнда m_queryPool и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3787–3790

```
3789 Возвращает m_queryPool == VK_NULL_HANDLE
```

<a id="sym-1947165"></a>

## VULKAN_HPP_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3833 · function

```
VULKAN_HPP_NAMESPACE::Buffer::Buffer()
```

Границы Ctags · строки 3833–3833

```
3833 Пустое тело функции.
```

<a id="sym-1947166"></a>

## VULKAN_HPP_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3835 · prototype

```
VULKAN_HPP_NAMESPACE::Buffer::Buffer(Buffer const & rhs)
```

Явное объявление · строки 3835–3835

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947167"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3836 · prototype

```
Buffer & VULKAN_HPP_NAMESPACE::Buffer::operator =(Buffer const & rhs)
```

Явное объявление · строки 3836–3836

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947168"></a>

## VULKAN_HPP_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3839 · prototype

```
VULKAN_HPP_NAMESPACE::Buffer::Buffer(Buffer && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947170)

<a id="sym-1947169"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3840 · prototype

```
Buffer & VULKAN_HPP_NAMESPACE::Buffer::operator =(Buffer && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947171)

<a id="sym-1947170"></a>

## VULKAN_HPP_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3842 · function

```
VULKAN_HPP_NAMESPACE::Buffer::Buffer(Buffer && rhs)
```

AST · строки 3842–3842

```
3842 Инициализирует — : m_buffer( exchange( rhs.m_buffer, {} ) )
3842 Пустое тело функции.
```

<a id="sym-1947171"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3844 · function

```
Buffer & VULKAN_HPP_NAMESPACE::Buffer::operator =(Buffer && rhs)
```

Границы Ctags · строки 3844–3848

```
3846 Записывает в m_buffer значение exchange( rhs.m_buffer, {} )
3847 Возвращает *this
```

<a id="sym-1947172"></a>

## VULKAN_HPP_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3851 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Buffer::Buffer(std::nullptr_t)
```

AST · строки 3851–3851

```
3851 Пустое тело функции.
```

<a id="sym-1947173"></a>

## VULKAN_HPP_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3853 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Buffer::Buffer(VkBuffer buffer)
```

Границы Ctags · строки 3853–3853

```
3853 Пустое тело функции.
```

<a id="sym-1947174"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3856 · function

```
Buffer & VULKAN_HPP_NAMESPACE::Buffer::operator =(VkBuffer buffer)
```

Границы Ctags · строки 3856–3860

```
3858 Записывает в m_buffer значение buffer
3859 Возвращает *this
```

<a id="sym-1947175"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3863 · function

```
Buffer & VULKAN_HPP_NAMESPACE::Buffer::operator =(std::nullptr_t)
```

Границы Ctags · строки 3863–3867

```
3865 Записывает в m_buffer значение {}
3866 Возвращает *this
```

<a id="sym-1947176"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator VkBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3869 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Buffer::operator VkBuffer() const
```

Границы Ctags · строки 3869–3872

```
3871 Возвращает m_buffer
```

<a id="sym-1947177"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3874 · function

```
VULKAN_HPP_NAMESPACE::Buffer::operator bool() const
```

Результат определяет оператор != для левого операнда m_buffer и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3874–3877

```
3876 Возвращает m_buffer != VK_NULL_HANDLE
```

<a id="sym-1947178"></a>

## VULKAN_HPP_NAMESPACE::Buffer::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3879 · function

```
bool VULKAN_HPP_NAMESPACE::Buffer::operator !() const
```

Результат определяет оператор == для левого операнда m_buffer и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3879–3882

```
3881 Возвращает m_buffer == VK_NULL_HANDLE
```

<a id="sym-1947179"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3925 · function

```
VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout()
```

Границы Ctags · строки 3925–3925

```
3925 Пустое тело функции.
```

<a id="sym-1947180"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3927 · prototype

```
VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout(PipelineLayout const & rhs)
```

Явное объявление · строки 3927–3927

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947181"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3928 · prototype

```
PipelineLayout & VULKAN_HPP_NAMESPACE::PipelineLayout::operator =(PipelineLayout const & rhs)
```

Явное объявление · строки 3928–3928

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947182"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3931 · prototype

```
VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout(PipelineLayout && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947184)

<a id="sym-1947183"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3932 · prototype

```
PipelineLayout & VULKAN_HPP_NAMESPACE::PipelineLayout::operator =(PipelineLayout && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947185)

<a id="sym-1947184"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3934 · function

```
VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout(PipelineLayout && rhs)
```

AST · строки 3934–3934

```
3934 Инициализирует — : m_pipelineLayout( exchange( rhs.m_pipelineLayout, {} ) )
3934 Пустое тело функции.
```

<a id="sym-1947185"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3936 · function

```
PipelineLayout & VULKAN_HPP_NAMESPACE::PipelineLayout::operator =(PipelineLayout && rhs)
```

Границы Ctags · строки 3936–3940

```
3938 Записывает в m_pipelineLayout значение exchange( rhs.m_pipelineLayout, {} )
3939 Возвращает *this
```

<a id="sym-1947186"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3943 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout(std::nullptr_t)
```

AST · строки 3943–3943

```
3943 Пустое тело функции.
```

<a id="sym-1947187"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3945 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::PipelineLayout::PipelineLayout(VkPipelineLayout pipelineLayout)
```

Границы Ctags · строки 3945–3945

```
3945 Пустое тело функции.
```

<a id="sym-1947188"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3948 · function

```
PipelineLayout & VULKAN_HPP_NAMESPACE::PipelineLayout::operator =(VkPipelineLayout pipelineLayout)
```

Границы Ctags · строки 3948–3952

```
3950 Записывает в m_pipelineLayout значение pipelineLayout
3951 Возвращает *this
```

<a id="sym-1947189"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3955 · function

```
PipelineLayout & VULKAN_HPP_NAMESPACE::PipelineLayout::operator =(std::nullptr_t)
```

Границы Ctags · строки 3955–3959

```
3957 Записывает в m_pipelineLayout значение {}
3958 Возвращает *this
```

<a id="sym-1947190"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator VkPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3961 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::PipelineLayout::operator VkPipelineLayout() const
```

Границы Ctags · строки 3961–3964

```
3963 Возвращает m_pipelineLayout
```

<a id="sym-1947191"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3966 · function

```
VULKAN_HPP_NAMESPACE::PipelineLayout::operator bool() const
```

Результат определяет оператор != для левого операнда m_pipelineLayout и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3966–3969

```
3968 Возвращает m_pipelineLayout != VK_NULL_HANDLE
```

<a id="sym-1947192"></a>

## VULKAN_HPP_NAMESPACE::PipelineLayout::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 3971 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineLayout::operator !() const
```

Результат определяет оператор == для левого операнда m_pipelineLayout и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 3971–3974

```
3973 Возвращает m_pipelineLayout == VK_NULL_HANDLE
```

<a id="sym-1947193"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4017 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet()
```

Границы Ctags · строки 4017–4017

```
4017 Пустое тело функции.
```

<a id="sym-1947194"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4019 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet(DescriptorSet const & rhs)
```

Явное объявление · строки 4019–4019

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947195"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4020 · prototype

```
DescriptorSet & VULKAN_HPP_NAMESPACE::DescriptorSet::operator =(DescriptorSet const & rhs)
```

Явное объявление · строки 4020–4020

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947196"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4023 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet(DescriptorSet && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947198)

<a id="sym-1947197"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4024 · prototype

```
DescriptorSet & VULKAN_HPP_NAMESPACE::DescriptorSet::operator =(DescriptorSet && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947199)

<a id="sym-1947198"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4026 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet(DescriptorSet && rhs)
```

AST · строки 4026–4026

```
4026 Инициализирует — : m_descriptorSet( exchange( rhs.m_descriptorSet, {} ) )
4026 Пустое тело функции.
```

<a id="sym-1947199"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4028 · function

```
DescriptorSet & VULKAN_HPP_NAMESPACE::DescriptorSet::operator =(DescriptorSet && rhs)
```

Границы Ctags · строки 4028–4032

```
4030 Записывает в m_descriptorSet значение exchange( rhs.m_descriptorSet, {} )
4031 Возвращает *this
```

<a id="sym-1947200"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4035 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet(std::nullptr_t)
```

AST · строки 4035–4035

```
4035 Пустое тело функции.
```

<a id="sym-1947201"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4037 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorSet::DescriptorSet(VkDescriptorSet descriptorSet)
```

Границы Ctags · строки 4037–4037

```
4037 Пустое тело функции.
```

<a id="sym-1947202"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4040 · function

```
DescriptorSet & VULKAN_HPP_NAMESPACE::DescriptorSet::operator =(VkDescriptorSet descriptorSet)
```

Границы Ctags · строки 4040–4044

```
4042 Записывает в m_descriptorSet значение descriptorSet
4043 Возвращает *this
```

<a id="sym-1947203"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4047 · function

```
DescriptorSet & VULKAN_HPP_NAMESPACE::DescriptorSet::operator =(std::nullptr_t)
```

Границы Ctags · строки 4047–4051

```
4049 Записывает в m_descriptorSet значение {}
4050 Возвращает *this
```

<a id="sym-1947204"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator VkDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4053 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorSet::operator VkDescriptorSet() const
```

Границы Ctags · строки 4053–4056

```
4055 Возвращает m_descriptorSet
```

<a id="sym-1947205"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4058 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSet::operator bool() const
```

Результат определяет оператор != для левого операнда m_descriptorSet и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4058–4061

```
4060 Возвращает m_descriptorSet != VK_NULL_HANDLE
```

<a id="sym-1947206"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSet::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4063 · function

```
bool VULKAN_HPP_NAMESPACE::DescriptorSet::operator !() const
```

Результат определяет оператор == для левого операнда m_descriptorSet и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4063–4066

```
4065 Возвращает m_descriptorSet == VK_NULL_HANDLE
```

<a id="sym-1947207"></a>

## VULKAN_HPP_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4109 · function

```
VULKAN_HPP_NAMESPACE::ImageView::ImageView()
```

Границы Ctags · строки 4109–4109

```
4109 Пустое тело функции.
```

<a id="sym-1947208"></a>

## VULKAN_HPP_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4111 · prototype

```
VULKAN_HPP_NAMESPACE::ImageView::ImageView(ImageView const & rhs)
```

Явное объявление · строки 4111–4111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947209"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4112 · prototype

```
ImageView & VULKAN_HPP_NAMESPACE::ImageView::operator =(ImageView const & rhs)
```

Явное объявление · строки 4112–4112

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947210"></a>

## VULKAN_HPP_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4115 · prototype

```
VULKAN_HPP_NAMESPACE::ImageView::ImageView(ImageView && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947212)

<a id="sym-1947211"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4116 · prototype

```
ImageView & VULKAN_HPP_NAMESPACE::ImageView::operator =(ImageView && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947213)

<a id="sym-1947212"></a>

## VULKAN_HPP_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4118 · function

```
VULKAN_HPP_NAMESPACE::ImageView::ImageView(ImageView && rhs)
```

AST · строки 4118–4118

```
4118 Инициализирует — : m_imageView( exchange( rhs.m_imageView, {} ) )
4118 Пустое тело функции.
```

<a id="sym-1947213"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4120 · function

```
ImageView & VULKAN_HPP_NAMESPACE::ImageView::operator =(ImageView && rhs)
```

Границы Ctags · строки 4120–4124

```
4122 Записывает в m_imageView значение exchange( rhs.m_imageView, {} )
4123 Возвращает *this
```

<a id="sym-1947214"></a>

## VULKAN_HPP_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4127 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageView::ImageView(std::nullptr_t)
```

AST · строки 4127–4127

```
4127 Пустое тело функции.
```

<a id="sym-1947215"></a>

## VULKAN_HPP_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4129 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::ImageView::ImageView(VkImageView imageView)
```

Границы Ctags · строки 4129–4129

```
4129 Пустое тело функции.
```

<a id="sym-1947216"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4132 · function

```
ImageView & VULKAN_HPP_NAMESPACE::ImageView::operator =(VkImageView imageView)
```

Границы Ctags · строки 4132–4136

```
4134 Записывает в m_imageView значение imageView
4135 Возвращает *this
```

<a id="sym-1947217"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4139 · function

```
ImageView & VULKAN_HPP_NAMESPACE::ImageView::operator =(std::nullptr_t)
```

Границы Ctags · строки 4139–4143

```
4141 Записывает в m_imageView значение {}
4142 Возвращает *this
```

<a id="sym-1947218"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator VkImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4145 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::ImageView::operator VkImageView() const
```

Границы Ctags · строки 4145–4148

```
4147 Возвращает m_imageView
```

<a id="sym-1947219"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4150 · function

```
VULKAN_HPP_NAMESPACE::ImageView::operator bool() const
```

Результат определяет оператор != для левого операнда m_imageView и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4150–4153

```
4152 Возвращает m_imageView != VK_NULL_HANDLE
```

<a id="sym-1947220"></a>

## VULKAN_HPP_NAMESPACE::ImageView::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4155 · function

```
bool VULKAN_HPP_NAMESPACE::ImageView::operator !() const
```

Результат определяет оператор == для левого операнда m_imageView и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4155–4158

```
4157 Возвращает m_imageView == VK_NULL_HANDLE
```

<a id="sym-1947221"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4201 · function

```
VULKAN_HPP_NAMESPACE::Pipeline::Pipeline()
```

Границы Ctags · строки 4201–4201

```
4201 Пустое тело функции.
```

<a id="sym-1947222"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4203 · prototype

```
VULKAN_HPP_NAMESPACE::Pipeline::Pipeline(Pipeline const & rhs)
```

Явное объявление · строки 4203–4203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947223"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4204 · prototype

```
Pipeline & VULKAN_HPP_NAMESPACE::Pipeline::operator =(Pipeline const & rhs)
```

Явное объявление · строки 4204–4204

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947224"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4207 · prototype

```
VULKAN_HPP_NAMESPACE::Pipeline::Pipeline(Pipeline && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947226)

<a id="sym-1947225"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4208 · prototype

```
Pipeline & VULKAN_HPP_NAMESPACE::Pipeline::operator =(Pipeline && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947227)

<a id="sym-1947226"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4210 · function

```
VULKAN_HPP_NAMESPACE::Pipeline::Pipeline(Pipeline && rhs)
```

AST · строки 4210–4210

```
4210 Инициализирует — : m_pipeline( exchange( rhs.m_pipeline, {} ) )
4210 Пустое тело функции.
```

<a id="sym-1947227"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4212 · function

```
Pipeline & VULKAN_HPP_NAMESPACE::Pipeline::operator =(Pipeline && rhs)
```

Границы Ctags · строки 4212–4216

```
4214 Записывает в m_pipeline значение exchange( rhs.m_pipeline, {} )
4215 Возвращает *this
```

<a id="sym-1947228"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4219 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Pipeline::Pipeline(std::nullptr_t)
```

AST · строки 4219–4219

```
4219 Пустое тело функции.
```

<a id="sym-1947229"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4221 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Pipeline::Pipeline(VkPipeline pipeline)
```

Границы Ctags · строки 4221–4221

```
4221 Пустое тело функции.
```

<a id="sym-1947230"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4224 · function

```
Pipeline & VULKAN_HPP_NAMESPACE::Pipeline::operator =(VkPipeline pipeline)
```

Границы Ctags · строки 4224–4228

```
4226 Записывает в m_pipeline значение pipeline
4227 Возвращает *this
```

<a id="sym-1947231"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4231 · function

```
Pipeline & VULKAN_HPP_NAMESPACE::Pipeline::operator =(std::nullptr_t)
```

Границы Ctags · строки 4231–4235

```
4233 Записывает в m_pipeline значение {}
4234 Возвращает *this
```

<a id="sym-1947232"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator VkPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4237 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Pipeline::operator VkPipeline() const
```

Границы Ctags · строки 4237–4240

```
4239 Возвращает m_pipeline
```

<a id="sym-1947233"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4242 · function

```
VULKAN_HPP_NAMESPACE::Pipeline::operator bool() const
```

Результат определяет оператор != для левого операнда m_pipeline и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4242–4245

```
4244 Возвращает m_pipeline != VK_NULL_HANDLE
```

<a id="sym-1947234"></a>

## VULKAN_HPP_NAMESPACE::Pipeline::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4247 · function

```
bool VULKAN_HPP_NAMESPACE::Pipeline::operator !() const
```

Результат определяет оператор == для левого операнда m_pipeline и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4247–4250

```
4249 Возвращает m_pipeline == VK_NULL_HANDLE
```

<a id="sym-1947235"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4293 · function

```
VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT()
```

Границы Ctags · строки 4293–4293

```
4293 Пустое тело функции.
```

<a id="sym-1947236"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4295 · prototype

```
VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT(ShaderEXT const & rhs)
```

Явное объявление · строки 4295–4295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947237"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4296 · prototype

```
ShaderEXT & VULKAN_HPP_NAMESPACE::ShaderEXT::operator =(ShaderEXT const & rhs)
```

Явное объявление · строки 4296–4296

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947238"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4299 · prototype

```
VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT(ShaderEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947240)

<a id="sym-1947239"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4300 · prototype

```
ShaderEXT & VULKAN_HPP_NAMESPACE::ShaderEXT::operator =(ShaderEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947241)

<a id="sym-1947240"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4302 · function

```
VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT(ShaderEXT && rhs)
```

AST · строки 4302–4302

```
4302 Инициализирует — : m_shaderEXT( exchange( rhs.m_shaderEXT, {} ) )
4302 Пустое тело функции.
```

<a id="sym-1947241"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4304 · function

```
ShaderEXT & VULKAN_HPP_NAMESPACE::ShaderEXT::operator =(ShaderEXT && rhs)
```

Границы Ctags · строки 4304–4308

```
4306 Записывает в m_shaderEXT значение exchange( rhs.m_shaderEXT, {} )
4307 Возвращает *this
```

<a id="sym-1947242"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4311 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT(std::nullptr_t)
```

AST · строки 4311–4311

```
4311 Пустое тело функции.
```

<a id="sym-1947243"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4313 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::ShaderEXT::ShaderEXT(VkShaderEXT shaderEXT)
```

Границы Ctags · строки 4313–4313

```
4313 Пустое тело функции.
```

<a id="sym-1947244"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4316 · function

```
ShaderEXT & VULKAN_HPP_NAMESPACE::ShaderEXT::operator =(VkShaderEXT shaderEXT)
```

Границы Ctags · строки 4316–4320

```
4318 Записывает в m_shaderEXT значение shaderEXT
4319 Возвращает *this
```

<a id="sym-1947245"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4323 · function

```
ShaderEXT & VULKAN_HPP_NAMESPACE::ShaderEXT::operator =(std::nullptr_t)
```

Границы Ctags · строки 4323–4327

```
4325 Записывает в m_shaderEXT значение {}
4326 Возвращает *this
```

<a id="sym-1947246"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator VkShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4329 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::ShaderEXT::operator VkShaderEXT() const
```

Границы Ctags · строки 4329–4332

```
4331 Возвращает m_shaderEXT
```

<a id="sym-1947247"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4334 · function

```
VULKAN_HPP_NAMESPACE::ShaderEXT::operator bool() const
```

Результат определяет оператор != для левого операнда m_shaderEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4334–4337

```
4336 Возвращает m_shaderEXT != VK_NULL_HANDLE
```

<a id="sym-1947248"></a>

## VULKAN_HPP_NAMESPACE::ShaderEXT::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4339 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderEXT::operator !() const
```

Результат определяет оператор == для левого операнда m_shaderEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4339–4342

```
4341 Возвращает m_shaderEXT == VK_NULL_HANDLE
```

<a id="sym-1947249"></a>

## VULKAN_HPP_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4379 · function

```
VULKAN_HPP_NAMESPACE::Image::Image()
```

Границы Ctags · строки 4379–4379

```
4379 Пустое тело функции.
```

<a id="sym-1947250"></a>

## VULKAN_HPP_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4381 · prototype

```
VULKAN_HPP_NAMESPACE::Image::Image(Image const & rhs)
```

Явное объявление · строки 4381–4381

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947251"></a>

## VULKAN_HPP_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4382 · prototype

```
Image & VULKAN_HPP_NAMESPACE::Image::operator =(Image const & rhs)
```

Явное объявление · строки 4382–4382

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947252"></a>

## VULKAN_HPP_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4385 · prototype

```
VULKAN_HPP_NAMESPACE::Image::Image(Image && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947254)

<a id="sym-1947253"></a>

## VULKAN_HPP_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4386 · prototype

```
Image & VULKAN_HPP_NAMESPACE::Image::operator =(Image && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947255)

<a id="sym-1947254"></a>

## VULKAN_HPP_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4388 · function

```
VULKAN_HPP_NAMESPACE::Image::Image(Image && rhs)
```

AST · строки 4388–4388

```
4388 Инициализирует — : m_image( exchange( rhs.m_image, {} ) )
4388 Пустое тело функции.
```

<a id="sym-1947255"></a>

## VULKAN_HPP_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4390 · function

```
Image & VULKAN_HPP_NAMESPACE::Image::operator =(Image && rhs)
```

Границы Ctags · строки 4390–4394

```
4392 Записывает в m_image значение exchange( rhs.m_image, {} )
4393 Возвращает *this
```

<a id="sym-1947256"></a>

## VULKAN_HPP_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4397 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Image::Image(std::nullptr_t)
```

AST · строки 4397–4397

```
4397 Пустое тело функции.
```

<a id="sym-1947257"></a>

## VULKAN_HPP_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4399 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Image::Image(VkImage image)
```

Границы Ctags · строки 4399–4399

```
4399 Пустое тело функции.
```

<a id="sym-1947258"></a>

## VULKAN_HPP_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4402 · function

```
Image & VULKAN_HPP_NAMESPACE::Image::operator =(VkImage image)
```

Границы Ctags · строки 4402–4406

```
4404 Записывает в m_image значение image
4405 Возвращает *this
```

<a id="sym-1947259"></a>

## VULKAN_HPP_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4409 · function

```
Image & VULKAN_HPP_NAMESPACE::Image::operator =(std::nullptr_t)
```

Границы Ctags · строки 4409–4413

```
4411 Записывает в m_image значение {}
4412 Возвращает *this
```

<a id="sym-1947260"></a>

## VULKAN_HPP_NAMESPACE::Image::operator VkImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4415 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Image::operator VkImage() const
```

Границы Ctags · строки 4415–4418

```
4417 Возвращает m_image
```

<a id="sym-1947261"></a>

## VULKAN_HPP_NAMESPACE::Image::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4420 · function

```
VULKAN_HPP_NAMESPACE::Image::operator bool() const
```

Результат определяет оператор != для левого операнда m_image и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4420–4423

```
4422 Возвращает m_image != VK_NULL_HANDLE
```

<a id="sym-1947262"></a>

## VULKAN_HPP_NAMESPACE::Image::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4425 · function

```
bool VULKAN_HPP_NAMESPACE::Image::operator !() const
```

Результат определяет оператор == для левого операнда m_image и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4425–4428

```
4427 Возвращает m_image == VK_NULL_HANDLE
```

<a id="sym-1947263"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4471 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV()
```

Границы Ctags · строки 4471–4471

```
4471 Пустое тело функции.
```

<a id="sym-1947264"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4473 · prototype

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(AccelerationStructureNV const & rhs)
```

Явное объявление · строки 4473–4473

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947265"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4474 · prototype

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =(AccelerationStructureNV const & rhs)
```

Явное объявление · строки 4474–4474

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947266"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4477 · prototype

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(AccelerationStructureNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947268)

<a id="sym-1947267"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4478 · prototype

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =(AccelerationStructureNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947269)

<a id="sym-1947268"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4480 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(AccelerationStructureNV && rhs)
```

AST · строки 4480–4482

```
4480 Инициализирует — : m_accelerationStructureNV( exchange( rhs.m_accelerationStructureNV, {} ) )
4481 Пустое тело функции.
```

<a id="sym-1947269"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4484 · function

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =(AccelerationStructureNV && rhs)
```

Границы Ctags · строки 4484–4488

```
4486 Записывает в m_accelerationStructureNV значение exchange( rhs.m_accelerationStructureNV, {} )
4487 Возвращает *this
```

<a id="sym-1947270"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4491 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(std::nullptr_t)
```

AST · строки 4491–4491

```
4491 Пустое тело функции.
```

<a id="sym-1947271"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4493 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(VkAccelerationStructureNV accelerationStructureNV)
```

Границы Ctags · строки 4493–4496

```
4495 Пустое тело функции.
```

<a id="sym-1947272"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4499 · function

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =(VkAccelerationStructureNV accelerationStructureNV)
```

Границы Ctags · строки 4499–4503

```
4501 Записывает в m_accelerationStructureNV значение accelerationStructureNV
4502 Возвращает *this
```

<a id="sym-1947273"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4506 · function

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator =(std::nullptr_t)
```

Границы Ctags · строки 4506–4510

```
4508 Записывает в m_accelerationStructureNV значение {}
4509 Возвращает *this
```

<a id="sym-1947274"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator VkAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4512 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator VkAccelerationStructureNV() const
```

Границы Ctags · строки 4512–4515

```
4514 Возвращает m_accelerationStructureNV
```

<a id="sym-1947275"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4517 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator bool() const
```

Результат определяет оператор != для левого операнда m_accelerationStructureNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4517–4520

```
4519 Возвращает m_accelerationStructureNV != VK_NULL_HANDLE
```

<a id="sym-1947276"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4522 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureNV::operator !() const
```

Результат определяет оператор == для левого операнда m_accelerationStructureNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4522–4525

```
4524 Возвращает m_accelerationStructureNV == VK_NULL_HANDLE
```

<a id="sym-1947277"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4568 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM()
```

Границы Ctags · строки 4568–4568

```
4568 Пустое тело функции.
```

<a id="sym-1947278"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4570 · prototype

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(DataGraphPipelineSessionARM const & rhs)
```

Явное объявление · строки 4570–4570

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947279"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4571 · prototype

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =(DataGraphPipelineSessionARM const & rhs)
```

Явное объявление · строки 4571–4571

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947280"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4574 · prototype

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(DataGraphPipelineSessionARM && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947282)

<a id="sym-1947281"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4575 · prototype

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =(DataGraphPipelineSessionARM && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947283)

<a id="sym-1947282"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4577 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(DataGraphPipelineSessionARM && rhs)
```

AST · строки 4577–4580

```
4578 Инициализирует — : m_dataGraphPipelineSessionARM( exchange( rhs.m_dataGraphPipelineSessionARM, {} ) )
4579 Пустое тело функции.
```

<a id="sym-1947283"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4582 · function

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =(DataGraphPipelineSessionARM && rhs)
```

Границы Ctags · строки 4582–4586

```
4584 Записывает в m_dataGraphPipelineSessionARM значение exchange( rhs.m_dataGraphPipelineSessionARM, {} )
4585 Возвращает *this
```

<a id="sym-1947284"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4589 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(std::nullptr_t)
```

AST · строки 4589–4589

```
4589 Пустое тело функции.
```

<a id="sym-1947285"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4591 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(VkDataGraphPipelineSessionARM dataGraphPipelineSessionARM)
```

Границы Ctags · строки 4591–4594

```
4593 Пустое тело функции.
```

<a id="sym-1947286"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4597 · function

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =(VkDataGraphPipelineSessionARM dataGraphPipelineSessionARM)
```

Границы Ctags · строки 4597–4601

```
4599 Записывает в m_dataGraphPipelineSessionARM значение dataGraphPipelineSessionARM
4600 Возвращает *this
```

<a id="sym-1947287"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4604 · function

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator =(std::nullptr_t)
```

Границы Ctags · строки 4604–4608

```
4606 Записывает в m_dataGraphPipelineSessionARM значение {}
4607 Возвращает *this
```

<a id="sym-1947288"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator VkDataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4610 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator VkDataGraphPipelineSessionARM() const
```

Границы Ctags · строки 4610–4613

```
4612 Возвращает m_dataGraphPipelineSessionARM
```

<a id="sym-1947289"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4615 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator bool() const
```

Результат определяет оператор != для левого операнда m_dataGraphPipelineSessionARM и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4615–4618

```
4617 Возвращает m_dataGraphPipelineSessionARM != VK_NULL_HANDLE
```

<a id="sym-1947290"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4620 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM::operator !() const
```

Результат определяет оператор == для левого операнда m_dataGraphPipelineSessionARM и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4620–4623

```
4622 Возвращает m_dataGraphPipelineSessionARM == VK_NULL_HANDLE
```

<a id="sym-1947291"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4660 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV()
```

Границы Ctags · строки 4660–4660

```
4660 Пустое тело функции.
```

<a id="sym-1947292"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4662 · prototype

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(OpticalFlowSessionNV const & rhs)
```

Явное объявление · строки 4662–4662

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947293"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4663 · prototype

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =(OpticalFlowSessionNV const & rhs)
```

Явное объявление · строки 4663–4663

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947294"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4666 · prototype

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(OpticalFlowSessionNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947296)

<a id="sym-1947295"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4667 · prototype

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =(OpticalFlowSessionNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947297)

<a id="sym-1947296"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4669 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(OpticalFlowSessionNV && rhs)
```

AST · строки 4669–4669

```
4669 Инициализирует — : m_opticalFlowSessionNV( exchange( rhs.m_opticalFlowSessionNV, {} ) )
4669 Пустое тело функции.
```

<a id="sym-1947297"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4671 · function

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =(OpticalFlowSessionNV && rhs)
```

Границы Ctags · строки 4671–4675

```
4673 Записывает в m_opticalFlowSessionNV значение exchange( rhs.m_opticalFlowSessionNV, {} )
4674 Возвращает *this
```

<a id="sym-1947298"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4678 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(std::nullptr_t)
```

AST · строки 4678–4678

```
4678 Пустое тело функции.
```

<a id="sym-1947299"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4680 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(VkOpticalFlowSessionNV opticalFlowSessionNV)
```

Границы Ctags · строки 4680–4683

```
4682 Пустое тело функции.
```

<a id="sym-1947300"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4686 · function

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =(VkOpticalFlowSessionNV opticalFlowSessionNV)
```

Границы Ctags · строки 4686–4690

```
4688 Записывает в m_opticalFlowSessionNV значение opticalFlowSessionNV
4689 Возвращает *this
```

<a id="sym-1947301"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4693 · function

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator =(std::nullptr_t)
```

Границы Ctags · строки 4693–4697

```
4695 Записывает в m_opticalFlowSessionNV значение {}
4696 Возвращает *this
```

<a id="sym-1947302"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator VkOpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4699 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator VkOpticalFlowSessionNV() const
```

Границы Ctags · строки 4699–4702

```
4701 Возвращает m_opticalFlowSessionNV
```

<a id="sym-1947303"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4704 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator bool() const
```

Результат определяет оператор != для левого операнда m_opticalFlowSessionNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4704–4707

```
4706 Возвращает m_opticalFlowSessionNV != VK_NULL_HANDLE
```

<a id="sym-1947304"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4709 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV::operator !() const
```

Результат определяет оператор == для левого операнда m_opticalFlowSessionNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4709–4712

```
4711 Возвращает m_opticalFlowSessionNV == VK_NULL_HANDLE
```

<a id="sym-1947305"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4749 · function

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate()
```

Границы Ctags · строки 4749–4749

```
4749 Пустое тело функции.
```

<a id="sym-1947306"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4751 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(DescriptorUpdateTemplate const & rhs)
```

Явное объявление · строки 4751–4751

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947307"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4752 · prototype

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =(DescriptorUpdateTemplate const & rhs)
```

Явное объявление · строки 4752–4752

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947308"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4755 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(DescriptorUpdateTemplate && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947310)

<a id="sym-1947309"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4756 · prototype

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =(DescriptorUpdateTemplate && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947311)

<a id="sym-1947310"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4758 · function

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(DescriptorUpdateTemplate && rhs)
```

AST · строки 4758–4761

```
4759 Инициализирует — : m_descriptorUpdateTemplate( exchange( rhs.m_descriptorUpdateTemplate, {} ) )
4760 Пустое тело функции.
```

<a id="sym-1947311"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4763 · function

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =(DescriptorUpdateTemplate && rhs)
```

Границы Ctags · строки 4763–4767

```
4765 Записывает в m_descriptorUpdateTemplate значение exchange( rhs.m_descriptorUpdateTemplate, {} )
4766 Возвращает *this
```

<a id="sym-1947312"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4770 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(std::nullptr_t)
```

AST · строки 4770–4770

```
4770 Пустое тело функции.
```

<a id="sym-1947313"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4772 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(VkDescriptorUpdateTemplate descriptorUpdateTemplate)
```

Границы Ctags · строки 4772–4775

```
4774 Пустое тело функции.
```

<a id="sym-1947314"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4778 · function

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =(VkDescriptorUpdateTemplate descriptorUpdateTemplate)
```

Границы Ctags · строки 4778–4782

```
4780 Записывает в m_descriptorUpdateTemplate значение descriptorUpdateTemplate
4781 Возвращает *this
```

<a id="sym-1947315"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4785 · function

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator =(std::nullptr_t)
```

Границы Ctags · строки 4785–4789

```
4787 Записывает в m_descriptorUpdateTemplate значение {}
4788 Возвращает *this
```

<a id="sym-1947316"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator VkDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4791 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator VkDescriptorUpdateTemplate() const
```

Границы Ctags · строки 4791–4794

```
4793 Возвращает m_descriptorUpdateTemplate
```

<a id="sym-1947317"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4796 · function

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator bool() const
```

Результат определяет оператор != для левого операнда m_descriptorUpdateTemplate и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4796–4799

```
4798 Возвращает m_descriptorUpdateTemplate != VK_NULL_HANDLE
```

<a id="sym-1947318"></a>

## VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4801 · function

```
bool VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate::operator !() const
```

Результат определяет оператор == для левого операнда m_descriptorUpdateTemplate и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4801–4804

```
4803 Возвращает m_descriptorUpdateTemplate == VK_NULL_HANDLE
```

<a id="sym-1947319"></a>

## VULKAN_HPP_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4849 · function

```
VULKAN_HPP_NAMESPACE::Event::Event()
```

Границы Ctags · строки 4849–4849

```
4849 Пустое тело функции.
```

<a id="sym-1947320"></a>

## VULKAN_HPP_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4851 · prototype

```
VULKAN_HPP_NAMESPACE::Event::Event(Event const & rhs)
```

Явное объявление · строки 4851–4851

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947321"></a>

## VULKAN_HPP_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4852 · prototype

```
Event & VULKAN_HPP_NAMESPACE::Event::operator =(Event const & rhs)
```

Явное объявление · строки 4852–4852

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947322"></a>

## VULKAN_HPP_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4855 · prototype

```
VULKAN_HPP_NAMESPACE::Event::Event(Event && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947324)

<a id="sym-1947323"></a>

## VULKAN_HPP_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4856 · prototype

```
Event & VULKAN_HPP_NAMESPACE::Event::operator =(Event && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947325)

<a id="sym-1947324"></a>

## VULKAN_HPP_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4858 · function

```
VULKAN_HPP_NAMESPACE::Event::Event(Event && rhs)
```

AST · строки 4858–4858

```
4858 Инициализирует — : m_event( exchange( rhs.m_event, {} ) )
4858 Пустое тело функции.
```

<a id="sym-1947325"></a>

## VULKAN_HPP_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4860 · function

```
Event & VULKAN_HPP_NAMESPACE::Event::operator =(Event && rhs)
```

Границы Ctags · строки 4860–4864

```
4862 Записывает в m_event значение exchange( rhs.m_event, {} )
4863 Возвращает *this
```

<a id="sym-1947326"></a>

## VULKAN_HPP_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4867 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Event::Event(std::nullptr_t)
```

AST · строки 4867–4867

```
4867 Пустое тело функции.
```

<a id="sym-1947327"></a>

## VULKAN_HPP_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4869 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Event::Event(VkEvent event)
```

Границы Ctags · строки 4869–4869

```
4869 Пустое тело функции.
```

<a id="sym-1947328"></a>

## VULKAN_HPP_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4872 · function

```
Event & VULKAN_HPP_NAMESPACE::Event::operator =(VkEvent event)
```

Границы Ctags · строки 4872–4876

```
4874 Записывает в m_event значение event
4875 Возвращает *this
```

<a id="sym-1947329"></a>

## VULKAN_HPP_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4879 · function

```
Event & VULKAN_HPP_NAMESPACE::Event::operator =(std::nullptr_t)
```

Границы Ctags · строки 4879–4883

```
4881 Записывает в m_event значение {}
4882 Возвращает *this
```

<a id="sym-1947330"></a>

## VULKAN_HPP_NAMESPACE::Event::operator VkEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4885 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::Event::operator VkEvent() const
```

Границы Ctags · строки 4885–4888

```
4887 Возвращает m_event
```

<a id="sym-1947331"></a>

## VULKAN_HPP_NAMESPACE::Event::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4890 · function

```
VULKAN_HPP_NAMESPACE::Event::operator bool() const
```

Результат определяет оператор != для левого операнда m_event и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4890–4893

```
4892 Возвращает m_event != VK_NULL_HANDLE
```

<a id="sym-1947332"></a>

## VULKAN_HPP_NAMESPACE::Event::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4895 · function

```
bool VULKAN_HPP_NAMESPACE::Event::operator !() const
```

Результат определяет оператор == для левого операнда m_event и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4895–4898

```
4897 Возвращает m_event == VK_NULL_HANDLE
```

<a id="sym-1947333"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4941 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR()
```

Границы Ctags · строки 4941–4941

```
4941 Пустое тело функции.
```

<a id="sym-1947334"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4943 · prototype

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(AccelerationStructureKHR const & rhs)
```

Явное объявление · строки 4943–4943

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947335"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4944 · prototype

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =(AccelerationStructureKHR const & rhs)
```

Явное объявление · строки 4944–4944

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947336"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4947 · prototype

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(AccelerationStructureKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947338)

<a id="sym-1947337"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4948 · prototype

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =(AccelerationStructureKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947339)

<a id="sym-1947338"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4950 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(AccelerationStructureKHR && rhs)
```

AST · строки 4950–4953

```
4951 Инициализирует — : m_accelerationStructureKHR( exchange( rhs.m_accelerationStructureKHR, {} ) )
4952 Пустое тело функции.
```

<a id="sym-1947339"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4955 · function

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =(AccelerationStructureKHR && rhs)
```

Границы Ctags · строки 4955–4959

```
4957 Записывает в m_accelerationStructureKHR значение exchange( rhs.m_accelerationStructureKHR, {} )
4958 Возвращает *this
```

<a id="sym-1947340"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4962 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(std::nullptr_t)
```

AST · строки 4962–4962

```
4962 Пустое тело функции.
```

<a id="sym-1947341"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4964 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(VkAccelerationStructureKHR accelerationStructureKHR)
```

Границы Ctags · строки 4964–4967

```
4966 Пустое тело функции.
```

<a id="sym-1947342"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4970 · function

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =(VkAccelerationStructureKHR accelerationStructureKHR)
```

Границы Ctags · строки 4970–4974

```
4972 Записывает в m_accelerationStructureKHR значение accelerationStructureKHR
4973 Возвращает *this
```

<a id="sym-1947343"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4977 · function

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator =(std::nullptr_t)
```

Границы Ctags · строки 4977–4981

```
4979 Записывает в m_accelerationStructureKHR значение {}
4980 Возвращает *this
```

<a id="sym-1947344"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator VkAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4983 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator VkAccelerationStructureKHR() const
```

Границы Ctags · строки 4983–4986

```
4985 Возвращает m_accelerationStructureKHR
```

<a id="sym-1947345"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4988 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator bool() const
```

Результат определяет оператор != для левого операнда m_accelerationStructureKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4988–4991

```
4990 Возвращает m_accelerationStructureKHR != VK_NULL_HANDLE
```

<a id="sym-1947346"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 4993 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureKHR::operator !() const
```

Результат определяет оператор == для левого операнда m_accelerationStructureKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 4993–4996

```
4995 Возвращает m_accelerationStructureKHR == VK_NULL_HANDLE
```

<a id="sym-1947347"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5039 · function

```
VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT()
```

Границы Ctags · строки 5039–5039

```
5039 Пустое тело функции.
```

<a id="sym-1947348"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5041 · prototype

```
VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT(MicromapEXT const & rhs)
```

Явное объявление · строки 5041–5041

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947349"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5042 · prototype

```
MicromapEXT & VULKAN_HPP_NAMESPACE::MicromapEXT::operator =(MicromapEXT const & rhs)
```

Явное объявление · строки 5042–5042

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947350"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5045 · prototype

```
VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT(MicromapEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947352)

<a id="sym-1947351"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5046 · prototype

```
MicromapEXT & VULKAN_HPP_NAMESPACE::MicromapEXT::operator =(MicromapEXT && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947353)

<a id="sym-1947352"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5048 · function

```
VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT(MicromapEXT && rhs)
```

AST · строки 5048–5048

```
5048 Инициализирует — : m_micromapEXT( exchange( rhs.m_micromapEXT, {} ) )
5048 Пустое тело функции.
```

<a id="sym-1947353"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5050 · function

```
MicromapEXT & VULKAN_HPP_NAMESPACE::MicromapEXT::operator =(MicromapEXT && rhs)
```

Границы Ctags · строки 5050–5054

```
5052 Записывает в m_micromapEXT значение exchange( rhs.m_micromapEXT, {} )
5053 Возвращает *this
```

<a id="sym-1947354"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5057 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT(std::nullptr_t)
```

AST · строки 5057–5057

```
5057 Пустое тело функции.
```

<a id="sym-1947355"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5059 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::MicromapEXT::MicromapEXT(VkMicromapEXT micromapEXT)
```

Границы Ctags · строки 5059–5059

```
5059 Пустое тело функции.
```

<a id="sym-1947356"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5062 · function

```
MicromapEXT & VULKAN_HPP_NAMESPACE::MicromapEXT::operator =(VkMicromapEXT micromapEXT)
```

Границы Ctags · строки 5062–5066

```
5064 Записывает в m_micromapEXT значение micromapEXT
5065 Возвращает *this
```

<a id="sym-1947357"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5069 · function

```
MicromapEXT & VULKAN_HPP_NAMESPACE::MicromapEXT::operator =(std::nullptr_t)
```

Границы Ctags · строки 5069–5073

```
5071 Записывает в m_micromapEXT значение {}
5072 Возвращает *this
```

<a id="sym-1947358"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator VkMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5075 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::MicromapEXT::operator VkMicromapEXT() const
```

Границы Ctags · строки 5075–5078

```
5077 Возвращает m_micromapEXT
```

<a id="sym-1947359"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5080 · function

```
VULKAN_HPP_NAMESPACE::MicromapEXT::operator bool() const
```

Результат определяет оператор != для левого операнда m_micromapEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 5080–5083

```
5082 Возвращает m_micromapEXT != VK_NULL_HANDLE
```

<a id="sym-1947360"></a>

## VULKAN_HPP_NAMESPACE::MicromapEXT::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5085 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapEXT::operator !() const
```

Результат определяет оператор == для левого операнда m_micromapEXT и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 5085–5088

```
5087 Возвращает m_micromapEXT == VK_NULL_HANDLE
```

<a id="sym-1947361"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5125 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer()
```

Границы Ctags · строки 5125–5125

```
5125 Пустое тело функции.
```

<a id="sym-1947362"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5127 · prototype

```
VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer(CommandBuffer const & rhs)
```

Явное объявление · строки 5127–5127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947363"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5128 · prototype

```
CommandBuffer & VULKAN_HPP_NAMESPACE::CommandBuffer::operator =(CommandBuffer const & rhs)
```

Явное объявление · строки 5128–5128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947364"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5131 · prototype

```
VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer(CommandBuffer && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947366)

<a id="sym-1947365"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5132 · prototype

```
CommandBuffer & VULKAN_HPP_NAMESPACE::CommandBuffer::operator =(CommandBuffer && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947367)

<a id="sym-1947366"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5134 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer(CommandBuffer && rhs)
```

AST · строки 5134–5134

```
5134 Инициализирует — : m_commandBuffer( exchange( rhs.m_commandBuffer, {} ) )
5134 Пустое тело функции.
```

<a id="sym-1947367"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5136 · function

```
CommandBuffer & VULKAN_HPP_NAMESPACE::CommandBuffer::operator =(CommandBuffer && rhs)
```

Границы Ctags · строки 5136–5140

```
5138 Записывает в m_commandBuffer значение exchange( rhs.m_commandBuffer, {} )
5139 Возвращает *this
```

<a id="sym-1947368"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5143 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer(std::nullptr_t)
```

AST · строки 5143–5143

```
5143 Пустое тело функции.
```

<a id="sym-1947369"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5145 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer::CommandBuffer(VkCommandBuffer commandBuffer)
```

AST · строки 5145–5145

```
5145 Инициализирует — : m_commandBuffer( commandBuffer )
5145 Пустое тело функции.
```

<a id="sym-1947370"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5147 · function

```
CommandBuffer & VULKAN_HPP_NAMESPACE::CommandBuffer::operator =(VkCommandBuffer commandBuffer)
```

Границы Ctags · строки 5147–5151

```
5149 Записывает в m_commandBuffer значение commandBuffer
5150 Возвращает *this
```

<a id="sym-1947371"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5153 · function

```
CommandBuffer & VULKAN_HPP_NAMESPACE::CommandBuffer::operator =(std::nullptr_t)
```

Границы Ctags · строки 5153–5157

```
5155 Записывает в m_commandBuffer значение {}
5156 Возвращает *this
```

<a id="sym-1947372"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::begin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5163 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::CommandBuffer::begin(const CommandBufferBeginInfo * pBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkBeginCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBeginCommandBuffer.html
```

<a id="sym-1947373"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::begin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5168 · prototype

```
VULKAN_HPP_NODISCARD_WHEN_NO_EXCEPTIONS typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::CommandBuffer::begin(const CommandBufferBeginInfo & beginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkBeginCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBeginCommandBuffer.html
```

<a id="sym-1947374"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5175 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::CommandBuffer::end(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkEndCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkEndCommandBuffer.html
```

<a id="sym-1947375"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5179 · prototype

```
VULKAN_HPP_NODISCARD_WHEN_NO_EXCEPTIONS typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::CommandBuffer::end(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkEndCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkEndCommandBuffer.html
```

<a id="sym-1947376"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5185 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::CommandBuffer::reset(CommandBufferResetFlags flags,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkResetCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkResetCommandBuffer.html
```

<a id="sym-1947377"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5195 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer(Buffer srcBuffer,Buffer dstBuffer,uint32_t regionCount,const BufferCopy * pRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer.html
```

<a id="sym-1947378"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5203 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer(Buffer srcBuffer,Buffer dstBuffer,ArrayProxy<const BufferCopy> const & regions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer.html
```

<a id="sym-1947379"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5211 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage(Image srcImage,ImageLayout srcImageLayout,Image dstImage,ImageLayout dstImageLayout,uint32_t regionCount,const ImageCopy * pRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage.html
```

<a id="sym-1947380"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5221 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage(Image srcImage,ImageLayout srcImageLayout,Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageCopy> const & regions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage.html
```

<a id="sym-1947381"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5231 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage(Buffer srcBuffer,Image dstImage,ImageLayout dstImageLayout,uint32_t regionCount,const BufferImageCopy * pRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage.html
```

<a id="sym-1947382"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5240 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage(Buffer srcBuffer,Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const BufferImageCopy> const & regions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage.html
```

<a id="sym-1947383"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5249 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer(Image srcImage,ImageLayout srcImageLayout,Buffer dstBuffer,uint32_t regionCount,const BufferImageCopy * pRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer.html
```

<a id="sym-1947384"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5258 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer(Image srcImage,ImageLayout srcImageLayout,Buffer dstBuffer,ArrayProxy<const BufferImageCopy> const & regions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer.html
```

<a id="sym-1947385"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::updateBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5267 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::updateBuffer(Buffer dstBuffer,DeviceSize dstOffset,DeviceSize dataSize,const void * pData,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdUpdateBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdUpdateBuffer.html
```

<a id="sym-1947386"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::updateBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5277 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::updateBuffer(Buffer dstBuffer,DeviceSize dstOffset,ArrayProxy<const DataType> const & data,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947387"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::fillBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5285 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::fillBuffer(Buffer dstBuffer,DeviceSize dstOffset,DeviceSize size,uint32_t data,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdFillBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdFillBuffer.html
```

<a id="sym-1947388"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5290 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier(PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,DependencyFlags dependencyFlags,uint32_t memoryBarrierCount,const MemoryBarrier * pMemoryBarriers,uint32_t bufferMemoryBarrierCount,const BufferMemoryBarrier * pBufferMemoryBarriers,uint32_t imageMemoryBarrierCount,const ImageMemoryBarrier * pImageMemoryBarriers,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier.html
```

<a id="sym-1947389"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5303 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier(PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,DependencyFlags dependencyFlags,ArrayProxy<const MemoryBarrier> const & memoryBarriers,ArrayProxy<const BufferMemoryBarrier> const & bufferMemoryBarriers,ArrayProxy<const ImageMemoryBarrier> const & imageMemoryBarriers,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier.html
```

<a id="sym-1947390"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5314 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginQuery(QueryPool queryPool,uint32_t query,QueryControlFlags flags,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginQuery, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginQuery.html
```

<a id="sym-1947391"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5321 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endQuery(QueryPool queryPool,uint32_t query,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndQuery, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndQuery.html
```

<a id="sym-1947392"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resetQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5325 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resetQueryPool(QueryPool queryPool,uint32_t firstQuery,uint32_t queryCount,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResetQueryPool, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResetQueryPool.html
```

<a id="sym-1947393"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5332 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeTimestamp(PipelineStageFlagBits pipelineStage,QueryPool queryPool,uint32_t query,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteTimestamp, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteTimestamp.html
```

<a id="sym-1947394"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyQueryPoolResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5339 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyQueryPoolResults(QueryPool queryPool,uint32_t firstQuery,uint32_t queryCount,Buffer dstBuffer,DeviceSize dstOffset,DeviceSize stride,QueryResultFlags flags,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyQueryPoolResults, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyQueryPoolResults.html
```

<a id="sym-1947395"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::executeCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5350 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::executeCommands(uint32_t commandBufferCount,const CommandBuffer * pCommandBuffers,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdExecuteCommands, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdExecuteCommands.html
```

<a id="sym-1947396"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::executeCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5356 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::executeCommands(ArrayProxy<const CommandBuffer> const & commandBuffers,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdExecuteCommands, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdExecuteCommands.html
```

<a id="sym-1947397"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5362 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindPipeline(PipelineBindPoint pipelineBindPoint,Pipeline pipeline,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindPipeline, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindPipeline.html
```

<a id="sym-1947398"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5368 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t firstSet,uint32_t descriptorSetCount,const DescriptorSet * pDescriptorSets,uint32_t dynamicOffsetCount,const uint32_t * pDynamicOffsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets.html
```

<a id="sym-1947399"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5379 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t firstSet,ArrayProxy<const DescriptorSet> const & descriptorSets,ArrayProxy<const uint32_t> const & dynamicOffsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets.html
```

<a id="sym-1947400"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::clearColorImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5389 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::clearColorImage(Image image,ImageLayout imageLayout,const ClearColorValue * pColor,uint32_t rangeCount,const ImageSubresourceRange * pRanges,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearColorImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearColorImage.html
```

<a id="sym-1947401"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::clearColorImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5398 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::clearColorImage(Image image,ImageLayout imageLayout,const ClearColorValue & color,ArrayProxy<const ImageSubresourceRange> const & ranges,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearColorImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearColorImage.html
```

<a id="sym-1947402"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5407 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatch(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatch, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatch.html
```

<a id="sym-1947403"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5414 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchIndirect(Buffer buffer,DeviceSize offset,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchIndirect, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchIndirect.html
```

<a id="sym-1947404"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5418 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent(Event event,PipelineStageFlags stageMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetEvent, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetEvent.html
```

<a id="sym-1947405"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resetEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5422 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resetEvent(Event event,PipelineStageFlags stageMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResetEvent, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResetEvent.html
```

<a id="sym-1947406"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5426 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents(uint32_t eventCount,const Event * pEvents,PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,uint32_t memoryBarrierCount,const MemoryBarrier * pMemoryBarriers,uint32_t bufferMemoryBarrierCount,const BufferMemoryBarrier * pBufferMemoryBarriers,uint32_t imageMemoryBarrierCount,const ImageMemoryBarrier * pImageMemoryBarriers,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents.html
```

<a id="sym-1947407"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5440 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents(ArrayProxy<const Event> const & events,PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,ArrayProxy<const MemoryBarrier> const & memoryBarriers,ArrayProxy<const BufferMemoryBarrier> const & bufferMemoryBarriers,ArrayProxy<const ImageMemoryBarrier> const & imageMemoryBarriers,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents.html
```

<a id="sym-1947408"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5451 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants(PipelineLayout layout,ShaderStageFlags stageFlags,uint32_t offset,uint32_t size,const void * pValues,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants.html
```

<a id="sym-1947409"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5462 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants(PipelineLayout layout,ShaderStageFlags stageFlags,uint32_t offset,ArrayProxy<const ValuesType> const & values,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947410"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5471 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewport(uint32_t firstViewport,uint32_t viewportCount,const Viewport * pViewports,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewport, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewport.html
```

<a id="sym-1947411"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5478 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewport(uint32_t firstViewport,ArrayProxy<const Viewport> const & viewports,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewport, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewport.html
```

<a id="sym-1947412"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setScissor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5485 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setScissor(uint32_t firstScissor,uint32_t scissorCount,const Rect2D * pScissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissor, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissor.html
```

<a id="sym-1947413"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setScissor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5492 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setScissor(uint32_t firstScissor,ArrayProxy<const Rect2D> const & scissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissor, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissor.html
```

<a id="sym-1947414"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLineWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5499 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLineWidth(float lineWidth,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineWidth, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineWidth.html
```

<a id="sym-1947415"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBias

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5503 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBias(float depthBiasConstantFactor,float depthBiasClamp,float depthBiasSlopeFactor,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBias, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBias.html
```

<a id="sym-1947416"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setBlendConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5510 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setBlendConstants(const float blendConstants[4],Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetBlendConstants, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetBlendConstants.html
```

<a id="sym-1947417"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5514 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBounds(float minDepthBounds,float maxDepthBounds,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBounds, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBounds.html
```

<a id="sym-1947418"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilCompareMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5518 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilCompareMask(StencilFaceFlags faceMask,uint32_t compareMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilCompareMask, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilCompareMask.html
```

<a id="sym-1947419"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5524 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilWriteMask(StencilFaceFlags faceMask,uint32_t writeMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilWriteMask, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilWriteMask.html
```

<a id="sym-1947420"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5530 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilReference(StencilFaceFlags faceMask,uint32_t reference,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilReference, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilReference.html
```

<a id="sym-1947421"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5536 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindIndexBuffer(Buffer buffer,DeviceSize offset,IndexType indexType,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindIndexBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindIndexBuffer.html
```

<a id="sym-1947422"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5543 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers(uint32_t firstBinding,uint32_t bindingCount,const Buffer * pBuffers,const DeviceSize * pOffsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers.html
```

<a id="sym-1947423"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5551 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers(uint32_t firstBinding,ArrayProxy<const Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers.html
```

<a id="sym-1947424"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::draw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5559 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::draw(uint32_t vertexCount,uint32_t instanceCount,uint32_t firstVertex,uint32_t firstInstance,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDraw, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDraw.html
```

<a id="sym-1947425"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexed

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5567 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexed(uint32_t indexCount,uint32_t instanceCount,uint32_t firstIndex,int32_t vertexOffset,uint32_t firstInstance,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndexed, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndexed.html
```

<a id="sym-1947426"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5576 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirect(Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirect, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirect.html
```

<a id="sym-1947427"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5581 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirect(Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndexedIndirect, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndexedIndirect.html
```

<a id="sym-1947428"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5589 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage(Image srcImage,ImageLayout srcImageLayout,Image dstImage,ImageLayout dstImageLayout,uint32_t regionCount,const ImageBlit * pRegions,Filter filter,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage.html
```

<a id="sym-1947429"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5600 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage(Image srcImage,ImageLayout srcImageLayout,Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageBlit> const & regions,Filter filter,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage.html
```

<a id="sym-1947430"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::clearDepthStencilImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5611 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::clearDepthStencilImage(Image image,ImageLayout imageLayout,const ClearDepthStencilValue * pDepthStencil,uint32_t rangeCount,const ImageSubresourceRange * pRanges,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearDepthStencilImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearDepthStencilImage.html
```

<a id="sym-1947431"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::clearDepthStencilImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5620 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::clearDepthStencilImage(Image image,ImageLayout imageLayout,const ClearDepthStencilValue & depthStencil,ArrayProxy<const ImageSubresourceRange> const & ranges,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearDepthStencilImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearDepthStencilImage.html
```

<a id="sym-1947432"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::clearAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5629 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::clearAttachments(uint32_t attachmentCount,const ClearAttachment * pAttachments,uint32_t rectCount,const ClearRect * pRects,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearAttachments, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearAttachments.html
```

<a id="sym-1947433"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::clearAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5637 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::clearAttachments(ArrayProxy<const ClearAttachment> const & attachments,ArrayProxy<const ClearRect> const & rects,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearAttachments, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearAttachments.html
```

<a id="sym-1947434"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5644 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage(Image srcImage,ImageLayout srcImageLayout,Image dstImage,ImageLayout dstImageLayout,uint32_t regionCount,const ImageResolve * pRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage.html
```

<a id="sym-1947435"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5654 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage(Image srcImage,ImageLayout srcImageLayout,Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageResolve> const & regions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage.html
```

<a id="sym-1947436"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5664 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass(const RenderPassBeginInfo * pRenderPassBegin,SubpassContents contents,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass.html
```

<a id="sym-1947437"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5670 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass(const RenderPassBeginInfo & renderPassBegin,SubpassContents contents,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass.html
```

<a id="sym-1947438"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5677 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass(SubpassContents contents,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass.html
```

<a id="sym-1947439"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5681 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass.html
```

<a id="sym-1947440"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5687 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDeviceMask(uint32_t deviceMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDeviceMask, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDeviceMask.html
```

<a id="sym-1947441"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5691 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchBase(uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchBase, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchBase.html
```

<a id="sym-1947442"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5703 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectCount(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectCount.html
```

<a id="sym-1947443"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5715 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirectCount(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947444"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5725 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2(const RenderPassBeginInfo * pRenderPassBegin,const SubpassBeginInfo * pSubpassBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass2.html
```

<a id="sym-1947445"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5731 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2(const RenderPassBeginInfo & renderPassBegin,const SubpassBeginInfo & subpassBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass2.html
```

<a id="sym-1947446"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5738 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2(const SubpassBeginInfo * pSubpassBeginInfo,const SubpassEndInfo * pSubpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass2.html
```

<a id="sym-1947447"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5744 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2(const SubpassBeginInfo & subpassBeginInfo,const SubpassEndInfo & subpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass2.html
```

<a id="sym-1947448"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5751 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2(const SubpassEndInfo * pSubpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass2.html
```

<a id="sym-1947449"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5755 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2(const SubpassEndInfo & subpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass2.html
```

<a id="sym-1947450"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5762 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2(const DependencyInfo * pDependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier2.html
```

<a id="sym-1947451"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5766 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2(const DependencyInfo & dependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier2.html
```

<a id="sym-1947452"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeTimestamp2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5771 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeTimestamp2(PipelineStageFlags2 stage,QueryPool queryPool,uint32_t query,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteTimestamp2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteTimestamp2.html
```

<a id="sym-1947453"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5778 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2(const CopyBufferInfo2 * pCopyBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer2.html
```

<a id="sym-1947454"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5782 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2(const CopyBufferInfo2 & copyBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer2.html
```

<a id="sym-1947455"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5787 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2(const CopyImageInfo2 * pCopyImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage2.html
```

<a id="sym-1947456"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5791 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2(const CopyImageInfo2 & copyImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage2.html
```

<a id="sym-1947457"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5796 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2(const CopyBufferToImageInfo2 * pCopyBufferToImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage2.html
```

<a id="sym-1947458"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5801 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2(const CopyBufferToImageInfo2 & copyBufferToImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage2.html
```

<a id="sym-1947459"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5807 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2(const CopyImageToBufferInfo2 * pCopyImageToBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer2.html
```

<a id="sym-1947460"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5812 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2(const CopyImageToBufferInfo2 & copyImageToBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer2.html
```

<a id="sym-1947461"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5819 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2(Event event,const DependencyInfo * pDependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947462"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5823 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2(Event event,const DependencyInfo & dependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetEvent2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetEvent2.html
```

<a id="sym-1947463"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resetEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5828 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resetEvent2(Event event,PipelineStageFlags2 stageMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResetEvent2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResetEvent2.html
```

<a id="sym-1947464"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5832 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2(uint32_t eventCount,const Event * pEvents,const DependencyInfo * pDependencyInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents2.html
```

<a id="sym-1947465"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5839 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2(ArrayProxy<const Event> const & events,ArrayProxy<const DependencyInfo> const & dependencyInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents2.html
```

<a id="sym-1947466"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5846 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2(const BlitImageInfo2 * pBlitImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage2.html
```

<a id="sym-1947467"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5850 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2(const BlitImageInfo2 & blitImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage2.html
```

<a id="sym-1947468"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5855 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2(const ResolveImageInfo2 * pResolveImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage2.html
```

<a id="sym-1947469"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5859 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2(const ResolveImageInfo2 & resolveImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage2.html
```

<a id="sym-1947470"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5864 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRendering(const RenderingInfo * pRenderingInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRendering, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRendering.html
```

<a id="sym-1947471"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5868 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRendering(const RenderingInfo & renderingInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRendering, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRendering.html
```

<a id="sym-1947472"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5873 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering.html
```

<a id="sym-1947473"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCullMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5877 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCullMode(CullModeFlags cullMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCullMode, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCullMode.html
```

<a id="sym-1947474"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5881 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setFrontFace(FrontFace frontFace,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetFrontFace, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetFrontFace.html
```

<a id="sym-1947475"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveTopology

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5885 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveTopology(PrimitiveTopology primitiveTopology,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPrimitiveTopology, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPrimitiveTopology.html
```

<a id="sym-1947476"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5889 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCount(uint32_t viewportCount,const Viewport * pViewports,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWithCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWithCount.html
```

<a id="sym-1947477"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5895 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCount(ArrayProxy<const Viewport> const & viewports,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWithCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWithCount.html
```

<a id="sym-1947478"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5901 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCount(uint32_t scissorCount,const Rect2D * pScissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissorWithCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissorWithCount.html
```

<a id="sym-1947479"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5907 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCount(ArrayProxy<const Rect2D> const & scissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissorWithCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissorWithCount.html
```

<a id="sym-1947480"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5913 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2(uint32_t firstBinding,uint32_t bindingCount,const Buffer * pBuffers,const DeviceSize * pOffsets,const DeviceSize * pSizes,const DeviceSize * pStrides,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers2.html
```

<a id="sym-1947481"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5923 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2(uint32_t firstBinding,ArrayProxy<const Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),ArrayProxy<const DeviceSize> const & strides VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers2.html
```

<a id="sym-1947482"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5933 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthTestEnable(Bool32 depthTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthTestEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthTestEnable.html
```

<a id="sym-1947483"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5937 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthWriteEnable(Bool32 depthWriteEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthWriteEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthWriteEnable.html
```

<a id="sym-1947484"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5941 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthCompareOp(CompareOp depthCompareOp,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthCompareOp, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthCompareOp.html
```

<a id="sym-1947485"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBoundsTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5947 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBoundsTestEnable(Bool32 depthBoundsTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947486"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5951 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilTestEnable(Bool32 stencilTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilTestEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilTestEnable.html
```

<a id="sym-1947487"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5955 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilOp(StencilFaceFlags faceMask,StencilOp failOp,StencilOp passOp,StencilOp depthFailOp,CompareOp compareOp,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilOp, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilOp.html
```

<a id="sym-1947488"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizerDiscardEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5966 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizerDiscardEnable(Bool32 rasterizerDiscardEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947489"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBiasEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5970 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBiasEnable(Bool32 depthBiasEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBiasEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBiasEnable.html
```

<a id="sym-1947490"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveRestartEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5976 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveRestartEnable(Bool32 primitiveRestartEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947491"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5982 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t set,uint32_t descriptorWriteCount,const WriteDescriptorSet * pDescriptorWrites,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet.html
```

<a id="sym-1947492"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 5991 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t set,ArrayProxy<const WriteDescriptorSet> const & descriptorWrites,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet.html
```

<a id="sym-1947493"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6002 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate(DescriptorUpdateTemplate descriptorUpdateTemplate,PipelineLayout layout,uint32_t set,const void * pData,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947494"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6013 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate(DescriptorUpdateTemplate descriptorUpdateTemplate,PipelineLayout layout,uint32_t set,DataType const & data,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947495"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6022 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2(const BindDescriptorSetsInfo * pBindDescriptorSetsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets2.html
```

<a id="sym-1947496"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6027 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2(const BindDescriptorSetsInfo & bindDescriptorSetsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets2.html
```

<a id="sym-1947497"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6033 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2(const PushConstantsInfo * pPushConstantsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants2.html
```

<a id="sym-1947498"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6037 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2(const PushConstantsInfo & pushConstantsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants2.html
```

<a id="sym-1947499"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6042 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2(const PushDescriptorSetInfo * pPushDescriptorSetInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet2.html
```

<a id="sym-1947500"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6047 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2(const PushDescriptorSetInfo & pushDescriptorSetInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet2.html
```

<a id="sym-1947501"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6055 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2(const PushDescriptorSetWithTemplateInfo * pPushDescriptorSetWithTemplateInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947502"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6062 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2(const PushDescriptorSetWithTemplateInfo & pushDescriptorSetWithTemplateInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947503"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStipple

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6068 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStipple(uint32_t lineStippleFactor,uint16_t lineStipplePattern,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStipple, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStipple.html
```

<a id="sym-1947504"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindIndexBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6074 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindIndexBuffer2(Buffer buffer,DeviceSize offset,DeviceSize size,IndexType indexType,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindIndexBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindIndexBuffer2.html
```

<a id="sym-1947505"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6081 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations(const RenderingAttachmentLocationInfo * pLocationInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947506"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6088 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations(const RenderingAttachmentLocationInfo & locationInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947507"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6096 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices(const RenderingInputAttachmentIndexInfo * pInputAttachmentIndexInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947508"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6103 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices(const RenderingInputAttachmentIndexInfo & inputAttachmentIndexInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947509"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerBeginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6111 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerBeginEXT(const DebugMarkerMarkerInfoEXT * pMarkerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerBeginEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerBeginEXT.html
```

<a id="sym-1947510"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerBeginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6116 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerBeginEXT(const DebugMarkerMarkerInfoEXT & markerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerBeginEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerBeginEXT.html
```

<a id="sym-1947511"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerEndEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6122 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerEndEXT(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerEndEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerEndEXT.html
```

<a id="sym-1947512"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerInsertEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6126 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerInsertEXT(const DebugMarkerMarkerInfoEXT * pMarkerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerInsertEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerInsertEXT.html
```

<a id="sym-1947513"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerInsertEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6131 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::debugMarkerInsertEXT(const DebugMarkerMarkerInfoEXT & markerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerInsertEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerInsertEXT.html
```

<a id="sym-1947514"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6139 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginVideoCodingKHR(const VideoBeginCodingInfoKHR * pBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginVideoCodingKHR.html
```

<a id="sym-1947515"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6144 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginVideoCodingKHR(const VideoBeginCodingInfoKHR & beginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginVideoCodingKHR.html
```

<a id="sym-1947516"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6150 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endVideoCodingKHR(const VideoEndCodingInfoKHR * pEndCodingInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndVideoCodingKHR.html
```

<a id="sym-1947517"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6155 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endVideoCodingKHR(const VideoEndCodingInfoKHR & endCodingInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndVideoCodingKHR.html
```

<a id="sym-1947518"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::controlVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6161 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::controlVideoCodingKHR(const VideoCodingControlInfoKHR * pCodingControlInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdControlVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdControlVideoCodingKHR.html
```

<a id="sym-1947519"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::controlVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6166 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::controlVideoCodingKHR(const VideoCodingControlInfoKHR & codingControlInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdControlVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdControlVideoCodingKHR.html
```

<a id="sym-1947520"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6174 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decodeVideoKHR(const VideoDecodeInfoKHR * pDecodeInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecodeVideoKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecodeVideoKHR.html
```

<a id="sym-1947521"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6178 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decodeVideoKHR(const VideoDecodeInfoKHR & decodeInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecodeVideoKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecodeVideoKHR.html
```

<a id="sym-1947522"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6187 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT(uint32_t firstBinding,uint32_t bindingCount,const Buffer * pBuffers,const DeviceSize * pOffsets,const DeviceSize * pSizes,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947523"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6198 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT(uint32_t firstBinding,ArrayProxy<const Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947524"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6209 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT(uint32_t firstCounterBuffer,uint32_t counterBufferCount,const Buffer * pCounterBuffers,const DeviceSize * pCounterBufferOffsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947525"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6219 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT(uint32_t firstCounterBuffer,ArrayProxy<const Buffer> const & counterBuffers,ArrayProxy<const DeviceSize> const & counterBufferOffsets VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947526"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6228 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endTransformFeedbackEXT(uint32_t firstCounterBuffer,uint32_t counterBufferCount,const Buffer * pCounterBuffers,const DeviceSize * pCounterBufferOffsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndTransformFeedbackEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndTransformFeedbackEXT.html
```

<a id="sym-1947527"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6237 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endTransformFeedbackEXT(uint32_t firstCounterBuffer,ArrayProxy<const Buffer> const & counterBuffers,ArrayProxy<const DeviceSize> const & counterBufferOffsets VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndTransformFeedbackEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndTransformFeedbackEXT.html
```

<a id="sym-1947528"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6245 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginQueryIndexedEXT(QueryPool queryPool,uint32_t query,QueryControlFlags flags,uint32_t index,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginQueryIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginQueryIndexedEXT.html
```

<a id="sym-1947529"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6253 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endQueryIndexedEXT(QueryPool queryPool,uint32_t query,uint32_t index,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndQueryIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndQueryIndexedEXT.html
```

<a id="sym-1947530"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectByteCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6262 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectByteCountEXT(uint32_t instanceCount,uint32_t firstInstance,Buffer counterBuffer,DeviceSize counterBufferOffset,uint32_t counterOffset,uint32_t vertexStride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947531"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::cuLaunchKernelNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6274 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::cuLaunchKernelNVX(const CuLaunchInfoNVX * pLaunchInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCuLaunchKernelNVX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCuLaunchKernelNVX.html
```

<a id="sym-1947532"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::cuLaunchKernelNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6278 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::cuLaunchKernelNVX(const CuLaunchInfoNVX & launchInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCuLaunchKernelNVX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCuLaunchKernelNVX.html
```

<a id="sym-1947533"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6285 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectCountAMD(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectCountAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectCountAMD.html
```

<a id="sym-1947534"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6297 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirectCountAMD(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947535"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6309 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderingKHR(const RenderingInfo * pRenderingInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderingKHR.html
```

<a id="sym-1947536"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6313 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderingKHR(const RenderingInfo & renderingInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderingKHR.html
```

<a id="sym-1947537"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6318 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderingKHR(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderingKHR.html
```

<a id="sym-1947538"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDeviceMaskKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6324 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDeviceMaskKHR(uint32_t deviceMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDeviceMaskKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDeviceMaskKHR.html
```

<a id="sym-1947539"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchBaseKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6328 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchBaseKHR(uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchBaseKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchBaseKHR.html
```

<a id="sym-1947540"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6340 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetKHR(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t set,uint32_t descriptorWriteCount,const WriteDescriptorSet * pDescriptorWrites,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetKHR.html
```

<a id="sym-1947541"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6349 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetKHR(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t set,ArrayProxy<const WriteDescriptorSet> const & descriptorWrites,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetKHR.html
```

<a id="sym-1947542"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6360 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR(DescriptorUpdateTemplate descriptorUpdateTemplate,PipelineLayout layout,uint32_t set,const void * pData,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947543"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6371 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR(DescriptorUpdateTemplate descriptorUpdateTemplate,PipelineLayout layout,uint32_t set,DataType const & data,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947544"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6384 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT(const ConditionalRenderingBeginInfoEXT * pConditionalRenderingBegin,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947545"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6391 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT(const ConditionalRenderingBeginInfoEXT & conditionalRenderingBegin,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947546"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6399 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endConditionalRenderingEXT(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947547"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6405 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWScalingNV(uint32_t firstViewport,uint32_t viewportCount,const ViewportWScalingNV * pViewportWScalings,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWScalingNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWScalingNV.html
```

<a id="sym-1947548"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6412 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWScalingNV(uint32_t firstViewport,ArrayProxy<const ViewportWScalingNV> const & viewportWScalings,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWScalingNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWScalingNV.html
```

<a id="sym-1947549"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6421 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleEXT(uint32_t firstDiscardRectangle,uint32_t discardRectangleCount,const Rect2D * pDiscardRectangles,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDiscardRectangleEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDiscardRectangleEXT.html
```

<a id="sym-1947550"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6428 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleEXT(uint32_t firstDiscardRectangle,ArrayProxy<const Rect2D> const & discardRectangles,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDiscardRectangleEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDiscardRectangleEXT.html
```

<a id="sym-1947551"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6437 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleEnableEXT(Bool32 discardRectangleEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947552"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6443 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDiscardRectangleModeEXT(DiscardRectangleModeEXT discardRectangleMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947553"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6450 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2KHR(const RenderPassBeginInfo * pRenderPassBegin,const SubpassBeginInfo * pSubpassBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass2KHR.html
```

<a id="sym-1947554"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6456 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginRenderPass2KHR(const RenderPassBeginInfo & renderPassBegin,const SubpassBeginInfo & subpassBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass2KHR.html
```

<a id="sym-1947555"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6463 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2KHR(const SubpassBeginInfo * pSubpassBeginInfo,const SubpassEndInfo * pSubpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass2KHR.html
```

<a id="sym-1947556"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6469 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::nextSubpass2KHR(const SubpassBeginInfo & subpassBeginInfo,const SubpassEndInfo & subpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass2KHR.html
```

<a id="sym-1947557"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6476 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2KHR(const SubpassEndInfo * pSubpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass2KHR.html
```

<a id="sym-1947558"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6480 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRenderPass2KHR(const SubpassEndInfo & subpassEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass2KHR.html
```

<a id="sym-1947559"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6488 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT(const DebugUtilsLabelEXT * pLabelInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginDebugUtilsLabelEXT.html
```

<a id="sym-1947560"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6494 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginDebugUtilsLabelEXT.html
```

<a id="sym-1947561"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6499 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endDebugUtilsLabelEXT(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndDebugUtilsLabelEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndDebugUtilsLabelEXT.html
```

<a id="sym-1947562"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6505 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT(const DebugUtilsLabelEXT * pLabelInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947563"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6512 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947564"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::initializeGraphScratchMemoryAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6523 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::initializeGraphScratchMemoryAMDX(Pipeline executionGraph,DeviceAddress scratch,DeviceSize scratchSize,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947565"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6530 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX * pCountInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchGraphAMDX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchGraphAMDX.html
```

<a id="sym-1947566"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6537 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX & countInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchGraphAMDX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchGraphAMDX.html
```

<a id="sym-1947567"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6547 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX * pCountInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947568"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6556 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX & countInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947569"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphIndirectCountAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6566 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchGraphIndirectCountAMDX(DeviceAddress scratch,DeviceSize scratchSize,DeviceAddress countInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947570"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindSamplerHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6576 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindSamplerHeapEXT(const BindHeapInfoEXT * pBindInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindSamplerHeapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindSamplerHeapEXT.html
```

<a id="sym-1947571"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindSamplerHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6580 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindSamplerHeapEXT(const BindHeapInfoEXT & bindInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindSamplerHeapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindSamplerHeapEXT.html
```

<a id="sym-1947572"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindResourceHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6585 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindResourceHeapEXT(const BindHeapInfoEXT * pBindInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindResourceHeapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindResourceHeapEXT.html
```

<a id="sym-1947573"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindResourceHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6589 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindResourceHeapEXT(const BindHeapInfoEXT & bindInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindResourceHeapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindResourceHeapEXT.html
```

<a id="sym-1947574"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6594 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDataEXT(const PushDataInfoEXT * pPushDataInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDataEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDataEXT.html
```

<a id="sym-1947575"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6598 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDataEXT(const PushDataInfoEXT & pushDataInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDataEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDataEXT.html
```

<a id="sym-1947576"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6605 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleLocationsEXT(const SampleLocationsInfoEXT * pSampleLocationsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleLocationsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleLocationsEXT.html
```

<a id="sym-1947577"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6610 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleLocationsEXT(const SampleLocationsInfoEXT & sampleLocationsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleLocationsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleLocationsEXT.html
```

<a id="sym-1947578"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6620 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR(uint32_t infoCount,const AccelerationStructureBuildGeometryInfoKHR * pInfos,const AccelerationStructureBuildRangeInfoKHR * const * ppBuildRangeInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947579"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6629 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR(ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const AccelerationStructureBuildRangeInfoKHR * const> const & pBuildRangeInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947580"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6638 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR(uint32_t infoCount,const AccelerationStructureBuildGeometryInfoKHR * pInfos,const DeviceAddress * pIndirectDeviceAddresses,const uint32_t * pIndirectStrides,const uint32_t * const * ppMaxPrimitiveCounts,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947581"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6649 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR(ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const DeviceAddress> const & indirectDeviceAddresses,ArrayProxy<const uint32_t> const & indirectStrides,ArrayProxy<const uint32_t * const> const & pMaxPrimitiveCounts,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947582"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6660 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR(const CopyAccelerationStructureInfoKHR * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947583"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6667 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR(const CopyAccelerationStructureInfoKHR & info,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947584"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6675 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR(const CopyAccelerationStructureToMemoryInfoKHR * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947585"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6682 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR(const CopyAccelerationStructureToMemoryInfoKHR & info,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947586"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6690 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR(const CopyMemoryToAccelerationStructureInfoKHR * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947587"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6697 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR(const CopyMemoryToAccelerationStructureInfoKHR & info,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947588"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6705 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR(uint32_t accelerationStructureCount,const AccelerationStructureKHR * pAccelerationStructures,QueryType queryType,QueryPool queryPool,uint32_t firstQuery,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947589"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6716 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR(ArrayProxy<const AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,QueryPool queryPool,uint32_t firstQuery,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947590"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6727 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysKHR(const StridedDeviceAddressRegionKHR * pRaygenShaderBindingTable,const StridedDeviceAddressRegionKHR * pMissShaderBindingTable,const StridedDeviceAddressRegionKHR * pHitShaderBindingTable,const StridedDeviceAddressRegionKHR * pCallableShaderBindingTable,uint32_t width,uint32_t height,uint32_t depth,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysKHR.html
```

<a id="sym-1947591"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6738 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysKHR(const StridedDeviceAddressRegionKHR & raygenShaderBindingTable,const StridedDeviceAddressRegionKHR & missShaderBindingTable,const StridedDeviceAddressRegionKHR & hitShaderBindingTable,const StridedDeviceAddressRegionKHR & callableShaderBindingTable,uint32_t width,uint32_t height,uint32_t depth,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysKHR.html
```

<a id="sym-1947592"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6750 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysIndirectKHR(const StridedDeviceAddressRegionKHR * pRaygenShaderBindingTable,const StridedDeviceAddressRegionKHR * pMissShaderBindingTable,const StridedDeviceAddressRegionKHR * pHitShaderBindingTable,const StridedDeviceAddressRegionKHR * pCallableShaderBindingTable,DeviceAddress indirectDeviceAddress,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysIndirectKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysIndirectKHR.html
```

<a id="sym-1947593"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6759 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysIndirectKHR(const StridedDeviceAddressRegionKHR & raygenShaderBindingTable,const StridedDeviceAddressRegionKHR & missShaderBindingTable,const StridedDeviceAddressRegionKHR & hitShaderBindingTable,const StridedDeviceAddressRegionKHR & callableShaderBindingTable,DeviceAddress indirectDeviceAddress,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysIndirectKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysIndirectKHR.html
```

<a id="sym-1947594"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRayTracingPipelineStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6771 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRayTracingPipelineStackSizeKHR(uint32_t pipelineStackSize,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947595"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindShadingRateImageNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6777 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindShadingRateImageNV(ImageView imageView,ImageLayout imageLayout,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindShadingRateImageNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindShadingRateImageNV.html
```

<a id="sym-1947596"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6785 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV(uint32_t firstViewport,uint32_t viewportCount,const ShadingRatePaletteNV * pShadingRatePalettes,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947597"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6794 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV(uint32_t firstViewport,ArrayProxy<const ShadingRatePaletteNV> const & shadingRatePalettes,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947598"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6801 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV(CoarseSampleOrderTypeNV sampleOrderType,uint32_t customSampleOrderCount,const CoarseSampleOrderCustomNV * pCustomSampleOrders,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoarseSampleOrderNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoarseSampleOrderNV.html
```

<a id="sym-1947599"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6808 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV(CoarseSampleOrderTypeNV sampleOrderType,ArrayProxy<const CoarseSampleOrderCustomNV> const & customSampleOrders,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoarseSampleOrderNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoarseSampleOrderNV.html
```

<a id="sym-1947600"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6819 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructureNV(const AccelerationStructureInfoNV * pInfo,Buffer instanceData,DeviceSize instanceOffset,Bool32 update,AccelerationStructureNV dst,AccelerationStructureNV src,Buffer scratch,DeviceSize scratchOffset,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947601"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6833 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildAccelerationStructureNV(const AccelerationStructureInfoNV & info,Buffer instanceData,DeviceSize instanceOffset,Bool32 update,AccelerationStructureNV dst,AccelerationStructureNV src,Buffer scratch,DeviceSize scratchOffset,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947602"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6848 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyAccelerationStructureNV(AccelerationStructureNV dst,AccelerationStructureNV src,CopyAccelerationStructureModeKHR mode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947603"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6855 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysNV(Buffer raygenShaderBindingTableBuffer,DeviceSize raygenShaderBindingOffset,Buffer missShaderBindingTableBuffer,DeviceSize missShaderBindingOffset,DeviceSize missShaderBindingStride,Buffer hitShaderBindingTableBuffer,DeviceSize hitShaderBindingOffset,DeviceSize hitShaderBindingStride,Buffer callableShaderBindingTableBuffer,DeviceSize callableShaderBindingOffset,DeviceSize callableShaderBindingStride,uint32_t width,uint32_t height,uint32_t depth,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysNV.html
```

<a id="sym-1947604"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6875 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV(uint32_t accelerationStructureCount,const AccelerationStructureNV * pAccelerationStructures,QueryType queryType,QueryPool queryPool,uint32_t firstQuery,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947605"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6886 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV(ArrayProxy<const AccelerationStructureNV> const & accelerationStructures,QueryType queryType,QueryPool queryPool,uint32_t firstQuery,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947606"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6897 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndirectCountKHR(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectCountKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectCountKHR.html
```

<a id="sym-1947607"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6909 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawIndexedIndirectCountKHR(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947608"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeBufferMarkerAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6921 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeBufferMarkerAMD(PipelineStageFlagBits pipelineStage,Buffer dstBuffer,DeviceSize dstOffset,uint32_t marker,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteBufferMarkerAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteBufferMarkerAMD.html
```

<a id="sym-1947609"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeBufferMarker2AMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6929 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeBufferMarker2AMD(PipelineStageFlags2 stage,Buffer dstBuffer,DeviceSize dstOffset,uint32_t marker,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteBufferMarker2AMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteBufferMarker2AMD.html
```

<a id="sym-1947610"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6939 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksNV(uint32_t taskCount,uint32_t firstTask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksNV.html
```

<a id="sym-1947611"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6944 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectNV(Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksIndirectNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksIndirectNV.html
```

<a id="sym-1947612"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6954 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountNV(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947613"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6968 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV(uint32_t firstExclusiveScissor,uint32_t exclusiveScissorCount,const Bool32 * pExclusiveScissorEnables,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947614"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6977 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV(uint32_t firstExclusiveScissor,ArrayProxy<const Bool32> const & exclusiveScissorEnables,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947615"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6984 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorNV(uint32_t firstExclusiveScissor,uint32_t exclusiveScissorCount,const Rect2D * pExclusiveScissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetExclusiveScissorNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetExclusiveScissorNV.html
```

<a id="sym-1947616"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 6991 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setExclusiveScissorNV(uint32_t firstExclusiveScissor,ArrayProxy<const Rect2D> const & exclusiveScissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetExclusiveScissorNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetExclusiveScissorNV.html
```

<a id="sym-1947617"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCheckpointNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7000 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCheckpointNV(const void * pCheckpointMarker,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCheckpointNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCheckpointNV.html
```

<a id="sym-1947618"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCheckpointNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7006 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCheckpointNV(CheckpointMarkerType const & checkpointMarker,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947619"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7016 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL(const PerformanceMarkerInfoINTEL * pMarkerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947620"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7024 · prototype

```
VULKAN_HPP_NODISCARD_WHEN_NO_EXCEPTIONS typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL(const PerformanceMarkerInfoINTEL & markerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947621"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7031 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL(const PerformanceStreamMarkerInfoINTEL * pMarkerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947622"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7039 · prototype

```
VULKAN_HPP_NODISCARD_WHEN_NO_EXCEPTIONS typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL(const PerformanceStreamMarkerInfoINTEL & markerInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947623"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7046 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL(const PerformanceOverrideInfoINTEL * pOverrideInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947624"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7054 · prototype

```
VULKAN_HPP_NODISCARD_WHEN_NO_EXCEPTIONS typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL(const PerformanceOverrideInfoINTEL & overrideInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947625"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7063 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR(const Extent2D * pFragmentSize,const FragmentShadingRateCombinerOpKHR combinerOps[2],Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947626"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7071 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR(const Extent2D & fragmentSize,const FragmentShadingRateCombinerOpKHR combinerOps[2],Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947627"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7082 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR(const RenderingAttachmentLocationInfo * pLocationInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947628"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7089 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR(const RenderingAttachmentLocationInfo & locationInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947629"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7097 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR(const RenderingInputAttachmentIndexInfo * pInputAttachmentIndexInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947630"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7104 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR(const RenderingInputAttachmentIndexInfo & inputAttachmentIndexInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947631"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStippleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7112 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStippleEXT(uint32_t lineStippleFactor,uint16_t lineStipplePattern,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStippleEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStippleEXT.html
```

<a id="sym-1947632"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCullModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7120 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCullModeEXT(CullModeFlags cullMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCullModeEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCullModeEXT.html
```

<a id="sym-1947633"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setFrontFaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7124 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setFrontFaceEXT(FrontFace frontFace,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetFrontFaceEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetFrontFaceEXT.html
```

<a id="sym-1947634"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveTopologyEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7129 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveTopologyEXT(PrimitiveTopology primitiveTopology,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPrimitiveTopologyEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPrimitiveTopologyEXT.html
```

<a id="sym-1947635"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7134 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCountEXT(uint32_t viewportCount,const Viewport * pViewports,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWithCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWithCountEXT.html
```

<a id="sym-1947636"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7141 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWithCountEXT(ArrayProxy<const Viewport> const & viewports,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWithCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWithCountEXT.html
```

<a id="sym-1947637"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7147 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCountEXT(uint32_t scissorCount,const Rect2D * pScissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissorWithCountEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissorWithCountEXT.html
```

<a id="sym-1947638"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7153 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setScissorWithCountEXT(ArrayProxy<const Rect2D> const & scissors,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissorWithCountEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissorWithCountEXT.html
```

<a id="sym-1947639"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7159 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT(uint32_t firstBinding,uint32_t bindingCount,const Buffer * pBuffers,const DeviceSize * pOffsets,const DeviceSize * pSizes,const DeviceSize * pStrides,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers2EXT.html
```

<a id="sym-1947640"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7169 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT(uint32_t firstBinding,ArrayProxy<const Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),ArrayProxy<const DeviceSize> const & strides VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers2EXT.html
```

<a id="sym-1947641"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7179 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthTestEnableEXT(Bool32 depthTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthTestEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthTestEnableEXT.html
```

<a id="sym-1947642"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7183 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthWriteEnableEXT(Bool32 depthWriteEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthWriteEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthWriteEnableEXT.html
```

<a id="sym-1947643"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthCompareOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7187 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthCompareOpEXT(CompareOp depthCompareOp,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthCompareOpEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthCompareOpEXT.html
```

<a id="sym-1947644"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBoundsTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7193 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBoundsTestEnableEXT(Bool32 depthBoundsTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947645"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7198 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilTestEnableEXT(Bool32 stencilTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilTestEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilTestEnableEXT.html
```

<a id="sym-1947646"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7202 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setStencilOpEXT(StencilFaceFlags faceMask,StencilOp failOp,StencilOp passOp,StencilOp depthFailOp,CompareOp compareOp,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilOpEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilOpEXT.html
```

<a id="sym-1947647"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7215 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV(const GeneratedCommandsInfoNV * pGeneratedCommandsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947648"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7222 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV(const GeneratedCommandsInfoNV & generatedCommandsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947649"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7230 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV(Bool32 isPreprocessed,const GeneratedCommandsInfoNV * pGeneratedCommandsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947650"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7238 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV(Bool32 isPreprocessed,const GeneratedCommandsInfoNV & generatedCommandsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947651"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindPipelineShaderGroupNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7247 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindPipelineShaderGroupNV(PipelineBindPoint pipelineBindPoint,Pipeline pipeline,uint32_t groupIndex,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947652"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBias2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7256 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBias2EXT(const DepthBiasInfoEXT * pDepthBiasInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBias2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBias2EXT.html
```

<a id="sym-1947653"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBias2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7260 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBias2EXT(const DepthBiasInfoEXT & depthBiasInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBias2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBias2EXT.html
```

<a id="sym-1947654"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::encodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7267 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::encodeVideoKHR(const VideoEncodeInfoKHR * pEncodeInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEncodeVideoKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEncodeVideoKHR.html
```

<a id="sym-1947655"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::encodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7271 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::encodeVideoKHR(const VideoEncodeInfoKHR & encodeInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEncodeVideoKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEncodeVideoKHR.html
```

<a id="sym-1947656"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::cudaLaunchKernelNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7279 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::cudaLaunchKernelNV(const CudaLaunchInfoNV * pLaunchInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCudaLaunchKernelNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCudaLaunchKernelNV.html
```

<a id="sym-1947657"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::cudaLaunchKernelNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7283 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::cudaLaunchKernelNV(const CudaLaunchInfoNV & launchInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCudaLaunchKernelNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCudaLaunchKernelNV.html
```

<a id="sym-1947658"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchTileQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7291 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchTileQCOM(const DispatchTileInfoQCOM * pDispatchTileInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchTileQCOM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchTileQCOM.html
```

<a id="sym-1947659"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchTileQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7296 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchTileQCOM(const DispatchTileInfoQCOM & dispatchTileInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchTileQCOM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchTileQCOM.html
```

<a id="sym-1947660"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7304 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM(const PerTileBeginInfoQCOM * pPerTileBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947661"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7311 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM(const PerTileBeginInfoQCOM & perTileBeginInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947662"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7318 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM(const PerTileEndInfoQCOM * pPerTileEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndPerTileExecutionQCOM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndPerTileExecutionQCOM.html
```

<a id="sym-1947663"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7324 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM(const PerTileEndInfoQCOM & perTileEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndPerTileExecutionQCOM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndPerTileExecutionQCOM.html
```

<a id="sym-1947664"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7332 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2KHR(Event event,const DependencyInfo * pDependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetEvent2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetEvent2KHR.html
```

<a id="sym-1947665"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7339 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setEvent2KHR(Event event,const DependencyInfo & dependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947666"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resetEvent2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7344 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resetEvent2KHR(Event event,PipelineStageFlags2 stageMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResetEvent2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResetEvent2KHR.html
```

<a id="sym-1947667"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7348 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2KHR(uint32_t eventCount,const Event * pEvents,const DependencyInfo * pDependencyInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents2KHR.html
```

<a id="sym-1947668"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7355 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::waitEvents2KHR(ArrayProxy<const Event> const & events,ArrayProxy<const DependencyInfo> const & dependencyInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents2KHR.html
```

<a id="sym-1947669"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7362 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2KHR(const DependencyInfo * pDependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier2KHR.html
```

<a id="sym-1947670"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7366 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pipelineBarrier2KHR(const DependencyInfo & dependencyInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier2KHR.html
```

<a id="sym-1947671"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeTimestamp2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7371 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeTimestamp2KHR(PipelineStageFlags2 stage,QueryPool queryPool,uint32_t query,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteTimestamp2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteTimestamp2KHR.html
```

<a id="sym-1947672"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7382 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT(uint32_t bufferCount,const DescriptorBufferBindingInfoEXT * pBindingInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947673"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7390 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT(ArrayProxy<const DescriptorBufferBindingInfoEXT> const & bindingInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947674"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7398 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t firstSet,uint32_t setCount,const uint32_t * pBufferIndices,const DeviceSize * pOffsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947675"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7410 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t firstSet,ArrayProxy<const uint32_t> const & bufferIndices,ArrayProxy<const DeviceSize> const & offsets,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947676"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7422 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplersEXT(PipelineBindPoint pipelineBindPoint,PipelineLayout layout,uint32_t set,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947677"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setFragmentShadingRateEnumNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7433 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setFragmentShadingRateEnumNV(FragmentShadingRateNV shadingRate,const FragmentShadingRateCombinerOpKHR combinerOps[2],Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947678"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7441 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksEXT(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksEXT.html
```

<a id="sym-1947679"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7450 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectEXT(Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947680"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7460 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountEXT(Buffer buffer,DeviceSize offset,Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947681"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7472 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2KHR(const CopyBufferInfo2 * pCopyBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer2KHR.html
```

<a id="sym-1947682"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7476 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBuffer2KHR(const CopyBufferInfo2 & copyBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer2KHR.html
```

<a id="sym-1947683"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7481 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2KHR(const CopyImageInfo2 * pCopyImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage2KHR.html
```

<a id="sym-1947684"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7485 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImage2KHR(const CopyImageInfo2 & copyImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage2KHR.html
```

<a id="sym-1947685"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7490 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2KHR(const CopyBufferToImageInfo2 * pCopyBufferToImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage2KHR.html
```

<a id="sym-1947686"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7495 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyBufferToImage2KHR(const CopyBufferToImageInfo2 & copyBufferToImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage2KHR.html
```

<a id="sym-1947687"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7501 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR(const CopyImageToBufferInfo2 * pCopyImageToBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer2KHR.html
```

<a id="sym-1947688"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7506 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR(const CopyImageToBufferInfo2 & copyImageToBufferInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer2KHR.html
```

<a id="sym-1947689"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7512 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2KHR(const BlitImageInfo2 * pBlitImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage2KHR.html
```

<a id="sym-1947690"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7516 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::blitImage2KHR(const BlitImageInfo2 & blitImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage2KHR.html
```

<a id="sym-1947691"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7521 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2KHR(const ResolveImageInfo2 * pResolveImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage2KHR.html
```

<a id="sym-1947692"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7525 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::resolveImage2KHR(const ResolveImageInfo2 & resolveImageInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage2KHR.html
```

<a id="sym-1947693"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setVertexInputEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7532 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setVertexInputEXT(uint32_t vertexBindingDescriptionCount,const VertexInputBindingDescription2EXT * pVertexBindingDescriptions,uint32_t vertexAttributeDescriptionCount,const VertexInputAttributeDescription2EXT * pVertexAttributeDescriptions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetVertexInputEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetVertexInputEXT.html
```

<a id="sym-1947694"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setVertexInputEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7540 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setVertexInputEXT(ArrayProxy<const VertexInputBindingDescription2EXT> const & vertexBindingDescriptions,ArrayProxy<const VertexInputAttributeDescription2EXT> const & vertexAttributeDescriptions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetVertexInputEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetVertexInputEXT.html
```

<a id="sym-1947695"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::subpassShadingHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7549 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::subpassShadingHUAWEI(Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSubpassShadingHUAWEI, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSubpassShadingHUAWEI.html
```

<a id="sym-1947696"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindInvocationMaskHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7557 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindInvocationMaskHUAWEI(ImageView imageView,ImageLayout imageLayout,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947697"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPatchControlPointsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7567 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setPatchControlPointsEXT(uint32_t patchControlPoints,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947698"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizerDiscardEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7573 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizerDiscardEnableEXT(Bool32 rasterizerDiscardEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947699"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBiasEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7577 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthBiasEnableEXT(Bool32 depthBiasEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBiasEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBiasEnableEXT.html
```

<a id="sym-1947700"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLogicOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7581 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLogicOpEXT(LogicOp logicOp,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLogicOpEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLogicOpEXT.html
```

<a id="sym-1947701"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveRestartEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7587 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setPrimitiveRestartEnableEXT(Bool32 primitiveRestartEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947702"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7593 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteEnableEXT(uint32_t attachmentCount,const Bool32 * pColorWriteEnables,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorWriteEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorWriteEnableEXT.html
```

<a id="sym-1947703"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7599 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteEnableEXT(ArrayProxy<const Bool32> const & colorWriteEnables,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorWriteEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorWriteEnableEXT.html
```

<a id="sym-1947704"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysIndirect2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7607 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::traceRaysIndirect2KHR(DeviceAddress indirectDeviceAddress,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysIndirect2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysIndirect2KHR.html
```

<a id="sym-1947705"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7613 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiEXT(uint32_t drawCount,const MultiDrawInfoEXT * pVertexInfo,uint32_t instanceCount,uint32_t firstInstance,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMultiEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMultiEXT.html
```

<a id="sym-1947706"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7622 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiEXT(StridedArrayProxy<const MultiDrawInfoEXT> const & vertexInfo,uint32_t instanceCount,uint32_t firstInstance,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMultiEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMultiEXT.html
```

<a id="sym-1947707"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7630 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiIndexedEXT(uint32_t drawCount,const MultiDrawIndexedInfoEXT * pIndexInfo,uint32_t instanceCount,uint32_t firstInstance,uint32_t stride,const int32_t * pVertexOffset,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMultiIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMultiIndexedEXT.html
```

<a id="sym-1947708"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7640 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawMultiIndexedEXT(StridedArrayProxy<const MultiDrawIndexedInfoEXT> const & indexInfo,uint32_t instanceCount,uint32_t firstInstance,Optional<const int32_t> vertexOffset VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMultiIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMultiIndexedEXT.html
```

<a id="sym-1947709"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildMicromapsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7651 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildMicromapsEXT(uint32_t infoCount,const MicromapBuildInfoEXT * pInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildMicromapsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildMicromapsEXT.html
```

<a id="sym-1947710"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildMicromapsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7657 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildMicromapsEXT(ArrayProxy<const MicromapBuildInfoEXT> const & infos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildMicromapsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildMicromapsEXT.html
```

<a id="sym-1947711"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7663 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapEXT(const CopyMicromapInfoEXT * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMicromapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMicromapEXT.html
```

<a id="sym-1947712"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7667 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapEXT(const CopyMicromapInfoEXT & info,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMicromapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMicromapEXT.html
```

<a id="sym-1947713"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7673 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT(const CopyMicromapToMemoryInfoEXT * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMicromapToMemoryEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMicromapToMemoryEXT.html
```

<a id="sym-1947714"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7679 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT(const CopyMicromapToMemoryInfoEXT & info,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMicromapToMemoryEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMicromapToMemoryEXT.html
```

<a id="sym-1947715"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7686 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT(const CopyMemoryToMicromapInfoEXT * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryToMicromapEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryToMicromapEXT.html
```

<a id="sym-1947716"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7692 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT(const CopyMemoryToMicromapInfoEXT & info,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryToMicromapEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryToMicromapEXT.html
```

<a id="sym-1947717"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7700 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT(uint32_t micromapCount,const MicromapEXT * pMicromaps,QueryType queryType,QueryPool queryPool,uint32_t firstQuery,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947718"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7711 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT(ArrayProxy<const MicromapEXT> const & micromaps,QueryType queryType,QueryPool queryPool,uint32_t firstQuery,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947719"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawClusterHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7722 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawClusterHUAWEI(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawClusterHUAWEI, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawClusterHUAWEI.html
```

<a id="sym-1947720"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::drawClusterIndirectHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7731 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::drawClusterIndirectHUAWEI(Buffer buffer,DeviceSize offset,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947721"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7737 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryIndirectNV(DeviceAddress copyBufferAddress,uint32_t copyCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryIndirectNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryIndirectNV.html
```

<a id="sym-1947722"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7746 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV(DeviceAddress copyBufferAddress,uint32_t copyCount,uint32_t stride,Image dstImage,ImageLayout dstImageLayout,const ImageSubresourceLayers * pImageSubresources,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947723"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7758 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV(DeviceAddress copyBufferAddress,uint32_t stride,Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageSubresourceLayers> const & imageSubresources,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947724"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7770 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryNV(uint32_t decompressRegionCount,const DecompressMemoryRegionNV * pDecompressMemoryRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryNV.html
```

<a id="sym-1947725"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7776 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryNV(ArrayProxy<const DecompressMemoryRegionNV> const & decompressMemoryRegions,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryNV.html
```

<a id="sym-1947726"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7784 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountNV(DeviceAddress indirectCommandsAddress,DeviceAddress indirectCommandsCountAddress,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947727"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::updatePipelineIndirectBufferNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7795 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::updatePipelineIndirectBufferNV(PipelineBindPoint pipelineBindPoint,Pipeline pipeline,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947728"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClampEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7803 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClampEnableEXT(Bool32 depthClampEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClampEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClampEnableEXT.html
```

<a id="sym-1947729"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setPolygonModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7807 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setPolygonModeEXT(PolygonMode polygonMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPolygonModeEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPolygonModeEXT.html
```

<a id="sym-1947730"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizationSamplesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7813 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizationSamplesEXT(SampleCountFlagBits rasterizationSamples,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947731"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7818 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleMaskEXT(SampleCountFlagBits samples,const SampleMask * pSampleMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleMaskEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleMaskEXT.html
```

<a id="sym-1947732"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7824 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleMaskEXT(SampleCountFlagBits samples,ArrayProxy<const SampleMask> const & sampleMask VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleMaskEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleMaskEXT.html
```

<a id="sym-1947733"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setAlphaToCoverageEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7833 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setAlphaToCoverageEnableEXT(Bool32 alphaToCoverageEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947734"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setAlphaToOneEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7837 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setAlphaToOneEnableEXT(Bool32 alphaToOneEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetAlphaToOneEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetAlphaToOneEnableEXT.html
```

<a id="sym-1947735"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLogicOpEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7841 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLogicOpEnableEXT(Bool32 logicOpEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLogicOpEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLogicOpEnableEXT.html
```

<a id="sym-1947736"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7845 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEnableEXT(uint32_t firstAttachment,uint32_t attachmentCount,const Bool32 * pColorBlendEnables,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorBlendEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorBlendEnableEXT.html
```

<a id="sym-1947737"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7852 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEnableEXT(uint32_t firstAttachment,ArrayProxy<const Bool32> const & colorBlendEnables,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorBlendEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorBlendEnableEXT.html
```

<a id="sym-1947738"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7861 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEquationEXT(uint32_t firstAttachment,uint32_t attachmentCount,const ColorBlendEquationEXT * pColorBlendEquations,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947739"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7870 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendEquationEXT(uint32_t firstAttachment,ArrayProxy<const ColorBlendEquationEXT> const & colorBlendEquations,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947740"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7877 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteMaskEXT(uint32_t firstAttachment,uint32_t attachmentCount,const ColorComponentFlags * pColorWriteMasks,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorWriteMaskEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorWriteMaskEXT.html
```

<a id="sym-1947741"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7884 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorWriteMaskEXT(uint32_t firstAttachment,ArrayProxy<const ColorComponentFlags> const & colorWriteMasks,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorWriteMaskEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorWriteMaskEXT.html
```

<a id="sym-1947742"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setTessellationDomainOriginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7893 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setTessellationDomainOriginEXT(TessellationDomainOrigin domainOrigin,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947743"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizationStreamEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7900 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRasterizationStreamEXT(uint32_t rasterizationStream,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947744"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setConservativeRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7906 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setConservativeRasterizationModeEXT(ConservativeRasterizationModeEXT conservativeRasterizationMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947745"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setExtraPrimitiveOverestimationSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7913 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setExtraPrimitiveOverestimationSizeEXT(float extraPrimitiveOverestimationSize,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947746"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClipEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7918 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClipEnableEXT(Bool32 depthClipEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClipEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClipEnableEXT.html
```

<a id="sym-1947747"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleLocationsEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7924 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setSampleLocationsEnableEXT(Bool32 sampleLocationsEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947748"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7930 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT(uint32_t firstAttachment,uint32_t attachmentCount,const ColorBlendAdvancedEXT * pColorBlendAdvanced,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947749"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7939 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT(uint32_t firstAttachment,ArrayProxy<const ColorBlendAdvancedEXT> const & colorBlendAdvanced,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947750"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setProvokingVertexModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7948 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setProvokingVertexModeEXT(ProvokingVertexModeEXT provokingVertexMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947751"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLineRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7955 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLineRasterizationModeEXT(LineRasterizationModeEXT lineRasterizationMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947752"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStippleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7961 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStippleEnableEXT(Bool32 stippledLineEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStippleEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStippleEnableEXT.html
```

<a id="sym-1947753"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClipNegativeOneToOneEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7967 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClipNegativeOneToOneEXT(Bool32 negativeOneToOne,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947754"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWScalingEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7973 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportWScalingEnableNV(Bool32 viewportWScalingEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947755"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportSwizzleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7977 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportSwizzleNV(uint32_t firstViewport,uint32_t viewportCount,const ViewportSwizzleNV * pViewportSwizzles,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportSwizzleNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportSwizzleNV.html
```

<a id="sym-1947756"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportSwizzleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7984 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setViewportSwizzleNV(uint32_t firstViewport,ArrayProxy<const ViewportSwizzleNV> const & viewportSwizzles,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportSwizzleNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportSwizzleNV.html
```

<a id="sym-1947757"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageToColorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7993 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageToColorEnableNV(Bool32 coverageToColorEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947758"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageToColorLocationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 7999 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageToColorLocationNV(uint32_t coverageToColorLocation,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947759"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8006 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationModeNV(CoverageModulationModeNV coverageModulationMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947760"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationTableEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8013 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationTableEnableNV(Bool32 coverageModulationTableEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947761"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationTableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8020 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationTableNV(uint32_t coverageModulationTableCount,const float * pCoverageModulationTable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947762"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationTableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8028 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageModulationTableNV(ArrayProxy<const float> const & coverageModulationTable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947763"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setShadingRateImageEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8036 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setShadingRateImageEnableNV(Bool32 shadingRateImageEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947764"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setRepresentativeFragmentTestEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8042 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setRepresentativeFragmentTestEnableNV(Bool32 representativeFragmentTestEnable,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947765"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageReductionModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8049 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setCoverageReductionModeNV(CoverageReductionModeNV coverageReductionMode,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947766"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8056 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyTensorARM(const CopyTensorInfoARM * pCopyTensorInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyTensorARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyTensorARM.html
```

<a id="sym-1947767"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8060 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyTensorARM(const CopyTensorInfoARM & copyTensorInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyTensorARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyTensorARM.html
```

<a id="sym-1947768"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::opticalFlowExecuteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8067 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::opticalFlowExecuteNV(OpticalFlowSessionNV session,const OpticalFlowExecuteInfoNV * pExecuteInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdOpticalFlowExecuteNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdOpticalFlowExecuteNV.html
```

<a id="sym-1947769"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::opticalFlowExecuteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8073 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::opticalFlowExecuteNV(OpticalFlowSessionNV session,const OpticalFlowExecuteInfoNV & executeInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdOpticalFlowExecuteNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdOpticalFlowExecuteNV.html
```

<a id="sym-1947770"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindIndexBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8082 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindIndexBuffer2KHR(Buffer buffer,DeviceSize offset,DeviceSize size,IndexType indexType,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindIndexBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindIndexBuffer2KHR.html
```

<a id="sym-1947771"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindShadersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8092 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindShadersEXT(uint32_t stageCount,const ShaderStageFlagBits * pStages,const ShaderEXT * pShaders,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindShadersEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindShadersEXT.html
```

<a id="sym-1947772"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindShadersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8099 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindShadersEXT(ArrayProxy<const ShaderStageFlagBits> const & stages,ArrayProxy<const ShaderEXT> const & shaders,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindShadersEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindShadersEXT.html
```

<a id="sym-1947773"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClampRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8106 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClampRangeEXT(DepthClampModeEXT depthClampMode,const DepthClampRangeEXT * pDepthClampRange,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClampRangeEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClampRangeEXT.html
```

<a id="sym-1947774"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClampRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8112 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDepthClampRangeEXT(DepthClampModeEXT depthClampMode,Optional<const DepthClampRangeEXT> depthClampRange VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClampRangeEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClampRangeEXT.html
```

<a id="sym-1947775"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8123 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV(uint32_t infoCount,const ConvertCooperativeVectorMatrixInfoNV * pInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947776"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8131 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV(ArrayProxy<const ConvertCooperativeVectorMatrixInfoNV> const & infos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947777"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchDataGraphARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8139 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchDataGraphARM(DataGraphPipelineSessionARM session,const DataGraphPipelineDispatchInfoARM * pInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchDataGraphARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchDataGraphARM.html
```

<a id="sym-1947778"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchDataGraphARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8145 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::dispatchDataGraphARM(DataGraphPipelineSessionARM session,Optional<const DataGraphPipelineDispatchInfoARM> info VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchDataGraphARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchDataGraphARM.html
```

<a id="sym-1947779"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setAttachmentFeedbackLoopEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8156 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setAttachmentFeedbackLoopEnableEXT(ImageAspectFlags aspectMask,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947780"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStippleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8163 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setLineStippleKHR(uint32_t lineStippleFactor,uint16_t lineStipplePattern,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStippleKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStippleKHR.html
```

<a id="sym-1947781"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8171 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR(const BindDescriptorSetsInfo * pBindDescriptorSetsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets2KHR.html
```

<a id="sym-1947782"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8176 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR(const BindDescriptorSetsInfo & bindDescriptorSetsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets2KHR.html
```

<a id="sym-1947783"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8182 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2KHR(const PushConstantsInfo * pPushConstantsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants2KHR.html
```

<a id="sym-1947784"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8187 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushConstants2KHR(const PushConstantsInfo & pushConstantsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants2KHR.html
```

<a id="sym-1947785"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8193 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR(const PushDescriptorSetInfo * pPushDescriptorSetInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet2KHR.html
```

<a id="sym-1947786"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8198 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR(const PushDescriptorSetInfo & pushDescriptorSetInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet2KHR.html
```

<a id="sym-1947787"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8206 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR(const PushDescriptorSetWithTemplateInfo * pPushDescriptorSetWithTemplateInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947788"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8213 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR(const PushDescriptorSetWithTemplateInfo & pushDescriptorSetWithTemplateInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947789"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8221 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT(const SetDescriptorBufferOffsetsInfoEXT * pSetDescriptorBufferOffsetsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947790"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8228 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT(const SetDescriptorBufferOffsetsInfoEXT & setDescriptorBufferOffsetsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947791"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8236 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT(const BindDescriptorBufferEmbeddedSamplersInfoEXT * pBindDescriptorBufferEmbeddedSamplersInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947792"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8243 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT(const BindDescriptorBufferEmbeddedSamplersInfoEXT & bindDescriptorBufferEmbeddedSamplersInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947793"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindTileMemoryQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8251 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindTileMemoryQCOM(const TileMemoryBindInfoQCOM * pTileMemoryBindInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindTileMemoryQCOM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindTileMemoryQCOM.html
```

<a id="sym-1947794"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::bindTileMemoryQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8256 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::bindTileMemoryQCOM(Optional<const TileMemoryBindInfoQCOM> tileMemoryBindInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindTileMemoryQCOM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindTileMemoryQCOM.html
```

<a id="sym-1947795"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8264 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR(const CopyMemoryIndirectInfoKHR * pCopyMemoryIndirectInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryIndirectKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryIndirectKHR.html
```

<a id="sym-1947796"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8269 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR(const CopyMemoryIndirectInfoKHR & copyMemoryIndirectInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryIndirectKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryIndirectKHR.html
```

<a id="sym-1947797"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8277 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR(const CopyMemoryToImageIndirectInfoKHR * pCopyMemoryToImageIndirectInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947798"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8284 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR(const CopyMemoryToImageIndirectInfoKHR & copyMemoryToImageIndirectInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947799"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8292 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryEXT(const DecompressMemoryInfoEXT * pDecompressMemoryInfoEXT,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryEXT.html
```

<a id="sym-1947800"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8297 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryEXT(const DecompressMemoryInfoEXT & decompressMemoryInfoEXT,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryEXT.html
```

<a id="sym-1947801"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8305 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountEXT(MemoryDecompressionMethodFlagsEXT decompressionMethod,DeviceAddress indirectCommandsAddress,DeviceAddress indirectCommandsCountAddress,uint32_t maxDecompressionCount,uint32_t stride,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947802"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8318 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV(const ClusterAccelerationStructureCommandsInfoNV * pCommandInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947803"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8325 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV(const ClusterAccelerationStructureCommandsInfoNV & commandInfos,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947804"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8335 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV(const BuildPartitionedAccelerationStructureInfoNV * pBuildInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947805"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8342 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV(const BuildPartitionedAccelerationStructureInfoNV & buildInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947806"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8352 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT(const GeneratedCommandsInfoEXT * pGeneratedCommandsInfo,CommandBuffer stateCommandBuffer,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947807"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8360 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT(const GeneratedCommandsInfoEXT & generatedCommandsInfo,CommandBuffer stateCommandBuffer,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947808"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8369 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT(Bool32 isPreprocessed,const GeneratedCommandsInfoEXT * pGeneratedCommandsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947809"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8377 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT(Bool32 isPreprocessed,const GeneratedCommandsInfoEXT & generatedCommandsInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947810"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8386 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT(const RenderingEndInfoKHR * pRenderingEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering2EXT.html
```

<a id="sym-1947811"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8391 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2EXT(Optional<const RenderingEndInfoKHR> renderingEndInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering2EXT.html
```

<a id="sym-1947812"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8399 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT(const BeginCustomResolveInfoEXT * pBeginCustomResolveInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginCustomResolveEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginCustomResolveEXT.html
```

<a id="sym-1947813"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8404 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::beginCustomResolveEXT(Optional<const BeginCustomResolveInfoEXT> beginCustomResolveInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginCustomResolveEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginCustomResolveEXT.html
```

<a id="sym-1947814"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8412 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR(const RenderingEndInfoKHR * pRenderingEndInfo,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering2KHR.html
```

<a id="sym-1947815"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8417 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::endRendering2KHR(Optional<const RenderingEndInfoKHR> renderingEndInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering2KHR.html
```

<a id="sym-1947816"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8427 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV(const ComputeOccupancyPriorityParametersNV * pParameters,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947817"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8434 · prototype

```
void VULKAN_HPP_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV(const ComputeOccupancyPriorityParametersNV & parameters,Dispatch const & d VULKAN_HPP_DEFAULT_DISPATCHER_ASSIGNMENT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1947818"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator VkCommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8438 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer::operator VkCommandBuffer() const
```

Границы Ctags · строки 8438–8441

```
8440 Возвращает m_commandBuffer
```

<a id="sym-1947819"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8443 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer::operator bool() const
```

Результат определяет оператор != для левого операнда m_commandBuffer и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8443–8446

```
8445 Возвращает m_commandBuffer != VK_NULL_HANDLE
```

<a id="sym-1947820"></a>

## VULKAN_HPP_NAMESPACE::CommandBuffer::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8448 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBuffer::operator !() const
```

Результат определяет оператор == для левого операнда m_commandBuffer и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8448–8451

```
8450 Возвращает m_commandBuffer == VK_NULL_HANDLE
```

<a id="sym-1947821"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8494 · function

```
VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory()
```

Границы Ctags · строки 8494–8494

```
8494 Пустое тело функции.
```

<a id="sym-1947822"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8496 · prototype

```
VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory(DeviceMemory const & rhs)
```

Явное объявление · строки 8496–8496

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947823"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8497 · prototype

```
DeviceMemory & VULKAN_HPP_NAMESPACE::DeviceMemory::operator =(DeviceMemory const & rhs)
```

Явное объявление · строки 8497–8497

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947824"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8500 · prototype

```
VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory(DeviceMemory && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947826)

<a id="sym-1947825"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8501 · prototype

```
DeviceMemory & VULKAN_HPP_NAMESPACE::DeviceMemory::operator =(DeviceMemory && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947827)

<a id="sym-1947826"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8503 · function

```
VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory(DeviceMemory && rhs)
```

AST · строки 8503–8503

```
8503 Инициализирует — : m_deviceMemory( exchange( rhs.m_deviceMemory, {} ) )
8503 Пустое тело функции.
```

<a id="sym-1947827"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8505 · function

```
DeviceMemory & VULKAN_HPP_NAMESPACE::DeviceMemory::operator =(DeviceMemory && rhs)
```

Границы Ctags · строки 8505–8509

```
8507 Записывает в m_deviceMemory значение exchange( rhs.m_deviceMemory, {} )
8508 Возвращает *this
```

<a id="sym-1947828"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8512 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory(std::nullptr_t)
```

AST · строки 8512–8512

```
8512 Пустое тело функции.
```

<a id="sym-1947829"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8514 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DeviceMemory::DeviceMemory(VkDeviceMemory deviceMemory)
```

Границы Ctags · строки 8514–8514

```
8514 Пустое тело функции.
```

<a id="sym-1947830"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8517 · function

```
DeviceMemory & VULKAN_HPP_NAMESPACE::DeviceMemory::operator =(VkDeviceMemory deviceMemory)
```

Границы Ctags · строки 8517–8521

```
8519 Записывает в m_deviceMemory значение deviceMemory
8520 Возвращает *this
```

<a id="sym-1947831"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8524 · function

```
DeviceMemory & VULKAN_HPP_NAMESPACE::DeviceMemory::operator =(std::nullptr_t)
```

Границы Ctags · строки 8524–8528

```
8526 Записывает в m_deviceMemory значение {}
8527 Возвращает *this
```

<a id="sym-1947832"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator VkDeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8530 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DeviceMemory::operator VkDeviceMemory() const
```

Границы Ctags · строки 8530–8533

```
8532 Возвращает m_deviceMemory
```

<a id="sym-1947833"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8535 · function

```
VULKAN_HPP_NAMESPACE::DeviceMemory::operator bool() const
```

Результат определяет оператор != для левого операнда m_deviceMemory и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8535–8538

```
8537 Возвращает m_deviceMemory != VK_NULL_HANDLE
```

<a id="sym-1947834"></a>

## VULKAN_HPP_NAMESPACE::DeviceMemory::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8540 · function

```
bool VULKAN_HPP_NAMESPACE::DeviceMemory::operator !() const
```

Результат определяет оператор == для левого операнда m_deviceMemory и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8540–8543

```
8542 Возвращает m_deviceMemory == VK_NULL_HANDLE
```

<a id="sym-1947835"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8586 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR()
```

Границы Ctags · строки 8586–8586

```
8586 Пустое тело функции.
```

<a id="sym-1947836"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8588 · prototype

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR(VideoSessionKHR const & rhs)
```

Явное объявление · строки 8588–8588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947837"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8589 · prototype

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =(VideoSessionKHR const & rhs)
```

Явное объявление · строки 8589–8589

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947838"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8592 · prototype

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR(VideoSessionKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947840)

<a id="sym-1947839"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8593 · prototype

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =(VideoSessionKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947841)

<a id="sym-1947840"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8595 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR(VideoSessionKHR && rhs)
```

AST · строки 8595–8595

```
8595 Инициализирует — : m_videoSessionKHR( exchange( rhs.m_videoSessionKHR, {} ) )
8595 Пустое тело функции.
```

<a id="sym-1947841"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8597 · function

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =(VideoSessionKHR && rhs)
```

Границы Ctags · строки 8597–8601

```
8599 Записывает в m_videoSessionKHR значение exchange( rhs.m_videoSessionKHR, {} )
8600 Возвращает *this
```

<a id="sym-1947842"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8604 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR(std::nullptr_t)
```

AST · строки 8604–8604

```
8604 Пустое тело функции.
```

<a id="sym-1947843"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8606 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::VideoSessionKHR::VideoSessionKHR(VkVideoSessionKHR videoSessionKHR)
```

Границы Ctags · строки 8606–8606

```
8606 Пустое тело функции.
```

<a id="sym-1947844"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8609 · function

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =(VkVideoSessionKHR videoSessionKHR)
```

Границы Ctags · строки 8609–8613

```
8611 Записывает в m_videoSessionKHR значение videoSessionKHR
8612 Возвращает *this
```

<a id="sym-1947845"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8616 · function

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator =(std::nullptr_t)
```

Границы Ctags · строки 8616–8620

```
8618 Записывает в m_videoSessionKHR значение {}
8619 Возвращает *this
```

<a id="sym-1947846"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator VkVideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8622 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator VkVideoSessionKHR() const
```

Границы Ctags · строки 8622–8625

```
8624 Возвращает m_videoSessionKHR
```

<a id="sym-1947847"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8627 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator bool() const
```

Результат определяет оператор != для левого операнда m_videoSessionKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8627–8630

```
8629 Возвращает m_videoSessionKHR != VK_NULL_HANDLE
```

<a id="sym-1947848"></a>

## VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8632 · function

```
bool VULKAN_HPP_NAMESPACE::VideoSessionKHR::operator !() const
```

Результат определяет оператор == для левого операнда m_videoSessionKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8632–8635

```
8634 Возвращает m_videoSessionKHR == VK_NULL_HANDLE
```

<a id="sym-1947849"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8672 · function

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR()
```

Границы Ctags · строки 8672–8672

```
8672 Пустое тело функции.
```

<a id="sym-1947850"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8674 · prototype

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(DeferredOperationKHR const & rhs)
```

Явное объявление · строки 8674–8674

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947851"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8675 · prototype

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =(DeferredOperationKHR const & rhs)
```

Явное объявление · строки 8675–8675

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947852"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8678 · prototype

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(DeferredOperationKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947854)

<a id="sym-1947853"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8679 · prototype

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =(DeferredOperationKHR && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947855)

<a id="sym-1947854"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8681 · function

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(DeferredOperationKHR && rhs)
```

AST · строки 8681–8681

```
8681 Инициализирует — : m_deferredOperationKHR( exchange( rhs.m_deferredOperationKHR, {} ) )
8681 Пустое тело функции.
```

<a id="sym-1947855"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8683 · function

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =(DeferredOperationKHR && rhs)
```

Границы Ctags · строки 8683–8687

```
8685 Записывает в m_deferredOperationKHR значение exchange( rhs.m_deferredOperationKHR, {} )
8686 Возвращает *this
```

<a id="sym-1947856"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8690 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(std::nullptr_t)
```

AST · строки 8690–8690

```
8690 Пустое тело функции.
```

<a id="sym-1947857"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8692 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(VkDeferredOperationKHR deferredOperationKHR)
```

Границы Ctags · строки 8692–8695

```
8694 Пустое тело функции.
```

<a id="sym-1947858"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8698 · function

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =(VkDeferredOperationKHR deferredOperationKHR)
```

Границы Ctags · строки 8698–8702

```
8700 Записывает в m_deferredOperationKHR значение deferredOperationKHR
8701 Возвращает *this
```

<a id="sym-1947859"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8705 · function

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator =(std::nullptr_t)
```

Границы Ctags · строки 8705–8709

```
8707 Записывает в m_deferredOperationKHR значение {}
8708 Возвращает *this
```

<a id="sym-1947860"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator VkDeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8711 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator VkDeferredOperationKHR() const
```

Границы Ctags · строки 8711–8714

```
8713 Возвращает m_deferredOperationKHR
```

<a id="sym-1947861"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8716 · function

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator bool() const
```

Результат определяет оператор != для левого операнда m_deferredOperationKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8716–8719

```
8718 Возвращает m_deferredOperationKHR != VK_NULL_HANDLE
```

<a id="sym-1947862"></a>

## VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8721 · function

```
bool VULKAN_HPP_NAMESPACE::DeferredOperationKHR::operator !() const
```

Результат определяет оператор == для левого операнда m_deferredOperationKHR и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8721–8724

```
8723 Возвращает m_deferredOperationKHR == VK_NULL_HANDLE
```

<a id="sym-1947863"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8762 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA()
```

Границы Ctags · строки 8762–8762

```
8762 Пустое тело функции.
```

<a id="sym-1947864"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8764 · prototype

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(BufferCollectionFUCHSIA const & rhs)
```

Явное объявление · строки 8764–8764

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947865"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8765 · prototype

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =(BufferCollectionFUCHSIA const & rhs)
```

Явное объявление · строки 8765–8765

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947866"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8768 · prototype

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(BufferCollectionFUCHSIA && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947868)

<a id="sym-1947867"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8769 · prototype

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =(BufferCollectionFUCHSIA && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947869)

<a id="sym-1947868"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8771 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(BufferCollectionFUCHSIA && rhs)
```

AST · строки 8771–8773

```
8771 Инициализирует — : m_bufferCollectionFUCHSIA( exchange( rhs.m_bufferCollectionFUCHSIA, {} ) )
8772 Пустое тело функции.
```

<a id="sym-1947869"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8775 · function

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =(BufferCollectionFUCHSIA && rhs)
```

Границы Ctags · строки 8775–8779

```
8777 Записывает в m_bufferCollectionFUCHSIA значение exchange( rhs.m_bufferCollectionFUCHSIA, {} )
8778 Возвращает *this
```

<a id="sym-1947870"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8782 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(std::nullptr_t)
```

AST · строки 8782–8782

```
8782 Пустое тело функции.
```

<a id="sym-1947871"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8784 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(VkBufferCollectionFUCHSIA bufferCollectionFUCHSIA)
```

Границы Ctags · строки 8784–8787

```
8786 Пустое тело функции.
```

<a id="sym-1947872"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8790 · function

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =(VkBufferCollectionFUCHSIA bufferCollectionFUCHSIA)
```

Границы Ctags · строки 8790–8794

```
8792 Записывает в m_bufferCollectionFUCHSIA значение bufferCollectionFUCHSIA
8793 Возвращает *this
```

<a id="sym-1947873"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8797 · function

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator =(std::nullptr_t)
```

Границы Ctags · строки 8797–8801

```
8799 Записывает в m_bufferCollectionFUCHSIA значение {}
8800 Возвращает *this
```

<a id="sym-1947874"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator VkBufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8803 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator VkBufferCollectionFUCHSIA() const
```

Границы Ctags · строки 8803–8806

```
8805 Возвращает m_bufferCollectionFUCHSIA
```

<a id="sym-1947875"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8808 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator bool() const
```

Результат определяет оператор != для левого операнда m_bufferCollectionFUCHSIA и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8808–8811

```
8810 Возвращает m_bufferCollectionFUCHSIA != VK_NULL_HANDLE
```

<a id="sym-1947876"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8813 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA::operator !() const
```

Результат определяет оператор == для левого операнда m_bufferCollectionFUCHSIA и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8813–8816

```
8815 Возвращает m_bufferCollectionFUCHSIA == VK_NULL_HANDLE
```

<a id="sym-1947877"></a>

## VULKAN_HPP_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8860 · function

```
VULKAN_HPP_NAMESPACE::BufferView::BufferView()
```

Границы Ctags · строки 8860–8860

```
8860 Пустое тело функции.
```

<a id="sym-1947878"></a>

## VULKAN_HPP_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8862 · prototype

```
VULKAN_HPP_NAMESPACE::BufferView::BufferView(BufferView const & rhs)
```

Явное объявление · строки 8862–8862

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947879"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8863 · prototype

```
BufferView & VULKAN_HPP_NAMESPACE::BufferView::operator =(BufferView const & rhs)
```

Явное объявление · строки 8863–8863

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947880"></a>

## VULKAN_HPP_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8866 · prototype

```
VULKAN_HPP_NAMESPACE::BufferView::BufferView(BufferView && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947882)

<a id="sym-1947881"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8867 · prototype

```
BufferView & VULKAN_HPP_NAMESPACE::BufferView::operator =(BufferView && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947883)

<a id="sym-1947882"></a>

## VULKAN_HPP_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8869 · function

```
VULKAN_HPP_NAMESPACE::BufferView::BufferView(BufferView && rhs)
```

AST · строки 8869–8869

```
8869 Инициализирует — : m_bufferView( exchange( rhs.m_bufferView, {} ) )
8869 Пустое тело функции.
```

<a id="sym-1947883"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8871 · function

```
BufferView & VULKAN_HPP_NAMESPACE::BufferView::operator =(BufferView && rhs)
```

Границы Ctags · строки 8871–8875

```
8873 Записывает в m_bufferView значение exchange( rhs.m_bufferView, {} )
8874 Возвращает *this
```

<a id="sym-1947884"></a>

## VULKAN_HPP_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8878 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferView::BufferView(std::nullptr_t)
```

AST · строки 8878–8878

```
8878 Пустое тело функции.
```

<a id="sym-1947885"></a>

## VULKAN_HPP_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8880 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::BufferView::BufferView(VkBufferView bufferView)
```

Границы Ctags · строки 8880–8880

```
8880 Пустое тело функции.
```

<a id="sym-1947886"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8883 · function

```
BufferView & VULKAN_HPP_NAMESPACE::BufferView::operator =(VkBufferView bufferView)
```

Границы Ctags · строки 8883–8887

```
8885 Записывает в m_bufferView значение bufferView
8886 Возвращает *this
```

<a id="sym-1947887"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8890 · function

```
BufferView & VULKAN_HPP_NAMESPACE::BufferView::operator =(std::nullptr_t)
```

Границы Ctags · строки 8890–8894

```
8892 Записывает в m_bufferView значение {}
8893 Возвращает *this
```

<a id="sym-1947888"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator VkBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8896 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::BufferView::operator VkBufferView() const
```

Границы Ctags · строки 8896–8899

```
8898 Возвращает m_bufferView
```

<a id="sym-1947889"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8901 · function

```
VULKAN_HPP_NAMESPACE::BufferView::operator bool() const
```

Результат определяет оператор != для левого операнда m_bufferView и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8901–8904

```
8903 Возвращает m_bufferView != VK_NULL_HANDLE
```

<a id="sym-1947890"></a>

## VULKAN_HPP_NAMESPACE::BufferView::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8906 · function

```
bool VULKAN_HPP_NAMESPACE::BufferView::operator !() const
```

Результат определяет оператор == для левого операнда m_bufferView и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8906–8909

```
8908 Возвращает m_bufferView == VK_NULL_HANDLE
```

<a id="sym-1947891"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8952 · function

```
VULKAN_HPP_NAMESPACE::CommandPool::CommandPool()
```

Границы Ctags · строки 8952–8952

```
8952 Пустое тело функции.
```

<a id="sym-1947892"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8954 · prototype

```
VULKAN_HPP_NAMESPACE::CommandPool::CommandPool(CommandPool const & rhs)
```

Явное объявление · строки 8954–8954

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947893"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8955 · prototype

```
CommandPool & VULKAN_HPP_NAMESPACE::CommandPool::operator =(CommandPool const & rhs)
```

Явное объявление · строки 8955–8955

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947894"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8958 · prototype

```
VULKAN_HPP_NAMESPACE::CommandPool::CommandPool(CommandPool && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947896)

<a id="sym-1947895"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8959 · prototype

```
CommandPool & VULKAN_HPP_NAMESPACE::CommandPool::operator =(CommandPool && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947897)

<a id="sym-1947896"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8961 · function

```
VULKAN_HPP_NAMESPACE::CommandPool::CommandPool(CommandPool && rhs)
```

AST · строки 8961–8961

```
8961 Инициализирует — : m_commandPool( exchange( rhs.m_commandPool, {} ) )
8961 Пустое тело функции.
```

<a id="sym-1947897"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8963 · function

```
CommandPool & VULKAN_HPP_NAMESPACE::CommandPool::operator =(CommandPool && rhs)
```

Границы Ctags · строки 8963–8967

```
8965 Записывает в m_commandPool значение exchange( rhs.m_commandPool, {} )
8966 Возвращает *this
```

<a id="sym-1947898"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8970 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandPool::CommandPool(std::nullptr_t)
```

AST · строки 8970–8970

```
8970 Пустое тело функции.
```

<a id="sym-1947899"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8972 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CommandPool::CommandPool(VkCommandPool commandPool)
```

Границы Ctags · строки 8972–8972

```
8972 Пустое тело функции.
```

<a id="sym-1947900"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8975 · function

```
CommandPool & VULKAN_HPP_NAMESPACE::CommandPool::operator =(VkCommandPool commandPool)
```

Границы Ctags · строки 8975–8979

```
8977 Записывает в m_commandPool значение commandPool
8978 Возвращает *this
```

<a id="sym-1947901"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8982 · function

```
CommandPool & VULKAN_HPP_NAMESPACE::CommandPool::operator =(std::nullptr_t)
```

Границы Ctags · строки 8982–8986

```
8984 Записывает в m_commandPool значение {}
8985 Возвращает *this
```

<a id="sym-1947902"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator VkCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8988 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CommandPool::operator VkCommandPool() const
```

Границы Ctags · строки 8988–8991

```
8990 Возвращает m_commandPool
```

<a id="sym-1947903"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8993 · function

```
VULKAN_HPP_NAMESPACE::CommandPool::operator bool() const
```

Результат определяет оператор != для левого операнда m_commandPool и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8993–8996

```
8995 Возвращает m_commandPool != VK_NULL_HANDLE
```

<a id="sym-1947904"></a>

## VULKAN_HPP_NAMESPACE::CommandPool::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 8998 · function

```
bool VULKAN_HPP_NAMESPACE::CommandPool::operator !() const
```

Результат определяет оператор == для левого операнда m_commandPool и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 8998–9001

```
9000 Возвращает m_commandPool == VK_NULL_HANDLE
```

<a id="sym-1947905"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9044 · function

```
VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache()
```

Границы Ctags · строки 9044–9044

```
9044 Пустое тело функции.
```

<a id="sym-1947906"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9046 · prototype

```
VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache(PipelineCache const & rhs)
```

Явное объявление · строки 9046–9046

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947907"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9047 · prototype

```
PipelineCache & VULKAN_HPP_NAMESPACE::PipelineCache::operator =(PipelineCache const & rhs)
```

Явное объявление · строки 9047–9047

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947908"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9050 · prototype

```
VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache(PipelineCache && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947910)

<a id="sym-1947909"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9051 · prototype

```
PipelineCache & VULKAN_HPP_NAMESPACE::PipelineCache::operator =(PipelineCache && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947911)

<a id="sym-1947910"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9053 · function

```
VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache(PipelineCache && rhs)
```

AST · строки 9053–9053

```
9053 Инициализирует — : m_pipelineCache( exchange( rhs.m_pipelineCache, {} ) )
9053 Пустое тело функции.
```

<a id="sym-1947911"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9055 · function

```
PipelineCache & VULKAN_HPP_NAMESPACE::PipelineCache::operator =(PipelineCache && rhs)
```

Границы Ctags · строки 9055–9059

```
9057 Записывает в m_pipelineCache значение exchange( rhs.m_pipelineCache, {} )
9058 Возвращает *this
```

<a id="sym-1947912"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9062 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache(std::nullptr_t)
```

AST · строки 9062–9062

```
9062 Пустое тело функции.
```

<a id="sym-1947913"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9064 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::PipelineCache::PipelineCache(VkPipelineCache pipelineCache)
```

Границы Ctags · строки 9064–9064

```
9064 Пустое тело функции.
```

<a id="sym-1947914"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9067 · function

```
PipelineCache & VULKAN_HPP_NAMESPACE::PipelineCache::operator =(VkPipelineCache pipelineCache)
```

Границы Ctags · строки 9067–9071

```
9069 Записывает в m_pipelineCache значение pipelineCache
9070 Возвращает *this
```

<a id="sym-1947915"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9074 · function

```
PipelineCache & VULKAN_HPP_NAMESPACE::PipelineCache::operator =(std::nullptr_t)
```

Границы Ctags · строки 9074–9078

```
9076 Записывает в m_pipelineCache значение {}
9077 Возвращает *this
```

<a id="sym-1947916"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator VkPipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9080 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::PipelineCache::operator VkPipelineCache() const
```

Границы Ctags · строки 9080–9083

```
9082 Возвращает m_pipelineCache
```

<a id="sym-1947917"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9085 · function

```
VULKAN_HPP_NAMESPACE::PipelineCache::operator bool() const
```

Результат определяет оператор != для левого операнда m_pipelineCache и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9085–9088

```
9087 Возвращает m_pipelineCache != VK_NULL_HANDLE
```

<a id="sym-1947918"></a>

## VULKAN_HPP_NAMESPACE::PipelineCache::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9090 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineCache::operator !() const
```

Результат определяет оператор == для левого операнда m_pipelineCache и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9090–9093

```
9092 Возвращает m_pipelineCache == VK_NULL_HANDLE
```

<a id="sym-1947919"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9136 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX()
```

Границы Ctags · строки 9136–9136

```
9136 Пустое тело функции.
```

<a id="sym-1947920"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9138 · prototype

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX(CuFunctionNVX const & rhs)
```

Явное объявление · строки 9138–9138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947921"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9139 · prototype

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =(CuFunctionNVX const & rhs)
```

Явное объявление · строки 9139–9139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947922"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9142 · prototype

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX(CuFunctionNVX && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947924)

<a id="sym-1947923"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9143 · prototype

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =(CuFunctionNVX && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947925)

<a id="sym-1947924"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9145 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX(CuFunctionNVX && rhs)
```

AST · строки 9145–9145

```
9145 Инициализирует — : m_cuFunctionNVX( exchange( rhs.m_cuFunctionNVX, {} ) )
9145 Пустое тело функции.
```

<a id="sym-1947925"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9147 · function

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =(CuFunctionNVX && rhs)
```

Границы Ctags · строки 9147–9151

```
9149 Записывает в m_cuFunctionNVX значение exchange( rhs.m_cuFunctionNVX, {} )
9150 Возвращает *this
```

<a id="sym-1947926"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9154 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX(std::nullptr_t)
```

AST · строки 9154–9154

```
9154 Пустое тело функции.
```

<a id="sym-1947927"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9156 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CuFunctionNVX::CuFunctionNVX(VkCuFunctionNVX cuFunctionNVX)
```

Границы Ctags · строки 9156–9156

```
9156 Пустое тело функции.
```

<a id="sym-1947928"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9159 · function

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =(VkCuFunctionNVX cuFunctionNVX)
```

Границы Ctags · строки 9159–9163

```
9161 Записывает в m_cuFunctionNVX значение cuFunctionNVX
9162 Возвращает *this
```

<a id="sym-1947929"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9166 · function

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator =(std::nullptr_t)
```

Границы Ctags · строки 9166–9170

```
9168 Записывает в m_cuFunctionNVX значение {}
9169 Возвращает *this
```

<a id="sym-1947930"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator VkCuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9172 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator VkCuFunctionNVX() const
```

Границы Ctags · строки 9172–9175

```
9174 Возвращает m_cuFunctionNVX
```

<a id="sym-1947931"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9177 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator bool() const
```

Результат определяет оператор != для левого операнда m_cuFunctionNVX и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9177–9180

```
9179 Возвращает m_cuFunctionNVX != VK_NULL_HANDLE
```

<a id="sym-1947932"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9182 · function

```
bool VULKAN_HPP_NAMESPACE::CuFunctionNVX::operator !() const
```

Результат определяет оператор == для левого операнда m_cuFunctionNVX и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9182–9185

```
9184 Возвращает m_cuFunctionNVX == VK_NULL_HANDLE
```

<a id="sym-1947933"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9228 · function

```
VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX()
```

Границы Ctags · строки 9228–9228

```
9228 Пустое тело функции.
```

<a id="sym-1947934"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9230 · prototype

```
VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX(CuModuleNVX const & rhs)
```

Явное объявление · строки 9230–9230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947935"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9231 · prototype

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =(CuModuleNVX const & rhs)
```

Явное объявление · строки 9231–9231

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947936"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9234 · prototype

```
VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX(CuModuleNVX && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947938)

<a id="sym-1947937"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9235 · prototype

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =(CuModuleNVX && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947939)

<a id="sym-1947938"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9237 · function

```
VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX(CuModuleNVX && rhs)
```

AST · строки 9237–9237

```
9237 Инициализирует — : m_cuModuleNVX( exchange( rhs.m_cuModuleNVX, {} ) )
9237 Пустое тело функции.
```

<a id="sym-1947939"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9239 · function

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =(CuModuleNVX && rhs)
```

Границы Ctags · строки 9239–9243

```
9241 Записывает в m_cuModuleNVX значение exchange( rhs.m_cuModuleNVX, {} )
9242 Возвращает *this
```

<a id="sym-1947940"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9246 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX(std::nullptr_t)
```

AST · строки 9246–9246

```
9246 Пустое тело функции.
```

<a id="sym-1947941"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9248 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CuModuleNVX::CuModuleNVX(VkCuModuleNVX cuModuleNVX)
```

Границы Ctags · строки 9248–9248

```
9248 Пустое тело функции.
```

<a id="sym-1947942"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9251 · function

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =(VkCuModuleNVX cuModuleNVX)
```

Границы Ctags · строки 9251–9255

```
9253 Записывает в m_cuModuleNVX значение cuModuleNVX
9254 Возвращает *this
```

<a id="sym-1947943"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9258 · function

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::CuModuleNVX::operator =(std::nullptr_t)
```

Границы Ctags · строки 9258–9262

```
9260 Записывает в m_cuModuleNVX значение {}
9261 Возвращает *this
```

<a id="sym-1947944"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator VkCuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9264 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CuModuleNVX::operator VkCuModuleNVX() const
```

Границы Ctags · строки 9264–9267

```
9266 Возвращает m_cuModuleNVX
```

<a id="sym-1947945"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9269 · function

```
VULKAN_HPP_NAMESPACE::CuModuleNVX::operator bool() const
```

Результат определяет оператор != для левого операнда m_cuModuleNVX и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9269–9272

```
9271 Возвращает m_cuModuleNVX != VK_NULL_HANDLE
```

<a id="sym-1947946"></a>

## VULKAN_HPP_NAMESPACE::CuModuleNVX::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9274 · function

```
bool VULKAN_HPP_NAMESPACE::CuModuleNVX::operator !() const
```

Результат определяет оператор == для левого операнда m_cuModuleNVX и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9274–9277

```
9276 Возвращает m_cuModuleNVX == VK_NULL_HANDLE
```

<a id="sym-1947947"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9321 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV()
```

Границы Ctags · строки 9321–9321

```
9321 Пустое тело функции.
```

<a id="sym-1947948"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9323 · prototype

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV(CudaFunctionNV const & rhs)
```

Явное объявление · строки 9323–9323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947949"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9324 · prototype

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =(CudaFunctionNV const & rhs)
```

Явное объявление · строки 9324–9324

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947950"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9327 · prototype

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV(CudaFunctionNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947952)

<a id="sym-1947951"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9328 · prototype

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =(CudaFunctionNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947953)

<a id="sym-1947952"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9330 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV(CudaFunctionNV && rhs)
```

AST · строки 9330–9330

```
9330 Инициализирует — : m_cudaFunctionNV( exchange( rhs.m_cudaFunctionNV, {} ) )
9330 Пустое тело функции.
```

<a id="sym-1947953"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9332 · function

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =(CudaFunctionNV && rhs)
```

Границы Ctags · строки 9332–9336

```
9334 Записывает в m_cudaFunctionNV значение exchange( rhs.m_cudaFunctionNV, {} )
9335 Возвращает *this
```

<a id="sym-1947954"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9339 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV(std::nullptr_t)
```

AST · строки 9339–9339

```
9339 Пустое тело функции.
```

<a id="sym-1947955"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9341 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CudaFunctionNV::CudaFunctionNV(VkCudaFunctionNV cudaFunctionNV)
```

Границы Ctags · строки 9341–9341

```
9341 Пустое тело функции.
```

<a id="sym-1947956"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9344 · function

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =(VkCudaFunctionNV cudaFunctionNV)
```

Границы Ctags · строки 9344–9348

```
9346 Записывает в m_cudaFunctionNV значение cudaFunctionNV
9347 Возвращает *this
```

<a id="sym-1947957"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9351 · function

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator =(std::nullptr_t)
```

Границы Ctags · строки 9351–9355

```
9353 Записывает в m_cudaFunctionNV значение {}
9354 Возвращает *this
```

<a id="sym-1947958"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator VkCudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9357 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator VkCudaFunctionNV() const
```

Границы Ctags · строки 9357–9360

```
9359 Возвращает m_cudaFunctionNV
```

<a id="sym-1947959"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9362 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator bool() const
```

Результат определяет оператор != для левого операнда m_cudaFunctionNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9362–9365

```
9364 Возвращает m_cudaFunctionNV != VK_NULL_HANDLE
```

<a id="sym-1947960"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9367 · function

```
bool VULKAN_HPP_NAMESPACE::CudaFunctionNV::operator !() const
```

Результат определяет оператор == для левого операнда m_cudaFunctionNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9367–9370

```
9369 Возвращает m_cudaFunctionNV == VK_NULL_HANDLE
```

<a id="sym-1947961"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9415 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV()
```

Границы Ctags · строки 9415–9415

```
9415 Пустое тело функции.
```

<a id="sym-1947962"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9417 · prototype

```
VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV(CudaModuleNV const & rhs)
```

Явное объявление · строки 9417–9417

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947963"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9418 · prototype

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =(CudaModuleNV const & rhs)
```

Явное объявление · строки 9418–9418

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947964"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9421 · prototype

```
VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV(CudaModuleNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947966)

<a id="sym-1947965"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9422 · prototype

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =(CudaModuleNV && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947967)

<a id="sym-1947966"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9424 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV(CudaModuleNV && rhs)
```

AST · строки 9424–9424

```
9424 Инициализирует — : m_cudaModuleNV( exchange( rhs.m_cudaModuleNV, {} ) )
9424 Пустое тело функции.
```

<a id="sym-1947967"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9426 · function

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =(CudaModuleNV && rhs)
```

Границы Ctags · строки 9426–9430

```
9428 Записывает в m_cudaModuleNV значение exchange( rhs.m_cudaModuleNV, {} )
9429 Возвращает *this
```

<a id="sym-1947968"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9433 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV(std::nullptr_t)
```

AST · строки 9433–9433

```
9433 Пустое тело функции.
```

<a id="sym-1947969"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9435 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CudaModuleNV::CudaModuleNV(VkCudaModuleNV cudaModuleNV)
```

Границы Ctags · строки 9435–9435

```
9435 Пустое тело функции.
```

<a id="sym-1947970"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9438 · function

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =(VkCudaModuleNV cudaModuleNV)
```

Границы Ctags · строки 9438–9442

```
9440 Записывает в m_cudaModuleNV значение cudaModuleNV
9441 Возвращает *this
```

<a id="sym-1947971"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9445 · function

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::CudaModuleNV::operator =(std::nullptr_t)
```

Границы Ctags · строки 9445–9449

```
9447 Записывает в m_cudaModuleNV значение {}
9448 Возвращает *this
```

<a id="sym-1947972"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator VkCudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9451 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::CudaModuleNV::operator VkCudaModuleNV() const
```

Границы Ctags · строки 9451–9454

```
9453 Возвращает m_cudaModuleNV
```

<a id="sym-1947973"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9456 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleNV::operator bool() const
```

Результат определяет оператор != для левого операнда m_cudaModuleNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9456–9459

```
9458 Возвращает m_cudaModuleNV != VK_NULL_HANDLE
```

<a id="sym-1947974"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleNV::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9461 · function

```
bool VULKAN_HPP_NAMESPACE::CudaModuleNV::operator !() const
```

Результат определяет оператор == для левого операнда m_cudaModuleNV и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9461–9464

```
9463 Возвращает m_cudaModuleNV == VK_NULL_HANDLE
```

<a id="sym-1947975"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9508 · function

```
VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool()
```

Границы Ctags · строки 9508–9508

```
9508 Пустое тело функции.
```

<a id="sym-1947976"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9510 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool(DescriptorPool const & rhs)
```

Явное объявление · строки 9510–9510

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947977"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9511 · prototype

```
DescriptorPool & VULKAN_HPP_NAMESPACE::DescriptorPool::operator =(DescriptorPool const & rhs)
```

Явное объявление · строки 9511–9511

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947978"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9514 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool(DescriptorPool && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947980)

<a id="sym-1947979"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9515 · prototype

```
DescriptorPool & VULKAN_HPP_NAMESPACE::DescriptorPool::operator =(DescriptorPool && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947981)

<a id="sym-1947980"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9517 · function

```
VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool(DescriptorPool && rhs)
```

AST · строки 9517–9517

```
9517 Инициализирует — : m_descriptorPool( exchange( rhs.m_descriptorPool, {} ) )
9517 Пустое тело функции.
```

<a id="sym-1947981"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9519 · function

```
DescriptorPool & VULKAN_HPP_NAMESPACE::DescriptorPool::operator =(DescriptorPool && rhs)
```

Границы Ctags · строки 9519–9523

```
9521 Записывает в m_descriptorPool значение exchange( rhs.m_descriptorPool, {} )
9522 Возвращает *this
```

<a id="sym-1947982"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9526 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool(std::nullptr_t)
```

AST · строки 9526–9526

```
9526 Пустое тело функции.
```

<a id="sym-1947983"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9528 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorPool::DescriptorPool(VkDescriptorPool descriptorPool)
```

Границы Ctags · строки 9528–9528

```
9528 Пустое тело функции.
```

<a id="sym-1947984"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9531 · function

```
DescriptorPool & VULKAN_HPP_NAMESPACE::DescriptorPool::operator =(VkDescriptorPool descriptorPool)
```

Границы Ctags · строки 9531–9535

```
9533 Записывает в m_descriptorPool значение descriptorPool
9534 Возвращает *this
```

<a id="sym-1947985"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9538 · function

```
DescriptorPool & VULKAN_HPP_NAMESPACE::DescriptorPool::operator =(std::nullptr_t)
```

Границы Ctags · строки 9538–9542

```
9540 Записывает в m_descriptorPool значение {}
9541 Возвращает *this
```

<a id="sym-1947986"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator VkDescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9544 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorPool::operator VkDescriptorPool() const
```

Границы Ctags · строки 9544–9547

```
9546 Возвращает m_descriptorPool
```

<a id="sym-1947987"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9549 · function

```
VULKAN_HPP_NAMESPACE::DescriptorPool::operator bool() const
```

Результат определяет оператор != для левого операнда m_descriptorPool и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9549–9552

```
9551 Возвращает m_descriptorPool != VK_NULL_HANDLE
```

<a id="sym-1947988"></a>

## VULKAN_HPP_NAMESPACE::DescriptorPool::operator !

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9554 · function

```
bool VULKAN_HPP_NAMESPACE::DescriptorPool::operator !() const
```

Результат определяет оператор == для левого операнда m_descriptorPool и правого операнда VK_NULL_HANDLE.

Границы Ctags · строки 9554–9557

```
9556 Возвращает m_descriptorPool == VK_NULL_HANDLE
```

<a id="sym-1947989"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9600 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout()
```

Границы Ctags · строки 9600–9600

```
9600 Пустое тело функции.
```

<a id="sym-1947990"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9602 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(DescriptorSetLayout const & rhs)
```

Явное объявление · строки 9602–9602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1947991"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9603 · prototype

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =(DescriptorSetLayout const & rhs)
```

Явное объявление · строки 9603–9603

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1947992"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9606 · prototype

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(DescriptorSetLayout && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947994)

<a id="sym-1947993"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9607 · prototype

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =(DescriptorSetLayout && rhs)
```

[Разбор связанной реализации](symbols-1948.md#sym-1947995)

<a id="sym-1947994"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9609 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(DescriptorSetLayout && rhs)
```

AST · строки 9609–9609

```
9609 Инициализирует — : m_descriptorSetLayout( exchange( rhs.m_descriptorSetLayout, {} ) )
9609 Пустое тело функции.
```

<a id="sym-1947995"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9611 · function

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =(DescriptorSetLayout && rhs)
```

Границы Ctags · строки 9611–9615

```
9613 Записывает в m_descriptorSetLayout значение exchange( rhs.m_descriptorSetLayout, {} )
9614 Возвращает *this
```

<a id="sym-1947996"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9618 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(std::nullptr_t)
```

AST · строки 9618–9618

```
9618 Пустое тело функции.
```

<a id="sym-1947997"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9620 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(VkDescriptorSetLayout descriptorSetLayout)
```

Границы Ctags · строки 9620–9623

```
9622 Пустое тело функции.
```

<a id="sym-1947998"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9626 · function

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =(VkDescriptorSetLayout descriptorSetLayout)
```

Границы Ctags · строки 9626–9630

```
9628 Записывает в m_descriptorSetLayout значение descriptorSetLayout
9629 Возвращает *this
```

<a id="sym-1947999"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9633 · function

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator =(std::nullptr_t)
```

Границы Ctags · строки 9633–9637

```
9635 Записывает в m_descriptorSetLayout значение {}
9636 Возвращает *this
```

<a id="sym-1948000"></a>

## VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator VkDescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_handles.hpp, строка 9639 · function

```
VULKAN_HPP_TYPESAFE_EXPLICIT VULKAN_HPP_NAMESPACE::DescriptorSetLayout::operator VkDescriptorSetLayout() const
```

Границы Ctags · строки 9639–9642

```
9641 Возвращает m_descriptorSetLayout
```

