# Записи 1597001–1598000

[По модулям](README.md) · [Предыдущий том](symbols-1597.md) · [Следующий том](symbols-1599.md)

<a id="sym-1597001"></a>

## FVulkanCommandBuffer::BindComputeShaderObject

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 173 · prototype

```
void FVulkanCommandBuffer::BindComputeShaderObject(FVulkanShader * VulkanShader)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596967)

<a id="sym-1597002"></a>

## FVulkanCommandBuffer::SetStaticUniformBufferPushConstants

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 175 · prototype

```
void FVulkanCommandBuffer::SetStaticUniformBufferPushConstants(TConstArrayView<uint32> StaticUniformBuffers)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596971)

<a id="sym-1597003"></a>

## FVulkanCommandBuffer::SetBindingPushConstants

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 176 · prototype

```
void FVulkanCommandBuffer::SetBindingPushConstants(EShaderFrequency Frequency,uint64 GlobalsAddressOrFirstBinding,TConstArrayView<uint32> Bindings)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596972)

<a id="sym-1597004"></a>

## FVulkanCommandBuffer::Reset

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 182 · prototype

```
void FVulkanCommandBuffer::Reset()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596963)

<a id="sym-1597005"></a>

## FVulkanCommandBuffer::ResetCurrentState

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 191 · prototype

```
void FVulkanCommandBuffer::ResetCurrentState()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596962)

<a id="sym-1597006"></a>

## FVulkanCommandBuffer::ResetBoundShaderObject

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 192 · prototype

```
void FVulkanCommandBuffer::ResetBoundShaderObject()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596961)

<a id="sym-1597007"></a>

## FVulkanCommandBuffer::AllocMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 196 · prototype

```
void FVulkanCommandBuffer::AllocMemory()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596951)

<a id="sym-1597008"></a>

## FVulkanCommandBuffer::FreeMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 197 · prototype

```
void FVulkanCommandBuffer::FreeMemory()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596953)

<a id="sym-1597009"></a>

## FVulkanCommandBufferPool::FVulkanCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 209 · prototype

```
FVulkanCommandBufferPool::FVulkanCommandBufferPool(FVulkanDevice & InDevice,FVulkanQueue & InQueue,EVulkanCommandBufferType InCommandBufferType)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596973)

<a id="sym-1597010"></a>

## FVulkanCommandBufferPool::~FVulkanCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 210 · prototype

```
FVulkanCommandBufferPool::~FVulkanCommandBufferPool()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596974)

<a id="sym-1597011"></a>

## FVulkanCommandBufferPool::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 212 · function

```
VkCommandPool FVulkanCommandBufferPool::GetHandle() const
```

AST · строки 212–215

```
214 Возвращает Handle
```

<a id="sym-1597012"></a>

## FVulkanCommandBufferPool::GetCS

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 217 · function

```
FCriticalSection * FVulkanCommandBufferPool::GetCS()
```

Применяет унарный оператор & к CS и возвращает результат.

AST · строки 217–220

```
219 Возвращает &CS
```

<a id="sym-1597013"></a>

## FVulkanCommandBufferPool::GetQueue

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 222 · function

```
FVulkanQueue & FVulkanCommandBufferPool::GetQueue()
```

Границы Ctags · строки 222–225

```
224 Возвращает Queue
```

<a id="sym-1597014"></a>

## FVulkanCommandBufferPool::GetCommandBufferType

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 227 · function

```
EVulkanCommandBufferType FVulkanCommandBufferPool::GetCommandBufferType() const
```

AST · строки 227–230

```
229 Возвращает CommandBufferType
```

<a id="sym-1597015"></a>

## FVulkanCommandBufferPool::FreeUnusedCmdBuffers

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 232 · prototype

```
void FVulkanCommandBufferPool::FreeUnusedCmdBuffers(FVulkanQueue * Queue,bool bTrimMemory)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596975)

<a id="sym-1597016"></a>

## FVulkanCommandBufferPool::Create

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 247 · prototype

```
FVulkanCommandBuffer * FVulkanCommandBufferPool::Create()
```

[Разбор связанной реализации](symbols-1597.md#sym-1596976)

<a id="sym-1597017"></a>

## FVulkanCommandBuffer::GetCommandBufferType

Source/Runtime/VulkanRHI/Private/VulkanCommandBuffer.h, строка 253 · function

```
EVulkanCommandBufferType FVulkanCommandBuffer::GetCommandBufferType() const
```

Возвращает результат CommandBufferPool.GetCommandBufferType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает CommandBufferPool.GetCommandBufferType()
```

<a id="sym-1597018"></a>

## VulkanRHI::ENUM_VK_ENTRYPOINTS_ALL

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 20 · prototype

```
VulkanRHI::ENUM_VK_ENTRYPOINTS_ALL(VK_DYNAMICAPI_TO_VULKANRHI)
```

[Одноимённые определения макроса](macros.md#macro-516)

<a id="sym-1597019"></a>

## FWrapLayer::CreateInstance

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 48 · prototype

```
void FWrapLayer::CreateInstance(VkResult Result,const VkInstanceCreateInfo * CreateInfo,VkInstance * Instance)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597575)

<a id="sym-1597020"></a>

## VulkanRHI::FlushDebugWrapperLog

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 341 · prototype

```
void VulkanRHI::FlushDebugWrapperLog()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597513)

<a id="sym-1597021"></a>

## VulkanRHI::vkCreateInstance

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 343 · function

```
VkResult VulkanRHI::vkCreateInstance(const VkInstanceCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkInstance * Instance)
```

AST · строки 343–349

```
345 Вызывает FWrapLayer::CreateInstance(VK_RESULT_MAX_ENUM, CreateInfo, Instance)
346 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateInstance(CreateInfo, Allocator, Instance);
347 Вызывает FWrapLayer::CreateInstance(Result, CreateInfo, Instance)
348 Возвращает Result
```

<a id="sym-1597022"></a>

## VulkanRHI::vkDestroyInstance

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 351 · function

```
void VulkanRHI::vkDestroyInstance(VkInstance Instance,const VkAllocationCallbacks * Allocator)
```

AST · строки 351–356

```
353 Вызывает FWrapLayer::DestroyInstance(VK_RESULT_MAX_ENUM, Instance)
354 Вызывает VULKANAPINAMESPACE::vkDestroyInstance(Instance, Allocator)
355 Вызывает FWrapLayer::DestroyInstance(VK_SUCCESS, Instance)
```

<a id="sym-1597023"></a>

## VulkanRHI::vkEnumeratePhysicalDevices

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 358 · function

```
VkResult VulkanRHI::vkEnumeratePhysicalDevices(VkInstance Instance,uint32 * PhysicalDeviceCount,VkPhysicalDevice * PhysicalDevices)
```

AST · строки 358–364

```
360 Вызывает FWrapLayer::EnumeratePhysicalDevices(VK_RESULT_MAX_ENUM, Instance, PhysicalDeviceCount, PhysicalDevices)
361 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkEnumeratePhysicalDevices(Instance, PhysicalDeviceCount, PhysicalDevices);
362 Вызывает FWrapLayer::EnumeratePhysicalDevices(Result, Instance, PhysicalDeviceCount, PhysicalDevices)
363 Возвращает Result
```

<a id="sym-1597024"></a>

## VulkanRHI::vkEnumerateInstanceVersion

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 366 · function

```
VkResult VulkanRHI::vkEnumerateInstanceVersion(uint32_t * ApiVersion)
```

AST · строки 366–372

```
368 Вызывает FWrapLayer::EnumerateInstanceVersion(VK_RESULT_MAX_ENUM, ApiVersion)
369 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkEnumerateInstanceVersion(ApiVersion);
370 Вызывает FWrapLayer::EnumerateInstanceVersion(Result, ApiVersion)
371 Возвращает Result
```

<a id="sym-1597025"></a>

## VulkanRHI::vkGetPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 374 · function

```
void VulkanRHI::vkGetPhysicalDeviceFeatures(VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceFeatures * Features)
```

AST · строки 374–379

```
376 Вызывает FWrapLayer::GetPhysicalDeviceFeatures(VK_RESULT_MAX_ENUM, PhysicalDevice, Features)
377 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceFeatures(PhysicalDevice, Features)
378 Вызывает FWrapLayer::GetPhysicalDeviceFeatures(VK_SUCCESS, PhysicalDevice, Features)
```

<a id="sym-1597026"></a>

## VulkanRHI::vkGetPhysicalDeviceFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 381 · function

```
void VulkanRHI::vkGetPhysicalDeviceFormatProperties(VkPhysicalDevice PhysicalDevice,VkFormat Format,VkFormatProperties * FormatProperties)
```

AST · строки 381–386

```
383 Вызывает FWrapLayer::GetPhysicalDeviceFormatProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, Format, FormatProperties)
384 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceFormatProperties(PhysicalDevice, Format, FormatProperties)
385 Вызывает FWrapLayer::GetPhysicalDeviceFormatProperties(VK_SUCCESS, PhysicalDevice, Format, FormatProperties)
```

<a id="sym-1597027"></a>

## VulkanRHI::vkGetPhysicalDeviceFormatProperties2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 388 · function

```
void VulkanRHI::vkGetPhysicalDeviceFormatProperties2(VkPhysicalDevice PhysicalDevice,VkFormat Format,VkFormatProperties2 * FormatProperties)
```

AST · строки 388–393

```
390 Вызывает FWrapLayer::GetPhysicalDeviceFormatProperties2(VK_RESULT_MAX_ENUM, PhysicalDevice, Format, FormatProperties)
391 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceFormatProperties2(PhysicalDevice, Format, FormatProperties)
392 Вызывает FWrapLayer::GetPhysicalDeviceFormatProperties2(VK_SUCCESS, PhysicalDevice, Format, FormatProperties)
```

<a id="sym-1597028"></a>

## VulkanRHI::vkGetPhysicalDeviceImageFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 395 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceImageFormatProperties(VkPhysicalDevice PhysicalDevice,VkFormat Format,VkImageType Type,VkImageTiling Tiling,VkImageUsageFlags Usage,VkImageCreateFlags Flags,VkImageFormatProperties * pImageFormatProperties)
```

AST · строки 395–401

```
397 Вызывает FWrapLayer::GetPhysicalDeviceImageFormatProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, Format, Type, Tiling, Usage, Flags, pImageFormatProperties)
398 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceImageFormatProperties(PhysicalDevice, Format, Type, Tiling, Usage, Flags, pImageFormatProperties);
399 Вызывает FWrapLayer::GetPhysicalDeviceImageFormatProperties(Result, PhysicalDevice, Format, Type, Tiling, Usage, Flags, pImageFormatProperties)
400 Возвращает Result
```

<a id="sym-1597029"></a>

## VulkanRHI::vkGetPhysicalDeviceImageFormatProperties2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 403 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceImageFormatProperties2(VkPhysicalDevice PhysicalDevice,const VkPhysicalDeviceImageFormatInfo2 * FormatInfo,VkImageFormatProperties2 * FormatProperties)
```

AST · строки 403–409

```
405 Вызывает FWrapLayer::GetPhysicalDeviceImageFormatProperties2(VK_RESULT_MAX_ENUM, PhysicalDevice, FormatInfo, FormatProperties)
406 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceImageFormatProperties2(PhysicalDevice, FormatInfo, FormatProperties);
407 Вызывает FWrapLayer::GetPhysicalDeviceImageFormatProperties2(Result, PhysicalDevice, FormatInfo, FormatProperties)
408 Возвращает Result
```

<a id="sym-1597030"></a>

## VulkanRHI::vkGetPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 411 · function

```
void VulkanRHI::vkGetPhysicalDeviceProperties(VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceProperties * Properties)
```

AST · строки 411–416

```
413 Вызывает FWrapLayer::GetPhysicalDeviceProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, Properties)
414 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceProperties(PhysicalDevice, Properties)
415 Вызывает FWrapLayer::GetPhysicalDeviceProperties(VK_SUCCESS, PhysicalDevice, Properties)
```

<a id="sym-1597031"></a>

## VulkanRHI::vkGetPhysicalDeviceMemoryProperties2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 418 · function

```
void VulkanRHI::vkGetPhysicalDeviceMemoryProperties2(VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceMemoryProperties2 * pMemoryProperties)
```

AST · строки 418–423

```
420 Вызывает FWrapLayer::GetPhysicalDeviceMemoryProperties2(VK_RESULT_MAX_ENUM, PhysicalDevice, pMemoryProperties)
421 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceMemoryProperties2(PhysicalDevice, pMemoryProperties)
422 Вызывает FWrapLayer::GetPhysicalDeviceMemoryProperties2(VK_SUCCESS, PhysicalDevice, pMemoryProperties)
```

<a id="sym-1597032"></a>

## VulkanRHI::vkGetPhysicalDeviceProperties2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 425 · function

```
void VulkanRHI::vkGetPhysicalDeviceProperties2(VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceProperties2 * Properties)
```

AST · строки 425–430

```
427 Вызывает FWrapLayer::GetPhysicalDeviceProperties2(VK_RESULT_MAX_ENUM, PhysicalDevice, Properties)
428 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceProperties2(PhysicalDevice, Properties)
429 Вызывает FWrapLayer::GetPhysicalDeviceProperties2(VK_SUCCESS, PhysicalDevice, Properties)
```

<a id="sym-1597033"></a>

## VulkanRHI::vkGetPhysicalDeviceFeatures2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 432 · function

```
void VulkanRHI::vkGetPhysicalDeviceFeatures2(VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceFeatures2 * Features)
```

AST · строки 432–437

```
434 Вызывает FWrapLayer::GetPhysicalDeviceFeatures2(VK_RESULT_MAX_ENUM, PhysicalDevice, Features)
435 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceFeatures2(PhysicalDevice, Features)
436 Вызывает FWrapLayer::GetPhysicalDeviceFeatures2(VK_SUCCESS, PhysicalDevice, Features)
```

<a id="sym-1597034"></a>

## VulkanRHI::vkGetPhysicalDeviceFragmentShadingRatesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 439 · function

```
void VulkanRHI::vkGetPhysicalDeviceFragmentShadingRatesKHR(VkPhysicalDevice PhysicalDevice,uint32 * FragmentShadingRateCount,VkPhysicalDeviceFragmentShadingRateKHR * FragmentShadingRates)
```

AST · строки 439–444

```
441 Вызывает FWrapLayer::GetPhysicalDeviceFragmentShadingRatesKHR(VK_RESULT_MAX_ENUM, PhysicalDevice, FragmentShadingRateCount, FragmentShadingRates)
442 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceFragmentShadingRatesKHR(PhysicalDevice, FragmentShadingRateCount, FragmentShadingRates)
443 Вызывает FWrapLayer::GetPhysicalDeviceFragmentShadingRatesKHR(VK_SUCCESS, PhysicalDevice, FragmentShadingRateCount, FragmentShadingRates)
```

<a id="sym-1597035"></a>

## VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 446 · function

```
void VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties(VkPhysicalDevice PhysicalDevice,uint32 * QueueFamilyPropertyCount,VkQueueFamilyProperties * QueueFamilyProperties)
```

AST · строки 446–451

```
448 Вызывает FWrapLayer::GetPhysicalDeviceQueueFamilyProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties)
449 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceQueueFamilyProperties(PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties)
450 Вызывает FWrapLayer::GetPhysicalDeviceQueueFamilyProperties(VK_SUCCESS, PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties)
```

<a id="sym-1597036"></a>

## VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 453 · function

```
void VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties2(VkPhysicalDevice PhysicalDevice,uint32 * QueueFamilyPropertyCount,VkQueueFamilyProperties2 * QueueFamilyProperties)
```

AST · строки 453–458

```
455 Вызывает FWrapLayer::GetPhysicalDeviceQueueFamilyProperties2(VK_RESULT_MAX_ENUM, PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties)
456 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceQueueFamilyProperties2(PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties)
457 Вызывает FWrapLayer::GetPhysicalDeviceQueueFamilyProperties2(VK_SUCCESS, PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties)
```

<a id="sym-1597037"></a>

## VulkanRHI::vkGetPhysicalDeviceMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 460 · function

```
void VulkanRHI::vkGetPhysicalDeviceMemoryProperties(VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceMemoryProperties * MemoryProperties)
```

AST · строки 460–465

```
462 Вызывает FWrapLayer::GetPhysicalDeviceMemoryProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, MemoryProperties)
463 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceMemoryProperties(PhysicalDevice, MemoryProperties)
464 Вызывает FWrapLayer::GetPhysicalDeviceMemoryProperties(VK_SUCCESS, PhysicalDevice, MemoryProperties)
```

<a id="sym-1597038"></a>

## VulkanRHI::vkGetInstanceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 467 · function

```
PFN_vkVoidFunction VulkanRHI::vkGetInstanceProcAddr(VkInstance Instance,const char * Name)
```

AST · строки 467–473

```
469 Вызывает FWrapLayer::GetInstanceProcAddr(VK_RESULT_MAX_ENUM, Instance, Name, nullptr)
470 Объявляет — PFN_vkVoidFunction Function = VULKANAPINAMESPACE::vkGetInstanceProcAddr(Instance, Name);
471 Вызывает FWrapLayer::GetInstanceProcAddr(VK_SUCCESS, Instance, Name, Function)
472 Возвращает Function
```

<a id="sym-1597039"></a>

## VulkanRHI::vkGetDeviceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 475 · function

```
PFN_vkVoidFunction VulkanRHI::vkGetDeviceProcAddr(VkDevice Device,const char * Name)
```

AST · строки 475–481

```
477 Вызывает FWrapLayer::GetDeviceProcAddr(VK_RESULT_MAX_ENUM, Device, Name, nullptr)
478 Объявляет — PFN_vkVoidFunction Function = VULKANAPINAMESPACE::vkGetDeviceProcAddr(Device, Name);
479 Вызывает FWrapLayer::GetDeviceProcAddr(VK_SUCCESS, Device, Name, Function)
480 Возвращает Function
```

<a id="sym-1597040"></a>

## VulkanRHI::vkCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 483 · function

```
VkResult VulkanRHI::vkCreateDevice(VkPhysicalDevice PhysicalDevice,const VkDeviceCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkDevice * Device)
```

AST · строки 483–489

```
485 Вызывает FWrapLayer::CreateDevice(VK_RESULT_MAX_ENUM, PhysicalDevice, CreateInfo, Device)
486 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateDevice(PhysicalDevice, CreateInfo, Allocator, Device);
487 Вызывает FWrapLayer::CreateDevice(Result, PhysicalDevice, CreateInfo, Device)
488 Возвращает Result
```

<a id="sym-1597041"></a>

## VulkanRHI::vkDestroyDevice

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 491 · function

```
void VulkanRHI::vkDestroyDevice(VkDevice Device,const VkAllocationCallbacks * Allocator)
```

AST · строки 491–496

```
493 Вызывает FWrapLayer::DestroyDevice(VK_RESULT_MAX_ENUM, Device)
494 Вызывает VULKANAPINAMESPACE::vkDestroyDevice(Device, Allocator)
495 Вызывает FWrapLayer::DestroyDevice(VK_SUCCESS, Device)
```

<a id="sym-1597042"></a>

## VulkanRHI::vkEnumerateInstanceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 498 · function

```
VkResult VulkanRHI::vkEnumerateInstanceExtensionProperties(const char * LayerName,uint32 * PropertyCount,VkExtensionProperties * Properties)
```

AST · строки 498–504

```
500 Вызывает FWrapLayer::EnumerateInstanceExtensionProperties(VK_RESULT_MAX_ENUM, LayerName, PropertyCount, Properties)
501 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkEnumerateInstanceExtensionProperties(LayerName, PropertyCount, Properties);
503 Возвращает Result
```

<a id="sym-1597043"></a>

## VulkanRHI::vkEnumerateDeviceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 506 · function

```
VkResult VulkanRHI::vkEnumerateDeviceExtensionProperties(VkPhysicalDevice PhysicalDevice,const char * LayerName,uint32 * PropertyCount,VkExtensionProperties * Properties)
```

AST · строки 506–512

```
508 Вызывает FWrapLayer::EnumerateDeviceExtensionProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, LayerName, PropertyCount, Properties)
509 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkEnumerateDeviceExtensionProperties(PhysicalDevice, LayerName, PropertyCount, Properties);
510 Вызывает FWrapLayer::EnumerateDeviceExtensionProperties(VK_SUCCESS, PhysicalDevice, LayerName, PropertyCount, Properties)
511 Возвращает Result
```

<a id="sym-1597044"></a>

## VulkanRHI::vkEnumerateInstanceLayerProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 514 · function

```
VkResult VulkanRHI::vkEnumerateInstanceLayerProperties(uint32 * PropertyCount,VkLayerProperties * Properties)
```

AST · строки 514–520

```
516 Вызывает FWrapLayer::EnumerateInstanceLayerProperties(VK_RESULT_MAX_ENUM, PropertyCount, Properties)
517 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkEnumerateInstanceLayerProperties(PropertyCount, Properties);
518 Вызывает FWrapLayer::EnumerateInstanceLayerProperties(VK_SUCCESS, PropertyCount, Properties)
519 Возвращает Result
```

<a id="sym-1597045"></a>

## VulkanRHI::vkEnumerateDeviceLayerProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 522 · function

```
VkResult VulkanRHI::vkEnumerateDeviceLayerProperties(VkPhysicalDevice PhysicalDevice,uint32 * PropertyCount,VkLayerProperties * Properties)
```

AST · строки 522–528

```
524 Вызывает FWrapLayer::EnumerateDeviceLayerProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, PropertyCount, Properties)
525 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkEnumerateDeviceLayerProperties(PhysicalDevice, PropertyCount, Properties);
526 Вызывает FWrapLayer::EnumerateDeviceLayerProperties(VK_SUCCESS, PhysicalDevice, PropertyCount, Properties)
527 Возвращает Result
```

<a id="sym-1597046"></a>

## VulkanRHI::vkGetDeviceQueue

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 530 · function

```
void VulkanRHI::vkGetDeviceQueue(VkDevice Device,uint32 QueueFamilyIndex,uint32 QueueIndex,VkQueue * Queue)
```

AST · строки 530–535

```
532 Вызывает FWrapLayer::GetDeviceQueue(VK_RESULT_MAX_ENUM, Device, QueueFamilyIndex, QueueIndex, Queue)
533 Вызывает VULKANAPINAMESPACE::vkGetDeviceQueue(Device, QueueFamilyIndex, QueueIndex, Queue)
534 Вызывает FWrapLayer::GetDeviceQueue(VK_SUCCESS, Device, QueueFamilyIndex, QueueIndex, Queue)
```

<a id="sym-1597047"></a>

## VulkanRHI::vkQueueSubmit

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 537 · function

```
VkResult VulkanRHI::vkQueueSubmit(VkQueue Queue,uint32 SubmitCount,const VkSubmitInfo * Submits,VkFence Fence)
```

AST · строки 537–543

```
539 Вызывает FWrapLayer::QueueSubmit(VK_RESULT_MAX_ENUM, Queue, SubmitCount, Submits, Fence)
540 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkQueueSubmit(Queue, SubmitCount, Submits, Fence);
541 Вызывает FWrapLayer::QueueSubmit(Result, Queue, SubmitCount, Submits, Fence)
542 Возвращает Result
```

<a id="sym-1597048"></a>

## VulkanRHI::vkQueueWaitIdle

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 544 · function

```
VkResult VulkanRHI::vkQueueWaitIdle(VkQueue Queue)
```

AST · строки 544–550

```
546 Вызывает FWrapLayer::QueueWaitIdle(VK_RESULT_MAX_ENUM, Queue)
547 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkQueueWaitIdle(Queue);
548 Вызывает FWrapLayer::QueueWaitIdle(Result, Queue)
549 Возвращает Result
```

<a id="sym-1597049"></a>

## VulkanRHI::vkDeviceWaitIdle

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 552 · function

```
VkResult VulkanRHI::vkDeviceWaitIdle(VkDevice Device)
```

AST · строки 552–558

```
554 Вызывает FWrapLayer::DeviceWaitIdle(VK_RESULT_MAX_ENUM, Device)
555 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkDeviceWaitIdle(Device);
556 Вызывает FWrapLayer::DeviceWaitIdle(VK_SUCCESS, Device)
557 Возвращает Result
```

<a id="sym-1597050"></a>

## VulkanRHI::vkAllocateMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 560 · function

```
VkResult VulkanRHI::vkAllocateMemory(VkDevice Device,const VkMemoryAllocateInfo * AllocateInfo,const VkAllocationCallbacks * Allocator,VkDeviceMemory * Memory)
```

AST · строки 560–566

```
562 Вызывает FWrapLayer::AllocateMemory(VK_RESULT_MAX_ENUM, Device, AllocateInfo, Memory)
563 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkAllocateMemory(Device, AllocateInfo, Allocator, Memory);
564 Вызывает FWrapLayer::AllocateMemory(Result, Device, AllocateInfo, Memory)
565 Возвращает Result
```

<a id="sym-1597051"></a>

## VulkanRHI::vkFreeMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 568 · function

```
void VulkanRHI::vkFreeMemory(VkDevice Device,VkDeviceMemory Memory,const VkAllocationCallbacks * Allocator)
```

AST · строки 568–573

```
570 Вызывает FWrapLayer::FreeMemory(VK_RESULT_MAX_ENUM, Device, Memory)
571 Вызывает VULKANAPINAMESPACE::vkFreeMemory(Device, Memory, Allocator)
572 Вызывает FWrapLayer::FreeMemory(VK_SUCCESS, Device, Memory)
```

<a id="sym-1597052"></a>

## VulkanRHI::vkMapMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 575 · function

```
VkResult VulkanRHI::vkMapMemory(VkDevice Device,VkDeviceMemory Memory,VkDeviceSize Offset,VkDeviceSize Size,VkMemoryMapFlags Flags,void ** Data)
```

AST · строки 575–581

```
577 Вызывает FWrapLayer::MapMemory(VK_RESULT_MAX_ENUM, Device, Memory, Offset, Size, Flags, Data)
578 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkMapMemory(Device, Memory, Offset, Size, Flags, Data);
579 Вызывает FWrapLayer::MapMemory(Result, Device, Memory, Offset, Size, Flags, Data)
580 Возвращает Result
```

<a id="sym-1597053"></a>

## VulkanRHI::vkUnmapMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 583 · function

```
void VulkanRHI::vkUnmapMemory(VkDevice Device,VkDeviceMemory Memory)
```

AST · строки 583–588

```
585 Вызывает FWrapLayer::UnmapMemory(VK_RESULT_MAX_ENUM, Device, Memory)
586 Вызывает VULKANAPINAMESPACE::vkUnmapMemory(Device, Memory)
587 Вызывает FWrapLayer::UnmapMemory(VK_SUCCESS, Device, Memory)
```

<a id="sym-1597054"></a>

## VulkanRHI::vkFlushMappedMemoryRanges

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 590 · function

```
VkResult VulkanRHI::vkFlushMappedMemoryRanges(VkDevice Device,uint32 MemoryRangeCount,const VkMappedMemoryRange * MemoryRanges)
```

AST · строки 590–596

```
592 Вызывает FWrapLayer::FlushMappedMemoryRanges(VK_RESULT_MAX_ENUM, Device, MemoryRangeCount, MemoryRanges)
593 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkFlushMappedMemoryRanges(Device, MemoryRangeCount, MemoryRanges);
594 Вызывает FWrapLayer::FlushMappedMemoryRanges(Result, Device, MemoryRangeCount, MemoryRanges)
595 Возвращает Result
```

<a id="sym-1597055"></a>

## VulkanRHI::vkInvalidateMappedMemoryRanges

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 598 · function

```
VkResult VulkanRHI::vkInvalidateMappedMemoryRanges(VkDevice Device,uint32 MemoryRangeCount,const VkMappedMemoryRange * MemoryRanges)
```

AST · строки 598–604

```
600 Вызывает FWrapLayer::InvalidateMappedMemoryRanges(VK_RESULT_MAX_ENUM, Device, MemoryRangeCount, MemoryRanges)
601 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkInvalidateMappedMemoryRanges(Device, MemoryRangeCount, MemoryRanges);
602 Вызывает FWrapLayer::InvalidateMappedMemoryRanges(Result, Device, MemoryRangeCount, MemoryRanges)
603 Возвращает Result
```

<a id="sym-1597056"></a>

## VulkanRHI::vkGetDeviceMemoryCommitment

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 606 · function

```
void VulkanRHI::vkGetDeviceMemoryCommitment(VkDevice Device,VkDeviceMemory Memory,VkDeviceSize * pCommittedMemoryInBytes)
```

AST · строки 606–611

```
608 Вызывает FWrapLayer::GetDeviceMemoryCommitment(VK_RESULT_MAX_ENUM, Device, Memory, pCommittedMemoryInBytes)
609 Вызывает VULKANAPINAMESPACE::vkGetDeviceMemoryCommitment(Device, Memory, pCommittedMemoryInBytes)
610 Вызывает FWrapLayer::GetDeviceMemoryCommitment(VK_SUCCESS, Device, Memory, pCommittedMemoryInBytes)
```

<a id="sym-1597057"></a>

## VulkanRHI::vkBindBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 613 · function

```
VkResult VulkanRHI::vkBindBufferMemory(VkDevice Device,VkBuffer Buffer,VkDeviceMemory Memory,VkDeviceSize MemoryOffset)
```

AST · строки 613–619

```
615 Вызывает FWrapLayer::BindBufferMemory(VK_RESULT_MAX_ENUM, Device, Buffer, Memory, MemoryOffset)
616 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkBindBufferMemory(Device, Buffer, Memory, MemoryOffset);
617 Вызывает FWrapLayer::BindBufferMemory(Result, Device, Buffer, Memory, MemoryOffset)
618 Возвращает Result
```

<a id="sym-1597058"></a>

## VulkanRHI::vkBindImageMemory

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 621 · function

```
VkResult VulkanRHI::vkBindImageMemory(VkDevice Device,VkImage Image,VkDeviceMemory Memory,VkDeviceSize MemoryOffset)
```

AST · строки 621–627

```
623 Вызывает FWrapLayer::BindImageMemory(VK_RESULT_MAX_ENUM, Device, Image, Memory, MemoryOffset)
624 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkBindImageMemory(Device, Image, Memory, MemoryOffset);
625 Вызывает FWrapLayer::BindImageMemory(Result, Device, Image, Memory, MemoryOffset)
626 Возвращает Result
```

<a id="sym-1597059"></a>

## VulkanRHI::vkGetBufferMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 629 · function

```
void VulkanRHI::vkGetBufferMemoryRequirements(VkDevice Device,VkBuffer Buffer,VkMemoryRequirements * MemoryRequirements)
```

AST · строки 629–634

```
631 Вызывает FWrapLayer::GetBufferMemoryRequirements(VK_RESULT_MAX_ENUM, Device, Buffer, MemoryRequirements)
632 Вызывает VULKANAPINAMESPACE::vkGetBufferMemoryRequirements(Device, Buffer, MemoryRequirements)
633 Вызывает FWrapLayer::GetBufferMemoryRequirements(VK_SUCCESS, Device, Buffer, MemoryRequirements)
```

<a id="sym-1597060"></a>

## VulkanRHI::vkGetImageMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 636 · function

```
void VulkanRHI::vkGetImageMemoryRequirements(VkDevice Device,VkImage Image,VkMemoryRequirements * MemoryRequirements)
```

AST · строки 636–641

```
638 Вызывает FWrapLayer::GetImageMemoryRequirements(VK_RESULT_MAX_ENUM, Device, Image, MemoryRequirements)
639 Вызывает VULKANAPINAMESPACE::vkGetImageMemoryRequirements(Device, Image, MemoryRequirements)
640 Вызывает FWrapLayer::GetImageMemoryRequirements(VK_SUCCESS, Device, Image, MemoryRequirements)
```

<a id="sym-1597061"></a>

## VulkanRHI::vkGetImageSparseMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 643 · function

```
void VulkanRHI::vkGetImageSparseMemoryRequirements(VkDevice Device,VkImage Image,uint32 * pSparseMemoryRequirementCount,VkSparseImageMemoryRequirements * pSparseMemoryRequirements)
```

AST · строки 643–648

```
645 Вызывает FWrapLayer::GetImageSparseMemoryRequirements(VK_RESULT_MAX_ENUM, Device, Image, pSparseMemoryRequirementCount, pSparseMemoryRequirements)
646 Вызывает VULKANAPINAMESPACE::vkGetImageSparseMemoryRequirements(Device, Image, pSparseMemoryRequirementCount, pSparseMemoryRequirements)
647 Вызывает FWrapLayer::GetImageSparseMemoryRequirements(VK_SUCCESS, Device, Image, pSparseMemoryRequirementCount, pSparseMemoryRequirements)
```

<a id="sym-1597062"></a>

## VulkanRHI::vkGetPhysicalDeviceSparseImageFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 650 · function

```
void VulkanRHI::vkGetPhysicalDeviceSparseImageFormatProperties(VkPhysicalDevice PhysicalDevice,VkFormat Format,VkImageType Type,VkSampleCountFlagBits Samples,VkImageUsageFlags Usage,VkImageTiling Tiling,uint32 * pPropertyCount,VkSparseImageFormatProperties * pProperties)
```

AST · строки 650–655

```
652 Вызывает FWrapLayer::GetPhysicalDeviceSparseImageFormatProperties(VK_RESULT_MAX_ENUM, PhysicalDevice, Format, Type, Samples, Usage, Tiling, pPropertyCount, pProperties)
653 Вызывает VULKANAPINAMESPACE::vkGetPhysicalDeviceSparseImageFormatProperties(PhysicalDevice, Format, Type, Samples, Usage, Tiling, pPropertyCount, pProperties)
654 Вызывает FWrapLayer::GetPhysicalDeviceSparseImageFormatProperties(VK_SUCCESS, PhysicalDevice, Format, Type, Samples, Usage, Tiling, pPropertyCount, pProperties)
```

<a id="sym-1597063"></a>

## VulkanRHI::vkQueueBindSparse

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 657 · function

```
VkResult VulkanRHI::vkQueueBindSparse(VkQueue Queue,uint32 BindInfoCount,const VkBindSparseInfo * pBindInfo,VkFence Fence)
```

AST · строки 657–663

```
659 Вызывает FWrapLayer::QueueBindSparse(VK_RESULT_MAX_ENUM, Queue, BindInfoCount, pBindInfo, Fence)
660 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkQueueBindSparse(Queue, BindInfoCount, pBindInfo, Fence);
661 Вызывает FWrapLayer::QueueBindSparse(Result, Queue, BindInfoCount, pBindInfo, Fence)
662 Возвращает Result
```

<a id="sym-1597064"></a>

## VulkanRHI::vkCreateFence

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 665 · function

```
VkResult VulkanRHI::vkCreateFence(VkDevice Device,const VkFenceCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkFence * Fence)
```

AST · строки 665–671

```
667 Вызывает FWrapLayer::CreateFence(VK_RESULT_MAX_ENUM, Device, CreateInfo, Fence)
668 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateFence(Device, CreateInfo, Allocator, Fence);
669 Вызывает FWrapLayer::CreateFence(Result, Device, CreateInfo, Fence)
670 Возвращает Result
```

<a id="sym-1597065"></a>

## VulkanRHI::vkDestroyFence

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 673 · function

```
void VulkanRHI::vkDestroyFence(VkDevice Device,VkFence Fence,const VkAllocationCallbacks * Allocator)
```

AST · строки 673–678

```
675 Вызывает FWrapLayer::DestroyFence(VK_RESULT_MAX_ENUM, Device, Fence)
676 Вызывает VULKANAPINAMESPACE::vkDestroyFence(Device, Fence, Allocator)
677 Вызывает FWrapLayer::DestroyFence(VK_SUCCESS, Device, Fence)
```

<a id="sym-1597066"></a>

## VulkanRHI::vkResetFences

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 680 · function

```
VkResult VulkanRHI::vkResetFences(VkDevice Device,uint32 FenceCount,const VkFence * Fences)
```

AST · строки 680–686

```
682 Вызывает FWrapLayer::ResetFences(VK_RESULT_MAX_ENUM, Device, FenceCount, Fences)
683 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkResetFences(Device, FenceCount, Fences);
684 Вызывает FWrapLayer::ResetFences(Result, Device, FenceCount, Fences)
685 Возвращает Result
```

<a id="sym-1597067"></a>

## VulkanRHI::vkGetFenceStatus

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 688 · function

```
VkResult VulkanRHI::vkGetFenceStatus(VkDevice Device,VkFence Fence)
```

AST · строки 688–694

```
690 Вызывает FWrapLayer::GetFenceStatus(VK_RESULT_MAX_ENUM, Device, Fence)
691 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetFenceStatus(Device, Fence);
692 Вызывает FWrapLayer::GetFenceStatus(Result, Device, Fence)
693 Возвращает Result
```

<a id="sym-1597068"></a>

## VulkanRHI::vkWaitForFences

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 696 · function

```
VkResult VulkanRHI::vkWaitForFences(VkDevice Device,uint32 FenceCount,const VkFence * Fences,VkBool32 bWaitAll,uint64_t Timeout)
```

AST · строки 696–702

```
698 Вызывает FWrapLayer::WaitForFences(VK_RESULT_MAX_ENUM, Device, FenceCount, Fences, bWaitAll, Timeout)
699 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkWaitForFences(Device, FenceCount, Fences, bWaitAll, Timeout);
700 Вызывает FWrapLayer::WaitForFences(Result, Device, FenceCount, Fences, bWaitAll, Timeout)
701 Возвращает Result
```

<a id="sym-1597069"></a>

## VulkanRHI::vkCreateSemaphore

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 704 · function

```
VkResult VulkanRHI::vkCreateSemaphore(VkDevice Device,const VkSemaphoreCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkSemaphore * Semaphore)
```

AST · строки 704–710

```
706 Вызывает FWrapLayer::CreateSemaphore(VK_RESULT_MAX_ENUM, Device, CreateInfo, Semaphore)
707 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateSemaphore(Device, CreateInfo, Allocator, Semaphore);
708 Вызывает FWrapLayer::CreateSemaphore(Result, Device, CreateInfo, Semaphore)
709 Возвращает Result
```

<a id="sym-1597070"></a>

## VulkanRHI::vkDestroySemaphore

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 713 · function

```
void VulkanRHI::vkDestroySemaphore(VkDevice Device,VkSemaphore Semaphore,const VkAllocationCallbacks * Allocator)
```

AST · строки 713–718

```
715 Вызывает FWrapLayer::DestroySemaphore(VK_RESULT_MAX_ENUM, Device, Semaphore)
716 Вызывает VULKANAPINAMESPACE::vkDestroySemaphore(Device, Semaphore, Allocator)
717 Вызывает FWrapLayer::DestroySemaphore(VK_SUCCESS, Device, Semaphore)
```

<a id="sym-1597071"></a>

## VulkanRHI::vkCreateEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 720 · function

```
VkResult VulkanRHI::vkCreateEvent(VkDevice Device,const VkEventCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkEvent * Event)
```

AST · строки 720–726

```
722 Вызывает FWrapLayer::CreateEvent(VK_RESULT_MAX_ENUM, Device, CreateInfo, Event)
723 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateEvent(Device, CreateInfo, Allocator, Event);
724 Вызывает FWrapLayer::CreateEvent(Result, Device, CreateInfo, Event)
725 Возвращает Result
```

<a id="sym-1597072"></a>

## VulkanRHI::vkDestroyEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 728 · function

```
void VulkanRHI::vkDestroyEvent(VkDevice Device,VkEvent Event,const VkAllocationCallbacks * Allocator)
```

AST · строки 728–733

```
730 Вызывает FWrapLayer::DestroyEvent(VK_RESULT_MAX_ENUM, Device, Event)
731 Вызывает VULKANAPINAMESPACE::vkDestroyEvent(Device, Event, Allocator)
732 Вызывает FWrapLayer::DestroyEvent(VK_SUCCESS, Device, Event)
```

<a id="sym-1597073"></a>

## VulkanRHI::vkGetEventStatus

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 735 · function

```
VkResult VulkanRHI::vkGetEventStatus(VkDevice Device,VkEvent Event)
```

AST · строки 735–741

```
737 Вызывает FWrapLayer::GetEventStatus(VK_RESULT_MAX_ENUM, Device, Event)
738 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetEventStatus(Device, Event);
739 Вызывает FWrapLayer::GetEventStatus(Result, Device, Event)
740 Возвращает Result
```

<a id="sym-1597074"></a>

## VulkanRHI::vkSetEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 743 · function

```
VkResult VulkanRHI::vkSetEvent(VkDevice Device,VkEvent Event)
```

AST · строки 743–749

```
745 Вызывает FWrapLayer::SetEvent(VK_RESULT_MAX_ENUM, Device, Event)
746 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkSetEvent(Device, Event);
747 Вызывает FWrapLayer::SetEvent(Result, Device, Event)
748 Возвращает Result
```

<a id="sym-1597075"></a>

## VulkanRHI::vkResetEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 751 · function

```
VkResult VulkanRHI::vkResetEvent(VkDevice Device,VkEvent Event)
```

AST · строки 751–757

```
753 Вызывает FWrapLayer::ResetEvent(VK_RESULT_MAX_ENUM, Device, Event)
754 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkResetEvent(Device, Event);
755 Вызывает FWrapLayer::ResetEvent(Result, Device, Event)
756 Возвращает Result
```

<a id="sym-1597076"></a>

## VulkanRHI::vkCreateQueryPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 759 · function

```
VkResult VulkanRHI::vkCreateQueryPool(VkDevice Device,const VkQueryPoolCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkQueryPool * QueryPool)
```

AST · строки 759–765

```
761 Вызывает FWrapLayer::CreateQueryPool(VK_RESULT_MAX_ENUM, Device, CreateInfo, QueryPool)
762 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateQueryPool(Device, CreateInfo, Allocator, QueryPool);
763 Вызывает FWrapLayer::CreateQueryPool(Result, Device, CreateInfo, QueryPool)
764 Возвращает Result
```

<a id="sym-1597077"></a>

## VulkanRHI::vkDestroyQueryPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 767 · function

```
void VulkanRHI::vkDestroyQueryPool(VkDevice Device,VkQueryPool QueryPool,const VkAllocationCallbacks * Allocator)
```

AST · строки 767–772

```
769 Вызывает FWrapLayer::DestroyQueryPool(VK_RESULT_MAX_ENUM, Device, QueryPool)
770 Вызывает VULKANAPINAMESPACE::vkDestroyQueryPool(Device, QueryPool, Allocator)
771 Вызывает FWrapLayer::DestroyQueryPool(VK_SUCCESS, Device, QueryPool)
```

<a id="sym-1597078"></a>

## VulkanRHI::vkGetQueryPoolResults

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 774 · function

```
VkResult VulkanRHI::vkGetQueryPoolResults(VkDevice Device,VkQueryPool QueryPool,uint32 FirstQuery,uint32 QueryCount,size_t DataSize,void * Data,VkDeviceSize Stride,VkQueryResultFlags Flags)
```

AST · строки 774–781

```
777 Вызывает FWrapLayer::GetQueryPoolResults(VK_RESULT_MAX_ENUM, Device, QueryPool, FirstQuery, QueryCount, DataSize, Data, Stride, Flags)
778 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetQueryPoolResults(Device, QueryPool, FirstQuery, QueryCount, DataSize, Data, Stride, Flags);
779 Вызывает FWrapLayer::GetQueryPoolResults(Result, Device, QueryPool, FirstQuery, QueryCount, DataSize, Data, Stride, Flags)
780 Возвращает Result
```

<a id="sym-1597079"></a>

## VulkanRHI::vkCreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 783 · function

```
VkResult VulkanRHI::vkCreateBuffer(VkDevice Device,const VkBufferCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkBuffer * Buffer)
```

AST · строки 783–789

```
785 Вызывает FWrapLayer::CreateBuffer(VK_RESULT_MAX_ENUM, Device, CreateInfo, Buffer)
786 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateBuffer(Device, CreateInfo, Allocator, Buffer);
787 Вызывает FWrapLayer::CreateBuffer(Result, Device, CreateInfo, Buffer)
788 Возвращает Result
```

<a id="sym-1597080"></a>

## VulkanRHI::vkDestroyBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 791 · function

```
void VulkanRHI::vkDestroyBuffer(VkDevice Device,VkBuffer Buffer,const VkAllocationCallbacks * Allocator)
```

AST · строки 791–796

```
793 Вызывает FWrapLayer::DestroyBuffer(VK_RESULT_MAX_ENUM, Device, Buffer)
794 Вызывает VULKANAPINAMESPACE::vkDestroyBuffer(Device, Buffer, Allocator)
795 Вызывает FWrapLayer::DestroyBuffer(VK_SUCCESS, Device, Buffer)
```

<a id="sym-1597081"></a>

## VulkanRHI::vkCreateBufferView

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 798 · function

```
VkResult VulkanRHI::vkCreateBufferView(VkDevice Device,const VkBufferViewCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkBufferView * View)
```

AST · строки 798–804

```
800 Вызывает FWrapLayer::CreateBufferView(VK_RESULT_MAX_ENUM, Device, CreateInfo, View)
801 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateBufferView(Device, CreateInfo, Allocator, View);
802 Вызывает FWrapLayer::CreateBufferView(Result, Device, CreateInfo, View)
803 Возвращает Result
```

<a id="sym-1597082"></a>

## VulkanRHI::vkDestroyBufferView

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 806 · function

```
void VulkanRHI::vkDestroyBufferView(VkDevice Device,VkBufferView BufferView,const VkAllocationCallbacks * Allocator)
```

AST · строки 806–811

```
808 Вызывает FWrapLayer::DestroyBufferView(VK_RESULT_MAX_ENUM, Device, BufferView)
809 Вызывает VULKANAPINAMESPACE::vkDestroyBufferView(Device, BufferView, Allocator)
810 Вызывает FWrapLayer::DestroyBufferView(VK_RESULT_MAX_ENUM, Device, BufferView)
```

<a id="sym-1597083"></a>

## VulkanRHI::vkCreateImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 813 · function

```
VkResult VulkanRHI::vkCreateImage(VkDevice Device,const VkImageCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkImage * Image)
```

AST · строки 813–819

```
815 Вызывает FWrapLayer::CreateImage(VK_RESULT_MAX_ENUM, Device, CreateInfo, Image)
816 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateImage(Device, CreateInfo, Allocator, Image);
817 Вызывает FWrapLayer::CreateImage(Result, Device, CreateInfo, Image)
818 Возвращает Result
```

<a id="sym-1597084"></a>

## VulkanRHI::vkDestroyImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 821 · function

```
void VulkanRHI::vkDestroyImage(VkDevice Device,VkImage Image,const VkAllocationCallbacks * Allocator)
```

AST · строки 821–826

```
823 Вызывает FWrapLayer::DestroyImage(VK_RESULT_MAX_ENUM, Device, Image)
824 Вызывает VULKANAPINAMESPACE::vkDestroyImage(Device, Image, Allocator)
825 Вызывает FWrapLayer::DestroyImage(VK_SUCCESS, Device, Image)
```

<a id="sym-1597085"></a>

## VulkanRHI::vkGetImageSubresourceLayout

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 828 · function

```
void VulkanRHI::vkGetImageSubresourceLayout(VkDevice Device,VkImage Image,const VkImageSubresource * Subresource,VkSubresourceLayout * Layout)
```

AST · строки 828–833

```
830 Вызывает FWrapLayer::GetImageSubresourceLayout(VK_RESULT_MAX_ENUM, Device, Image, Subresource, Layout)
831 Вызывает VULKANAPINAMESPACE::vkGetImageSubresourceLayout(Device, Image, Subresource, Layout)
832 Вызывает FWrapLayer::GetImageSubresourceLayout(VK_SUCCESS, Device, Image, Subresource, Layout)
```

<a id="sym-1597086"></a>

## VulkanRHI::vkGetImageSubresourceLayout2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 835 · function

```
void VulkanRHI::vkGetImageSubresourceLayout2KHR(VkDevice Device,VkImage Image,const VkImageSubresource2KHR * Subresource,VkSubresourceLayout2KHR * Layout)
```

AST · строки 835–840

```
837 Вызывает FWrapLayer::GetImageSubresourceLayout2(VK_RESULT_MAX_ENUM, Device, Image, Subresource, Layout)
838 Вызывает VULKANAPINAMESPACE::vkGetImageSubresourceLayout2KHR(Device, Image, Subresource, Layout)
839 Вызывает FWrapLayer::GetImageSubresourceLayout2(VK_SUCCESS, Device, Image, Subresource, Layout)
```

<a id="sym-1597087"></a>

## VulkanRHI::vkCreateImageView

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 842 · function

```
VkResult VulkanRHI::vkCreateImageView(VkDevice Device,const VkImageViewCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkImageView * View)
```

AST · строки 842–848

```
844 Вызывает FWrapLayer::CreateImageView(VK_RESULT_MAX_ENUM, Device, CreateInfo, View)
845 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateImageView(Device, CreateInfo, Allocator, View);
846 Вызывает FWrapLayer::CreateImageView(Result, Device, CreateInfo, View)
847 Возвращает Result
```

<a id="sym-1597088"></a>

## VulkanRHI::vkDestroyImageView

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 850 · function

```
void VulkanRHI::vkDestroyImageView(VkDevice Device,VkImageView ImageView,const VkAllocationCallbacks * Allocator)
```

AST · строки 850–855

```
852 Вызывает FWrapLayer::DestroyImageView(VK_RESULT_MAX_ENUM, Device, ImageView)
853 Вызывает VULKANAPINAMESPACE::vkDestroyImageView(Device, ImageView, Allocator)
854 Вызывает FWrapLayer::DestroyImageView(VK_SUCCESS, Device, ImageView)
```

<a id="sym-1597089"></a>

## VulkanRHI::vkCreateShaderModule

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 857 · function

```
VkResult VulkanRHI::vkCreateShaderModule(VkDevice Device,const VkShaderModuleCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkShaderModule * ShaderModule)
```

AST · строки 857–863

```
859 Вызывает FWrapLayer::CreateShaderModule(VK_RESULT_MAX_ENUM, Device, CreateInfo, ShaderModule)
860 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateShaderModule(Device, CreateInfo, Allocator, ShaderModule);
861 Вызывает FWrapLayer::CreateShaderModule(Result, Device, CreateInfo, ShaderModule)
862 Возвращает Result
```

<a id="sym-1597090"></a>

## VulkanRHI::vkDestroyShaderModule

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 865 · function

```
void VulkanRHI::vkDestroyShaderModule(VkDevice Device,VkShaderModule ShaderModule,const VkAllocationCallbacks * Allocator)
```

AST · строки 865–870

```
867 Вызывает FWrapLayer::DestroyShaderModule(VK_RESULT_MAX_ENUM, Device, ShaderModule)
868 Вызывает VULKANAPINAMESPACE::vkDestroyShaderModule(Device, ShaderModule, Allocator)
869 Вызывает FWrapLayer::DestroyShaderModule(VK_SUCCESS, Device, ShaderModule)
```

<a id="sym-1597091"></a>

## VulkanRHI::vkCreatePipelineCache

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 872 · function

```
VkResult VulkanRHI::vkCreatePipelineCache(VkDevice Device,const VkPipelineCacheCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkPipelineCache * PipelineCache)
```

AST · строки 872–878

```
874 Вызывает FWrapLayer::CreatePipelineCache(VK_RESULT_MAX_ENUM, Device, CreateInfo, PipelineCache)
875 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreatePipelineCache(Device, CreateInfo, Allocator, PipelineCache);
876 Вызывает FWrapLayer::CreatePipelineCache(Result, Device, CreateInfo, PipelineCache)
877 Возвращает Result
```

<a id="sym-1597092"></a>

## VulkanRHI::vkDestroyPipelineCache

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 880 · function

```
void VulkanRHI::vkDestroyPipelineCache(VkDevice Device,VkPipelineCache PipelineCache,const VkAllocationCallbacks * Allocator)
```

AST · строки 880–885

```
882 Вызывает FWrapLayer::DestroyPipelineCache(VK_RESULT_MAX_ENUM, Device, PipelineCache)
883 Вызывает VULKANAPINAMESPACE::vkDestroyPipelineCache(Device, PipelineCache, Allocator)
884 Вызывает FWrapLayer::DestroyPipelineCache(VK_SUCCESS, Device, PipelineCache)
```

<a id="sym-1597093"></a>

## VulkanRHI::vkGetPipelineCacheData

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 887 · function

```
VkResult VulkanRHI::vkGetPipelineCacheData(VkDevice Device,VkPipelineCache PipelineCache,size_t * DataSize,void * Data)
```

AST · строки 887–893

```
889 Вызывает FWrapLayer::GetPipelineCacheData(VK_RESULT_MAX_ENUM, Device, PipelineCache, DataSize, Data)
890 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPipelineCacheData(Device, PipelineCache, DataSize, Data);
891 Вызывает FWrapLayer::GetPipelineCacheData(Result, Device, PipelineCache, DataSize, Data)
892 Возвращает Result
```

<a id="sym-1597094"></a>

## VulkanRHI::vkMergePipelineCaches

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 895 · function

```
VkResult VulkanRHI::vkMergePipelineCaches(VkDevice Device,VkPipelineCache DestCache,uint32 SourceCacheCount,const VkPipelineCache * SrcCaches)
```

AST · строки 895–901

```
897 Вызывает FWrapLayer::MergePipelineCaches(VK_RESULT_MAX_ENUM, Device, DestCache, SourceCacheCount, SrcCaches)
898 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkMergePipelineCaches(Device, DestCache, SourceCacheCount, SrcCaches);
899 Вызывает FWrapLayer::MergePipelineCaches(Result, Device, DestCache, SourceCacheCount, SrcCaches)
900 Возвращает Result
```

<a id="sym-1597095"></a>

## VulkanRHI::vkCreateGraphicsPipelines

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 903 · function

```
VkResult VulkanRHI::vkCreateGraphicsPipelines(VkDevice Device,VkPipelineCache PipelineCache,uint32 CreateInfoCount,const VkGraphicsPipelineCreateInfo * CreateInfos,const VkAllocationCallbacks * Allocator,VkPipeline * Pipelines)
```

AST · строки 903–909

```
905 Вызывает FWrapLayer::CreateGraphicsPipelines(VK_RESULT_MAX_ENUM, Device, PipelineCache, CreateInfoCount, CreateInfos, Pipelines)
906 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateGraphicsPipelines(Device, PipelineCache, CreateInfoCount, CreateInfos, Allocator, Pipelines);
907 Вызывает FWrapLayer::CreateGraphicsPipelines(Result, Device, PipelineCache, CreateInfoCount, CreateInfos, Pipelines)
908 Возвращает Result
```

<a id="sym-1597096"></a>

## VulkanRHI::vkCreateComputePipelines

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 911 · function

```
VkResult VulkanRHI::vkCreateComputePipelines(VkDevice Device,VkPipelineCache PipelineCache,uint32 CreateInfoCount,const VkComputePipelineCreateInfo * CreateInfos,const VkAllocationCallbacks * Allocator,VkPipeline * Pipelines)
```

AST · строки 911–917

```
913 Вызывает FWrapLayer::CreateComputePipelines(VK_RESULT_MAX_ENUM, Device, PipelineCache, CreateInfoCount, CreateInfos, Pipelines)
914 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateComputePipelines(Device, PipelineCache, CreateInfoCount, CreateInfos, Allocator, Pipelines);
915 Вызывает FWrapLayer::CreateComputePipelines(Result, Device, PipelineCache, CreateInfoCount, CreateInfos, Pipelines)
916 Возвращает Result
```

<a id="sym-1597097"></a>

## VulkanRHI::vkDestroyPipeline

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 919 · function

```
void VulkanRHI::vkDestroyPipeline(VkDevice Device,VkPipeline Pipeline,const VkAllocationCallbacks * Allocator)
```

AST · строки 919–924

```
921 Вызывает FWrapLayer::DestroyPipeline(VK_RESULT_MAX_ENUM, Device, Pipeline)
922 Вызывает VULKANAPINAMESPACE::vkDestroyPipeline(Device, Pipeline, Allocator)
923 Вызывает FWrapLayer::DestroyPipeline(VK_SUCCESS, Device, Pipeline)
```

<a id="sym-1597098"></a>

## VulkanRHI::vkCreatePipelineLayout

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 926 · function

```
VkResult VulkanRHI::vkCreatePipelineLayout(VkDevice Device,const VkPipelineLayoutCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkPipelineLayout * PipelineLayout)
```

AST · строки 926–932

```
928 Вызывает FWrapLayer::CreatePipelineLayout(VK_RESULT_MAX_ENUM, Device, CreateInfo, PipelineLayout)
929 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreatePipelineLayout(Device, CreateInfo, Allocator, PipelineLayout);
930 Вызывает FWrapLayer::CreatePipelineLayout(Result, Device, CreateInfo, PipelineLayout)
931 Возвращает Result
```

<a id="sym-1597099"></a>

## VulkanRHI::vkDestroyPipelineLayout

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 934 · function

```
void VulkanRHI::vkDestroyPipelineLayout(VkDevice Device,VkPipelineLayout PipelineLayout,const VkAllocationCallbacks * Allocator)
```

AST · строки 934–939

```
936 Вызывает FWrapLayer::DestroyPipelineLayout(VK_RESULT_MAX_ENUM, Device, PipelineLayout)
937 Вызывает VULKANAPINAMESPACE::vkDestroyPipelineLayout(Device, PipelineLayout, Allocator)
938 Вызывает FWrapLayer::DestroyPipelineLayout(VK_SUCCESS, Device, PipelineLayout)
```

<a id="sym-1597100"></a>

## VulkanRHI::vkCreateSampler

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 941 · function

```
VkResult VulkanRHI::vkCreateSampler(VkDevice Device,const VkSamplerCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkSampler * Sampler)
```

AST · строки 941–947

```
943 Вызывает FWrapLayer::CreateSampler(VK_RESULT_MAX_ENUM, Device, CreateInfo, Sampler)
944 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateSampler(Device, CreateInfo, Allocator, Sampler);
945 Вызывает FWrapLayer::CreateSampler(Result, Device, CreateInfo, Sampler)
946 Возвращает Result
```

<a id="sym-1597101"></a>

## VulkanRHI::vkDestroySampler

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 949 · function

```
void VulkanRHI::vkDestroySampler(VkDevice Device,VkSampler Sampler,const VkAllocationCallbacks * Allocator)
```

AST · строки 949–954

```
951 Вызывает FWrapLayer::DestroySampler(VK_RESULT_MAX_ENUM, Device, Sampler)
952 Вызывает VULKANAPINAMESPACE::vkDestroySampler(Device, Sampler, Allocator)
953 Вызывает FWrapLayer::DestroySampler(VK_RESULT_MAX_ENUM, Device, Sampler)
```

<a id="sym-1597102"></a>

## VulkanRHI::vkCreateDescriptorSetLayout

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 956 · function

```
VkResult VulkanRHI::vkCreateDescriptorSetLayout(VkDevice Device,const VkDescriptorSetLayoutCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkDescriptorSetLayout * SetLayout)
```

AST · строки 956–962

```
958 Вызывает FWrapLayer::CreateDescriptorSetLayout(VK_RESULT_MAX_ENUM, Device, CreateInfo, SetLayout)
959 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateDescriptorSetLayout(Device, CreateInfo, Allocator, SetLayout);
960 Вызывает FWrapLayer::CreateDescriptorSetLayout(Result, Device, CreateInfo, SetLayout)
961 Возвращает Result
```

<a id="sym-1597103"></a>

## VulkanRHI::vkDestroyDescriptorSetLayout

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 964 · function

```
void VulkanRHI::vkDestroyDescriptorSetLayout(VkDevice Device,VkDescriptorSetLayout DescriptorSetLayout,const VkAllocationCallbacks * Allocator)
```

AST · строки 964–969

```
966 Вызывает FWrapLayer::DestroyDescriptorSetLayout(VK_RESULT_MAX_ENUM, Device, DescriptorSetLayout)
967 Вызывает VULKANAPINAMESPACE::vkDestroyDescriptorSetLayout(Device, DescriptorSetLayout, Allocator)
968 Вызывает FWrapLayer::DestroyDescriptorSetLayout(VK_SUCCESS, Device, DescriptorSetLayout)
```

<a id="sym-1597104"></a>

## VulkanRHI::vkCreateDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 971 · function

```
VkResult VulkanRHI::vkCreateDescriptorPool(VkDevice Device,const VkDescriptorPoolCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkDescriptorPool * DescriptorPool)
```

AST · строки 971–977

```
973 Вызывает FWrapLayer::CreateDescriptorPool(VK_RESULT_MAX_ENUM, Device, CreateInfo, DescriptorPool)
974 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateDescriptorPool(Device, CreateInfo, Allocator, DescriptorPool);
975 Вызывает FWrapLayer::CreateDescriptorPool(Result, Device, CreateInfo, DescriptorPool)
976 Возвращает Result
```

<a id="sym-1597105"></a>

## VulkanRHI::vkDestroyDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 979 · function

```
void VulkanRHI::vkDestroyDescriptorPool(VkDevice Device,VkDescriptorPool DescriptorPool,const VkAllocationCallbacks * Allocator)
```

AST · строки 979–984

```
981 Вызывает FWrapLayer::DestroyDescriptorPool(VK_RESULT_MAX_ENUM, Device, DescriptorPool)
982 Вызывает VULKANAPINAMESPACE::vkDestroyDescriptorPool(Device, DescriptorPool, Allocator)
983 Вызывает FWrapLayer::DestroyDescriptorPool(VK_SUCCESS, Device, DescriptorPool)
```

<a id="sym-1597106"></a>

## VulkanRHI::vkResetDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 986 · function

```
VkResult VulkanRHI::vkResetDescriptorPool(VkDevice Device,VkDescriptorPool DescriptorPool,VkDescriptorPoolResetFlags Flags)
```

AST · строки 986–992

```
988 Вызывает FWrapLayer::ResetDescriptorPool(VK_RESULT_MAX_ENUM, Device, DescriptorPool, Flags)
989 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkResetDescriptorPool(Device, DescriptorPool, Flags);
990 Вызывает FWrapLayer::ResetDescriptorPool(Result, Device, DescriptorPool, Flags)
991 Возвращает Result
```

<a id="sym-1597107"></a>

## VulkanRHI::vkAllocateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 994 · function

```
VkResult VulkanRHI::vkAllocateDescriptorSets(VkDevice Device,const VkDescriptorSetAllocateInfo * AllocateInfo,VkDescriptorSet * DescriptorSets)
```

AST · строки 994–1000

```
996 Вызывает FWrapLayer::AllocateDescriptorSets(VK_RESULT_MAX_ENUM, Device, AllocateInfo, DescriptorSets)
997 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkAllocateDescriptorSets(Device, AllocateInfo, DescriptorSets);
998 Вызывает FWrapLayer::AllocateDescriptorSets(Result, Device, AllocateInfo, DescriptorSets)
999 Возвращает Result
```

<a id="sym-1597108"></a>

## VulkanRHI::vkFreeDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1002 · function

```
VkResult VulkanRHI::vkFreeDescriptorSets(VkDevice Device,VkDescriptorPool DescriptorPool,uint32 DescriptorSetCount,const VkDescriptorSet * DescriptorSets)
```

AST · строки 1002–1008

```
1004 Вызывает FWrapLayer::FreeDescriptorSets(VK_RESULT_MAX_ENUM, Device, DescriptorPool, DescriptorSetCount, DescriptorSets)
1005 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkFreeDescriptorSets(Device, DescriptorPool, DescriptorSetCount, DescriptorSets);
1006 Вызывает FWrapLayer::FreeDescriptorSets(Result, Device, DescriptorPool, DescriptorSetCount, DescriptorSets)
1007 Возвращает Result
```

<a id="sym-1597109"></a>

## VulkanRHI::vkUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1010 · function

```
void VulkanRHI::vkUpdateDescriptorSets(VkDevice Device,uint32 DescriptorWriteCount,const VkWriteDescriptorSet * DescriptorWrites,uint32 DescriptorCopyCount,const VkCopyDescriptorSet * DescriptorCopies)
```

AST · строки 1010–1015

```
1012 Вызывает FWrapLayer::UpdateDescriptorSets(VK_RESULT_MAX_ENUM, Device, DescriptorWriteCount, DescriptorWrites, DescriptorCopyCount, DescriptorCopies)
1013 Вызывает VULKANAPINAMESPACE::vkUpdateDescriptorSets(Device, DescriptorWriteCount, DescriptorWrites, DescriptorCopyCount, DescriptorCopies)
1014 Вызывает FWrapLayer::UpdateDescriptorSets(VK_SUCCESS, Device, DescriptorWriteCount, DescriptorWrites, DescriptorCopyCount, DescriptorCopies)
```

<a id="sym-1597110"></a>

## VulkanRHI::vkCreateFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1017 · function

```
VkResult VulkanRHI::vkCreateFramebuffer(VkDevice Device,const VkFramebufferCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkFramebuffer * Framebuffer)
```

AST · строки 1017–1023

```
1019 Вызывает FWrapLayer::CreateFramebuffer(VK_RESULT_MAX_ENUM, Device, CreateInfo, Framebuffer)
1020 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateFramebuffer(Device, CreateInfo, Allocator, Framebuffer);
1021 Вызывает FWrapLayer::CreateFramebuffer(Result, Device, CreateInfo, Framebuffer)
1022 Возвращает Result
```

<a id="sym-1597111"></a>

## VulkanRHI::vkDestroyFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1025 · function

```
void VulkanRHI::vkDestroyFramebuffer(VkDevice Device,VkFramebuffer Framebuffer,const VkAllocationCallbacks * Allocator)
```

AST · строки 1025–1030

```
1027 Вызывает FWrapLayer::DestroyFramebuffer(VK_RESULT_MAX_ENUM, Device, Framebuffer)
1028 Вызывает VULKANAPINAMESPACE::vkDestroyFramebuffer(Device, Framebuffer, Allocator)
1029 Вызывает FWrapLayer::DestroyFramebuffer(VK_SUCCESS, Device, Framebuffer)
```

<a id="sym-1597112"></a>

## VulkanRHI::vkCreateRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1032 · function

```
VkResult VulkanRHI::vkCreateRenderPass(VkDevice Device,const VkRenderPassCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkRenderPass * RenderPass)
```

AST · строки 1032–1038

```
1034 Вызывает FWrapLayer::CreateRenderPass(VK_RESULT_MAX_ENUM, Device, CreateInfo, RenderPass)
1035 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateRenderPass(Device, CreateInfo, Allocator, RenderPass);
1036 Вызывает FWrapLayer::CreateRenderPass(Result, Device, CreateInfo, RenderPass)
1037 Возвращает Result
```

<a id="sym-1597113"></a>

## VulkanRHI::vkCreateRenderPass2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1040 · function

```
VkResult VulkanRHI::vkCreateRenderPass2KHR(VkDevice Device,const VkRenderPassCreateInfo2 * CreateInfo,const VkAllocationCallbacks * Allocator,VkRenderPass * RenderPass)
```

AST · строки 1040–1046

```
1042 Вызывает FWrapLayer::CreateRenderPass2KHR(VK_RESULT_MAX_ENUM, Device, CreateInfo, RenderPass)
1043 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateRenderPass2KHR(Device, CreateInfo, Allocator, RenderPass);
1044 Вызывает FWrapLayer::CreateRenderPass2KHR(Result, Device, CreateInfo, RenderPass)
1045 Возвращает Result
```

<a id="sym-1597114"></a>

## VulkanRHI::vkDestroyRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1048 · function

```
void VulkanRHI::vkDestroyRenderPass(VkDevice Device,VkRenderPass RenderPass,const VkAllocationCallbacks * Allocator)
```

AST · строки 1048–1053

```
1050 Вызывает FWrapLayer::DestroyRenderPass(VK_RESULT_MAX_ENUM, Device, RenderPass)
1051 Вызывает VULKANAPINAMESPACE::vkDestroyRenderPass(Device, RenderPass, Allocator)
1052 Вызывает FWrapLayer::DestroyRenderPass(VK_SUCCESS, Device, RenderPass)
```

<a id="sym-1597115"></a>

## VulkanRHI::vkGetRenderAreaGranularity

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1055 · function

```
void VulkanRHI::vkGetRenderAreaGranularity(VkDevice Device,VkRenderPass RenderPass,VkExtent2D * pGranularity)
```

AST · строки 1055–1060

```
1057 Вызывает FWrapLayer::GetRenderAreaGranularity(VK_RESULT_MAX_ENUM, Device, RenderPass, pGranularity)
1058 Вызывает VULKANAPINAMESPACE::vkGetRenderAreaGranularity(Device, RenderPass, pGranularity)
1059 Вызывает FWrapLayer::GetRenderAreaGranularity(VK_SUCCESS, Device, RenderPass, pGranularity)
```

<a id="sym-1597116"></a>

## VulkanRHI::vkCreateCommandPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1062 · function

```
VkResult VulkanRHI::vkCreateCommandPool(VkDevice Device,const VkCommandPoolCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkCommandPool * CommandPool)
```

AST · строки 1062–1068

```
1064 Вызывает FWrapLayer::CreateCommandPool(VK_RESULT_MAX_ENUM, Device, CreateInfo, CommandPool)
1065 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateCommandPool(Device, CreateInfo, Allocator, CommandPool);
1066 Вызывает FWrapLayer::CreateCommandPool(Result, Device, CreateInfo, CommandPool)
1067 Возвращает Result
```

<a id="sym-1597117"></a>

## VulkanRHI::vkDestroyCommandPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1070 · function

```
void VulkanRHI::vkDestroyCommandPool(VkDevice Device,VkCommandPool CommandPool,const VkAllocationCallbacks * Allocator)
```

AST · строки 1070–1075

```
1072 Вызывает FWrapLayer::DestroyCommandPool(VK_RESULT_MAX_ENUM, Device, CommandPool)
1073 Вызывает VULKANAPINAMESPACE::vkDestroyCommandPool(Device, CommandPool, Allocator)
1074 Вызывает FWrapLayer::DestroyCommandPool(VK_SUCCESS, Device, CommandPool)
```

<a id="sym-1597118"></a>

## VulkanRHI::vkResetCommandPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1077 · function

```
VkResult VulkanRHI::vkResetCommandPool(VkDevice Device,VkCommandPool CommandPool,VkCommandPoolResetFlags Flags)
```

AST · строки 1077–1083

```
1079 Вызывает FWrapLayer::ResetCommandPool(VK_RESULT_MAX_ENUM, Device, CommandPool, Flags)
1080 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkResetCommandPool(Device, CommandPool, Flags);
1081 Вызывает FWrapLayer::ResetCommandPool(Result, Device, CommandPool, Flags)
1082 Возвращает Result
```

<a id="sym-1597119"></a>

## VulkanRHI::vkTrimCommandPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1085 · function

```
void VulkanRHI::vkTrimCommandPool(VkDevice Device,VkCommandPool CommandPool,VkCommandPoolTrimFlags Flags)
```

AST · строки 1085–1090

```
1087 Вызывает FWrapLayer::TrimCommandPool(VK_RESULT_MAX_ENUM, Device, CommandPool, Flags)
1088 Вызывает VULKANAPINAMESPACE::vkTrimCommandPool(Device, CommandPool, Flags)
1089 Вызывает FWrapLayer::TrimCommandPool(VK_SUCCESS, Device, CommandPool, Flags)
```

<a id="sym-1597120"></a>

## VulkanRHI::vkAllocateCommandBuffers

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1092 · function

```
VkResult VulkanRHI::vkAllocateCommandBuffers(VkDevice Device,const VkCommandBufferAllocateInfo * AllocateInfo,VkCommandBuffer * CommandBuffers)
```

AST · строки 1092–1098

```
1094 Вызывает FWrapLayer::AllocateCommandBuffers(VK_RESULT_MAX_ENUM, Device, AllocateInfo, CommandBuffers)
1095 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkAllocateCommandBuffers(Device, AllocateInfo, CommandBuffers);
1096 Вызывает FWrapLayer::AllocateCommandBuffers(Result, Device, AllocateInfo, CommandBuffers)
1097 Возвращает Result
```

<a id="sym-1597121"></a>

## VulkanRHI::vkFreeCommandBuffers

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1100 · function

```
void VulkanRHI::vkFreeCommandBuffers(VkDevice Device,VkCommandPool CommandPool,uint32 CommandBufferCount,const VkCommandBuffer * CommandBuffers)
```

AST · строки 1100–1105

```
1102 Вызывает FWrapLayer::FreeCommandBuffers(VK_RESULT_MAX_ENUM, Device, CommandPool, CommandBufferCount, CommandBuffers)
1103 Вызывает VULKANAPINAMESPACE::vkFreeCommandBuffers(Device, CommandPool, CommandBufferCount, CommandBuffers)
1104 Вызывает FWrapLayer::FreeCommandBuffers(VK_SUCCESS, Device, CommandPool, CommandBufferCount, CommandBuffers)
```

<a id="sym-1597122"></a>

## VulkanRHI::vkBeginCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1107 · function

```
VkResult VulkanRHI::vkBeginCommandBuffer(VkCommandBuffer CommandBuffer,const VkCommandBufferBeginInfo * BeginInfo)
```

AST · строки 1107–1113

```
1109 Вызывает FWrapLayer::BeginCommandBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, BeginInfo)
1110 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkBeginCommandBuffer(CommandBuffer, BeginInfo);
1111 Вызывает FWrapLayer::BeginCommandBuffer(Result, CommandBuffer, BeginInfo)
1112 Возвращает Result
```

<a id="sym-1597123"></a>

## VulkanRHI::vkEndCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1115 · function

```
VkResult VulkanRHI::vkEndCommandBuffer(VkCommandBuffer CommandBuffer)
```

AST · строки 1115–1121

```
1117 Вызывает FWrapLayer::EndCommandBuffer(VK_RESULT_MAX_ENUM, CommandBuffer)
1118 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkEndCommandBuffer(CommandBuffer);
1119 Вызывает FWrapLayer::EndCommandBuffer(Result, CommandBuffer)
1120 Возвращает Result
```

<a id="sym-1597124"></a>

## VulkanRHI::vkResetCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1123 · function

```
VkResult VulkanRHI::vkResetCommandBuffer(VkCommandBuffer CommandBuffer,VkCommandBufferResetFlags Flags)
```

AST · строки 1123–1129

```
1125 Вызывает FWrapLayer::ResetCommandBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, Flags)
1126 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkResetCommandBuffer(CommandBuffer, Flags);
1127 Вызывает FWrapLayer::ResetCommandBuffer(Result, CommandBuffer, Flags)
1128 Возвращает Result
```

<a id="sym-1597125"></a>

## VulkanRHI::vkCmdBindPipeline

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1131 · function

```
void VulkanRHI::vkCmdBindPipeline(VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipeline Pipeline)
```

AST · строки 1131–1136

```
1133 Вызывает FWrapLayer::CmdBindPipeline(VK_RESULT_MAX_ENUM, CommandBuffer, PipelineBindPoint, Pipeline)
1134 Вызывает VULKANAPINAMESPACE::vkCmdBindPipeline(CommandBuffer, PipelineBindPoint, Pipeline)
1135 Вызывает FWrapLayer::CmdBindPipeline(VK_SUCCESS, CommandBuffer, PipelineBindPoint, Pipeline)
```

<a id="sym-1597126"></a>

## VulkanRHI::vkCmdSetViewport

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1138 · function

```
void VulkanRHI::vkCmdSetViewport(VkCommandBuffer CommandBuffer,uint32 FirstViewport,uint32 ViewportCount,const VkViewport * Viewports)
```

AST · строки 1138–1143

```
1140 Вызывает FWrapLayer::CmdSetViewport(VK_RESULT_MAX_ENUM, CommandBuffer, FirstViewport, ViewportCount, Viewports)
1141 Вызывает VULKANAPINAMESPACE::vkCmdSetViewport(CommandBuffer, FirstViewport, ViewportCount, Viewports)
1142 Вызывает FWrapLayer::CmdSetViewport(VK_SUCCESS, CommandBuffer, FirstViewport, ViewportCount, Viewports)
```

<a id="sym-1597127"></a>

## VulkanRHI::vkCmdSetScissor

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1145 · function

```
void VulkanRHI::vkCmdSetScissor(VkCommandBuffer CommandBuffer,uint32 FirstScissor,uint32 ScissorCount,const VkRect2D * Scissors)
```

AST · строки 1145–1150

```
1147 Вызывает FWrapLayer::CmdSetScissor(VK_RESULT_MAX_ENUM, CommandBuffer, FirstScissor, ScissorCount, Scissors)
1148 Вызывает VULKANAPINAMESPACE::vkCmdSetScissor(CommandBuffer, FirstScissor, ScissorCount, Scissors)
1149 Вызывает FWrapLayer::CmdSetScissor(VK_SUCCESS, CommandBuffer, FirstScissor, ScissorCount, Scissors)
```

<a id="sym-1597128"></a>

## VulkanRHI::vkCmdSetLineWidth

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1152 · function

```
void VulkanRHI::vkCmdSetLineWidth(VkCommandBuffer CommandBuffer,float LineWidth)
```

AST · строки 1152–1157

```
1154 Вызывает FWrapLayer::CmdSetLineWidth(VK_RESULT_MAX_ENUM, CommandBuffer, LineWidth)
1155 Вызывает VULKANAPINAMESPACE::vkCmdSetLineWidth(CommandBuffer, LineWidth)
1156 Вызывает FWrapLayer::CmdSetLineWidth(VK_SUCCESS, CommandBuffer, LineWidth)
```

<a id="sym-1597129"></a>

## VulkanRHI::vkCmdSetDepthBias

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1159 · function

```
void VulkanRHI::vkCmdSetDepthBias(VkCommandBuffer CommandBuffer,float DepthBiasConstantFactor,float DepthBiasClamp,float DepthBiasSlopeFactor)
```

AST · строки 1159–1164

```
1161 Вызывает FWrapLayer::CmdSetDepthBias(VK_RESULT_MAX_ENUM, CommandBuffer, DepthBiasConstantFactor, DepthBiasClamp, DepthBiasSlopeFactor)
1162 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthBias(CommandBuffer, DepthBiasConstantFactor, DepthBiasClamp, DepthBiasSlopeFactor)
1163 Вызывает FWrapLayer::CmdSetDepthBias(VK_SUCCESS, CommandBuffer, DepthBiasConstantFactor, DepthBiasClamp, DepthBiasSlopeFactor)
```

<a id="sym-1597130"></a>

## VulkanRHI::vkCmdSetBlendConstants

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1166 · function

```
void VulkanRHI::vkCmdSetBlendConstants(VkCommandBuffer CommandBuffer,const float BlendConstants[4])
```

AST · строки 1166–1171

```
1168 Вызывает FWrapLayer::CmdSetBlendConstants(VK_RESULT_MAX_ENUM, CommandBuffer, BlendConstants)
1169 Вызывает VULKANAPINAMESPACE::vkCmdSetBlendConstants(CommandBuffer, BlendConstants)
1170 Вызывает FWrapLayer::CmdSetBlendConstants(VK_SUCCESS, CommandBuffer, BlendConstants)
```

<a id="sym-1597131"></a>

## VulkanRHI::vkCmdSetDepthBounds

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1173 · function

```
void VulkanRHI::vkCmdSetDepthBounds(VkCommandBuffer CommandBuffer,float MinDepthBounds,float MaxDepthBounds)
```

AST · строки 1173–1178

```
1175 Вызывает FWrapLayer::CmdSetDepthBounds(VK_RESULT_MAX_ENUM, CommandBuffer, MinDepthBounds, MaxDepthBounds)
1176 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthBounds(CommandBuffer, MinDepthBounds, MaxDepthBounds)
1177 Вызывает FWrapLayer::CmdSetDepthBounds(VK_SUCCESS, CommandBuffer, MinDepthBounds, MaxDepthBounds)
```

<a id="sym-1597132"></a>

## VulkanRHI::vkCmdSetStencilCompareMask

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1180 · function

```
void VulkanRHI::vkCmdSetStencilCompareMask(VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,uint32 CompareMask)
```

AST · строки 1180–1185

```
1182 Вызывает FWrapLayer::CmdSetStencilCompareMask(VK_RESULT_MAX_ENUM, CommandBuffer, FaceMask, CompareMask)
1183 Вызывает VULKANAPINAMESPACE::vkCmdSetStencilCompareMask(CommandBuffer, FaceMask, CompareMask)
1184 Вызывает FWrapLayer::CmdSetStencilCompareMask(VK_SUCCESS, CommandBuffer, FaceMask, CompareMask)
```

<a id="sym-1597133"></a>

## VulkanRHI::vkCmdSetStencilWriteMask

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1187 · function

```
void VulkanRHI::vkCmdSetStencilWriteMask(VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,uint32 WriteMask)
```

AST · строки 1187–1192

```
1189 Вызывает FWrapLayer::CmdSetStencilWriteMask(VK_RESULT_MAX_ENUM, CommandBuffer, FaceMask, WriteMask)
1190 Вызывает VULKANAPINAMESPACE::vkCmdSetStencilWriteMask(CommandBuffer, FaceMask, WriteMask)
1191 Вызывает FWrapLayer::CmdSetStencilWriteMask(VK_SUCCESS, CommandBuffer, FaceMask, WriteMask)
```

<a id="sym-1597134"></a>

## VulkanRHI::vkCmdSetStencilReference

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1194 · function

```
void VulkanRHI::vkCmdSetStencilReference(VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,uint32 Reference)
```

AST · строки 1194–1199

```
1196 Вызывает FWrapLayer::CmdSetStencilReference(VK_RESULT_MAX_ENUM, CommandBuffer, FaceMask, Reference)
1197 Вызывает VULKANAPINAMESPACE::vkCmdSetStencilReference(CommandBuffer, FaceMask, Reference)
1198 Вызывает FWrapLayer::CmdSetStencilReference(VK_SUCCESS, CommandBuffer, FaceMask, Reference)
```

<a id="sym-1597135"></a>

## VulkanRHI::vkCmdBindDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1201 · function

```
void VulkanRHI::vkCmdBindDescriptorSets(VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipelineLayout Layout,uint32 FirstSet,uint32 DescriptorSetCount,const VkDescriptorSet * DescriptorSets,uint32 DynamicOffsetCount,const uint32 * DynamicOffsets)
```

AST · строки 1201–1206

```
1203 Вызывает FWrapLayer::CmdBindDescriptorSets(VK_RESULT_MAX_ENUM, CommandBuffer, PipelineBindPoint, Layout, FirstSet, DescriptorSetCount, DescriptorSets, DynamicOffsetCount, DynamicOffsets)
1204 Вызывает VULKANAPINAMESPACE::vkCmdBindDescriptorSets(CommandBuffer, PipelineBindPoint, Layout, FirstSet, DescriptorSetCount, DescriptorSets, DynamicOffsetCount, DynamicOffsets)
1205 Вызывает FWrapLayer::CmdBindDescriptorSets(VK_SUCCESS, CommandBuffer, PipelineBindPoint, Layout, FirstSet, DescriptorSetCount, DescriptorSets, DynamicOffsetCount, DynamicOffsets)
```

<a id="sym-1597136"></a>

## VulkanRHI::vkCmdBindIndexBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1208 · function

```
void VulkanRHI::vkCmdBindIndexBuffer(VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset,VkIndexType IndexType)
```

AST · строки 1208–1213

```
1210 Вызывает FWrapLayer::CmdBindIndexBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, Buffer, Offset, IndexType)
1211 Вызывает VULKANAPINAMESPACE::vkCmdBindIndexBuffer(CommandBuffer, Buffer, Offset, IndexType)
1212 Вызывает FWrapLayer::CmdBindIndexBuffer(VK_SUCCESS, CommandBuffer, Buffer, Offset, IndexType)
```

<a id="sym-1597137"></a>

## VulkanRHI::vkCmdBindVertexBuffers

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1215 · function

```
void VulkanRHI::vkCmdBindVertexBuffers(VkCommandBuffer CommandBuffer,uint32 FirstBinding,uint32 BindingCount,const VkBuffer * Buffers,const VkDeviceSize * Offsets)
```

AST · строки 1215–1220

```
1217 Вызывает FWrapLayer::CmdBindVertexBuffers(VK_RESULT_MAX_ENUM, CommandBuffer, FirstBinding, BindingCount, Buffers, Offsets)
1218 Вызывает VULKANAPINAMESPACE::vkCmdBindVertexBuffers(CommandBuffer, FirstBinding, BindingCount, Buffers, Offsets)
1219 Вызывает FWrapLayer::CmdBindVertexBuffers(VK_SUCCESS, CommandBuffer, FirstBinding, BindingCount, Buffers, Offsets)
```

<a id="sym-1597138"></a>

## VulkanRHI::vkCmdDraw

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1222 · function

```
void VulkanRHI::vkCmdDraw(VkCommandBuffer CommandBuffer,uint32 VertexCount,uint32 InstanceCount,uint32 FirstVertex,uint32 FirstInstance)
```

AST · строки 1222–1227

```
1224 Вызывает FWrapLayer::CmdDraw(VK_RESULT_MAX_ENUM, CommandBuffer, VertexCount, InstanceCount, FirstVertex, FirstInstance)
1225 Вызывает VULKANAPINAMESPACE::vkCmdDraw(CommandBuffer, VertexCount, InstanceCount, FirstVertex, FirstInstance)
1226 Вызывает FWrapLayer::CmdDraw(VK_SUCCESS, CommandBuffer, VertexCount, InstanceCount, FirstVertex, FirstInstance)
```

<a id="sym-1597139"></a>

## VulkanRHI::vkCmdDrawIndexed

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1229 · function

```
void VulkanRHI::vkCmdDrawIndexed(VkCommandBuffer CommandBuffer,uint32 IndexCount,uint32 InstanceCount,uint32 FirstIndex,int32_t VertexOffset,uint32 FirstInstance)
```

AST · строки 1229–1234

```
1231 Вызывает FWrapLayer::CmdDrawIndexed(VK_RESULT_MAX_ENUM, CommandBuffer, IndexCount, InstanceCount, FirstIndex, VertexOffset, FirstInstance)
1232 Вызывает VULKANAPINAMESPACE::vkCmdDrawIndexed(CommandBuffer, IndexCount, InstanceCount, FirstIndex, VertexOffset, FirstInstance)
1233 Вызывает FWrapLayer::CmdDrawIndexed(VK_SUCCESS, CommandBuffer, IndexCount, InstanceCount, FirstIndex, VertexOffset, FirstInstance)
```

<a id="sym-1597140"></a>

## VulkanRHI::vkCmdDrawIndirect

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1236 · function

```
void VulkanRHI::vkCmdDrawIndirect(VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset,uint32 DrawCount,uint32 Stride)
```

AST · строки 1236–1241

```
1238 Вызывает FWrapLayer::CmdDrawIndirect(VK_RESULT_MAX_ENUM, CommandBuffer, Buffer, Offset, DrawCount, Stride)
1239 Вызывает VULKANAPINAMESPACE::vkCmdDrawIndirect(CommandBuffer, Buffer, Offset, DrawCount, Stride)
1240 Вызывает FWrapLayer::CmdDrawIndirect(VK_SUCCESS, CommandBuffer, Buffer, Offset, DrawCount, Stride)
```

<a id="sym-1597141"></a>

## VulkanRHI::vkCmdDrawIndexedIndirect

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1243 · function

```
void VulkanRHI::vkCmdDrawIndexedIndirect(VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset,uint32 DrawCount,uint32 Stride)
```

AST · строки 1243–1248

```
1245 Вызывает FWrapLayer::CmdDrawIndexedIndirect(VK_RESULT_MAX_ENUM, CommandBuffer, Buffer, Offset, DrawCount, Stride)
1246 Вызывает VULKANAPINAMESPACE::vkCmdDrawIndexedIndirect(CommandBuffer, Buffer, Offset, DrawCount, Stride)
1247 Вызывает FWrapLayer::CmdDrawIndexedIndirect(VK_SUCCESS, CommandBuffer, Buffer, Offset, DrawCount, Stride)
```

<a id="sym-1597142"></a>

## VulkanRHI::vkCmdDispatch

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1250 · function

```
void VulkanRHI::vkCmdDispatch(VkCommandBuffer CommandBuffer,uint32 X,uint32 Y,uint32 Z)
```

AST · строки 1250–1255

```
1252 Вызывает FWrapLayer::CmdDispatch(VK_RESULT_MAX_ENUM, CommandBuffer, X, Y, Z)
1253 Вызывает VULKANAPINAMESPACE::vkCmdDispatch(CommandBuffer, X, Y, Z)
1254 Вызывает FWrapLayer::CmdDispatch(VK_SUCCESS, CommandBuffer, X, Y, Z)
```

<a id="sym-1597143"></a>

## VulkanRHI::vkCmdDispatchIndirect

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1257 · function

```
void VulkanRHI::vkCmdDispatchIndirect(VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset)
```

AST · строки 1257–1262

```
1259 Вызывает FWrapLayer::CmdDispatchIndirect(VK_RESULT_MAX_ENUM, CommandBuffer, Buffer, Offset)
1260 Вызывает VULKANAPINAMESPACE::vkCmdDispatchIndirect(CommandBuffer, Buffer, Offset)
1261 Вызывает FWrapLayer::CmdDispatchIndirect(VK_SUCCESS, CommandBuffer, Buffer, Offset)
```

<a id="sym-1597144"></a>

## VulkanRHI::vkCmdCopyBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1264 · function

```
void VulkanRHI::vkCmdCopyBuffer(VkCommandBuffer CommandBuffer,VkBuffer SrcBuffer,VkBuffer DstBuffer,uint32 RegionCount,const VkBufferCopy * Regions)
```

AST · строки 1264–1269

```
1266 Вызывает FWrapLayer::CmdCopyBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, SrcBuffer, DstBuffer, RegionCount, Regions)
1267 Вызывает VULKANAPINAMESPACE::vkCmdCopyBuffer(CommandBuffer, SrcBuffer, DstBuffer, RegionCount, Regions)
1268 Вызывает FWrapLayer::CmdCopyBuffer(VK_SUCCESS, CommandBuffer, SrcBuffer, DstBuffer, RegionCount, Regions)
```

<a id="sym-1597145"></a>

## VulkanRHI::vkCmdCopyImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1271 · function

```
void VulkanRHI::vkCmdCopyImage(VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkImageCopy * Regions)
```

AST · строки 1271–1276

```
1273 Вызывает FWrapLayer::CmdCopyImage(VK_RESULT_MAX_ENUM, CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions)
1274 Вызывает VULKANAPINAMESPACE::vkCmdCopyImage(CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions)
1275 Вызывает FWrapLayer::CmdCopyImage(VK_SUCCESS, CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions)
```

<a id="sym-1597146"></a>

## VulkanRHI::vkCmdBlitImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1278 · function

```
void VulkanRHI::vkCmdBlitImage(VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkImageBlit * Regions,VkFilter Filter)
```

AST · строки 1278–1283

```
1280 Вызывает FWrapLayer::CmdBlitImage(VK_RESULT_MAX_ENUM, CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions, Filter)
1281 Вызывает VULKANAPINAMESPACE::vkCmdBlitImage(CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions, Filter)
1282 Вызывает FWrapLayer::CmdBlitImage(VK_SUCCESS, CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions, Filter)
```

<a id="sym-1597147"></a>

## VulkanRHI::vkCmdCopyBufferToImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1285 · function

```
void VulkanRHI::vkCmdCopyBufferToImage(VkCommandBuffer CommandBuffer,VkBuffer SrcBuffer,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkBufferImageCopy * Regions)
```

AST · строки 1285–1290

```
1287 Вызывает FWrapLayer::CmdCopyBufferToImage(VK_RESULT_MAX_ENUM, CommandBuffer, SrcBuffer, DstImage, DstImageLayout, RegionCount, Regions)
1288 Вызывает VULKANAPINAMESPACE::vkCmdCopyBufferToImage(CommandBuffer, SrcBuffer, DstImage, DstImageLayout, RegionCount, Regions)
1289 Вызывает FWrapLayer::CmdCopyBufferToImage(VK_SUCCESS, CommandBuffer, SrcBuffer, DstImage, DstImageLayout, RegionCount, Regions)
```

<a id="sym-1597148"></a>

## VulkanRHI::vkCmdCopyImageToBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1292 · function

```
void VulkanRHI::vkCmdCopyImageToBuffer(VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkBuffer DstBuffer,uint32 RegionCount,const VkBufferImageCopy * Regions)
```

AST · строки 1292–1297

```
1294 Вызывает FWrapLayer::CmdCopyImageToBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, SrcImage, SrcImageLayout, DstBuffer, RegionCount, Regions)
1295 Вызывает VULKANAPINAMESPACE::vkCmdCopyImageToBuffer(CommandBuffer, SrcImage, SrcImageLayout, DstBuffer, RegionCount, Regions)
1296 Вызывает FWrapLayer::CmdCopyImageToBuffer(VK_SUCCESS, CommandBuffer, SrcImage, SrcImageLayout, DstBuffer, RegionCount, Regions)
```

<a id="sym-1597149"></a>

## VulkanRHI::vkCmdUpdateBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1299 · function

```
void VulkanRHI::vkCmdUpdateBuffer(VkCommandBuffer CommandBuffer,VkBuffer DstBuffer,VkDeviceSize DstOffset,VkDeviceSize DataSize,const void * pData)
```

AST · строки 1299–1304

```
1301 Вызывает FWrapLayer::CmdUpdateBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, DstBuffer, DstOffset, DataSize, pData)
1302 Вызывает VULKANAPINAMESPACE::vkCmdUpdateBuffer(CommandBuffer, DstBuffer, DstOffset, DataSize, pData)
1303 Вызывает FWrapLayer::CmdUpdateBuffer(VK_SUCCESS, CommandBuffer, DstBuffer, DstOffset, DataSize, pData)
```

<a id="sym-1597150"></a>

## VulkanRHI::vkCmdFillBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1306 · function

```
void VulkanRHI::vkCmdFillBuffer(VkCommandBuffer CommandBuffer,VkBuffer DstBuffer,VkDeviceSize DstOffset,VkDeviceSize Size,uint32 Data)
```

AST · строки 1306–1311

```
1308 Вызывает FWrapLayer::CmdFillBuffer(VK_RESULT_MAX_ENUM, CommandBuffer, DstBuffer, DstOffset, Size, Data)
1309 Вызывает VULKANAPINAMESPACE::vkCmdFillBuffer(CommandBuffer, DstBuffer, DstOffset, Size, Data)
1310 Вызывает FWrapLayer::CmdFillBuffer(VK_SUCCESS, CommandBuffer, DstBuffer, DstOffset, Size, Data)
```

<a id="sym-1597151"></a>

## VulkanRHI::vkCmdClearColorImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1313 · function

```
void VulkanRHI::vkCmdClearColorImage(VkCommandBuffer CommandBuffer,VkImage Image,VkImageLayout ImageLayout,const VkClearColorValue * Color,uint32 RangeCount,const VkImageSubresourceRange * Ranges)
```

AST · строки 1313–1318

```
1315 Вызывает FWrapLayer::CmdClearColorImage(VK_RESULT_MAX_ENUM, CommandBuffer, Image, ImageLayout, Color, RangeCount, Ranges)
1316 Вызывает VULKANAPINAMESPACE::vkCmdClearColorImage(CommandBuffer, Image, ImageLayout, Color, RangeCount, Ranges)
1317 Вызывает FWrapLayer::CmdClearColorImage(VK_SUCCESS, CommandBuffer, Image, ImageLayout, Color, RangeCount, Ranges)
```

<a id="sym-1597152"></a>

## VulkanRHI::vkCmdClearDepthStencilImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1320 · function

```
void VulkanRHI::vkCmdClearDepthStencilImage(VkCommandBuffer CommandBuffer,VkImage Image,VkImageLayout ImageLayout,const VkClearDepthStencilValue * DepthStencil,uint32 RangeCount,const VkImageSubresourceRange * Ranges)
```

AST · строки 1320–1325

```
1322 Вызывает FWrapLayer::CmdClearDepthStencilImage(VK_RESULT_MAX_ENUM, CommandBuffer, Image, ImageLayout, DepthStencil, RangeCount, Ranges)
1323 Вызывает VULKANAPINAMESPACE::vkCmdClearDepthStencilImage(CommandBuffer, Image, ImageLayout, DepthStencil, RangeCount, Ranges)
1324 Вызывает FWrapLayer::CmdClearDepthStencilImage(VK_SUCCESS, CommandBuffer, Image, ImageLayout, DepthStencil, RangeCount, Ranges)
```

<a id="sym-1597153"></a>

## VulkanRHI::vkCmdClearAttachments

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1327 · function

```
void VulkanRHI::vkCmdClearAttachments(VkCommandBuffer CommandBuffer,uint32 AttachmentCount,const VkClearAttachment * Attachments,uint32 RectCount,const VkClearRect * Rects)
```

AST · строки 1327–1332

```
1329 Вызывает FWrapLayer::CmdClearAttachments(VK_RESULT_MAX_ENUM, CommandBuffer, AttachmentCount, Attachments, RectCount, Rects)
1330 Вызывает VULKANAPINAMESPACE::vkCmdClearAttachments(CommandBuffer, AttachmentCount, Attachments, RectCount, Rects)
1331 Вызывает FWrapLayer::CmdClearAttachments(VK_SUCCESS, CommandBuffer, AttachmentCount, Attachments, RectCount, Rects)
```

<a id="sym-1597154"></a>

## VulkanRHI::vkCmdResolveImage

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1334 · function

```
void VulkanRHI::vkCmdResolveImage(VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkImageResolve * Regions)
```

AST · строки 1334–1343

```
1340 Вызывает FWrapLayer::CmdResolveImage(VK_RESULT_MAX_ENUM, CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions)
1341 Вызывает VULKANAPINAMESPACE::vkCmdResolveImage(CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions)
1342 Вызывает FWrapLayer::CmdResolveImage(VK_SUCCESS, CommandBuffer, SrcImage, SrcImageLayout, DstImage, DstImageLayout, RegionCount, Regions)
```

<a id="sym-1597155"></a>

## VulkanRHI::vkCmdSetEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1345 · function

```
void VulkanRHI::vkCmdSetEvent(VkCommandBuffer CommandBuffer,VkEvent Event,VkPipelineStageFlags StageMask)
```

AST · строки 1345–1350

```
1347 Вызывает FWrapLayer::CmdSetEvent(VK_RESULT_MAX_ENUM, CommandBuffer, Event, StageMask)
1348 Вызывает VULKANAPINAMESPACE::vkCmdSetEvent(CommandBuffer, Event, StageMask)
1349 Вызывает FWrapLayer::CmdSetEvent(VK_SUCCESS, CommandBuffer, Event, StageMask)
```

<a id="sym-1597156"></a>

## VulkanRHI::vkCmdResetEvent

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1352 · function

```
void VulkanRHI::vkCmdResetEvent(VkCommandBuffer CommandBuffer,VkEvent Event,VkPipelineStageFlags StageMask)
```

AST · строки 1352–1357

```
1354 Вызывает FWrapLayer::CmdResetEvent(VK_RESULT_MAX_ENUM, CommandBuffer, Event, StageMask)
1355 Вызывает VULKANAPINAMESPACE::vkCmdResetEvent(CommandBuffer, Event, StageMask)
1356 Вызывает FWrapLayer::CmdResetEvent(VK_SUCCESS, CommandBuffer, Event, StageMask)
```

<a id="sym-1597157"></a>

## VulkanRHI::vkCmdWaitEvents

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1359 · function

```
void VulkanRHI::vkCmdWaitEvents(VkCommandBuffer CommandBuffer,uint32 EventCount,const VkEvent * Events,VkPipelineStageFlags SrcStageMask,VkPipelineStageFlags DstStageMask,uint32 MemoryBarrierCount,const VkMemoryBarrier * pMemoryBarriers,uint32 BufferMemoryBarrierCount,const VkBufferMemoryBarrier * pBufferMemoryBarriers,uint32 ImageMemoryBarrierCount,const VkImageMemoryBarrier * pImageMemoryBarriers)
```

AST · строки 1359–1371

```
1365 Вызывает FWrapLayer::CmdWaitEvents(VK_RESULT_MAX_ENUM, CommandBuffer, EventCount, Events, SrcStageMask, DstStageMask, MemoryBarrierCount, pMemoryBarriers, BufferMemoryBarrierCount, pBufferMemoryBarriers, ImageMemoryBarrierCount, pImageMemoryBarriers)
1367 Вызывает VULKANAPINAMESPACE::vkCmdWaitEvents(CommandBuffer, EventCount, Events, SrcStageMask, DstStageMask, MemoryBarrierCount, pMemoryBarriers, BufferMemoryBarrierCount, pBufferMemoryBarriers, ImageMemoryBarrierCount, pImageMemoryBarriers)
1369 Вызывает FWrapLayer::CmdWaitEvents(VK_SUCCESS, CommandBuffer, EventCount, Events, SrcStageMask, DstStageMask, MemoryBarrierCount, pMemoryBarriers, BufferMemoryBarrierCount, pBufferMemoryBarriers, ImageMemoryBarrierCount, pImageMemoryBarriers)
```

<a id="sym-1597158"></a>

## VulkanRHI::vkCmdPipelineBarrier

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1373 · function

```
void VulkanRHI::vkCmdPipelineBarrier(VkCommandBuffer CommandBuffer,VkPipelineStageFlags SrcStageMask,VkPipelineStageFlags DstStageMask,VkDependencyFlags DependencyFlags,uint32 MemoryBarrierCount,const VkMemoryBarrier * MemoryBarriers,uint32 BufferMemoryBarrierCount,const VkBufferMemoryBarrier * BufferMemoryBarriers,uint32 ImageMemoryBarrierCount,const VkImageMemoryBarrier * ImageMemoryBarriers)
```

AST · строки 1373–1382

```
1379 Вызывает FWrapLayer::CmdPipelineBarrier(VK_RESULT_MAX_ENUM, CommandBuffer, SrcStageMask, DstStageMask, DependencyFlags, MemoryBarrierCount, MemoryBarriers, BufferMemoryBarrierCount, BufferMemoryBarriers, ImageMemoryBarrierCount, ImageMemoryBarriers)
1380 Вызывает VULKANAPINAMESPACE::vkCmdPipelineBarrier(CommandBuffer, SrcStageMask, DstStageMask, DependencyFlags, MemoryBarrierCount, MemoryBarriers, BufferMemoryBarrierCount, BufferMemoryBarriers, ImageMemoryBarrierCount, ImageMemoryBarriers)
1381 Вызывает FWrapLayer::CmdPipelineBarrier(VK_SUCCESS, CommandBuffer, SrcStageMask, DstStageMask, DependencyFlags, MemoryBarrierCount, MemoryBarriers, BufferMemoryBarrierCount, BufferMemoryBarriers, ImageMemoryBarrierCount, ImageMemoryBarriers)
```

<a id="sym-1597159"></a>

## VulkanRHI::vkCmdBeginQuery

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1384 · function

```
void VulkanRHI::vkCmdBeginQuery(VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 Query,VkQueryControlFlags Flags)
```

AST · строки 1384–1389

```
1386 Вызывает FWrapLayer::CmdBeginQuery(VK_RESULT_MAX_ENUM, CommandBuffer, QueryPool, Query, Flags)
1387 Вызывает VULKANAPINAMESPACE::vkCmdBeginQuery(CommandBuffer, QueryPool, Query, Flags)
1388 Вызывает FWrapLayer::CmdBeginQuery(VK_SUCCESS, CommandBuffer, QueryPool, Query, Flags)
```

<a id="sym-1597160"></a>

## VulkanRHI::vkCmdEndQuery

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1391 · function

```
void VulkanRHI::vkCmdEndQuery(VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 Query)
```

AST · строки 1391–1396

```
1393 Вызывает FWrapLayer::CmdEndQuery(VK_RESULT_MAX_ENUM, CommandBuffer, QueryPool, Query)
1394 Вызывает VULKANAPINAMESPACE::vkCmdEndQuery(CommandBuffer, QueryPool, Query)
1395 Вызывает FWrapLayer::CmdEndQuery(VK_SUCCESS, CommandBuffer, QueryPool, Query)
```

<a id="sym-1597161"></a>

## VulkanRHI::vkCmdResetQueryPool

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1398 · function

```
void VulkanRHI::vkCmdResetQueryPool(VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 FirstQuery,uint32 QueryCount)
```

AST · строки 1398–1403

```
1400 Вызывает FWrapLayer::CmdResetQueryPool(VK_RESULT_MAX_ENUM, CommandBuffer, QueryPool, FirstQuery, QueryCount)
1401 Вызывает VULKANAPINAMESPACE::vkCmdResetQueryPool(CommandBuffer, QueryPool, FirstQuery, QueryCount)
1402 Вызывает FWrapLayer::CmdResetQueryPool(VK_SUCCESS, CommandBuffer, QueryPool, FirstQuery, QueryCount)
```

<a id="sym-1597162"></a>

## VulkanRHI::vkCmdWriteTimestamp

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1405 · function

```
void VulkanRHI::vkCmdWriteTimestamp(VkCommandBuffer CommandBuffer,VkPipelineStageFlagBits PipelineStage,VkQueryPool QueryPool,uint32 Query)
```

AST · строки 1405–1410

```
1407 Вызывает FWrapLayer::CmdWriteTimestamp(VK_RESULT_MAX_ENUM, CommandBuffer, PipelineStage, QueryPool, Query)
1408 Вызывает VULKANAPINAMESPACE::vkCmdWriteTimestamp(CommandBuffer, PipelineStage, QueryPool, Query)
1409 Вызывает FWrapLayer::CmdWriteTimestamp(VK_SUCCESS, CommandBuffer, PipelineStage, QueryPool, Query)
```

<a id="sym-1597163"></a>

## VulkanRHI::vkCmdCopyQueryPoolResults

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1412 · function

```
void VulkanRHI::vkCmdCopyQueryPoolResults(VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 FirstQuery,uint32 QueryCount,VkBuffer DstBuffer,VkDeviceSize DstOffset,VkDeviceSize Stride,VkQueryResultFlags Flags)
```

AST · строки 1412–1418

```
1415 Вызывает FWrapLayer::CmdCopyQueryPoolResults(VK_RESULT_MAX_ENUM, CommandBuffer, QueryPool, FirstQuery, QueryCount, DstBuffer, DstOffset, Stride, Flags)
1416 Вызывает VULKANAPINAMESPACE::vkCmdCopyQueryPoolResults(CommandBuffer, QueryPool, FirstQuery, QueryCount, DstBuffer, DstOffset, Stride, Flags)
1417 Вызывает FWrapLayer::CmdCopyQueryPoolResults(VK_SUCCESS, CommandBuffer, QueryPool, FirstQuery, QueryCount, DstBuffer, DstOffset, Stride, Flags)
```

<a id="sym-1597164"></a>

## VulkanRHI::vkCmdPushConstants

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1420 · function

```
void VulkanRHI::vkCmdPushConstants(VkCommandBuffer CommandBuffer,VkPipelineLayout Layout,VkShaderStageFlags StageFlags,uint32 Offset,uint32 Size,const void * pValues)
```

AST · строки 1420–1425

```
1422 Вызывает FWrapLayer::CmdPushConstants(VK_RESULT_MAX_ENUM, CommandBuffer, Layout, StageFlags, Offset, Size, pValues)
1423 Вызывает VULKANAPINAMESPACE::vkCmdPushConstants(CommandBuffer, Layout, StageFlags, Offset, Size, pValues)
1424 Вызывает FWrapLayer::CmdPushConstants(VK_SUCCESS, CommandBuffer, Layout, StageFlags, Offset, Size, pValues)
```

<a id="sym-1597165"></a>

## VulkanRHI::vkCmdPushDescriptorSetKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1427 · function

```
void VulkanRHI::vkCmdPushDescriptorSetKHR(VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipelineLayout Layout,uint32_t Set,uint32_t DescriptorWriteCount,const VkWriteDescriptorSet * DescriptorWrites)
```

AST · строки 1427–1432

```
1429 Вызывает FWrapLayer::CmdPushDescriptorSetKHR(VK_RESULT_MAX_ENUM, CommandBuffer, PipelineBindPoint, Layout, Set, DescriptorWriteCount, DescriptorWrites)
1430 Вызывает VULKANAPINAMESPACE::vkCmdPushDescriptorSetKHR(CommandBuffer, PipelineBindPoint, Layout, Set, DescriptorWriteCount, DescriptorWrites)
1431 Вызывает FWrapLayer::CmdPushDescriptorSetKHR(VK_SUCCESS, CommandBuffer, PipelineBindPoint, Layout, Set, DescriptorWriteCount, DescriptorWrites)
```

<a id="sym-1597166"></a>

## VulkanRHI::vkCmdPushDescriptorSet2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1434 · function

```
void VulkanRHI::vkCmdPushDescriptorSet2KHR(VkCommandBuffer CommandBuffer,const VkPushDescriptorSetInfo * PushDescriptorSetInfo)
```

AST · строки 1434–1439

```
1436 Вызывает FWrapLayer::CmdPushDescriptorSet2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, PushDescriptorSetInfo)
1437 Вызывает VULKANAPINAMESPACE::vkCmdPushDescriptorSet2KHR(CommandBuffer, PushDescriptorSetInfo)
1438 Вызывает FWrapLayer::CmdPushDescriptorSet2KHR(VK_SUCCESS, CommandBuffer, PushDescriptorSetInfo)
```

<a id="sym-1597167"></a>

## VulkanRHI::vkCmdBeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1441 · function

```
void VulkanRHI::vkCmdBeginRenderPass(VkCommandBuffer CommandBuffer,const VkRenderPassBeginInfo * RenderPassBegin,VkSubpassContents Contents)
```

AST · строки 1441–1446

```
1443 Вызывает FWrapLayer::CmdBeginRenderPass(VK_RESULT_MAX_ENUM, CommandBuffer, RenderPassBegin, Contents)
1444 Вызывает VULKANAPINAMESPACE::vkCmdBeginRenderPass(CommandBuffer, RenderPassBegin, Contents)
1445 Вызывает FWrapLayer::CmdBeginRenderPass(VK_SUCCESS, CommandBuffer, RenderPassBegin, Contents)
```

<a id="sym-1597168"></a>

## VulkanRHI::vkCmdBeginRenderPass2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1448 · function

```
void VulkanRHI::vkCmdBeginRenderPass2KHR(VkCommandBuffer CommandBuffer,const VkRenderPassBeginInfo * RenderPassBegin,const VkSubpassBeginInfo * SubpassBeginInfo)
```

AST · строки 1448–1453

```
1450 Вызывает FWrapLayer::CmdBeginRenderPass2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, RenderPassBegin, SubpassBeginInfo)
1451 Вызывает VULKANAPINAMESPACE::vkCmdBeginRenderPass2KHR(CommandBuffer, RenderPassBegin, SubpassBeginInfo)
1452 Вызывает FWrapLayer::CmdBeginRenderPass2KHR(VK_SUCCESS, CommandBuffer, RenderPassBegin, SubpassBeginInfo)
```

<a id="sym-1597169"></a>

## VulkanRHI::vkCmdNextSubpass

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1455 · function

```
void VulkanRHI::vkCmdNextSubpass(VkCommandBuffer CommandBuffer,VkSubpassContents Contents)
```

AST · строки 1455–1460

```
1457 Вызывает FWrapLayer::CmdNextSubpass(VK_RESULT_MAX_ENUM, CommandBuffer, Contents)
1458 Вызывает VULKANAPINAMESPACE::vkCmdNextSubpass(CommandBuffer, Contents)
1459 Вызывает FWrapLayer::CmdNextSubpass(VK_SUCCESS, CommandBuffer, Contents)
```

<a id="sym-1597170"></a>

## VulkanRHI::vkCmdEndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1462 · function

```
void VulkanRHI::vkCmdEndRenderPass(VkCommandBuffer CommandBuffer)
```

AST · строки 1462–1467

```
1464 Вызывает FWrapLayer::CmdEndRenderPass(VK_RESULT_MAX_ENUM, CommandBuffer)
1465 Вызывает VULKANAPINAMESPACE::vkCmdEndRenderPass(CommandBuffer)
1466 Вызывает FWrapLayer::CmdEndRenderPass(VK_SUCCESS, CommandBuffer)
```

<a id="sym-1597171"></a>

## VulkanRHI::vkCmdEndRenderPass2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1469 · function

```
void VulkanRHI::vkCmdEndRenderPass2KHR(VkCommandBuffer CommandBuffer,const VkSubpassEndInfo * SubpassEndInfo)
```

AST · строки 1469–1474

```
1471 Вызывает FWrapLayer::CmdEndRenderPass2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, SubpassEndInfo)
1472 Вызывает VULKANAPINAMESPACE::vkCmdEndRenderPass2KHR(CommandBuffer, SubpassEndInfo)
1473 Вызывает FWrapLayer::CmdEndRenderPass2KHR(VK_SUCCESS, CommandBuffer, SubpassEndInfo)
```

<a id="sym-1597172"></a>

## VulkanRHI::vkCmdBeginRenderingKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1476 · function

```
void VulkanRHI::vkCmdBeginRenderingKHR(VkCommandBuffer CommandBuffer,const VkRenderingInfo * RenderingInfo)
```

AST · строки 1476–1481

```
1478 Вызывает FWrapLayer::CmdBeginRenderingKHR(VK_RESULT_MAX_ENUM, CommandBuffer, RenderingInfo)
1479 Вызывает VULKANAPINAMESPACE::vkCmdBeginRenderingKHR(CommandBuffer, RenderingInfo)
1480 Вызывает FWrapLayer::CmdBeginRenderingKHR(VK_SUCCESS, CommandBuffer, RenderingInfo)
```

<a id="sym-1597173"></a>

## VulkanRHI::vkCmdEndRenderingKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1483 · function

```
void VulkanRHI::vkCmdEndRenderingKHR(VkCommandBuffer CommandBuffer)
```

AST · строки 1483–1488

```
1485 Вызывает FWrapLayer::CmdEndRenderingKHR(VK_RESULT_MAX_ENUM, CommandBuffer)
1486 Вызывает VULKANAPINAMESPACE::vkCmdEndRenderingKHR(CommandBuffer)
1487 Вызывает FWrapLayer::CmdEndRenderingKHR(VK_SUCCESS, CommandBuffer)
```

<a id="sym-1597174"></a>

## VulkanRHI::vkCmdEndRendering2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1490 · function

```
void VulkanRHI::vkCmdEndRendering2KHR(VkCommandBuffer CommandBuffer,const VkRenderingEndInfoKHR * RenderingEndInfo)
```

AST · строки 1490–1495

```
1492 Вызывает FWrapLayer::CmdEndRendering2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, RenderingEndInfo)
1493 Вызывает VULKANAPINAMESPACE::vkCmdEndRendering2KHR(CommandBuffer, RenderingEndInfo)
1494 Вызывает FWrapLayer::CmdEndRendering2KHR(VK_SUCCESS, CommandBuffer, RenderingEndInfo)
```

<a id="sym-1597175"></a>

## VulkanRHI::vkCmdExecuteCommands

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1497 · function

```
void VulkanRHI::vkCmdExecuteCommands(VkCommandBuffer CommandBuffer,uint32 CommandBufferCount,const VkCommandBuffer * pCommandBuffers)
```

AST · строки 1497–1502

```
1499 Вызывает FWrapLayer::CmdExecuteCommands(VK_RESULT_MAX_ENUM, CommandBuffer, CommandBufferCount, pCommandBuffers)
1500 Вызывает VULKANAPINAMESPACE::vkCmdExecuteCommands(CommandBuffer, CommandBufferCount, pCommandBuffers)
1501 Вызывает FWrapLayer::CmdExecuteCommands(VK_SUCCESS, CommandBuffer, CommandBufferCount, pCommandBuffers)
```

<a id="sym-1597176"></a>

## VulkanRHI::vkCreateSwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1504 · function

```
VkResult VulkanRHI::vkCreateSwapchainKHR(VkDevice Device,const VkSwapchainCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSwapchainKHR * Swapchain)
```

AST · строки 1504–1510

```
1506 Вызывает FWrapLayer::CreateSwapchainKHR(VK_RESULT_MAX_ENUM, Device, CreateInfo, Swapchain)
1507 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateSwapchainKHR(Device, CreateInfo, Allocator, Swapchain);
1508 Вызывает FWrapLayer::CreateSwapchainKHR(Result, Device, CreateInfo, Swapchain)
1509 Возвращает Result
```

<a id="sym-1597177"></a>

## VulkanRHI::vkDestroySwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1512 · function

```
void VulkanRHI::vkDestroySwapchainKHR(VkDevice Device,VkSwapchainKHR Swapchain,const VkAllocationCallbacks * Allocator)
```

AST · строки 1512–1517

```
1514 Вызывает FWrapLayer::DestroySwapchainKHR(VK_RESULT_MAX_ENUM, Device, Swapchain)
1515 Вызывает VULKANAPINAMESPACE::vkDestroySwapchainKHR(Device, Swapchain, Allocator)
1516 Вызывает FWrapLayer::DestroySwapchainKHR(VK_SUCCESS, Device, Swapchain)
```

<a id="sym-1597178"></a>

## VulkanRHI::vkGetSwapchainImagesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1519 · function

```
VkResult VulkanRHI::vkGetSwapchainImagesKHR(VkDevice Device,VkSwapchainKHR Swapchain,uint32_t * SwapchainImageCount,VkImage * SwapchainImages)
```

AST · строки 1519–1525

```
1521 Вызывает FWrapLayer::GetSwapChainImagesKHR(VK_RESULT_MAX_ENUM, Device, Swapchain, SwapchainImageCount, SwapchainImages)
1522 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetSwapchainImagesKHR(Device, Swapchain, SwapchainImageCount, SwapchainImages);
1523 Вызывает FWrapLayer::GetSwapChainImagesKHR(Result, Device, Swapchain, SwapchainImageCount, SwapchainImages)
1524 Возвращает Result
```

<a id="sym-1597179"></a>

## VulkanRHI::vkAcquireNextImageKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1527 · function

```
VkResult VulkanRHI::vkAcquireNextImageKHR(VkDevice Device,VkSwapchainKHR Swapchain,uint64_t Timeout,VkSemaphore Semaphore,VkFence Fence,uint32_t * ImageIndex)
```

AST · строки 1527–1533

```
1529 Вызывает FWrapLayer::AcquireNextImageKHR(VK_RESULT_MAX_ENUM, Device, Swapchain, Timeout, Semaphore, Fence, ImageIndex)
1530 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkAcquireNextImageKHR(Device, Swapchain, Timeout, Semaphore, Fence, ImageIndex);
1531 Вызывает FWrapLayer::AcquireNextImageKHR(Result, Device, Swapchain, Timeout, Semaphore, Fence, ImageIndex)
1532 Возвращает Result
```

<a id="sym-1597180"></a>

## VulkanRHI::vkQueuePresentKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1535 · function

```
VkResult VulkanRHI::vkQueuePresentKHR(VkQueue Queue,const VkPresentInfoKHR * PresentInfo)
```

AST · строки 1535–1541

```
1537 Вызывает FWrapLayer::QueuePresent(VK_RESULT_MAX_ENUM, Queue, PresentInfo)
1538 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkQueuePresentKHR(Queue, PresentInfo);
1539 Вызывает FWrapLayer::QueuePresent(Result, Queue, PresentInfo)
1540 Возвращает Result
```

<a id="sym-1597181"></a>

## VulkanRHI::vkGetPhysicalDeviceSurfaceCapabilitiesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1543 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceSurfaceCapabilitiesKHR(VkPhysicalDevice PhysicalDevice,VkSurfaceKHR Surface,VkSurfaceCapabilitiesKHR * SurfaceCapabilities)
```

AST · строки 1543–1549

```
1545 Вызывает FWrapLayer::GetPhysicalDeviceSurfaceCapabilitiesKHR(VK_RESULT_MAX_ENUM, PhysicalDevice, Surface, SurfaceCapabilities)
1546 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceSurfaceCapabilitiesKHR(PhysicalDevice, Surface, SurfaceCapabilities);
1547 Вызывает FWrapLayer::GetPhysicalDeviceSurfaceCapabilitiesKHR(VK_SUCCESS, PhysicalDevice, Surface, SurfaceCapabilities)
1548 Возвращает Result
```

<a id="sym-1597182"></a>

## VulkanRHI::vkGetPhysicalDeviceSurfaceFormatsKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1551 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceSurfaceFormatsKHR(VkPhysicalDevice PhysicalDevice,VkSurfaceKHR Surface,uint32_t * SurfaceFormatCountPtr,VkSurfaceFormatKHR * SurfaceFormats)
```

AST · строки 1551–1557

```
1553 Вызывает FWrapLayer::GetPhysicalDeviceSurfaceFormatsKHR(VK_RESULT_MAX_ENUM, PhysicalDevice, Surface, SurfaceFormatCountPtr, SurfaceFormats)
1554 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceSurfaceFormatsKHR(PhysicalDevice, Surface, SurfaceFormatCountPtr, SurfaceFormats);
1555 Вызывает FWrapLayer::GetPhysicalDeviceSurfaceFormatsKHR(VK_SUCCESS, PhysicalDevice, Surface, SurfaceFormatCountPtr, SurfaceFormats)
1556 Возвращает Result
```

<a id="sym-1597183"></a>

## VulkanRHI::vkGetPhysicalDeviceSurfaceSupportKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1559 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceSurfaceSupportKHR(VkPhysicalDevice PhysicalDevice,uint32_t QueueFamilyIndex,VkSurfaceKHR Surface,VkBool32 * SupportedPtr)
```

AST · строки 1559–1565

```
1561 Вызывает FWrapLayer::GetPhysicalDeviceSurfaceSupportKHR(VK_RESULT_MAX_ENUM, PhysicalDevice, QueueFamilyIndex, Surface, SupportedPtr)
1562 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceSurfaceSupportKHR(PhysicalDevice, QueueFamilyIndex, Surface, SupportedPtr);
1563 Вызывает FWrapLayer::GetPhysicalDeviceSurfaceSupportKHR(VK_SUCCESS, PhysicalDevice, QueueFamilyIndex, Surface, SupportedPtr)
1564 Возвращает Result
```

<a id="sym-1597184"></a>

## VulkanRHI::vkGetPhysicalDeviceSurfacePresentModesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1567 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceSurfacePresentModesKHR(VkPhysicalDevice PhysicalDevice,VkSurfaceKHR Surface,uint32_t * PresentModeCountPtr,VkPresentModeKHR * PresentModesPtr)
```

AST · строки 1567–1573

```
1569 Вызывает FWrapLayer::GetPhysicalDeviceSurfacePresentModesKHR(VK_RESULT_MAX_ENUM, PhysicalDevice, Surface, PresentModeCountPtr, PresentModesPtr)
1570 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceSurfacePresentModesKHR(PhysicalDevice, Surface, PresentModeCountPtr, PresentModesPtr);
1571 Вызывает FWrapLayer::GetPhysicalDeviceSurfacePresentModesKHR(VK_SUCCESS, PhysicalDevice, Surface, PresentModeCountPtr, PresentModesPtr)
1572 Возвращает Result
```

<a id="sym-1597185"></a>

## VulkanRHI::vkCreateWin32SurfaceKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1576 · function

```
VkResult VulkanRHI::vkCreateWin32SurfaceKHR(VkInstance Instance,const VkWin32SurfaceCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSurfaceKHR * Surface)
```

AST · строки 1576–1582

```
1578 Вызывает FWrapLayer::CreateWin32SurfaceKHR(VK_RESULT_MAX_ENUM, Instance, CreateInfo, Surface)
1579 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateWin32SurfaceKHR(Instance, CreateInfo, Allocator, Surface);
1580 Вызывает FWrapLayer::CreateWin32SurfaceKHR(Result, Instance, CreateInfo, Surface)
1581 Возвращает Result
```

<a id="sym-1597186"></a>

## VulkanRHI::vkCreateAndroidSurfaceKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1586 · function

```
VkResult VulkanRHI::vkCreateAndroidSurfaceKHR(VkInstance Instance,const VkAndroidSurfaceCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSurfaceKHR * Surface)
```

AST · строки 1586–1592

```
1588 Вызывает FWrapLayer::CreateAndroidSurfaceKHR(VK_RESULT_MAX_ENUM, Instance, CreateInfo, Surface)
1589 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateAndroidSurfaceKHR(Instance, CreateInfo, Allocator, Surface);
1590 Вызывает FWrapLayer::CreateAndroidSurfaceKHR(Result, Instance, CreateInfo, Surface)
1591 Возвращает Result
```

<a id="sym-1597187"></a>

## VulkanRHI::vkDestroySurfaceKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1595 · function

```
void VulkanRHI::vkDestroySurfaceKHR(VkInstance Instance,VkSurfaceKHR Surface,const VkAllocationCallbacks * pAllocator)
```

AST · строки 1595–1600

```
1597 Вызывает FWrapLayer::DestroySurfaceKHR(VK_RESULT_MAX_ENUM, Instance, Surface)
1598 Вызывает VULKANAPINAMESPACE::vkDestroySurfaceKHR(Instance, Surface, pAllocator)
1599 Вызывает FWrapLayer::DestroySurfaceKHR(VK_SUCCESS, Instance, Surface)
```

<a id="sym-1597188"></a>

## VulkanRHI::vkGetImageMemoryRequirements2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1602 · function

```
void VulkanRHI::vkGetImageMemoryRequirements2(VkDevice Device,const VkImageMemoryRequirementsInfo2 * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 1602–1607

```
1604 Вызывает FWrapLayer::GetImageMemoryRequirements2(VK_RESULT_MAX_ENUM, Device, Info, MemoryRequirements)
1605 Вызывает VULKANAPINAMESPACE::vkGetImageMemoryRequirements2(Device, Info, MemoryRequirements)
1606 Вызывает FWrapLayer::GetImageMemoryRequirements2(VK_SUCCESS, Device, Info, MemoryRequirements)
```

<a id="sym-1597189"></a>

## VulkanRHI::vkGetBufferMemoryRequirements2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1609 · function

```
void VulkanRHI::vkGetBufferMemoryRequirements2(VkDevice Device,const VkBufferMemoryRequirementsInfo2 * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 1609–1614

```
1611 Вызывает FWrapLayer::GetBufferMemoryRequirements2(VK_RESULT_MAX_ENUM, Device, Info, MemoryRequirements)
1612 Вызывает VULKANAPINAMESPACE::vkGetBufferMemoryRequirements2(Device, Info, MemoryRequirements)
1613 Вызывает FWrapLayer::GetBufferMemoryRequirements2(VK_SUCCESS, Device, Info, MemoryRequirements)
```

<a id="sym-1597190"></a>

## VulkanRHI::vkCreateAccelerationStructureKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1616 · function

```
VkResult VulkanRHI::vkCreateAccelerationStructureKHR(VkDevice Device,const VkAccelerationStructureCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkAccelerationStructureKHR * AccelerationStructure)
```

AST · строки 1616–1622

```
1618 Вызывает FWrapLayer::CreateAccelerationStructureKHR(VK_RESULT_MAX_ENUM, Device, CreateInfo, Allocator, AccelerationStructure)
1619 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkCreateAccelerationStructureKHR(Device, CreateInfo, Allocator, AccelerationStructure);
1620 Вызывает FWrapLayer::CreateAccelerationStructureKHR(Result, Device, CreateInfo, Allocator, AccelerationStructure)
1621 Возвращает Result
```

<a id="sym-1597191"></a>

## VulkanRHI::vkDestroyAccelerationStructureKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1624 · function

```
void VulkanRHI::vkDestroyAccelerationStructureKHR(VkDevice Device,VkAccelerationStructureKHR AccelerationStructure,const VkAllocationCallbacks * Allocator)
```

AST · строки 1624–1629

```
1626 Вызывает FWrapLayer::DestroyAccelerationStructureKHR(VK_RESULT_MAX_ENUM, Device, AccelerationStructure, Allocator)
1627 Вызывает VULKANAPINAMESPACE::vkDestroyAccelerationStructureKHR(Device, AccelerationStructure, Allocator)
1628 Вызывает FWrapLayer::DestroyAccelerationStructureKHR(VK_SUCCESS, Device, AccelerationStructure, Allocator)
```

<a id="sym-1597192"></a>

## VulkanRHI::vkCmdBuildAccelerationStructuresKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1631 · function

```
void VulkanRHI::vkCmdBuildAccelerationStructuresKHR(VkCommandBuffer CommandBuffer,uint32 InfoCount,const VkAccelerationStructureBuildGeometryInfoKHR * Infos,const VkAccelerationStructureBuildRangeInfoKHR * const * BuildRangeInfos)
```

AST · строки 1631–1636

```
1633 Вызывает FWrapLayer::CmdBuildAccelerationStructuresKHR(VK_RESULT_MAX_ENUM, CommandBuffer, InfoCount, Infos, BuildRangeInfos)
1634 Вызывает VULKANAPINAMESPACE::vkCmdBuildAccelerationStructuresKHR(CommandBuffer, InfoCount, Infos, BuildRangeInfos)
1635 Вызывает FWrapLayer::CmdBuildAccelerationStructuresKHR(VK_SUCCESS, CommandBuffer, InfoCount, Infos, BuildRangeInfos)
```

<a id="sym-1597193"></a>

## VulkanRHI::vkGetAccelerationStructureBuildSizesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1638 · function

```
void VulkanRHI::vkGetAccelerationStructureBuildSizesKHR(VkDevice Device,VkAccelerationStructureBuildTypeKHR BuildType,const VkAccelerationStructureBuildGeometryInfoKHR * BuildInfo,const uint32 * MaxPrimitiveCounts,VkAccelerationStructureBuildSizesInfoKHR * SizeInfo)
```

AST · строки 1638–1643

```
1640 Вызывает FWrapLayer::GetAccelerationStructureBuildSizesKHR(VK_RESULT_MAX_ENUM, Device, BuildType, BuildInfo, MaxPrimitiveCounts, SizeInfo)
1641 Вызывает VULKANAPINAMESPACE::vkGetAccelerationStructureBuildSizesKHR(Device, BuildType, BuildInfo, MaxPrimitiveCounts, SizeInfo)
1642 Вызывает FWrapLayer::GetAccelerationStructureBuildSizesKHR(VK_SUCCESS, Device, BuildType, BuildInfo, MaxPrimitiveCounts, SizeInfo)
```

<a id="sym-1597194"></a>

## VulkanRHI::vkGetAccelerationStructureDeviceAddressKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1645 · function

```
VkDeviceAddress VulkanRHI::vkGetAccelerationStructureDeviceAddressKHR(VkDevice Device,const VkAccelerationStructureDeviceAddressInfoKHR * Info)
```

AST · строки 1645–1651

```
1647 Вызывает FWrapLayer::GetAccelerationStructureDeviceAddressKHR(VK_RESULT_MAX_ENUM, Device, Info)
1648 Объявляет — VkDeviceAddress Result = VULKANAPINAMESPACE::vkGetAccelerationStructureDeviceAddressKHR(Device, Info);
1649 Вызывает FWrapLayer::GetAccelerationStructureDeviceAddressKHR(VK_SUCCESS, Device, Info)
1650 Возвращает Result
```

<a id="sym-1597195"></a>

## VulkanRHI::vkCmdTraceRaysKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1653 · function

```
void VulkanRHI::vkCmdTraceRaysKHR(VkCommandBuffer CommandBuffer,const VkStridedDeviceAddressRegionKHR * RaygenShaderBindingTable,const VkStridedDeviceAddressRegionKHR * MissShaderBindingTable,const VkStridedDeviceAddressRegionKHR * HitShaderBindingTable,const VkStridedDeviceAddressRegionKHR * CallableShaderBindingTable,uint32 width,uint32 height,uint32 depth)
```

AST · строки 1653–1658

```
1655 Вызывает FWrapLayer::CmdTraceRaysKHR(VK_RESULT_MAX_ENUM, CommandBuffer, RaygenShaderBindingTable, MissShaderBindingTable, HitShaderBindingTable, CallableShaderBindingTable, width, height, depth)
1656 Вызывает VULKANAPINAMESPACE::vkCmdTraceRaysKHR(CommandBuffer, RaygenShaderBindingTable, MissShaderBindingTable, HitShaderBindingTable, CallableShaderBindingTable, width, height, depth)
1657 Вызывает FWrapLayer::CmdTraceRaysKHR(VK_SUCCESS, CommandBuffer, RaygenShaderBindingTable, MissShaderBindingTable, HitShaderBindingTable, CallableShaderBindingTable, width, height, depth)
```

<a id="sym-1597196"></a>

## VulkanRHI::vkCmdTraceRaysIndirectKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1660 · function

```
void VulkanRHI::vkCmdTraceRaysIndirectKHR(VkCommandBuffer CommandBuffer,const VkStridedDeviceAddressRegionKHR * RaygenShaderBindingTable,const VkStridedDeviceAddressRegionKHR * MissShaderBindingTable,const VkStridedDeviceAddressRegionKHR * HitShaderBindingTable,const VkStridedDeviceAddressRegionKHR * CallableShaderBindingTable,VkDeviceAddress IndirectDeviceAddress)
```

AST · строки 1660–1665

```
1662 Вызывает FWrapLayer::CmdTraceRaysIndirectKHR(VK_RESULT_MAX_ENUM, CommandBuffer, RaygenShaderBindingTable, MissShaderBindingTable, HitShaderBindingTable, CallableShaderBindingTable, IndirectDeviceAddress)
1663 Вызывает VULKANAPINAMESPACE::vkCmdTraceRaysIndirectKHR(CommandBuffer, RaygenShaderBindingTable, MissShaderBindingTable, HitShaderBindingTable, CallableShaderBindingTable, IndirectDeviceAddress)
1664 Вызывает FWrapLayer::CmdTraceRaysIndirectKHR(VK_SUCCESS, CommandBuffer, RaygenShaderBindingTable, MissShaderBindingTable, HitShaderBindingTable, CallableShaderBindingTable, IndirectDeviceAddress)
```

<a id="sym-1597197"></a>

## VulkanRHI::vkCmdTraceRaysIndirect2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1667 · function

```
void VulkanRHI::vkCmdTraceRaysIndirect2KHR(VkCommandBuffer CommandBuffer,VkDeviceAddress IndirectDeviceAddress)
```

AST · строки 1667–1672

```
1669 Вызывает FWrapLayer::CmdTraceRaysIndirect2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, IndirectDeviceAddress)
1670 Вызывает VULKANAPINAMESPACE::vkCmdTraceRaysIndirect2KHR(CommandBuffer, IndirectDeviceAddress)
1671 Вызывает FWrapLayer::CmdTraceRaysIndirect2KHR(VK_SUCCESS, CommandBuffer, IndirectDeviceAddress)
```

<a id="sym-1597198"></a>

## VulkanRHI::vkCreateRayTracingPipelinesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1674 · function

```
VkResult VulkanRHI::vkCreateRayTracingPipelinesKHR(VkDevice Device,VkDeferredOperationKHR DeferredOperation,VkPipelineCache PipelineCache,uint32_t CreateInfoCount,const VkRayTracingPipelineCreateInfoKHR * CreateInfos,const VkAllocationCallbacks * Allocator,VkPipeline * Pipelines)
```

AST · строки 1674–1680

```
1676 Вызывает FWrapLayer::CreateRayTracingPipelinesKHR(VK_RESULT_MAX_ENUM, Device, DeferredOperation, PipelineCache, CreateInfoCount, CreateInfos, Allocator, Pipelines)
1677 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkCreateRayTracingPipelinesKHR(Device, DeferredOperation, PipelineCache, CreateInfoCount, CreateInfos, Allocator, Pipelines);
1678 Вызывает FWrapLayer::CreateRayTracingPipelinesKHR(Result, Device, DeferredOperation, PipelineCache, CreateInfoCount, CreateInfos, Allocator, Pipelines)
1679 Возвращает Result
```

<a id="sym-1597199"></a>

## VulkanRHI::vkGetRayTracingShaderGroupHandlesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1682 · function

```
VkResult VulkanRHI::vkGetRayTracingShaderGroupHandlesKHR(VkDevice Device,VkPipeline Pipeline,uint32_t FirstGroup,uint32_t GroupCount,size_t DataSize,void * Data)
```

AST · строки 1682–1688

```
1684 Вызывает FWrapLayer::GetRayTracingShaderGroupHandlesKHR(VK_RESULT_MAX_ENUM, Device, Pipeline, FirstGroup, GroupCount, DataSize, Data)
1685 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetRayTracingShaderGroupHandlesKHR(Device, Pipeline, FirstGroup, GroupCount, DataSize, Data);
1686 Вызывает FWrapLayer::GetRayTracingShaderGroupHandlesKHR(Result, Device, Pipeline, FirstGroup, GroupCount, DataSize, Data)
1687 Возвращает Result
```

<a id="sym-1597200"></a>

## VulkanRHI::vkCmdWriteAccelerationStructuresPropertiesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1690 · function

```
void VulkanRHI::vkCmdWriteAccelerationStructuresPropertiesKHR(VkCommandBuffer CommandBuffer,uint32_t AccelerationStructureCount,const VkAccelerationStructureKHR * AccelerationStructures,VkQueryType QueryType,VkQueryPool QueryPool,uint32_t FirstQuery)
```

AST · строки 1690–1695

```
1692 Вызывает FWrapLayer::CmdWriteAccelerationStructuresPropertiesKHR(VK_RESULT_MAX_ENUM, CommandBuffer, AccelerationStructureCount, AccelerationStructures, QueryType, QueryPool, FirstQuery)
1693 Вызывает VULKANAPINAMESPACE::vkCmdWriteAccelerationStructuresPropertiesKHR(CommandBuffer, AccelerationStructureCount, AccelerationStructures, QueryType, QueryPool, FirstQuery)
1694 Вызывает FWrapLayer::CmdWriteAccelerationStructuresPropertiesKHR(VK_SUCCESS, CommandBuffer, AccelerationStructureCount, AccelerationStructures, QueryType, QueryPool, FirstQuery)
```

<a id="sym-1597201"></a>

## VulkanRHI::vkCmdCopyAccelerationStructureKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1697 · function

```
void VulkanRHI::vkCmdCopyAccelerationStructureKHR(VkCommandBuffer CommandBuffer,const VkCopyAccelerationStructureInfoKHR * Info)
```

AST · строки 1697–1702

```
1699 Вызывает FWrapLayer::CmdCopyAccelerationStructureKHR(VK_RESULT_MAX_ENUM, CommandBuffer, Info)
1700 Вызывает VULKANAPINAMESPACE::vkCmdCopyAccelerationStructureKHR(CommandBuffer, Info)
1701 Вызывает FWrapLayer::CmdCopyAccelerationStructureKHR(VK_SUCCESS, CommandBuffer, Info)
```

<a id="sym-1597202"></a>

## VulkanRHI::vkGetBufferDeviceAddressKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1704 · function

```
VkDeviceAddress VulkanRHI::vkGetBufferDeviceAddressKHR(VkDevice Device,const VkBufferDeviceAddressInfo * Info)
```

AST · строки 1704–1710

```
1706 Вызывает FWrapLayer::GetBufferDeviceAddressKHR(VK_RESULT_MAX_ENUM, Device, Info)
1707 Объявляет — const VkDeviceAddress Result = VULKANAPINAMESPACE::vkGetBufferDeviceAddressKHR(Device, Info);
1708 Вызывает FWrapLayer::GetBufferDeviceAddressKHR(VK_SUCCESS, Device, Info)
1709 Возвращает Result
```

<a id="sym-1597203"></a>

## VulkanRHI::vkGetDeviceImageMemoryRequirementsKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1712 · function

```
void VulkanRHI::vkGetDeviceImageMemoryRequirementsKHR(VkDevice Device,const VkDeviceImageMemoryRequirements * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 1712–1717

```
1714 Вызывает FWrapLayer::GetDeviceImageMemoryRequirementsKHR(VK_RESULT_MAX_ENUM, Device, Info, MemoryRequirements)
1715 Вызывает VULKANAPINAMESPACE::vkGetDeviceImageMemoryRequirementsKHR(Device, Info, MemoryRequirements)
1716 Вызывает FWrapLayer::GetDeviceImageMemoryRequirementsKHR(VK_SUCCESS, Device, Info, MemoryRequirements)
```

<a id="sym-1597204"></a>

## VulkanRHI::vkGetDeviceBufferMemoryRequirementsKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1719 · function

```
void VulkanRHI::vkGetDeviceBufferMemoryRequirementsKHR(VkDevice Device,const VkDeviceBufferMemoryRequirements * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 1719–1724

```
1721 Вызывает FWrapLayer::GetDeviceBufferMemoryRequirementsKHR(VK_RESULT_MAX_ENUM, Device, Info, MemoryRequirements)
1722 Вызывает VULKANAPINAMESPACE::vkGetDeviceBufferMemoryRequirementsKHR(Device, Info, MemoryRequirements)
1723 Вызывает FWrapLayer::GetDeviceBufferMemoryRequirementsKHR(VK_SUCCESS, Device, Info, MemoryRequirements)
```

<a id="sym-1597205"></a>

## VulkanRHI::vkResetQueryPoolEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1726 · function

```
void VulkanRHI::vkResetQueryPoolEXT(VkDevice Device,VkQueryPool QueryPool,uint32_t FirstQuery,uint32_t QueryCount)
```

AST · строки 1726–1731

```
1728 Вызывает FWrapLayer::ResetQueryPoolEXT(VK_RESULT_MAX_ENUM, Device, QueryPool, FirstQuery, QueryCount)
1729 Вызывает VULKANAPINAMESPACE::vkResetQueryPoolEXT(Device, QueryPool, FirstQuery, QueryCount)
1730 Вызывает FWrapLayer::ResetQueryPoolEXT(VK_SUCCESS, Device, QueryPool, FirstQuery, QueryCount)
```

<a id="sym-1597206"></a>

## VulkanRHI::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1733 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT(VkPhysicalDevice PhysicalDevice,uint32_t * TimeDomainCount,VkTimeDomainEXT * TimeDomains)
```

AST · строки 1733–1739

```
1735 Вызывает FWrapLayer::GetPhysicalDeviceCalibrateableTimeDomainsEXT(VK_RESULT_MAX_ENUM, PhysicalDevice, TimeDomainCount, TimeDomains)
1736 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT(PhysicalDevice, TimeDomainCount, TimeDomains);
1737 Вызывает FWrapLayer::GetPhysicalDeviceCalibrateableTimeDomainsEXT(Result, PhysicalDevice, TimeDomainCount, TimeDomains)
1738 Возвращает Result
```

<a id="sym-1597207"></a>

## VulkanRHI::vkGetCalibratedTimestampsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1741 · function

```
VkResult VulkanRHI::vkGetCalibratedTimestampsEXT(VkDevice Device,uint32_t TimestampCount,const VkCalibratedTimestampInfoEXT * TimestampInfos,uint64_t * Timestamps,uint64_t * MaxDeviation)
```

AST · строки 1741–1747

```
1743 Вызывает FWrapLayer::GetCalibratedTimestampsEXT(VK_RESULT_MAX_ENUM, Device, TimestampCount, TimestampInfos, Timestamps, MaxDeviation)
1744 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetCalibratedTimestampsEXT(Device, TimestampCount, TimestampInfos, Timestamps, MaxDeviation);
1745 Вызывает FWrapLayer::GetCalibratedTimestampsEXT(Result, Device, TimestampCount, TimestampInfos, Timestamps, MaxDeviation)
1746 Возвращает Result
```

<a id="sym-1597208"></a>

## VulkanRHI::vkBindBufferMemory2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1749 · function

```
VkResult VulkanRHI::vkBindBufferMemory2(VkDevice Device,uint32_t BindInfoCount,const VkBindBufferMemoryInfo * BindInfos)
```

AST · строки 1749–1755

```
1751 Вызывает FWrapLayer::BindBufferMemory2(VK_RESULT_MAX_ENUM, Device, BindInfoCount, BindInfos)
1752 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkBindBufferMemory2(Device, BindInfoCount, BindInfos);
1753 Вызывает FWrapLayer::BindBufferMemory2(Result, Device, BindInfoCount, BindInfos)
1754 Возвращает Result
```

<a id="sym-1597209"></a>

## VulkanRHI::vkBindImageMemory2

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1757 · function

```
VkResult VulkanRHI::vkBindImageMemory2(VkDevice Device,uint32_t BindInfoCount,const VkBindImageMemoryInfo * BindInfos)
```

AST · строки 1757–1763

```
1759 Вызывает FWrapLayer::BindImageMemory2(VK_RESULT_MAX_ENUM, Device, BindInfoCount, BindInfos)
1760 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkBindImageMemory2(Device, BindInfoCount, BindInfos);
1761 Вызывает FWrapLayer::BindImageMemory2(Result, Device, BindInfoCount, BindInfos)
1762 Возвращает Result
```

<a id="sym-1597210"></a>

## VulkanRHI::vkCmdPipelineBarrier2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1765 · function

```
void VulkanRHI::vkCmdPipelineBarrier2KHR(VkCommandBuffer CommandBuffer,const VkDependencyInfo * DependencyInfo)
```

AST · строки 1765–1770

```
1767 Вызывает FWrapLayer::CmdPipelineBarrier2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, DependencyInfo)
1768 Вызывает VULKANAPINAMESPACE::vkCmdPipelineBarrier2KHR(CommandBuffer, DependencyInfo)
1769 Вызывает FWrapLayer::CmdPipelineBarrier2KHR(VK_SUCCESS, CommandBuffer, DependencyInfo)
```

<a id="sym-1597211"></a>

## VulkanRHI::vkCmdResetEvent2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1772 · function

```
void VulkanRHI::vkCmdResetEvent2KHR(VkCommandBuffer CommandBuffer,VkEvent Event,VkPipelineStageFlags2 StageMask)
```

AST · строки 1772–1777

```
1774 Вызывает FWrapLayer::CmdResetEvent2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, Event, StageMask)
1775 Вызывает VULKANAPINAMESPACE::vkCmdResetEvent2KHR(CommandBuffer, Event, StageMask)
1776 Вызывает FWrapLayer::CmdResetEvent2KHR(VK_SUCCESS, CommandBuffer, Event, StageMask)
```

<a id="sym-1597212"></a>

## VulkanRHI::vkCmdSetEvent2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1779 · function

```
void VulkanRHI::vkCmdSetEvent2KHR(VkCommandBuffer CommandBuffer,VkEvent Event,const VkDependencyInfo * DependencyInfo)
```

AST · строки 1779–1784

```
1781 Вызывает FWrapLayer::CmdSetEvent2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, Event, DependencyInfo)
1782 Вызывает VULKANAPINAMESPACE::vkCmdSetEvent2KHR(CommandBuffer, Event, DependencyInfo)
1783 Вызывает FWrapLayer::CmdSetEvent2KHR(VK_SUCCESS, CommandBuffer, Event, DependencyInfo)
```

<a id="sym-1597213"></a>

## VulkanRHI::vkCmdWaitEvents2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1786 · function

```
void VulkanRHI::vkCmdWaitEvents2KHR(VkCommandBuffer CommandBuffer,uint32_t EventCount,const VkEvent * Events,const VkDependencyInfo * DependencyInfos)
```

AST · строки 1786–1791

```
1788 Вызывает FWrapLayer::CmdWaitEvents2KHR(VK_RESULT_MAX_ENUM, CommandBuffer, EventCount, Events, DependencyInfos)
1789 Вызывает VULKANAPINAMESPACE::vkCmdWaitEvents2KHR(CommandBuffer, EventCount, Events, DependencyInfos)
1790 Вызывает FWrapLayer::CmdWaitEvents2KHR(VK_SUCCESS, CommandBuffer, EventCount, Events, DependencyInfos)
```

<a id="sym-1597214"></a>

## VulkanRHI::vkQueueSubmit2KHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1793 · function

```
void VulkanRHI::vkQueueSubmit2KHR(VkQueue Queue,uint32_t SubmitCount,const VkSubmitInfo2 * Submits,VkFence Fence)
```

AST · строки 1793–1798

```
1795 Вызывает FWrapLayer::QueueSubmit2KHR(VK_RESULT_MAX_ENUM, Queue, SubmitCount, Submits, Fence)
1796 Вызывает VULKANAPINAMESPACE::vkQueueSubmit2KHR(Queue, SubmitCount, Submits, Fence)
1797 Вызывает FWrapLayer::QueueSubmit2KHR(VK_SUCCESS, Queue, SubmitCount, Submits, Fence)
```

<a id="sym-1597215"></a>

## VulkanRHI::vkGetDescriptorSetLayoutSizeEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1800 · function

```
void VulkanRHI::vkGetDescriptorSetLayoutSizeEXT(VkDevice Device,VkDescriptorSetLayout Layout,VkDeviceSize * OutLayoutSizeInBytes)
```

AST · строки 1800–1805

```
1802 Вызывает FWrapLayer::GetDescriptorSetLayoutSizeEXT(VK_RESULT_MAX_ENUM, Device, Layout, OutLayoutSizeInBytes)
1803 Вызывает VULKANAPINAMESPACE::vkGetDescriptorSetLayoutSizeEXT(Device, Layout, OutLayoutSizeInBytes)
1804 Вызывает FWrapLayer::GetDescriptorSetLayoutSizeEXT(VK_SUCCESS, Device, Layout, OutLayoutSizeInBytes)
```

<a id="sym-1597216"></a>

## VulkanRHI::vkGetDescriptorSetLayoutBindingOffsetEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1807 · function

```
void VulkanRHI::vkGetDescriptorSetLayoutBindingOffsetEXT(VkDevice Device,VkDescriptorSetLayout Layout,uint32_t Binding,VkDeviceSize * Offset)
```

AST · строки 1807–1812

```
1809 Вызывает FWrapLayer::GetDescriptorSetLayoutBindingOffsetEXT(VK_RESULT_MAX_ENUM, Device, Layout, Binding, Offset)
1810 Вызывает VULKANAPINAMESPACE::vkGetDescriptorSetLayoutBindingOffsetEXT(Device, Layout, Binding, Offset)
1811 Вызывает FWrapLayer::GetDescriptorSetLayoutBindingOffsetEXT(VK_SUCCESS, Device, Layout, Binding, Offset)
```

<a id="sym-1597217"></a>

## VulkanRHI::vkCmdBindDescriptorBuffersEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1814 · function

```
void VulkanRHI::vkCmdBindDescriptorBuffersEXT(VkCommandBuffer CommandBuffer,uint32_t BufferCount,const VkDescriptorBufferBindingInfoEXT * BindingInfos)
```

AST · строки 1814–1819

```
1816 Вызывает FWrapLayer::CmdBindDescriptorBuffersEXT(VK_RESULT_MAX_ENUM, CommandBuffer, BufferCount, BindingInfos)
1817 Вызывает VULKANAPINAMESPACE::vkCmdBindDescriptorBuffersEXT(CommandBuffer, BufferCount, BindingInfos)
1818 Вызывает FWrapLayer::CmdBindDescriptorBuffersEXT(VK_SUCCESS, CommandBuffer, BufferCount, BindingInfos)
```

<a id="sym-1597218"></a>

## VulkanRHI::vkCmdSetDescriptorBufferOffsetsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1821 · function

```
void VulkanRHI::vkCmdSetDescriptorBufferOffsetsEXT(VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipelineLayout Layout,uint32_t FirstSet,uint32_t SetCount,const uint32_t * BufferIndices,const VkDeviceSize * Offsets)
```

AST · строки 1821–1826

```
1823 Вызывает FWrapLayer::CmdSetDescriptorBufferOffsetsEXT(VK_RESULT_MAX_ENUM, CommandBuffer, PipelineBindPoint, Layout, FirstSet, SetCount, BufferIndices, Offsets)
1824 Вызывает VULKANAPINAMESPACE::vkCmdSetDescriptorBufferOffsetsEXT(CommandBuffer, PipelineBindPoint, Layout, FirstSet, SetCount, BufferIndices, Offsets)
1825 Вызывает FWrapLayer::CmdSetDescriptorBufferOffsetsEXT(VK_SUCCESS, CommandBuffer, PipelineBindPoint, Layout, FirstSet, SetCount, BufferIndices, Offsets)
```

<a id="sym-1597219"></a>

## VulkanRHI::vkCmdSetDescriptorBufferOffsets2EXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1828 · function

```
void VulkanRHI::vkCmdSetDescriptorBufferOffsets2EXT(VkCommandBuffer CommandBuffer,const VkSetDescriptorBufferOffsetsInfoEXT * SetDescriptorBufferOffsetsInfo)
```

AST · строки 1828–1833

```
1830 Вызывает FWrapLayer::CmdSetDescriptorBufferOffsets2EXT(VK_RESULT_MAX_ENUM, CommandBuffer, SetDescriptorBufferOffsetsInfo)
1831 Вызывает VULKANAPINAMESPACE::vkCmdSetDescriptorBufferOffsets2EXT(CommandBuffer, SetDescriptorBufferOffsetsInfo)
1832 Вызывает FWrapLayer::CmdSetDescriptorBufferOffsets2EXT(VK_SUCCESS, CommandBuffer, SetDescriptorBufferOffsetsInfo)
```

<a id="sym-1597220"></a>

## VulkanRHI::vkGetDescriptorEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1835 · function

```
void VulkanRHI::vkGetDescriptorEXT(VkDevice Device,const VkDescriptorGetInfoEXT * DescriptorInfo,size_t DataSize,void * Descriptor)
```

AST · строки 1835–1840

```
1837 Вызывает FWrapLayer::GetDescriptorEXT(VK_RESULT_MAX_ENUM, Device, DescriptorInfo, DataSize, Descriptor)
1838 Вызывает VULKANAPINAMESPACE::vkGetDescriptorEXT(Device, DescriptorInfo, DataSize, Descriptor)
1839 Вызывает FWrapLayer::GetDescriptorEXT(VK_SUCCESS, Device, DescriptorInfo, DataSize, Descriptor)
```

<a id="sym-1597221"></a>

## VulkanRHI::vkCreateDeferredOperationKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1842 · function

```
VkResult VulkanRHI::vkCreateDeferredOperationKHR(VkDevice Device,const VkAllocationCallbacks * Allocator,VkDeferredOperationKHR * DeferredOperation)
```

AST · строки 1842–1848

```
1844 Вызывает FWrapLayer::CreateDeferredOperationKHR(VK_RESULT_MAX_ENUM, Device, Allocator, DeferredOperation)
1845 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateDeferredOperationKHR(Device, Allocator, DeferredOperation);
1846 Вызывает FWrapLayer::CreateDeferredOperationKHR(Result, Device, Allocator, DeferredOperation)
1847 Возвращает Result
```

<a id="sym-1597222"></a>

## VulkanRHI::vkDestroyDeferredOperationKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1850 · function

```
void VulkanRHI::vkDestroyDeferredOperationKHR(VkDevice Device,VkDeferredOperationKHR DeferredOperation,const VkAllocationCallbacks * Allocator)
```

AST · строки 1850–1855

```
1852 Вызывает FWrapLayer::DestroyDeferredOperationKHR(VK_RESULT_MAX_ENUM, Device, DeferredOperation, Allocator)
1853 Вызывает VULKANAPINAMESPACE::vkDestroyDeferredOperationKHR(Device, DeferredOperation, Allocator)
1854 Вызывает FWrapLayer::DestroyDeferredOperationKHR(VK_SUCCESS, Device, DeferredOperation, Allocator)
```

<a id="sym-1597223"></a>

## VulkanRHI::vkDeferredOperationJoinKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1857 · function

```
VkResult VulkanRHI::vkDeferredOperationJoinKHR(VkDevice Device,VkDeferredOperationKHR DeferredOperation)
```

AST · строки 1857–1863

```
1859 Вызывает FWrapLayer::DeferredOperationJoinKHR(VK_RESULT_MAX_ENUM, Device, DeferredOperation)
1860 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkDeferredOperationJoinKHR(Device, DeferredOperation);
1861 Вызывает FWrapLayer::DeferredOperationJoinKHR(Result, Device, DeferredOperation)
1862 Возвращает Result
```

<a id="sym-1597224"></a>

## VulkanRHI::vkGetDeferredOperationMaxConcurrencyKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1865 · function

```
uint32_t VulkanRHI::vkGetDeferredOperationMaxConcurrencyKHR(VkDevice Device,VkDeferredOperationKHR DeferredOperation)
```

AST · строки 1865–1871

```
1867 Вызывает FWrapLayer::GetDeferredOperationMaxConcurrencyKHR(VK_RESULT_MAX_ENUM, Device, DeferredOperation)
1868 Объявляет — uint32_t Result = VULKANAPINAMESPACE::vkGetDeferredOperationMaxConcurrencyKHR(Device, DeferredOperation);
1869 Вызывает FWrapLayer::GetDeferredOperationMaxConcurrencyKHR(VK_SUCCESS, Device, DeferredOperation)
1870 Возвращает Result
```

<a id="sym-1597225"></a>

## VulkanRHI::vkGetDeferredOperationResultKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1873 · function

```
VkResult VulkanRHI::vkGetDeferredOperationResultKHR(VkDevice Device,VkDeferredOperationKHR DeferredOperation)
```

AST · строки 1873–1879

```
1875 Вызывает FWrapLayer::GetDeferredOperationResultKHR(VK_RESULT_MAX_ENUM, Device, DeferredOperation)
1876 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetDeferredOperationResultKHR(Device, DeferredOperation);
1877 Вызывает FWrapLayer::GetDeferredOperationResultKHR(Result, Device, DeferredOperation)
1878 Возвращает Result
```

<a id="sym-1597226"></a>

## VulkanRHI::vkGetDeviceFaultInfoEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1881 · function

```
VkResult VulkanRHI::vkGetDeviceFaultInfoEXT(VkDevice Device,VkDeviceFaultCountsEXT * FaultCounts,VkDeviceFaultInfoEXT * FaultInfo)
```

AST · строки 1881–1887

```
1883 Вызывает FWrapLayer::GetDeviceFaultInfoEXT(VK_RESULT_MAX_ENUM, Device, FaultCounts, FaultInfo)
1884 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetDeviceFaultInfoEXT(Device, FaultCounts, FaultInfo);
1885 Вызывает FWrapLayer::GetDeviceFaultInfoEXT(Result, Device, FaultCounts, FaultInfo)
1886 Возвращает Result
```

<a id="sym-1597227"></a>

## VulkanRHI::vkGetPhysicalDeviceToolPropertiesEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1889 · function

```
VkResult VulkanRHI::vkGetPhysicalDeviceToolPropertiesEXT(VkPhysicalDevice PhysicalDevice,uint32_t * ToolCount,VkPhysicalDeviceToolPropertiesEXT * ToolProperties)
```

AST · строки 1889–1895

```
1891 Вызывает FWrapLayer::GetPhysicalDeviceToolPropertiesEXT(VK_RESULT_MAX_ENUM, PhysicalDevice, ToolCount, ToolProperties)
1892 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetPhysicalDeviceToolPropertiesEXT(PhysicalDevice, ToolCount, ToolProperties);
1893 Вызывает FWrapLayer::GetPhysicalDeviceToolPropertiesEXT(Result, PhysicalDevice, ToolCount, ToolProperties)
1894 Возвращает Result
```

<a id="sym-1597228"></a>

## VulkanRHI::vkCreateSamplerYcbcrConversion

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1897 · function

```
VkResult VulkanRHI::vkCreateSamplerYcbcrConversion(VkDevice Device,const VkSamplerYcbcrConversionCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkSamplerYcbcrConversion * YcbcrConversion)
```

AST · строки 1897–1903

```
1899 Вызывает FWrapLayer::CreateSamplerYcbcrConversion(VK_RESULT_MAX_ENUM, Device, CreateInfo, Allocator, YcbcrConversion)
1900 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateSamplerYcbcrConversion(Device, CreateInfo, Allocator, YcbcrConversion);
1901 Вызывает FWrapLayer::CreateSamplerYcbcrConversion(Result, Device, CreateInfo, Allocator, YcbcrConversion)
1902 Возвращает Result
```

<a id="sym-1597229"></a>

## VulkanRHI::vkDestroySamplerYcbcrConversion

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1905 · function

```
void VulkanRHI::vkDestroySamplerYcbcrConversion(VkDevice Device,VkSamplerYcbcrConversion YcbcrConversion,const VkAllocationCallbacks * Allocator)
```

AST · строки 1905–1910

```
1907 Вызывает FWrapLayer::DestroySamplerYcbcrConversion(VK_RESULT_MAX_ENUM, Device, YcbcrConversion, Allocator)
1908 Вызывает VULKANAPINAMESPACE::vkDestroySamplerYcbcrConversion(Device, YcbcrConversion, Allocator)
1909 Вызывает FWrapLayer::DestroySamplerYcbcrConversion(VK_SUCCESS, Device, YcbcrConversion, Allocator)
```

<a id="sym-1597230"></a>

## VulkanRHI::vkGetAndroidHardwareBufferPropertiesANDROID

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1913 · function

```
VkResult VulkanRHI::vkGetAndroidHardwareBufferPropertiesANDROID(VkDevice Device,const struct AHardwareBuffer * Buffer,VkAndroidHardwareBufferPropertiesANDROID * Properties)
```

AST · строки 1913–1919

```
1915 Вызывает FWrapLayer::GetAndroidHardwareBufferPropertiesANDROID(VK_RESULT_MAX_ENUM, Device, Buffer, Properties)
1916 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkGetAndroidHardwareBufferPropertiesANDROID(Device, Buffer, Properties);
1917 Вызывает FWrapLayer::GetAndroidHardwareBufferPropertiesANDROID(Result, Device, Buffer, Properties)
1918 Возвращает Result
```

<a id="sym-1597231"></a>

## VulkanRHI::vkGetSemaphoreCounterValueKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1922 · function

```
VkResult VulkanRHI::vkGetSemaphoreCounterValueKHR(VkDevice Device,VkSemaphore Semaphore,uint64_t * Value)
```

AST · строки 1922–1928

```
1924 Вызывает FWrapLayer::GetSemaphoreCounterValueKHR(VK_RESULT_MAX_ENUM, Device, Semaphore, Value)
1925 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetSemaphoreCounterValueKHR(Device, Semaphore, Value);
1926 Вызывает FWrapLayer::GetSemaphoreCounterValueKHR(Result, Device, Semaphore, Value)
1927 Возвращает Result
```

<a id="sym-1597232"></a>

## VulkanRHI::vkWaitSemaphoresKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1930 · function

```
VkResult VulkanRHI::vkWaitSemaphoresKHR(VkDevice Device,const VkSemaphoreWaitInfo * WaitInfo,uint64_t Timeout)
```

AST · строки 1930–1936

```
1932 Вызывает FWrapLayer::WaitSemaphoresKHR(VK_RESULT_MAX_ENUM, Device, WaitInfo, Timeout)
1933 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkWaitSemaphoresKHR(Device, WaitInfo, Timeout);
1934 Вызывает FWrapLayer::WaitSemaphoresKHR(Result, Device, WaitInfo, Timeout)
1935 Возвращает Result
```

<a id="sym-1597233"></a>

## VulkanRHI::vkSignalSemaphoreKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1938 · function

```
VkResult VulkanRHI::vkSignalSemaphoreKHR(VkDevice Device,const VkSemaphoreSignalInfo * SignalInfo)
```

AST · строки 1938–1944

```
1940 Вызывает FWrapLayer::SignalSemaphoreKHR(VK_RESULT_MAX_ENUM, Device, SignalInfo)
1941 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkSignalSemaphoreKHR(Device, SignalInfo);
1942 Вызывает FWrapLayer::SignalSemaphoreKHR(Result, Device, SignalInfo)
1943 Возвращает Result
```

<a id="sym-1597234"></a>

## VulkanRHI::vkCreateShadersEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1946 · function

```
VkResult VulkanRHI::vkCreateShadersEXT(VkDevice Device,uint32_t CreateInfoCount,const VkShaderCreateInfoEXT * CreateInfos,const VkAllocationCallbacks * Allocator,VkShaderEXT * Shaders)
```

AST · строки 1946–1952

```
1948 Вызывает FWrapLayer::CreateShadersEXT(VK_RESULT_MAX_ENUM, Device, CreateInfoCount, CreateInfos, Allocator, Shaders)
1949 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkCreateShadersEXT(Device, CreateInfoCount, CreateInfos, Allocator, Shaders);
1950 Вызывает FWrapLayer::CreateShadersEXT(Result, Device, CreateInfoCount, CreateInfos, Allocator, Shaders)
1951 Возвращает Result
```

<a id="sym-1597235"></a>

## VulkanRHI::vkDestroyShaderEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1954 · function

```
void VulkanRHI::vkDestroyShaderEXT(VkDevice Device,VkShaderEXT Shader,const VkAllocationCallbacks * Allocator)
```

AST · строки 1954–1959

```
1956 Вызывает FWrapLayer::DestroyShaderEXT(VK_RESULT_MAX_ENUM, Device, Shader, Allocator)
1957 Вызывает VULKANAPINAMESPACE::vkDestroyShaderEXT(Device, Shader, Allocator)
1958 Вызывает FWrapLayer::DestroyShaderEXT(VK_SUCCESS, Device, Shader, Allocator)
```

<a id="sym-1597236"></a>

## VulkanRHI::vkGetShaderBinaryDataEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1961 · function

```
VkResult VulkanRHI::vkGetShaderBinaryDataEXT(VkDevice Device,VkShaderEXT Shader,size_t * DataSize,void * Data)
```

AST · строки 1961–1967

```
1963 Вызывает FWrapLayer::GetShaderBinaryDataEXT(VK_RESULT_MAX_ENUM, Device, Shader, DataSize, Data)
1964 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetShaderBinaryDataEXT(Device, Shader, DataSize, Data);
1965 Вызывает FWrapLayer::GetShaderBinaryDataEXT(Result, Device, Shader, DataSize, Data)
1966 Возвращает Result
```

<a id="sym-1597237"></a>

## VulkanRHI::vkCmdBindShadersEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1969 · function

```
void VulkanRHI::vkCmdBindShadersEXT(VkCommandBuffer CommandBuffer,uint32_t StageCount,const VkShaderStageFlagBits * Stages,const VkShaderEXT * Shaders)
```

AST · строки 1969–1974

```
1971 Вызывает FWrapLayer::CmdBindShadersEXT(VK_RESULT_MAX_ENUM, CommandBuffer, StageCount, Stages, Shaders)
1972 Вызывает VULKANAPINAMESPACE::vkCmdBindShadersEXT(CommandBuffer, StageCount, Stages, Shaders)
1973 Вызывает FWrapLayer::CmdBindShadersEXT(VK_SUCCESS, CommandBuffer, StageCount, Stages, Shaders)
```

<a id="sym-1597238"></a>

## VulkanRHI::vkCmdBindVertexBuffers2EXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1976 · function

```
void VulkanRHI::vkCmdBindVertexBuffers2EXT(VkCommandBuffer CommandBuffer,uint32_t FirstBinding,uint32_t BindingCount,const VkBuffer * Buffers,const VkDeviceSize * Offsets,const VkDeviceSize * Sizes,const VkDeviceSize * Strides)
```

AST · строки 1976–1981

```
1978 Вызывает FWrapLayer::CmdBindVertexBuffers2EXT(VK_RESULT_MAX_ENUM, CommandBuffer, FirstBinding, BindingCount, Buffers, Offsets, Sizes, Strides)
1979 Вызывает VULKANAPINAMESPACE::vkCmdBindVertexBuffers2EXT(CommandBuffer, FirstBinding, BindingCount, Buffers, Offsets, Sizes, Strides)
1980 Вызывает FWrapLayer::CmdBindVertexBuffers2EXT(VK_SUCCESS, CommandBuffer, FirstBinding, BindingCount, Buffers, Offsets, Sizes, Strides)
```

<a id="sym-1597239"></a>

## VulkanRHI::vkCmdSetCullModeEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1983 · function

```
void VulkanRHI::vkCmdSetCullModeEXT(VkCommandBuffer CommandBuffer,VkCullModeFlags CullMode)
```

AST · строки 1983–1988

```
1985 Вызывает FWrapLayer::CmdSetCullModeEXT(VK_RESULT_MAX_ENUM, CommandBuffer, CullMode)
1986 Вызывает VULKANAPINAMESPACE::vkCmdSetCullModeEXT(CommandBuffer, CullMode)
1987 Вызывает FWrapLayer::CmdSetCullModeEXT(VK_SUCCESS, CommandBuffer, CullMode)
```

<a id="sym-1597240"></a>

## VulkanRHI::vkCmdSetColorBlendEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1990 · function

```
void VulkanRHI::vkCmdSetColorBlendEnableEXT(VkCommandBuffer CommandBuffer,uint32_t FirstAttachment,uint32_t AttachmentCount,const VkBool32 * ColorBlendEnables)
```

AST · строки 1990–1995

```
1992 Вызывает FWrapLayer::CmdSetColorBlendEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, FirstAttachment, AttachmentCount, ColorBlendEnables)
1993 Вызывает VULKANAPINAMESPACE::vkCmdSetColorBlendEnableEXT(CommandBuffer, FirstAttachment, AttachmentCount, ColorBlendEnables)
1994 Вызывает FWrapLayer::CmdSetColorBlendEnableEXT(VK_SUCCESS, CommandBuffer, FirstAttachment, AttachmentCount, ColorBlendEnables)
```

<a id="sym-1597241"></a>

## VulkanRHI::vkCmdSetColorBlendEquationEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 1997 · function

```
void VulkanRHI::vkCmdSetColorBlendEquationEXT(VkCommandBuffer CommandBuffer,uint32_t FirstAttachment,uint32_t AttachmentCount,const VkColorBlendEquationEXT * ColorBlendEquations)
```

AST · строки 1997–2002

```
1999 Вызывает FWrapLayer::CmdSetColorBlendEquationEXT(VK_RESULT_MAX_ENUM, CommandBuffer, FirstAttachment, AttachmentCount, ColorBlendEquations)
2000 Вызывает VULKANAPINAMESPACE::vkCmdSetColorBlendEquationEXT(CommandBuffer, FirstAttachment, AttachmentCount, ColorBlendEquations)
2001 Вызывает FWrapLayer::CmdSetColorBlendEquationEXT(VK_SUCCESS, CommandBuffer, FirstAttachment, AttachmentCount, ColorBlendEquations)
```

<a id="sym-1597242"></a>

## VulkanRHI::vkCmdSetColorWriteMaskEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2004 · function

```
void VulkanRHI::vkCmdSetColorWriteMaskEXT(VkCommandBuffer CommandBuffer,uint32_t FirstAttachment,uint32_t AttachmentCount,const VkColorComponentFlags * ColorWriteMasks)
```

AST · строки 2004–2009

```
2006 Вызывает FWrapLayer::CmdSetColorWriteMaskEXT(VK_RESULT_MAX_ENUM, CommandBuffer, FirstAttachment, AttachmentCount, ColorWriteMasks)
2007 Вызывает VULKANAPINAMESPACE::vkCmdSetColorWriteMaskEXT(CommandBuffer, FirstAttachment, AttachmentCount, ColorWriteMasks)
2008 Вызывает FWrapLayer::CmdSetColorWriteMaskEXT(VK_SUCCESS, CommandBuffer, FirstAttachment, AttachmentCount, ColorWriteMasks)
```

<a id="sym-1597243"></a>

## VulkanRHI::vkCmdSetFrontFaceEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2011 · function

```
void VulkanRHI::vkCmdSetFrontFaceEXT(VkCommandBuffer CommandBuffer,VkFrontFace FrontFace)
```

AST · строки 2011–2016

```
2013 Вызывает FWrapLayer::CmdSetFrontFaceEXT(VK_RESULT_MAX_ENUM, CommandBuffer, FrontFace)
2014 Вызывает VULKANAPINAMESPACE::vkCmdSetFrontFaceEXT(CommandBuffer, FrontFace)
2015 Вызывает FWrapLayer::CmdSetFrontFaceEXT(VK_SUCCESS, CommandBuffer, FrontFace)
```

<a id="sym-1597244"></a>

## VulkanRHI::vkCmdSetPolygonModeEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2018 · function

```
void VulkanRHI::vkCmdSetPolygonModeEXT(VkCommandBuffer CommandBuffer,VkPolygonMode PolygonMode)
```

AST · строки 2018–2023

```
2020 Вызывает FWrapLayer::CmdSetPolygonModeEXT(VK_RESULT_MAX_ENUM, CommandBuffer, PolygonMode)
2021 Вызывает VULKANAPINAMESPACE::vkCmdSetPolygonModeEXT(CommandBuffer, PolygonMode)
2022 Вызывает FWrapLayer::CmdSetPolygonModeEXT(VK_SUCCESS, CommandBuffer, PolygonMode)
```

<a id="sym-1597245"></a>

## VulkanRHI::vkCmdSetPrimitiveTopologyEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2025 · function

```
void VulkanRHI::vkCmdSetPrimitiveTopologyEXT(VkCommandBuffer CommandBuffer,VkPrimitiveTopology PrimitiveTopology)
```

AST · строки 2025–2030

```
2027 Вызывает FWrapLayer::CmdSetPrimitiveTopologyEXT(VK_RESULT_MAX_ENUM, CommandBuffer, PrimitiveTopology)
2028 Вызывает VULKANAPINAMESPACE::vkCmdSetPrimitiveTopologyEXT(CommandBuffer, PrimitiveTopology)
2029 Вызывает FWrapLayer::CmdSetPrimitiveTopologyEXT(VK_SUCCESS, CommandBuffer, PrimitiveTopology)
```

<a id="sym-1597246"></a>

## VulkanRHI::vkCmdSetRasterizationSamplesEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2032 · function

```
void VulkanRHI::vkCmdSetRasterizationSamplesEXT(VkCommandBuffer CommandBuffer,VkSampleCountFlagBits RasterizationSamples)
```

AST · строки 2032–2037

```
2034 Вызывает FWrapLayer::CmdSetRasterizationSamplesEXT(VK_RESULT_MAX_ENUM, CommandBuffer, RasterizationSamples)
2035 Вызывает VULKANAPINAMESPACE::vkCmdSetRasterizationSamplesEXT(CommandBuffer, RasterizationSamples)
2036 Вызывает FWrapLayer::CmdSetRasterizationSamplesEXT(VK_SUCCESS, CommandBuffer, RasterizationSamples)
```

<a id="sym-1597247"></a>

## VulkanRHI::vkCmdSetScissorWithCountEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2039 · function

```
void VulkanRHI::vkCmdSetScissorWithCountEXT(VkCommandBuffer CommandBuffer,uint32_t ScissorCount,const VkRect2D * Scissors)
```

AST · строки 2039–2044

```
2041 Вызывает FWrapLayer::CmdSetScissorWithCountEXT(VK_RESULT_MAX_ENUM, CommandBuffer, ScissorCount, Scissors)
2042 Вызывает VULKANAPINAMESPACE::vkCmdSetScissorWithCountEXT(CommandBuffer, ScissorCount, Scissors)
2043 Вызывает FWrapLayer::CmdSetScissorWithCountEXT(VK_SUCCESS, CommandBuffer, ScissorCount, Scissors)
```

<a id="sym-1597248"></a>

## VulkanRHI::vkCmdSetStencilOpEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2046 · function

```
void VulkanRHI::vkCmdSetStencilOpEXT(VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,VkStencilOp FailOp,VkStencilOp PassOp,VkStencilOp DepthFailOp,VkCompareOp CompareOp)
```

AST · строки 2046–2051

```
2048 Вызывает FWrapLayer::CmdSetStencilOpEXT(VK_RESULT_MAX_ENUM, CommandBuffer, FaceMask, FailOp, PassOp, DepthFailOp, CompareOp)
2049 Вызывает VULKANAPINAMESPACE::vkCmdSetStencilOpEXT(CommandBuffer, FaceMask, FailOp, PassOp, DepthFailOp, CompareOp)
2050 Вызывает FWrapLayer::CmdSetStencilOpEXT(VK_SUCCESS, CommandBuffer, FaceMask, FailOp, PassOp, DepthFailOp, CompareOp)
```

<a id="sym-1597249"></a>

## VulkanRHI::vkCmdSetStencilTestEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2053 · function

```
void VulkanRHI::vkCmdSetStencilTestEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 StencilTestEnable)
```

AST · строки 2053–2058

```
2055 Вызывает FWrapLayer::CmdSetStencilTestEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, StencilTestEnable)
2056 Вызывает VULKANAPINAMESPACE::vkCmdSetStencilTestEnableEXT(CommandBuffer, StencilTestEnable)
2057 Вызывает FWrapLayer::CmdSetStencilTestEnableEXT(VK_SUCCESS, CommandBuffer, StencilTestEnable)
```

<a id="sym-1597250"></a>

## VulkanRHI::vkCmdSetVertexInputEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2060 · function

```
void VulkanRHI::vkCmdSetVertexInputEXT(VkCommandBuffer CommandBuffer,uint32_t VertexBindingDescriptionCount,const VkVertexInputBindingDescription2EXT * VertexBindingDescriptions,uint32_t VertexAttributeDescriptionCount,const VkVertexInputAttributeDescription2EXT * VertexAttributeDescriptions)
```

AST · строки 2060–2065

```
2062 Вызывает FWrapLayer::CmdSetVertexInputEXT(VK_RESULT_MAX_ENUM, CommandBuffer, VertexBindingDescriptionCount, VertexBindingDescriptions, VertexAttributeDescriptionCount, VertexAttributeDescriptions)
2063 Вызывает VULKANAPINAMESPACE::vkCmdSetVertexInputEXT(CommandBuffer, VertexBindingDescriptionCount, VertexBindingDescriptions, VertexAttributeDescriptionCount, VertexAttributeDescriptions)
2064 Вызывает FWrapLayer::CmdSetVertexInputEXT(VK_SUCCESS, CommandBuffer, VertexBindingDescriptionCount, VertexBindingDescriptions, VertexAttributeDescriptionCount, VertexAttributeDescriptions)
```

<a id="sym-1597251"></a>

## VulkanRHI::vkCmdSetViewportWithCountEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2067 · function

```
void VulkanRHI::vkCmdSetViewportWithCountEXT(VkCommandBuffer CommandBuffer,uint32_t ViewportCount,const VkViewport * Viewports)
```

AST · строки 2067–2072

```
2069 Вызывает FWrapLayer::CmdSetViewportWithCountEXT(VK_RESULT_MAX_ENUM, CommandBuffer, ViewportCount, Viewports)
2070 Вызывает VULKANAPINAMESPACE::vkCmdSetViewportWithCountEXT(CommandBuffer, ViewportCount, Viewports)
2071 Вызывает FWrapLayer::CmdSetViewportWithCountEXT(VK_SUCCESS, CommandBuffer, ViewportCount, Viewports)
```

<a id="sym-1597252"></a>

## VulkanRHI::vkCmdSetDepthBiasEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2074 · function

```
void VulkanRHI::vkCmdSetDepthBiasEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 DepthBiasEnable)
```

AST · строки 2074–2079

```
2076 Вызывает FWrapLayer::CmdSetDepthBiasEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, DepthBiasEnable)
2077 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthBiasEnableEXT(CommandBuffer, DepthBiasEnable)
2078 Вызывает FWrapLayer::CmdSetDepthBiasEnableEXT(VK_SUCCESS, CommandBuffer, DepthBiasEnable)
```

<a id="sym-1597253"></a>

## VulkanRHI::vkCmdSetDepthBoundsTestEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2081 · function

```
void VulkanRHI::vkCmdSetDepthBoundsTestEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 DepthBoundsTestEnable)
```

AST · строки 2081–2086

```
2083 Вызывает FWrapLayer::CmdSetDepthBoundsTestEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, DepthBoundsTestEnable)
2084 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthBoundsTestEnableEXT(CommandBuffer, DepthBoundsTestEnable)
2085 Вызывает FWrapLayer::CmdSetDepthBoundsTestEnableEXT(VK_SUCCESS, CommandBuffer, DepthBoundsTestEnable)
```

<a id="sym-1597254"></a>

## VulkanRHI::vkCmdSetDepthClampEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2088 · function

```
void VulkanRHI::vkCmdSetDepthClampEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 DepthClampEnable)
```

AST · строки 2088–2093

```
2090 Вызывает FWrapLayer::CmdSetDepthClampEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, DepthClampEnable)
2091 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthClampEnableEXT(CommandBuffer, DepthClampEnable)
2092 Вызывает FWrapLayer::CmdSetDepthClampEnableEXT(VK_SUCCESS, CommandBuffer, DepthClampEnable)
```

<a id="sym-1597255"></a>

## VulkanRHI::vkCmdSetDepthCompareOpEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2095 · function

```
void VulkanRHI::vkCmdSetDepthCompareOpEXT(VkCommandBuffer CommandBuffer,VkCompareOp DepthCompareOp)
```

AST · строки 2095–2100

```
2097 Вызывает FWrapLayer::CmdSetDepthCompareOpEXT(VK_RESULT_MAX_ENUM, CommandBuffer, DepthCompareOp)
2098 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthCompareOpEXT(CommandBuffer, DepthCompareOp)
2099 Вызывает FWrapLayer::CmdSetDepthCompareOpEXT(VK_SUCCESS, CommandBuffer, DepthCompareOp)
```

<a id="sym-1597256"></a>

## VulkanRHI::vkCmdSetDepthTestEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2102 · function

```
void VulkanRHI::vkCmdSetDepthTestEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 DepthTestEnable)
```

AST · строки 2102–2107

```
2104 Вызывает FWrapLayer::CmdSetDepthTestEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, DepthTestEnable)
2105 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthTestEnableEXT(CommandBuffer, DepthTestEnable)
2106 Вызывает FWrapLayer::CmdSetDepthTestEnableEXT(VK_SUCCESS, CommandBuffer, DepthTestEnable)
```

<a id="sym-1597257"></a>

## VulkanRHI::vkCmdSetDepthWriteEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2109 · function

```
void VulkanRHI::vkCmdSetDepthWriteEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 DepthWriteEnable)
```

AST · строки 2109–2114

```
2111 Вызывает FWrapLayer::CmdSetDepthWriteEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, DepthWriteEnable)
2112 Вызывает VULKANAPINAMESPACE::vkCmdSetDepthWriteEnableEXT(CommandBuffer, DepthWriteEnable)
2113 Вызывает FWrapLayer::CmdSetDepthWriteEnableEXT(VK_SUCCESS, CommandBuffer, DepthWriteEnable)
```

<a id="sym-1597258"></a>

## VulkanRHI::vkCmdSetRasterizerDiscardEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2116 · function

```
void VulkanRHI::vkCmdSetRasterizerDiscardEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 RasterizerDiscardEnable)
```

AST · строки 2116–2121

```
2118 Вызывает FWrapLayer::CmdSetRasterizerDiscardEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, RasterizerDiscardEnable)
2119 Вызывает VULKANAPINAMESPACE::vkCmdSetRasterizerDiscardEnableEXT(CommandBuffer, RasterizerDiscardEnable)
2120 Вызывает FWrapLayer::CmdSetRasterizerDiscardEnableEXT(VK_SUCCESS, CommandBuffer, RasterizerDiscardEnable)
```

<a id="sym-1597259"></a>

## VulkanRHI::vkCmdSetPrimitiveRestartEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2123 · function

```
void VulkanRHI::vkCmdSetPrimitiveRestartEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 PrimitiveRestartEnable)
```

AST · строки 2123–2128

```
2125 Вызывает FWrapLayer::CmdSetPrimitiveRestartEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, PrimitiveRestartEnable)
2126 Вызывает VULKANAPINAMESPACE::vkCmdSetPrimitiveRestartEnableEXT(CommandBuffer, PrimitiveRestartEnable)
2127 Вызывает FWrapLayer::CmdSetPrimitiveRestartEnableEXT(VK_SUCCESS, CommandBuffer, PrimitiveRestartEnable)
```

<a id="sym-1597260"></a>

## VulkanRHI::vkCmdSetLogicOpEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2130 · function

```
void VulkanRHI::vkCmdSetLogicOpEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 LogicOpEnable)
```

AST · строки 2130–2135

```
2132 Вызывает FWrapLayer::CmdSetLogicOpEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, LogicOpEnable)
2133 Вызывает VULKANAPINAMESPACE::vkCmdSetLogicOpEnableEXT(CommandBuffer, LogicOpEnable)
2134 Вызывает FWrapLayer::CmdSetLogicOpEnableEXT(VK_SUCCESS, CommandBuffer, LogicOpEnable)
```

<a id="sym-1597261"></a>

## VulkanRHI::vkCmdSetAlphaToCoverageEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2137 · function

```
void VulkanRHI::vkCmdSetAlphaToCoverageEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 AlphaToCoverageEnable)
```

AST · строки 2137–2142

```
2139 Вызывает FWrapLayer::CmdSetAlphaToCoverageEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, AlphaToCoverageEnable)
2140 Вызывает VULKANAPINAMESPACE::vkCmdSetAlphaToCoverageEnableEXT(CommandBuffer, AlphaToCoverageEnable)
2141 Вызывает FWrapLayer::CmdSetAlphaToCoverageEnableEXT(VK_SUCCESS, CommandBuffer, AlphaToCoverageEnable)
```

<a id="sym-1597262"></a>

## VulkanRHI::vkCmdSetAlphaToOneEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2144 · function

```
void VulkanRHI::vkCmdSetAlphaToOneEnableEXT(VkCommandBuffer CommandBuffer,VkBool32 AlphaToOneEnable)
```

AST · строки 2144–2149

```
2146 Вызывает FWrapLayer::CmdSetAlphaToOneEnableEXT(VK_RESULT_MAX_ENUM, CommandBuffer, AlphaToOneEnable)
2147 Вызывает VULKANAPINAMESPACE::vkCmdSetAlphaToOneEnableEXT(CommandBuffer, AlphaToOneEnable)
2148 Вызывает FWrapLayer::CmdSetAlphaToOneEnableEXT(VK_SUCCESS, CommandBuffer, AlphaToOneEnable)
```

<a id="sym-1597263"></a>

## VulkanRHI::vkCmdSetSampleMaskEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2151 · function

```
void VulkanRHI::vkCmdSetSampleMaskEXT(VkCommandBuffer CommandBuffer,VkSampleCountFlagBits Samples,const VkSampleMask * SampleMask)
```

AST · строки 2151–2156

```
2153 Вызывает FWrapLayer::CmdSetSampleMaskEXT(VK_RESULT_MAX_ENUM, CommandBuffer, Samples, SampleMask)
2154 Вызывает VULKANAPINAMESPACE::vkCmdSetSampleMaskEXT(CommandBuffer, Samples, SampleMask)
2155 Вызывает FWrapLayer::CmdSetSampleMaskEXT(VK_SUCCESS, CommandBuffer, Samples, SampleMask)
```

<a id="sym-1597264"></a>

## VulkanRHI::vkCmdSetFragmentShadingRateKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2158 · function

```
void VulkanRHI::vkCmdSetFragmentShadingRateKHR(VkCommandBuffer CommandBuffer,const VkExtent2D * FragmentSize,const VkFragmentShadingRateCombinerOpKHR combinerOps[2])
```

AST · строки 2158–2163

```
2160 Вызывает FWrapLayer::CmdSetFragmentShadingRateKHR(VK_RESULT_MAX_ENUM, CommandBuffer, FragmentSize, combinerOps)
2161 Вызывает VULKANAPINAMESPACE::vkCmdSetFragmentShadingRateKHR(CommandBuffer, FragmentSize, combinerOps)
2162 Вызывает FWrapLayer::CmdSetFragmentShadingRateKHR(VK_SUCCESS, CommandBuffer, FragmentSize, combinerOps)
```

<a id="sym-1597265"></a>

## VulkanRHI::vkCmdExecuteGeneratedCommandsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2165 · function

```
void VulkanRHI::vkCmdExecuteGeneratedCommandsEXT(VkCommandBuffer CommandBuffer,VkBool32 IsPreprocessed,const VkGeneratedCommandsInfoEXT * GeneratedCommandsInfo)
```

AST · строки 2165–2170

```
2167 Вызывает FWrapLayer::CmdExecuteGeneratedCommandsEXT(VK_RESULT_MAX_ENUM, CommandBuffer, IsPreprocessed, GeneratedCommandsInfo)
2168 Вызывает VULKANAPINAMESPACE::vkCmdExecuteGeneratedCommandsEXT(CommandBuffer, IsPreprocessed, GeneratedCommandsInfo)
2169 Вызывает FWrapLayer::CmdExecuteGeneratedCommandsEXT(VK_SUCCESS, CommandBuffer, IsPreprocessed, GeneratedCommandsInfo)
```

<a id="sym-1597266"></a>

## VulkanRHI::vkCmdPreprocessGeneratedCommandsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2172 · function

```
void VulkanRHI::vkCmdPreprocessGeneratedCommandsEXT(VkCommandBuffer CommandBuffer,const VkGeneratedCommandsInfoEXT * GeneratedCommandsInfo,VkCommandBuffer StateCommandBuffer)
```

AST · строки 2172–2177

```
2174 Вызывает FWrapLayer::CmdPreprocessGeneratedCommandsEXT(VK_RESULT_MAX_ENUM, CommandBuffer, GeneratedCommandsInfo, StateCommandBuffer)
2175 Вызывает VULKANAPINAMESPACE::vkCmdPreprocessGeneratedCommandsEXT(CommandBuffer, GeneratedCommandsInfo, StateCommandBuffer)
2176 Вызывает FWrapLayer::CmdPreprocessGeneratedCommandsEXT(VK_SUCCESS, CommandBuffer, GeneratedCommandsInfo, StateCommandBuffer)
```

<a id="sym-1597267"></a>

## VulkanRHI::vkCreateIndirectCommandsLayoutEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2179 · function

```
VkResult VulkanRHI::vkCreateIndirectCommandsLayoutEXT(VkDevice Device,const VkIndirectCommandsLayoutCreateInfoEXT * CreateInfo,const VkAllocationCallbacks * Allocator,VkIndirectCommandsLayoutEXT * IndirectCommandsLayout)
```

AST · строки 2179–2185

```
2181 Вызывает FWrapLayer::CreateIndirectCommandsLayoutEXT(VK_RESULT_MAX_ENUM, Device, CreateInfo, Allocator, IndirectCommandsLayout)
2182 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateIndirectCommandsLayoutEXT(Device, CreateInfo, Allocator, IndirectCommandsLayout);
2183 Вызывает FWrapLayer::CreateIndirectCommandsLayoutEXT(VK_SUCCESS, Device, CreateInfo, Allocator, IndirectCommandsLayout)
2184 Возвращает Result
```

<a id="sym-1597268"></a>

## VulkanRHI::vkCreateIndirectExecutionSetEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2187 · function

```
VkResult VulkanRHI::vkCreateIndirectExecutionSetEXT(VkDevice Device,const VkIndirectExecutionSetCreateInfoEXT * CreateInfo,const VkAllocationCallbacks * Allocator,VkIndirectExecutionSetEXT * IndirectExecutionSet)
```

AST · строки 2187–2193

```
2189 Вызывает FWrapLayer::CreateIndirectExecutionSetEXT(VK_RESULT_MAX_ENUM, Device, CreateInfo, Allocator, IndirectExecutionSet)
2190 Объявляет — VkResult Result = VULKANAPINAMESPACE::vkCreateIndirectExecutionSetEXT(Device, CreateInfo, Allocator, IndirectExecutionSet);
2191 Вызывает FWrapLayer::CreateIndirectExecutionSetEXT(VK_SUCCESS, Device, CreateInfo, Allocator, IndirectExecutionSet)
2192 Возвращает Result
```

<a id="sym-1597269"></a>

## VulkanRHI::vkDestroyIndirectCommandsLayoutEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2195 · function

```
void VulkanRHI::vkDestroyIndirectCommandsLayoutEXT(VkDevice Device,VkIndirectCommandsLayoutEXT IndirectCommandsLayout,const VkAllocationCallbacks * Allocator)
```

AST · строки 2195–2200

```
2197 Вызывает FWrapLayer::DestroyIndirectCommandsLayoutEXT(VK_RESULT_MAX_ENUM, Device, IndirectCommandsLayout, Allocator)
2198 Вызывает VULKANAPINAMESPACE::vkDestroyIndirectCommandsLayoutEXT(Device, IndirectCommandsLayout, Allocator)
2199 Вызывает FWrapLayer::DestroyIndirectCommandsLayoutEXT(VK_SUCCESS, Device, IndirectCommandsLayout, Allocator)
```

<a id="sym-1597270"></a>

## VulkanRHI::vkDestroyIndirectExecutionSetEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2202 · function

```
void VulkanRHI::vkDestroyIndirectExecutionSetEXT(VkDevice Device,VkIndirectExecutionSetEXT IndirectExecutionSet,const VkAllocationCallbacks * Allocator)
```

AST · строки 2202–2207

```
2204 Вызывает FWrapLayer::DestroyIndirectExecutionSetEXT(VK_RESULT_MAX_ENUM, Device, IndirectExecutionSet, Allocator)
2205 Вызывает VULKANAPINAMESPACE::vkDestroyIndirectExecutionSetEXT(Device, IndirectExecutionSet, Allocator)
2206 Вызывает FWrapLayer::DestroyIndirectExecutionSetEXT(VK_SUCCESS, Device, IndirectExecutionSet, Allocator)
```

<a id="sym-1597271"></a>

## VulkanRHI::vkGetGeneratedCommandsMemoryRequirementsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2209 · function

```
void VulkanRHI::vkGetGeneratedCommandsMemoryRequirementsEXT(VkDevice Device,const VkGeneratedCommandsMemoryRequirementsInfoEXT * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 2209–2214

```
2211 Вызывает FWrapLayer::GetGeneratedCommandsMemoryRequirementsEXT(VK_RESULT_MAX_ENUM, Device, Info, MemoryRequirements)
2212 Вызывает VULKANAPINAMESPACE::vkGetGeneratedCommandsMemoryRequirementsEXT(Device, Info, MemoryRequirements)
2213 Вызывает FWrapLayer::GetGeneratedCommandsMemoryRequirementsEXT(VK_SUCCESS, Device, Info, MemoryRequirements)
```

<a id="sym-1597272"></a>

## VulkanRHI::vkUpdateIndirectExecutionSetPipelineEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2216 · function

```
void VulkanRHI::vkUpdateIndirectExecutionSetPipelineEXT(VkDevice Device,VkIndirectExecutionSetEXT IndirectExecutionSet,uint32_t ExecutionSetWriteCount,const VkWriteIndirectExecutionSetPipelineEXT * ExecutionSetWrites)
```

AST · строки 2216–2221

```
2218 Вызывает FWrapLayer::UpdateIndirectExecutionSetPipelineEXT(VK_RESULT_MAX_ENUM, Device, IndirectExecutionSet, ExecutionSetWriteCount, ExecutionSetWrites)
2219 Вызывает VULKANAPINAMESPACE::vkUpdateIndirectExecutionSetPipelineEXT(Device, IndirectExecutionSet, ExecutionSetWriteCount, ExecutionSetWrites)
2220 Вызывает FWrapLayer::UpdateIndirectExecutionSetPipelineEXT(VK_SUCCESS, Device, IndirectExecutionSet, ExecutionSetWriteCount, ExecutionSetWrites)
```

<a id="sym-1597273"></a>

## VulkanRHI::vkUpdateIndirectExecutionSetShaderEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2223 · function

```
void VulkanRHI::vkUpdateIndirectExecutionSetShaderEXT(VkDevice Device,VkIndirectExecutionSetEXT IndirectExecutionSet,uint32_t ExecutionSetWriteCount,const VkWriteIndirectExecutionSetShaderEXT * ExecutionSetWrites)
```

AST · строки 2223–2228

```
2225 Вызывает FWrapLayer::UpdateIndirectExecutionSetShaderEXT(VK_RESULT_MAX_ENUM, Device, IndirectExecutionSet, ExecutionSetWriteCount, ExecutionSetWrites)
2226 Вызывает VULKANAPINAMESPACE::vkUpdateIndirectExecutionSetShaderEXT(Device, IndirectExecutionSet, ExecutionSetWriteCount, ExecutionSetWrites)
2227 Вызывает FWrapLayer::UpdateIndirectExecutionSetShaderEXT(VK_SUCCESS, Device, IndirectExecutionSet, ExecutionSetWriteCount, ExecutionSetWrites)
```

<a id="sym-1597274"></a>

## VulkanRHI::vkCopyMemoryToImageEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2231 · function

```
VkResult VulkanRHI::vkCopyMemoryToImageEXT(VkDevice Device,const VkCopyMemoryToImageInfo * CopyMemoryToImageInfo)
```

AST · строки 2231–2237

```
2233 Вызывает FWrapLayer::CopyMemoryToImageEXT(VK_RESULT_MAX_ENUM, Device, CopyMemoryToImageInfo)
2234 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkCopyMemoryToImageEXT(Device, CopyMemoryToImageInfo);
2235 Вызывает FWrapLayer::CopyMemoryToImageEXT(Result, Device, CopyMemoryToImageInfo)
2236 Возвращает Result
```

<a id="sym-1597275"></a>

## VulkanRHI::vkTransitionImageLayoutEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2239 · function

```
VkResult VulkanRHI::vkTransitionImageLayoutEXT(VkDevice Device,uint32_t TransitionCount,const VkHostImageLayoutTransitionInfo * Transitions)
```

AST · строки 2239–2245

```
2241 Вызывает FWrapLayer::TransitionImageLayoutEXT(VK_RESULT_MAX_ENUM, Device, TransitionCount, Transitions)
2242 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkTransitionImageLayoutEXT(Device, TransitionCount, Transitions);
2243 Вызывает FWrapLayer::TransitionImageLayoutEXT(Result, Device, TransitionCount, Transitions)
2244 Возвращает Result
```

<a id="sym-1597276"></a>

## VulkanRHI::vkGetPastPresentationTimingEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2247 · function

```
VkResult VulkanRHI::vkGetPastPresentationTimingEXT(VkDevice Device,const VkPastPresentationTimingInfoEXT * PastPresentationTimingInfo,VkPastPresentationTimingPropertiesEXT * PastPresentationTimingProperties)
```

AST · строки 2247–2253

```
2249 Вызывает FWrapLayer::GetPastPresentationTimingEXT(VK_RESULT_MAX_ENUM, Device, PastPresentationTimingInfo, PastPresentationTimingProperties)
2250 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetPastPresentationTimingEXT(Device, PastPresentationTimingInfo, PastPresentationTimingProperties);
2251 Вызывает FWrapLayer::GetPastPresentationTimingEXT(Result, Device, PastPresentationTimingInfo, PastPresentationTimingProperties)
2252 Возвращает Result
```

<a id="sym-1597277"></a>

## VulkanRHI::vkGetSwapchainTimeDomainPropertiesEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2255 · function

```
VkResult VulkanRHI::vkGetSwapchainTimeDomainPropertiesEXT(VkDevice Device,VkSwapchainKHR Swapchain,VkSwapchainTimeDomainPropertiesEXT * SwapchainTimeDomainProperties,uint64_t * TimeDomainsCounter)
```

AST · строки 2255–2261

```
2257 Вызывает FWrapLayer::GetSwapchainTimeDomainPropertiesEXT(VK_RESULT_MAX_ENUM, Device, Swapchain, SwapchainTimeDomainProperties, TimeDomainsCounter)
2258 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetSwapchainTimeDomainPropertiesEXT(Device, Swapchain, SwapchainTimeDomainProperties, TimeDomainsCounter);
2259 Вызывает FWrapLayer::GetSwapchainTimeDomainPropertiesEXT(Result, Device, Swapchain, SwapchainTimeDomainProperties, TimeDomainsCounter)
2260 Возвращает Result
```

<a id="sym-1597278"></a>

## VulkanRHI::vkGetSwapchainTimingPropertiesEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2263 · function

```
VkResult VulkanRHI::vkGetSwapchainTimingPropertiesEXT(VkDevice Device,VkSwapchainKHR Swapchain,VkSwapchainTimingPropertiesEXT * SwapchainTimingProperties,uint64_t * SwapchainTimingPropertiesCounter)
```

AST · строки 2263–2269

```
2265 Вызывает FWrapLayer::GetSwapchainTimingPropertiesEXT(VK_RESULT_MAX_ENUM, Device, Swapchain, SwapchainTimingProperties, SwapchainTimingPropertiesCounter)
2266 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkGetSwapchainTimingPropertiesEXT(Device, Swapchain, SwapchainTimingProperties, SwapchainTimingPropertiesCounter);
2267 Вызывает FWrapLayer::GetSwapchainTimingPropertiesEXT(Result, Device, Swapchain, SwapchainTimingProperties, SwapchainTimingPropertiesCounter)
2268 Возвращает Result
```

<a id="sym-1597279"></a>

## VulkanRHI::vkSetSwapchainPresentTimingQueueSizeEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2271 · function

```
VkResult VulkanRHI::vkSetSwapchainPresentTimingQueueSizeEXT(VkDevice Device,VkSwapchainKHR Swapchain,uint32_t Size)
```

AST · строки 2271–2277

```
2273 Вызывает FWrapLayer::SetSwapchainPresentTimingQueueSizeEXT(VK_RESULT_MAX_ENUM, Device, Swapchain, Size)
2274 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkSetSwapchainPresentTimingQueueSizeEXT(Device, Swapchain, Size);
2275 Вызывает FWrapLayer::SetSwapchainPresentTimingQueueSizeEXT(Result, Device, Swapchain, Size)
2276 Возвращает Result
```

<a id="sym-1597280"></a>

## VulkanRHI::vkCmdBindResourceHeapEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2279 · function

```
void VulkanRHI::vkCmdBindResourceHeapEXT(VkCommandBuffer CommandBuffer,const VkBindHeapInfoEXT * BindInfo)
```

AST · строки 2279–2284

```
2281 Вызывает FWrapLayer::CmdBindResourceHeapEXT(VK_RESULT_MAX_ENUM, CommandBuffer, BindInfo)
2282 Вызывает VULKANAPINAMESPACE::vkCmdBindResourceHeapEXT(CommandBuffer, BindInfo)
2283 Вызывает FWrapLayer::CmdBindResourceHeapEXT(VK_SUCCESS, CommandBuffer, BindInfo)
```

<a id="sym-1597281"></a>

## VulkanRHI::vkCmdBindSamplerHeapEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2286 · function

```
void VulkanRHI::vkCmdBindSamplerHeapEXT(VkCommandBuffer CommandBuffer,const VkBindHeapInfoEXT * BindInfo)
```

AST · строки 2286–2291

```
2288 Вызывает FWrapLayer::CmdBindSamplerHeapEXT(VK_RESULT_MAX_ENUM, CommandBuffer, BindInfo)
2289 Вызывает VULKANAPINAMESPACE::vkCmdBindSamplerHeapEXT(CommandBuffer, BindInfo)
2290 Вызывает FWrapLayer::CmdBindSamplerHeapEXT(VK_SUCCESS, CommandBuffer, BindInfo)
```

<a id="sym-1597282"></a>

## VulkanRHI::vkCmdPushDataEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2293 · function

```
void VulkanRHI::vkCmdPushDataEXT(VkCommandBuffer CommandBuffer,const VkPushDataInfoEXT * PushDataInfo)
```

AST · строки 2293–2298

```
2295 Вызывает FWrapLayer::CmdPushDataEXT(VK_RESULT_MAX_ENUM, CommandBuffer, PushDataInfo)
2296 Вызывает VULKANAPINAMESPACE::vkCmdPushDataEXT(CommandBuffer, PushDataInfo)
2297 Вызывает FWrapLayer::CmdPushDataEXT(VK_SUCCESS, CommandBuffer, PushDataInfo)
```

<a id="sym-1597283"></a>

## VulkanRHI::vkGetPhysicalDeviceDescriptorSizeEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2300 · function

```
VkDeviceSize VulkanRHI::vkGetPhysicalDeviceDescriptorSizeEXT(VkPhysicalDevice PhysicalDevice,VkDescriptorType DescriptorType)
```

AST · строки 2300–2306

```
2302 Вызывает FWrapLayer::GetPhysicalDeviceDescriptorSizeEXT(0, PhysicalDevice, DescriptorType)
2303 Объявляет — const VkDeviceSize OutSize = VULKANAPINAMESPACE::vkGetPhysicalDeviceDescriptorSizeEXT(PhysicalDevice, DescriptorType);
2304 Вызывает FWrapLayer::GetPhysicalDeviceDescriptorSizeEXT(OutSize, PhysicalDevice, DescriptorType)
2305 Возвращает OutSize
```

<a id="sym-1597284"></a>

## VulkanRHI::vkWriteResourceDescriptorsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2308 · function

```
VkResult VulkanRHI::vkWriteResourceDescriptorsEXT(VkDevice Device,uint32_t ResourceCount,const VkResourceDescriptorInfoEXT * Resources,const VkHostAddressRangeEXT * Descriptors)
```

AST · строки 2308–2314

```
2310 Вызывает FWrapLayer::WriteResourceDescriptorsEXT(VK_RESULT_MAX_ENUM, Device, ResourceCount, Resources, Descriptors)
2311 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkWriteResourceDescriptorsEXT(Device, ResourceCount, Resources, Descriptors);
2312 Вызывает FWrapLayer::WriteResourceDescriptorsEXT(Result, Device, ResourceCount, Resources, Descriptors)
2313 Возвращает Result
```

<a id="sym-1597285"></a>

## VulkanRHI::vkWriteSamplerDescriptorsEXT

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2316 · function

```
VkResult VulkanRHI::vkWriteSamplerDescriptorsEXT(VkDevice Device,uint32_t SamplerCount,const VkSamplerCreateInfo * Samplers,const VkHostAddressRangeEXT * Descriptors)
```

AST · строки 2316–2322

```
2318 Вызывает FWrapLayer::WriteSamplerDescriptorsEXT(VK_RESULT_MAX_ENUM, Device, SamplerCount, Samplers, Descriptors)
2319 Объявляет — const VkResult Result = VULKANAPINAMESPACE::vkWriteSamplerDescriptorsEXT(Device, SamplerCount, Samplers, Descriptors);
2320 Вызывает FWrapLayer::WriteSamplerDescriptorsEXT(Result, Device, SamplerCount, Samplers, Descriptors)
2321 Возвращает Result
```

<a id="sym-1597286"></a>

## VulkanRHI::vkCmdSetRenderingAttachmentLocationsKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2324 · function

```
void VulkanRHI::vkCmdSetRenderingAttachmentLocationsKHR(VkCommandBuffer CommandBuffer,const VkRenderingAttachmentLocationInfo * LocationInfo)
```

AST · строки 2324–2329

```
2326 Вызывает FWrapLayer::CmdSetRenderingAttachmentLocationsKHR(VK_RESULT_MAX_ENUM, CommandBuffer, LocationInfo)
2327 Вызывает VULKANAPINAMESPACE::vkCmdSetRenderingAttachmentLocationsKHR(CommandBuffer, LocationInfo)
2328 Вызывает FWrapLayer::CmdSetRenderingAttachmentLocationsKHR(VK_SUCCESS, CommandBuffer, LocationInfo)
```

<a id="sym-1597287"></a>

## VulkanRHI::vkCmdSetRenderingInputAttachmentIndicesKHR

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2331 · function

```
void VulkanRHI::vkCmdSetRenderingInputAttachmentIndicesKHR(VkCommandBuffer CommandBuffer,const VkRenderingInputAttachmentIndexInfo * InputAttachmentIndexInfo)
```

AST · строки 2331–2336

```
2333 Вызывает FWrapLayer::CmdSetRenderingInputAttachmentIndicesKHR(VK_RESULT_MAX_ENUM, CommandBuffer, InputAttachmentIndexInfo)
2334 Вызывает VULKANAPINAMESPACE::vkCmdSetRenderingInputAttachmentIndicesKHR(CommandBuffer, InputAttachmentIndexInfo)
2335 Вызывает FWrapLayer::CmdSetRenderingInputAttachmentIndicesKHR(VK_SUCCESS, CommandBuffer, InputAttachmentIndexInfo)
```

<a id="sym-1597288"></a>

## VulkanRHI::vkGetDescriptorSetLayoutSupport

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2338 · function

```
void VulkanRHI::vkGetDescriptorSetLayoutSupport(VkDevice Device,const VkDescriptorSetLayoutCreateInfo * CreateInfo,VkDescriptorSetLayoutSupport * OutSupport)
```

AST · строки 2338–2343

```
2340 Вызывает FWrapLayer::GetDescriptorSetLayoutSupport(VK_RESULT_MAX_ENUM, Device, CreateInfo, OutSupport)
2341 Вызывает VULKANAPINAMESPACE::vkGetDescriptorSetLayoutSupport(Device, CreateInfo, OutSupport)
2342 Вызывает FWrapLayer::GetDescriptorSetLayoutSupport(VK_SUCCESS, Device, CreateInfo, OutSupport)
```

<a id="sym-1597289"></a>

## VulkanRHI::BindDebugLabelName

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2347 · prototype

```
void VulkanRHI::BindDebugLabelName(VkImage Image,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597836)

<a id="sym-1597290"></a>

## VulkanRHI::DumpLayerPushMarker

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2351 · prototype

```
void VulkanRHI::DumpLayerPushMarker(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597838)

<a id="sym-1597291"></a>

## VulkanRHI::DumpLayerPopMarker

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2352 · prototype

```
void VulkanRHI::DumpLayerPopMarker()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597839)

<a id="sym-1597292"></a>

## VulkanRHI::PrintfBegin

Source/Runtime/VulkanRHI/Private/VulkanCommandWrappers.h, строка 2353 · prototype

```
void VulkanRHI::PrintfBegin(const FString & String)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597542)

<a id="sym-1597293"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 24 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndirectCommand,vertexCount),"Wrong offset of FRHIDrawIndirectParameters::VertexCountPerInstance.") STRUCT_OFFSET(FRHIDrawIndirectParameters,VertexCountPerInstance)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597294"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 25 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndirectCommand,instanceCount),"Wrong offset of FRHIDrawIndirectParameters::InstanceCount.") STRUCT_OFFSET(FRHIDrawIndirectParameters,InstanceCount)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597295"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 26 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndirectCommand,firstVertex),"Wrong offset of FRHIDrawIndirectParameters::StartVertexLocation.") STRUCT_OFFSET(FRHIDrawIndirectParameters,StartVertexLocation)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597296"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 27 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndirectCommand,firstInstance),"Wrong offset of FRHIDrawIndirectParameters::StartInstanceLocation.") STRUCT_OFFSET(FRHIDrawIndirectParameters,StartInstanceLocation)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597297"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 30 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndexedIndirectCommand,indexCount),"Wrong offset of FRHIDrawIndexedIndirectParameters::IndexCountPerInstance.") STRUCT_OFFSET(FRHIDrawIndexedIndirectParameters,IndexCountPerInstance)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597298"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 31 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndexedIndirectCommand,instanceCount),"Wrong offset of FRHIDrawIndexedIndirectParameters::InstanceCount.") STRUCT_OFFSET(FRHIDrawIndexedIndirectParameters,InstanceCount)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597299"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 32 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndexedIndirectCommand,firstIndex),"Wrong offset of FRHIDrawIndexedIndirectParameters::StartIndexLocation.") STRUCT_OFFSET(FRHIDrawIndexedIndirectParameters,StartIndexLocation)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597300"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 33 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndexedIndirectCommand,vertexOffset),"Wrong offset of FRHIDrawIndexedIndirectParameters::BaseVertexLocation.") STRUCT_OFFSET(FRHIDrawIndexedIndirectParameters,BaseVertexLocation)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597301"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 34 · prototype

```
static_assert (==STRUCT_OFFSET (VkDrawIndexedIndirectCommand,firstInstance),"Wrong offset of FRHIDrawIndexedIndirectParameters::StartInstanceLocation.") STRUCT_OFFSET(FRHIDrawIndexedIndirectParameters,StartInstanceLocation)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597302"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 37 · prototype

```
static_assert (==STRUCT_OFFSET (VkDispatchIndirectCommand,x),"FRHIDispatchIndirectParameters X dimension is wrong.") STRUCT_OFFSET(FRHIDispatchIndirectParameters,ThreadGroupCountX)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597303"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 38 · prototype

```
static_assert (==STRUCT_OFFSET (VkDispatchIndirectCommand,y),"FRHIDispatchIndirectParameters Y dimension is wrong.") STRUCT_OFFSET(FRHIDispatchIndirectParameters,ThreadGroupCountY)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597304"></a>

## STRUCT_OFFSET

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 39 · prototype

```
static_assert (==STRUCT_OFFSET (VkDispatchIndirectCommand,z),"FRHIDispatchIndirectParameters Z dimension is wrong.") STRUCT_OFFSET(FRHIDispatchIndirectParameters,ThreadGroupCountZ)
```

[Одноимённые определения макроса](macros.md#macro-1847)

<a id="sym-1597305"></a>

## RHIShaderFromVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 41 · function

```
const FRHIShader * RHIShaderFromVulkanShader(const FVulkanShader * InShader,EShaderFrequency InFrequency)
```

AST · строки 41–66

```
43 Выбор ветви — switch (InFrequency)
45   Ветка SF_Vertex
46     Возвращает static_cast<const FVulkanVertexShader*>(InShader)
47   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
48     Ветка SF_Mesh
49       Возвращает static_cast<const FVulkanMeshShader*>(InShader)
50     Ветка SF_Amplification
51       Возвращает static_cast<const FVulkanTaskShader*>(InShader)
53   Ветка SF_Pixel
54     Возвращает static_cast<const FVulkanPixelShader*>(InShader)
55   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
56     Ветка SF_Geometry
57       Возвращает static_cast<const FVulkanGeometryShader*>(InShader)
59   Ветка SF_Compute
60     Возвращает static_cast<const FVulkanComputeShader*>(InShader)
62   Ветка default
63     Вызывает checkf(0, TEXT("Undefined FRHIShader Frequency %d!"), (int32)InFrequency)
64     Возвращает nullptr
```

<a id="sym-1597306"></a>

## GetAndVerifyShaderStage

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 68 · function

```
ShaderStage::EStage GetAndVerifyShaderStage(FRHIGraphicsShader * ShaderRHI,FVulkanPendingGfxState * PendingGfxState)
```

Границы Ctags · строки 68–101

```
70 Выбор ветви — switch (ShaderRHI->GetFrequency())
72   Ветка SF_Vertex
73     Вызывает check(PendingGfxState->GetCurrentShaderKey(ShaderStage::Vertex) == GetShaderKey<FVulkanVertexShader>(ShaderRHI))
74     Возвращает ShaderStage::Vertex
75   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
76     Ветка SF_Mesh
77       Вызывает check(PendingGfxState->GetCurrentShaderKey(ShaderStage::Mesh) == GetShaderKey<FVulkanMeshShader>(ShaderRHI))
78       Возвращает ShaderStage::Mesh
79     Ветка SF_Amplification
80       Вызывает check(PendingGfxState->GetCurrentShaderKey(ShaderStage::Task) == GetShaderKey<FVulkanTaskShader>(ShaderRHI))
81       Возвращает ShaderStage::Task
83   Ветка SF_Geometry
84   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
85     Вызывает check(PendingGfxState->GetCurrentShaderKey(ShaderStage::Geometry) == GetShaderKey<FVulkanGeometryShader>(ShaderRHI))
86     Возвращает ShaderStage::Geometry
87     Ветка препроцессора — #else
88       Вызывает checkf(0, TEXT("Geometry shaders not supported on this platform!"))
89       Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Geometry shaders not supported on this platform!")
90       Выходит из ближайшего цикла или switch — break;
92   Ветка SF_Pixel
93     Вызывает check(PendingGfxState->GetCurrentShaderKey(ShaderStage::Pixel) == GetShaderKey<FVulkanPixelShader>(ShaderRHI))
94     Возвращает ShaderStage::Pixel
95   Ветка default
96     Вызывает checkf(0, TEXT("Undefined FRHIShader Frequency %d!"), (int32)ShaderRHI->GetFrequency())
97     Выходит из ближайшего цикла или switch — break;
100 Возвращает ShaderStage::Invalid
```

<a id="sym-1597307"></a>

## GetAndVerifyShaderStageAndVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 103 · function

```
ShaderStage::EStage GetAndVerifyShaderStageAndVulkanShader(FRHIGraphicsShader * ShaderRHI,FVulkanPendingGfxState * PendingGfxState,FVulkanShader * & OutShader)
```

Границы Ctags · строки 103–140

```
105 Выбор ветви — switch (ShaderRHI->GetFrequency())
107   Ветка SF_Vertex
109     Записывает в OutShader значение static_cast<FVulkanVertexShader*>(static_cast<FRHIVertexShader*>(ShaderRHI))
110     Возвращает ShaderStage::Vertex
111   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
112     Ветка SF_Mesh
113       Записывает в OutShader значение static_cast<FVulkanMeshShader*>(static_cast<FRHIMeshShader*>(ShaderRHI))
114       Возвращает ShaderStage::Mesh
115     Ветка SF_Amplification
116       Записывает в OutShader значение static_cast<FVulkanTaskShader*>(static_cast<FVulkanTaskShader*>(ShaderRHI))
117       Возвращает ShaderStage::Task
119   Ветка SF_Geometry
120   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
122     Записывает в OutShader значение static_cast<FVulkanGeometryShader*>(static_cast<FRHIGeometryShader*>(ShaderRHI))
123     Возвращает ShaderStage::Geometry
124     Ветка препроцессора — #else
125       Вызывает checkf(0, TEXT("Geometry shaders not supported on this platform!"))
126       Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Geometry shaders not supported on this platform!")
127       Выходит из ближайшего цикла или switch — break;
129   Ветка SF_Pixel
131     Записывает в OutShader значение static_cast<FVulkanPixelShader*>(static_cast<FRHIPixelShader*>(ShaderRHI))
132     Возвращает ShaderStage::Pixel
133   Ветка default
134     Вызывает checkf(0, TEXT("Undefined FRHIShader Frequency %d!"), (int32)ShaderRHI->GetFrequency())
135     Выходит из ближайшего цикла или switch — break;
138 Записывает в OutShader значение nullptr
139 Возвращает ShaderStage::Invalid
```

<a id="sym-1597308"></a>

## FVulkanCommandListContext::RHISetStreamSource

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 142 · function

```
void FVulkanCommandListContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBufferRHI,uint32 Offset)
```

AST · строки 142–149

```
144 Объявляет — FVulkanBuffer* VertexBuffer = ResourceCast(VertexBufferRHI);
145 Если (VertexBuffer != nullptr)
147   Вызывает PendingGfxState->SetStreamSource(StreamIndex, VertexBuffer->GetHandle(), Offset + VertexBuffer->GetOffset())
```

<a id="sym-1597309"></a>

## FVulkanResourceBinder::FVulkanResourceBinder

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 164 · function

```
FVulkanResourceBinder::FVulkanResourceBinder(FVulkanCommandListContext & InContext,PendingStateType * InPendingState,EShaderFrequency InFrequency,const FVulkanShader * InShader)
```

AST · строки 164–173

```
165 Инициализирует — : Context(InContext) , Shader(InShader) , Frequency(InFrequency) , Stage(ShaderStage::GetStageForFrequency(Frequency)) , State(InPendingState->GetCurrentState()) , UniformBuffer(InPendingState->GetUniformBuffers(Stage)) , bBindless(InShader->UsesBindless())
172 Пустое тело функции.
```

<a id="sym-1597310"></a>

## FVulkanResourceBinder::SetParameter

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 175 · function

```
void FVulkanResourceBinder::SetParameter(uint32 BaseIndex,uint32 NumBytes,const void * NewValue)
```

Передаёт управление UniformBuffer.SetParameter с аргументами BaseIndex, NumBytes, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UniformBuffer.SetParameter(BaseIndex, NumBytes, NewValue)
```

<a id="sym-1597311"></a>

## FVulkanResourceBinder::SetBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 181 · function

```
void FVulkanResourceBinder::SetBindlessHandle(const FRHIDescriptorHandle & Handle,uint32 Offset)
```

AST · строки 181–188

```
183 Если (Handle.IsValid())
185   Объявляет — const uint32 BindlessIndex = Handle.GetIndex();
186   Вызывает SetParameter(Offset, 4, reinterpret_cast<const uint8*>(&BindlessIndex))
```

<a id="sym-1597312"></a>

## FVulkanResourceBinder::SetUAV

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 191 · function

```
void FVulkanResourceBinder::SetUAV(FRHIUnorderedAccessView * UAV,uint16 Index,bool bClearResources=false)
```

AST · строки 191–202

```
193 Если (bClearResources)
198 Если (!bBindless)
200   Вызывает State.SetUAV(Frequency == SF_Compute, Stage, Index, ResourceCast(UAV))
```

<a id="sym-1597313"></a>

## FVulkanResourceBinder::SetSRV

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 204 · function

```
void FVulkanResourceBinder::SetSRV(FRHIShaderResourceView * SRV,uint16 Index)
```

AST · строки 204–210

```
206 Если (!bBindless)
208   Вызывает State.SetSRV(Frequency == SF_Compute, Stage, Index, ResourceCast(SRV))
```

<a id="sym-1597314"></a>

## FVulkanResourceBinder::SetTexture

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 212 · function

```
void FVulkanResourceBinder::SetTexture(FRHITexture * TextureRHI,uint16 Index)
```

AST · строки 212–221

```
214 Если (!bBindless)
216   Объявляет — FVulkanTexture* VulkanTexture = ResourceCast(TextureRHI);
217   Объявляет — const ERHIAccess RHIAccess = (Frequency == SF_Compute) ? ERHIAccess::SRVCompute : ERHIAccess::SRVGraphics;
218   Объявляет — const VkImageLayout ExpectedLayout = FVulkanPipelineBarrier::GetDefaultLayout(*VulkanTexture, RHIAccess);
219   Вызывает State.SetTexture(Stage, Index, VulkanTexture, ExpectedLayout)
```

<a id="sym-1597315"></a>

## FVulkanResourceBinder::SetSampler

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 223 · function

```
void FVulkanResourceBinder::SetSampler(FRHISamplerState * Sampler,uint16 Index)
```

AST · строки 223–229

```
225 Если (!bBindless)
227   Вызывает State.SetSamplerState(Stage, Index, ResourceCast(Sampler))
```

<a id="sym-1597316"></a>

## FVulkanResourceBinder::SetResourceCollection

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 232 · function

```
void FVulkanResourceBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

AST · строки 232–236

```
234 Объявляет — FVulkanResourceCollection* VulkanResourceCollection = ResourceCast(ResourceCollection);
235 Вызывает SetSRV(VulkanResourceCollection->GetShaderResourceView(), Index)
```

<a id="sym-1597317"></a>

## FVulkanCommandListContext::SetResourcesFromTables

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 241 · function

```
void FVulkanCommandListContext::SetResourcesFromTables(const ShaderType * Shader)
```

AST с фрагментами · строки 241–273

```
243 Вызывает checkSlow(Shader)
245 Объявляет — static constexpr EShaderFrequency Frequency = static_cast<EShaderFrequency>(ShaderType::StaticFrequency);
247 Если (Frequency == SF_Compute)
249   Объявляет — FVulkanResourceBinder Binder(*this, PendingComputeState, SF_Compute, Shader);
250   Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( Binder , *Shader , DirtyUniformBuffers[Frequency] , BoundUniformBuffers[Frequency] #if ENABLE_RHI_VALIDATION , Tracker #endif )
260 Иначе
262   Объявляет — FVulkanResourceBinder Binder(*this, PendingGfxState, Frequency, Shader);
263   Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( Binder , *Shader , DirtyUniformBuffers[Frequency] , BoundUniformBuffers[Frequency] #if ENABLE_RHI_VALIDATION , Tracker #endif )
```

<a id="sym-1597318"></a>

## BindUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 275 · function

```
void BindUniformBuffer(FVulkanCommandListContext & Context,FVulkanCommonPipelineDescriptorState & State,const FVulkanShader * Shader,EShaderFrequency Frequency,ShaderStage::EStage Stage,uint32 BufferIndex,FVulkanUniformBuffer * UniformBuffer)
```

AST · строки 275–323

```
285 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
286   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanSetUniformBufferTime)
289 Объявляет — const FVulkanShaderHeader& CodeHeader = Shader->GetCodeHeader();
290 Вызывает checkfSlow(!CodeHeader.UniformBufferInfos[BufferIndex].LayoutHash || (CodeHeader.UniformBufferInfos[BufferIndex].LayoutHash == UniformBuffer->GetLayout().GetHash()), TEXT("Mismatched UB layout! Got hash 0x%x, expected 0x%x!"), UniformBuffer->GetLayout().GetHash(), CodeHeader.UniformBufferInfos[BufferIndex].LayoutHash)
293 Если (UniformBuffer->IsUniformView())
295   Вызывает UniformBuffer->SetupUniformBufferView()
298 Объявляет — bool bHasResources = false;
299 Если (BufferIndex < CodeHeader.NumBoundUniformBuffers)
301   Вызывает checkSlow(UniformBuffer->GetLayout().ConstantBufferSize > 0)
303   Объявляет — const VkDescriptorType DescriptorType = State.GetDescriptorType(Stage, BufferIndex);
304   Объявляет — const bool bDynamic = (DescriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC);
306   Вызывает State.SetUniformBuffer(Stage, BufferIndex, UniformBuffer, bDynamic)
308   Записывает в bHasResources значение (CodeHeader.UniformBufferInfos[BufferIndex].bHasResources != 0)
310 Иначе
313   Записывает в bHasResources значение true
316 Если (bHasResources)
318   Вызывает checkSlow(Frequency < SF_NumStandardFrequencies)
319   Вызывает check(BufferIndex < FVulkanCommandListContext::MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE)
320   Записывает в Context.BoundUniformBuffers[Frequency][BufferIndex] значение UniformBuffer
321   Обновляет Context.DirtyUniformBuffers[Frequency] операцией |= с (1 << BufferIndex)
```

<a id="sym-1597319"></a>

## SetShaderParametersOnBinder

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 325 · function

```
void SetShaderParametersOnBinder(FVulkanResourceBinder & Binder,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 325–427

```
332 Объявляет — const EShaderFrequency Frequency = Binder.Frequency;
334 Перебор — for (const FRHIShaderParameter& Parameter : InParameters)
336   Вызывает checkSlow(Parameter.BufferIndex == 0)
337   Вызывает Binder.SetParameter(Parameter.BaseIndex, Parameter.ByteSize, &InParametersData[Parameter.ByteOffset])
340 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
341   Перебор — for (const FRHIShaderParameterResource& Parameter : InBindlessParameters)
343     Если (FRHIResource* Resource = Parameter.Resource)
345       Если (Parameter.Type == FRHIShaderParameterResource::EType::UniformBuffer)
347         Вызывает UE::RHI::Private::SetAllUniformBufferResourcesForBindless(Binder, static_cast<FRHIUniformBuffer*>(Resource))
349       Иначе
351         Объявляет — FRHIDescriptorHandle Handle;
353         Выбор ветви — switch (Parameter.Type)
355           Ветка FRHIShaderParameterResource::EType::Texture
356             Записывает в Handle значение static_cast<FRHITexture*>(Resource)->GetDefaultBindlessHandle()
357             Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Resource), Parameter.Index)
358             Выходит из ближайшего цикла или switch — break;
359           Ветка FRHIShaderParameterResource::EType::ResourceView
360             Записывает в Handle значение static_cast<FRHIShaderResourceView*>(Resource)->GetBindlessHandle()
361             Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Resource), Parameter.Index)
362             Выходит из ближайшего цикла или switch — break;
363           Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
364             Записывает в Handle значение static_cast<FRHIUnorderedAccessView*>(Resource)->GetBindlessHandle()
365             Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Resource), Parameter.Index, true)
366             Выходит из ближайшего цикла или switch — break;
367           Ветка FRHIShaderParameterResource::EType::Sampler
368             Записывает в Handle значение static_cast<FRHISamplerState*>(Resource)->GetBindlessHandle()
369             Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Resource), Parameter.Index)
370             Выходит из ближайшего цикла или switch — break;
371           Ветка FRHIShaderParameterResource::EType::ResourceCollection
372             Записывает в Handle значение static_cast<FRHIResourceCollection*>(Resource)->GetBindlessHandle()
373             Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Resource), Parameter.Index)
374             Выходит из ближайшего цикла или switch — break;
377         Вызывает checkf(Handle.IsValid(), TEXT("Vulkan resource did not provide a valid descriptor handle. Please validate that all Vulkan types can provide this or that the resource is still valid."))
378         Вызывает Binder.SetBindlessHandle(Handle, Parameter.Index)
384 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
386   Если (Parameter.Type == FRHIShaderParameterResource::EType::UnorderedAccessView)
388     Если (Binder.Frequency == SF_Pixel || Binder.Frequency == SF_Vertex || Binder.Frequency == SF_Compute)
390       Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), Parameter.Index, true)
392     Иначе
394       Вызывает checkf(false, TEXT("TShaderRHI Can't have compute shader to be set. UAVs are not supported tessellation and geometry shaders."))
399 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
401   Выбор ветви — switch (Parameter.Type)
403     Ветка FRHIShaderParameterResource::EType::Texture
404       Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Parameter.Resource), Parameter.Index)
405       Выходит из ближайшего цикла или switch — break;
406     Ветка FRHIShaderParameterResource::EType::ResourceView
407       Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Parameter.Resource), Parameter.Index)
408       Выходит из ближайшего цикла или switch — break;
409     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
410       Выходит из ближайшего цикла или switch — break;
411     Ветка FRHIShaderParameterResource::EType::Sampler
412       Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Parameter.Resource), Parameter.Index)
413       Выходит из ближайшего цикла или switch — break;
414     Ветка FRHIShaderParameterResource::EType::UniformBuffer
415       Вызывает BindUniformBuffer(Binder.Context, Binder.State, Binder.Shader, Binder.Frequency, Binder.Stage, Parameter.Index, ResourceCast(static_cast<FRHIUniformBuffer*>(Parameter.Resource)))
416       Выходит из ближайшего цикла или switch — break;
417     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
418       Ветка FRHIShaderParameterResource::EType::ResourceCollection
419         Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Parameter.Resource), Parameter.Index)
420         Выходит из ближайшего цикла или switch — break;
422     Ветка default
423       Вызывает checkf(false, TEXT("Unhandled resource type?"))
424       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1597320"></a>

## FVulkanCommandListContext::CommitGraphicsResourceTables

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 429 · function

```
void FVulkanCommandListContext::CommitGraphicsResourceTables()
```

AST · строки 429–472

```
431 Вызывает checkfSlow(Queue.GetQueueType() == EVulkanQueueType::Graphics, TEXT("Recording a graphic command on a non-graphic queue."))
432 Вызывает checkSlow(PendingGfxState)
434 Если (const FVulkanShader* Shader = PendingGfxState->GetCurrentShader(SF_Vertex))
436   Вызывает checkSlow(Shader->Frequency == SF_Vertex)
437   Объявляет — const FVulkanVertexShader* VertexShader = static_cast<const FVulkanVertexShader*>(Shader);
438   Вызывает SetResourcesFromTables(VertexShader)
441 Если (const FVulkanShader* Shader = PendingGfxState->GetCurrentShader(SF_Pixel))
443   Вызывает checkSlow(Shader->Frequency == SF_Pixel)
444   Объявляет — const FVulkanPixelShader* PixelShader = static_cast<const FVulkanPixelShader*>(Shader);
445   Вызывает SetResourcesFromTables(PixelShader)
448 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
449   Если (const FVulkanShader* Shader = PendingGfxState->GetCurrentShader(SF_Mesh))
451     Вызывает checkSlow(Shader->Frequency == SF_Mesh)
452     Объявляет — const FVulkanMeshShader* MeshShader = static_cast<const FVulkanMeshShader*>(Shader);
453     Вызывает SetResourcesFromTables(MeshShader)
456   Если (const FVulkanShader* Shader = PendingGfxState->GetCurrentShader(SF_Amplification))
458     Вызывает checkSlow(Shader->Frequency == SF_Amplification)
459     Объявляет — const FVulkanTaskShader* AmplificationShader = static_cast<const FVulkanTaskShader*>(Shader);
460     Вызывает SetResourcesFromTables(AmplificationShader)
464 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
465   Если (const FVulkanShader* Shader = PendingGfxState->GetCurrentShader(SF_Geometry))
467     Вызывает checkSlow(Shader->Frequency == SF_Geometry)
468     Объявляет — const FVulkanGeometryShader* GeometryShader = static_cast<const FVulkanGeometryShader*>(Shader);
469     Вызывает SetResourcesFromTables(GeometryShader)
```

<a id="sym-1597321"></a>

## FVulkanCommandListContext::CommitComputeResourceTables

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 474 · function

```
void FVulkanCommandListContext::CommitComputeResourceTables()
```

AST · строки 474–477

```
476 Вызывает SetResourcesFromTables(PendingComputeState->GetCurrentShader())
```

<a id="sym-1597322"></a>

## FVulkanCommandListContext::RHIDispatchComputeShader

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 480 · function

```
void FVulkanCommandListContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 480–498

```
482 Вызывает RHI_DISPATCH_CALL_INC()
484 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
485   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDispatchCallTime)
488 Вызывает CommitComputeResourceTables()
490 Вызывает PendingComputeState->PrepareForDispatch(*this)
492 Вызывает ensure(GetCommandBuffer().IsOutsideRenderPass())
493 Объявляет — const VkCommandBuffer CommandBufferHandle = GetCommandBuffer().GetHandle();
495 Вызывает VulkanRHI::vkCmdDispatch(CommandBufferHandle, ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
497 Вызывает VulkanRHI::DebugHeavyWeightBarrier(CommandBufferHandle, 2)
```

<a id="sym-1597323"></a>

## FVulkanCommandListContext::RHIDispatchIndirectComputeShader

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 500 · function

```
void FVulkanCommandListContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 500–517

```
502 Вызывает RHI_DISPATCH_CALL_INC()
504 Операция — static_assert(sizeof(FRHIDispatchIndirectParameters) == sizeof(VkDispatchIndirectCommand), "Dispatch indirect doesn't match!");
505 Объявляет — FVulkanBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
507 Вызывает CommitComputeResourceTables()
509 Вызывает PendingComputeState->PrepareForDispatch(*this)
511 Вызывает ensure(GetCommandBuffer().IsOutsideRenderPass())
512 Объявляет — const VkCommandBuffer CommandBufferHandle = GetCommandBuffer().GetHandle();
514 Вызывает VulkanRHI::vkCmdDispatchIndirect(CommandBufferHandle, ArgumentBuffer->GetHandle(), ArgumentBuffer->GetOffset() + ArgumentOffset)
516 Вызывает VulkanRHI::DebugHeavyWeightBarrier(CommandBufferHandle, 2)
```

<a id="sym-1597324"></a>

## FVulkanCommandListContext::RHISetShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 519 · function

```
void FVulkanCommandListContext::RHISetShaderParameters(FRHIGraphicsShader * ShaderRHI,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 519–532

```
521 Объявляет — FVulkanShader* Shader = nullptr;
522 Объявляет — const ShaderStage::EStage Stage = GetAndVerifyShaderStageAndVulkanShader(ShaderRHI, PendingGfxState, Shader);
524 Объявляет — FVulkanResourceBinder Binder(*this, PendingGfxState, Shader->Frequency, Shader);
526 Вызывает SetShaderParametersOnBinder( Binder , InParametersData , InParameters , InResourceParameters , InBindlessParameters)
```

<a id="sym-1597325"></a>

## FVulkanCommandListContext::RHISetShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 534 · function

```
void FVulkanCommandListContext::RHISetShaderParameters(FRHIComputeShader * ShaderRHI,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 534–545

```
536 Вызывает check(PendingComputeState->GetCurrentShader() == ResourceCast(ShaderRHI))
537 Объявляет — FVulkanResourceBinder Binder(*this, PendingComputeState, SF_Compute, ResourceCast(ShaderRHI));
539 Вызывает SetShaderParametersOnBinder( Binder , InParametersData , InParameters , InResourceParameters , InBindlessParameters)
```

<a id="sym-1597326"></a>

## FVulkanCommandListContext::RHISetStaticUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 547 · function

```
void FVulkanCommandListContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 547–572

```
549 Вызывает FMemory::Memzero(StaticUniformBuffers.GetData(), StaticUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
551 Если (const FRHIShaderBindingLayout* Layout = InUniformBuffers.GetShaderBindingLayout())
553   Вызывает check(InUniformBuffers.GetUniformBufferCount() == Layout->GetNumUniformBufferEntries())
555   Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
557     Записывает в StaticUniformBuffers[Index] значение InUniformBuffers.GetUniformBuffer(Index)
558     Вызывает checkf(StaticUniformBuffers[Index], TEXT("Static uniform buffer at index %d is referenced in the shader binding layout but is not provided"), Index)
561   Записывает в ShaderBindingLayout значение Layout
563 Иначе
565   Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
567     Записывает в StaticUniformBuffers[InUniformBuffers.GetSlot(Index)] значение InUniformBuffers.GetUniformBuffer(Index)
570   Записывает в ShaderBindingLayout значение nullptr
```

<a id="sym-1597327"></a>

## FVulkanCommandListContext::RHISetStaticUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 574 · function

```
void FVulkanCommandListContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot InSlot,FRHIUniformBuffer * InBuffer)
```

AST · строки 574–577

```
576 Записывает в StaticUniformBuffers[InSlot] значение InBuffer
```

<a id="sym-1597328"></a>

## ApplyStaticUniformBuffersOnContext

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 579 · function

```
void ApplyStaticUniformBuffersOnContext(FVulkanCommandListContext & Context,FVulkanCommonPipelineDescriptorState & State,const FRHIShader * ShaderRHI,const FVulkanShader * Shader,EShaderFrequency ShaderFrequency,ShaderStage::EStage Stage)
```

AST · строки 579–598

```
587 Если (Shader)
589   Вызывает UE::RHICore::ApplyStaticUniformBuffers( ShaderRHI, Context.GetStaticUniformBuffers(), [&Context, &State, Shader, ShaderFrequency, Stage](int32 BufferIndex, FRHIUniformBuffer* Buffer) { BindUniformBuffer(Context, State, Shader, ShaderFrequency, Stage, BufferIndex, ResourceCast(Buffer)); } )
```

<a id="sym-1597329"></a>

## ApplyStaticUniformBuffersOnContext::__anon0b45f0d90102

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 593 · function

```
ApplyStaticUniformBuffersOnContext::__anon0b45f0d90102(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [&Context, &State, Shader, ShaderFrequency, Stage]
594 Вызывает BindUniformBuffer(Context, State, Shader, ShaderFrequency, Stage, BufferIndex, ResourceCast(Buffer))
```

<a id="sym-1597330"></a>

## FVulkanCommandListContext::RHISetGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 600 · function

```
void FVulkanCommandListContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 600–643

```
602 Объявляет — FVulkanGraphicsPipelineState* Pipeline = ResourceCast(GraphicsState);
604 Объявляет — FVulkanPipelineStateCacheManager* PipelineStateCache = Device.GetPipelineStateCache();
605 Вызывает PipelineStateCache->LRUTouch(Pipeline)
607 Вызывает Pipeline->FrameCounter.Set(GFrameNumberRenderThread)
609 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
610 Объявляет — bool bForceResetPipeline = !CommandBuffer.bHasPipeline;
612 Если (PendingGfxState->SetGfxPipeline(Pipeline, bForceResetPipeline))
614   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
615     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanPipelineBind)
617   Вызывает PendingGfxState->Bind(CommandBuffer)
618   Записывает в CommandBuffer.bHasPipeline значение true
621 Вызывает PendingGfxState->SetStencilRef(StencilRef)
623 Если (bApplyAdditionalState)
625   Объявляет — auto ApplyStaticUniformBuffers = [this, Pipeline](ShaderStage::EStage Stage) { const EShaderFrequency Frequency = ShaderStage::GetFrequencyForGfxStage(Stage); const FVulkanShader* Shader = Pipeline->VulkanShaders[Stage]; const FRHIShader* ShaderRHI = RHIShaderFromVulkanShader(Shader, Frequency); ApplyStaticUniformBuffersOnContext(*this, PendingGfxState->GetCurrentState(), ShaderRHI, Shader, Frequency, Stage); };
633   Вызывает ApplyStaticUniformBuffers(ShaderStage::Vertex)
634   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
635     Вызывает ApplyStaticUniformBuffers(ShaderStage::Mesh)
636     Вызывает ApplyStaticUniformBuffers(ShaderStage::Task)
638   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
639     Вызывает ApplyStaticUniformBuffers(ShaderStage::Geometry)
641   Вызывает ApplyStaticUniformBuffers(ShaderStage::Pixel)
```

<a id="sym-1597331"></a>

## FVulkanCommandListContext::RHISetGraphicsPipelineState::__anon0b45f0d90202

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 626 · function

```
FVulkanCommandListContext::RHISetGraphicsPipelineState::__anon0b45f0d90202(ShaderStage::EStage Stage)
```

Лямбда AST · строки 626–631

```
625 Захват лямбды — [this, Pipeline]
627 Объявляет — const EShaderFrequency Frequency = ShaderStage::GetFrequencyForGfxStage(Stage);
628 Объявляет — const FVulkanShader* Shader = Pipeline->VulkanShaders[Stage];
629 Объявляет — const FRHIShader* ShaderRHI = RHIShaderFromVulkanShader(Shader, Frequency);
630 Вызывает ApplyStaticUniformBuffersOnContext(*this, PendingGfxState->GetCurrentState(), ShaderRHI, Shader, Frequency, Stage)
```

<a id="sym-1597332"></a>

## FVulkanCommandListContext::RHISetComputePipelineState

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 645 · function

```
void FVulkanCommandListContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

AST · строки 645–663

```
647 Вызывает AcquirePoolSetContainer()
650 Объявляет — FVulkanComputePipeline* ComputePipeline = ResourceCast(ComputePipelineState);
651 Вызывает PendingComputeState->SetComputePipeline(ComputePipeline)
653 Вызывает ComputePipeline->FrameCounter.Set(GFrameNumberRenderThread)
655 Вызывает ApplyStaticUniformBuffersOnContext( *this, PendingComputeState->GetCurrentState(), ComputePipelineState->GetComputeShader(), ResourceCast(ComputePipeline->GetComputeShader()), SF_Compute, ShaderStage::Compute )
```

<a id="sym-1597333"></a>

## FVulkanCommandListContext::RHISetUniformBufferDynamicOffset

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 665 · function

```
void FVulkanCommandListContext::RHISetUniformBufferDynamicOffset(FUniformBufferStaticSlot InSlot,uint32 InOffset)
```

AST · строки 665–702

```
667 Вызывает check(IsAligned(InOffset, Device.GetLimits().minUniformBufferOffsetAlignment))
669 Объявляет — FVulkanUniformBuffer* UniformBuffer = ResourceCast(StaticUniformBuffers[InSlot]);
671 Объявляет — static const ShaderStage::EStage Stages[2] = { ShaderStage::Vertex, ShaderStage::Pixel };
677 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(Stages); i++)
679   Объявляет — ShaderStage::EStage Stage = Stages[i];
680   Объявляет — FVulkanShader* Shader = PendingGfxState->CurrentPipeline->VulkanShaders[Stage];
681   Если (Shader == nullptr)
683     Переходит к следующей итерации — continue;
686   Объявляет — const auto& StaticSlots = Shader->StaticSlots;
688   Цикл — for (int32 BufferIndex = 0; BufferIndex < StaticSlots.Num(); ++BufferIndex)
690     Объявляет — const FUniformBufferStaticSlot Slot = StaticSlots[BufferIndex];
691     Если (Slot == InSlot)
694       Вызывает check((InOffset + PLATFORM_MAX_UNIFORM_BUFFER_RANGE) <= UniformBuffer->GetAllocation().Size)
695       Объявляет — uint32 DynamicOffset = InOffset + UniformBuffer->GetOffset();
696       Вызывает PendingGfxState->CurrentState->SetUniformBufferDynamicOffset(Stage, BufferIndex, DynamicOffset)
698       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1597334"></a>

## FVulkanCommandListContext::RHISetStencilRef

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 704 · function

```
void FVulkanCommandListContext::RHISetStencilRef(uint32 StencilRef)
```

Передаёт управление PendingGfxState->SetStencilRef с аргументами StencilRef. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает PendingGfxState->SetStencilRef(StencilRef)
```

<a id="sym-1597335"></a>

## FVulkanCommandListContext::RHIDrawPrimitive

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 709 · function

```
void FVulkanCommandListContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 709–725

```
711 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
712   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDrawCallTime)
714 Записывает в NumInstances значение FMath::Max(1U, NumInstances)
716 Вызывает CommitGraphicsResourceTables()
718 Вызывает PendingGfxState->PrepareForDraw(*this)
720 Объявляет — const uint32 NumVertices = GetVertexCountForPrimitiveCount(NumPrimitives, PendingGfxState->PrimitiveType);
722 Вызывает RHI_DRAW_CALL_STATS(PendingGfxState->PrimitiveType, NumVertices, NumPrimitives, NumInstances)
724 Вызывает VulkanRHI::vkCmdDraw(GetCommandBuffer().GetHandle(), NumVertices, NumInstances, BaseVertexIndex, 0)
```

<a id="sym-1597336"></a>

## FVulkanCommandListContext::RHIDrawPrimitiveIndirect

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 727 · function

```
void FVulkanCommandListContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 727–745

```
729 Операция — static_assert(sizeof(FRHIDrawIndirectParameters) == sizeof(VkDrawIndirectCommand), "Draw indirect doesn't match!");
731 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
732   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDrawCallTime)
734 Вызывает RHI_DRAW_CALL_INC()
736 Вызывает CommitGraphicsResourceTables()
738 Вызывает PendingGfxState->PrepareForDraw(*this)
740 Объявляет — const VkCommandBuffer CommandBufferHandle = GetCommandBuffer().GetHandle();
742 Объявляет — FVulkanBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
744 Вызывает VulkanRHI::vkCmdDrawIndirect(CommandBufferHandle, ArgumentBuffer->GetHandle(), ArgumentBuffer->GetOffset() + ArgumentOffset, 1, sizeof(VkDrawIndirectCommand))
```

<a id="sym-1597337"></a>

## FVulkanCommandListContext::RHIDrawIndexedPrimitive

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 747 · function

```
void FVulkanCommandListContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBufferRHI,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 747–767

```
750 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
751   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDrawCallTime)
753 Записывает в NumInstances значение FMath::Max(1U, NumInstances)
754 Вызывает RHI_DRAW_CALL_STATS(PendingGfxState->PrimitiveType, NumVertices, NumPrimitives, NumInstances)
755 Вызывает checkf(GRHISupportsFirstInstance || FirstInstance == 0, TEXT("FirstInstance must be 0, see GRHISupportsFirstInstance"))
757 Вызывает CommitGraphicsResourceTables()
759 Вызывает PendingGfxState->PrepareForDraw(*this)
761 Объявляет — FVulkanBuffer* IndexBuffer = ResourceCast(IndexBufferRHI);
762 Объявляет — const VkCommandBuffer CommandBufferHandle = GetCommandBuffer().GetHandle();
763 Вызывает VulkanRHI::vkCmdBindIndexBuffer(CommandBufferHandle, IndexBuffer->GetHandle(), IndexBuffer->GetOffset(), IndexBuffer->GetIndexType())
765 Объявляет — uint32 NumIndices = GetVertexCountForPrimitiveCount(NumPrimitives, PendingGfxState->PrimitiveType);
766 Вызывает VulkanRHI::vkCmdDrawIndexed(CommandBufferHandle, NumIndices, NumInstances, StartIndex, BaseVertexIndex, FirstInstance)
```

<a id="sym-1597338"></a>

## FVulkanCommandListContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 769 · function

```
void FVulkanCommandListContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBufferRHI,FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 769–787

```
771 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
772   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDrawCallTime)
774 Вызывает RHI_DRAW_CALL_INC()
776 Вызывает CommitGraphicsResourceTables()
778 Вызывает PendingGfxState->PrepareForDraw(*this)
780 Объявляет — FVulkanBuffer* IndexBuffer = ResourceCast(IndexBufferRHI);
781 Объявляет — const VkCommandBuffer CommandBufferHandle = GetCommandBuffer().GetHandle();
782 Вызывает VulkanRHI::vkCmdBindIndexBuffer(CommandBufferHandle, IndexBuffer->GetHandle(), IndexBuffer->GetOffset(), IndexBuffer->GetIndexType())
784 Объявляет — FVulkanBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
786 Вызывает VulkanRHI::vkCmdDrawIndexedIndirect(CommandBufferHandle, ArgumentBuffer->GetHandle(), ArgumentBuffer->GetOffset() + ArgumentOffset, 1, sizeof(VkDrawIndexedIndirectCommand))
```

<a id="sym-1597339"></a>

## FVulkanCommandListContext::RHIDispatchMeshShader

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 790 · function

```
void FVulkanCommandListContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 790–799

```
792 Вызывает RHI_DRAW_CALL_INC()
794 Вызывает CommitGraphicsResourceTables()
796 Вызывает PendingGfxState->PrepareForDraw(*this)
798 Вызывает VulkanRHI::vkCmdDrawMeshTasksEXT(GetCommandBuffer().GetHandle(), ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1597340"></a>

## FVulkanCommandListContext::RHIDispatchIndirectMeshShader

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 801 · function

```
void FVulkanCommandListContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 801–812

```
803 Вызывает RHI_DRAW_CALL_INC()
805 Вызывает CommitGraphicsResourceTables()
807 Вызывает PendingGfxState->PrepareForDraw(*this)
809 Объявляет — FVulkanBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
811 Вызывает VulkanRHI::vkCmdDrawMeshTasksIndirectEXT(GetCommandBuffer().GetHandle(), ArgumentBuffer->GetHandle(), ArgumentBuffer->GetOffset() + ArgumentOffset, 1, sizeof(VkDrawMeshTasksIndirectCommandEXT))
```

<a id="sym-1597341"></a>

## FVulkanCommandListContext::RHIClearMRT

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 815 · function

```
void FVulkanCommandListContext::RHIClearMRT(bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

AST · строки 815–830

```
817 Если (!(bClearColor || bClearDepth || bClearStencil))
819   Завершает вызов без значения
822 Вызывает check(bClearColor ? NumClearColors > 0 : true)
824 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
827 Объявляет — const uint32 NumColorAttachments = CurrentFramebuffer->GetNumColorAttachments();
828 Вызывает check(!bClearColor || (uint32)NumClearColors <= NumColorAttachments)
829 Вызывает InternalClearMRT(CommandBuffer, bClearColor, bClearColor ? NumClearColors : 0, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil)
```

<a id="sym-1597342"></a>

## FVulkanCommandListContext::InternalClearMRT

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 832 · function

```
void FVulkanCommandListContext::InternalClearMRT(FVulkanCommandBuffer & CommandBuffer,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

AST · строки 832–877

```
834 Если (CurrentRenderPass)
836   Объявляет — const VkExtent2D& Extents = CurrentRenderPass->GetLayout().GetExtent2D();
837   Объявляет — VkClearRect Rect;
838   Вызывает FMemory::Memzero(Rect)
839   Записывает в Rect.rect.offset.x значение 0
840   Записывает в Rect.rect.offset.y значение 0
841   Записывает в Rect.rect.extent значение Extents
843   Объявляет — VkClearAttachment Attachments[MaxSimultaneousRenderTargets + 1];
844   Вызывает FMemory::Memzero(Attachments)
846   Объявляет — uint32 NumAttachments = NumClearColors;
847   Если (bClearColor)
849     Цикл — for (int32 i = 0; i < NumClearColors; ++i)
851       Записывает в Attachments[i].aspectMask значение VK_IMAGE_ASPECT_COLOR_BIT
852       Записывает в Attachments[i].colorAttachment значение i
853       Записывает в Attachments[i].clearValue.color.float32[0] значение ClearColorArray[i].R
854       Записывает в Attachments[i].clearValue.color.float32[1] значение ClearColorArray[i].G
855       Записывает в Attachments[i].clearValue.color.float32[2] значение ClearColorArray[i].B
856       Записывает в Attachments[i].clearValue.color.float32[3] значение ClearColorArray[i].A
860   Если (bClearDepth || bClearStencil)
862     Записывает в Attachments[NumClearColors].aspectMask значение bClearDepth ? VK_IMAGE_ASPECT_DEPTH_BIT : 0
863     Обновляет Attachments[NumClearColors].aspectMask операцией |= с bClearStencil ? VK_IMAGE_ASPECT_STENCIL_BIT : 0
864     Записывает в Attachments[NumClearColors].colorAttachment значение 0
865     Записывает в Attachments[NumClearColors].clearValue.depthStencil.depth значение Depth
866     Записывает в Attachments[NumClearColors].clearValue.depthStencil.stencil значение Stencil
867     Операция — ++NumAttachments
870   Вызывает VulkanRHI::vkCmdClearAttachments(CommandBuffer.GetHandle(), NumAttachments, Attachments, 1, &Rect)
872 Иначе
874   Вызывает ensure(0)
```

<a id="sym-1597343"></a>

## FVulkanDynamicRHI::RHISuspendRendering

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 879 · function

```
void FVulkanDynamicRHI::RHISuspendRendering()
```

AST · строки 879–881

```
880 Пустое тело функции.
```

<a id="sym-1597344"></a>

## FVulkanDynamicRHI::RHIResumeRendering

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 883 · function

```
void FVulkanDynamicRHI::RHIResumeRendering()
```

AST · строки 883–885

```
884 Пустое тело функции.
```

<a id="sym-1597345"></a>

## FVulkanDynamicRHI::RHIIsRenderingSuspended

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 887 · function

```
bool FVulkanDynamicRHI::RHIIsRenderingSuspended()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 887–890

```
889 Возвращает false
```

<a id="sym-1597346"></a>

## FVulkanCommandListContext::RHISetDepthBounds

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 892 · function

```
void FVulkanCommandListContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 892–896

```
894 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
895 Вызывает VulkanRHI::vkCmdSetDepthBounds(CommandBuffer.GetHandle(), MinDepth, MaxDepth)
```

<a id="sym-1597347"></a>

## FVulkanCommandListContext::RHICopyToStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 898 · function

```
void FVulkanCommandListContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * StagingBufferRHI,uint32 Offset,uint32 NumBytes)
```

AST · строки 898–931

```
900 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
901 Объявляет — FVulkanBuffer* VertexBuffer = ResourceCast(SourceBufferRHI);
903 Вызывает ensure(CommandBuffer.IsOutsideRenderPass())
905 Объявляет — FVulkanStagingBuffer* StagingBuffer = ResourceCast(StagingBufferRHI);
906 Если (!StagingBuffer->StagingBuffer || StagingBuffer->StagingBuffer->GetSize() < NumBytes)
908   Если (StagingBuffer->StagingBuffer)
910     Вызывает Device.GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer->StagingBuffer)
913   Объявляет — VulkanRHI::FStagingBuffer* ReadbackStagingBuffer = Device.GetStagingManager().AcquireBuffer(NumBytes, VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_CACHED_BIT);
914   Записывает в StagingBuffer->StagingBuffer значение ReadbackStagingBuffer
915   Записывает в StagingBuffer->Device значение &Device
918 Записывает в StagingBuffer->QueuedNumBytes значение NumBytes
920 Объявляет — const VkBufferCopy Region = { .srcOffset = Offset + VertexBuffer->GetOffset(), .dstOffset = 0, .size = NumBytes };
926 Вызывает VulkanRHI::vkCmdCopyBuffer(CommandBuffer.GetHandle(), VertexBuffer->GetHandle(), StagingBuffer->StagingBuffer->GetHandle(), 1, &Region)
929 Объявляет — const VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT };
930 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr)
```

<a id="sym-1597348"></a>

## FVulkanCommandListContext::RHIWriteGPUFence

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 933 · function

```
void FVulkanCommandListContext::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает checkNoEntry()
```

<a id="sym-1597349"></a>

## FVulkanDynamicRHI::RHIGetCommandContext

Source/Runtime/VulkanRHI/Private/VulkanCommands.cpp, строка 938 · function

```
IRHIComputeContext * FVulkanDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

AST · строки 938–942

```
940 Вызывает check(IsSingleRHIPipeline(Pipeline))
941 Возвращает new FVulkanCommandListContext(*Device, Pipeline, false)
```

<a id="sym-1597350"></a>

## FVulkanContextCommon::FVulkanContextCommon

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 18 · function

```
FVulkanContextCommon::FVulkanContextCommon(FVulkanDevice & InDevice,FVulkanQueue & InQueue,EVulkanCommandBufferType InCommandBufferType)
```

AST · строки 18–23

```
19 Инициализирует — : Device(InDevice) , Queue(InQueue) , Pool(*InQueue.AcquireCommandBufferPool(InCommandBufferType))
22 Пустое тело функции.
```

<a id="sym-1597351"></a>

## FVulkanContextCommon::~FVulkanContextCommon

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 25 · function

```
FVulkanContextCommon::~FVulkanContextCommon()
```

Передаёт управление Queue.ReleaseCommandBufferPool с аргументами &Pool. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Queue.ReleaseCommandBufferPool(&Pool)
```

<a id="sym-1597352"></a>

## FVulkanContextCommon::NewPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 30 · function

```
void FVulkanContextCommon::NewPayload()
```

AST · строки 30–35

```
32 Вызывает EndPayload()
33 Вызывает Payloads.Add(new FVulkanPayload(Queue))
34 Записывает в CurrentPhase значение EPhase::Wait
```

<a id="sym-1597353"></a>

## FVulkanContextCommon::EndPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 37 · function

```
void FVulkanContextCommon::EndPayload()
```

AST · строки 37–77

```
39 Если (Payloads.Num() > 0)
41   Вызывает FlushPendingSyncPoints()
43   Объявляет — FVulkanPayload* Payload = Payloads.Last();
44   Если (Payload->CommandBuffers.Num() > 0)
46     Объявляет — FVulkanCommandBuffer* CommandBuffer = Payload->CommandBuffers.Last();
47     Если (!CommandBuffer->HasEnded())
49       Вызывает checkSlow(!CommandBuffer->IsSubmitted() && CommandBuffer->HasBegun())
51       Объявляет — const bool bIsPrimaryCommandBuffer = (CommandBuffer->GetCommandBufferType() == EVulkanCommandBufferType::Primary);
52       Объявляет — const bool bIsParallelCommandBuffer = (CommandBuffer->GetCommandBufferType() == EVulkanCommandBufferType::Parallel);
55       Объявляет — FVulkanQueryPool* OptionalTimestampQueryPool = GRHIGlobals.SupportsTimestampRenderQueries && (bIsPrimaryCommandBuffer || bIsParallelCommandBuffer) ? GetCurrentTimestampQueryPool(*Payload) : nullptr;
59       Если (!CommandBuffer->IsOutsideRenderPass() && (bIsPrimaryCommandBuffer || bIsParallelCommandBuffer))
61         Если (Device.GetOptionalExtensions().HasKHRDynamicRendering)
63           Вызывает UE_LOGF(LogVulkanRHI, Warning, "Forcing EndDynamicRendering() for submission")
64           Вызывает CommandBuffer->EndDynamicRendering(bIsParallelCommandBuffer ? OptionalTimestampQueryPool : nullptr)
66         Иначе
68           Вызывает UE_LOGF(LogVulkanRHI, Warning, "Forcing EndRenderPass() for submission")
69           Вызывает CommandBuffer->EndRenderPass()
73       Вызывает CommandBuffer->End(bIsPrimaryCommandBuffer ? OptionalTimestampQueryPool : nullptr)
```

<a id="sym-1597354"></a>

## FVulkanContextCommon::AppendParallelRenderPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 79 · function

```
void FVulkanContextCommon::AppendParallelRenderPayload(FVulkanPayload * ParallelRenderingPayload,VkRenderingInfo * NeedsResumeInfo)
```

AST · строки 79–99

```
81 Вызывает check(Device.GetOptionalExtensions().HasKHRDynamicRendering)
82 Вызывает check(ParallelRenderingPayload->CommandBuffers.IsEmpty() || (ParallelRenderingPayload->CommandBuffers[0]->GetCommandBufferType() == EVulkanCommandBufferType::Parallel))
85 Вызывает EndPayload()
86 Вызывает Payloads.Add(ParallelRenderingPayload)
89 Если (NeedsResumeInfo)
91   Вызывает PrepareNewCommandBuffer(GetPayload(EPhase::Execute), false)
92   Вызывает GetCommandBuffer().BeginDynamicRendering(*NeedsResumeInfo, nullptr)
93   Вызывает GetCommandBuffer().EndDynamicRendering(nullptr)
94   Вызывает GetCommandBuffer().End(nullptr)
97 Вызывает PrepareNewCommandBuffer(GetPayload(EPhase::Execute))
98 Записывает в CurrentPhase значение EPhase::Execute
```

<a id="sym-1597355"></a>

## FVulkanContextCommon::Finalize

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 103 · function

```
void FVulkanContextCommon::Finalize(TArray<FVulkanPayload * > & OutPayloads)
```

AST · строки 103–116

```
105 Вызывает FlushPendingSyncPoints()
107 Если (ContextSyncPoint.IsValid())
109   Вызывает SignalSyncPoint(ContextSyncPoint)
110   Записывает в ContextSyncPoint значение nullptr
113 Вызывает EndPayload()
115 Вызывает OutPayloads.Append(MoveTemp(Payloads))
```

<a id="sym-1597356"></a>

## FVulkanContextCommon::FlushCommands

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 118 · function

```
void FVulkanContextCommon::FlushCommands(EVulkanFlushFlags FlushFlags)
```

AST · строки 118–155

```
120 Объявляет — FVulkanSyncPointRef SyncPoint;
121 Если (EnumHasAnyFlags(FlushFlags, EVulkanFlushFlags::WaitForCompletion))
123   Записывает в SyncPoint значение GetContextSyncPoint()
126 Объявляет — FGraphEventRef SubmissionEvent;
127 Если (EnumHasAnyFlags(FlushFlags, EVulkanFlushFlags::WaitForSubmission))
129   Записывает в SubmissionEvent значение FGraphEvent::CreateGraphEvent()
130   Вызывает AddSubmissionEvent(SubmissionEvent)
133 Объявляет — FVulkanPlatformCommandList* FinalizedPayloads = new FVulkanPlatformCommandList;
134 Вызывает Finalize(*FinalizedPayloads)
136 Объявляет — FDynamicRHI::FRHISubmitCommandListsArgs Args;
137 Вызывает Args.CommandLists.Add(FinalizedPayloads)
138 Вызывает FVulkanDynamicRHI::Get().RHISubmitCommandLists(MoveTemp(Args))
140 Если (SyncPoint)
142   Вызывает FVulkanDynamicRHI::Get().ProcessInterruptQueueUntil(SyncPoint)
145 Если (Device.UseMinimalSubmits())
147   Вызывает FVulkanDynamicRHI::Get().KickSubmissionThread(true)
150 Если (SubmissionEvent && !SubmissionEvent->IsComplete())
152   Вызывает SCOPED_NAMED_EVENT_TEXT("Submission_Wait", FColor::Turquoise)
153   Вызывает SubmissionEvent->Wait()
```

<a id="sym-1597357"></a>

## FRHICommandFreeUnusedCmdBuffers::FRHICommandFreeUnusedCmdBuffers

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 164 · function

```
FRHICommandFreeUnusedCmdBuffers::FRHICommandFreeUnusedCmdBuffers(FVulkanCommandBufferPool * InPool,FVulkanQueue * InQueue,bool bInTrimMemory)
```

AST · строки 164–169

```
165 Инициализирует — : Pool(InPool) , Queue(InQueue) , bTrimMemory(bInTrimMemory)
168 Пустое тело функции.
```

<a id="sym-1597358"></a>

## FRHICommandFreeUnusedCmdBuffers::Execute

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 171 · function

```
void FRHICommandFreeUnusedCmdBuffers::Execute(FRHICommandListBase & CmdList)
```

Передаёт управление Pool->FreeUnusedCmdBuffers с аргументами Queue, bTrimMemory. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает Pool->FreeUnusedCmdBuffers(Queue, bTrimMemory)
```

<a id="sym-1597359"></a>

## FVulkanContextCommon::FreeUnusedCmdBuffers

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 178 · function

```
void FVulkanContextCommon::FreeUnusedCmdBuffers(bool bTrimMemory)
```

AST · строки 178–192

```
180 Ветка препроцессора — #if VULKAN_DELETE_STALE_CMDBUFFERS
181   Объявляет — FRHICommandList& RHICmdList = FRHICommandListExecutor::GetImmediateCommandList();
182   Если (!IsInRenderingThread() || (RHICmdList.Bypass() || !IsRunningRHIInSeparateThread()))
184     Вызывает Pool.FreeUnusedCmdBuffers(&Queue, bTrimMemory)
186   Иначе
188     Вызывает check(IsInRenderingThread())
189     Вызывает ALLOC_COMMAND_CL(RHICmdList, FRHICommandFreeUnusedCmdBuffers)(&Pool, &Queue, bTrimMemory)
```

<a id="sym-1597360"></a>

## FVulkanContextCommon::PrepareNewCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 194 · function

```
void FVulkanContextCommon::PrepareNewCommandBuffer(FVulkanPayload & Payload,bool bAllowTimestamp)
```

AST · строки 194–234

```
196 Объявляет — FScopeLock ScopeLock(&Pool.CS);
198 Объявляет — FVulkanCommandBuffer* NewCommandBuffer = nullptr;
200 Цикл — for (int32 Index = 0; Index < Pool.CmdBuffers.Num(); ++Index)
202   Объявляет — FVulkanCommandBuffer* CmdBuffer = Pool.CmdBuffers[Index];
203   Если (CmdBuffer->State == FVulkanCommandBuffer::EState::ReadyForBegin || CmdBuffer->State == FVulkanCommandBuffer::EState::NeedReset)
205     Записывает в NewCommandBuffer значение CmdBuffer
206     Выходит из ближайшего цикла или switch — break;
208   Иначе
210     Вызывает check(CmdBuffer->IsSubmitted() || CmdBuffer->HasEnded())
215 Если (!NewCommandBuffer)
217   Записывает в NewCommandBuffer значение Pool.Create()
220 Вызывает Payload.CommandBuffers.Add(NewCommandBuffer)
223 Объявляет — const bool bIsPrimaryCommandBuffer = (NewCommandBuffer->GetCommandBufferType() == EVulkanCommandBufferType::Primary);
225 Объявляет — FVulkanQueryPool* OptionalTimestampQueryPool = bAllowTimestamp && GRHIGlobals.SupportsTimestampRenderQueries && bIsPrimaryCommandBuffer ? GetCurrentTimestampQueryPool(Payload) : nullptr;
229 Объявляет — VkRenderPass RenderPassHandle = GetParallelRenderPassInfo() ? GetParallelRenderPassInfo()->RenderPassHandle : VK_NULL_HANDLE;
233 Вызывает NewCommandBuffer->Begin(OptionalTimestampQueryPool, RenderPassHandle)
```

<a id="sym-1597361"></a>

## FVulkanContextCommon::HandleReservedResourceCommits

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 236 · function

```
void FVulkanContextCommon::HandleReservedResourceCommits(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 236–269

```
238 Объявляет — TArray<FVulkanCommitReservedResourceDesc> ReservedResourcesToCommit;
239 Перебор — for (const FRHITransition* Transition : Transitions)
241   Объявляет — const FVulkanTransitionData* TransitionData = Transition->GetPrivateData<FVulkanTransitionData>();
242   Перебор — for (const FRHITransitionInfo& Info : TransitionData->TransitionInfos)
244     Если (const FRHICommitResourceInfo* CommitInfo = Info.CommitInfo.GetPtrOrNull())
246       Если (Info.Type == FRHITransitionInfo::EType::Buffer)
248         Объявляет — FVulkanCommitReservedResourceDesc CommitDesc;
249         Записывает в CommitDesc.Resource значение Info.Buffer
250         Записывает в CommitDesc.CommitSizeInBytes значение CommitInfo->SizeInBytes
252         Вызывает checkf(CommitDesc.Resource, TEXT("FVulkanCommitReservedResourceDesc::Resource must be set"))
254         Вызывает ReservedResourcesToCommit.Add(CommitDesc)
256       Иначе
258         Вызывает checkNoEntry()
265 Если (!ReservedResourcesToCommit.IsEmpty())
267   Вызывает GetPayload(EPhase::UpdateReservedResources).ReservedResourcesToCommit.Append(ReservedResourcesToCommit)
```

<a id="sym-1597362"></a>

## FVulkanCommandListContext::FVulkanCommandListContext

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 275 · function

```
FVulkanCommandListContext::FVulkanCommandListContext(FVulkanDevice & InDevice,ERHIPipeline InPipeline,bool bInImmediate)
```

AST · строки 275–291

```
276 Инициализирует — : FVulkanContextCommon(InDevice, *InDevice.GetQueue(InPipeline), EVulkanCommandBufferType::Primary) , RHIPipeline(InPipeline) , bSupportsBreadcrumbs(GRHIGlobals.SupportsTimestampRenderQueries) , bImmediate(bInImmediate)
282 Записывает в PendingGfxState значение new FVulkanPendingGfxState(Device)
283 Записывает в PendingComputeState значение new FVulkanPendingComputeState(Device)
285 Вызывает StaticUniformBuffers.AddZeroed(FUniformBufferStaticSlotRegistry::Get().GetSlotCount())
287 Если (InDevice.GetOptionalExtensions().HasKHRDynamicRendering)
289   Записывает в CurrentDynamicRenderingInfo значение new FVulkanDynamicRenderingInfo
```

<a id="sym-1597363"></a>

## FVulkanCommandListContext::FVulkanCommandListContext

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 293 · function

```
FVulkanCommandListContext::FVulkanCommandListContext(FVulkanDevice & InDevice,FVulkanParallelRenderPassInfo * InParallelRenderPassInfo)
```

AST · строки 293–306

```
294 Инициализирует — : FVulkanContextCommon(InDevice, *InDevice.GetQueue(ERHIPipeline::Graphics), InDevice.GetOptionalExtensions().HasKHRDynamicRendering ? EVulkanCommandBufferType::Parallel : EVulkanCommandBufferType::Secondary) , RHIPipeline(ERHIPipeline::Graphics) , bSupportsBreadcrumbs(false) , bImmediate(false) , CurrentParallelRenderPassInfo(InParallelRenderPassInfo)
300 Вызывает checkf(CurrentParallelRenderPassInfo, TEXT("Secondary command buffers should be created with a FVulkanParallelRenderPassInfo."))
303 Записывает в PendingGfxState значение new FVulkanPendingGfxState(Device)
305 Вызывает StaticUniformBuffers.AddZeroed(FUniformBufferStaticSlotRegistry::Get().GetSlotCount())
```

<a id="sym-1597364"></a>

## FVulkanCommandListContext::NotifyDeletedRenderTarget

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 308 · function

```
void FVulkanCommandListContext::NotifyDeletedRenderTarget(VkImage Image)
```

AST · строки 308–314

```
310 Если (CurrentFramebuffer && CurrentFramebuffer->ContainsRenderTarget(Image))
312   Записывает в CurrentFramebuffer значение nullptr
```

<a id="sym-1597365"></a>

## FVulkanCommandListContext::ReleasePendingState

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 317 · function

```
void FVulkanCommandListContext::ReleasePendingState()
```

AST · строки 317–330

```
319 Операция — delete PendingGfxState
320 Записывает в PendingGfxState значение nullptr
322 Операция — delete PendingComputeState
323 Записывает в PendingComputeState значение nullptr
325 Если (CurrentDynamicRenderingInfo)
327   Операция — delete CurrentDynamicRenderingInfo
328   Записывает в CurrentDynamicRenderingInfo значение nullptr
```

<a id="sym-1597366"></a>

## FVulkanCommandListContext::~FVulkanCommandListContext

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 332 · function

```
FVulkanCommandListContext::~FVulkanCommandListContext()
```

Передаёт управление ReleasePendingState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает ReleasePendingState()
```

<a id="sym-1597367"></a>

## FVulkanCommandListContext::FillDynamicRenderingInfo

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 337 · function

```
void FVulkanCommandListContext::FillDynamicRenderingInfo(const FRHIRenderPassInfo & InRenderPassInfo,FVulkanDynamicRenderingInfo & OutRenderingInfo)
```

AST · строки 337–577

```
339 Объявляет — VkRenderingInfo& RenderingInfo = OutRenderingInfo.RenderingInfo;
340 Вызывает ZeroVulkanStruct(RenderingInfo, VK_STRUCTURE_TYPE_RENDERING_INFO)
342 Объявляет — TStaticArray<VkRenderingAttachmentInfo, MaxSimultaneousRenderTargets>& ColorAttachmentInfos = OutRenderingInfo.ColorAttachmentInfos;
343 Объявляет — VkRenderingAttachmentInfo& DepthAttachmentInfo = OutRenderingInfo.DepthAttachmentInfo;
344 Объявляет — VkRenderingAttachmentInfo& StencilAttachmentInfo = OutRenderingInfo.StencilAttachmentInfo;
345 Объявляет — VkRenderingFragmentShadingRateAttachmentInfoKHR& FragmentShadingRateAttachmentInfo = OutRenderingInfo.FragmentShadingRateAttachmentInfo;
347 Объявляет — uint32 NumSamples = 0;
348 Объявляет — uint32 MipIndex = 0;
349 Объявляет — uint32 NumLayers = 0;
351 Вызывает FMemory::Memzero(OutRenderingInfo.ColorAttachmentViews)
352 Записывает в OutRenderingInfo.PartialDepthAttachmentView значение nullptr
356 Объявляет — const bool bHasCustomResolveSubpass = (InRenderPassInfo.SubpassHint == ESubpassHint::CustomResolveSubpass);
358 Объявляет — const int32 NumColorRenderTargets = InRenderPassInfo.GetNumColorRenderTargets();
359 Если (NumColorRenderTargets)
361   Записывает в RenderingInfo.colorAttachmentCount значение NumColorRenderTargets
362   Записывает в RenderingInfo.pColorAttachments значение ColorAttachmentInfos.GetData()
364   Цикл — for (int32 Index = 0; Index < NumColorRenderTargets; ++Index)
366     Объявляет — const FRHIRenderPassInfo::FColorEntry& ColorEntry = InRenderPassInfo.ColorRenderTargets[Index];
368     Объявляет — VkRenderingAttachmentInfo& AttachmentInfo = ColorAttachmentInfos[Index];
369     Вызывает ZeroVulkanStruct(AttachmentInfo, VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO)
371     Объявляет — FVulkanTexture* Texture = ResourceCast(ColorEntry.RenderTarget);
372     Вызывает check(Texture)
373     Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
375     Объявляет — VkExtent2D& Extent = RenderingInfo.renderArea.extent;
376     Объявляет — const uint32 ExtentWidth = FMath::Max(1, TextureDesc.Extent.X >> ColorEntry.MipIndex);
377     Вызывает ensure((Extent.width == 0) || (Extent.width == ExtentWidth))
378     Записывает в Extent.width значение ExtentWidth
379     Объявляет — const uint32 ExtentHeight = FMath::Max(1, TextureDesc.Extent.Y >> ColorEntry.MipIndex);
380     Вызывает ensure((Extent.height == 0) || (Extent.height == ExtentHeight))
381     Записывает в Extent.height значение ExtentHeight
383     Записывает в NumLayers значение TextureDesc.Depth
385     Записывает в AttachmentInfo.imageLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
386     Записывает в AttachmentInfo.loadOp значение RenderTargetLoadActionToVulkan(GetLoadAction(ColorEntry.Action))
387     Записывает в AttachmentInfo.storeOp значение RenderTargetStoreActionToVulkan(GetStoreAction(ColorEntry.Action))
388     Вызывает ensure(!EnumHasAnyFlags(TextureDesc.Flags, TexCreate_Memoryless) || (AttachmentInfo.storeOp == VK_ATTACHMENT_STORE_OP_DONT_CARE))
390     Если (AttachmentInfo.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR)
392       Объявляет — const FLinearColor ClearColor = Texture->HasClearValue() ? Texture->GetClearColor() : FLinearColor::Black;
393       Записывает в AttachmentInfo.clearValue.color.float32[0] значение ClearColor.R
394       Записывает в AttachmentInfo.clearValue.color.float32[1] значение ClearColor.G
395       Записывает в AttachmentInfo.clearValue.color.float32[2] значение ClearColor.B
396       Записывает в AttachmentInfo.clearValue.color.float32[3] значение ClearColor.A
399     Записывает в MipIndex значение ColorEntry.MipIndex
400     Объявляет — FVulkanView* View = FVulkanFramebuffer::GetColorRenderTargetViewDesc(Texture, MipIndex, ColorEntry.ArraySlice, InRenderPassInfo.MultiViewCount, NumLayers);
401     Записывает в AttachmentInfo.imageView значение View->GetTextureView().View
403     Вызывает ensure(!NumSamples || (NumSamples == ColorEntry.RenderTarget->GetNumSamples()) || bHasCustomResolveSubpass)
404     Записывает в NumSamples значение ColorEntry.RenderTarget->GetNumSamples()
406     Объявляет — const bool bCustomResolveAttachment = (Index == (NumColorRenderTargets - 1)) && bHasCustomResolveSubpass;
407     Объявляет — const VkSampleCountFlagBits Samples = bCustomResolveAttachment ? VK_SAMPLE_COUNT_1_BIT : static_cast<VkSampleCountFlagBits>(NumSamples);
408     Если ((Samples > VK_SAMPLE_COUNT_1_BIT) && ColorEntry.ResolveTarget)
410       Объявляет — FVulkanTexture* ResolveTexture = ResourceCast(ColorEntry.ResolveTarget);
411       Если (FVulkanView* ResolveView = FVulkanFramebuffer::GetColorResolveTargetViewDesc(ResolveTexture, MipIndex, ColorEntry.ArraySlice))
413         Записывает в AttachmentInfo.resolveMode значение IsInteger(TextureDesc.Format) ? VK_RESOLVE_MODE_SAMPLE_ZERO_BIT : VK_RESOLVE_MODE_AVERAGE_BIT
414         Записывает в AttachmentInfo.resolveImageLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
415         Записывает в AttachmentInfo.resolveImageView значение ResolveView->GetTextureView().View
419     Записывает в OutRenderingInfo.ColorAttachmentViews[Index] значение View
423 Если (InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget)
425   Объявляет — VkImageLayout CurrentDepthLayout = VK_IMAGE_LAYOUT_UNDEFINED;
426   Объявляет — VkImageLayout CurrentStencilLayout = VK_IMAGE_LAYOUT_UNDEFINED;
427   Вызывает ExtractDepthStencilLayouts(InRenderPassInfo, CurrentDepthLayout, CurrentStencilLayout)
429   Объявляет — FVulkanTexture* Texture = ResourceCast(InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget);
430   Вызывает check(Texture)
431   Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
432   Вызывает check(IsDepthOrStencilFormat(TextureDesc.Format))
434   Записывает в OutRenderingInfo.PartialDepthAttachmentView значение Texture->PartialView
436   Объявляет — VkExtent2D& Extent = RenderingInfo.renderArea.extent;
437   Записывает в Extent.width значение (Extent.width == 0) ? TextureDesc.Extent.X : FMath::Min<int32>(Extent.width, TextureDesc.Extent.X)
438   Записывает в Extent.height значение (Extent.height == 0) ? TextureDesc.Extent.Y : FMath::Min<int32>(Extent.height, TextureDesc.Extent.Y)
439   Записывает в NumLayers значение (NumLayers == 0) ? Texture->GetNumberOfArrayLevels() : NumLayers
441   Объявляет — FVulkanView* DepthView = nullptr;
442   Объявляет — bool bIsDepthStore = false;
443   Если (InRenderPassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingDepth())
445     Вызывает ZeroVulkanStruct(DepthAttachmentInfo, VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO)
446     Записывает в RenderingInfo.pDepthAttachment значение &DepthAttachmentInfo
447     Если (Texture->HasClearValue())
449       Вызывает Texture->GetDepthStencilClearValue(DepthAttachmentInfo.clearValue.depthStencil.depth, DepthAttachmentInfo.clearValue.depthStencil.stencil)
455     Если (CurrentDepthLayout != VK_IMAGE_LAYOUT_UNDEFINED)
457       Записывает в DepthAttachmentInfo.imageLayout значение CurrentDepthLayout
458       Записывает в DepthAttachmentInfo.loadOp значение RenderTargetLoadActionToVulkan(GetLoadAction(GetDepthActions(InRenderPassInfo.DepthStencilRenderTarget.Action)))
459       Записывает в DepthAttachmentInfo.storeOp значение RenderTargetStoreActionToVulkan(GetStoreAction(GetDepthActions(InRenderPassInfo.DepthStencilRenderTarget.Action)))
460       Вызывает ensure(!EnumHasAnyFlags(TextureDesc.Flags, TexCreate_Memoryless) || (DepthAttachmentInfo.storeOp == VK_ATTACHMENT_STORE_OP_DONT_CARE))
462       Записывает в bIsDepthStore значение (DepthAttachmentInfo.storeOp == VK_ATTACHMENT_STORE_OP_STORE)
464     Иначе
467       Записывает в DepthAttachmentInfo.imageLayout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
468       Записывает в DepthAttachmentInfo.loadOp значение VK_ATTACHMENT_LOAD_OP_NONE
469       Записывает в DepthAttachmentInfo.storeOp значение VK_ATTACHMENT_STORE_OP_NONE
472     Записывает в DepthView значение FVulkanFramebuffer::GetDepthStencilTargetViewDesc(Texture, NumColorRenderTargets, MipIndex, InRenderPassInfo.MultiViewCount, NumLayers)
473     Записывает в DepthAttachmentInfo.imageView значение DepthView->GetTextureView().View
476   Объявляет — bool bIsStencilStore = false;
477   Если (InRenderPassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingStencil() && IsStencilFormat(TextureDesc.Format))
479     Вызывает ZeroVulkanStruct(StencilAttachmentInfo, VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO)
480     Записывает в RenderingInfo.pStencilAttachment значение &StencilAttachmentInfo
481     Если (Texture->HasClearValue())
483       Вызывает Texture->GetDepthStencilClearValue(StencilAttachmentInfo.clearValue.depthStencil.depth, StencilAttachmentInfo.clearValue.depthStencil.stencil)
486     Если (CurrentStencilLayout != VK_IMAGE_LAYOUT_UNDEFINED)
488       Записывает в StencilAttachmentInfo.imageLayout значение CurrentStencilLayout
489       Записывает в StencilAttachmentInfo.loadOp значение RenderTargetLoadActionToVulkan(GetLoadAction(GetStencilActions(InRenderPassInfo.DepthStencilRenderTarget.Action)))
490       Записывает в StencilAttachmentInfo.storeOp значение RenderTargetStoreActionToVulkan(GetStoreAction(GetStencilActions(InRenderPassInfo.DepthStencilRenderTarget.Action)))
492       Записывает в bIsStencilStore значение (StencilAttachmentInfo.storeOp == VK_ATTACHMENT_STORE_OP_STORE)
494     Иначе
497       Записывает в StencilAttachmentInfo.imageLayout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
498       Записывает в StencilAttachmentInfo.loadOp значение VK_ATTACHMENT_LOAD_OP_NONE
499       Записывает в StencilAttachmentInfo.storeOp значение VK_ATTACHMENT_STORE_OP_NONE
502     Если (!DepthView)
504       Записывает в DepthView значение FVulkanFramebuffer::GetDepthStencilTargetViewDesc(Texture, NumColorRenderTargets, MipIndex, InRenderPassInfo.MultiViewCount, NumLayers)
506     Записывает в StencilAttachmentInfo.imageView значение DepthView->GetTextureView().View
509   Если (FVulkanPlatform::RequiresDepthStencilFullWrite() && VKHasAllFlags(Texture->GetFullAspectMask(), (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT)) && (bIsDepthStore || bIsStencilStore))
514     Записывает в DepthAttachmentInfo.storeOp значение VK_ATTACHMENT_STORE_OP_STORE
515     Записывает в StencilAttachmentInfo.storeOp значение VK_ATTACHMENT_STORE_OP_STORE
519   Вызывает ensure(!NumSamples || (NumSamples == InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget->GetNumSamples()) || bHasCustomResolveSubpass)
520   Записывает в NumSamples значение InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget->GetNumSamples()
521   Объявляет — const VkSampleCountFlagBits Samples = static_cast<VkSampleCountFlagBits>(NumSamples);
523   Если (GRHISupportsDepthStencilResolve && (Samples > VK_SAMPLE_COUNT_1_BIT) && InRenderPassInfo.DepthStencilRenderTarget.ResolveTarget)
525     Объявляет — FVulkanTexture* ResolveTexture = ResourceCast(InRenderPassInfo.DepthStencilRenderTarget.ResolveTarget);
527     Если (FVulkanView* ResolveView = FVulkanFramebuffer::GetDepthStencilResolveTargetViewDesc(ResolveTexture, MipIndex))
529       Записывает в DepthAttachmentInfo.resolveMode значение VK_RESOLVE_MODE_SAMPLE_ZERO_BIT
530       Записывает в DepthAttachmentInfo.resolveImageLayout значение CurrentDepthLayout
531       Записывает в DepthAttachmentInfo.imageView значение ResolveView->GetTextureView().View
532       Записывает в StencilAttachmentInfo.resolveMode значение VK_RESOLVE_MODE_SAMPLE_ZERO_BIT
533       Записывает в StencilAttachmentInfo.resolveImageLayout значение CurrentStencilLayout
534       Записывает в StencilAttachmentInfo.imageView значение ResolveView->GetTextureView().View
539 Если ((NumColorRenderTargets == 0) && !RenderingInfo.pDepthAttachment && !RenderingInfo.pStencilAttachment)
542   Объявляет — VkExtent2D& Extent = RenderingInfo.renderArea.extent;
543   Записывает в Extent.width значение InRenderPassInfo.ResolveRect.X2 - InRenderPassInfo.ResolveRect.X1
544   Записывает в Extent.height значение InRenderPassInfo.ResolveRect.Y2 - InRenderPassInfo.ResolveRect.Y1
545   Записывает в NumLayers значение 1
547   Объявляет — VkOffset2D& Offset = RenderingInfo.renderArea.offset;
548   Записывает в Offset.x значение InRenderPassInfo.ResolveRect.X1
549   Записывает в Offset.y значение InRenderPassInfo.ResolveRect.Y1
552 Если (GRHISupportsAttachmentVariableRateShading && InRenderPassInfo.ShadingRateTexture)
554   Вызывает ZeroVulkanStruct(FragmentShadingRateAttachmentInfo, VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_INFO_EXT)
555   Записывает в RenderingInfo.pNext значение &FragmentShadingRateAttachmentInfo
557   Объявляет — FVulkanTexture* Texture = ResourceCast(InRenderPassInfo.ShadingRateTexture);
558   Вызывает check(Texture->GetFormat() == GRHIVariableRateShadingImageFormat)
559   Объявляет — FVulkanView* View = FVulkanFramebuffer::GetFragmentDensityAttachmentViewDesc(Texture, MipIndex);
560   Записывает в FragmentShadingRateAttachmentInfo.imageView значение View->GetTextureView().View
562   Если (ValidateShadingRateDataType())
564     Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
566       Записывает в FragmentShadingRateAttachmentInfo.imageLayout значение VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
568     Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
570       Записывает в FragmentShadingRateAttachmentInfo.imageLayout значение VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
575 Записывает в RenderingInfo.viewMask значение (0b1 << InRenderPassInfo.MultiViewCount) - 1
576 Записывает в RenderingInfo.layerCount значение NumLayers
```

<a id="sym-1597368"></a>

## FVulkanCommandListContext::RHIBeginParallelRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 580 · function

```
void FVulkanCommandListContext::RHIBeginParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> InInfo,const TCHAR * InName)
```

AST · строки 580–603

```
582 Вызывает checkf(CurrentParallelRenderPassInfo == nullptr, TEXT("There is already a parallel render pass in progress!"))
583 Записывает в CurrentParallelRenderPassInfo значение new FVulkanParallelRenderPassInfo()
585 Если (Device.GetOptionalExtensions().HasKHRDynamicRendering)
587   Вызывает check(InInfo->NumOcclusionQueries == 0)
588   Записывает в RenderPassInfo значение *InInfo
590   Записывает в CurrentParallelRenderPassInfo->DynamicRenderingInfo значение MakeUnique<FVulkanDynamicRenderingInfo>()
591   Вызывает FillDynamicRenderingInfo(*InInfo.Get(), *CurrentParallelRenderPassInfo->DynamicRenderingInfo)
594   Записывает в CurrentParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo.flags значение VK_RENDERING_RESUMING_BIT | VK_RENDERING_SUSPENDING_BIT
596 Иначе
598   Вызывает RHIBeginRenderPass(*InInfo.Get(), InName)
599   Записывает в CurrentParallelRenderPassInfo->RenderPassHandle значение CurrentRenderPass->GetHandle()
602 Записывает в InInfo->RHIPlatformData значение CurrentParallelRenderPassInfo
```

<a id="sym-1597369"></a>

## FVulkanCommandListContext::RHIEndParallelRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 605 · function

```
void FVulkanCommandListContext::RHIEndParallelRenderPass()
```

AST · строки 605–669

```
607 Если (!CurrentParallelRenderPassInfo->SecondaryPayloads.IsEmpty())
610   Объявляет — FVulkanPayload* MergedPayload = CurrentParallelRenderPassInfo->SecondaryPayloads[0];
611   Цикл — for (int32 Index = 1; Index < CurrentParallelRenderPassInfo->SecondaryPayloads.Num(); ++Index)
613     Объявляет — FVulkanPayload* OtherPayload = CurrentParallelRenderPassInfo->SecondaryPayloads[Index];
614     Вызывает MergedPayload->Merge(*OtherPayload)
615     Операция — delete OtherPayload
617   Вызывает CurrentParallelRenderPassInfo->SecondaryPayloads.Reset()
619   Если (Device.GetOptionalExtensions().HasKHRDynamicRendering)
622     Если (VKHasAllFlags(MergedPayload->CommandBuffers[0]->LastDynamicRenderingFlags, VK_RENDERING_RESUMING_BIT))
624       Цикл — for (int32 Index = 1; Index < MergedPayload->CommandBuffers.Num(); ++Index)
626         Если (!VKHasAllFlags(MergedPayload->CommandBuffers[Index]->LastDynamicRenderingFlags, VK_RENDERING_RESUMING_BIT))
628           Вызывает MergedPayload->CommandBuffers.Swap(0, Index)
629           Выходит из ближайшего цикла или switch — break;
635     Объявляет — const bool bNeedsResume = VKHasAllFlags(MergedPayload->CommandBuffers.Last()->LastDynamicRenderingFlags, VK_RENDERING_SUSPENDING_BIT);
636     Записывает в CurrentParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo.flags значение VK_RENDERING_RESUMING_BIT
637     Объявляет — VkRenderingInfo* NeedsResumeInfo = bNeedsResume ? &CurrentParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo : nullptr;
640     Вызывает AppendParallelRenderPayload(MergedPayload, NeedsResumeInfo)
642   Иначе
644     Объявляет — FVulkanPayload& ParentPayload = GetPayload(EPhase::Execute);
645     Объявляет — FVulkanCommandBuffer& ParentCommandBuffer = GetCommandBuffer();
647     Объявляет — TArray<VkCommandBuffer> CommandBufferHandles;
648     Вызывает CommandBufferHandles.Reserve(MergedPayload->CommandBuffers.Num())
649     Перебор — for (FVulkanCommandBuffer* SecondaryCommandBuffer : MergedPayload->CommandBuffers)
651       Вызывает CommandBufferHandles.Add(SecondaryCommandBuffer->GetHandle())
653     Вызывает ParentCommandBuffer.ExecutedSecondaryCommandBuffers.Append(MoveTemp(MergedPayload->CommandBuffers))
655     Вызывает VulkanRHI::vkCmdExecuteCommands(ParentCommandBuffer.GetHandle(), CommandBufferHandles.Num(), CommandBufferHandles.GetData())
657     Вызывает ParentPayload.Merge(*MergedPayload)
658     Операция — delete MergedPayload
662 Если (!Device.GetOptionalExtensions().HasKHRDynamicRendering)
664   Вызывает RHIEndRenderPass()
667 Операция — delete CurrentParallelRenderPassInfo
668 Записывает в CurrentParallelRenderPassInfo значение nullptr
```

<a id="sym-1597370"></a>

## FVulkanCommandListContext::Finalize

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 671 · function

```
void FVulkanCommandListContext::Finalize(TArray<FVulkanPayload * > & OutPayloads)
```

AST · строки 671–687

```
673 Вызывает FlushProfilerStats()
675 Если (CurrentDescriptorPoolSetContainer)
677   Вызывает GetPayload(EPhase::Signal).DescriptorPoolSetContainers.Add(CurrentDescriptorPoolSetContainer)
678   Записывает в CurrentDescriptorPoolSetContainer значение nullptr
679   Вызывает TypedDescriptorPoolSets.Reset()
681 Иначе
683   Вызывает check(TypedDescriptorPoolSets.Num() == 0)
686 Вызывает FVulkanContextCommon::Finalize(OutPayloads)
```

<a id="sym-1597371"></a>

## FVulkanCommandListContext::AcquirePoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 691 · function

```
void FVulkanCommandListContext::AcquirePoolSetContainer()
```

AST · строки 691–698

```
693 Если (!CurrentDescriptorPoolSetContainer)
695   Записывает в CurrentDescriptorPoolSetContainer значение &Device.GetDescriptorPoolsManager().AcquirePoolSetContainer()
696   Вызывает ensure(TypedDescriptorPoolSets.Num() == 0)
```

<a id="sym-1597372"></a>

## FVulkanCommandListContext::AcquirePoolSetAndDescriptorsIfNeeded

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 700 · function

```
bool FVulkanCommandListContext::AcquirePoolSetAndDescriptorsIfNeeded(const FVulkanDescriptorSetsLayout & Layout,bool bNeedDescriptors,VkDescriptorSet * OutDescriptors)
```

AST · строки 700–719

```
702 Вызывает AcquirePoolSetContainer()
704 Объявляет — const uint32 Hash = VULKAN_HASH_POOLS_WITH_TYPES_USAGE_ID ? Layout.GetTypesUsageID() : GetTypeHash(Layout);
705 Объявляет — FVulkanTypedDescriptorPoolSet*& FoundTypedSet = TypedDescriptorPoolSets.FindOrAdd(Hash);
707 Если (!FoundTypedSet)
709   Записывает в FoundTypedSet значение CurrentDescriptorPoolSetContainer->AcquireTypedPoolSet(Layout)
710   Записывает в bNeedDescriptors значение true
713 Если (bNeedDescriptors)
715   Возвращает FoundTypedSet->AllocateDescriptorSets(Layout, OutDescriptors)
718 Возвращает false
```

<a id="sym-1597373"></a>

## FVulkanCommandListContext::ApplyShaderBindingLayout

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 721 · function

```
void FVulkanCommandListContext::ApplyShaderBindingLayout()
```

AST · строки 721–743

```
723 Если (ShaderBindingLayout && ShaderBindingLayout->GetNumUniformBufferEntries())
725   Вызывает checkf(Device.GetBindlessDescriptorManager()->IsSupported(), TEXT("Static uniform buffer require bindless."))
727   Объявляет — TArray<uint32> UBBindlessIndices;
728   Вызывает UBBindlessIndices.SetNum(ShaderBindingLayout->GetNumUniformBufferEntries())
729   Цикл — for (uint32 Index = 0; Index < ShaderBindingLayout->GetNumUniformBufferEntries(); ++Index)
731     Вызывает checkf(StaticUniformBuffers[Index], TEXT("Missing static uniform buffer for shader binding layout (%s)."), *ShaderBindingLayout->GetUniformBufferEntry(Index).LayoutName)
734     Объявляет — FVulkanUniformBuffer* StaticUniformBuffer = ResourceCast(StaticUniformBuffers[Index]);
735     Объявляет — const FRHIDescriptorHandle BindlessHandle = StaticUniformBuffer->GetBindlessHandle();
736     Вызывает check(BindlessHandle.IsValid())
738     Записывает в UBBindlessIndices[Index] значение BindlessHandle.GetIndex()
741   Вызывает GetCommandBuffer().SetStaticUniformBufferPushConstants(UBBindlessIndices)
```

<a id="sym-1597374"></a>

## FVulkanCommandListContext::InsertEndFrameDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 748 · function

```
void FVulkanCommandListContext::InsertEndFrameDebugLabel()
```

AST · строки 748–765

```
750 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
751   Если (auto CmdDbgInsertLabel = Device.GetCmdInsertDebugLabel())
753     Объявляет — FTCHARToUTF8 Converter(TEXT("vr-marker,frame_end,type,application"));
754     Объявляет — VkDebugUtilsLabelEXT Label;
755     Вызывает ZeroVulkanStruct(Label, VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT)
756     Записывает в Label.pLabelName значение Converter.Get()
757     Объявляет — const FLinearColor LColor = FLinearColor::Blue;
758     Записывает в Label.color[0] значение LColor.R
759     Записывает в Label.color[1] значение LColor.G
760     Записывает в Label.color[2] значение LColor.B
761     Записывает в Label.color[3] значение LColor.A
762     Вызывает CmdDbgInsertLabel(GetCommandBuffer().GetHandle(), &Label)
```

<a id="sym-1597375"></a>

## FVulkanUploadContext::DestroyPool

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 769 · function

```
void FVulkanUploadContext::DestroyPool()
```

AST · строки 769–775

```
771 Цикл с условием — while (FVulkanUploadContext* Context = FVulkanUploadContext::Pool.Pop())
773   Операция — delete Context
```

<a id="sym-1597376"></a>

## FVulkanUploadContext::FVulkanUploadContext

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 778 · function

```
FVulkanUploadContext::FVulkanUploadContext(FVulkanDevice & InDevice,FVulkanQueue & InQueue)
```

AST · строки 778–782

```
779 Инициализирует — : FVulkanContextCommon(InDevice, InQueue, EVulkanCommandBufferType::Primary)
780 Пустое тело функции.
```

<a id="sym-1597377"></a>

## FVulkanUploadContext::~FVulkanUploadContext

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 783 · function

```
FVulkanUploadContext::~FVulkanUploadContext()
```

AST · строки 783–786

```
784 Пустое тело функции.
```

<a id="sym-1597378"></a>

## FVulkanDynamicRHI::RHIGetUploadContext

Source/Runtime/VulkanRHI/Private/VulkanContext.cpp, строка 788 · function

```
IRHIUploadContext * FVulkanDynamicRHI::RHIGetUploadContext()
```

AST · строки 788–797

```
790 Объявляет — FVulkanUploadContext* Context = FVulkanUploadContext::Pool.Pop();
791 Если (!Context)
794   Записывает в Context значение new FVulkanUploadContext(*Device, *Device->GetGraphicsQueue())
796 Возвращает Context
```

<a id="sym-1597379"></a>

## FVulkanContextCommon::FVulkanContextCommon

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 74 · prototype

```
FVulkanContextCommon::FVulkanContextCommon(FVulkanDevice & InDevice,FVulkanQueue & InQueue,EVulkanCommandBufferType InCommandBufferType)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597350)

<a id="sym-1597380"></a>

## FVulkanContextCommon::~FVulkanContextCommon

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 75 · prototype

```
FVulkanContextCommon::~FVulkanContextCommon()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597351)

<a id="sym-1597381"></a>

## FVulkanContextCommon::GetPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 77 · function

```
FVulkanPayload & FVulkanContextCommon::GetPayload(EPhase Phase)
```

Границы Ctags · строки 77–86

```
79 Если (Payloads.Num() == 0 || Phase < CurrentPhase)
81   Вызывает NewPayload()
84 Записывает в CurrentPhase значение Phase
85 Возвращает *Payloads.Last()
```

<a id="sym-1597382"></a>

## FVulkanContextCommon::GetActiveCmdBuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 89 · function

```
FVulkanCommandBuffer * FVulkanContextCommon::GetActiveCmdBuffer()
```

AST · строки 89–92

```
91 Возвращает &GetCommandBuffer()
```

<a id="sym-1597383"></a>

## FVulkanContextCommon::GetCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 94 · function

```
FVulkanCommandBuffer & FVulkanContextCommon::GetCommandBuffer()
```

Границы Ctags · строки 94–105

```
96 Объявляет — FVulkanPayload& Payload = GetPayload(EPhase::Execute);
97 Вызывает checkSlow(Payload.SignalSemaphores.Num() == 0)
99 Если (Payload.CommandBuffers.Num() == 0)
101   Вызывает PrepareNewCommandBuffer(Payload)
104 Возвращает *Payload.CommandBuffers.Last()
```

<a id="sym-1597384"></a>

## FVulkanContextCommon::AddWaitSemaphore

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 107 · function

```
void FVulkanContextCommon::AddWaitSemaphore(VkPipelineStageFlags InWaitFlags,FVulkanSemaphore * InWaitSemaphore)
```

AST · строки 107–110

```
109 Вызывает AddWaitSemaphores(InWaitFlags, MakeArrayView<FVulkanSemaphore*>(&InWaitSemaphore, 1))
```

<a id="sym-1597385"></a>

## FVulkanContextCommon::AddWaitSemaphores

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 111 · function

```
void FVulkanContextCommon::AddWaitSemaphores(VkPipelineStageFlags InWaitFlags,TArrayView<FVulkanSemaphore * > InWaitSemaphores)
```

AST · строки 111–125

```
113 Если (InWaitSemaphores.Num())
115   Объявляет — FVulkanPayload& Payload = GetPayload(EPhase::Wait);
116   Вызывает checkSlow((Payload.CommandBuffers.Num() == 0) && (Payload.SignalSemaphores.Num() == 0))
118   Вызывает Payload.WaitFlags.Reserve(Payload.WaitFlags.Num() + InWaitSemaphores.Num())
119   Цикл — for (int32 Index = 0; Index < InWaitSemaphores.Num(); ++Index)
121     Вызывает Payload.WaitFlags.Add(InWaitFlags)
123   Вызывает Payload.WaitSemaphores.Append(InWaitSemaphores)
```

<a id="sym-1597386"></a>

## FVulkanContextCommon::AddSignalSemaphore

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 127 · function

```
void FVulkanContextCommon::AddSignalSemaphore(FVulkanSemaphore * InSignalSemaphore)
```

AST · строки 127–130

```
129 Вызывает AddSignalSemaphores(MakeArrayView<FVulkanSemaphore*>(&InSignalSemaphore, 1))
```

<a id="sym-1597387"></a>

## FVulkanContextCommon::AddSignalSemaphores

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 131 · function

```
void FVulkanContextCommon::AddSignalSemaphores(TArrayView<FVulkanSemaphore * > InSignalSemaphores)
```

AST · строки 131–138

```
133 Если (InSignalSemaphores.Num())
135   Объявляет — FVulkanPayload& Payload = GetPayload(EPhase::Signal);
136   Вызывает Payload.SignalSemaphores.Append(InSignalSemaphores)
```

<a id="sym-1597388"></a>

## FVulkanContextCommon::Finalize

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 142 · prototype

```
void FVulkanContextCommon::Finalize(TArray<FVulkanPayload * > & OutPayloads)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597355)

Комментарий исходника

```
Complete recording of the current command list set, and appends the resulting
payloads to the given array. Resets the context so new commands can be recorded.
```

<a id="sym-1597389"></a>

## FVulkanContextCommon::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 144 · function

```
VkCommandPool FVulkanContextCommon::GetHandle() const
```

Возвращает результат Pool.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Pool.GetHandle()
```

<a id="sym-1597390"></a>

## FVulkanContextCommon::FreeUnusedCmdBuffers

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 149 · prototype

```
void FVulkanContextCommon::FreeUnusedCmdBuffers(bool bTrimMemory)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597359)

<a id="sym-1597391"></a>

## FVulkanContextCommon::FlushCommands

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 152 · prototype

```
void FVulkanContextCommon::FlushCommands(EVulkanFlushFlags FlushFlags=EVulkanFlushFlags::None)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597356)

Комментарий исходника

```
Should only ne used when we are certain there are no other pending contexts (like UploadContext)
```

<a id="sym-1597392"></a>

## FVulkanContextCommon::SignalSyncPoint

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 159 · function

```
void FVulkanContextCommon::SignalSyncPoint(const FVulkanSyncPointRef & InSync)
```

AST · строки 159–163

```
161 Объявляет — FVulkanPayload& Payload = GetPayload(EPhase::Signal);
162 Вызывает Payload.SyncPoints.Add(InSync)
```

<a id="sym-1597393"></a>

## FVulkanContextCommon::AddPendingSyncPoint

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 166 · function

```
void FVulkanContextCommon::AddPendingSyncPoint(const FVulkanSyncPointRef & InSyncs)
```

Передаёт управление PendingSyncPoints.Add с аргументами InSyncs. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает PendingSyncPoints.Add(InSyncs)
```

<a id="sym-1597394"></a>

## FVulkanContextCommon::AddSubmissionEvent

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 172 · function

```
void FVulkanContextCommon::AddSubmissionEvent(const FGraphEventRef & InEvent)
```

AST · строки 172–176

```
174 Объявляет — FVulkanPayload& Payload = GetPayload(CurrentPhase);
175 Вызывает Payload.SubmissionEvents.Add(InEvent)
```

<a id="sym-1597395"></a>

## FVulkanContextCommon::FlushPendingSyncPoints

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 179 · function

```
void FVulkanContextCommon::FlushPendingSyncPoints()
```

AST · строки 179–187

```
181 Если (PendingSyncPoints.Num())
183   Объявляет — FVulkanPayload& Payload = GetPayload(EPhase::Signal);
184   Вызывает Payload.SyncPoints.Append(PendingSyncPoints)
185   Вызывает PendingSyncPoints.Empty()
```

<a id="sym-1597396"></a>

## FVulkanContextCommon::GetContextSyncPoint

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 190 · function

```
FVulkanSyncPointRef FVulkanContextCommon::GetContextSyncPoint()
```

AST · строки 190–197

```
192 Если (!ContextSyncPoint)
194   Записывает в ContextSyncPoint значение FVulkanSyncPoint::Create(EVulkanSyncPointType::Context, TEXT("VulkanContextSyncPoint"))
196 Возвращает ContextSyncPoint
```

<a id="sym-1597397"></a>

## FVulkanContextCommon::GetQueryPoolArray

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 199 · function

```
TArray<FVulkanQueryPool * > & FVulkanContextCommon::GetQueryPoolArray(EVulkanQueryPoolType Type)
```

Границы Ctags · строки 199–203

```
201 Объявляет — FVulkanPayload& Payload = GetPayload(EPhase::Execute);
202 Возвращает Payload.QueryPools[(int32)Type]
```

<a id="sym-1597398"></a>

## FVulkanContextCommon::GetCurrentTimestampQueryPool

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 205 · function

```
FVulkanQueryPool * FVulkanContextCommon::GetCurrentTimestampQueryPool()
```

AST · строки 205–208

```
207 Возвращает GetCurrentTimestampQueryPool(GetPayload(EPhase::Execute))
```

<a id="sym-1597399"></a>

## FVulkanContextCommon::GetParallelRenderPassInfo

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 210 · function

```
FVulkanParallelRenderPassInfo * FVulkanContextCommon::GetParallelRenderPassInfo()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 210–213

```
212 Возвращает nullptr
```

<a id="sym-1597400"></a>

## FVulkanContextCommon::HandleReservedResourceCommits

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 215 · prototype

```
void FVulkanContextCommon::HandleReservedResourceCommits(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597361)

<a id="sym-1597401"></a>

## FVulkanContextCommon::AppendParallelRenderPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 220 · prototype

```
void FVulkanContextCommon::AppendParallelRenderPayload(FVulkanPayload * ParallelRenderingPayload,VkRenderingInfo * NeedsResumeInfo)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597354)

Комментарий исходника

```
End the current payload, insert the parallel rendering work, and leave context with a valid payload
```

<a id="sym-1597402"></a>

## FVulkanContextCommon::GetCurrentTimestampQueryPool

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 224 · prototype

```
FVulkanQueryPool * FVulkanContextCommon::GetCurrentTimestampQueryPool(FVulkanPayload & Payload)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599570)

<a id="sym-1597403"></a>

## FVulkanContextCommon::PrepareNewCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 225 · prototype

```
void FVulkanContextCommon::PrepareNewCommandBuffer(FVulkanPayload & Payload,bool bAllowTimestamp=true)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597360)

<a id="sym-1597404"></a>

## FVulkanContextCommon::NewPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 226 · prototype

```
void FVulkanContextCommon::NewPayload()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597352)

<a id="sym-1597405"></a>

## FVulkanContextCommon::EndPayload

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 227 · prototype

```
void FVulkanContextCommon::EndPayload()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597353)

<a id="sym-1597406"></a>

## FVulkanCommandListContext::FVulkanCommandListContext

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 248 · prototype

```
FVulkanCommandListContext::FVulkanCommandListContext(FVulkanDevice & InDevice,ERHIPipeline InPipeline,bool bInImmediate)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597362)

<a id="sym-1597407"></a>

## FVulkanCommandListContext::~FVulkanCommandListContext

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 249 · prototype

```
FVulkanCommandListContext::~FVulkanCommandListContext()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597366)

<a id="sym-1597408"></a>

## FVulkanCommandListContext::FVulkanCommandListContext

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 252 · prototype

```
FVulkanCommandListContext::FVulkanCommandListContext(FVulkanDevice & InDevice,FVulkanParallelRenderPassInfo * InParallelRenderPassInfo)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597363)

Комментарий исходника

```
Constructor for parallel render contexts that use secondary command buffers
```

<a id="sym-1597409"></a>

## FVulkanCommandListContext::Get

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 254 · function

```
FVulkanCommandListContext & FVulkanCommandListContext::Get(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 254–257

```
256 Возвращает static_cast<FVulkanCommandListContext&>(RHICmdList.GetContext().GetLowestLevelContext())
```

<a id="sym-1597410"></a>

## FVulkanCommandListContext::IsImmediate

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 259 · function

```
bool FVulkanCommandListContext::IsImmediate() const
```

AST · строки 259–262

```
261 Возвращает bImmediate
```

<a id="sym-1597411"></a>

## FVulkanCommandListContext::GetPipeline

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 264 · function

```
ERHIPipeline FVulkanCommandListContext::GetPipeline() const
```

AST · строки 264–267

```
266 Возвращает RHIPipeline
```

<a id="sym-1597412"></a>

## FVulkanCommandListContext::SetResourcesFromTables

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 269 · prototype

```
void FVulkanCommandListContext::SetResourcesFromTables(const ShaderType * RESTRICT)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597317)

<a id="sym-1597413"></a>

## FVulkanCommandListContext::CommitGraphicsResourceTables

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 270 · prototype

```
void FVulkanCommandListContext::CommitGraphicsResourceTables()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597320)

<a id="sym-1597414"></a>

## FVulkanCommandListContext::CommitComputeResourceTables

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 271 · prototype

```
void FVulkanCommandListContext::CommitComputeResourceTables()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597321)

<a id="sym-1597415"></a>

## FVulkanCommandListContext::RHISetStreamSource

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 273 · prototype

```
void FVulkanCommandListContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597308)

<a id="sym-1597416"></a>

## FVulkanCommandListContext::RHISetViewport

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 274 · prototype

```
void FVulkanCommandListContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600711)

<a id="sym-1597417"></a>

## FVulkanCommandListContext::RHISetStereoViewport

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 275 · prototype

```
void FVulkanCommandListContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600712)

<a id="sym-1597418"></a>

## FVulkanCommandListContext::RHISetScissorRect

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 276 · prototype

```
void FVulkanCommandListContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600714)

<a id="sym-1597419"></a>

## FVulkanCommandListContext::RHISetGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 277 · prototype

```
void FVulkanCommandListContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597330)

<a id="sym-1597420"></a>

## FVulkanCommandListContext::RHISetStaticUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 278 · prototype

```
void FVulkanCommandListContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597326)

<a id="sym-1597421"></a>

## FVulkanCommandListContext::RHISetStaticUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 279 · prototype

```
void FVulkanCommandListContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597327)

<a id="sym-1597422"></a>

## FVulkanCommandListContext::RHISetUniformBufferDynamicOffset

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 280 · prototype

```
void FVulkanCommandListContext::RHISetUniformBufferDynamicOffset(FUniformBufferStaticSlot Slot,uint32 InOffset)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597333)

<a id="sym-1597423"></a>

## FVulkanCommandListContext::RHISetShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 281 · prototype

```
void FVulkanCommandListContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597324)

<a id="sym-1597424"></a>

## FVulkanCommandListContext::RHISetShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 282 · prototype

```
void FVulkanCommandListContext::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597325)

<a id="sym-1597425"></a>

## FVulkanCommandListContext::RHISetStencilRef

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 283 · prototype

```
void FVulkanCommandListContext::RHISetStencilRef(uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597334)

<a id="sym-1597426"></a>

## FVulkanCommandListContext::RHIDrawPrimitive

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 284 · prototype

```
void FVulkanCommandListContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597335)

<a id="sym-1597427"></a>

## FVulkanCommandListContext::RHIDrawPrimitiveIndirect

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 285 · prototype

```
void FVulkanCommandListContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597336)

<a id="sym-1597428"></a>

## FVulkanCommandListContext::RHIDrawIndexedPrimitive

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 286 · prototype

```
void FVulkanCommandListContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597337)

<a id="sym-1597429"></a>

## FVulkanCommandListContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 287 · prototype

```
void FVulkanCommandListContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597338)

<a id="sym-1597430"></a>

## FVulkanCommandListContext::RHIDispatchMeshShader

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 289 · prototype

```
void FVulkanCommandListContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597339)

<a id="sym-1597431"></a>

## FVulkanCommandListContext::RHIDispatchIndirectMeshShader

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 290 · prototype

```
void FVulkanCommandListContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597340)

<a id="sym-1597432"></a>

## FVulkanCommandListContext::RHISetDepthBounds

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 292 · prototype

```
void FVulkanCommandListContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597346)

<a id="sym-1597433"></a>

## FVulkanCommandListContext::RHIBeginBreadcrumbGPU

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 294 · prototype

```
void FVulkanCommandListContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599672)

<a id="sym-1597434"></a>

## FVulkanCommandListContext::RHIEndBreadcrumbGPU

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 295 · prototype

```
void FVulkanCommandListContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599674)

<a id="sym-1597435"></a>

## FVulkanCommandListContext::RHISetComputePipelineState

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 297 · prototype

```
void FVulkanCommandListContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597332)

<a id="sym-1597436"></a>

## FVulkanCommandListContext::RHIDispatchComputeShader

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 298 · prototype

```
void FVulkanCommandListContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597322)

<a id="sym-1597437"></a>

## FVulkanCommandListContext::RHIDispatchIndirectComputeShader

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 299 · prototype

```
void FVulkanCommandListContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597323)

<a id="sym-1597438"></a>

## FVulkanCommandListContext::RHISetMultipleViewports

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 301 · prototype

```
void FVulkanCommandListContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600713)

<a id="sym-1597439"></a>

## FVulkanCommandListContext::RHIClearUAVFloat

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 302 · prototype

```
void FVulkanCommandListContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600546)

<a id="sym-1597440"></a>

## FVulkanCommandListContext::RHIClearUAVUint

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 303 · prototype

```
void FVulkanCommandListContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600547)

<a id="sym-1597441"></a>

## FVulkanCommandListContext::RHICopyTexture

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 304 · prototype

```
void FVulkanCommandListContext::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600512)

<a id="sym-1597442"></a>

## FVulkanCommandListContext::RHICopyBufferRegion

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 305 · prototype

```
void FVulkanCommandListContext::RHICopyBufferRegion(FRHIBuffer * DstBuffer,uint64 DstOffset,FRHIBuffer * SrcBuffer,uint64 SrcOffset,uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600513)

<a id="sym-1597443"></a>

## FVulkanCommandListContext::RHIBeginTransitions

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 306 · prototype

```
void FVulkanCommandListContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596755)

<a id="sym-1597444"></a>

## FVulkanCommandListContext::RHIEndTransitions

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 307 · prototype

```
void FVulkanCommandListContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596756)

<a id="sym-1597445"></a>

## FVulkanCommandListContext::RHICopyToStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 308 · prototype

```
void FVulkanCommandListContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBuffer,FRHIStagingBuffer * DestinationStagingBuffer,uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597347)

<a id="sym-1597446"></a>

## FVulkanCommandListContext::RHIWriteGPUFence

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 309 · prototype

```
void FVulkanCommandListContext::RHIWriteGPUFence(FRHIGPUFence * Fence)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597348)

<a id="sym-1597447"></a>

## FVulkanCommandListContext::RHIBeginRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 312 · prototype

```
void FVulkanCommandListContext::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599567)

Комментарий исходника

```
Render time measurement
```

<a id="sym-1597448"></a>

## FVulkanCommandListContext::RHIEndRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 313 · prototype

```
void FVulkanCommandListContext::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599568)

<a id="sym-1597449"></a>

## FVulkanCommandListContext::FlushProfilerStats

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 315 · function

```
void FVulkanCommandListContext::FlushProfilerStats()
```

AST · строки 315–323

```
318 Если (StatEvent && bSupportsBreadcrumbs)
320   Записывает в GetCommandBuffer().EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FStats>() значение StatEvent
321   Записывает в StatEvent значение {}
```

<a id="sym-1597450"></a>

## FVulkanCommandListContext::Finalize

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 325 · prototype

```
void FVulkanCommandListContext::Finalize(TArray<FVulkanPayload * > & OutPayloads)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597370)

<a id="sym-1597451"></a>

## FVulkanCommandListContext::RHIBeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 327 · prototype

```
void FVulkanCommandListContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599926)

<a id="sym-1597452"></a>

## FVulkanCommandListContext::RHIEndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 328 · prototype

```
void FVulkanCommandListContext::RHIEndRenderPass()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599927)

<a id="sym-1597453"></a>

## FVulkanCommandListContext::RHINextSubpass

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 329 · prototype

```
void FVulkanCommandListContext::RHINextSubpass()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599928)

<a id="sym-1597454"></a>

## FVulkanCommandListContext::RHIBeginParallelRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 331 · prototype

```
void FVulkanCommandListContext::RHIBeginParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597368)

<a id="sym-1597455"></a>

## FVulkanCommandListContext::RHIEndParallelRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 332 · prototype

```
void FVulkanCommandListContext::RHIEndParallelRenderPass()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597369)

<a id="sym-1597456"></a>

## FVulkanCommandListContext::RHICommitShaderBindingTable

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 334 · prototype

```
void FVulkanCommandListContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIBuffer * InlineBindingDataBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599808)

<a id="sym-1597457"></a>

## FVulkanCommandListContext::RHIBindAccelerationStructureMemory

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 335 · prototype

```
void FVulkanCommandListContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599809)

<a id="sym-1597458"></a>

## FVulkanCommandListContext::RHIBuildAccelerationStructures

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 336 · prototype

```
void FVulkanCommandListContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599810)

<a id="sym-1597459"></a>

## FVulkanCommandListContext::RHIBuildAccelerationStructures

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 337 · prototype

```
void FVulkanCommandListContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599811)

<a id="sym-1597460"></a>

## FVulkanCommandListContext::RHIRayTraceDispatch

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 339 · prototype

```
void FVulkanCommandListContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599843)

<a id="sym-1597461"></a>

## FVulkanCommandListContext::RHIRayTraceDispatchIndirect

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 342 · prototype

```
void FVulkanCommandListContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599844)

<a id="sym-1597462"></a>

## FVulkanCommandListContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 346 · prototype

```
void FVulkanCommandListContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599848)

<a id="sym-1597463"></a>

## FVulkanCommandListContext::InsertEndFrameDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 351 · prototype

```
void FVulkanCommandListContext::InsertEndFrameDebugLabel()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597374)

<a id="sym-1597464"></a>

## FVulkanCommandListContext::GetPendingGfxState

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 353 · function

```
FVulkanPendingGfxState * FVulkanCommandListContext::GetPendingGfxState()
```

AST · строки 353–356

```
355 Возвращает PendingGfxState
```

<a id="sym-1597465"></a>

## FVulkanCommandListContext::GetPendingComputeState

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 358 · function

```
FVulkanPendingComputeState * FVulkanCommandListContext::GetPendingComputeState()
```

AST · строки 358–361

```
360 Возвращает PendingComputeState
```

<a id="sym-1597466"></a>

## FVulkanCommandListContext::NotifyDeletedRenderTarget

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 363 · prototype

```
void FVulkanCommandListContext::NotifyDeletedRenderTarget(VkImage Image)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597364)

<a id="sym-1597467"></a>

## FVulkanCommandListContext::GetCurrentRenderPass

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 365 · function

```
FVulkanRenderPass * FVulkanCommandListContext::GetCurrentRenderPass()
```

AST · строки 365–368

```
367 Возвращает CurrentRenderPass
```

<a id="sym-1597468"></a>

## FVulkanCommandListContext::GetCurrentFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 370 · function

```
FVulkanFramebuffer * FVulkanCommandListContext::GetCurrentFramebuffer()
```

AST · строки 370–373

```
372 Возвращает CurrentFramebuffer
```

<a id="sym-1597469"></a>

## FVulkanCommandListContext::BeginRecursiveCommand

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 375 · function

```
void FVulkanCommandListContext::BeginRecursiveCommand()
```

AST · строки 375–378

```
376 Пустое тело функции.
```

<a id="sym-1597470"></a>

## FVulkanCommandListContext::ReleasePendingState

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 380 · prototype

```
void FVulkanCommandListContext::ReleasePendingState()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597365)

<a id="sym-1597471"></a>

## FVulkanCommandListContext::GetCurrentOcclusionQueryPool

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 382 · prototype

```
FVulkanQueryPool * FVulkanCommandListContext::GetCurrentOcclusionQueryPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599569)

<a id="sym-1597472"></a>

## FVulkanCommandListContext::GetParallelRenderPassInfo

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 384 · function

```
FVulkanParallelRenderPassInfo * FVulkanCommandListContext::GetParallelRenderPassInfo()
```

AST · строки 384–387

```
386 Возвращает CurrentParallelRenderPassInfo
```

<a id="sym-1597473"></a>

## FVulkanCommandListContext::SetParallelRenderPassInfo

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 389 · function

```
void FVulkanCommandListContext::SetParallelRenderPassInfo(FVulkanParallelRenderPassInfo * ParallelRenderPassInfo)
```

Выполняет присваивание CurrentParallelRenderPassInfo из ParallelRenderPassInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 389–392

```
391 Записывает в CurrentParallelRenderPassInfo значение ParallelRenderPassInfo
```

<a id="sym-1597474"></a>

## FVulkanCommandListContext::AcquirePoolSetAndDescriptorsIfNeeded

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 394 · prototype

```
bool FVulkanCommandListContext::AcquirePoolSetAndDescriptorsIfNeeded(const class FVulkanDescriptorSetsLayout & Layout,bool bNeedDescriptors,VkDescriptorSet * OutDescriptors)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597372)

<a id="sym-1597475"></a>

## FVulkanCommandListContext::IsSwapchainImage

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 396 · prototype

```
bool FVulkanCommandListContext::IsSwapchainImage(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599924)

<a id="sym-1597476"></a>

## FVulkanCommandListContext::GetSwapChain

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 397 · prototype

```
FVulkanSwapChain * FVulkanCommandListContext::GetSwapChain() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599923)

<a id="sym-1597477"></a>

## FVulkanCommandListContext::PrepareRenderPassForPSOCreation

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 399 · prototype

```
FVulkanRenderPass * FVulkanCommandListContext::PrepareRenderPassForPSOCreation(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599908)

<a id="sym-1597478"></a>

## FVulkanCommandListContext::PrepareRenderPassForPSOCreation

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 400 · prototype

```
FVulkanRenderPass * FVulkanCommandListContext::PrepareRenderPassForPSOCreation(const FVulkanRenderTargetLayout & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599909)

<a id="sym-1597479"></a>

## FVulkanCommandListContext::ApplyShaderBindingLayout

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 402 · prototype

```
void FVulkanCommandListContext::ApplyShaderBindingLayout()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597373)

<a id="sym-1597480"></a>

## FVulkanCommandListContext::ExtractDepthStencilLayouts

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 404 · prototype

```
void FVulkanCommandListContext::ExtractDepthStencilLayouts(const FRHIRenderPassInfo & InInfo,VkImageLayout & OutDepthLayout,VkImageLayout & OutStencilLayout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599925)

<a id="sym-1597481"></a>

## FVulkanCommandListContext::FillDynamicRenderingInfo

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 405 · prototype

```
void FVulkanCommandListContext::FillDynamicRenderingInfo(const FRHIRenderPassInfo & RenderPassInfo,FVulkanDynamicRenderingInfo & OutRenderingInfo)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597367)

<a id="sym-1597482"></a>

## FVulkanCommandListContext::BeginOcclusionQueryBatch

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 411 · prototype

```
void FVulkanCommandListContext::BeginOcclusionQueryBatch(uint32 NumQueriesInBatch,uint32 MultiViewCount)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599553)

<a id="sym-1597483"></a>

## FVulkanCommandListContext::InternalClearMRT

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 433 · prototype

```
void FVulkanCommandListContext::InternalClearMRT(FVulkanCommandBuffer & CommandBuffer,bool bClearColor,int32 NumClearColors,const FLinearColor * ColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597342)

<a id="sym-1597484"></a>

## FVulkanCommandListContext::AcquirePoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 437 · prototype

```
void FVulkanCommandListContext::AcquirePoolSetContainer()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597371)

<a id="sym-1597485"></a>

## FVulkanCommandListContext::GetStaticUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 439 · function

```
const TArray<FRHIUniformBuffer * > & FVulkanCommandListContext::GetStaticUniformBuffers() const
```

Границы Ctags · строки 439–442

```
441 Возвращает StaticUniformBuffers
```

<a id="sym-1597486"></a>

## FVulkanCommandListContext::RHIClearMRT

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 445 · prototype

```
void FVulkanCommandListContext::RHIClearMRT(bool bClearColor,int32 NumClearColors,const FLinearColor * ColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597341)

<a id="sym-1597487"></a>

## FVulkanUploadContext::Get

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 458 · function

```
FVulkanUploadContext & FVulkanUploadContext::Get(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 458–461

```
460 Возвращает static_cast<FVulkanUploadContext&>(RHICmdList.GetUploadContext())
```

<a id="sym-1597488"></a>

## FVulkanUploadContext::FVulkanUploadContext

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 463 · prototype

```
FVulkanUploadContext::FVulkanUploadContext(FVulkanDevice & Device,FVulkanQueue & InQueue)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597376)

<a id="sym-1597489"></a>

## FVulkanUploadContext::~FVulkanUploadContext

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 464 · prototype

```
FVulkanUploadContext::~FVulkanUploadContext()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597377)

<a id="sym-1597490"></a>

## FVulkanUploadContext::DestroyPool

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 467 · prototype

```
void FVulkanUploadContext::DestroyPool()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597375)

<a id="sym-1597491"></a>

## FVulkanContextArray::FVulkanContextArray

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 479 · function

```
FVulkanContextArray::FVulkanContextArray()
```

AST · строки 479–482

```
480 Инициализирует — : TRHIPipelineArray(InPlace, nullptr)
481 Пустое тело функции.
```

<a id="sym-1597492"></a>

## FVulkanContextArray::FVulkanContextArray

Source/Runtime/VulkanRHI/Private/VulkanContext.h, строка 484 · function

```
FVulkanContextArray::FVulkanContextArray(FRHIContextArray const & Contexts)
```

AST · строки 484–492

```
485 Инициализирует — : TRHIPipelineArray(InPlace, nullptr)
487 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
489   Объявляет — IRHIComputeContext* Context = Contexts[Pipeline];
490   Записывает в (*this)[Pipeline] значение Context ? static_cast<FVulkanCommandListContext*>(&Context->GetLowestLevelContext()) : nullptr
```

<a id="sym-1597493"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogVulkanRHI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1597494"></a>

## DebugUtilsCallback

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 33 · function

```
VKAPI_ATTR VkBool32 VKAPI_CALL DebugUtilsCallback(VkDebugUtilsMessageSeverityFlagBitsEXT MsgSeverity,VkDebugUtilsMessageTypeFlagsEXT MsgType,const VkDebugUtilsMessengerCallbackDataEXT * CallbackData,void * UserData)
```

AST · строки 33–182

```
36 Объявляет — const bool bError = (MsgSeverity & VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT) != 0;
37 Объявляет — const bool bWarning = (MsgSeverity & VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT) != 0;
39 Объявляет — const TCHAR* Severity = TEXT("");
40 Если (bError)
42   Вызывает ensure((MsgSeverity & ~VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT) == 0)
43   Записывает в Severity значение TEXT("Error")
45 Иначе
45   Если (bWarning)
47     Вызывает ensure((MsgSeverity & ~VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT) == 0)
48     Записывает в Severity значение TEXT("Warning")
50   Иначе
50     Если (MsgSeverity & VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT)
52       Вызывает ensure((MsgSeverity & ~VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT) == 0)
53       Записывает в Severity значение TEXT("Info")
55     Иначе
55       Если (MsgSeverity & VK_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT)
57         Вызывает ensure((MsgSeverity & ~VK_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT) == 0)
58         Записывает в Severity значение TEXT("Verbose")
61 Операция — enum class EMsgBucket { General, GeneralValidation, PerfValidation, Validation, Perf, Count, }
70 Объявляет — EMsgBucket MsgBucket = EMsgBucket::Count;
71 Объявляет — const TCHAR* Type = TEXT("");
72 Если (MsgType & VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT)
74   Если (MsgType & VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT)
76     Вызывает ensure((MsgType & ~(VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT | VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT)) == 0)
77     Записывает в Type значение TEXT(" General/Validation")
78     Записывает в MsgBucket значение EMsgBucket::GeneralValidation
80   Иначе
82     Вызывает ensure((MsgType & ~VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT) == 0)
83     Записывает в Type значение TEXT(" General")
84     Записывает в MsgBucket значение EMsgBucket::General
87 Иначе
87   Если (MsgType & VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT)
89     Если (MsgType & VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT)
91       Вызывает ensure((MsgType & ~(VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT | VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT)) == 0)
92       Записывает в Type значение TEXT("Perf/Validation")
93       Записывает в MsgBucket значение EMsgBucket::PerfValidation
95     Иначе
97       Вызывает ensure((MsgType & ~VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT) == 0)
98       Записывает в Type значение TEXT("Validation")
99       Записывает в MsgBucket значение EMsgBucket::Validation
102   Иначе
102     Если (MsgType & VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT)
104       Вызывает ensure((MsgType & ~VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT) == 0)
105       Записывает в Type значение TEXT("Perf")
106       Записывает в MsgBucket значение EMsgBucket::Perf
109 Если (!CallbackData->pMessageIdName)
111   Вызывает VULKAN_REPORT_LOG(TEXT("*** [%s:%s(NULL)%d] %s"), Severity, Type, CallbackData->messageIdNumber, ANSI_TO_TCHAR(CallbackData->pMessage))
112   Вызывает ensure(0)
113   Возвращает VK_FALSE
116 Если (!FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "UNASSIGNED-CoreValidation-Shader-OutputNotConsumed") || !FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "Undefined-Value-ShaderOutputNotConsumed") || !FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "Undefined-Value-ShaderOutputNotConsumed-DynamicRendering"))
121   Возвращает VK_FALSE
123 Иначе
123   Если (!FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "VUID-VkSwapchainCreateInfoKHR-imageExtent-01274")|| !FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "VUID-VkSwapchainCreateInfoKHR-pNext-07781"))
127     Возвращает VK_FALSE
129   Иначе
129     Если (!FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "UNASSIGNED-GPU-Assisted Validation Setup Error."))
132       Возвращает VK_FALSE
134     Иначе
134       Если (!FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "VUID-RuntimeSpirv-Fragment-06427"))
138         Возвращает VK_FALSE
140       Иначе
140         Если (!FCStringAnsi::Strcmp(CallbackData->pMessageIdName, "UNASSIGNED-BestPractices-vkCreateDevice-deprecated-extension"))
143           Возвращает VK_FALSE
145         Иначе
145           Если (FCStringAnsi::Strstr(CallbackData->pMessage, "SPV_GOOGLE_hlsl_functionality1") != nullptr)
148             Возвращает VK_FALSE
150           Иначе
150             Если (FCStringAnsi::Strstr(CallbackData->pMessage, "SPV_GOOGLE_user_type") != nullptr)
153               Возвращает VK_FALSE
155             Иначе
155               Если (FCStringAnsi::Strstr(CallbackData->pMessage, "Cannot store to OpTypeImage, OpTypeSampler, OpTypeSampledImage, or OpTypeAccelerationStructure") != nullptr)
159                 Возвращает VK_FALSE
162 Объявляет — static TStaticArray<TSet<uint32>, (int32)EMsgBucket::Count> SeenCodes;
163 Объявляет — bool bUniqueMessages = GCVarUniqueValidationMessages->GetInt() != 0;
164 Объявляет — bool bPrintMessage = true;
165 Объявляет — uint32 CRC = 0;
166 Если (bUniqueMessages)
168   Записывает в CRC значение FCrc::StrCrc32(CallbackData->pMessageIdName)
169   Записывает в bPrintMessage значение !SeenCodes[(int32)MsgBucket].Contains(CRC)
172 Если (bPrintMessage)
174   Вызывает VULKAN_REPORT_LOG(TEXT("*** [%s:%s(%s)] %s"), Severity, Type, ANSI_TO_TCHAR(CallbackData->pMessageIdName), ANSI_TO_TCHAR(CallbackData->pMessage))
175   Если (bUniqueMessages)
177     Вызывает SeenCodes[(int32)MsgBucket].Add(CRC)
181 Возвращает VK_FALSE
```

<a id="sym-1597495"></a>

## FVulkanDynamicRHI::SetupDebugCallbacks

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 184 · function

```
void FVulkanDynamicRHI::SetupDebugCallbacks()
```

AST · строки 184–204

```
186 Если (ActiveDebugLayerExtension == EActiveDebugLayerExtension::DebugUtilsExtension)
188   Объявляет — PFN_vkCreateDebugUtilsMessengerEXT CreateDebugUtilsMessengerEXT = (PFN_vkCreateDebugUtilsMessengerEXT)(void*)VulkanRHI::vkGetInstanceProcAddr(Instance, "vkCreateDebugUtilsMessengerEXT");
189   Если (CreateDebugUtilsMessengerEXT)
191     Объявляет — VkDebugUtilsMessengerCreateInfoEXT CreateInfo;
192     Вызывает ZeroVulkanStruct(CreateInfo, VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT)
194     Объявляет — const int32 CVar = GValidationCvar.GetValueOnRenderThread();
195     Записывает в CreateInfo.messageSeverity значение (CVar >= 1 ? VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT : 0) | (CVar >= 2 ? VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT : 0) | (CVar >= 3 ? VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT : 0)
197     Записывает в CreateInfo.messageType значение (CVar >= 1 ? (VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT | VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT) : 0) | (CVar >= 3 ? VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT : 0)
199     Записывает в CreateInfo.pfnUserCallback значение DebugUtilsCallback
200     Объявляет — VkResult Result = (*CreateDebugUtilsMessengerEXT)(Instance, &CreateInfo, nullptr, &Messenger);
201     Вызывает ensure(Result == VK_SUCCESS)
```

<a id="sym-1597496"></a>

## FVulkanDynamicRHI::RemoveDebugCallbacks

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 206 · function

```
void FVulkanDynamicRHI::RemoveDebugCallbacks()
```

AST · строки 206–216

```
208 Если (Messenger != VK_NULL_HANDLE)
210   Объявляет — PFN_vkDestroyDebugUtilsMessengerEXT DestroyDebugUtilsMessengerEXT = (PFN_vkDestroyDebugUtilsMessengerEXT)(void*)VulkanRHI::vkGetInstanceProcAddr(Instance, "vkDestroyDebugUtilsMessengerEXT");
211   Если (DestroyDebugUtilsMessengerEXT)
213     Вызывает (*DestroyDebugUtilsMessengerEXT)(Instance, Messenger, nullptr)
```

<a id="sym-1597497"></a>

## CaptureCallStack

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 237 · function

```
void CaptureCallStack(FString & OutCallstack,uint32 Delta)
```

AST · строки 237–243

```
239 Объявляет — FScopeLock ScopeLock(&GStackTraceMutex);
240 Записывает в GStackTrace[0] значение 0
241 Вызывает FPlatformStackWalk::StackWalkAndDump(GStackTrace, 65535, 3 + Delta)
242 Записывает в OutCallstack значение ANSI_TO_TCHAR(GStackTrace)
```

<a id="sym-1597498"></a>

## FTrackingImage::Setup

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 270 · function

```
void FTrackingImage::Setup(uint32 NumArrayLayers,uint32 NumMips,VkImageLayout Layout,bool bFromSwapchain)
```

AST · строки 270–292

```
272 Если (bFromSwapchain)
274   Записывает в Info.CreateInfo.arrayLayers значение 1
275   Записывает в Info.CreateInfo.imageType значение VK_IMAGE_TYPE_2D
276   Записывает в Info.CreateInfo.mipLevels значение 1
277   Записывает в Info.bFromSwapchain значение bFromSwapchain
279 Вызывает ensure(NumArrayLayers > 0)
280 Вызывает ensure(NumMips > 0)
281 Вызывает ArrayLayouts.Empty(0)
282 Вызывает ArrayLayouts.AddDefaulted(NumArrayLayers)
283 Цикл — for (uint32 Index = 0; Index < NumArrayLayers; ++Index)
285   Объявляет — TArray<VkImageLayout>& MipLayouts = ArrayLayouts[Index];
286   Вызывает MipLayouts.Empty(0)
287   Цикл — for (uint32 MIndex = 0; MIndex < NumMips; ++MIndex)
289     Вызывает MipLayouts.Add(Layout)
```

<a id="sym-1597499"></a>

## FTrackingImage::Setup

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 294 · function

```
void FTrackingImage::Setup(const VkImageCreateInfo & CreateInfo,bool bFromSwapchain)
```

AST · строки 294–299

```
296 Записывает в Info.CreateInfo значение CreateInfo
297 Записывает в Info.bFromSwapchain значение bFromSwapchain
298 Вызывает Setup(CreateInfo.arrayLayers, CreateInfo.mipLevels, CreateInfo.initialLayout, bFromSwapchain)
```

<a id="sym-1597500"></a>

## BreakOnTrackingImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 307 · function

```
void BreakOnTrackingImage(VkImage InImage)
```

AST · строки 307–313

```
309 Если (GBreakOnTrackImage != VK_NULL_HANDLE)
311   Вызывает ensureAlways(InImage != GBreakOnTrackImage)
```

<a id="sym-1597501"></a>

## DumpTrackImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 314 · function

```
bool DumpTrackImage(VkImage InImage)
```

AST · строки 314–317

```
316 Возвращает (GDumpTrackImage != VK_NULL_HANDLE) && (InImage == GDumpTrackImage)
```

<a id="sym-1597502"></a>

## FindTrackingImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 320 · function

```
VkImage FindTrackingImage(VkImageView InView)
```

AST · строки 320–324

```
322 Объявляет — const auto& Found = GVulkanTrackingImageViews.FindChecked(InView);
323 Возвращает Found.CreateInfo.image
```

<a id="sym-1597503"></a>

## BreakOnTrackingImageView

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 326 · function

```
void BreakOnTrackingImageView(VkImageView InView)
```

AST · строки 326–329

```
328 Вызывает BreakOnTrackingImage(FindTrackingImage(InView))
```

<a id="sym-1597504"></a>

## FindTrackingBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 337 · function

```
VkBuffer FindTrackingBuffer(VkBufferView InView)
```

AST · строки 337–341

```
339 Объявляет — const auto& Found = GVulkanTrackingBufferViews.FindChecked(InView);
340 Возвращает Found.CreateInfo.buffer
```

<a id="sym-1597505"></a>

## ValidationFail

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 344 · function

```
void ValidationFail()
```

Передаёт управление ensure с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает ensure(0)
```

<a id="sym-1597506"></a>

## VulkanRHI::FMutexString::operator +=

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 359 · function

```
FMutexString & VulkanRHI::FMutexString::operator +=(const TCHAR * S)
```

Границы Ctags · строки 359–364

```
361 Объявляет — FScopeLock Lock(&CS);
362 Обновляет Inner операцией += с S
363 Возвращает *this
```

<a id="sym-1597507"></a>

## VulkanRHI::FMutexString::operator +=

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 366 · function

```
FMutexString & VulkanRHI::FMutexString::operator +=(const char * S)
```

Границы Ctags · строки 366–371

```
368 Объявляет — FScopeLock Lock(&CS);
369 Обновляет Inner операцией += с ANSI_TO_TCHAR(S)
370 Возвращает *this
```

<a id="sym-1597508"></a>

## VulkanRHI::FMutexString::operator +=

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 373 · function

```
FMutexString & VulkanRHI::FMutexString::operator +=(const char S)
```

Границы Ctags · строки 373–380

```
375 Объявляет — FScopeLock Lock(&CS);
376 Объявляет — char T[2] = "\0";
377 Записывает в T[0] значение S
378 Обновляет Inner операцией += с ANSI_TO_TCHAR(T)
379 Возвращает *this
```

<a id="sym-1597509"></a>

## VulkanRHI::FMutexString::operator =

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 382 · function

```
FMutexString & VulkanRHI::FMutexString::operator =(TCHAR T)
```

Границы Ctags · строки 382–388

```
384 Объявляет — FScopeLock Lock(&CS);
385 Записывает в Inner значение TEXT("")
386 Обновляет Inner операцией += с T
387 Возвращает *this
```

<a id="sym-1597510"></a>

## VulkanRHI::FMutexString::operator =

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 390 · function

```
FMutexString & VulkanRHI::FMutexString::operator =(const TCHAR * S)
```

Границы Ctags · строки 390–395

```
392 Объявляет — FScopeLock Lock(&CS);
393 Записывает в Inner значение S
394 Возвращает *this
```

<a id="sym-1597511"></a>

## VulkanRHI::FMutexString::operator +=

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 397 · function

```
FMutexString & VulkanRHI::FMutexString::operator +=(const FString & S)
```

Границы Ctags · строки 397–402

```
399 Объявляет — FScopeLock Lock(&CS);
400 Обновляет Inner операцией += с S
401 Возвращает *this
```

<a id="sym-1597512"></a>

## VulkanRHI::FMutexString::Len

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 404 · function

```
int32 VulkanRHI::FMutexString::Len() const
```

AST · строки 404–408

```
406 Объявляет — FScopeLock Lock(&CS);
407 Возвращает Inner.Len()
```

<a id="sym-1597513"></a>

## VulkanRHI::FlushDebugWrapperLog

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 429 · function

```
void VulkanRHI::FlushDebugWrapperLog()
```

AST · строки 429–439

```
431 Если (DebugLog.Len() > 0)
433   Вызывает VULKAN_REPORT_LOG(TEXT("VULKANRHI: %s"), *DebugLog.Inner)
437   Записывает в DebugLog значение TEXT("")
```

<a id="sym-1597514"></a>

## VulkanRHI::HandleFlushWrapperLog

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 441 · function

```
void VulkanRHI::HandleFlushWrapperLog(const TArray<FString> & Args)
```

Передаёт управление FlushDebugWrapperLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597515"></a>

## VulkanRHI::GetPipelineBindPointString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 452 · function

```
FString VulkanRHI::GetPipelineBindPointString(VkPipelineBindPoint BindPoint)
```

AST · строки 452–464

```
454 Выбор ветви — switch (BindPoint)
456   Ветка VK_PIPELINE_BIND_POINT_GRAPHICS
457     Возвращает TEXT("GFX")
458   Ветка VK_PIPELINE_BIND_POINT_COMPUTE
459     Возвращает TEXT("COMPUTE")
460   Ветка default
461     Выходит из ближайшего цикла или switch — break;
463 Возвращает FString::Printf(TEXT("Unknown VkPipelineBindPoint %d"), (int32)BindPoint)
```

<a id="sym-1597516"></a>

## VulkanRHI::GetVkFormatString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 466 · function

```
FString VulkanRHI::GetVkFormatString(VkFormat Format)
```

AST с фрагментами · строки 466–662

```
468 Выбор ветви — switch (Format)
471   Операция — #define VKSWITCHCASE(x) case x: return &TEXT(#x)[10];
472   Вызывает VKSWITCHCASE(VK_FORMAT_UNDEFINED)
473   Вызывает VKSWITCHCASE(VK_FORMAT_R4G4_UNORM_PACK8)
474   Вызывает VKSWITCHCASE(VK_FORMAT_R4G4B4A4_UNORM_PACK16)
475   Вызывает VKSWITCHCASE(VK_FORMAT_B4G4R4A4_UNORM_PACK16)
476   Вызывает VKSWITCHCASE(VK_FORMAT_R5G6B5_UNORM_PACK16)
477   Вызывает VKSWITCHCASE(VK_FORMAT_B5G6R5_UNORM_PACK16)
478   Вызывает VKSWITCHCASE(VK_FORMAT_R5G5B5A1_UNORM_PACK16)
479   Вызывает VKSWITCHCASE(VK_FORMAT_B5G5R5A1_UNORM_PACK16)
480   Вызывает VKSWITCHCASE(VK_FORMAT_A1R5G5B5_UNORM_PACK16)
481   Вызывает VKSWITCHCASE(VK_FORMAT_R8_UNORM)
482   Вызывает VKSWITCHCASE(VK_FORMAT_R8_SNORM)
483   Вызывает VKSWITCHCASE(VK_FORMAT_R8_USCALED)
484   Вызывает VKSWITCHCASE(VK_FORMAT_R8_SSCALED)
485   Вызывает VKSWITCHCASE(VK_FORMAT_R8_UINT)
486   Вызывает VKSWITCHCASE(VK_FORMAT_R8_SINT)
487   Вызывает VKSWITCHCASE(VK_FORMAT_R8_SRGB)
488   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_UNORM)
489   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_SNORM)
490   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_USCALED)
491   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_SSCALED)
492   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_UINT)
493   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_SINT)
494   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8_SRGB)
495   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_UNORM)
496   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_SNORM)
497   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_USCALED)
498   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_SSCALED)
499   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_UINT)
500   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_SINT)
501   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8_SRGB)
502   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_UNORM)
503   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_SNORM)
504   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_USCALED)
505   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_SSCALED)
506   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_UINT)
507   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_SINT)
508   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8_SRGB)
509   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_UNORM)
510   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_SNORM)
511   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_USCALED)
512   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_SSCALED)
513   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_UINT)
514   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_SINT)
515   Вызывает VKSWITCHCASE(VK_FORMAT_R8G8B8A8_SRGB)
516   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_UNORM)
517   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_SNORM)
518   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_USCALED)
519   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_SSCALED)
520   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_UINT)
521   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_SINT)
522   Вызывает VKSWITCHCASE(VK_FORMAT_B8G8R8A8_SRGB)
523   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_UNORM_PACK32)
524   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_SNORM_PACK32)
525   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_USCALED_PACK32)
526   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_SSCALED_PACK32)
527   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_UINT_PACK32)
528   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_SINT_PACK32)
529   Вызывает VKSWITCHCASE(VK_FORMAT_A8B8G8R8_SRGB_PACK32)
530   Вызывает VKSWITCHCASE(VK_FORMAT_A2R10G10B10_UNORM_PACK32)
531   Вызывает VKSWITCHCASE(VK_FORMAT_A2R10G10B10_SNORM_PACK32)
532   Вызывает VKSWITCHCASE(VK_FORMAT_A2R10G10B10_USCALED_PACK32)
533   Вызывает VKSWITCHCASE(VK_FORMAT_A2R10G10B10_SSCALED_PACK32)
534   Вызывает VKSWITCHCASE(VK_FORMAT_A2R10G10B10_UINT_PACK32)
535   Вызывает VKSWITCHCASE(VK_FORMAT_A2R10G10B10_SINT_PACK32)
536   Вызывает VKSWITCHCASE(VK_FORMAT_A2B10G10R10_UNORM_PACK32)
537   Вызывает VKSWITCHCASE(VK_FORMAT_A2B10G10R10_SNORM_PACK32)
538   Вызывает VKSWITCHCASE(VK_FORMAT_A2B10G10R10_USCALED_PACK32)
539   Вызывает VKSWITCHCASE(VK_FORMAT_A2B10G10R10_SSCALED_PACK32)
540   Вызывает VKSWITCHCASE(VK_FORMAT_A2B10G10R10_UINT_PACK32)
541   Вызывает VKSWITCHCASE(VK_FORMAT_A2B10G10R10_SINT_PACK32)
542   Вызывает VKSWITCHCASE(VK_FORMAT_R16_UNORM)
543   Вызывает VKSWITCHCASE(VK_FORMAT_R16_SNORM)
544   Вызывает VKSWITCHCASE(VK_FORMAT_R16_USCALED)
545   Вызывает VKSWITCHCASE(VK_FORMAT_R16_SSCALED)
546   Вызывает VKSWITCHCASE(VK_FORMAT_R16_UINT)
547   Вызывает VKSWITCHCASE(VK_FORMAT_R16_SINT)
548   Вызывает VKSWITCHCASE(VK_FORMAT_R16_SFLOAT)
549   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_UNORM)
550   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_SNORM)
551   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_USCALED)
552   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_SSCALED)
553   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_UINT)
554   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_SINT)
555   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16_SFLOAT)
556   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_UNORM)
557   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_SNORM)
558   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_USCALED)
559   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_SSCALED)
560   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_UINT)
561   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_SINT)
562   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16_SFLOAT)
563   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_UNORM)
564   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_SNORM)
565   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_USCALED)
566   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_SSCALED)
567   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_UINT)
568   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_SINT)
569   Вызывает VKSWITCHCASE(VK_FORMAT_R16G16B16A16_SFLOAT)
570   Вызывает VKSWITCHCASE(VK_FORMAT_R32_UINT)
571   Вызывает VKSWITCHCASE(VK_FORMAT_R32_SINT)
572   Вызывает VKSWITCHCASE(VK_FORMAT_R32_SFLOAT)
573   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32_UINT)
574   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32_SINT)
575   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32_SFLOAT)
576   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32B32_UINT)
577   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32B32_SINT)
578   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32B32_SFLOAT)
579   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32B32A32_UINT)
580   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32B32A32_SINT)
581   Вызывает VKSWITCHCASE(VK_FORMAT_R32G32B32A32_SFLOAT)
582   Вызывает VKSWITCHCASE(VK_FORMAT_R64_UINT)
583   Вызывает VKSWITCHCASE(VK_FORMAT_R64_SINT)
584   Вызывает VKSWITCHCASE(VK_FORMAT_R64_SFLOAT)
585   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64_UINT)
586   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64_SINT)
587   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64_SFLOAT)
588   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64B64_UINT)
589   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64B64_SINT)
590   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64B64_SFLOAT)
591   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64B64A64_UINT)
592   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64B64A64_SINT)
593   Вызывает VKSWITCHCASE(VK_FORMAT_R64G64B64A64_SFLOAT)
594   Вызывает VKSWITCHCASE(VK_FORMAT_B10G11R11_UFLOAT_PACK32)
595   Вызывает VKSWITCHCASE(VK_FORMAT_E5B9G9R9_UFLOAT_PACK32)
596   Вызывает VKSWITCHCASE(VK_FORMAT_D16_UNORM)
597   Вызывает VKSWITCHCASE(VK_FORMAT_X8_D24_UNORM_PACK32)
598   Вызывает VKSWITCHCASE(VK_FORMAT_D32_SFLOAT)
599   Вызывает VKSWITCHCASE(VK_FORMAT_S8_UINT)
600   Вызывает VKSWITCHCASE(VK_FORMAT_D16_UNORM_S8_UINT)
601   Вызывает VKSWITCHCASE(VK_FORMAT_D24_UNORM_S8_UINT)
602   Вызывает VKSWITCHCASE(VK_FORMAT_D32_SFLOAT_S8_UINT)
603   Вызывает VKSWITCHCASE(VK_FORMAT_BC1_RGB_UNORM_BLOCK)
604   Вызывает VKSWITCHCASE(VK_FORMAT_BC1_RGB_SRGB_BLOCK)
605   Вызывает VKSWITCHCASE(VK_FORMAT_BC1_RGBA_UNORM_BLOCK)
606   Вызывает VKSWITCHCASE(VK_FORMAT_BC1_RGBA_SRGB_BLOCK)
607   Вызывает VKSWITCHCASE(VK_FORMAT_BC2_UNORM_BLOCK)
608   Вызывает VKSWITCHCASE(VK_FORMAT_BC2_SRGB_BLOCK)
609   Вызывает VKSWITCHCASE(VK_FORMAT_BC3_UNORM_BLOCK)
610   Вызывает VKSWITCHCASE(VK_FORMAT_BC3_SRGB_BLOCK)
611   Вызывает VKSWITCHCASE(VK_FORMAT_BC4_UNORM_BLOCK)
612   Вызывает VKSWITCHCASE(VK_FORMAT_BC4_SNORM_BLOCK)
613   Вызывает VKSWITCHCASE(VK_FORMAT_BC5_UNORM_BLOCK)
614   Вызывает VKSWITCHCASE(VK_FORMAT_BC5_SNORM_BLOCK)
615   Вызывает VKSWITCHCASE(VK_FORMAT_BC6H_UFLOAT_BLOCK)
616   Вызывает VKSWITCHCASE(VK_FORMAT_BC6H_SFLOAT_BLOCK)
617   Вызывает VKSWITCHCASE(VK_FORMAT_BC7_UNORM_BLOCK)
618   Вызывает VKSWITCHCASE(VK_FORMAT_BC7_SRGB_BLOCK)
619   Вызывает VKSWITCHCASE(VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK)
620   Вызывает VKSWITCHCASE(VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK)
621   Вызывает VKSWITCHCASE(VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK)
622   Вызывает VKSWITCHCASE(VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK)
623   Вызывает VKSWITCHCASE(VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK)
624   Вызывает VKSWITCHCASE(VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK)
625   Вызывает VKSWITCHCASE(VK_FORMAT_EAC_R11_UNORM_BLOCK)
626   Вызывает VKSWITCHCASE(VK_FORMAT_EAC_R11_SNORM_BLOCK)
627   Вызывает VKSWITCHCASE(VK_FORMAT_EAC_R11G11_UNORM_BLOCK)
628   Вызывает VKSWITCHCASE(VK_FORMAT_EAC_R11G11_SNORM_BLOCK)
629   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_4x4_UNORM_BLOCK)
630   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_4x4_SRGB_BLOCK)
631   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_5x4_UNORM_BLOCK)
632   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_5x4_SRGB_BLOCK)
633   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_5x5_UNORM_BLOCK)
634   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_5x5_SRGB_BLOCK)
635   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_6x5_UNORM_BLOCK)
636   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_6x5_SRGB_BLOCK)
637   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_6x6_UNORM_BLOCK)
638   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_6x6_SRGB_BLOCK)
639   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_8x5_UNORM_BLOCK)
640   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_8x5_SRGB_BLOCK)
641   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_8x6_UNORM_BLOCK)
642   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_8x6_SRGB_BLOCK)
643   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_8x8_UNORM_BLOCK)
644   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_8x8_SRGB_BLOCK)
645   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x5_UNORM_BLOCK)
646   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x5_SRGB_BLOCK)
647   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x6_UNORM_BLOCK)
648   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x6_SRGB_BLOCK)
649   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x8_UNORM_BLOCK)
650   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x8_SRGB_BLOCK)
651   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x10_UNORM_BLOCK)
652   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_10x10_SRGB_BLOCK)
653   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_12x10_UNORM_BLOCK)
654   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_12x10_SRGB_BLOCK)
655   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_12x12_UNORM_BLOCK)
656   Вызывает VKSWITCHCASE(VK_FORMAT_ASTC_12x12_SRGB_BLOCK)
657   Операция — #undef VKSWITCHCASE
658   Ветка default
659     Выходит из ближайшего цикла или switch — break;
661 Возвращает FString::Printf(TEXT("Unknown VkFormat %d"), (int32)Format)
```

<a id="sym-1597517"></a>

## VulkanRHI::GetVkResultErrorString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 664 · function

```
FString VulkanRHI::GetVkResultErrorString(VkResult Result)
```

AST с фрагментами · строки 664–704

```
666 Выбор ветви — switch (Result)
669   Операция — #define VKSWITCHCASE(x) case x: return &TEXT(#x)[3];
670   Вызывает VKSWITCHCASE(VK_SUCCESS)
671   Вызывает VKSWITCHCASE(VK_NOT_READY)
672   Вызывает VKSWITCHCASE(VK_TIMEOUT)
673   Вызывает VKSWITCHCASE(VK_EVENT_SET)
674   Вызывает VKSWITCHCASE(VK_EVENT_RESET)
675   Вызывает VKSWITCHCASE(VK_INCOMPLETE)
676   Вызывает VKSWITCHCASE(VK_ERROR_OUT_OF_HOST_MEMORY)
677   Вызывает VKSWITCHCASE(VK_ERROR_OUT_OF_DEVICE_MEMORY)
678   Вызывает VKSWITCHCASE(VK_ERROR_INITIALIZATION_FAILED)
679   Вызывает VKSWITCHCASE(VK_ERROR_DEVICE_LOST)
680   Вызывает VKSWITCHCASE(VK_ERROR_MEMORY_MAP_FAILED)
681   Вызывает VKSWITCHCASE(VK_ERROR_LAYER_NOT_PRESENT)
682   Вызывает VKSWITCHCASE(VK_ERROR_EXTENSION_NOT_PRESENT)
683   Вызывает VKSWITCHCASE(VK_ERROR_FEATURE_NOT_PRESENT)
684   Вызывает VKSWITCHCASE(VK_ERROR_INCOMPATIBLE_DRIVER)
685   Вызывает VKSWITCHCASE(VK_ERROR_TOO_MANY_OBJECTS)
686   Вызывает VKSWITCHCASE(VK_ERROR_FORMAT_NOT_SUPPORTED)
687   Вызывает VKSWITCHCASE(VK_ERROR_SURFACE_LOST_KHR)
688   Вызывает VKSWITCHCASE(VK_ERROR_NATIVE_WINDOW_IN_USE_KHR)
689   Вызывает VKSWITCHCASE(VK_SUBOPTIMAL_KHR)
690   Вызывает VKSWITCHCASE(VK_ERROR_OUT_OF_DATE_KHR)
691   Вызывает VKSWITCHCASE(VK_ERROR_INCOMPATIBLE_DISPLAY_KHR)
692   Вызывает VKSWITCHCASE(VK_ERROR_VALIDATION_FAILED_EXT)
693   Вызывает VKSWITCHCASE(VK_ERROR_INVALID_SHADER_NV)
694   Вызывает VKSWITCHCASE(VK_ERROR_FRAGMENTED_POOL)
695   Вызывает VKSWITCHCASE(VK_ERROR_OUT_OF_POOL_MEMORY_KHR)
696   Вызывает VKSWITCHCASE(VK_ERROR_INVALID_EXTERNAL_HANDLE_KHR)
697   Вызывает VKSWITCHCASE(VK_ERROR_NOT_PERMITTED_EXT)
698   Операция — #undef VKSWITCHCASE
699   Ветка default
700     Выходит из ближайшего цикла или switch — break;
703 Возвращает FString::Printf(TEXT("Unknown VkResult %d"), (int32)Result)
```

<a id="sym-1597518"></a>

## VulkanRHI::GetVkImageTilingString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 706 · function

```
FString VulkanRHI::GetVkImageTilingString(VkImageTiling Tiling)
```

AST с фрагментами · строки 706–720

```
708 Выбор ветви — switch (Tiling)
711   Операция — #define VKSWITCHCASE(x) case x: return &TEXT(#x)[16];
712   Вызывает VKSWITCHCASE(VK_IMAGE_TILING_OPTIMAL)
713   Вызывает VKSWITCHCASE(VK_IMAGE_TILING_LINEAR)
714   Операция — #undef VKSWITCHCASE
715   Ветка default
716     Выходит из ближайшего цикла или switch — break;
719 Возвращает FString::Printf(TEXT("Unknown VkImageTiling %d"), (int32)Tiling)
```

<a id="sym-1597519"></a>

## VulkanRHI::GetVkImageLayoutString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 722 · function

```
FString VulkanRHI::GetVkImageLayoutString(VkImageLayout Layout)
```

AST · строки 722–725

```
724 Возвращает FString(VK_TYPE_TO_STRING(VkImageLayout, Layout)).RightChop(16)
```

<a id="sym-1597520"></a>

## VulkanRHI::GetVkImageViewTypeString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 727 · function

```
FString VulkanRHI::GetVkImageViewTypeString(VkImageViewType Type)
```

AST · строки 727–730

```
729 Возвращает FString(VK_TYPE_TO_STRING(VkImageViewType, Type)).RightChop(19)
```

<a id="sym-1597521"></a>

## VulkanRHI::GetVkImageTypeString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 732 · function

```
FString VulkanRHI::GetVkImageTypeString(VkImageType Type)
```

AST · строки 732–735

```
734 Возвращает FString(VK_TYPE_TO_STRING(VkImageType, Type)).RightChop(14)
```

<a id="sym-1597522"></a>

## VulkanRHI::GetVkDescriptorTypeString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 737 · function

```
FString VulkanRHI::GetVkDescriptorTypeString(VkDescriptorType Type)
```

AST с фрагментами · строки 737–760

```
739 Выбор ветви — switch (Type)
742   Операция — #define VKSWITCHCASE(x) case x: return &TEXT(#x)[19];
743   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_SAMPLER)
744   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER)
745   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE)
746   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_IMAGE)
747   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER)
748   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER)
749   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER)
750   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER)
751   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC)
752   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC)
753   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT)
754   Операция — #undef VKSWITCHCASE
755   Ветка default
756     Выходит из ближайшего цикла или switch — break;
759 Возвращает FString::Printf(TEXT("Unknown VkDescriptorType %d"), (int32)Type)
```

<a id="sym-1597523"></a>

## VulkanRHI::GetVkStencilOpString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 762 · function

```
FString VulkanRHI::GetVkStencilOpString(VkStencilOp Op)
```

AST с фрагментами · строки 762–782

```
764 Выбор ветви — switch (Op)
767   Операция — #define VKSWITCHCASE(x) case x: return &TEXT(#x)[14];
768   Вызывает VKSWITCHCASE(VK_STENCIL_OP_KEEP)
769   Вызывает VKSWITCHCASE(VK_STENCIL_OP_ZERO)
770   Вызывает VKSWITCHCASE(VK_STENCIL_OP_REPLACE)
771   Вызывает VKSWITCHCASE(VK_STENCIL_OP_INCREMENT_AND_CLAMP)
772   Вызывает VKSWITCHCASE(VK_STENCIL_OP_DECREMENT_AND_CLAMP)
773   Вызывает VKSWITCHCASE(VK_STENCIL_OP_INVERT)
774   Вызывает VKSWITCHCASE(VK_STENCIL_OP_INCREMENT_AND_WRAP)
775   Вызывает VKSWITCHCASE(VK_STENCIL_OP_DECREMENT_AND_WRAP)
776   Операция — #undef VKSWITCHCASE
777   Ветка default
778     Выходит из ближайшего цикла или switch — break;
781 Возвращает FString::Printf(TEXT("Unknown VkStencilOp %d"), (int32)Op)
```

<a id="sym-1597524"></a>

## VulkanRHI::GetVkCompareOpString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 784 · function

```
FString VulkanRHI::GetVkCompareOpString(VkCompareOp Op)
```

AST с фрагментами · строки 784–804

```
786 Выбор ветви — switch (Op)
789   Операция — #define VKSWITCHCASE(x) case x: return &TEXT(#x)[14];
790   Вызывает VKSWITCHCASE(VK_COMPARE_OP_NEVER)
791   Вызывает VKSWITCHCASE(VK_COMPARE_OP_LESS)
792   Вызывает VKSWITCHCASE(VK_COMPARE_OP_EQUAL)
793   Вызывает VKSWITCHCASE(VK_COMPARE_OP_LESS_OR_EQUAL)
794   Вызывает VKSWITCHCASE(VK_COMPARE_OP_GREATER)
795   Вызывает VKSWITCHCASE(VK_COMPARE_OP_NOT_EQUAL)
796   Вызывает VKSWITCHCASE(VK_COMPARE_OP_GREATER_OR_EQUAL)
797   Вызывает VKSWITCHCASE(VK_COMPARE_OP_ALWAYS)
798   Операция — #undef VKSWITCHCASE
799   Ветка default
800     Выходит из ближайшего цикла или switch — break;
803 Возвращает FString::Printf(TEXT("Unknown VkStencilOp %d"), (int32)Op)
```

<a id="sym-1597525"></a>

## VulkanRHI::GetVkComponentMappingString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 806 · function

```
FString VulkanRHI::GetVkComponentMappingString(const VkComponentMapping & Mapping)
```

AST · строки 806–825

```
808 Объявляет — auto GetSwizzle = [](VkComponentSwizzle Swizzle) -> const TCHAR* { switch (Swizzle) { case VK_COMPONENT_SWIZZLE_IDENTITY: return TEXT("ID"); case VK_COMPONENT_SWIZZLE_ZERO: return TEXT("0"); case VK_COMPONENT_SWIZZLE_ONE: return TEXT("1"); case VK_COMPONENT_SWIZZLE_R: return TEXT("R"); case VK_COMPONENT_SWIZZLE_G: return TEXT("G"); case VK_COMPONENT_SWIZZLE_B: return TEXT("B"); case VK_COMPONENT_SWIZZLE_A: return TEXT("A"); default: check(0); return TEXT("-"); } };
824 Возвращает FString::Printf(TEXT("(r=%s, g=%s, b=%s, a=%s)"), GetSwizzle(Mapping.r), GetSwizzle(Mapping.g), GetSwizzle(Mapping.b), GetSwizzle(Mapping.a))
```

<a id="sym-1597526"></a>

## VulkanRHI::GetVkComponentMappingString::__anonf1efbbee0202

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 809 · function

```
const TCHAR * VulkanRHI::GetVkComponentMappingString::__anonf1efbbee0202(VkComponentSwizzle Swizzle)
```

Лямбда AST · строки 809–823

```
808 Захват лямбды — []
810 Выбор ветви — switch (Swizzle)
812   Ветка VK_COMPONENT_SWIZZLE_IDENTITY
812     Возвращает TEXT("ID")
813   Ветка VK_COMPONENT_SWIZZLE_ZERO
813     Возвращает TEXT("0")
814   Ветка VK_COMPONENT_SWIZZLE_ONE
814     Возвращает TEXT("1")
815   Ветка VK_COMPONENT_SWIZZLE_R
815     Возвращает TEXT("R")
816   Ветка VK_COMPONENT_SWIZZLE_G
816     Возвращает TEXT("G")
817   Ветка VK_COMPONENT_SWIZZLE_B
817     Возвращает TEXT("B")
818   Ветка VK_COMPONENT_SWIZZLE_A
818     Возвращает TEXT("A")
819   Ветка default
820     Вызывает check(0)
821     Возвращает TEXT("-")
```

<a id="sym-1597527"></a>

## VulkanRHI::GetAspectMaskString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 839 · function

```
FString VulkanRHI::GetAspectMaskString(VkImageAspectFlags Flags)
```

AST · строки 839–856

```
841 Если (Flags == 0)
843   Возвращает TEXT("0")
845 Объявляет — FString String;
846 Вызывает AppendBitFieldName(VK_IMAGE_ASPECT_COLOR_BIT, TEXT("COLOR"))
847 Вызывает AppendBitFieldName(VK_IMAGE_ASPECT_DEPTH_BIT, TEXT("DEPTH"))
848 Вызывает AppendBitFieldName(VK_IMAGE_ASPECT_STENCIL_BIT, TEXT("STENCIL"))
849 Вызывает AppendBitFieldName(VK_IMAGE_ASPECT_METADATA_BIT, TEXT("METADATA"))
850 Если (Flags != 0)
852   Объявляет — FString Unknown = FString::Printf(TEXT("%d"), Flags);
853   Вызывает AppendBitFieldName(Flags, Unknown)
855 Возвращает String
```

<a id="sym-1597528"></a>

## VulkanRHI::GetSampleCountString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 858 · function

```
FString VulkanRHI::GetSampleCountString(VkSampleCountFlags Flags)
```

AST · строки 858–878

```
860 Если (Flags == 0)
862   Возвращает TEXT("0")
864 Объявляет — FString String;
865 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_1_BIT, TEXT("1"))
866 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_2_BIT, TEXT("2"))
867 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_4_BIT, TEXT("4"))
868 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_8_BIT, TEXT("8"))
869 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_16_BIT, TEXT("16"))
870 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_32_BIT, TEXT("32"))
871 Вызывает AppendBitFieldName(VK_SAMPLE_COUNT_64_BIT, TEXT("64"))
872 Если (Flags != 0)
874   Объявляет — FString Unknown = FString::Printf(TEXT("%d"), Flags);
875   Вызывает AppendBitFieldName(Flags, Unknown)
877 Возвращает String
```

<a id="sym-1597529"></a>

## VulkanRHI::GetImageUsageString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 880 · function

```
FString VulkanRHI::GetImageUsageString(VkImageUsageFlags Flags)
```

AST · строки 880–901

```
882 Если (Flags == 0)
884   Возвращает TEXT("0")
886 Объявляет — FString String;
887 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_TRANSFER_SRC_BIT, TEXT("XFER_SRC"))
888 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_TRANSFER_DST_BIT, TEXT("XFER_DST"))
889 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_SAMPLED_BIT, TEXT("SAMPLED"))
890 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_STORAGE_BIT, TEXT("STORAGE"))
891 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT, TEXT("COLOR_ATT"))
892 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT, TEXT("DS_ATT"))
893 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT, TEXT("TRANS_ATT"))
894 Вызывает AppendBitFieldName(VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT, TEXT("IN_ATT"))
895 Если (Flags != 0)
897   Объявляет — FString Unknown = FString::Printf(TEXT("%d"), Flags);
898   Вызывает AppendBitFieldName(Flags, Unknown)
900 Возвращает String
```

<a id="sym-1597530"></a>

## VulkanRHI::GetImageSubresourceLayers

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 904 · function

```
FString VulkanRHI::GetImageSubresourceLayers(const VkImageSubresourceLayers & Layer)
```

AST · строки 904–907

```
906 Возвращает FString::Printf(TEXT("Aspect=%s MipLvl=%d BaseArray=%d NumLayers=%d"), *GetAspectMaskString(Layer.aspectMask), Layer.mipLevel, Layer.baseArrayLayer, Layer.layerCount)
```

<a id="sym-1597531"></a>

## VulkanRHI::GetExtentString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 909 · function

```
FString VulkanRHI::GetExtentString(const VkExtent3D & Extent)
```

AST · строки 909–912

```
911 Возвращает FString::Printf(TEXT("w:%d h:%d d:%d"), Extent.width, Extent.height, Extent.depth)
```

<a id="sym-1597532"></a>

## VulkanRHI::GetExtentString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 914 · function

```
FString VulkanRHI::GetExtentString(const VkExtent2D & Extent)
```

AST · строки 914–917

```
916 Возвращает FString::Printf(TEXT("w:%d h:%d"), Extent.width, Extent.height)
```

<a id="sym-1597533"></a>

## VulkanRHI::GetOffsetString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 919 · function

```
FString VulkanRHI::GetOffsetString(const VkOffset3D & Offset)
```

AST · строки 919–922

```
921 Возвращает FString::Printf(TEXT("x:%d y:%d z:%d"), Offset.x, Offset.y, Offset.z)
```

<a id="sym-1597534"></a>

## VulkanRHI::GetOffsetString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 924 · function

```
FString VulkanRHI::GetOffsetString(const VkOffset2D & Offset)
```

AST · строки 924–927

```
926 Возвращает FString::Printf(TEXT("x:%d y:%d"), Offset.x, Offset.y)
```

<a id="sym-1597535"></a>

## VulkanRHI::GetRectString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 929 · function

```
FString VulkanRHI::GetRectString(const VkRect2D & Rect)
```

AST · строки 929–932

```
931 Возвращает FString::Printf(TEXT("%s %s"), *GetOffsetString(Rect.offset), *GetExtentString(Rect.extent))
```

<a id="sym-1597536"></a>

## VulkanRHI::GetBufferImageCopyString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 934 · function

```
FString VulkanRHI::GetBufferImageCopyString(const VkBufferImageCopy & Region)
```

AST · строки 934–939

```
936 Возвращает FString::Printf(TEXT("BufOff=%d BufRow=%d BufImgHeight=%d ImgSubR=[%s] ImgOff=[%s] ImgExt=[%s]"), Region.bufferOffset, Region.bufferRowLength, Region.bufferImageHeight, *GetImageSubresourceLayers(Region.imageSubresource), *GetOffsetString(Region.imageOffset), *GetExtentString(Region.imageExtent))
```

<a id="sym-1597537"></a>

## VulkanRHI::GetImageSubResourceRangeString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 941 · function

```
FString VulkanRHI::GetImageSubResourceRangeString(const VkImageSubresourceRange & Range)
```

AST · строки 941–944

```
943 Возвращает FString::Printf(TEXT("AspectMask=%s, BaseMip=%d, NumLevels=%d, BaseArrayLayer=%d, NumLayers=%d"), *GetAspectMaskString(Range.aspectMask), Range.baseMipLevel, Range.levelCount, Range.baseArrayLayer, Range.layerCount)
```

<a id="sym-1597538"></a>

## VulkanRHI::GetClearColorValueString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 946 · function

```
FString VulkanRHI::GetClearColorValueString(const VkClearColorValue & Value)
```

AST · строки 946–953

```
948 Возвращает FString::Printf(TEXT("0x%x(%f), 0x%x(%f), 0x%x(%f), 0x%x(%f)"), Value.uint32[0], Value.float32[0], Value.uint32[1], Value.float32[1], Value.uint32[2], Value.float32[2], Value.uint32[3], Value.float32[3])
```

<a id="sym-1597539"></a>

## VulkanRHI::GetClearDepthStencilValueString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 955 · function

```
FString VulkanRHI::GetClearDepthStencilValueString(const VkClearDepthStencilValue & Value)
```

AST · строки 955–958

```
957 Возвращает FString::Printf(TEXT("d:%f s:%d"), Value.depth, Value.stencil)
```

<a id="sym-1597540"></a>

## VulkanRHI::GetClearValueString

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 960 · function

```
FString VulkanRHI::GetClearValueString(const VkClearValue & Value)
```

AST · строки 960–963

```
962 Возвращает FString::Printf(TEXT("(%s/%s)"), *GetClearColorValueString(Value.color), *GetClearDepthStencilValueString(Value.depthStencil))
```

<a id="sym-1597541"></a>

## VulkanRHI::PrintfBeginResult

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 965 · function

```
void VulkanRHI::PrintfBeginResult(const FString & String)
```

AST · строки 965–969

```
967 Обновляет DebugLog операцией += с FString::Printf(TEXT("[GLOBAL METHOD]     %8d: %s"), DebugLine++, *String)
968 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597542"></a>

## VulkanRHI::PrintfBegin

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 971 · function

```
void VulkanRHI::PrintfBegin(const FString & String)
```

AST · строки 971–975

```
973 Обновляет DebugLog операцией += с FString::Printf(TEXT("[GLOBAL METHOD]     %8d: %s\n"), DebugLine++, *String)
974 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597543"></a>

## VulkanRHI::DevicePrintfBeginResult

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 977 · function

```
void VulkanRHI::DevicePrintfBeginResult(VkDevice Device,const FString & String)
```

AST · строки 977–981

```
979 Обновляет DebugLog операцией += с FString::Printf(TEXT("[D:0x%p]%8d: %s"), Device, DebugLine++, *String)
980 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597544"></a>

## VulkanRHI::DevicePrintfBegin

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 983 · function

```
void VulkanRHI::DevicePrintfBegin(VkDevice Device,const FString & String)
```

AST · строки 983–987

```
985 Обновляет DebugLog операцией += с FString::Printf(TEXT("[D:0x%p]%8d: %s\n"), Device, DebugLine++, *String)
986 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597545"></a>

## VulkanRHI::CmdPrintfBegin

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 989 · function

```
void VulkanRHI::CmdPrintfBegin(VkCommandBuffer CmdBuffer,const FString & String)
```

AST · строки 989–993

```
991 Обновляет DebugLog операцией += с FString::Printf(TEXT("[C:0x%p]%8d: %s\n"), CmdBuffer, DebugLine++, *String)
992 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597546"></a>

## VulkanRHI::CmdPrintfBeginResult

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 995 · function

```
void VulkanRHI::CmdPrintfBeginResult(VkCommandBuffer CmdBuffer,const FString & String)
```

AST · строки 995–999

```
997 Обновляет DebugLog операцией += с FString::Printf(TEXT("[C:0x%p]%8d: %s"), CmdBuffer, DebugLine++, *String)
998 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597547"></a>

## VulkanRHI::PrintResult

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1001 · function

```
void VulkanRHI::PrintResult(VkResult Result)
```

AST · строки 1001–1005

```
1003 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> %s\n"), *GetVkResultErrorString(Result))
1004 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597548"></a>

## VulkanRHI::PrintResultAndPointer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1007 · function

```
void VulkanRHI::PrintResultAndPointer(VkResult Result,void * Handle)
```

AST · строки 1007–1011

```
1009 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> %s => 0x%p\n"), *GetVkResultErrorString(Result), Handle)
1010 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597549"></a>

## VulkanRHI::PrintResultAndNamedHandle

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1013 · function

```
void VulkanRHI::PrintResultAndNamedHandle(VkResult Result,const TCHAR * HandleName,void * Handle)
```

AST · строки 1013–1017

```
1015 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> %s => %s=0x%p\n"), *GetVkResultErrorString(Result), HandleName, Handle)
1016 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597550"></a>

## VulkanRHI::PrintResultAndNamedHandles

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1019 · function

```
void VulkanRHI::PrintResultAndNamedHandles(VkResult Result,const TCHAR * HandleName,uint32 NumHandles,uint64 * Handles)
```

AST · строки 1019–1028

```
1021 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> %s => %s\n"), *GetVkResultErrorString(Result), HandleName)
1022 Цикл — for (uint32 Index = 0; Index < NumHandles; ++Index)
1024   Обновляет DebugLog операцией += с FString::Printf(TEXT(" [%d]=0x%p"), Index, (void*)Handles[Index])
1026 Обновляет DebugLog операцией += с TEXT("\n")
1027 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597551"></a>

## VulkanRHI::PrintResultAndPointer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1030 · function

```
void VulkanRHI::PrintResultAndPointer(VkResult Result,uint64 Handle)
```

AST · строки 1030–1034

```
1032 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> %s => %llu\n"), *GetVkResultErrorString(Result), Handle)
1033 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597552"></a>

## VulkanRHI::PrintResultAndNamedHandle

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1036 · function

```
void VulkanRHI::PrintResultAndNamedHandle(VkResult Result,const TCHAR * HandleName,uint64 Handle)
```

AST · строки 1036–1040

```
1038 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> %s => %s=%llu\n"), *GetVkResultErrorString(Result), HandleName, Handle)
1039 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597553"></a>

## FWrapLayer::GetPhysicalDeviceMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1045 · function

```
void FWrapLayer::GetPhysicalDeviceMemoryProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceMemoryProperties * Properties)
```

AST · строки 1045–1054

```
1047 Если (Result == VK_RESULT_MAX_ENUM)
1049   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1050     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceMemoryProperties(OutProp=0x%p)[...]"), Properties))
1051     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597554"></a>

## FWrapLayer::QueueWaitIdle

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1056 · function

```
void FWrapLayer::QueueWaitIdle(VkResult Result,VkQueue Queue)
```

AST · строки 1056–1070

```
1058 Если (Result == VK_RESULT_MAX_ENUM)
1060   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1061     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkQueueWaitIdle(Queue=0x%p)"), Queue))
1064 Иначе
1066   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1067     Вызывает PrintResult(Result)
```

<a id="sym-1597555"></a>

## FWrapLayer::AllocateMemory

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1072 · function

```
void FWrapLayer::AllocateMemory(VkResult Result,VkDevice Device,const VkMemoryAllocateInfo * AllocateInfo,VkDeviceMemory * Memory)
```

AST · строки 1072–1087

```
1074 Если (Result == VK_RESULT_MAX_ENUM)
1076   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1077     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkAllocateMemory(AllocateInfo=0x%p, OutMem=0x%p): Size=%d, MemTypeIndex=%d"), AllocateInfo, Memory, (uint32)AllocateInfo->allocationSize, AllocateInfo->memoryTypeIndex))
1080 Иначе
1082   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1083     Вызывает PrintResultAndNamedHandle(Result, TEXT("DevMem"), *Memory)
1084     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597556"></a>

## DumpErrorInvalidPointer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1090 · function

```
void DumpErrorInvalidPointer(const FString & PointerTypename)
```

AST · строки 1090–1093

```
1092 Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> ERROR: invalid pointer to %s\n"), *PointerTypename)
```

<a id="sym-1597557"></a>

## DumpMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1097 · function

```
void DumpMemoryRequirements(VkMemoryRequirements * pMemRequirements)
```

AST · строки 1097–1108

```
1099 Если (pMemRequirements)
1101   Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> Size=%llu Align=%llu MemTypeBits=0x%x\n"), pMemRequirements->size, pMemRequirements->alignment, pMemRequirements->memoryTypeBits)
1103 Иначе
1105   Вызывает DumpErrorInvalidPointer(TEXT("VkMemoryRequirements"))
1107 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597558"></a>

## FWrapLayer::GetBufferMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1111 · function

```
void FWrapLayer::GetBufferMemoryRequirements(VkResult Result,VkDevice Device,VkBuffer Buffer,VkMemoryRequirements * MemoryRequirements)
```

AST · строки 1111–1123

```
1113 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1114   Если (Result == VK_RESULT_MAX_ENUM)
1116     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetBufferMemoryRequirements(Buffer=0x%p, OutReq=0x%p)"), Buffer, MemoryRequirements))
1118   Иначе
1120     Вызывает DumpMemoryRequirements(MemoryRequirements)
```

<a id="sym-1597559"></a>

## FWrapLayer::GetImageMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1125 · function

```
void FWrapLayer::GetImageMemoryRequirements(VkResult Result,VkDevice Device,VkImage Image,VkMemoryRequirements * MemoryRequirements)
```

AST · строки 1125–1139

```
1127 Если (Result == VK_RESULT_MAX_ENUM)
1129   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1130     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetImageMemoryRequirements(Image=0x%p, OutReq=0x%p)"), Image, MemoryRequirements))
1133 Иначе
1135   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1136     Вызывает DumpMemoryRequirements(MemoryRequirements)
```

<a id="sym-1597560"></a>

## FWrapLayer::CreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1142 · function

```
void FWrapLayer::CreateBuffer(VkResult Result,VkDevice Device,const VkBufferCreateInfo * CreateInfo,VkBuffer * Buffer)
```

AST · строки 1142–1175

```
1144 Если (Result == VK_RESULT_MAX_ENUM)
1146   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1147     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateBuffer(Info=0x%p, OutBuffer=0x%p)[...]"), CreateInfo, Buffer))
1148     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sVkBufferCreateInfo: Flags=%d, Size=%d, Usage=%d"), Tabs, CreateInfo->flags, (uint32)CreateInfo->size, (uint32)CreateInfo->usage)
1149     Вызывает FlushDebugWrapperLog()
1157 Иначе
1159   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1160     Вызывает PrintResultAndNamedHandle(Result, TEXT("Buffer"), *Buffer)
1162   Ветка препроцессора — #if VULKAN_ENABLE_BUFFER_TRACKING_LAYER
1163     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
1164     Если (Buffer && CreateInfo)
1166       Объявляет — auto& TrackingBuffer = GVulkanTrackingBuffers.FindOrAdd(*Buffer);
1167       Записывает в TrackingBuffer.CreateInfo значение *CreateInfo
1169       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
1170         Вызывает CaptureCallStack(TrackingBuffer.CreateCallstack, 3)
```

<a id="sym-1597561"></a>

## FWrapLayer::CreateBufferView

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1178 · function

```
void FWrapLayer::CreateBufferView(VkResult Result,VkDevice Device,const VkBufferViewCreateInfo * CreateInfo,VkBufferView * BufferView)
```

AST · строки 1178–1207

```
1180 Если (Result == VK_RESULT_MAX_ENUM)
1182   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1183     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateBufferView(Info=0x%p, OutBufferView=0x%p)\n"), CreateInfo, BufferView))
1184     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sVkBufferCreateInfo: Flags=%d, Buffer=0x%p, Format=%s, Offset=%d, Range=%d\n"), Tabs, CreateInfo->flags, CreateInfo->buffer, *GetVkFormatString(CreateInfo->format), CreateInfo->offset, CreateInfo->range)
1188 Иначе
1190   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1191     Вызывает PrintResultAndNamedHandle(Result, TEXT("BufferView"), *BufferView)
1192     Вызывает FlushDebugWrapperLog()
1194   Ветка препроцессора — #if VULKAN_ENABLE_BUFFER_TRACKING_LAYER
1195     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
1196     Если (BufferView && CreateInfo)
1198       Объявляет — auto& TrackingBuffer = GVulkanTrackingBufferViews.FindOrAdd(*BufferView);
1199       Записывает в TrackingBuffer.CreateInfo значение *CreateInfo
1200       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
1201         Вызывает CaptureCallStack(TrackingBuffer.CreateCallstack, 3)
1203       Вызывает GVulkanTrackingBufferToBufferViews.FindOrAdd(CreateInfo->buffer).Add(*BufferView)
```

<a id="sym-1597562"></a>

## FWrapLayer::CreateImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1209 · function

```
void FWrapLayer::CreateImage(VkResult Result,VkDevice Device,const VkImageCreateInfo * CreateInfo,VkImage * Image)
```

AST · строки 1209–1247

```
1211 Если (Result == VK_RESULT_MAX_ENUM)
1213   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1214     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateImage(CreateInfo=0x%p, OutImage=0x%p)"), CreateInfo, Image))
1215     Если (CreateInfo)
1217       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sVkImageCreateInfo: Flags=%d, ImageType=%s, Format=%s, MipLevels=%d, ArrayLayers=%d, Samples=%s\n"), Tabs, CreateInfo->flags, *GetVkImageTypeString(CreateInfo->imageType), *GetVkFormatString(CreateInfo->format), CreateInfo->mipLevels, CreateInfo->arrayLayers, *GetSampleCountString(CreateInfo->samples))
1219       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tExtent=(%s) Tiling=%s, Usage=%s, Initial=%s\n"), Tabs, *GetExtentString(CreateInfo->extent), *GetVkImageTilingString(CreateInfo->tiling), *GetImageUsageString(CreateInfo->usage), *GetVkImageLayoutString(CreateInfo->initialLayout))
1222     Вызывает FlushDebugWrapperLog()
1225 Иначе
1227   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1228     Вызывает PrintResultAndNamedHandle(Result, TEXT("Image"), *Image)
1229     Вызывает FlushDebugWrapperLog()
1232   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
1234     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
1235     Если (Image && CreateInfo)
1237       Объявляет — FTrackingImage& TrackingImage = GVulkanTrackingImageLayouts.FindOrAdd(*Image);
1238       Вызывает TrackingImage.Setup(*CreateInfo, false)
1240       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
1241         Вызывает CaptureCallStack(TrackingImage.CreateCallstack, 3)
```

<a id="sym-1597563"></a>

## FWrapLayer::DestroyImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1249 · function

```
void FWrapLayer::DestroyImage(VkResult Result,VkDevice Device,VkImage Image)
```

AST · строки 1249–1268

```
1251 Если (Result == VK_RESULT_MAX_ENUM)
1253   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1254     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyImage(Image=0x%p)"), Image))
1257 Иначе
1259   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
1260     Вызывает BreakOnTrackingImage(Image)
1262     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
1263     Объявляет — int32 NumRemoved = GVulkanTrackingImageLayouts.Remove(Image);
1264     Вызывает ensure(NumRemoved > 0)
```

<a id="sym-1597564"></a>

## FWrapLayer::CreateImageView

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1270 · function

```
void FWrapLayer::CreateImageView(VkResult Result,VkDevice Device,const VkImageViewCreateInfo * CreateInfo,VkImageView * ImageView)
```

AST · строки 1270–1299

```
1272 Если (Result == VK_RESULT_MAX_ENUM)
1274   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1275     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateImageView(Info=0x%p, OutImageView=0x%p)"), CreateInfo, ImageView))
1276     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sVkImageViewCreateInfo: Flags=%d, Image=0x%p, ViewType=%s, Format=%s, Components=%s\n"), Tabs, CreateInfo->flags, CreateInfo->image, *GetVkImageViewTypeString(CreateInfo->viewType), *GetVkFormatString(CreateInfo->format), *GetVkComponentMappingString(CreateInfo->components))
1278     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tSubresourceRange=(%s)"), Tabs, *GetImageSubResourceRangeString(CreateInfo->subresourceRange))
1281 Иначе
1283   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1284     Вызывает PrintResultAndNamedHandle(Result, TEXT("ImageView"), *ImageView)
1285     Вызывает FlushDebugWrapperLog()
1287   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
1289     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
1290     Объявляет — auto& Found = GVulkanTrackingImageViews.FindOrAdd(*ImageView);
1291     Записывает в Found.CreateInfo значение *CreateInfo
1292     Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
1293       Вызывает CaptureCallStack(Found.CreateCallstack, 3)
1296     Вызывает BreakOnTrackingImageView(*ImageView)
```

<a id="sym-1597565"></a>

## FWrapLayer::CreateFence

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1302 · function

```
void FWrapLayer::CreateFence(VkResult Result,VkDevice Device,const VkFenceCreateInfo * CreateInfo,VkFence * Fence)
```

AST · строки 1302–1316

```
1304 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1305   Если (Result == VK_RESULT_MAX_ENUM)
1307     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateFence(CreateInfo=0x%p%s, OutFence=0x%p)"), CreateInfo, (CreateInfo->flags == VK_FENCE_CREATE_SIGNALED_BIT) ? TEXT("(SIGNALED)") : TEXT(""), Fence))
1310   Иначе
1312     Вызывает PrintResultAndNamedHandle(Result, TEXT("Fence"), *Fence)
1314   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597566"></a>

## DumpFenceList

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1319 · function

```
void DumpFenceList(uint32 FenceCount,const VkFence * Fences)
```

AST · строки 1319–1332

```
1321 Цикл — for (uint32 Index = 0; Index < FenceCount; ++Index)
1323   Обновляет DebugLog операцией += с Tabs
1324   Обновляет DebugLog операцией += с '\t'
1325   Обновляет DebugLog операцией += с FString::Printf(TEXT("Fence[%d]=0x%p"), Index, Fences[Index])
1326   Если (Index < FenceCount - 1)
1328     Обновляет DebugLog операцией += с TEXT("\n")
1331 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597567"></a>

## FWrapLayer::ResetFences

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1335 · function

```
void FWrapLayer::ResetFences(VkResult Result,VkDevice Device,uint32 FenceCount,const VkFence * Fences)
```

AST · строки 1335–1348

```
1337 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1338   Если (Result == VK_RESULT_MAX_ENUM)
1340     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkResetFences(Count=%d, Fences=0x%p)"), FenceCount, Fences))
1341     Вызывает DumpFenceList(FenceCount, Fences)
1343   Иначе
1345     Вызывает PrintResult(Result)
```

<a id="sym-1597568"></a>

## FWrapLayer::WaitForFences

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1350 · function

```
void FWrapLayer::WaitForFences(VkResult Result,VkDevice Device,uint32 FenceCount,const VkFence * Fences,VkBool32 bWaitAll,uint64_t Timeout)
```

AST · строки 1350–1363

```
1352 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1353   Если (Result == VK_RESULT_MAX_ENUM)
1355     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkWaitForFences(Count=%d, Fences=0x%p, WaitAll=%d, Timeout=0x%llx)"), FenceCount, Fences, (uint32)bWaitAll, Timeout))
1356     Вызывает DumpFenceList(FenceCount, Fences)
1358   Иначе
1360     Вызывает PrintResult(Result)
```

<a id="sym-1597569"></a>

## FWrapLayer::CreateSemaphore

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1365 · function

```
void FWrapLayer::CreateSemaphore(VkResult Result,VkDevice Device,const VkSemaphoreCreateInfo * CreateInfo,VkSemaphore * Semaphore)
```

AST · строки 1365–1378

```
1367 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1368   Если (Result == VK_RESULT_MAX_ENUM)
1370     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateSemaphore(CreateInfo=0x%p, OutSemaphore=0x%p)"), CreateInfo, Semaphore))
1372   Иначе
1374     Вызывает PrintResultAndNamedHandle(Result, TEXT("Semaphore"), *Semaphore)
1376   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597570"></a>

## DumpMappedMemoryRanges

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1382 · function

```
void DumpMappedMemoryRanges(VkResult Result,uint32 MemoryRangeCount,const VkMappedMemoryRange * MemoryRanges)
```

AST · строки 1382–1403

```
1384 Если (Result == VK_RESULT_MAX_ENUM)
1386   Цикл — for (uint32 Index = 0; Index < MemoryRangeCount; ++Index)
1388     Объявляет — const VkMappedMemoryRange& Range = MemoryRanges[Index];
1398     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s%d Memory=0x%p Offset=%d Size=%d\n"), Tabs, Index, (void*)Range.memory, (uint64)Range.offset, (uint64)Range.size)
1401   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597571"></a>

## FWrapLayer::InvalidateMappedMemoryRanges

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1406 · function

```
void FWrapLayer::InvalidateMappedMemoryRanges(VkResult Result,VkDevice Device,uint32 MemoryRangeCount,const VkMappedMemoryRange * MemoryRanges)
```

AST · строки 1406–1419

```
1408 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1409   Если (Result == VK_RESULT_MAX_ENUM)
1411     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkInvalidateMappedMemoryRanges(Count=%d, Ranges=0x%p)"), MemoryRangeCount, MemoryRanges))
1412     Вызывает DumpMappedMemoryRanges(Result, MemoryRangeCount, MemoryRanges)
1414   Иначе
1416     Вызывает PrintResult(Result)
```

<a id="sym-1597572"></a>

## FWrapLayer::FlushMappedMemoryRanges

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1421 · function

```
void FWrapLayer::FlushMappedMemoryRanges(VkResult Result,VkDevice Device,uint32 MemoryRangeCount,const VkMappedMemoryRange * MemoryRanges)
```

AST · строки 1421–1434

```
1423 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1424   Если (Result == VK_RESULT_MAX_ENUM)
1426     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkFlushMappedMemoryRanges(Count=%d, Ranges=0x%p)"), MemoryRangeCount, MemoryRanges))
1427     Вызывает DumpMappedMemoryRanges(Result, MemoryRangeCount, MemoryRanges)
1429   Иначе
1431     Вызывает PrintResult(Result)
```

<a id="sym-1597573"></a>

## FWrapLayer::CmdResolveImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1437 · function

```
void FWrapLayer::CmdResolveImage(VkResult Result,VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkImageResolve * Regions)
```

AST · строки 1437–1462

```
1439 Если (Result == VK_RESULT_MAX_ENUM)
1441   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1442     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdResolveImage(SrcImage=0x%p, SrcImageLayout=%s, DestImage=0x%p, DestImageLayout=%s, NumRegions=%d, Regions=0x%p)[...]"), CommandBuffer, SrcImage, *GetVkImageLayoutString(SrcImageLayout), DstImage, *GetVkImageLayoutString(DstImageLayout), RegionCount, Regions))
1444     Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
1446       Обновляет DebugLog операцией += с Tabs
1447       Обновляет DebugLog операцией += с FString::Printf(TEXT("Region %d: "), Index)
1458     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597574"></a>

## FWrapLayer::FreeDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1464 · function

```
void FWrapLayer::FreeDescriptorSets(VkResult Result,VkDevice Device,VkDescriptorPool DescriptorPool,uint32 DescriptorSetCount,const VkDescriptorSet * DescriptorSets)
```

AST · строки 1464–1483

```
1466 Если (Result == VK_RESULT_MAX_ENUM)
1468   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1469     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkFreeDescriptorSets(Pool=0x%p, NumSets=%d, Sets=0x%p)"), DescriptorPool, DescriptorSetCount, DescriptorSets))
1470     Цикл — for (uint32 Index = 0; Index < DescriptorSetCount; ++Index)
1472       Обновляет DebugLog операцией += с Tabs
1473       Обновляет DebugLog операцией += с FString::Printf(TEXT("Set %d: 0x%p\n"), Index, DescriptorSets[Index])
1477 Иначе
1479   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1480     Вызывает PrintResult(Result)
```

<a id="sym-1597575"></a>

## FWrapLayer::CreateInstance

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1485 · function

```
void FWrapLayer::CreateInstance(VkResult Result,const VkInstanceCreateInfo * CreateInfo,VkInstance * Instance)
```

AST · строки 1485–1510

```
1487 Если (Result == VK_RESULT_MAX_ENUM)
1489   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1490     Вызывает PrintfBegin(FString::Printf(TEXT("vkCreateInstance(Info=0x%p, OutInstance=0x%p)[...]"), CreateInfo, Instance))
1503 Иначе
1505   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1506     Вызывает PrintResultAndNamedHandle(Result, TEXT("Instance"), *Instance)
1507     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597576"></a>

## FWrapLayer::EnumeratePhysicalDevices

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1512 · function

```
void FWrapLayer::EnumeratePhysicalDevices(VkResult Result,uint32_t * ApiVersion)
```

AST · строки 1512–1520

```
1514 Если (Result == VK_RESULT_MAX_ENUM)
1516   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1517     Вызывает PrintfBegin(FString::Printf(TEXT("vkEnumeratePhysicalDevices()")))
```

<a id="sym-1597577"></a>

## FWrapLayer::EnumerateInstanceVersion

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1522 · function

```
void FWrapLayer::EnumerateInstanceVersion(VkResult Result,VkInstance Instance,uint32 * PhysicalDeviceCount,VkPhysicalDevice * PhysicalDevices)
```

AST · строки 1522–1544

```
1524 Если (Result == VK_RESULT_MAX_ENUM)
1526   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1527     Вызывает PrintfBegin(FString::Printf(TEXT("vkEnumeratePhysicalDevices(Instance=0x%p, Count=0x%p, Devices=0x%p)"), Instance, PhysicalDeviceCount, PhysicalDevices))
1528     Если (PhysicalDeviceCount)
1530       Обновляет DebugLog операцией += с Tabs
1531       Обновляет DebugLog операцией += с FString::Printf(TEXT("OutCount=%d\n"), *PhysicalDeviceCount)
1532       Если (PhysicalDevices)
1534         Цикл — for (uint32 Index = 0; Index < *PhysicalDeviceCount; ++Index)
1536           Обновляет DebugLog операцией += с Tabs
1537           Обновляет DebugLog операцией += с FString::Printf(TEXT("\tOutDevice[%d]=0x%p\n"), Index, PhysicalDevices[Index])
1540       Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597578"></a>

## DumpImageMemoryBarriers

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1547 · function

```
void DumpImageMemoryBarriers(uint32 ImageMemoryBarrierCount,const VkImageMemoryBarrier * ImageMemoryBarriers)
```

AST · строки 1547–1556

```
1549 Цикл — for (uint32 Index = 0; Index < ImageMemoryBarrierCount; ++Index)
1551   Объявляет — const VkImageMemoryBarrier& ImageBarrier = ImageMemoryBarriers[Index];
1552   Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tImageBarrier[%d]: srcAccess=%s, oldLayout=%s, srcQueueFamilyIndex=%d\n"), Tabs, Index, VK_FLAGS_TO_STRING(VkAccessFlags, ImageBarrier.srcAccessMask), VK_TYPE_TO_STRING(VkImageLayout, ImageBarrier.oldLayout), ImageBarrier.srcQueueFamilyIndex)
1553   Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tdstAccess=%s, newLayout=%s, dstQueueFamilyIndex=%d\n"), Tabs, VK_FLAGS_TO_STRING(VkAccessFlags, ImageBarrier.dstAccessMask), VK_TYPE_TO_STRING(VkImageLayout, ImageBarrier.newLayout), ImageBarrier.dstQueueFamilyIndex)
1554   Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tImage=0x%p, subresourceRange=(%s)\n"), Tabs, ImageBarrier.image, *GetImageSubResourceRangeString(ImageBarrier.subresourceRange))
```

<a id="sym-1597579"></a>

## DumpImageMemoryBarriers

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1557 · function

```
void DumpImageMemoryBarriers(uint32 ImageMemoryBarrierCount,const VkImageMemoryBarrier2 * ImageMemoryBarriers)
```

AST · строки 1557–1566

```
1559 Цикл — for (uint32 Index = 0; Index < ImageMemoryBarrierCount; ++Index)
1561   Объявляет — const VkImageMemoryBarrier2& ImageBarrier = ImageMemoryBarriers[Index];
1562   Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tImageBarrier[%d]: srcStage=%s, srcAccess=%s, oldLayout=%s, srcQueueFamilyIndex=%d\n"), Tabs, Index, VK_FLAGS_TO_STRING(VkPipelineStageFlags2, ImageBarrier.srcStageMask), VK_FLAGS_TO_STRING(VkAccessFlags2, ImageBarrier.srcAccessMask), VK_TYPE_TO_STRING(VkImageLayout, ImageBarrier.oldLayout), ImageBarrier.srcQueueFamilyIndex)
1563   Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tdstStage=%s, dstAccess=%s, newLayout=%s, dstQueueFamilyIndex=%d\n"), Tabs, VK_FLAGS_TO_STRING(VkPipelineStageFlags2, ImageBarrier.dstStageMask), VK_FLAGS_TO_STRING(VkAccessFlags2, ImageBarrier.dstAccessMask), VK_TYPE_TO_STRING(VkImageLayout, ImageBarrier.newLayout), ImageBarrier.dstQueueFamilyIndex)
1564   Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tImage=0x%p, subresourceRange=(%s)\n"), Tabs, ImageBarrier.image, *GetImageSubResourceRangeString(ImageBarrier.subresourceRange))
```

<a id="sym-1597580"></a>

## FWrapLayer::CmdPipelineBarrier

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1569 · function

```
void FWrapLayer::CmdPipelineBarrier(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineStageFlags SrcStageMask,VkPipelineStageFlags DstStageMask,VkDependencyFlags DependencyFlags,uint32 MemoryBarrierCount,const VkMemoryBarrier * MemoryBarriers,uint32 BufferMemoryBarrierCount,const VkBufferMemoryBarrier * BufferMemoryBarriers,uint32 ImageMemoryBarrierCount,const VkImageMemoryBarrier * ImageMemoryBarriers)
```

AST · строки 1569–1621

```
1571 Если (Result == VK_RESULT_MAX_ENUM)
1573   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1574     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPipelineBarrier(srcStageMask=%s, destStageMask=%s, Flags=%d, NumMemB=%d, MemB=0x%p,"), VK_FLAGS_TO_STRING(VkPipelineStageFlags, SrcStageMask), VK_FLAGS_TO_STRING(VkPipelineStageFlags, DstStageMask), (uint32)DependencyFlags, MemoryBarrierCount, MemoryBarriers))
1575     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tNumBufferB=%d, BufferB=0x%p, NumImageB=%d, ImageB=0x%p)[...]\n"), Tabs, BufferMemoryBarrierCount, BufferMemoryBarriers, ImageMemoryBarrierCount, ImageMemoryBarriers)
1576     Вызывает DumpImageMemoryBarriers(ImageMemoryBarrierCount, ImageMemoryBarriers)
1577     Вызывает FlushDebugWrapperLog()
1580   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
1582     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
1583     Цикл — for (uint32 Index = 0; Index < ImageMemoryBarrierCount; ++Index)
1585       Вызывает BreakOnTrackingImage(ImageMemoryBarriers[Index].image)
1586       Если (DumpTrackImage(ImageMemoryBarriers[Index].image))
1588         Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPipelineBarrier(SrcStageMask=%s, DstStageMask=%s, Flags=%d, NumMemB=%d, MemB=0x%p,"), VK_FLAGS_TO_STRING(VkPipelineStageFlags, SrcStageMask), VK_FLAGS_TO_STRING(VkPipelineStageFlags, DstStageMask), (uint32)DependencyFlags, MemoryBarrierCount, MemoryBarriers))
1589         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tNumBufferB=%d, BufferB=0x%p, NumImageB=%d, ImageB=0x%p)[...]\n"), Tabs, BufferMemoryBarrierCount, BufferMemoryBarriers, ImageMemoryBarrierCount, ImageMemoryBarriers)
1590         Вызывает DumpImageMemoryBarriers(ImageMemoryBarrierCount, ImageMemoryBarriers)
1591         Вызывает FlushDebugWrapperLog()
1593       Объявляет — FTrackingImage* TrackingImage = GVulkanTrackingImageLayouts.Find(ImageMemoryBarriers[Index].image);
1594       Вызывает check(TrackingImage)
1595       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
1596         Объявляет — FTrackingImage::FHistoryEntry* HistoryEntry = new (TrackingImage->History) FTrackingImage::FHistoryEntry;
1597         Записывает в HistoryEntry->ArrayLayouts значение TrackingImage->ArrayLayouts
1599       Объявляет — const VkImageSubresourceRange& Range = ImageMemoryBarriers[Index].subresourceRange;
1600       Объявляет — uint32 NumLayers = (Range.layerCount == VK_REMAINING_ARRAY_LAYERS) ? (TrackingImage->Info.CreateInfo.arrayLayers - Range.baseArrayLayer) : Range.layerCount;
1601       Цикл — for (uint32 LIndex = Range.baseArrayLayer; LIndex < Range.baseArrayLayer + NumLayers; ++LIndex)
1603         Объявляет — TArray<VkImageLayout>& MipLayouts = TrackingImage->ArrayLayouts[LIndex];
1604         Объявляет — uint32 NumLevels = (Range.levelCount == VK_REMAINING_MIP_LEVELS ) ? (TrackingImage->Info.CreateInfo.mipLevels - Range.baseMipLevel) : Range.levelCount;
1605         Цикл — for (uint32 MIndex = Range.baseMipLevel; MIndex < Range.baseMipLevel + NumLevels; ++MIndex)
1607           Если (ImageMemoryBarriers[Index].oldLayout != VK_IMAGE_LAYOUT_UNDEFINED && MipLayouts[MIndex] != ImageMemoryBarriers[Index].oldLayout)
1609             Вызывает ensure(0)
1611           Записывает в MipLayouts[MIndex] значение ImageMemoryBarriers[Index].newLayout
1614       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
1615         Вызывает CaptureCallStack(HistoryEntry->Callstack, 2)
```

<a id="sym-1597581"></a>

## FWrapLayer::CmdWaitEvents

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1623 · function

```
void FWrapLayer::CmdWaitEvents(VkResult Result,VkCommandBuffer CommandBuffer,uint32 EventCount,const VkEvent * Events,VkPipelineStageFlags SrcStageMask,VkPipelineStageFlags DstStageMask,uint32 MemoryBarrierCount,const VkMemoryBarrier * MemoryBarriers,uint32 BufferMemoryBarrierCount,const VkBufferMemoryBarrier * BufferMemoryBarriers,uint32 ImageMemoryBarrierCount,const VkImageMemoryBarrier * ImageMemoryBarriers)
```

AST · строки 1623–1639

```
1626 Если (Result == VK_RESULT_MAX_ENUM)
1628   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1629     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdWaitEvents(NumEvents=%d, Events=0x%p, SrcStageMask=%s, DestStageMask=%s, NumMemB=%d, MemB=0x%p,"), EventCount, Events, VK_FLAGS_TO_STRING(VkPipelineStageFlags, SrcStageMask), VK_FLAGS_TO_STRING(VkPipelineStageFlags, DstStageMask), MemoryBarrierCount, MemoryBarriers))
1630     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tNumBufferB=%d, BufferB=0x%p, NumImageB=%d, ImageB=0x%p)[...]\n"), Tabs, BufferMemoryBarrierCount, BufferMemoryBarriers, ImageMemoryBarrierCount, ImageMemoryBarriers)
1631     Цикл — for (uint32 Index = 0; Index < EventCount; ++Index)
1633       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tEvents[%d]=0x%p)\n"), Tabs, Index, Events[Index])
1635     Вызывает DumpImageMemoryBarriers(ImageMemoryBarrierCount, ImageMemoryBarriers)
1636     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597582"></a>

## FWrapLayer::CmdBindDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1641 · function

```
void FWrapLayer::CmdBindDescriptorSets(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipelineLayout Layout,uint32 FirstSet,uint32 DescriptorSetCount,const VkDescriptorSet * DescriptorSets,uint32 DynamicOffsetCount,const uint32 * DynamicOffsets)
```

AST · строки 1641–1658

```
1643 Если (Result == VK_RESULT_MAX_ENUM)
1645   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1646     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdBindDescriptorSets(BindPoint=%s, Layout=0x%p, FirstSet=%d, NumDS=%d, DS=0x%p, NumDynamicOffset=%d, DynamicOffsets=0x%p)"), *GetPipelineBindPointString(PipelineBindPoint), Layout, FirstSet, DescriptorSetCount, DescriptorSets, DynamicOffsetCount, DynamicOffsets))
1647     Цикл — for (uint32 Index = 0; Index < DescriptorSetCount; ++Index)
1649       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tDS[%d]=0x%p\n"), Tabs, Index, DescriptorSets[Index])
1651     Цикл — for (uint32 Index = 0; Index < DynamicOffsetCount; ++Index)
1653       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tDynamicOffset[%d]=%d (0x%x)\n"), Tabs, Index, DynamicOffsets[Index], DynamicOffsets[Index])
1655     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597583"></a>

## FWrapLayer::CreateDescriptorSetLayout

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1660 · function

```
void FWrapLayer::CreateDescriptorSetLayout(VkResult Result,VkDevice Device,const VkDescriptorSetLayoutCreateInfo * CreateInfo,VkDescriptorSetLayout * SetLayout)
```

AST · строки 1660–1680

```
1662 Если (Result == VK_RESULT_MAX_ENUM)
1664   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1665     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateDescriptorSetLayout(Info=0x%p, OutLayout=0x%p)[...]"), CreateInfo, SetLayout))
1666     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sNumBindings=%d, Bindings=0x%p\n"), Tabs, CreateInfo->bindingCount, CreateInfo->pBindings)
1667     Цикл — for (uint32 Index = 0; Index < CreateInfo->bindingCount; ++Index)
1669       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tBinding[%d]= binding=%d DescType=%s NumDesc=%d StageFlags=%x\n"), Tabs, Index, CreateInfo->pBindings[Index].binding, *GetVkDescriptorTypeString(CreateInfo->pBindings[Index].descriptorType), CreateInfo->pBindings[Index].descriptorCount, (uint32)CreateInfo->pBindings[Index].stageFlags)
1674 Иначе
1676   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1677     Вызывает PrintResultAndNamedHandle(Result, TEXT("DescriptorSetLayout"), *SetLayout)
```

<a id="sym-1597584"></a>

## FWrapLayer::AllocateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1682 · function

```
void FWrapLayer::AllocateDescriptorSets(VkResult Result,VkDevice Device,const VkDescriptorSetAllocateInfo * AllocateInfo,VkDescriptorSet * DescriptorSets)
```

AST · строки 1682–1702

```
1684 Если (Result == VK_RESULT_MAX_ENUM)
1686   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1687     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkAllocateDescriptorSets(Info=0x%p, OutSets=0x%p)"), AllocateInfo, DescriptorSets))
1688     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tVkDescriptorSetAllocateInfo: Pool=0x%p, NumSetLayouts=%d:"), Tabs, AllocateInfo->descriptorPool, AllocateInfo->descriptorSetCount)
1689     Цикл — for (uint32 Index = 0; Index < AllocateInfo->descriptorSetCount; ++Index)
1691       Обновляет DebugLog операцией += с FString::Printf(TEXT(" [%d]=0x%p"), Index, (void*)AllocateInfo->pSetLayouts[Index])
1692       Вызывает FlushDebugWrapperLog()
1696 Иначе
1698   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1699     Вызывает PrintResultAndNamedHandles(Result, TEXT("DescriptorSet"), AllocateInfo->descriptorSetCount, (uint64*)DescriptorSets)
```

<a id="sym-1597585"></a>

## FWrapLayer::UpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1704 · function

```
void FWrapLayer::UpdateDescriptorSets(VkResult Result,VkDevice Device,uint32 DescriptorWriteCount,const VkWriteDescriptorSet * DescriptorWrites,uint32 DescriptorCopyCount,const VkCopyDescriptorSet * DescriptorCopies)
```

AST · строки 1704–1814

```
1706 Если (Result == VK_RESULT_MAX_ENUM)
1708   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1709     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkUpdateDescriptorSets(NumWrites=%d, Writes=0x%p, NumCopies=%d, Copies=0x%p)"), DescriptorWriteCount, DescriptorWrites, DescriptorCopyCount, DescriptorCopies))
1711   Цикл — for (uint32 Index = 0; Index < DescriptorWriteCount; ++Index)
1713     Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1714       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sWrite[%d]: Set=0x%p Binding=%d DstArrayElem=%d NumDesc=%d DescType=%s "), Tabs, Index, DescriptorWrites[Index].dstSet, DescriptorWrites[Index].dstBinding, DescriptorWrites[Index].dstArrayElement, DescriptorWrites[Index].descriptorCount, *GetVkDescriptorTypeString(DescriptorWrites[Index].descriptorType))
1717     Выбор ветви — switch (DescriptorWrites[Index].descriptorType)
1719       Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
1720       Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
1721       Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC
1722       Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC
1723       Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1724         Обновляет DebugLog операцией += с FString::Printf(TEXT("pBufferInfo=0x%p\n"), DescriptorWrites[Index].pBufferInfo)
1726       Если (DescriptorWrites[Index].pBufferInfo)
1728         Цикл — for (uint32 SubIndex = 0; SubIndex < DescriptorWrites[Index].descriptorCount; ++SubIndex)
1730           Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1731             Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tpBufferInfo[%d]: buffer=0x%p, offset=%d, range=%d\n"), Tabs, SubIndex, DescriptorWrites[Index].pBufferInfo->buffer, (int32)DescriptorWrites[Index].pBufferInfo->offset, (int32)DescriptorWrites[Index].pBufferInfo->range)
1736       Иначе
1738         Вызывает ValidationFail()
1740       Выходит из ближайшего цикла или switch — break;
1742       Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
1743       Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
1744       Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1745         Обновляет DebugLog операцией += с FString::Printf(TEXT("pTexelBufferView=0x%p\n"), DescriptorWrites[Index].pTexelBufferView)
1747       Если (DescriptorWrites[Index].pTexelBufferView)
1749         Цикл — for (uint32 SubIndex = 0; SubIndex < DescriptorWrites[Index].descriptorCount; ++SubIndex)
1751           Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1753             Ветка препроцессора — #if VULKAN_ENABLE_BUFFER_TRACKING_LAYER
1754               Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tpTexelBufferView[%d]=0x%p(B:0x%p)\n"), Tabs, SubIndex, DescriptorWrites[Index].pTexelBufferView[SubIndex], FindTrackingBuffer(DescriptorWrites[Index].pTexelBufferView[SubIndex]))
1755               Ветка препроцессора — #else
1756                 Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tpTexelBufferView[%d]=0x%p\n"), Tabs, SubIndex, DescriptorWrites[Index].pTexelBufferView[SubIndex])
1761       Иначе
1763         Вызывает ValidationFail()
1765       Выходит из ближайшего цикла или switch — break;
1767       Ветка VK_DESCRIPTOR_TYPE_SAMPLER
1768       Ветка VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER
1769       Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
1770       Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
1771       Ветка VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT
1772       Ветка default
1773       Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1774         Обновляет DebugLog операцией += с FString::Printf(TEXT("pImageInfo=0x%p\n"), DescriptorWrites[Index].pImageInfo)
1776       Если (DescriptorWrites[Index].pImageInfo)
1778         Цикл — for (uint32 SubIndex = 0; SubIndex < DescriptorWrites[Index].descriptorCount; ++SubIndex)
1780           Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
1781             Вызывает BreakOnTrackingImageView(DescriptorWrites[Index].pImageInfo->imageView)
1783           Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1784             Объявляет — auto* FoundImageInfo = GVulkanTrackingImageViews.Find(DescriptorWrites[Index].pImageInfo->imageView);
1785             Объявляет — VkImage *Image = FoundImageInfo ? &FoundImageInfo->CreateInfo.image : nullptr;
1786             Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tpImageInfo[%d]: Sampler=0x%p, ImageView=0x%p(I:0x%p), imageLayout=%s\n"), Tabs, SubIndex, DescriptorWrites[Index].pImageInfo->sampler, DescriptorWrites[Index].pImageInfo->imageView, Image ? *Image : nullptr, *GetVkImageLayoutString(DescriptorWrites[Index].pImageInfo->imageLayout))
1791       Иначе
1793         Вызывает ValidationFail()
1795       Выходит из ближайшего цикла или switch — break;
1798   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1799     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597586"></a>

## FWrapLayer::CreateFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1816 · function

```
void FWrapLayer::CreateFramebuffer(VkResult Result,VkDevice Device,const VkFramebufferCreateInfo * CreateInfo,VkFramebuffer * Framebuffer)
```

AST · строки 1816–1851

```
1818 Если (Result == VK_RESULT_MAX_ENUM)
1820   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1821     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateFramebuffer(Info=0x%p, OutFramebuffer=0x%p)"), CreateInfo, Framebuffer))
1822     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sVkFramebufferCreateInfo: Flags=%d, RenderPass=0x%p, NumAttachments=%d\n"), Tabs, CreateInfo->flags, CreateInfo->renderPass, CreateInfo->attachmentCount)
1823     Цикл — for (uint32 Index = 0; Index < CreateInfo->attachmentCount; ++Index)
1825       Объявляет — auto* FoundImageInfo = GVulkanTrackingImageViews.Find(CreateInfo->pAttachments[Index]);
1826       Объявляет — VkImage *Image = FoundImageInfo ? &FoundImageInfo->CreateInfo.image : nullptr;
1828       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tAttachment[%d]: ImageView=0x%p(I:0x%p)\n"), Tabs, Index, CreateInfo->pAttachments[Index], Image ? *Image : nullptr)
1830     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\twidth=%d, height=%d, layers=%d\n"), Tabs, CreateInfo->width, CreateInfo->height, CreateInfo->layers)
1833 Иначе
1835   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1836     Вызывает PrintResultAndNamedHandle(Result, TEXT("Framebuffer"), *Framebuffer)
1837     Если (Result == VK_SUCCESS)
1839       Объявляет — FFBInfo Info;
1840       Записывает в Info.Info значение *CreateInfo
1841       Если (CreateInfo->attachmentCount)
1843         Вызывает Info.Attachments.AddUninitialized(CreateInfo->attachmentCount)
1844         Вызывает FMemory::Memcpy(&Info.Attachments[0], CreateInfo->pAttachments, CreateInfo->attachmentCount * sizeof(VkImageView))
1845         Записывает в Info.Info.pAttachments значение &Info.Attachments[0]
1847       Вызывает GFramebufferInfo.Add(*Framebuffer, Info)
```

<a id="sym-1597587"></a>

## FWrapLayer::CreateRenderPass

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1853 · function

```
void FWrapLayer::CreateRenderPass(VkResult Result,VkDevice Device,const VkRenderPassCreateInfo * CreateInfo,VkRenderPass * RenderPass)
```

AST · строки 1853–1949

```
1855 Если (Result == VK_RESULT_MAX_ENUM)
1857   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1858     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateRenderPass(Info=0x%p, OutRenderPass=0x%p)[...]"), CreateInfo, RenderPass))
1859     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tVkRenderPassCreateInfo: NumAttachments=%d, Attachments=0x%p, NumSubPasses=%d, SubPasses=0x%p\n"), Tabs, CreateInfo->attachmentCount, CreateInfo->pAttachments, CreateInfo->subpassCount, CreateInfo->pSubpasses)
1860     Цикл — for (uint32 Index = 0; Index < CreateInfo->attachmentCount; ++Index)
1862       Объявляет — auto GetLoadOpString = [](VkAttachmentLoadOp Op) -> FString { switch (Op) { case VK_ATTACHMENT_LOAD_OP_LOAD: return TEXT("LOAD"); case VK_ATTACHMENT_LOAD_OP_CLEAR: return TEXT("CLEAR"); case VK_ATTACHMENT_LOAD_OP_DONT_CARE: return TEXT("DONT_CARE"); default: return FString::Printf(TEXT("Invalid(%d)"), (uint32)Op); } };
1873       Объявляет — auto GetStoreOpString = [](VkAttachmentStoreOp Op) -> FString { switch(Op) { case VK_ATTACHMENT_STORE_OP_STORE: return TEXT("STORE"); case VK_ATTACHMENT_STORE_OP_DONT_CARE: return TEXT("DONT_CARE"); default: return FString::Printf(TEXT("Invalid(%d)"), (uint32)Op); } };
1884       Объявляет — const VkAttachmentDescription& Desc = CreateInfo->pAttachments[Index];
1885       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tAttachment[%d]: Flags=%s, Format=%s, Samples=%s, Load=%s, Store=%s\n"), Tabs, Index, (Desc.flags == VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT ? TEXT("MAY_ALIAS") : TEXT("0")), *GetVkFormatString(Desc.format), *GetSampleCountString(Desc.samples), *GetLoadOpString(Desc.loadOp), *GetStoreOpString(Desc.storeOp))
1888       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tLoadStencil=%s, StoreStencil=%s, Initial=%s, Final=%s\n"), Tabs, *GetLoadOpString(Desc.stencilLoadOp), *GetStoreOpString(Desc.stencilStoreOp), *VulkanRHI::GetVkImageLayoutString(Desc.initialLayout), *VulkanRHI::GetVkImageLayoutString(Desc.finalLayout))
1892     Цикл — for (uint32 Index = 0; Index < CreateInfo->subpassCount; ++Index)
1894       Объявляет — const VkSubpassDescription& Desc = CreateInfo->pSubpasses[Index];
1895       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tSubpass[%d]: Flags=%d, Bind=%s, NumInputAttach=%d, InputAttach=0x%p, NumColorAttach=%d, ColorAttach=0x%p, DSAttch=0x%p\n"), Tabs, Index, Desc.flags, Desc.pipelineBindPoint == VK_PIPELINE_BIND_POINT_COMPUTE ? TEXT("Compute") : TEXT("Gfx"), Desc.inputAttachmentCount, Desc.pInputAttachments, Desc.colorAttachmentCount, Desc.pColorAttachments, Desc.pDepthStencilAttachment)
1899       Цикл — for (uint32 SubIndex = 0; SubIndex < Desc.inputAttachmentCount; ++SubIndex)
1901         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tInputAttach[%d]: Attach=%d, Layout=%s\n"), Tabs, Index, Desc.pInputAttachments[SubIndex].attachment, *GetVkImageLayoutString(Desc.pInputAttachments[SubIndex].layout))
1904       Цикл — for (uint32 SubIndex = 0; SubIndex < Desc.colorAttachmentCount; ++SubIndex)
1906         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tColorAttach[%d]: Attach=%d, Layout=%s\n"), Tabs, Index, Desc.pColorAttachments[SubIndex].attachment, *GetVkImageLayoutString(Desc.pColorAttachments[SubIndex].layout))
1909       Если (Desc.pDepthStencilAttachment)
1911         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tDSAttach: Attach=%d, Layout=%s\n"), Tabs, Desc.pDepthStencilAttachment->attachment, *GetVkImageLayoutString(Desc.pDepthStencilAttachment->layout))
1928 Иначе
1930   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1931     Вызывает PrintResultAndNamedHandle(Result, TEXT("RenderPass"), *RenderPass)
1932     Если (Result == VK_SUCCESS)
1934       Объявляет — FRenderPassInfo Info;
1935       Записывает в Info.Info значение *CreateInfo
1936       Записывает в Info.Info.pAttachments значение nullptr
1937       Записывает в Info.Info.pSubpasses значение nullptr
1938       Записывает в Info.Info.pDependencies значение nullptr
1939       Вызывает Info.Descriptions.AddUninitialized(CreateInfo->attachmentCount)
1940       Если (CreateInfo->attachmentCount)
1942         Вызывает FMemory::Memcpy(&Info.Descriptions[0], CreateInfo->pAttachments, CreateInfo->attachmentCount * sizeof(VkAttachmentDescription))
1944       Вызывает GRenderPassInfo.Add(*RenderPass, Info)
1946     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597588"></a>

## FWrapLayer::CreateRenderPass::__anonf1efbbee0302

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1863 · function

```
FString FWrapLayer::CreateRenderPass::__anonf1efbbee0302(VkAttachmentLoadOp Op)
```

Лямбда AST · строки 1863–1872

```
1862 Захват лямбды — []
1864 Выбор ветви — switch (Op)
1866   Ветка VK_ATTACHMENT_LOAD_OP_LOAD
1866     Возвращает TEXT("LOAD")
1867   Ветка VK_ATTACHMENT_LOAD_OP_CLEAR
1867     Возвращает TEXT("CLEAR")
1868   Ветка VK_ATTACHMENT_LOAD_OP_DONT_CARE
1868     Возвращает TEXT("DONT_CARE")
1869   Ветка default
1869     Возвращает FString::Printf(TEXT("Invalid(%d)"), (uint32)Op)
```

<a id="sym-1597589"></a>

## FWrapLayer::CreateRenderPass::__anonf1efbbee0402

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1874 · function

```
FString FWrapLayer::CreateRenderPass::__anonf1efbbee0402(VkAttachmentStoreOp Op)
```

Лямбда AST · строки 1874–1882

```
1873 Захват лямбды — []
1875 Выбор ветви — switch(Op)
1877   Ветка VK_ATTACHMENT_STORE_OP_STORE
1877     Возвращает TEXT("STORE")
1878   Ветка VK_ATTACHMENT_STORE_OP_DONT_CARE
1878     Возвращает TEXT("DONT_CARE")
1879   Ветка default
1879     Возвращает FString::Printf(TEXT("Invalid(%d)"), (uint32)Op)
```

<a id="sym-1597590"></a>

## FWrapLayer::CreateRenderPass2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1951 · function

```
void FWrapLayer::CreateRenderPass2KHR(VkResult Result,VkDevice Device,const VkRenderPassCreateInfo2 * CreateInfo,VkRenderPass * RenderPass)
```

AST · строки 1951–2048

```
1953 Если (Result == VK_RESULT_MAX_ENUM)
1955   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1956     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateRenderPass2KHR(Info=0x%p, OutRenderPass=0x%p)[...]"), CreateInfo, RenderPass))
1957     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tVkRenderPassCreateInfo2: Flags=%d, NumAttachments=%d, Attachments=0x%p, NumSubPasses=%d, SubPasses=0x%p\n"), Tabs, CreateInfo->attachmentCount, CreateInfo->pAttachments, CreateInfo->subpassCount, CreateInfo->pSubpasses)
1958     Цикл — for (uint32 Index = 0; Index < CreateInfo->attachmentCount; ++Index)
1960       Объявляет — auto GetLoadOpString = [](VkAttachmentLoadOp Op) -> FString { switch (Op) { case VK_ATTACHMENT_LOAD_OP_LOAD: return TEXT("LOAD"); case VK_ATTACHMENT_LOAD_OP_CLEAR: return TEXT("CLEAR"); case VK_ATTACHMENT_LOAD_OP_DONT_CARE: return TEXT("DONT_CARE"); default: return FString::Printf(TEXT("Invalid(%d)"), (uint32)Op); } };
1971       Объявляет — auto GetStoreOpString = [](VkAttachmentStoreOp Op) -> FString { switch (Op) { case VK_ATTACHMENT_STORE_OP_STORE: return TEXT("STORE"); case VK_ATTACHMENT_STORE_OP_DONT_CARE: return TEXT("DONT_CARE"); default: return FString::Printf(TEXT("Invalid(%d)"), (uint32)Op); } };
1982       Объявляет — const VkAttachmentDescription2& Desc = CreateInfo->pAttachments[Index];
1983       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tAttachment[%d]: Flags=%s, Format=%s, Samples=%s, Load=%s, Store=%s\n"), Tabs, Index, (Desc.flags == VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT ? TEXT("MAY_ALIAS") : TEXT("0")), *GetVkFormatString(Desc.format), *GetSampleCountString(Desc.samples), *GetLoadOpString(Desc.loadOp), *GetStoreOpString(Desc.storeOp))
1986       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tLoadStencil=%s, StoreStencil=%s, Initial=%s, Final=%s\n"), Tabs, *GetLoadOpString(Desc.stencilLoadOp), *GetStoreOpString(Desc.stencilStoreOp), *VulkanRHI::GetVkImageLayoutString(Desc.initialLayout), *VulkanRHI::GetVkImageLayoutString(Desc.finalLayout))
1990     Цикл — for (uint32 Index = 0; Index < CreateInfo->subpassCount; ++Index)
1992       Объявляет — const VkSubpassDescription2& Desc = CreateInfo->pSubpasses[Index];
1993       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tSubpass[%d]: Flags=%d, Bind=%s, NumInputAttach=%d, InputAttach=0x%p, NumColorAttach=%d, ColorAttach=0x%p, DSAttch=0x%p\n"), Tabs, Index, Desc.flags, Desc.pipelineBindPoint == VK_PIPELINE_BIND_POINT_COMPUTE ? TEXT("Compute") : TEXT("Gfx"), Desc.inputAttachmentCount, Desc.pInputAttachments, Desc.colorAttachmentCount, Desc.pColorAttachments, Desc.pDepthStencilAttachment)
1997       Цикл — for (uint32 SubIndex = 0; SubIndex < Desc.inputAttachmentCount; ++SubIndex)
1999         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tInputAttach[%d]: Attach=%d, Layout=%s\n"), Tabs, Index, Desc.pInputAttachments[SubIndex].attachment, *GetVkImageLayoutString(Desc.pInputAttachments[SubIndex].layout))
2002       Цикл — for (uint32 SubIndex = 0; SubIndex < Desc.colorAttachmentCount; ++SubIndex)
2004         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tColorAttach[%d]: Attach=%d, Layout=%s\n"), Tabs, Index, Desc.pColorAttachments[SubIndex].attachment, *GetVkImageLayoutString(Desc.pColorAttachments[SubIndex].layout))
2007       Если (Desc.pDepthStencilAttachment)
2009         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tDSAttach: Attach=%d, Layout=%s\n"), Tabs, Desc.pDepthStencilAttachment->attachment, *GetVkImageLayoutString(Desc.pDepthStencilAttachment->layout))
2011       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\t\tviewMask=%d\n"), Tabs, Desc.viewMask)
2015 Иначе
2017   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2018     Вызывает PrintResultAndNamedHandle(Result, TEXT("RenderPass"), *RenderPass)
2019     Если (Result == VK_SUCCESS)
2021       Объявляет — FRenderPassInfo Info;
2022       Записывает в Info.Info.sType значение CreateInfo->sType
2023       Записывает в Info.Info.attachmentCount значение CreateInfo->attachmentCount
2024       Записывает в Info.Info.dependencyCount значение CreateInfo->dependencyCount
2025       Записывает в Info.Info.subpassCount значение CreateInfo->subpassCount
2026       Записывает в Info.Info.flags значение CreateInfo->flags
2027       Записывает в Info.Info.pAttachments значение nullptr
2028       Записывает в Info.Info.pSubpasses значение nullptr
2029       Записывает в Info.Info.pDependencies значение nullptr
2030       Вызывает Info.Descriptions.AddUninitialized(CreateInfo->attachmentCount)
2031       Цикл — for (uint32 Index = 0; Index < CreateInfo->attachmentCount; ++Index)
2033         Записывает в Info.Descriptions[Index].flags значение CreateInfo->pAttachments[Index].flags
2034         Записывает в Info.Descriptions[Index].format значение CreateInfo->pAttachments[Index].format
2035         Записывает в Info.Descriptions[Index].samples значение CreateInfo->pAttachments[Index].samples
2036         Записывает в Info.Descriptions[Index].loadOp значение CreateInfo->pAttachments[Index].loadOp
2037         Записывает в Info.Descriptions[Index].storeOp значение CreateInfo->pAttachments[Index].storeOp
2038         Записывает в Info.Descriptions[Index].stencilLoadOp значение CreateInfo->pAttachments[Index].stencilLoadOp
2039         Записывает в Info.Descriptions[Index].stencilStoreOp значение CreateInfo->pAttachments[Index].stencilStoreOp
2040         Записывает в Info.Descriptions[Index].initialLayout значение CreateInfo->pAttachments[Index].initialLayout
2041         Записывает в Info.Descriptions[Index].finalLayout значение CreateInfo->pAttachments[Index].finalLayout
2043       Вызывает GRenderPassInfo.Add(*RenderPass, Info)
2045     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597591"></a>

## FWrapLayer::CreateRenderPass2KHR::__anonf1efbbee0502

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1961 · function

```
FString FWrapLayer::CreateRenderPass2KHR::__anonf1efbbee0502(VkAttachmentLoadOp Op)
```

Лямбда AST · строки 1961–1970

```
1960 Захват лямбды — []
1962 Выбор ветви — switch (Op)
1964   Ветка VK_ATTACHMENT_LOAD_OP_LOAD
1964     Возвращает TEXT("LOAD")
1965   Ветка VK_ATTACHMENT_LOAD_OP_CLEAR
1965     Возвращает TEXT("CLEAR")
1966   Ветка VK_ATTACHMENT_LOAD_OP_DONT_CARE
1966     Возвращает TEXT("DONT_CARE")
1967   Ветка default
1967     Возвращает FString::Printf(TEXT("Invalid(%d)"), (uint32)Op)
```

<a id="sym-1597592"></a>

## FWrapLayer::CreateRenderPass2KHR::__anonf1efbbee0602

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 1972 · function

```
FString FWrapLayer::CreateRenderPass2KHR::__anonf1efbbee0602(VkAttachmentStoreOp Op)
```

Лямбда AST · строки 1972–1980

```
1971 Захват лямбды — []
1973 Выбор ветви — switch (Op)
1975   Ветка VK_ATTACHMENT_STORE_OP_STORE
1975     Возвращает TEXT("STORE")
1976   Ветка VK_ATTACHMENT_STORE_OP_DONT_CARE
1976     Возвращает TEXT("DONT_CARE")
1977   Ветка default
1977     Возвращает FString::Printf(TEXT("Invalid(%d)"), (uint32)Op)
```

<a id="sym-1597593"></a>

## FWrapLayer::QueueSubmit

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2050 · function

```
void FWrapLayer::QueueSubmit(VkResult Result,VkQueue Queue,uint32 SubmitCount,const VkSubmitInfo * Submits,VkFence Fence)
```

AST · строки 2050–2092

```
2052 Если (Result == VK_RESULT_MAX_ENUM)
2054   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2055     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkQueueSubmit(Queue=0x%p, Count=%d, Submits=0x%p, Fence=0x%p)"), Queue, SubmitCount, Submits, Fence))
2056     Цикл — for (uint32 Index = 0; Index < SubmitCount; ++Index)
2058       Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%sSubmit[%d]:"), Tabs, Index)
2059       Если (Submits[Index].waitSemaphoreCount > 0)
2061         Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%s\tWaitSemaphores(Mask): "), Tabs, Index)
2062         Цикл — for (uint32 SubIndex = 0; SubIndex < Submits[Index].waitSemaphoreCount; ++SubIndex)
2064           Обновляет DebugLog операцией += с FString::Printf(TEXT("0x%p(%d) "), Submits[Index].pWaitSemaphores[SubIndex], (int32)Submits[Index].pWaitDstStageMask[SubIndex])
2067       Если (Submits[Index].commandBufferCount > 0)
2069         Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%s\tCommandBuffers: "), Tabs, Index)
2070         Цикл — for (uint32 SubIndex = 0; SubIndex < Submits[Index].commandBufferCount; ++SubIndex)
2072           Обновляет DebugLog операцией += с FString::Printf(TEXT("0x%p "), Submits[Index].pCommandBuffers[SubIndex])
2075       Если (Submits[Index].signalSemaphoreCount > 0)
2077         Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%s\tSignalSemaphore: "), Tabs, Index)
2078         Цикл — for (uint32 SubIndex = 0; SubIndex < Submits[Index].signalSemaphoreCount; ++SubIndex)
2080           Обновляет DebugLog операцией += с FString::Printf(TEXT("0x%p "), Submits[Index].pSignalSemaphores[SubIndex])
2086 Иначе
2088   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2089     Вызывает PrintResult(Result)
```

<a id="sym-1597594"></a>

## FWrapLayer::CreateShaderModule

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2094 · function

```
void FWrapLayer::CreateShaderModule(VkResult Result,VkDevice Device,const VkShaderModuleCreateInfo * CreateInfo,VkShaderModule * ShaderModule)
```

AST · строки 2094–2116

```
2096 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2097   Если (Result == VK_RESULT_MAX_ENUM)
2099     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateShaderModule(CreateInfo=0x%p, OutShaderModule=0x%p)[...]"), CreateInfo, ShaderModule))
2110   Иначе
2112     Вызывает PrintResultAndNamedHandle(Result, TEXT("ShaderModule"), *ShaderModule)
2114   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597595"></a>

## FWrapLayer::CreatePipelineCache

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2118 · function

```
void FWrapLayer::CreatePipelineCache(VkResult Result,VkDevice Device,const VkPipelineCacheCreateInfo * CreateInfo,VkPipelineCache * PipelineCache)
```

AST · строки 2118–2131

```
2120 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2121   Если (Result == VK_RESULT_MAX_ENUM)
2123     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreatePipelineCache(CreateInfo=0x%p, OutPipelineCache=0x%p) InitialSize=%d Data=0x%p "), CreateInfo, PipelineCache, (uint32)CreateInfo->initialDataSize, CreateInfo->pInitialData))
2125   Иначе
2127     Вызывает PrintResultAndNamedHandle(Result, TEXT("PipelineCache"), *PipelineCache)
2129   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597596"></a>

## FWrapLayer::CreateCommandPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2133 · function

```
void FWrapLayer::CreateCommandPool(VkResult Result,VkDevice Device,const VkCommandPoolCreateInfo * CreateInfo,VkCommandPool * CommandPool)
```

AST · строки 2133–2146

```
2135 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2136   Если (Result == VK_RESULT_MAX_ENUM)
2138     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateCommandPool(CreateInfo=0x%p, OutCommandPool=0x%p)[...]"), CreateInfo, CommandPool))
2140   Иначе
2142     Вызывает PrintResultAndNamedHandle(Result, TEXT("CommandPool"), *CommandPool)
2144   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597597"></a>

## FWrapLayer::CreateQueryPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2148 · function

```
void FWrapLayer::CreateQueryPool(VkResult Result,VkDevice Device,const VkQueryPoolCreateInfo * CreateInfo,VkQueryPool * QueryPool)
```

AST · строки 2148–2161

```
2150 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2151   Если (Result == VK_RESULT_MAX_ENUM)
2153     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateQueryPool(CreateInfo=0x%p, OutQueryPool=0x%p)[...]"), CreateInfo, QueryPool))
2155   Иначе
2157     Вызывает PrintResultAndNamedHandle(Result, TEXT("QueryPool"), *QueryPool)
2159   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597598"></a>

## FWrapLayer::CreatePipelineLayout

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2163 · function

```
void FWrapLayer::CreatePipelineLayout(VkResult Result,VkDevice Device,const VkPipelineLayoutCreateInfo * CreateInfo,VkPipelineLayout * PipelineLayout)
```

AST · строки 2163–2190

```
2165 Если (Result == VK_RESULT_MAX_ENUM)
2167   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2168     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreatePipelineLayout(CreateInfo=0x%p, OutPipelineLayout=0x%p) NumLayouts=%d"), CreateInfo, PipelineLayout, CreateInfo->setLayoutCount))
2169     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sLayouts: "), Tabs)
2170     Цикл — for (uint32 Index = 0; Index < CreateInfo->setLayoutCount; ++Index)
2172       Обновляет DebugLog операцией += с FString::Printf(TEXT("%d=0x%p "), Index, CreateInfo->pSetLayouts[Index])
2174     Обновляет DebugLog операцией += с '\n'
2177 Иначе
2179   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2180     Вызывает PrintResultAndNamedHandle(Result, TEXT("PipelineLayout"), *PipelineLayout)
```

<a id="sym-1597599"></a>

## FWrapLayer::CreateDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2192 · function

```
void FWrapLayer::CreateDescriptorPool(VkResult Result,VkDevice Device,const VkDescriptorPoolCreateInfo * CreateInfo,VkDescriptorPool * DescriptorPool)
```

AST · строки 2192–2205

```
2194 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2195   Если (Result == VK_RESULT_MAX_ENUM)
2197     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateDescriptorPool(CreateInfo=0x%p, OutDescriptorPool=0x%p)[...]"), CreateInfo, DescriptorPool))
2199   Иначе
2201     Вызывает PrintResultAndNamedHandle(Result, TEXT("DescriptorPool"), *DescriptorPool)
2203   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597600"></a>

## FWrapLayer::CreateSampler

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2208 · function

```
void FWrapLayer::CreateSampler(VkResult Result,VkDevice Device,const VkSamplerCreateInfo * CreateInfo,VkSampler * Sampler)
```

AST · строки 2208–2221

```
2210 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2211   Если (Result == VK_RESULT_MAX_ENUM)
2213     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateSampler(CreateInfo=0x%p, OutSampler=0x%p)[...]"), CreateInfo, Sampler))
2215   Иначе
2217     Вызывает PrintResultAndNamedHandle(Result, TEXT("Sampler"), *Sampler)
2219   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597601"></a>

## FWrapLayer::CreateDevice

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2224 · function

```
void FWrapLayer::CreateDevice(VkResult Result,VkPhysicalDevice PhysicalDevice,const VkDeviceCreateInfo * CreateInfo,VkDevice * Device)
```

AST · строки 2224–2237

```
2226 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2227   Если (Result == VK_RESULT_MAX_ENUM)
2229     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCreateDevice(PhysicalDevice=0x%p, CreateInfo=0x%p, OutDevice=0x%p)[...]"), PhysicalDevice, CreateInfo, Device))
2231   Иначе
2233     Вызывает PrintResultAndNamedHandle(Result, TEXT("Device"), *Device)
2235   Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597602"></a>

## FWrapLayer::GetPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2239 · function

```
void FWrapLayer::GetPhysicalDeviceFeatures(VkResult Result,VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceFeatures * Features)
```

AST · строки 2239–2253

```
2241 Если (Result == VK_RESULT_MAX_ENUM)
2243   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2244     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetPhysicalDeviceFeatures(PhysicalDevice=0x%p, Features=0x%p)[...]"), PhysicalDevice, Features))
2247 Иначе
2249   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2250     Обновляет DebugLog операцией += с FString::Printf(TEXT("VkPhysicalDeviceFeatures [...]\n"))
```

<a id="sym-1597603"></a>

## FWrapLayer::GetPhysicalDeviceFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2255 · function

```
void FWrapLayer::GetPhysicalDeviceFormatProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,VkFormat Format,VkFormatProperties * FormatProperties)
```

AST · строки 2255–2263

```
2257 Если (Result == VK_RESULT_MAX_ENUM)
2259   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2260     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceFormatProperties(PhysicalDevice=0x%p, Format=%d, FormatProperties=0x%p)[...]"), PhysicalDevice, (int32)Format, FormatProperties))
```

<a id="sym-1597604"></a>

## FWrapLayer::GetPhysicalDeviceFormatProperties2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2265 · function

```
void FWrapLayer::GetPhysicalDeviceFormatProperties2(VkResult Result,VkPhysicalDevice PhysicalDevice,VkFormat Format,VkFormatProperties2 * FormatProperties)
```

AST · строки 2265–2273

```
2267 Если (Result == VK_RESULT_MAX_ENUM)
2269   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2270     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceFormatProperties2(PhysicalDevice=0x%p, Format=%d, FormatProperties2=0x%p)[...]"), PhysicalDevice, (int32)Format, FormatProperties))
```

<a id="sym-1597605"></a>

## DumpImageFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2276 · function

```
void DumpImageFormatProperties(const VkImageFormatProperties * pProps)
```

AST · строки 2276–2290

```
2278 Если (pProps)
2280   Обновляет DebugLog операцией += с FString::Printf( TEXT(" -> MaxExtent={ %u, %u, %u } MaxMipLevels=%u MaxArrayLayers=%u SampleCounts=0x%X MaxResourceSize=%llu\n"), pProps->maxExtent.width, pProps->maxExtent.height, pProps->maxMipLevels, pProps->maxArrayLayers, pProps->sampleCounts, pProps->maxResourceSize )
2285 Иначе
2287   Вызывает DumpErrorInvalidPointer(TEXT("VkImageFormatProperties"))
2289 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597606"></a>

## FWrapLayer::GetPhysicalDeviceImageFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2293 · function

```
void FWrapLayer::GetPhysicalDeviceImageFormatProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,VkFormat Format,VkImageType Type,VkImageTiling Tiling,VkImageUsageFlags Usage,VkImageCreateFlags Flags,VkImageFormatProperties * pImageFormatProperties)
```

AST · строки 2293–2310

```
2295 Если (Result == VK_RESULT_MAX_ENUM)
2297   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2298     Вызывает PrintfBeginResult(FString::Printf( TEXT("vkGetPhysicalDeviceImageFormatProperties(PhysicalDevice=0x%p, Format=%s, Type=%d, Tiling=%s, Usage=%d, Flags=%d, pImageFormatProperties=0x%p)[...]"), PhysicalDevice, *GetVkFormatString(Format), (int32)Type, *GetVkImageTilingString(Tiling), (int32)Usage, (int32)Flags, pImageFormatProperties ))
2304 Иначе
2306   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2307     Вызывает DumpImageFormatProperties(pImageFormatProperties)
```

<a id="sym-1597607"></a>

## FWrapLayer::GetPhysicalDeviceImageFormatProperties2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2312 · function

```
void FWrapLayer::GetPhysicalDeviceImageFormatProperties2(VkResult Result,VkPhysicalDevice PhysicalDevice,const VkPhysicalDeviceImageFormatInfo2 * pImageFormatInfo,VkImageFormatProperties2 * pImageFormatProperties)
```

AST · строки 2312–2329

```
2314 Если (Result == VK_RESULT_MAX_ENUM)
2316   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2317     Вызывает PrintfBeginResult(FString::Printf( TEXT("vkGetPhysicalDeviceImageFormatProperties(PhysicalDevice=0x%p, pImageFormatInfo=0x%p, pImageFormatProperties=0x%p)[...]"), PhysicalDevice, pImageFormatInfo, pImageFormatProperties ))
2323 Иначе
2325   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2326     Вызывает DumpImageFormatProperties(pImageFormatProperties->imageFormatProperties)
```

<a id="sym-1597608"></a>

## FWrapLayer::GetPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2331 · function

```
void FWrapLayer::GetPhysicalDeviceProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceProperties * FormatProperties)
```

AST · строки 2331–2339

```
2333 Если (Result == VK_RESULT_MAX_ENUM)
2335   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2336     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceProperties(PhysicalDevice=0x%p, Properties=0x%p)[...]"), PhysicalDevice, FormatProperties))
```

<a id="sym-1597609"></a>

## FWrapLayer::BeginCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2341 · function

```
void FWrapLayer::BeginCommandBuffer(VkResult Result,VkCommandBuffer CommandBuffer,const VkCommandBufferBeginInfo * BeginInfo)
```

AST · строки 2341–2355

```
2343 Если (Result == VK_RESULT_MAX_ENUM)
2345   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2346     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkBeginCommandBuffer(CmdBuffer=0x%p, Info=0x%p)[...]"), CommandBuffer, BeginInfo))
2349 Иначе
2351   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2352     Вызывает PrintResult(Result)
```

<a id="sym-1597610"></a>

## FWrapLayer::EndCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2357 · function

```
void FWrapLayer::EndCommandBuffer(VkResult Result,VkCommandBuffer CommandBuffer)
```

AST · строки 2357–2371

```
2359 Если (Result == VK_RESULT_MAX_ENUM)
2361   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2362     Вызывает CmdPrintfBeginResult(CommandBuffer, FString::Printf(TEXT("vkEndCommandBuffer(Cmd=0x%p)")))
2365 Иначе
2367   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2368     Вызывает PrintResult(Result)
```

<a id="sym-1597611"></a>

## FWrapLayer::CmdResetQueryPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2373 · function

```
void FWrapLayer::CmdResetQueryPool(VkResult Result,VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 FirstQuery,uint32 QueryCount)
```

AST · строки 2373–2381

```
2375 Если (Result == VK_RESULT_MAX_ENUM)
2377   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2378     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdResetQueryPool(QueryPool=0x%p, FirstQuery=%d, NumQueries=%d)"), QueryPool, FirstQuery, QueryCount))
```

<a id="sym-1597612"></a>

## FWrapLayer::CmdWriteTimestamp

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2383 · function

```
void FWrapLayer::CmdWriteTimestamp(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineStageFlagBits PipelineStage,VkQueryPool QueryPool,uint32 Query)
```

AST · строки 2383–2391

```
2385 Если (Result == VK_RESULT_MAX_ENUM)
2387   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2388     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdWriteTimestamp(PipelineStage=%d, QueryPool=0x%p, Query=%d)"), (int32)PipelineStage, QueryPool, Query))
```

<a id="sym-1597613"></a>

## FWrapLayer::CmdBindPipeline

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2393 · function

```
void FWrapLayer::CmdBindPipeline(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipeline Pipeline)
```

AST · строки 2393–2401

```
2395 Если (Result == VK_RESULT_MAX_ENUM)
2397   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2398     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdBindPipeline(BindPoint=%d, Pipeline=0x%p)[...]"), (int32)PipelineBindPoint, Pipeline))
```

<a id="sym-1597614"></a>

## FWrapLayer::CmdPushConstants

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2403 · function

```
void FWrapLayer::CmdPushConstants(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineLayout Layout,VkShaderStageFlags StageFlags,uint32_t Offset,uint32_t Size,const void * pValues)
```

AST · строки 2403–2411

```
2405 Если (Result == VK_RESULT_MAX_ENUM)
2407   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2408     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPushConstants(Layout=0x%p, StageFlags=0x%08X, Offset=%u, Size=%u, pValues=0x%p)"), Layout, StageFlags, Offset, Size, pValues))
```

<a id="sym-1597615"></a>

## FWrapLayer::CmdPushDescriptorSetKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2413 · function

```
void FWrapLayer::CmdPushDescriptorSetKHR(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipelineLayout Layout,uint32_t Set,uint32_t DescriptorWriteCount,const VkWriteDescriptorSet * DescriptorWrites)
```

AST · строки 2413–2421

```
2415 Если (Result == VK_RESULT_MAX_ENUM)
2417   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2418     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPushDescriptorSetKHR()")))
```

<a id="sym-1597616"></a>

## FWrapLayer::CmdPushDescriptorSet2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2423 · function

```
void FWrapLayer::CmdPushDescriptorSet2KHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkPushDescriptorSetInfo * PushDescriptorSetInfo)
```

AST · строки 2423–2431

```
2425 Если (Result == VK_RESULT_MAX_ENUM)
2427   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2428     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPushDescriptorSet2KHR()")))
```

<a id="sym-1597617"></a>

## FWrapLayer::CmdBeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2433 · function

```
void FWrapLayer::CmdBeginRenderPass(VkResult Result,VkCommandBuffer CommandBuffer,const VkRenderPassBeginInfo * RenderPassBegin,VkSubpassContents Contents)
```

AST · строки 2433–2482

```
2435 Если (Result == VK_RESULT_MAX_ENUM)
2437   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2438     Объявляет — auto GetSubpassContents = [](VkSubpassContents InContents) -> FString { switch (InContents) { case VK_SUBPASS_CONTENTS_INLINE: return TEXT("INLINE"); case VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS: return TEXT("SECONDARY_CMD_BUFS"); default: return FString::Printf(TEXT("%d"), (int32)InContents); } };
2447     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("----- vkCmdBeginRenderPass(BeginInfo=0x%p, Contents=%s)"), RenderPassBegin, *GetSubpassContents(Contents)))
2448     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sBeginInfo: RenderPass=0x%p, Framebuffer=0x%p, renderArea=(x:%d, y:%d, %s), clearValues=%d\n"), Tabs, RenderPassBegin->renderPass, RenderPassBegin->framebuffer, RenderPassBegin->renderArea.offset.x, RenderPassBegin->renderArea.offset.y, *GetExtentString(RenderPassBegin->renderArea.extent), RenderPassBegin->clearValueCount)
2453     Цикл — for (uint32 Index = 0; Index < RenderPassBegin->clearValueCount; ++Index)
2455       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tclearValue[%d]=(%s)\n"), Tabs, Index, *GetClearValueString(RenderPassBegin->pClearValues[Index]))
2458     Объявляет — FRenderPassInfo* FoundRPInfo = GRenderPassInfo.Find(RenderPassBegin->renderPass);
2459     Вызывает ensure(FoundRPInfo)
2460     Если (FoundRPInfo)
2462       Объявляет — FFBInfo* FoundFBInfo = GFramebufferInfo.Find(RenderPassBegin->framebuffer);
2463       Вызывает ensure(FoundFBInfo)
2464       Если (FoundFBInfo)
2466         Цикл — for (uint32 Index = 0; Index < FoundFBInfo->Info.attachmentCount; ++Index)
2468           Объявляет — VkImageView View = FoundFBInfo->Attachments[Index];
2469           Объявляет — auto* FoundImageInfo = GVulkanTrackingImageViews.Find(View);
2471           Если (FoundImageInfo)
2473             Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tAttachment[%d]: ImageView=0x%p(I:0x%p)\n"), Tabs, Index, View, FoundImageInfo->CreateInfo.image)
2479     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597618"></a>

## FWrapLayer::CmdBeginRenderPass::__anonf1efbbee0702

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2439 · function

```
FString FWrapLayer::CmdBeginRenderPass::__anonf1efbbee0702(VkSubpassContents InContents)
```

Лямбда AST · строки 2439–2446

```
2438 Захват лямбды — []
2440 Выбор ветви — switch (InContents)
2442   Ветка VK_SUBPASS_CONTENTS_INLINE
2442     Возвращает TEXT("INLINE")
2443   Ветка VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS
2443     Возвращает TEXT("SECONDARY_CMD_BUFS")
2444   Ветка default
2444     Возвращает FString::Printf(TEXT("%d"), (int32)InContents)
```

<a id="sym-1597619"></a>

## FWrapLayer::CmdBeginRenderPass2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2484 · function

```
void FWrapLayer::CmdBeginRenderPass2KHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkRenderPassBeginInfo * RenderPassBegin,const VkSubpassBeginInfo * SubpassBeginInfo)
```

AST · строки 2484–2533

```
2486 Если (Result == VK_RESULT_MAX_ENUM)
2488   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2489     Объявляет — auto GetSubpassContents = [](VkSubpassContents InContents) -> FString { switch (InContents) { case VK_SUBPASS_CONTENTS_INLINE: return TEXT("INLINE"); case VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS: return TEXT("SECONDARY_CMD_BUFS"); default: return FString::Printf(TEXT("%d"), (int32)InContents); } };
2498     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("----- vkCmdBeginRenderPass2KHR(BeginInfo=0x%p, Contents=%s)"), RenderPassBegin, *GetSubpassContents(SubpassBeginInfo->contents)))
2499     Обновляет DebugLog операцией += с FString::Printf(TEXT("%sBeginInfo: RenderPass=0x%p, Framebuffer=0x%p, renderArea=(x:%d, y:%d, %s), clearValues=%d\n"), Tabs, RenderPassBegin->renderPass, RenderPassBegin->framebuffer, RenderPassBegin->renderArea.offset.x, RenderPassBegin->renderArea.offset.y, *GetExtentString(RenderPassBegin->renderArea.extent), RenderPassBegin->clearValueCount)
2504     Цикл — for (uint32 Index = 0; Index < RenderPassBegin->clearValueCount; ++Index)
2506       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tclearValue[%d]=(%s)\n"), Tabs, Index, *GetClearValueString(RenderPassBegin->pClearValues[Index]))
2509     Объявляет — FRenderPassInfo* FoundRPInfo = GRenderPassInfo.Find(RenderPassBegin->renderPass);
2510     Вызывает ensure(FoundRPInfo)
2511     Если (FoundRPInfo)
2513       Объявляет — FFBInfo* FoundFBInfo = GFramebufferInfo.Find(RenderPassBegin->framebuffer);
2514       Вызывает ensure(FoundFBInfo)
2515       Если (FoundFBInfo)
2517         Цикл — for (uint32 Index = 0; Index < FoundFBInfo->Info.attachmentCount; ++Index)
2519           Объявляет — VkImageView View = FoundFBInfo->Attachments[Index];
2520           Объявляет — auto* FoundImageInfo = GVulkanTrackingImageViews.Find(View);
2522           Если (FoundImageInfo)
2524             Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tAttachment[%d]: ImageView=0x%p(I:0x%p)\n"), Tabs, Index, View, FoundImageInfo->CreateInfo.image)
2530     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597620"></a>

## FWrapLayer::CmdBeginRenderPass2KHR::__anonf1efbbee0802

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2490 · function

```
FString FWrapLayer::CmdBeginRenderPass2KHR::__anonf1efbbee0802(VkSubpassContents InContents)
```

Лямбда AST · строки 2490–2497

```
2489 Захват лямбды — []
2491 Выбор ветви — switch (InContents)
2493   Ветка VK_SUBPASS_CONTENTS_INLINE
2493     Возвращает TEXT("INLINE")
2494   Ветка VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS
2494     Возвращает TEXT("SECONDARY_CMD_BUFS")
2495   Ветка default
2495     Возвращает FString::Printf(TEXT("%d"), (int32)InContents)
```

<a id="sym-1597621"></a>

## FWrapLayer::CmdEndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2535 · function

```
void FWrapLayer::CmdEndRenderPass(VkResult Result,VkCommandBuffer CommandBuffer)
```

AST · строки 2535–2543

```
2537 Если (Result == VK_RESULT_MAX_ENUM)
2539   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2540     Вызывает CmdPrintfBegin(CommandBuffer, TEXT("----- vkCmdEndRenderPass()"))
```

<a id="sym-1597622"></a>

## FWrapLayer::CmdEndRenderPass2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2545 · function

```
void FWrapLayer::CmdEndRenderPass2KHR(VkResult Result,VkCommandBuffer CommandBuffer)
```

AST · строки 2545–2553

```
2547 Если (Result == VK_RESULT_MAX_ENUM)
2549   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2550     Вызывает CmdPrintfBegin(CommandBuffer, TEXT("----- vkCmdEndRenderPass2KHR()"))
```

<a id="sym-1597623"></a>

## FWrapLayer::CmdNextSubpass

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2555 · function

```
void FWrapLayer::CmdNextSubpass(VkResult Result,VkCommandBuffer CommandBuffer,VkSubpassContents Contents)
```

AST · строки 2555–2563

```
2557 Если (Result == VK_RESULT_MAX_ENUM)
2559   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2560     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("----- vkNextSubpass(Contents=0x%d)"), (uint32)Contents))
```

<a id="sym-1597624"></a>

## FWrapLayer::CmdBeginRenderingKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2565 · function

```
void FWrapLayer::CmdBeginRenderingKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkRenderingInfo * RenderingInfo)
```

AST · строки 2565–2573

```
2567 Если (Result == VK_RESULT_MAX_ENUM)
2569   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2570     Вызывает CmdPrintfBegin(CommandBuffer, TEXT("----- vkCmdBeginRenderingKHR()"))
```

<a id="sym-1597625"></a>

## FWrapLayer::CmdEndRenderingKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2575 · function

```
void FWrapLayer::CmdEndRenderingKHR(VkResult Result,VkCommandBuffer CommandBuffer)
```

AST · строки 2575–2583

```
2577 Если (Result == VK_RESULT_MAX_ENUM)
2579   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2580     Вызывает CmdPrintfBegin(CommandBuffer, TEXT("----- vkCmdEndRenderingKHR()"))
```

<a id="sym-1597626"></a>

## FWrapLayer::CmdEndRendering2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2585 · function

```
void FWrapLayer::CmdEndRendering2KHR(VkResult Result,VkCommandBuffer CommandBuffer)
```

AST · строки 2585–2593

```
2587 Если (Result == VK_RESULT_MAX_ENUM)
2589   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2590     Вызывает CmdPrintfBegin(CommandBuffer, TEXT("----- vkCmdEndRendering2KHR()"))
```

<a id="sym-1597627"></a>

## FWrapLayer::CmdExecuteCommands

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2595 · function

```
void FWrapLayer::CmdExecuteCommands(VkResult Result,VkCommandBuffer CommandBuffer,uint32 CommandBufferCount,const VkCommandBuffer * pCommandBuffers)
```

AST · строки 2595–2603

```
2597 Если (Result == VK_RESULT_MAX_ENUM)
2599   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2600     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdExecuteCommands(CommandBufferCount=%u, pCommandBuffers=0x%p)"), CommandBufferCount, pCommandBuffers))
```

<a id="sym-1597628"></a>

## FWrapLayer::CmdBeginQuery

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2605 · function

```
void FWrapLayer::CmdBeginQuery(VkResult Result,VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 Query,VkQueryControlFlags Flags)
```

AST · строки 2605–2613

```
2607 Если (Result == VK_RESULT_MAX_ENUM)
2609   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2610     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdBeginQuery(QueryPool=0x%p, Query=%d Flags=%d)"), QueryPool, Query, Flags))
```

<a id="sym-1597629"></a>

## FWrapLayer::CmdEndQuery

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2614 · function

```
void FWrapLayer::CmdEndQuery(VkResult Result,VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 Query)
```

AST · строки 2614–2622

```
2616 Если (Result == VK_RESULT_MAX_ENUM)
2618   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2619     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdEndQuery(QueryPool=0x%p, Query=%d)"), QueryPool, Query))
```

<a id="sym-1597630"></a>

## FWrapLayer::CmdBindVertexBuffers

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2625 · function

```
void FWrapLayer::CmdBindVertexBuffers(VkResult Result,VkCommandBuffer CommandBuffer,uint32 FirstBinding,uint32 BindingCount,const VkBuffer * Buffers,const VkDeviceSize * Offsets)
```

AST · строки 2625–2634

```
2627 Если (Result == VK_RESULT_MAX_ENUM)
2629   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2630     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdBindVertexBuffers(FirstBinding=%d, NumBindings=%d, Buffers=0x%p, Offsets=0x%p)[...]"), FirstBinding, BindingCount, Buffers, Offsets))
2631     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597631"></a>

## FWrapLayer::CmdBindIndexBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2636 · function

```
void FWrapLayer::CmdBindIndexBuffer(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer IndexBuffer,VkDeviceSize Offset,VkIndexType IndexType)
```

AST · строки 2636–2645

```
2638 Если (Result == VK_RESULT_MAX_ENUM)
2640   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2641     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdBindIndexBuffer(Buffer=0x%p, Offset=%d, IndexType=%d)"), IndexBuffer, (int32)Offset, (int32)IndexType))
2642     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597632"></a>

## FWrapLayer::CmdSetViewport

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2647 · function

```
void FWrapLayer::CmdSetViewport(VkResult Result,VkCommandBuffer CommandBuffer,uint32 FirstViewport,uint32 ViewportCount,const VkViewport * Viewports)
```

AST · строки 2647–2655

```
2649 Если (Result == VK_RESULT_MAX_ENUM)
2651   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2652     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetViewport(FirstViewport=%d, ViewportCount=%d, Viewports=0x%p)[...]"), FirstViewport, ViewportCount, Viewports))
```

<a id="sym-1597633"></a>

## FWrapLayer::CmdSetScissor

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2657 · function

```
void FWrapLayer::CmdSetScissor(VkResult Result,VkCommandBuffer CommandBuffer,uint32 FirstScissor,uint32 ScissorCount,const VkRect2D * Scissors)
```

AST · строки 2657–2665

```
2659 Если (Result == VK_RESULT_MAX_ENUM)
2661   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2662     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetScissor(FirstScissor=%d, ScissorCount=%d, Scissors=0x%p)[...]"), FirstScissor, ScissorCount, Scissors))
```

<a id="sym-1597634"></a>

## FWrapLayer::CmdSetLineWidth

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2667 · function

```
void FWrapLayer::CmdSetLineWidth(VkResult Result,VkCommandBuffer CommandBuffer,float LineWidth)
```

AST · строки 2667–2675

```
2669 Если (Result == VK_RESULT_MAX_ENUM)
2671   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2672     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetLineWidth(Width=%f)"), LineWidth))
```

<a id="sym-1597635"></a>

## FWrapLayer::CmdDraw

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2677 · function

```
void FWrapLayer::CmdDraw(VkResult Result,VkCommandBuffer CommandBuffer,uint32 VertexCount,uint32 InstanceCount,uint32 FirstVertex,uint32 FirstInstance)
```

AST · строки 2677–2685

```
2679 Если (Result == VK_RESULT_MAX_ENUM)
2681   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2682     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdDraw(NumVertices=%d, NumInstances=%d, FirstVertex=%d, FirstInstance=%d)"), VertexCount, InstanceCount, FirstVertex, FirstInstance))
```

<a id="sym-1597636"></a>

## FWrapLayer::CmdDrawIndexed

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2687 · function

```
void FWrapLayer::CmdDrawIndexed(VkResult Result,VkCommandBuffer CommandBuffer,uint32 IndexCount,uint32 InstanceCount,uint32 FirstIndex,int32_t VertexOffset,uint32 FirstInstance)
```

AST · строки 2687–2695

```
2689 Если (Result == VK_RESULT_MAX_ENUM)
2691   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2692     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdDrawIndexed(IndexCount=%d, NumInstances=%d, FirstIndex=%d, VertexOffset=%d, FirstInstance=%d)"), IndexCount, InstanceCount, FirstIndex, VertexOffset, FirstInstance))
```

<a id="sym-1597637"></a>

## FWrapLayer::CmdDrawIndirect

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2697 · function

```
void FWrapLayer::CmdDrawIndirect(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset,uint32 DrawCount,uint32 Stride)
```

AST · строки 2697–2705

```
2699 Если (Result == VK_RESULT_MAX_ENUM)
2701   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2702     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdDrawIndirect(Buffer=0x%p, Offset=%d, DrawCount=%d, Stride=%d)"), (void*)Buffer, Offset, DrawCount, Stride))
```

<a id="sym-1597638"></a>

## FWrapLayer::CmdDrawIndexedIndirect

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2707 · function

```
void FWrapLayer::CmdDrawIndexedIndirect(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset,uint32 DrawCount,uint32 Stride)
```

AST · строки 2707–2715

```
2709 Если (Result == VK_RESULT_MAX_ENUM)
2711   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2712     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdDrawIndexedIndirect(Buffer=0x%p, Offset=%d, DrawCount=%d, Stride=%d)"), (void*)Buffer, Offset, DrawCount, Stride))
```

<a id="sym-1597639"></a>

## FWrapLayer::CmdDispatch

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2717 · function

```
void FWrapLayer::CmdDispatch(VkResult Result,VkCommandBuffer CommandBuffer,uint32 X,uint32 Y,uint32 Z)
```

AST · строки 2717–2725

```
2719 Если (Result == VK_RESULT_MAX_ENUM)
2721   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2722     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdDispatch(X=%d, Y=%d Z=%d)"), X, Y, Z))
```

<a id="sym-1597640"></a>

## FWrapLayer::CmdDispatchIndirect

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2727 · function

```
void FWrapLayer::CmdDispatchIndirect(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer Buffer,VkDeviceSize Offset)
```

AST · строки 2727–2735

```
2729 Если (Result == VK_RESULT_MAX_ENUM)
2731   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2732     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdDispatchIndirect(Buffer=0x%p, Offset=%d)"), (void*)Buffer, Offset))
```

<a id="sym-1597641"></a>

## FWrapLayer::CmdCopyImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2737 · function

```
void FWrapLayer::CmdCopyImage(VkResult Result,VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkImageCopy * Regions)
```

AST · строки 2737–2765

```
2739 Если (Result == VK_RESULT_MAX_ENUM)
2741   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2742     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdCopyImage(SrcImage=0x%p, SrcImageLayout=%d, DstImage=0x%p, DstImageLayout=%d, RegionCount=%d, Regions=0x%p)[...]"), SrcImage, (int32)SrcImageLayout, DstImage, (int32)DstImageLayout, RegionCount, Regions))
2744   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
2745     Вызывает BreakOnTrackingImage(SrcImage)
2746     Вызывает BreakOnTrackingImage(DstImage)
2747     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
2748     Объявляет — FTrackingImage* FoundSrc = GVulkanTrackingImageLayouts.Find(SrcImage);
2749     Объявляет — FTrackingImage* FoundDest = GVulkanTrackingImageLayouts.Find(DstImage);
2750     Вызывает ensure(FoundSrc && FoundDest)
2751     Если (FoundSrc && FoundDest)
2753       Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
2755         Вызывает ensure(Regions[Index].srcSubresource.layerCount == Regions[Index].dstSubresource.layerCount)
2756         Цикл — for (uint32 LIndex = 0; LIndex < Regions[Index].srcSubresource.layerCount; ++LIndex)
2758           Вызывает ensure(FoundSrc->ArrayLayouts[Regions[Index].srcSubresource.baseArrayLayer + LIndex][Regions[Index].srcSubresource.mipLevel] == SrcImageLayout)
2759           Вызывает ensure(FoundDest->ArrayLayouts[Regions[Index].dstSubresource.baseArrayLayer + LIndex][Regions[Index].dstSubresource.mipLevel] == DstImageLayout)
```

<a id="sym-1597642"></a>

## FWrapLayer::CmdCopyBufferToImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2769 · function

```
void FWrapLayer::CmdCopyBufferToImage(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer SrcBuffer,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkBufferImageCopy * Regions)
```

AST · строки 2769–2799

```
2771 Если (Result == VK_RESULT_MAX_ENUM)
2773   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2774     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdCopyBufferToImage(SrcBuffer=0x%p, DstImage=0x%p, DstImageLayout=%s, NumRegions=%d, Regions=0x%p)"), SrcBuffer, DstImage, *GetVkImageLayoutString(DstImageLayout), RegionCount, Regions))
2776     Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
2778       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sRegion[%d]: %s\n"), Tabs, Index, *GetBufferImageCopyString(Regions[Index]))
2780     Вызывает FlushDebugWrapperLog()
2782   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
2783     Вызывает BreakOnTrackingImage(DstImage)
2784     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
2785     Объявляет — FTrackingImage* FoundDest = GVulkanTrackingImageLayouts.Find(DstImage);
2786     Вызывает ensure(FoundDest)
2787     Если (FoundDest)
2789       Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
2791         Цикл — for (uint32 LIndex = 0; LIndex < Regions[Index].imageSubresource.layerCount; ++LIndex)
2793           Вызывает ensure(FoundDest->ArrayLayouts[Regions[Index].imageSubresource.baseArrayLayer + LIndex][Regions[Index].imageSubresource.mipLevel] == DstImageLayout)
```

<a id="sym-1597643"></a>

## FWrapLayer::CmdCopyImageToBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2801 · function

```
void FWrapLayer::CmdCopyImageToBuffer(VkResult Result,VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkBuffer DstBuffer,uint32 RegionCount,const VkBufferImageCopy * Regions)
```

AST · строки 2801–2815

```
2803 Если (Result == VK_RESULT_MAX_ENUM)
2805   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2806     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdCopyImageToBuffer(SrcImage=0x%p, SrcImageLayout=%s, SrcBuffer=0x%p, NumRegions=%d, Regions=0x%p)"), SrcImage, *GetVkImageLayoutString(SrcImageLayout), DstBuffer, RegionCount, Regions))
2808     Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
2810       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sRegion[%d]: %s\n"), Tabs, Index, *GetBufferImageCopyString(Regions[Index]))
2812     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597644"></a>

## FWrapLayer::CmdCopyBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2817 · function

```
void FWrapLayer::CmdCopyBuffer(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer SrcBuffer,VkBuffer DstBuffer,uint32 RegionCount,const VkBufferCopy * Regions)
```

AST · строки 2817–2831

```
2819 Если (Result == VK_RESULT_MAX_ENUM)
2821   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2822     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdCopyBuffer(SrcBuffer=0x%p, DstBuffer=0x%p, NumRegions=%d, Regions=0x%p)"), SrcBuffer, DstBuffer, RegionCount, Regions))
2823     Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
2825       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sRegion[%d]: SrcOffset=%d DestOffset=%d Size=%d\n"), Tabs, Index, (int32)Regions[Index].srcOffset, (int32)Regions[Index].dstOffset, (int32)Regions[Index].size)
2828     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597645"></a>

## FWrapLayer::CmdBlitImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2833 · function

```
void FWrapLayer::CmdBlitImage(VkResult Result,VkCommandBuffer CommandBuffer,VkImage SrcImage,VkImageLayout SrcImageLayout,VkImage DstImage,VkImageLayout DstImageLayout,uint32 RegionCount,const VkImageBlit * Regions,VkFilter Filter)
```

AST · строки 2833–2863

```
2835 Если (Result == VK_RESULT_MAX_ENUM)
2837   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2838     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdBlitImage(SrcImage=0x%p, SrcImageLayout=%d, DstImage=0x%p, DstImageLayout=%d, RegionCount=%d, Regions=0x%p, Filter=%d)[...]"), SrcImage, (int32)SrcImageLayout, DstImage, (int32)DstImageLayout, RegionCount, Regions, (int32)Filter))
2840     Вызывает FlushDebugWrapperLog()
2842   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
2843     Вызывает BreakOnTrackingImage(SrcImage)
2844     Вызывает BreakOnTrackingImage(DstImage)
2845     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
2846     Объявляет — FTrackingImage* FoundSrc = GVulkanTrackingImageLayouts.Find(SrcImage);
2847     Объявляет — FTrackingImage* FoundDest = GVulkanTrackingImageLayouts.Find(DstImage);
2848     Вызывает ensure(FoundSrc && FoundDest)
2849     Если (FoundSrc && FoundDest)
2851       Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
2853         Вызывает ensure(Regions[Index].srcSubresource.layerCount == Regions[Index].dstSubresource.layerCount)
2854         Цикл — for (uint32 LIndex = 0; LIndex < Regions[Index].srcSubresource.layerCount; ++LIndex)
2856           Вызывает ensure(FoundSrc->ArrayLayouts[Regions[Index].srcSubresource.baseArrayLayer + LIndex][Regions[Index].srcSubresource.mipLevel] == SrcImageLayout)
2857           Вызывает ensure(FoundDest->ArrayLayouts[Regions[Index].dstSubresource.baseArrayLayer + LIndex][Regions[Index].dstSubresource.mipLevel] == DstImageLayout)
```

<a id="sym-1597646"></a>

## DumpImageSubresourceLayout

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2866 · function

```
void DumpImageSubresourceLayout(VkSubresourceLayout * pLayout)
```

AST · строки 2866–2877

```
2868 Если (pLayout)
2870   Обновляет DebugLog операцией += с FString::Printf(TEXT("VkSubresourceLayout: [...]\n"))
2872 Иначе
2874   Вызывает DumpErrorInvalidPointer(TEXT("VkSubresourceLayout"))
2876 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597647"></a>

## FWrapLayer::GetImageSubresourceLayout

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2880 · function

```
void FWrapLayer::GetImageSubresourceLayout(VkResult Result,VkDevice Device,VkImage Image,const VkImageSubresource * Subresource,VkSubresourceLayout * Layout)
```

AST · строки 2880–2895

```
2882 Если (Result == VK_RESULT_MAX_ENUM)
2884   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2885     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetImageSubresourceLayout(Image=0x%p, Subresource=0x%p, OutLayout=0x%p)"), Image, Subresource, Layout))
2886     Вызывает FlushDebugWrapperLog()
2889 Иначе
2891   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2892     Вызывает DumpImageSubresourceLayout(Layout)
```

<a id="sym-1597648"></a>

## FWrapLayer::GetImageSubresourceLayout2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2897 · function

```
void FWrapLayer::GetImageSubresourceLayout2(VkResult Result,VkDevice Device,VkImage Image,const VkImageSubresource2KHR * Subresource,VkSubresourceLayout2KHR * Layout)
```

AST · строки 2897–2912

```
2899 Если (Result == VK_RESULT_MAX_ENUM)
2901   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2902     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetImageSubresourceLayout2(Image=0x%p, Subresource=0x%p, OutLayout=0x%p)"), (void*)Image, Subresource, Layout))
2903     Вызывает FlushDebugWrapperLog()
2906 Иначе
2908   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2909     Вызывает DumpImageSubresourceLayout(Layout->layout)
```

<a id="sym-1597649"></a>

## FWrapLayer::GetSwapChainImagesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2914 · function

```
void FWrapLayer::GetSwapChainImagesKHR(VkResult Result,VkDevice Device,VkSwapchainKHR Swapchain,uint32_t * SwapchainImageCount,VkImage * SwapchainImages)
```

AST · строки 2914–2952

```
2916 Если (Result == VK_RESULT_MAX_ENUM)
2918   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2919     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetSwapchainImagesKHR(Swapchain=0x%p, OutSwapchainImageCount=0x%p, OutSwapchainImages=0x%p)\n"), Swapchain, SwapchainImageCount, SwapchainImages))
2920     Вызывает FlushDebugWrapperLog()
2923 Иначе
2925   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2926     Вызывает PrintResult(Result)
2927     Если (SwapchainImages)
2929       Цикл — for (uint32 Index = 0; Index < *SwapchainImageCount; ++Index)
2931         Обновляет DebugLog операцией += с FString::Printf(TEXT("%sImage[%d]=0x%p\n"), Tabs, Index, SwapchainImages[Index])
2934     Иначе
2936       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sNumImages=%d\n"), Tabs, *SwapchainImageCount)
2939   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
2940     Если (SwapchainImages)
2942       Объявляет — FScopeLock ScopeLock(&GTrackingCS);
2943       Цикл — for (uint32 Index = 0; Index < *SwapchainImageCount; ++Index)
2945         Вызывает BreakOnTrackingImage(SwapchainImages[Index])
2946         Объявляет — FTrackingImage& TrackingImage = GVulkanTrackingImageLayouts.FindOrAdd(SwapchainImages[Index]);
2947         Вызывает TrackingImage.Setup(1, 1, VK_IMAGE_LAYOUT_UNDEFINED, true)
```

<a id="sym-1597650"></a>

## FWrapLayer::CmdClearAttachments

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2954 · function

```
void FWrapLayer::CmdClearAttachments(VkResult Result,VkCommandBuffer CommandBuffer,uint32 AttachmentCount,const VkClearAttachment * Attachments,uint32 RectCount,const VkClearRect * Rects)
```

AST · строки 2954–2974

```
2956 Если (Result == VK_RESULT_MAX_ENUM)
2958   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2959     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdClearAttachments(AttachmentCount=%d, Attachments=0x%p, RectCount=%d, Rects=0x%p)"), AttachmentCount, Attachments, RectCount, Rects))
2960     Цикл — for (uint32 Index = 0; Index < AttachmentCount; ++Index)
2962       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sAttachment[%d]= aspect=%s ColorAtt=%d ClearValue=%s\n"), Tabs, Index, *GetAspectMaskString(Attachments[Index].aspectMask), Attachments[Index].colorAttachment, *GetClearValueString(Attachments[Index].clearValue))
2966     Цикл — for (uint32 Index = 0; Index < RectCount; ++Index)
2968       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sRects[%d]= Rect=(%s) BaseArrayLayer=%d NumLayers=%d\n"), Tabs, Index, *GetRectString(Rects[Index].rect), Rects[Index].baseArrayLayer, Rects[Index].layerCount)
2971     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597651"></a>

## FWrapLayer::CmdClearColorImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2976 · function

```
void FWrapLayer::CmdClearColorImage(VkResult Result,VkCommandBuffer CommandBuffer,VkImage Image,VkImageLayout ImageLayout,const VkClearColorValue * Color,uint32 RangeCount,const VkImageSubresourceRange * Ranges)
```

AST · строки 2976–2989

```
2978 Если (Result == VK_RESULT_MAX_ENUM)
2980   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2981     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdClearColorImage(Image=0x%p, ImageLayout=%s, Color=%s, RangeCount=%d, Ranges=0x%p)"), Image, *GetVkImageLayoutString(ImageLayout), *GetClearColorValueString(*Color), RangeCount, Ranges))
2982     Цикл — for (uint32 Index = 0; Index < RangeCount; ++Index)
2984       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sRange[%d]= %s\n"), Tabs, Index, *GetImageSubResourceRangeString(Ranges[Index]))
2986     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597652"></a>

## FWrapLayer::CmdClearDepthStencilImage

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 2991 · function

```
void FWrapLayer::CmdClearDepthStencilImage(VkResult Result,VkCommandBuffer CommandBuffer,VkImage Image,VkImageLayout ImageLayout,const VkClearDepthStencilValue * DepthStencil,uint32 RangeCount,const VkImageSubresourceRange * Ranges)
```

AST · строки 2991–3004

```
2993 Если (Result == VK_RESULT_MAX_ENUM)
2995   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
2996     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdClearDepthStencilImage(Image=0x%p, ImageLayout=%s, DepthStencil=%s, RangeCount=%d, Ranges=0x%p)"), Image, *GetVkImageLayoutString(ImageLayout), *GetClearDepthStencilValueString(*DepthStencil), RangeCount, Ranges))
2997     Цикл — for (uint32 Index = 0; Index < RangeCount; ++Index)
2999       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sRange[%d]= %s\n"), Tabs, Index, *GetImageSubResourceRangeString(Ranges[Index]))
3001     Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597653"></a>

## FWrapLayer::QueuePresent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3006 · function

```
void FWrapLayer::QueuePresent(VkResult Result,VkQueue Queue,const VkPresentInfoKHR * PresentInfo)
```

AST · строки 3006–3038

```
3008 Если (Result == VK_RESULT_MAX_ENUM)
3010   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3011     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkQueuePresentKHR(Queue=0x%p, Info=0x%p)[...]"), Queue, PresentInfo))
3013     Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%sPresentInfo: Results=0x%p"), Tabs, PresentInfo->pResults)
3014     Если (PresentInfo->waitSemaphoreCount > 0)
3016       Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%s\tWaitSemaphores: "), Tabs)
3017       Цикл — for (uint32 SubIndex = 0; SubIndex < PresentInfo->waitSemaphoreCount; ++SubIndex)
3019         Обновляет DebugLog операцией += с FString::Printf(TEXT("0x%p "), PresentInfo->pWaitSemaphores[SubIndex])
3022     Если (PresentInfo->swapchainCount > 0)
3024       Обновляет DebugLog операцией += с FString::Printf(TEXT("\n%s\tSwapchains (ImageIndex): "), Tabs)
3025       Цикл — for (uint32 SubIndex = 0; SubIndex < PresentInfo->swapchainCount; ++SubIndex)
3027         Обновляет DebugLog операцией += с FString::Printf(TEXT("0x%p(%d)"), PresentInfo->pSwapchains[SubIndex], PresentInfo->pImageIndices[SubIndex])
3032 Иначе
3034   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3035     Вызывает PrintResult(Result)
```

<a id="sym-1597654"></a>

## FWrapLayer::CreateGraphicsPipelines

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3040 · function

```
void FWrapLayer::CreateGraphicsPipelines(VkResult Result,VkDevice Device,VkPipelineCache PipelineCache,uint32 CreateInfoCount,const VkGraphicsPipelineCreateInfo * CreateInfos,VkPipeline * Pipelines)
```

AST · строки 3040–3086

```
3042 Если (Result == VK_RESULT_MAX_ENUM)
3044   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3045     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateGraphicsPipelines(PipelineCache=0x%p, CreateInfoCount=%d, CreateInfos=0x%p, OutPipelines=0x%p)[...]"), PipelineCache, CreateInfoCount, CreateInfos, Pipelines))
3046     Цикл — for (uint32 Index = 0; Index < CreateInfoCount; ++Index)
3048       Объявляет — const VkGraphicsPipelineCreateInfo& CreateInfo = CreateInfos[Index];
3049       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s%d: Flags=%d Stages=%d Layout=0x%p RenderPass=0x%p Subpass=%d\n"), Tabs, Index, CreateInfo.flags, CreateInfo.stageCount, (void*)CreateInfo.layout, (void*)CreateInfo.renderPass, CreateInfo.subpass)
3051       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tDepth Test %d Write %d %s Bounds %d (min %f max %f) Stencil %d\n"), Tabs, CreateInfo.pDepthStencilState->depthTestEnable, CreateInfo.pDepthStencilState->depthWriteEnable, *GetVkCompareOpString(CreateInfo.pDepthStencilState->depthCompareOp), CreateInfo.pDepthStencilState->depthBoundsTestEnable, CreateInfo.pDepthStencilState->minDepthBounds, CreateInfo.pDepthStencilState->maxDepthBounds, CreateInfo.pDepthStencilState->stencilTestEnable)
3053       Объявляет — auto PrintStencilOp = [](const VkStencilOpState& State) { return FString::Printf(TEXT("Fail %s Pass %s DepthFail %s Compare %s CompareMask 0x%x WriteMask 0x%x Ref 0x%0x"), *GetVkStencilOpString(State.failOp), *GetVkStencilOpString(State.passOp), *GetVkStencilOpString(State.depthFailOp), *GetVkCompareOpString(State.compareOp), State.compareMask, State.writeMask, State.reference); };
3058       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tFront: %s\n"), Tabs, *PrintStencilOp(CreateInfo.pDepthStencilState->front))
3059       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\t\tBack: %s\n"), Tabs, *PrintStencilOp(CreateInfo.pDepthStencilState->back))
3079 Иначе
3081   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3083     Вызывает PrintResultAndNamedHandle(Result, TEXT("Pipeline"), Pipelines[0])
```

<a id="sym-1597655"></a>

## FWrapLayer::CreateGraphicsPipelines::__anonf1efbbee0902

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3054 · function

```
FWrapLayer::CreateGraphicsPipelines::__anonf1efbbee0902(const VkStencilOpState& State)
```

Лямбда AST · строки 3054–3056

```
3053 Захват лямбды — []
3055 Возвращает FString::Printf(TEXT("Fail %s Pass %s DepthFail %s Compare %s CompareMask 0x%x WriteMask 0x%x Ref 0x%0x"), *GetVkStencilOpString(State.failOp), *GetVkStencilOpString(State.passOp), *GetVkStencilOpString(State.depthFailOp), *GetVkCompareOpString(State.compareOp), State.compareMask, State.writeMask, State.reference)
```

<a id="sym-1597656"></a>

## FWrapLayer::GetDeviceQueue

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3088 · function

```
void FWrapLayer::GetDeviceQueue(VkResult Result,VkDevice Device,uint32 QueueFamilyIndex,uint32 QueueIndex,VkQueue * Queue)
```

AST · строки 3088–3102

```
3090 Если (Result == VK_RESULT_MAX_ENUM)
3092   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3093     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetDeviceQueue(QueueFamilyIndex=%d, QueueIndex=%d, OutQueue=0x%p)\n"), QueueFamilyIndex, QueueIndex, Queue))
3096 Иначе
3098   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3099     Вызывает PrintResultAndNamedHandle(VK_SUCCESS, TEXT("Queue"), *Queue)
```

<a id="sym-1597657"></a>

## FWrapLayer::DeviceWaitIdle

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3104 · function

```
void FWrapLayer::DeviceWaitIdle(VkResult Result,VkDevice Device)
```

AST · строки 3104–3118

```
3106 Если (Result == VK_RESULT_MAX_ENUM)
3108   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3109     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkDeviceWaitIdle()")))
3112 Иначе
3114   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3115     Вызывает PrintResult(Result)
```

<a id="sym-1597658"></a>

## FWrapLayer::MapMemory

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3120 · function

```
void FWrapLayer::MapMemory(VkResult Result,VkDevice Device,VkDeviceMemory Memory,VkDeviceSize Offset,VkDeviceSize Size,VkMemoryMapFlags Flags,void ** Data)
```

AST · строки 3120–3134

```
3122 Если (Result == VK_RESULT_MAX_ENUM)
3124   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3125     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkMapMemory(DevMem=0x%p, Off=%d, Size=%d, Flags=0x%x, OutData=0x%p)\n"), Memory, (uint32)Offset, (uint32)Size, Flags, Data))
3128 Иначе
3130   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3131     Вызывает PrintResultAndPointer(Result, *Data)
```

<a id="sym-1597659"></a>

## FWrapLayer::UnmapMemory

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3136 · function

```
void FWrapLayer::UnmapMemory(VkResult Result,VkDevice Device,VkDeviceMemory Memory)
```

AST · строки 3136–3147

```
3138 Если (Result == VK_RESULT_MAX_ENUM)
3140   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3141     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkUnmapMemory(DevMem=0x%p)\n"), Memory))
3144 Иначе
```

<a id="sym-1597660"></a>

## DumpCommittedMemoryInBytes

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3150 · function

```
void DumpCommittedMemoryInBytes(VkDeviceSize * pCommittedMemoryInBytes)
```

AST · строки 3150–3161

```
3152 Если (pCommittedMemoryInBytes)
3154   Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> Size=%llu\n"), *pCommittedMemoryInBytes)
3156 Иначе
3158   Вызывает DumpErrorInvalidPointer(TEXT("VkDeviceSize"))
3160 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597661"></a>

## FWrapLayer::GetDeviceMemoryCommitment

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3164 · function

```
void FWrapLayer::GetDeviceMemoryCommitment(VkResult Result,VkDevice Device,VkDeviceMemory Memory,VkDeviceSize * pCommittedMemoryInBytes)
```

AST · строки 3164–3176

```
3166 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3167   Если (Result == VK_RESULT_MAX_ENUM)
3169     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetDeviceMemoryCommitment(Memory=0x%p, pCommittedMemoryInBytes=0x%p)"), Memory, pCommittedMemoryInBytes))
3171   Иначе
3173     Вызывает DumpCommittedMemoryInBytes(pCommittedMemoryInBytes)
```

<a id="sym-1597662"></a>

## FWrapLayer::BindBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3178 · function

```
void FWrapLayer::BindBufferMemory(VkResult Result,VkDevice Device,VkBuffer Buffer,VkDeviceMemory Memory,VkDeviceSize MemoryOffset)
```

AST · строки 3178–3192

```
3180 Если (Result == VK_RESULT_MAX_ENUM)
3182   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3183     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkBindBufferMemory(Buffer=0x%p, Memory=0x%p, MemoryOffset=%llu)\n"), Buffer, Memory, MemoryOffset))
3186 Иначе
3188   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3189     Вызывает PrintResult(Result)
```

<a id="sym-1597663"></a>

## FWrapLayer::BindImageMemory

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3194 · function

```
void FWrapLayer::BindImageMemory(VkResult Result,VkDevice Device,VkImage Image,VkDeviceMemory Memory,VkDeviceSize MemoryOffset)
```

AST · строки 3194–3208

```
3196 Если (Result == VK_RESULT_MAX_ENUM)
3198   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3199     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkBindImageMemory(Image=0x%p, DevMem=0x%p, MemOff=%d)\n"), Image, Memory, (uint32)MemoryOffset))
3202 Иначе
3204   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3205     Вызывает PrintResult(Result)
```

<a id="sym-1597664"></a>

## FWrapLayer::GetFenceStatus

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3210 · function

```
void FWrapLayer::GetFenceStatus(VkResult Result,VkDevice Device,VkFence Fence)
```

AST · строки 3210–3224

```
3212 Если (Result == VK_RESULT_MAX_ENUM)
3214   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3215     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetFenceStatus(Fence=0x%p)"), Fence))
3218 Иначе
3220   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3221     Вызывает PrintResult(Result)
```

<a id="sym-1597665"></a>

## FWrapLayer::GetQueryPoolResults

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3226 · function

```
void FWrapLayer::GetQueryPoolResults(VkResult Result,VkDevice Device,VkQueryPool QueryPool,uint32 FirstQuery,uint32 QueryCount,size_t DataSize,void * Data,VkDeviceSize Stride,VkQueryResultFlags Flags)
```

AST · строки 3226–3240

```
3228 Если (Result == VK_RESULT_MAX_ENUM)
3230   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3231     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetQueryPoolResults(QueryPool=0x%p, FirstQuery=%d, QueryCount=%d, DataSize=%d, Data=0x%p, Stride=%d, Flags=%d)[...]"), QueryPool, FirstQuery, QueryCount, (int32)DataSize, Data, Stride, Flags))
3234 Иначе
3236   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3237     Вызывает PrintResult(Result)
```

<a id="sym-1597666"></a>

## FWrapLayer::CreateComputePipelines

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3242 · function

```
void FWrapLayer::CreateComputePipelines(VkResult Result,VkDevice Device,VkPipelineCache PipelineCache,uint32 CreateInfoCount,const VkComputePipelineCreateInfo * CreateInfos,VkPipeline * Pipelines)
```

AST · строки 3242–3257

```
3244 Если (Result == VK_RESULT_MAX_ENUM)
3246   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3247     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateComputePipelines(PipelineCache=0x%p, CreateInfoCount=%d, CreateInfos=0x%p, OutPipelines=0x%p)[...]\n"), PipelineCache, CreateInfoCount, CreateInfos, Pipelines))
3250 Иначе
3252   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3254     Вызывает PrintResultAndNamedHandle(Result, TEXT("Pipeline"), Pipelines[0])
```

<a id="sym-1597667"></a>

## FWrapLayer::ResetCommandPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3259 · function

```
void FWrapLayer::ResetCommandPool(VkResult Result,VkDevice Device,VkCommandPool CommandPool,VkCommandPoolResetFlags Flags)
```

AST · строки 3259–3273

```
3261 Если (Result == VK_RESULT_MAX_ENUM)
3263   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3264     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkResetCommandPool(CommandPool=0x%p, Flags=0x%08X)"), CommandPool, Flags))
3267 Иначе
3269   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3270     Вызывает PrintResult(Result)
```

<a id="sym-1597668"></a>

## FWrapLayer::TrimCommandPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3275 · function

```
void FWrapLayer::TrimCommandPool(VkResult Result,VkDevice Device,VkCommandPool CommandPool,VkCommandPoolTrimFlags Flags)
```

AST · строки 3275–3289

```
3277 Если (Result == VK_RESULT_MAX_ENUM)
3279   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3280     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkTrimCommandPool(CommandPool=0x%p, Flags=0x%08X)"), CommandPool, Flags))
3283 Иначе
3285   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3286     Вызывает PrintResult(Result)
```

<a id="sym-1597669"></a>

## FWrapLayer::AllocateCommandBuffers

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3291 · function

```
void FWrapLayer::AllocateCommandBuffers(VkResult Result,VkDevice Device,const VkCommandBufferAllocateInfo * AllocateInfo,VkCommandBuffer * CommandBuffers)
```

AST · строки 3291–3305

```
3293 Если (Result == VK_RESULT_MAX_ENUM)
3295   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3296     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkAllocateCommandBuffers(AllocateInfo=0x%p, OutCommandBuffers=0x%p)[...]\n"), AllocateInfo, CommandBuffers))
3299 Иначе
3301   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3302     Вызывает PrintResultAndNamedHandle(Result, TEXT("CommandBuffers"), *CommandBuffers)
```

<a id="sym-1597670"></a>

## FWrapLayer::CreateSwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3307 · function

```
void FWrapLayer::CreateSwapchainKHR(VkResult Result,VkDevice Device,const VkSwapchainCreateInfoKHR * CreateInfo,VkSwapchainKHR * Swapchain)
```

AST · строки 3307–3321

```
3309 Если (Result == VK_RESULT_MAX_ENUM)
3311   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3312     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkCreateSwapchainKHR(SwapChainInfo=0x%p, OutSwapChain=0x%p)[...]"), CreateInfo, Swapchain))
3315 Иначе
3317   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3318     Вызывает PrintResultAndNamedHandle(Result, TEXT("SwapChain"), *Swapchain)
```

<a id="sym-1597671"></a>

## FWrapLayer::AcquireNextImageKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3323 · function

```
void FWrapLayer::AcquireNextImageKHR(VkResult Result,VkDevice Device,VkSwapchainKHR Swapchain,uint64_t Timeout,VkSemaphore Semaphore,VkFence Fence,uint32_t * ImageIndex)
```

AST · строки 3323–3337

```
3325 Если (Result == VK_RESULT_MAX_ENUM)
3327   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3328     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkAcquireNextImageKHR(Swapchain=0x%p, Timeout=0x%llx, Semaphore=0x%p, Fence=0x%p, OutImageIndex=0x%p)[...]\n"), Swapchain, Timeout, Semaphore, Fence, ImageIndex))
3331 Иначе
3333   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3334     Вызывает PrintResultAndNamedHandle(Result, TEXT("ImageIndex"), *ImageIndex)
```

<a id="sym-1597672"></a>

## FWrapLayer::FreeMemory

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3339 · function

```
void FWrapLayer::FreeMemory(VkResult Result,VkDevice Device,VkDeviceMemory Memory)
```

AST · строки 3339–3347

```
3341 Если (Result == VK_RESULT_MAX_ENUM)
3343   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3344     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkFreeMemory(DevMem=0x%p)"), Memory))
```

<a id="sym-1597673"></a>

## FWrapLayer::DestroyFence

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3350 · function

```
void FWrapLayer::DestroyFence(VkResult Result,VkDevice Device,VkFence Fence)
```

AST · строки 3350–3358

```
3352 Если (Result == VK_RESULT_MAX_ENUM)
3354   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3355     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyFence(Fence=0x%p)"), Fence))
```

<a id="sym-1597674"></a>

## FWrapLayer::DestroySemaphore

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3360 · function

```
void FWrapLayer::DestroySemaphore(VkResult Result,VkDevice Device,VkSemaphore Semaphore)
```

AST · строки 3360–3368

```
3362 Если (Result == VK_RESULT_MAX_ENUM)
3364   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3365     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroySemaphore(Semaphore=0x%p)"), Semaphore))
```

<a id="sym-1597675"></a>

## FWrapLayer::CreateEvent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3370 · function

```
void FWrapLayer::CreateEvent(VkResult Result,VkDevice Device,const VkEventCreateInfo * CreateInfo,VkEvent * Event)
```

AST · строки 3370–3384

```
3372 Если (Result == VK_RESULT_MAX_ENUM)
3374   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3375     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCreateEvent(CreateInfo=0x%p, OutEvent=0x%p)"), CreateInfo, Event))
3378 Иначе
3380   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3381     Вызывает PrintResultAndNamedHandle(Result, TEXT("Event"), *Event)
```

<a id="sym-1597676"></a>

## FWrapLayer::DestroyEvent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3386 · function

```
void FWrapLayer::DestroyEvent(VkResult Result,VkDevice Device,VkEvent Event)
```

AST · строки 3386–3397

```
3388 Если (Result == VK_RESULT_MAX_ENUM)
3390   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3391     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyEvent(Event=0x%p)"), Event))
3394 Иначе
```

<a id="sym-1597677"></a>

## FWrapLayer::DestroyBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3399 · function

```
void FWrapLayer::DestroyBuffer(VkResult Result,VkDevice Device,VkBuffer Buffer)
```

AST · строки 3399–3423

```
3401 Если (Result == VK_RESULT_MAX_ENUM)
3403   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3404     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyBuffer(Buffer=0x%p)"), Buffer))
3407 Иначе
3409   Ветка препроцессора — #if VULKAN_ENABLE_BUFFER_TRACKING_LAYER
3411     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
3412     Объявляет — int32 NumRemoved = GVulkanTrackingBuffers.Remove(Buffer);
3413     Вызывает ensure(NumRemoved > 0)
3415     Объявляет — auto* Found = GVulkanTrackingBufferToBufferViews.Find(Buffer);
3416     Если (Found)
3418       Вызывает ensure(Found->Num() > 0)
```

<a id="sym-1597678"></a>

## FWrapLayer::DestroyBufferView

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3425 · function

```
void FWrapLayer::DestroyBufferView(VkResult Result,VkDevice Device,VkBufferView BufferView)
```

AST · строки 3425–3443

```
3427 Если (Result == VK_RESULT_MAX_ENUM)
3429   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3430     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyBufferView(BufferView=0x%p)"), BufferView))
3433 Иначе
3435   Ветка препроцессора — #if VULKAN_ENABLE_BUFFER_TRACKING_LAYER
3437     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
3438     Объявляет — int32 NumRemoved = GVulkanTrackingBufferViews.Remove(BufferView);
3439     Вызывает ensure(NumRemoved > 0)
```

<a id="sym-1597679"></a>

## FWrapLayer::DestroyQueryPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3445 · function

```
void FWrapLayer::DestroyQueryPool(VkResult Result,VkDevice Device,VkQueryPool QueryPool)
```

AST · строки 3445–3453

```
3447 Если (Result == VK_RESULT_MAX_ENUM)
3449   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3450     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyQueryPool(QueryPool=0x%p)"), QueryPool))
```

<a id="sym-1597680"></a>

## FWrapLayer::DestroyImageView

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3455 · function

```
void FWrapLayer::DestroyImageView(VkResult Result,VkDevice Device,VkImageView ImageView)
```

AST · строки 3455–3474

```
3457 Если (Result == VK_RESULT_MAX_ENUM)
3459   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3460     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyImageView(ImageView=0x%p)"), ImageView))
3463 Иначе
3465   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
3467     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
3468     Вызывает BreakOnTrackingImageView(ImageView)
3469     Объявляет — int32 NumRemoved = GVulkanTrackingImageViews.Remove(ImageView);
3470     Вызывает ensure(NumRemoved > 0)
```

<a id="sym-1597681"></a>

## FWrapLayer::DestroyShaderModule

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3476 · function

```
void FWrapLayer::DestroyShaderModule(VkResult Result,VkDevice Device,VkShaderModule ShaderModule)
```

AST · строки 3476–3484

```
3478 Если (Result == VK_RESULT_MAX_ENUM)
3480   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3481     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyShaderModule(ShaderModule=0x%p)"), ShaderModule))
```

<a id="sym-1597682"></a>

## FWrapLayer::DestroyPipelineCache

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3486 · function

```
void FWrapLayer::DestroyPipelineCache(VkResult Result,VkDevice Device,VkPipelineCache PipelineCache)
```

AST · строки 3486–3494

```
3488 Если (Result == VK_RESULT_MAX_ENUM)
3490   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3491     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyPipelineCache(PipelineCache=0x%p)"), PipelineCache))
```

<a id="sym-1597683"></a>

## FWrapLayer::GetPipelineCacheData

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3496 · function

```
void FWrapLayer::GetPipelineCacheData(VkResult Result,VkDevice Device,VkPipelineCache PipelineCache,size_t * DataSize,void * Data)
```

AST · строки 3496–3510

```
3498 Если (Result == VK_RESULT_MAX_ENUM)
3500   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3501     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkGetPipelineCacheData(PipelineCache=0x%p, DataSize=%d, [Data])"), PipelineCache, DataSize))
3504 Иначе
3506   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3507     Вызывает PrintResult(Result)
```

<a id="sym-1597684"></a>

## FWrapLayer::MergePipelineCaches

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3512 · function

```
void FWrapLayer::MergePipelineCaches(VkResult Result,VkDevice Device,VkPipelineCache DestCache,uint32 SourceCacheCount,const VkPipelineCache * SrcCaches)
```

AST · строки 3512–3526

```
3514 Если (Result == VK_RESULT_MAX_ENUM)
3516   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3517     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkMergePipelineCaches(DestCache=0x%p, SourceCacheCount=%d, [SrcCaches])"), DestCache, SourceCacheCount))
3520 Иначе
3522   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3523     Вызывает PrintResult(Result)
```

<a id="sym-1597685"></a>

## FWrapLayer::DestroySampler

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3528 · function

```
void FWrapLayer::DestroySampler(VkResult Result,VkDevice Device,VkSampler Sampler)
```

AST · строки 3528–3536

```
3530 Если (Result == VK_RESULT_MAX_ENUM)
3532   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3533     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroySampler(Sampler=0x%p)"), Sampler))
```

<a id="sym-1597686"></a>

## FWrapLayer::DestroySwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3538 · function

```
void FWrapLayer::DestroySwapchainKHR(VkResult Result,VkDevice Device,VkSwapchainKHR SwapchainKHR)
```

AST · строки 3538–3546

```
3540 Если (Result == VK_RESULT_MAX_ENUM)
3542   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3543     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroySwapchainKHR(SwapchainKHR=0x%p)"), SwapchainKHR))
```

<a id="sym-1597687"></a>

## FWrapLayer::FreeCommandBuffers

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3548 · function

```
void FWrapLayer::FreeCommandBuffers(VkResult Result,VkDevice Device,VkCommandPool CommandPool,uint32 CommandBufferCount,const VkCommandBuffer * CommandBuffers)
```

AST · строки 3548–3556

```
3550 Если (Result == VK_RESULT_MAX_ENUM)
3552   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3553     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkFreeCommandBuffers(CommandPool=0x%p, CommandBufferCount=%d, CommandBuffers=0x%p)[...]"), CommandPool, CommandBufferCount, CommandBuffers))
```

<a id="sym-1597688"></a>

## FWrapLayer::DestroyInstance

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3559 · function

```
void FWrapLayer::DestroyInstance(VkResult Result,VkInstance Instance)
```

AST · строки 3559–3567

```
3561 Если (Result == VK_RESULT_MAX_ENUM)
3563   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3564     Вызывает PrintfBegin(FString::Printf(TEXT("vkDestroyInstance(Instance=0x%p)"), Instance))
```

<a id="sym-1597689"></a>

## FWrapLayer::ResetDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3569 · function

```
void FWrapLayer::ResetDescriptorPool(VkResult Result,VkDevice Device,VkDescriptorPool DescriptorPool,VkDescriptorPoolResetFlags Flags)
```

AST · строки 3569–3583

```
3571 Если (Result == VK_RESULT_MAX_ENUM)
3573   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3574     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkResetDescriptorPool(DescriptorPool=0x%p, Flags=0x%x)"), DescriptorPool, (uint32)Flags))
3577 Иначе
3579   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3580     Вызывает PrintResult(Result)
```

<a id="sym-1597690"></a>

## FWrapLayer::DestroyDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3585 · function

```
void FWrapLayer::DestroyDescriptorPool(VkResult Result,VkDevice Device,VkDescriptorPool DescriptorPool)
```

AST · строки 3585–3593

```
3587 Если (Result == VK_RESULT_MAX_ENUM)
3589   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3590     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyDescriptorPool(DescriptorPool=0x%p)"), DescriptorPool))
```

<a id="sym-1597691"></a>

## FWrapLayer::DestroyDescriptorSetLayout

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3595 · function

```
void FWrapLayer::DestroyDescriptorSetLayout(VkResult Result,VkDevice Device,VkDescriptorSetLayout DescriptorSetLayout)
```

AST · строки 3595–3603

```
3597 Если (Result == VK_RESULT_MAX_ENUM)
3599   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3600     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyDescriptorSetLayout(DescriptorSetLayout=0x%p)"), DescriptorSetLayout))
```

<a id="sym-1597692"></a>

## FWrapLayer::DestroySurfaceKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3605 · function

```
void FWrapLayer::DestroySurfaceKHR(VkResult Result,VkInstance Instance,VkSurfaceKHR SurfaceKHR)
```

AST · строки 3605–3613

```
3607 Если (Result == VK_RESULT_MAX_ENUM)
3609   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3610     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkDestroySurfaceKHR(PhysicalDevice=%llu, Surface=%llu)"), (uint64)Instance, (uint64)SurfaceKHR))
```

<a id="sym-1597693"></a>

## FWrapLayer::DestroyFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3614 · function

```
void FWrapLayer::DestroyFramebuffer(VkResult Result,VkDevice Device,VkFramebuffer Framebuffer)
```

AST · строки 3614–3622

```
3616 Если (Result == VK_RESULT_MAX_ENUM)
3618   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3619     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyFramebuffer(Framebuffer=0x%p)"), Framebuffer))
```

<a id="sym-1597694"></a>

## FWrapLayer::DestroyRenderPass

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3624 · function

```
void FWrapLayer::DestroyRenderPass(VkResult Result,VkDevice Device,VkRenderPass RenderPass)
```

AST · строки 3624–3632

```
3626 Если (Result == VK_RESULT_MAX_ENUM)
3628   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3629     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyRenderPass(RenderPass=0x%p)"), RenderPass))
```

<a id="sym-1597695"></a>

## DumpExtent2D

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3635 · function

```
void DumpExtent2D(const VkExtent2D * pExtent)
```

AST · строки 3635–3646

```
3637 Если (pExtent)
3639   Обновляет DebugLog операцией += с FString::Printf(TEXT(" -> Width=%u Height=%u\n"), pExtent->width, pExtent->height)
3641 Иначе
3643   Вызывает DumpErrorInvalidPointer(TEXT("VkExtent2D"))
3645 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597696"></a>

## FWrapLayer::GetRenderAreaGranularity

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3649 · function

```
void FWrapLayer::GetRenderAreaGranularity(VkResult Result,VkDevice Device,VkRenderPass RenderPass,VkExtent2D * pGranularity)
```

AST · строки 3649–3663

```
3651 Если (Result == VK_RESULT_MAX_ENUM)
3653   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3654     Вызывает DevicePrintfBeginResult(Device, FString::Printf(TEXT("vkGetRenderAreaGranularity(RenderPass=0x%p, pGranularity=0x%p)"), RenderPass, pGranularity))
3657 Иначе
3659   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3660     Вызывает DumpExtent2D(pGranularity)
```

<a id="sym-1597697"></a>

## FWrapLayer::DestroyCommandPool

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3665 · function

```
void FWrapLayer::DestroyCommandPool(VkResult Result,VkDevice Device,VkCommandPool CommandPool)
```

AST · строки 3665–3673

```
3667 Если (Result == VK_RESULT_MAX_ENUM)
3669   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3670     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyCommandPool(CommandPool=0x%p)"), CommandPool))
```

<a id="sym-1597698"></a>

## FWrapLayer::DestroyPipelineLayout

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3675 · function

```
void FWrapLayer::DestroyPipelineLayout(VkResult Result,VkDevice Device,VkPipelineLayout PipelineLayout)
```

AST · строки 3675–3683

```
3677 Если (Result == VK_RESULT_MAX_ENUM)
3679   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3680     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyPipelineLayout(PipelineLayout=0x%p)"), PipelineLayout))
```

<a id="sym-1597699"></a>

## FWrapLayer::DestroyPipeline

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3685 · function

```
void FWrapLayer::DestroyPipeline(VkResult Result,VkDevice Device,VkPipeline Pipeline)
```

AST · строки 3685–3693

```
3687 Если (Result == VK_RESULT_MAX_ENUM)
3689   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3690     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyPipeline(Pipeline=0x%p)"), Pipeline))
```

<a id="sym-1597700"></a>

## FWrapLayer::DestroyDevice

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3695 · function

```
void FWrapLayer::DestroyDevice(VkResult Result,VkDevice Device)
```

AST · строки 3695–3703

```
3697 Если (Result == VK_RESULT_MAX_ENUM)
3699   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3700     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkDestroyDevice(Device=0x%p)"), Device))
```

<a id="sym-1597701"></a>

## FWrapLayer::ResetCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3705 · function

```
void FWrapLayer::ResetCommandBuffer(VkResult Result,VkCommandBuffer CommandBuffer,VkCommandBufferResetFlags Flags)
```

AST · строки 3705–3719

```
3707 Если (Result == VK_RESULT_MAX_ENUM)
3709   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3710     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkResetCommandBuffer(Cmd=0x%p, Flags=%d)"), CommandBuffer, Flags))
3713 Иначе
3715   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3716     Вызывает PrintResult(Result)
```

<a id="sym-1597702"></a>

## FWrapLayer::GetPhysicalDeviceQueueFamilyProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3722 · function

```
void FWrapLayer::GetPhysicalDeviceQueueFamilyProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,uint32 * QueueFamilyPropertyCount,VkQueueFamilyProperties * QueueFamilyProperties)
```

AST · строки 3722–3730

```
3724 Если (Result == VK_RESULT_MAX_ENUM)
3726   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3727     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetPhysicalDeviceQueueFamilyProperties(PhysicalDevice=0x%p, QueueFamilyPropertyCount=0x%p, QueueFamilyProperties=0x%p)[...]"), PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties))
```

<a id="sym-1597703"></a>

## FWrapLayer::GetPhysicalDeviceQueueFamilyProperties2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3732 · function

```
void FWrapLayer::GetPhysicalDeviceQueueFamilyProperties2(VkResult Result,VkPhysicalDevice PhysicalDevice,uint32 * QueueFamilyPropertyCount,VkQueueFamilyProperties2 * QueueFamilyProperties)
```

AST · строки 3732–3740

```
3734 Если (Result == VK_RESULT_MAX_ENUM)
3736   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3737     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetPhysicalDeviceQueueFamilyProperties2(PhysicalDevice=0x%p, QueueFamilyPropertyCount=0x%p, QueueFamilyProperties2=0x%p)[...]"), PhysicalDevice, QueueFamilyPropertyCount, QueueFamilyProperties))
```

<a id="sym-1597704"></a>

## FWrapLayer::GetImageMemoryRequirements2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3742 · function

```
void FWrapLayer::GetImageMemoryRequirements2(VkResult Result,VkDevice Device,const VkImageMemoryRequirementsInfo2 * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 3742–3750

```
3744 Если (Result == VK_RESULT_MAX_ENUM)
3746   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3747     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkGetImageMemoryRequirements2(Info=0x%p, MemReqs=0x%p)[...]"), Info, MemoryRequirements))
```

<a id="sym-1597705"></a>

## FWrapLayer::GetBufferMemoryRequirements2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3752 · function

```
void FWrapLayer::GetBufferMemoryRequirements2(VkResult Result,VkDevice Device,const VkBufferMemoryRequirementsInfo2 * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 3752–3760

```
3754 Если (Result == VK_RESULT_MAX_ENUM)
3756   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3757     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkGetBufferemoryRequirements2(Info=0x%p, MemReqs=0x%p)[...]"), Info, MemoryRequirements))
```

<a id="sym-1597706"></a>

## FWrapLayer::GetImageSparseMemoryRequirements

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3762 · function

```
void FWrapLayer::GetImageSparseMemoryRequirements(VkResult Result,VkDevice Device,VkImage Image,uint32_t * pSparseMemoryRequirementCount,VkSparseImageMemoryRequirements * pSparseMemoryRequirements)
```

AST · строки 3762–3770

```
3764 Если (Result == VK_RESULT_MAX_ENUM)
3766   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3767     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkGetImageSparseMemoryRequirements(Device=0x%p, Image=0x%p, pSparseMemoryRequirementCount=0x%p, pSparseMemoryRequirements=0x%p)[...]"), Device, Image, pSparseMemoryRequirementCount, pSparseMemoryRequirements))
```

<a id="sym-1597707"></a>

## FWrapLayer::GetPhysicalDeviceSparseImageFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3772 · function

```
void FWrapLayer::GetPhysicalDeviceSparseImageFormatProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,VkFormat Format,VkImageType Type,VkSampleCountFlagBits Samples,VkImageUsageFlags Usage,VkImageTiling Tiling,uint32_t * pPropertyCount,VkSparseImageFormatProperties * pProperties)
```

AST · строки 3772–3783

```
3774 Если (Result == VK_RESULT_MAX_ENUM)
3776   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3777     Вызывает PrintfBegin(FString::Printf( TEXT("vkGetPhysicalDeviceSparseImageFormatProperties(PhysicalDevice=0x%p, Format=%s, Type=%d, Samples=0x%08X, Usage=%d, Tiling=%d, pPropertyCount=%u, pProperties=0x%p)[...]"), PhysicalDevice, *GetVkFormatString(Format), (int32)Type, (int32)Samples, (int32)Usage, *GetVkImageTilingString(Tiling), (pPropertyCount != nullptr ? *pPropertyCount : 0u), pProperties ))
```

<a id="sym-1597708"></a>

## FWrapLayer::QueueBindSparse

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3785 · function

```
void FWrapLayer::QueueBindSparse(VkResult Result,VkQueue Queue,uint32_t BindInfoCount,const VkBindSparseInfo * pBindInfo,VkFence Fence)
```

AST · строки 3785–3799

```
3787 Если (Result == VK_RESULT_MAX_ENUM)
3789   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3790     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkQueueBindSparse(Queue=0x%p, BindInfoCount=%u, pBindInfo=0x%p, Fence=0x%p)"), Queue, BindInfoCount, pBindInfo, Fence))
3793 Иначе
3795   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3796     Вызывает PrintResult(Result)
```

<a id="sym-1597709"></a>

## FWrapLayer::GetPhysicalDeviceMemoryProperties2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3801 · function

```
void FWrapLayer::GetPhysicalDeviceMemoryProperties2(VkResult Result,VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceMemoryProperties2 * MemoryProperties)
```

AST · строки 3801–3809

```
3803 Если (Result == VK_RESULT_MAX_ENUM)
3805   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3806     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceMemoryProperties2(PhysicalDevice=0x%p, Properties=0x%p)[...]"), PhysicalDevice, MemoryProperties))
```

<a id="sym-1597710"></a>

## FWrapLayer::GetPhysicalDeviceProperties2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3812 · function

```
void FWrapLayer::GetPhysicalDeviceProperties2(VkResult Result,VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceProperties2 * Properties)
```

AST · строки 3812–3820

```
3814 Если (Result == VK_RESULT_MAX_ENUM)
3816   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3817     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceProperties2(PhysicalDevice=0x%p, Properties=0x%p)[...]"), PhysicalDevice, Properties))
```

<a id="sym-1597711"></a>

## FWrapLayer::GetPhysicalDeviceFeatures2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3822 · function

```
void FWrapLayer::GetPhysicalDeviceFeatures2(VkResult Result,VkPhysicalDevice PhysicalDevice,VkPhysicalDeviceFeatures2 * Features)
```

AST · строки 3822–3830

```
3824 Если (Result == VK_RESULT_MAX_ENUM)
3826   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3827     Вызывает PrintfBegin(FString::Printf(TEXT("vkGetPhysicalDeviceFeatures2(PhysicalDevice=0x%p, Features=0x%p)[...]"), PhysicalDevice, Features))
```

<a id="sym-1597712"></a>

## FWrapLayer::GetPhysicalDeviceFragmentShadingRatesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3832 · function

```
void FWrapLayer::GetPhysicalDeviceFragmentShadingRatesKHR(VkResult Result,VkPhysicalDevice PhysicalDevice,uint32 * FragmentShadingRateCount,VkPhysicalDeviceFragmentShadingRateKHR * FragmentShadingRates)
```

AST · строки 3832–3840

```
3834 Если (Result == VK_RESULT_MAX_ENUM)
3836   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3837     Вызывает PrintfBegin(FString::Printf(TEXT("GetPhysicalDeviceFragmentShadingRatesKHR(PhysicalDevice=0x%p, FragmentShadingRateCount=0x%p, FragmentShadingRates=0x%p)[...]"), PhysicalDevice, FragmentShadingRateCount, FragmentShadingRates))
```

<a id="sym-1597713"></a>

## FWrapLayer::CmdSetDepthBias

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3842 · function

```
void FWrapLayer::CmdSetDepthBias(VkResult Result,VkCommandBuffer CommandBuffer,float DepthBiasConstantFactor,float DepthBiasClamp,float DepthBiasSlopeFactor)
```

AST · строки 3842–3850

```
3844 Если (Result == VK_RESULT_MAX_ENUM)
3846   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3847     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetDepthBias(ConstFactor=%f, Clamp=%f, SlopeFactor=%f)"), DepthBiasConstantFactor, DepthBiasClamp, DepthBiasSlopeFactor))
```

<a id="sym-1597714"></a>

## FWrapLayer::CmdSetBlendConstants

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3852 · function

```
void FWrapLayer::CmdSetBlendConstants(VkResult Result,VkCommandBuffer CommandBuffer,const float BlendConstants[4])
```

AST · строки 3852–3860

```
3854 Если (Result == VK_RESULT_MAX_ENUM)
3856   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3857     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetBlendConstants(BlendConstants=[%f, %f, %f, %f])"), BlendConstants[0], BlendConstants[1], BlendConstants[2], BlendConstants[3]))
```

<a id="sym-1597715"></a>

## FWrapLayer::CmdSetDepthBounds

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3862 · function

```
void FWrapLayer::CmdSetDepthBounds(VkResult Result,VkCommandBuffer CommandBuffer,float MinDepthBounds,float MaxDepthBounds)
```

AST · строки 3862–3870

```
3864 Если (Result == VK_RESULT_MAX_ENUM)
3866   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3867     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetDepthBounds(Min=%f Max=%f])"), MinDepthBounds, MaxDepthBounds))
```

<a id="sym-1597716"></a>

## FWrapLayer::CmdSetStencilCompareMask

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3872 · function

```
void FWrapLayer::CmdSetStencilCompareMask(VkResult Result,VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,uint32 CompareMask)
```

AST · строки 3872–3880

```
3874 Если (Result == VK_RESULT_MAX_ENUM)
3876   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3877     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetStencilCompareMask(FaceMask=%d, CompareMask=%d)"), (int32)FaceMask, (int32)CompareMask))
```

<a id="sym-1597717"></a>

## FWrapLayer::CmdSetStencilWriteMask

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3882 · function

```
void FWrapLayer::CmdSetStencilWriteMask(VkResult Result,VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,uint32 WriteMask)
```

AST · строки 3882–3890

```
3884 Если (Result == VK_RESULT_MAX_ENUM)
3886   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3887     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetStencilWriteMask(FaceMask=%d, CompareMask=%d)"), (int32)FaceMask, (int32)WriteMask))
```

<a id="sym-1597718"></a>

## FWrapLayer::CmdSetStencilReference

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3892 · function

```
void FWrapLayer::CmdSetStencilReference(VkResult Result,VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,uint32 Reference)
```

AST · строки 3892–3900

```
3894 Если (Result == VK_RESULT_MAX_ENUM)
3896   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3897     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetStencilReference(FaceMask=%d, Ref=%d)"), (int32)FaceMask, (int32)Reference))
```

<a id="sym-1597719"></a>

## FWrapLayer::CmdUpdateBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3902 · function

```
void FWrapLayer::CmdUpdateBuffer(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer DstBuffer,VkDeviceSize DstOffset,VkDeviceSize DataSize,const void * pData)
```

AST · строки 3902–3910

```
3904 Если (Result == VK_RESULT_MAX_ENUM)
3906   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3907     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdUpdateBuffer(DstBuffer=0x%p, DstOffset=%d, Size=%d, Data=0x%p)"), DstBuffer, (uint32)DstOffset, (uint32)DataSize, pData))
```

<a id="sym-1597720"></a>

## FWrapLayer::CmdFillBuffer

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3912 · function

```
void FWrapLayer::CmdFillBuffer(VkResult Result,VkCommandBuffer CommandBuffer,VkBuffer DstBuffer,VkDeviceSize DstOffset,VkDeviceSize Size,uint32 Data)
```

AST · строки 3912–3920

```
3914 Если (Result == VK_RESULT_MAX_ENUM)
3916   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3917     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdFillBuffer(DstBuffer=0x%p, DstOffset=%d, Size=%d, Data=0x%x)"), DstBuffer, (uint32)DstOffset, (uint32)Size, Data))
```

<a id="sym-1597721"></a>

## FWrapLayer::CmdSetEvent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3922 · function

```
void FWrapLayer::CmdSetEvent(VkResult Result,VkCommandBuffer CommandBuffer,VkEvent Event,VkPipelineStageFlags StageMask)
```

AST · строки 3922–3930

```
3924 Если (Result == VK_RESULT_MAX_ENUM)
3926   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3927     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdSetEvent(Event=0x%p, StageMask=0x%x)"), Event, StageMask))
```

<a id="sym-1597722"></a>

## FWrapLayer::CmdResetEvent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3932 · function

```
void FWrapLayer::CmdResetEvent(VkResult Result,VkCommandBuffer CommandBuffer,VkEvent Event,VkPipelineStageFlags StageMask)
```

AST · строки 3932–3940

```
3934 Если (Result == VK_RESULT_MAX_ENUM)
3936   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3937     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdResetEvent(Event=0x%p, StageMask=0x%x)"), Event, StageMask))
```

<a id="sym-1597723"></a>

## FWrapLayer::SetEvent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3942 · function

```
void FWrapLayer::SetEvent(VkResult Result,VkDevice Device,VkEvent Event)
```

AST · строки 3942–3950

```
3944 Если (Result == VK_RESULT_MAX_ENUM)
3946   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3947     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCmdSetEvent(Event=0x%p)"), Event))
```

<a id="sym-1597724"></a>

## FWrapLayer::ResetEvent

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3952 · function

```
void FWrapLayer::ResetEvent(VkResult Result,VkDevice Device,VkEvent Event)
```

AST · строки 3952–3960

```
3954 Если (Result == VK_RESULT_MAX_ENUM)
3956   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3957     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("vkCmdResetEvent(Event=0x%p)"), Event))
```

<a id="sym-1597725"></a>

## FWrapLayer::GetEventStatus

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3962 · function

```
void FWrapLayer::GetEventStatus(VkResult Result,VkDevice Device,VkEvent Event)
```

AST · строки 3962–3976

```
3964 Если (Result == VK_RESULT_MAX_ENUM)
3966   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3967     Вызывает DevicePrintfBegin(Device, FString::Printf(TEXT("GetEventStatus(Event=0x%p)"), Event))
3970 Иначе
3972   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3973     Вызывает PrintResult(Result)
```

<a id="sym-1597726"></a>

## FWrapLayer::CmdCopyQueryPoolResults

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3978 · function

```
void FWrapLayer::CmdCopyQueryPoolResults(VkResult Result,VkCommandBuffer CommandBuffer,VkQueryPool QueryPool,uint32 FirstQuery,uint32 QueryCount,VkBuffer DstBuffer,VkDeviceSize DstOffset,VkDeviceSize Stride,VkQueryResultFlags Flags)
```

AST · строки 3978–3987

```
3980 Если (Result == VK_RESULT_MAX_ENUM)
3982   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3983     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdCopyQueryPoolResults(QueryPool=0x%p, FirstQuery=%d, QueryCount=%d, DstBuffer=0x%p, DstOffset=%d, Stride=%d, Flags=0x%x)"), (void*)QueryPool, FirstQuery, QueryCount, (void*)DstBuffer, (uint32)DstOffset, (uint32)Stride, (uint32)Flags))
```

<a id="sym-1597727"></a>

## FWrapLayer::GetInstanceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 3989 · function

```
void FWrapLayer::GetInstanceProcAddr(VkResult Result,VkInstance Instance,const char * Name,PFN_vkVoidFunction VoidFunction)
```

AST · строки 3989–4003

```
3991 Если (Result == VK_RESULT_MAX_ENUM)
3993   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
3994     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetInstanceProcAddr(Instance=0x%p, Name=%s)[...]"), Instance, ANSI_TO_TCHAR(Name)))
3997 Иначе
3999   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4000     Вызывает PrintResultAndPointer(VK_SUCCESS, (void*)VoidFunction)
```

<a id="sym-1597728"></a>

## FWrapLayer::GetDeviceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4005 · function

```
void FWrapLayer::GetDeviceProcAddr(VkResult Result,VkDevice Device,const char * Name,PFN_vkVoidFunction VoidFunction)
```

AST · строки 4005–4019

```
4007 Если (Result == VK_RESULT_MAX_ENUM)
4009   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4010     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetDeviceProcAddr(Device=0x%p, Name=%s)[...]"), Device, ANSI_TO_TCHAR(Name)))
4013 Иначе
4015   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4016     Вызывает PrintResultAndPointer(VK_SUCCESS, (void*)VoidFunction)
```

<a id="sym-1597729"></a>

## FWrapLayer::EnumerateInstanceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4021 · function

```
void FWrapLayer::EnumerateInstanceExtensionProperties(VkResult Result,const char * LayerName,uint32 * PropertyCount,VkExtensionProperties * Properties)
```

AST · строки 4021–4036

```
4023 Если (Result == VK_RESULT_MAX_ENUM)
4025   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4026     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkEnumerateInstanceExtensionProperties(LayerName=%s, PropertyCount=0x%p, Properties=0x%p)[...]"), ANSI_TO_TCHAR(LayerName), PropertyCount, Properties))
4029 Иначе
4031   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4032     Вызывает PrintResultAndPointer(Result, (void*)(uint64)PropertyCount)
4033     Вызывает PrintResultAndPointer(Result, (void*)Properties)
```

<a id="sym-1597730"></a>

## FWrapLayer::EnumerateDeviceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4038 · function

```
void FWrapLayer::EnumerateDeviceExtensionProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,const char * LayerName,uint32 * PropertyCount,VkExtensionProperties * Properties)
```

AST · строки 4038–4053

```
4040 Если (Result == VK_RESULT_MAX_ENUM)
4042   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4043     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkEnumerateDeviceExtensionProperties(Device=0x%p, LayerName=%s, PropertyCount=0x%p, Properties=0x%p)[...]"), PhysicalDevice, ANSI_TO_TCHAR(LayerName), PropertyCount, Properties))
4046 Иначе
4048   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4049     Вызывает PrintResultAndPointer(Result, (void*)(uint64)PropertyCount)
4050     Вызывает PrintResultAndPointer(Result, (void*)Properties)
```

<a id="sym-1597731"></a>

## FWrapLayer::EnumerateInstanceLayerProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4055 · function

```
void FWrapLayer::EnumerateInstanceLayerProperties(VkResult Result,uint32 * PropertyCount,VkLayerProperties * Properties)
```

AST · строки 4055–4070

```
4057 Если (Result == VK_RESULT_MAX_ENUM)
4059   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4060     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkEnumerateInstanceLayerProperties(PropertyCount=0x%p, Properties=0x%p)[...]"), PropertyCount, Properties))
4063 Иначе
4065   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4066     Вызывает PrintResultAndPointer(Result, (void*)(uint64)PropertyCount)
4067     Вызывает PrintResultAndPointer(Result, (void*)Properties)
```

<a id="sym-1597732"></a>

## FWrapLayer::EnumerateDeviceLayerProperties

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4072 · function

```
void FWrapLayer::EnumerateDeviceLayerProperties(VkResult Result,VkPhysicalDevice PhysicalDevice,uint32 * PropertyCount,VkLayerProperties * Properties)
```

AST · строки 4072–4087

```
4074 Если (Result == VK_RESULT_MAX_ENUM)
4076   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4077     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkEnumerateDeviceLayerProperties(Device=0x%p, PropertyCount=0x%p, Properties=0x%p)[...]"), PhysicalDevice, PropertyCount, Properties))
4080 Иначе
4082   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4083     Вызывает PrintResultAndPointer(Result, (void*)(uint64)PropertyCount)
4084     Вызывает PrintResultAndPointer(Result, (void*)Properties)
```

<a id="sym-1597733"></a>

## FWrapLayer::GetPhysicalDeviceSurfaceCapabilitiesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4089 · function

```
void FWrapLayer::GetPhysicalDeviceSurfaceCapabilitiesKHR(VkResult Result,VkPhysicalDevice PhysicalDevice,VkSurfaceKHR Surface,VkSurfaceCapabilitiesKHR * SurfaceCapabilities)
```

AST · строки 4089–4103

```
4091 Если (Result == VK_RESULT_MAX_ENUM)
4093   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4094     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetPhysicalDeviceSurfaceCapabilitiesKHR(PhysicalDevice=0x%p, Surface=0x%p)[...]"), PhysicalDevice, Surface))
4097 Иначе
4099   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4100     Вызывает PrintResult(Result)
```

<a id="sym-1597734"></a>

## FWrapLayer::GetPhysicalDeviceSurfaceFormatsKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4105 · function

```
void FWrapLayer::GetPhysicalDeviceSurfaceFormatsKHR(VkResult Result,VkPhysicalDevice PhysicalDevice,VkSurfaceKHR Surface,uint32_t * SurfaceFormatCountPtr,VkSurfaceFormatKHR * SurfaceFormats)
```

AST · строки 4105–4119

```
4107 Если (Result == VK_RESULT_MAX_ENUM)
4109   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4110     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetPhysicalDeviceSurfaceFormatsKHR(PhysicalDevice=0x%p, Surface=0x%p)[...]"), PhysicalDevice, Surface))
4113 Иначе
4115   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4116     Вызывает PrintResult(Result)
```

<a id="sym-1597735"></a>

## FWrapLayer::GetPhysicalDeviceSurfaceSupportKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4121 · function

```
void FWrapLayer::GetPhysicalDeviceSurfaceSupportKHR(VkResult Result,VkPhysicalDevice PhysicalDevice,uint32_t QueueFamilyIndex,VkSurfaceKHR Surface,VkBool32 * SupportedPtr)
```

AST · строки 4121–4135

```
4123 Если (Result == VK_RESULT_MAX_ENUM)
4125   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4126     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetPhysicalDeviceSurfaceSupportKHR(PhysicalDevice=0x%p, QueueFamilyIndex=%d, Surface=0x%p)[...]"), PhysicalDevice, QueueFamilyIndex, (void*)Surface))
4129 Иначе
4131   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4132     Вызывает PrintResult(Result)
```

<a id="sym-1597736"></a>

## FWrapLayer::GetPhysicalDeviceSurfacePresentModesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4137 · function

```
void FWrapLayer::GetPhysicalDeviceSurfacePresentModesKHR(VkResult Result,VkPhysicalDevice PhysicalDevice,VkSurfaceKHR Surface,uint32_t * PresentModeCountPtr,VkPresentModeKHR * PresentModesPtr)
```

AST · строки 4137–4151

```
4139 Если (Result == VK_RESULT_MAX_ENUM)
4141   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4142     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetPhysicalDeviceSurfacePresentModesKHR(PhysicalDevice=0x%p, Surface=0x%p, PresentModeCountPtr=%d, PresentModesPtr=0x%p)"), PhysicalDevice, Surface, PresentModeCountPtr ? *PresentModeCountPtr:0, PresentModesPtr))
4145 Иначе
4147   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4148     Вызывает PrintResult(Result)
```

<a id="sym-1597737"></a>

## FWrapLayer::CreateAndroidSurfaceKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4154 · function

```
void FWrapLayer::CreateAndroidSurfaceKHR(VkResult Result,VkInstance Instance,const VkAndroidSurfaceCreateInfoKHR * CreateInfo,VkSurfaceKHR * Surface)
```

AST · строки 4154–4168

```
4156 Если (Result == VK_RESULT_MAX_ENUM)
4158   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4159     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCreateAndroidSurfaceKHR(Instance=0x%p, CreateInfo=0x%p, Surface=0x%p)[...]"), Instance, CreateInfo, Surface))
4162 Иначе
4164   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4165     Вызывает PrintResult(Result)
```

<a id="sym-1597738"></a>

## FWrapLayer::CreateWin32SurfaceKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4172 · function

```
void FWrapLayer::CreateWin32SurfaceKHR(VkResult Result,VkInstance Instance,const VkWin32SurfaceCreateInfoKHR * CreateInfo,VkSurfaceKHR * Surface)
```

AST · строки 4172–4186

```
4174 Если (Result == VK_RESULT_MAX_ENUM)
4176   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4177     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCreateWin32SurfaceKHR(Instance=0x%p, CreateInfo=0x%p, Surface=0x%p)[...]"), Instance, CreateInfo, Surface))
4180 Иначе
4182   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4183     Вызывает PrintResult(Result)
```

<a id="sym-1597739"></a>

## FWrapLayer::CreateAccelerationStructureKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4189 · function

```
void FWrapLayer::CreateAccelerationStructureKHR(VkResult Result,VkDevice Device,const VkAccelerationStructureCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkAccelerationStructureKHR * AccelerationStructure)
```

AST · строки 4189–4203

```
4191 Если (Result == VK_RESULT_MAX_ENUM)
4193   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4194     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCreateAccelerationStructureKHR(Device=0x%p, CreateInfo=0x%p, AccelerationStructure=0x%p)[...]"), Device, CreateInfo, AccelerationStructure))
4197 Иначе
4199   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4200     Вызывает PrintResult(Result)
```

<a id="sym-1597740"></a>

## FWrapLayer::DestroyAccelerationStructureKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4205 · function

```
void FWrapLayer::DestroyAccelerationStructureKHR(VkResult Result,VkDevice Device,VkAccelerationStructureKHR AccelerationStructure,const VkAllocationCallbacks * Allocator)
```

AST · строки 4205–4219

```
4207 Если (Result == VK_RESULT_MAX_ENUM)
4209   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4210     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkDestroyAccelerationStructureKHR(Device=0x%p, AccelerationStructure=0x%p)[...]"), Device, AccelerationStructure))
4213 Иначе
4215   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4216     Вызывает PrintResult(Result)
```

<a id="sym-1597741"></a>

## FWrapLayer::CmdBuildAccelerationStructuresKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4221 · function

```
void FWrapLayer::CmdBuildAccelerationStructuresKHR(VkResult Result,VkCommandBuffer CommandBuffer,uint32 InfoCount,const VkAccelerationStructureBuildGeometryInfoKHR * Infos,const VkAccelerationStructureBuildRangeInfoKHR * const * BuildRangeInfos)
```

AST · строки 4221–4235

```
4223 Если (Result == VK_RESULT_MAX_ENUM)
4225   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4226     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCmdBuildAccelerationStructuresKHR")))
4229 Иначе
4231   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4232     Вызывает PrintResult(Result)
```

<a id="sym-1597742"></a>

## FWrapLayer::GetAccelerationStructureBuildSizesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4237 · function

```
void FWrapLayer::GetAccelerationStructureBuildSizesKHR(VkResult Result,VkDevice Device,VkAccelerationStructureBuildTypeKHR BuildType,const VkAccelerationStructureBuildGeometryInfoKHR * BuildInfo,const uint32 * MaxPrimitiveCounts,VkAccelerationStructureBuildSizesInfoKHR * SizeInfo)
```

AST · строки 4237–4251

```
4239 Если (Result == VK_RESULT_MAX_ENUM)
4241   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4242     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetAccelerationStructureBuildSizesKHR")))
4245 Иначе
4247   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4248     Вызывает PrintResult(Result)
```

<a id="sym-1597743"></a>

## FWrapLayer::GetAccelerationStructureDeviceAddressKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4253 · function

```
void FWrapLayer::GetAccelerationStructureDeviceAddressKHR(VkResult Result,VkDevice Device,const VkAccelerationStructureDeviceAddressInfoKHR * Info)
```

AST · строки 4253–4267

```
4255 Если (Result == VK_RESULT_MAX_ENUM)
4257   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4258     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetAccelerationStructureDeviceAddressKHR")))
4261 Иначе
4263   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4264     Вызывает PrintResult(Result)
```

<a id="sym-1597744"></a>

## FWrapLayer::CmdTraceRaysKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4269 · function

```
void FWrapLayer::CmdTraceRaysKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkStridedDeviceAddressRegionKHR * RaygenShaderBindingTable,const VkStridedDeviceAddressRegionKHR * MissShaderBindingTable,const VkStridedDeviceAddressRegionKHR * HitShaderBindingTable,const VkStridedDeviceAddressRegionKHR * CallableShaderBindingTable,uint32 width,uint32 height,uint32 depth)
```

AST · строки 4269–4283

```
4271 Если (Result == VK_RESULT_MAX_ENUM)
4273   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4274     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCmdTraceRaysKHR")))
4277 Иначе
4279   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4280     Вызывает PrintResult(Result)
```

<a id="sym-1597745"></a>

## FWrapLayer::CmdTraceRaysIndirectKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4285 · function

```
void FWrapLayer::CmdTraceRaysIndirectKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkStridedDeviceAddressRegionKHR * RaygenShaderBindingTable,const VkStridedDeviceAddressRegionKHR * MissShaderBindingTable,const VkStridedDeviceAddressRegionKHR * HitShaderBindingTable,const VkStridedDeviceAddressRegionKHR * CallableShaderBindingTable,VkDeviceAddress IndirectDeviceAddress)
```

AST · строки 4285–4299

```
4287 Если (Result == VK_RESULT_MAX_ENUM)
4289   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4290     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCmdTraceRaysIndirectKHR")))
4293 Иначе
4295   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4296     Вызывает PrintResult(Result)
```

<a id="sym-1597746"></a>

## FWrapLayer::CmdTraceRaysIndirect2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4301 · function

```
void FWrapLayer::CmdTraceRaysIndirect2KHR(VkResult Result,VkCommandBuffer CommandBuffer,VkDeviceAddress IndirectDeviceAddress)
```

AST · строки 4301–4315

```
4303 Если (Result == VK_RESULT_MAX_ENUM)
4305   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4306     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCmdTraceRaysIndirect2KHR")))
4309 Иначе
4311   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4312     Вызывает PrintResult(Result)
```

<a id="sym-1597747"></a>

## FWrapLayer::CreateRayTracingPipelinesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4317 · function

```
void FWrapLayer::CreateRayTracingPipelinesKHR(VkResult Result,VkDevice Device,VkDeferredOperationKHR DeferredOperation,VkPipelineCache PipelineCache,uint32_t CreateInfoCount,const VkRayTracingPipelineCreateInfoKHR * CreateInfos,const VkAllocationCallbacks * Allocator,VkPipeline * Pipelines)
```

AST · строки 4317–4331

```
4319 Если (Result == VK_RESULT_MAX_ENUM)
4321   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4322     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCreateRayTracingPipelinesKHR")))
4325 Иначе
4327   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4328     Вызывает PrintResult(Result)
```

<a id="sym-1597748"></a>

## FWrapLayer::GetRayTracingShaderGroupHandlesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4333 · function

```
void FWrapLayer::GetRayTracingShaderGroupHandlesKHR(VkResult Result,VkDevice Device,VkPipeline Pipeline,uint32_t FirstGroup,uint32_t GroupCount,size_t DataSize,void * Data)
```

AST · строки 4333–4347

```
4335 Если (Result == VK_RESULT_MAX_ENUM)
4337   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4338     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetRayTracingShaderGroupHandlesKHR")))
4341 Иначе
4343   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4344     Вызывает PrintResult(Result)
```

<a id="sym-1597749"></a>

## FWrapLayer::CmdWriteAccelerationStructuresPropertiesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4349 · function

```
void FWrapLayer::CmdWriteAccelerationStructuresPropertiesKHR(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t AccelerationStructureCount,const VkAccelerationStructureKHR * AccelerationStructures,VkQueryType QueryType,VkQueryPool QueryPool,uint32_t FirstQuery)
```

AST · строки 4349–4363

```
4351 Если (Result == VK_RESULT_MAX_ENUM)
4353   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4354     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCmdWriteAccelerationStructuresPropertiesKHR")))
4357 Иначе
4359   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4360     Вызывает PrintResult(Result)
```

<a id="sym-1597750"></a>

## FWrapLayer::CmdCopyAccelerationStructureKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4365 · function

```
void FWrapLayer::CmdCopyAccelerationStructureKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkCopyAccelerationStructureInfoKHR * Info)
```

AST · строки 4365–4379

```
4367 Если (Result == VK_RESULT_MAX_ENUM)
4369   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4370     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkCmdCopyAccelerationStructureKHR")))
4373 Иначе
4375   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4376     Вызывает PrintResult(Result)
```

<a id="sym-1597751"></a>

## FWrapLayer::GetBufferDeviceAddressKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4382 · function

```
void FWrapLayer::GetBufferDeviceAddressKHR(VkResult Result,VkDevice Device,const VkBufferDeviceAddressInfo * Info)
```

AST · строки 4382–4396

```
4384 Если (Result == VK_RESULT_MAX_ENUM)
4386   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4387     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetBufferDeviceAddressKHR(Device=0x%p, Buffer=0x%p)"), Device, Info->buffer))
4390 Иначе
4392   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4393     Вызывает PrintResult(Result)
```

<a id="sym-1597752"></a>

## FWrapLayer::GetDeviceImageMemoryRequirementsKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4398 · function

```
void FWrapLayer::GetDeviceImageMemoryRequirementsKHR(VkResult Result,VkDevice Device,const VkDeviceImageMemoryRequirements * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 4398–4406

```
4400 Если (Result == VK_RESULT_MAX_ENUM)
4402   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4403     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetDeviceImageMemoryRequirementsKHR")))
```

<a id="sym-1597753"></a>

## FWrapLayer::GetDeviceBufferMemoryRequirementsKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4408 · function

```
void FWrapLayer::GetDeviceBufferMemoryRequirementsKHR(VkResult Result,VkDevice Device,const VkDeviceBufferMemoryRequirements * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 4408–4416

```
4410 Если (Result == VK_RESULT_MAX_ENUM)
4412   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4413     Вызывает PrintfBeginResult(FString::Printf(TEXT("vkGetDeviceBufferMemoryRequirementsKHR")))
```

<a id="sym-1597754"></a>

## FWrapLayer::ResetQueryPoolEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4418 · function

```
void FWrapLayer::ResetQueryPoolEXT(VkResult Result,VkDevice Device,VkQueryPool QueryPool,uint32_t FirstQuery,uint32_t QueryCount)
```

AST · строки 4418–4426

```
4420 Если (Result == VK_RESULT_MAX_ENUM)
4422   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4423     Вызывает PrintfBeginResult(FString::Printf(TEXT("ResetQueryPoolEXT(Device=0x%p, QueryPool=0x%p, FirstQuery=%u, QueryCount=%u)"), Device, QueryPool, FirstQuery, QueryCount))
```

<a id="sym-1597755"></a>

## FWrapLayer::GetPhysicalDeviceCalibrateableTimeDomainsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4428 · function

```
void FWrapLayer::GetPhysicalDeviceCalibrateableTimeDomainsEXT(VkResult Result,VkPhysicalDevice PhysicalDevice,uint32_t * TimeDomainCount,VkTimeDomainEXT * TimeDomains)
```

AST · строки 4428–4436

```
4430 Если (Result == VK_RESULT_MAX_ENUM)
4432   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4433     Вызывает PrintfBeginResult(FString::Printf(TEXT("PhysicalDeviceCalibrateableTimeDomainsEXT(PhysicalDevice=0x%p, TimeDomains=0x%p)"), PhysicalDevice, TimeDomains))
```

<a id="sym-1597756"></a>

## FWrapLayer::GetCalibratedTimestampsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4438 · function

```
void FWrapLayer::GetCalibratedTimestampsEXT(VkResult Result,VkDevice Device,uint32_t TimestampCount,const VkCalibratedTimestampInfoEXT * TimestampInfos,uint64_t * Timestamps,uint64_t * MaxDeviation)
```

AST · строки 4438–4446

```
4440 Если (Result == VK_RESULT_MAX_ENUM)
4442   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4443     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetCalibratedTimestampsEXT(Device=0x%p, TimestampCount=%u)"), Device, TimestampCount))
```

<a id="sym-1597757"></a>

## FWrapLayer::BindBufferMemory2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4448 · function

```
void FWrapLayer::BindBufferMemory2(VkResult Result,VkDevice Device,uint32_t BindInfoCount,const VkBindBufferMemoryInfo * BindInfos)
```

AST · строки 4448–4456

```
4450 Если (Result == VK_RESULT_MAX_ENUM)
4452   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4453     Вызывает PrintfBeginResult(FString::Printf(TEXT("BindBufferMemory2(Device=0x%p, BindInfoCount=%u)"), Device, BindInfoCount))
```

<a id="sym-1597758"></a>

## FWrapLayer::BindImageMemory2

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4458 · function

```
void FWrapLayer::BindImageMemory2(VkResult Result,VkDevice Device,uint32_t BindInfoCount,const VkBindImageMemoryInfo * BindInfos)
```

AST · строки 4458–4466

```
4460 Если (Result == VK_RESULT_MAX_ENUM)
4462   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4463     Вызывает PrintfBeginResult(FString::Printf(TEXT("BindImageMemory2(Device=0x%p, BindInfoCount=%u)"), Device, BindInfoCount))
```

<a id="sym-1597759"></a>

## FWrapLayer::GetDescriptorSetLayoutSizeEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4468 · function

```
void FWrapLayer::GetDescriptorSetLayoutSizeEXT(VkResult Result,VkDevice Device,VkDescriptorSetLayout Layout,VkDeviceSize * OutLayoutSizeInBytes)
```

AST · строки 4468–4476

```
4470 Если (Result == VK_RESULT_MAX_ENUM)
4472   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4473     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetDescriptorSetLayoutSizeEXT(Device=0x%p, Layout=0x%p)"), Device, Layout))
```

<a id="sym-1597760"></a>

## FWrapLayer::GetDescriptorSetLayoutBindingOffsetEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4478 · function

```
void FWrapLayer::GetDescriptorSetLayoutBindingOffsetEXT(VkResult Result,VkDevice Device,VkDescriptorSetLayout Layout,uint32_t Binding,VkDeviceSize * Offset)
```

AST · строки 4478–4486

```
4480 Если (Result == VK_RESULT_MAX_ENUM)
4482   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4483     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetDescriptorSetLayoutBindingOffsetEXT(Device=0x%p, Layout=0x%p)"), Device, Layout))
```

<a id="sym-1597761"></a>

## FWrapLayer::CmdBindDescriptorBuffersEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4488 · function

```
void FWrapLayer::CmdBindDescriptorBuffersEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t BufferCount,const VkDescriptorBufferBindingInfoEXT * BindingInfos)
```

AST · строки 4488–4500

```
4490 Если (Result == VK_RESULT_MAX_ENUM)
4492   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4493     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdBindDescriptorBuffersEXT(CommandBuffer=0x%p, BufferCount=%u)"), CommandBuffer, BufferCount))
4494     Цикл — for (uint32_t Index = 0; Index < BufferCount; ++Index)
4496       Обновляет DebugLog операцией += с FString::Printf(TEXT("%s%d - Address=0x%p Usage=0x%X\n"), Tabs, Index, BindingInfos[Index].address, BindingInfos[Index].usage)
```

<a id="sym-1597762"></a>

## FWrapLayer::CmdSetDescriptorBufferOffsetsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4502 · function

```
void FWrapLayer::CmdSetDescriptorBufferOffsetsEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkPipelineBindPoint PipelineBindPoint,VkPipelineLayout Layout,uint32_t FirstSet,uint32_t SetCount,const uint32_t * BufferIndices,const VkDeviceSize * Offsets)
```

AST · строки 4502–4515

```
4504 Если (Result == VK_RESULT_MAX_ENUM)
4506   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4507     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDescriptorBufferOffsetsEXT(CommandBuffer=0x%p, BindPoint=%s, PipelineLayout=0x%p, FirstSet=%u, SetCount=%u)"), CommandBuffer, VK_TYPE_TO_STRING(VkPipelineBindPoint, PipelineBindPoint), Layout, FirstSet, SetCount))
4509     Цикл — for (uint32_t Index = 0; Index < SetCount; ++Index)
4511       Обновляет DebugLog операцией += с FString::Printf(TEXT("%sSet %u - BufferIndex=%u Offset=%llu\n"), Tabs, FirstSet + Index, BufferIndices[Index], Offsets[Index])
```

<a id="sym-1597763"></a>

## FWrapLayer::CmdSetDescriptorBufferOffsets2EXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4517 · function

```
void FWrapLayer::CmdSetDescriptorBufferOffsets2EXT(VkResult Result,VkCommandBuffer CommandBuffer,const VkSetDescriptorBufferOffsetsInfoEXT * SetDescriptorBufferOffsetsInfo)
```

AST · строки 4517–4526

```
4519 Если (Result == VK_RESULT_MAX_ENUM)
4521   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4522     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDescriptorBufferOffsets2EXT(CommandBuffer=0x%p, SetDescriptorBufferOffsetsInfo=0x%p)"), CommandBuffer, SetDescriptorBufferOffsetsInfo))
```

<a id="sym-1597764"></a>

## FWrapLayer::GetDescriptorEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4528 · function

```
void FWrapLayer::GetDescriptorEXT(VkResult Result,VkDevice Device,const VkDescriptorGetInfoEXT * DescriptorInfo,size_t DataSize,void * Descriptor)
```

AST · строки 4528–4536

```
4530 Если (Result == VK_RESULT_MAX_ENUM)
4532   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4533     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetDescriptorEXT(Device=0x%p, DataSize=%llu DescriptorType=%s)"), Device, DataSize, VK_TYPE_TO_STRING(VkDescriptorType, DescriptorInfo->type)))
```

<a id="sym-1597765"></a>

## FWrapLayer::CreateDeferredOperationKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4538 · function

```
void FWrapLayer::CreateDeferredOperationKHR(VkResult Result,VkDevice Device,const VkAllocationCallbacks * Allocator,VkDeferredOperationKHR * DeferredOperation)
```

AST · строки 4538–4546

```
4540 Если (Result == VK_RESULT_MAX_ENUM)
4542   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4543     Вызывает PrintfBeginResult(FString::Printf(TEXT("CreateDeferredOperationKHR(Device=0x%p, DeferredOperation=0x%p)"), Device, DeferredOperation))
```

<a id="sym-1597766"></a>

## FWrapLayer::DestroyDeferredOperationKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4548 · function

```
void FWrapLayer::DestroyDeferredOperationKHR(VkResult Result,VkDevice Device,VkDeferredOperationKHR DeferredOperation,const VkAllocationCallbacks * Allocator)
```

AST · строки 4548–4556

```
4550 Если (Result == VK_RESULT_MAX_ENUM)
4552   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4553     Вызывает PrintfBeginResult(FString::Printf(TEXT("DestroyDeferredOperationKHR(Device=0x%p, DeferredOperation=0x%p)"), Device, DeferredOperation))
```

<a id="sym-1597767"></a>

## FWrapLayer::DeferredOperationJoinKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4558 · function

```
void FWrapLayer::DeferredOperationJoinKHR(VkResult Result,VkDevice Device,VkDeferredOperationKHR DeferredOperation)
```

AST · строки 4558–4566

```
4560 Если (Result == VK_RESULT_MAX_ENUM)
4562   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4563     Вызывает PrintfBeginResult(FString::Printf(TEXT("DeferredOperationJoinKHR(Device=0x%p, DeferredOperation=0x%p)"), Device, DeferredOperation))
```

<a id="sym-1597768"></a>

## FWrapLayer::GetDeferredOperationMaxConcurrencyKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4568 · function

```
void FWrapLayer::GetDeferredOperationMaxConcurrencyKHR(VkResult Result,VkDevice Device,VkDeferredOperationKHR DeferredOperation)
```

AST · строки 4568–4576

```
4570 Если (Result == VK_RESULT_MAX_ENUM)
4572   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4573     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetDeferredOperationMaxConcurrencyKHR(Device=0x%p, DeferredOperation=0x%p)"), Device, DeferredOperation))
```

<a id="sym-1597769"></a>

## FWrapLayer::GetDeferredOperationResultKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4578 · function

```
void FWrapLayer::GetDeferredOperationResultKHR(VkResult Result,VkDevice Device,VkDeferredOperationKHR DeferredOperation)
```

AST · строки 4578–4586

```
4580 Если (Result == VK_RESULT_MAX_ENUM)
4582   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4583     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetDeferredOperationResultKHR(Device=0x%p, DeferredOperation=0x%p)"), Device, DeferredOperation))
```

<a id="sym-1597770"></a>

## FWrapLayer::GetDeviceFaultInfoEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4588 · function

```
void FWrapLayer::GetDeviceFaultInfoEXT(VkResult Result,VkDevice Device,VkDeviceFaultCountsEXT * FaultCounts,VkDeviceFaultInfoEXT * FaultInfo)
```

AST · строки 4588–4596

```
4590 Если (Result == VK_RESULT_MAX_ENUM)
4592   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4593     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetDeviceFaultInfoEXT(Device=0x%p)"), Device))
```

<a id="sym-1597771"></a>

## FWrapLayer::CmdPipelineBarrier2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4598 · function

```
void FWrapLayer::CmdPipelineBarrier2KHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkDependencyInfo * DependencyInfo)
```

AST · строки 4598–4652

```
4600 Если (Result == VK_RESULT_MAX_ENUM)
4602   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4603     Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPipelineBarrier2(CommandBuffer=0x%p, Flags=%d, NumMemB=%d, MemB=0x%p,"), CommandBuffer, (uint32)DependencyInfo->dependencyFlags, DependencyInfo->memoryBarrierCount, DependencyInfo->pMemoryBarriers))
4604     Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tNumBufferB=%d, BufferB=0x%p, NumImageB=%d, ImageB=0x%p)[...]\n"), Tabs, DependencyInfo->bufferMemoryBarrierCount, DependencyInfo->pBufferMemoryBarriers, DependencyInfo->imageMemoryBarrierCount, DependencyInfo->pImageMemoryBarriers)
4605     Вызывает DumpImageMemoryBarriers(DependencyInfo->imageMemoryBarrierCount, DependencyInfo->pImageMemoryBarriers)
4606     Вызывает FlushDebugWrapperLog()
4609   Ветка препроцессора — #if VULKAN_ENABLE_IMAGE_TRACKING_LAYER
4611     Объявляет — FScopeLock ScopeLock(&GTrackingCS);
4612     Цикл — for (uint32 Index = 0; Index < DependencyInfo->imageMemoryBarrierCount; ++Index)
4614       Объявляет — const VkImageMemoryBarrier2& ImageBarrier = DependencyInfo->pImageMemoryBarriers[Index];
4616       Вызывает BreakOnTrackingImage(ImageBarrier.image)
4617       Если (DumpTrackImage(ImageBarrier.image))
4619         Вызывает CmdPrintfBegin(CommandBuffer, FString::Printf(TEXT("vkCmdPipelineBarrier2(Flags=%d, NumMemB=%d, MemB=0x%p,"), (uint32)DependencyInfo->dependencyFlags, DependencyInfo->memoryBarrierCount, DependencyInfo->pMemoryBarriers))
4620         Обновляет DebugLog операцией += с FString::Printf(TEXT("%s\tNumBufferB=%d, BufferB=0x%p, NumImageB=%d, ImageB=0x%p)[...]\n"), Tabs, DependencyInfo->bufferMemoryBarrierCount, DependencyInfo->pBufferMemoryBarriers, DependencyInfo->imageMemoryBarrierCount, DependencyInfo->pImageMemoryBarriers)
4621         Вызывает DumpImageMemoryBarriers(DependencyInfo->imageMemoryBarrierCount, DependencyInfo->pImageMemoryBarriers)
4622         Вызывает FlushDebugWrapperLog()
4624       Объявляет — FTrackingImage* TrackingImage = GVulkanTrackingImageLayouts.Find(ImageBarrier.image);
4625       Вызывает check(TrackingImage)
4626       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
4627         Объявляет — FTrackingImage::FHistoryEntry* HistoryEntry = new (TrackingImage->History) FTrackingImage::FHistoryEntry;
4628         Записывает в HistoryEntry->ArrayLayouts значение TrackingImage->ArrayLayouts
4630       Объявляет — const VkImageSubresourceRange& Range = ImageBarrier.subresourceRange;
4631       Объявляет — uint32 NumLayers = (Range.layerCount == VK_REMAINING_ARRAY_LAYERS) ? (TrackingImage->Info.CreateInfo.arrayLayers - Range.baseArrayLayer) : Range.layerCount;
4632       Цикл — for (uint32 LIndex = Range.baseArrayLayer; LIndex < Range.baseArrayLayer + NumLayers; ++LIndex)
4634         Объявляет — TArray<VkImageLayout>& MipLayouts = TrackingImage->ArrayLayouts[LIndex];
4635         Объявляет — uint32 NumLevels = (Range.levelCount == VK_REMAINING_MIP_LEVELS) ? (TrackingImage->Info.CreateInfo.mipLevels - Range.baseMipLevel) : Range.levelCount;
4636         Цикл — for (uint32 MIndex = Range.baseMipLevel; MIndex < Range.baseMipLevel + NumLevels; ++MIndex)
4638           Если (ImageBarrier.oldLayout != VK_IMAGE_LAYOUT_UNDEFINED && MipLayouts[MIndex] != ImageBarrier.oldLayout)
4640             Вызывает ensure(0)
4642           Записывает в MipLayouts[MIndex] значение ImageBarrier.newLayout
4645       Ветка препроцессора — #if VULKAN_ENABLE_TRACKING_CALLSTACK
4646         Вызывает CaptureCallStack(HistoryEntry->Callstack, 2)
```

<a id="sym-1597772"></a>

## FWrapLayer::CmdResetEvent2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4654 · function

```
void FWrapLayer::CmdResetEvent2KHR(VkResult Result,VkCommandBuffer CommandBuffer,VkEvent Event,VkPipelineStageFlags2 StageMask)
```

AST · строки 4654–4662

```
4656 Если (Result == VK_RESULT_MAX_ENUM)
4658   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4659     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdResetEvent2KHR(CommandBuffer=0x%p, Event=0x%p, StageMask=0x%llx)"), CommandBuffer, Event, StageMask))
```

<a id="sym-1597773"></a>

## FWrapLayer::CmdSetEvent2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4664 · function

```
void FWrapLayer::CmdSetEvent2KHR(VkResult Result,VkCommandBuffer CommandBuffer,VkEvent Event,const VkDependencyInfo * DependencyInfo)
```

AST · строки 4664–4672

```
4666 Если (Result == VK_RESULT_MAX_ENUM)
4668   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4669     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetEvent2KHR(CommandBuffer=0x%p, Event=0x%p)"), CommandBuffer, Event))
```

<a id="sym-1597774"></a>

## FWrapLayer::CmdWaitEvents2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4674 · function

```
void FWrapLayer::CmdWaitEvents2KHR(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t EventCount,const VkEvent * Events,const VkDependencyInfo * DependencyInfos)
```

AST · строки 4674–4682

```
4676 Если (Result == VK_RESULT_MAX_ENUM)
4678   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4679     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdWaitEvents2KHR(CommandBuffer=0x%p, EventCount=%u, Events=0x%p)"), CommandBuffer, EventCount, Events))
```

<a id="sym-1597775"></a>

## FWrapLayer::QueueSubmit2KHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4684 · function

```
void FWrapLayer::QueueSubmit2KHR(VkResult Result,VkQueue Queue,uint32_t SubmitCount,const VkSubmitInfo2 * Submits,VkFence Fence)
```

AST · строки 4684–4692

```
4686 Если (Result == VK_RESULT_MAX_ENUM)
4688   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4689     Вызывает PrintfBeginResult(FString::Printf(TEXT("QueueSubmit2KHR(Queue=0x%p, SubmitCount=%u, Submits=0x%p, Fence=0x%p)"), Queue, SubmitCount, Submits, Fence))
```

<a id="sym-1597776"></a>

## FWrapLayer::CreateSamplerYcbcrConversion

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4694 · function

```
void FWrapLayer::CreateSamplerYcbcrConversion(VkResult Result,VkDevice Device,const VkSamplerYcbcrConversionCreateInfo * CreateInfo,const VkAllocationCallbacks * Allocator,VkSamplerYcbcrConversion * YcbcrConversion)
```

AST · строки 4694–4702

```
4696 Если (Result == VK_RESULT_MAX_ENUM)
4698   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4699     Вызывает PrintfBeginResult(FString::Printf(TEXT("CreateSamplerYcbcrConversion(Device=0x%p, CreateInfo=0x%p, Allocator=0x%p, YcbcrConversion=0x%p))"), Device, CreateInfo, Allocator, YcbcrConversion))
```

<a id="sym-1597777"></a>

## FWrapLayer::DestroySamplerYcbcrConversion

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4704 · function

```
void FWrapLayer::DestroySamplerYcbcrConversion(VkResult Result,VkDevice Device,VkSamplerYcbcrConversion YcbcrConversion,const VkAllocationCallbacks * Allocator)
```

AST · строки 4704–4712

```
4706 Если (Result == VK_RESULT_MAX_ENUM)
4708   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4709     Вызывает PrintfBeginResult(FString::Printf(TEXT("DestroySamplerYcbcrConversion(Device=0x%p, YcbcrConversion=0x%p, Allocator=0x%p))"), Device, YcbcrConversion, Allocator))
```

<a id="sym-1597778"></a>

## FWrapLayer::GetAndroidHardwareBufferPropertiesANDROID

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4715 · function

```
void FWrapLayer::GetAndroidHardwareBufferPropertiesANDROID(VkResult Result,VkDevice Device,const struct AHardwareBuffer * Buffer,VkAndroidHardwareBufferPropertiesANDROID * Properties)
```

AST · строки 4715–4723

```
4717 Если (Result == VK_RESULT_MAX_ENUM)
4719   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4720     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetAndroidHardwareBufferPropertiesANDROID(Device=0x%p, Buffer=0x%p, Properties=0x%p))"), Device, Buffer, Properties))
```

<a id="sym-1597779"></a>

## FWrapLayer::GetSemaphoreCounterValueKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4726 · function

```
void FWrapLayer::GetSemaphoreCounterValueKHR(VkResult Result,VkDevice Device,VkSemaphore Semaphore,uint64_t * Value)
```

AST · строки 4726–4734

```
4728 Если (Result == VK_RESULT_MAX_ENUM)
4730   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4731     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetSemaphoreCounterValueKHR(Device=0x%p, Semaphore=0x%p, Value=0x%p))"), Device, Semaphore, Value))
```

<a id="sym-1597780"></a>

## FWrapLayer::WaitSemaphoresKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4736 · function

```
void FWrapLayer::WaitSemaphoresKHR(VkResult Result,VkDevice Device,const VkSemaphoreWaitInfo * WaitInfo,uint64_t Timeout)
```

AST · строки 4736–4744

```
4738 Если (Result == VK_RESULT_MAX_ENUM)
4740   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4741     Вызывает PrintfBeginResult(FString::Printf(TEXT("WaitSemaphoresKHR(Device=0x%p, WaitInfo=0x%p, Timeout=0x%llx))"), Device, WaitInfo, Timeout))
```

<a id="sym-1597781"></a>

## FWrapLayer::SignalSemaphoreKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4746 · function

```
void FWrapLayer::SignalSemaphoreKHR(VkResult Result,VkDevice Device,const VkSemaphoreSignalInfo * SignalInfo)
```

AST · строки 4746–4754

```
4748 Если (Result == VK_RESULT_MAX_ENUM)
4750   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4751     Вызывает PrintfBeginResult(FString::Printf(TEXT("SignalSemaphoreKHR(Device=0x%p, SignalInfo=0x%p))"), Device, SignalInfo))
```

<a id="sym-1597782"></a>

## FWrapLayer::CreateShadersEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4756 · function

```
void FWrapLayer::CreateShadersEXT(VkResult Result,VkDevice Device,uint32_t CreateInfoCount,const VkShaderCreateInfoEXT * CreateInfos,const VkAllocationCallbacks * Allocator,VkShaderEXT * Shaders)
```

AST · строки 4756–4764

```
4758 Если (Result == VK_RESULT_MAX_ENUM)
4760   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4761     Вызывает PrintfBeginResult(FString::Printf(TEXT("CreateShadersEXT()")))
```

<a id="sym-1597783"></a>

## FWrapLayer::DestroyShaderEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4766 · function

```
void FWrapLayer::DestroyShaderEXT(VkResult Result,VkDevice Device,VkShaderEXT Shader,const VkAllocationCallbacks * Allocator)
```

AST · строки 4766–4774

```
4768 Если (Result == VK_RESULT_MAX_ENUM)
4770   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4771     Вызывает PrintfBeginResult(FString::Printf(TEXT("DestroyShaderEXT()")))
```

<a id="sym-1597784"></a>

## FWrapLayer::GetShaderBinaryDataEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4776 · function

```
void FWrapLayer::GetShaderBinaryDataEXT(VkResult Result,VkDevice Device,VkShaderEXT Shader,size_t * DataSize,void * Data)
```

AST · строки 4776–4784

```
4778 Если (Result == VK_RESULT_MAX_ENUM)
4780   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4781     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetShaderBinaryDataEXT()")))
```

<a id="sym-1597785"></a>

## FWrapLayer::CmdBindShadersEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4786 · function

```
void FWrapLayer::CmdBindShadersEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t StageCount,const VkShaderStageFlagBits * Stages,const VkShaderEXT * Shaders)
```

AST · строки 4786–4794

```
4788 Если (Result == VK_RESULT_MAX_ENUM)
4790   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4791     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdBindShadersEXT()")))
```

<a id="sym-1597786"></a>

## FWrapLayer::CmdBindVertexBuffers2EXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4796 · function

```
void FWrapLayer::CmdBindVertexBuffers2EXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t FirstBinding,uint32_t BindingCount,const VkBuffer * Buffers,const VkDeviceSize * Offsets,const VkDeviceSize * Sizes,const VkDeviceSize * Strides)
```

AST · строки 4796–4804

```
4798 Если (Result == VK_RESULT_MAX_ENUM)
4800   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4801     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdBindVertexBuffers2EXT()")))
```

<a id="sym-1597787"></a>

## FWrapLayer::CmdSetCullModeEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4806 · function

```
void FWrapLayer::CmdSetCullModeEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkCullModeFlags CullMode)
```

AST · строки 4806–4814

```
4808 Если (Result == VK_RESULT_MAX_ENUM)
4810   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4811     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetCullModeEXT()")))
```

<a id="sym-1597788"></a>

## FWrapLayer::CmdSetColorBlendEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4816 · function

```
void FWrapLayer::CmdSetColorBlendEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t FirstAttachment,uint32_t AttachmentCount,const VkBool32 * ColorBlendEnables)
```

AST · строки 4816–4824

```
4818 Если (Result == VK_RESULT_MAX_ENUM)
4820   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4821     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetColorBlendEnableEXT()")))
```

<a id="sym-1597789"></a>

## FWrapLayer::CmdSetColorBlendEquationEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4826 · function

```
void FWrapLayer::CmdSetColorBlendEquationEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t FirstAttachment,uint32_t AttachmentCount,const VkColorBlendEquationEXT * ColorBlendEquations)
```

AST · строки 4826–4834

```
4828 Если (Result == VK_RESULT_MAX_ENUM)
4830   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4831     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetColorBlendEquationEXT()")))
```

<a id="sym-1597790"></a>

## FWrapLayer::CmdSetColorWriteMaskEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4836 · function

```
void FWrapLayer::CmdSetColorWriteMaskEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t FirstAttachment,uint32_t AttachmentCount,const VkColorComponentFlags * ColorWriteMasks)
```

AST · строки 4836–4844

```
4838 Если (Result == VK_RESULT_MAX_ENUM)
4840   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4841     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetColorWriteMaskEXT()")))
```

<a id="sym-1597791"></a>

## FWrapLayer::CmdSetFrontFaceEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4846 · function

```
void FWrapLayer::CmdSetFrontFaceEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkFrontFace FrontFace)
```

AST · строки 4846–4854

```
4848 Если (Result == VK_RESULT_MAX_ENUM)
4850   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4851     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetFrontFaceEXT()")))
```

<a id="sym-1597792"></a>

## FWrapLayer::CmdSetPolygonModeEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4856 · function

```
void FWrapLayer::CmdSetPolygonModeEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkPolygonMode PolygonMode)
```

AST · строки 4856–4864

```
4858 Если (Result == VK_RESULT_MAX_ENUM)
4860   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4861     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetPolygonModeEXT()")))
```

<a id="sym-1597793"></a>

## FWrapLayer::CmdSetPrimitiveTopologyEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4866 · function

```
void FWrapLayer::CmdSetPrimitiveTopologyEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkPrimitiveTopology PrimitiveTopology)
```

AST · строки 4866–4874

```
4868 Если (Result == VK_RESULT_MAX_ENUM)
4870   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4871     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetPrimitiveTopologyEXT()")))
```

<a id="sym-1597794"></a>

## FWrapLayer::CmdSetRasterizationSamplesEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4876 · function

```
void FWrapLayer::CmdSetRasterizationSamplesEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkSampleCountFlagBits RasterizationSamples)
```

AST · строки 4876–4884

```
4878 Если (Result == VK_RESULT_MAX_ENUM)
4880   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4881     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetRasterizationSamplesEXT()")))
```

<a id="sym-1597795"></a>

## FWrapLayer::CmdSetScissorWithCountEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4886 · function

```
void FWrapLayer::CmdSetScissorWithCountEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t ScissorCount,const VkRect2D * Scissors)
```

AST · строки 4886–4894

```
4888 Если (Result == VK_RESULT_MAX_ENUM)
4890   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4891     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetScissorWithCountEXT()")))
```

<a id="sym-1597796"></a>

## FWrapLayer::CmdSetStencilOpEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4896 · function

```
void FWrapLayer::CmdSetStencilOpEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkStencilFaceFlags FaceMask,VkStencilOp FailOp,VkStencilOp passOp,VkStencilOp depthFailOp,VkCompareOp compareOp)
```

AST · строки 4896–4904

```
4898 Если (Result == VK_RESULT_MAX_ENUM)
4900   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4901     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetStencilOpEXT()")))
```

<a id="sym-1597797"></a>

## FWrapLayer::CmdSetStencilTestEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4906 · function

```
void FWrapLayer::CmdSetStencilTestEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 StencilTestEnable)
```

AST · строки 4906–4914

```
4908 Если (Result == VK_RESULT_MAX_ENUM)
4910   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4911     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetStencilTestEnableEXT()")))
```

<a id="sym-1597798"></a>

## FWrapLayer::CmdSetVertexInputEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4916 · function

```
void FWrapLayer::CmdSetVertexInputEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t VertexBindingDescriptionCount,const VkVertexInputBindingDescription2EXT * pVertexBindingDescriptions,uint32_t vertexAttributeDescriptionCount,const VkVertexInputAttributeDescription2EXT * pVertexAttributeDescriptions)
```

AST · строки 4916–4924

```
4918 Если (Result == VK_RESULT_MAX_ENUM)
4920   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4921     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetVertexInputEXT()")))
```

<a id="sym-1597799"></a>

## FWrapLayer::CmdSetViewportWithCountEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4926 · function

```
void FWrapLayer::CmdSetViewportWithCountEXT(VkResult Result,VkCommandBuffer CommandBuffer,uint32_t ViewportCount,const VkViewport * pViewports)
```

AST · строки 4926–4934

```
4928 Если (Result == VK_RESULT_MAX_ENUM)
4930   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4931     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetViewportWithCountEXT()")))
```

<a id="sym-1597800"></a>

## FWrapLayer::CmdSetDepthBiasEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4936 · function

```
void FWrapLayer::CmdSetDepthBiasEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 DepthBiasEnable)
```

AST · строки 4936–4944

```
4938 Если (Result == VK_RESULT_MAX_ENUM)
4940   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4941     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDepthBiasEnableEXT()")))
```

<a id="sym-1597801"></a>

## FWrapLayer::CmdSetDepthBoundsTestEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4946 · function

```
void FWrapLayer::CmdSetDepthBoundsTestEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 DepthBoundsTestEnable)
```

AST · строки 4946–4954

```
4948 Если (Result == VK_RESULT_MAX_ENUM)
4950   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4951     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDepthBoundsTestEnableEXT()")))
```

<a id="sym-1597802"></a>

## FWrapLayer::CmdSetDepthClampEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4956 · function

```
void FWrapLayer::CmdSetDepthClampEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 DepthClampEnable)
```

AST · строки 4956–4964

```
4958 Если (Result == VK_RESULT_MAX_ENUM)
4960   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4961     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDepthClampEnableEXT()")))
```

<a id="sym-1597803"></a>

## FWrapLayer::CmdSetDepthCompareOpEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4966 · function

```
void FWrapLayer::CmdSetDepthCompareOpEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkCompareOp DepthCompareOp)
```

AST · строки 4966–4974

```
4968 Если (Result == VK_RESULT_MAX_ENUM)
4970   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4971     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDepthCompareOpEXT()")))
```

<a id="sym-1597804"></a>

## FWrapLayer::CmdSetDepthTestEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4976 · function

```
void FWrapLayer::CmdSetDepthTestEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 DepthTestEnable)
```

AST · строки 4976–4984

```
4978 Если (Result == VK_RESULT_MAX_ENUM)
4980   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4981     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDepthTestEnableEXT()")))
```

<a id="sym-1597805"></a>

## FWrapLayer::CmdSetDepthWriteEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4986 · function

```
void FWrapLayer::CmdSetDepthWriteEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 DepthWriteEnable)
```

AST · строки 4986–4994

```
4988 Если (Result == VK_RESULT_MAX_ENUM)
4990   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
4991     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetDepthWriteEnableEXT()")))
```

<a id="sym-1597806"></a>

## FWrapLayer::CmdSetRasterizerDiscardEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 4996 · function

```
void FWrapLayer::CmdSetRasterizerDiscardEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 RasterizerDiscardEnable)
```

AST · строки 4996–5004

```
4998 Если (Result == VK_RESULT_MAX_ENUM)
5000   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5001     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetRasterizerDiscardEnableEXT()")))
```

<a id="sym-1597807"></a>

## FWrapLayer::CmdSetPrimitiveRestartEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5006 · function

```
void FWrapLayer::CmdSetPrimitiveRestartEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 PrimitiveRestartEnable)
```

AST · строки 5006–5014

```
5008 Если (Result == VK_RESULT_MAX_ENUM)
5010   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5011     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetPrimitiveRestartEnableEXT()")))
```

<a id="sym-1597808"></a>

## FWrapLayer::CmdSetLogicOpEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5016 · function

```
void FWrapLayer::CmdSetLogicOpEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 LogicOpEnable)
```

AST · строки 5016–5024

```
5018 Если (Result == VK_RESULT_MAX_ENUM)
5020   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5021     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetLogicOpEnableEXT()")))
```

<a id="sym-1597809"></a>

## FWrapLayer::CmdSetAlphaToCoverageEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5026 · function

```
void FWrapLayer::CmdSetAlphaToCoverageEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 AlphaToCoverageEnable)
```

AST · строки 5026–5034

```
5028 Если (Result == VK_RESULT_MAX_ENUM)
5030   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5031     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetAlphaToCoverageEnableEXT()")))
```

<a id="sym-1597810"></a>

## FWrapLayer::CmdSetAlphaToOneEnableEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5036 · function

```
void FWrapLayer::CmdSetAlphaToOneEnableEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 AlphaToOneEnable)
```

AST · строки 5036–5044

```
5038 Если (Result == VK_RESULT_MAX_ENUM)
5040   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5041     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetAlphaToOneEnableEXT()")))
```

<a id="sym-1597811"></a>

## FWrapLayer::CmdSetSampleMaskEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5046 · function

```
void FWrapLayer::CmdSetSampleMaskEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkSampleCountFlagBits Samples,const VkSampleMask * SampleMask)
```

AST · строки 5046–5054

```
5048 Если (Result == VK_RESULT_MAX_ENUM)
5050   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5051     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetSampleMaskEXT()")))
```

<a id="sym-1597812"></a>

## FWrapLayer::CmdSetFragmentShadingRateKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5056 · function

```
void FWrapLayer::CmdSetFragmentShadingRateKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkExtent2D * FragmentSize,const VkFragmentShadingRateCombinerOpKHR combinerOps[2])
```

AST · строки 5056–5064

```
5058 Если (Result == VK_RESULT_MAX_ENUM)
5060   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5061     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetFragmentShadingRateKHR()")))
```

<a id="sym-1597813"></a>

## FWrapLayer::CmdExecuteGeneratedCommandsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5066 · function

```
void FWrapLayer::CmdExecuteGeneratedCommandsEXT(VkResult Result,VkCommandBuffer CommandBuffer,VkBool32 IsPreprocessed,const VkGeneratedCommandsInfoEXT * GeneratedCommandsInfo)
```

AST · строки 5066–5074

```
5068 Если (Result == VK_RESULT_MAX_ENUM)
5070   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5071     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdExecuteGeneratedCommandsEXT()")))
```

<a id="sym-1597814"></a>

## FWrapLayer::CmdPreprocessGeneratedCommandsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5076 · function

```
void FWrapLayer::CmdPreprocessGeneratedCommandsEXT(VkResult Result,VkCommandBuffer CommandBuffer,const VkGeneratedCommandsInfoEXT * GeneratedCommandsInfo,VkCommandBuffer StateCommandBuffer)
```

AST · строки 5076–5084

```
5078 Если (Result == VK_RESULT_MAX_ENUM)
5080   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5081     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdPreprocessGeneratedCommandsEXT()")))
```

<a id="sym-1597815"></a>

## FWrapLayer::CreateIndirectCommandsLayoutEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5086 · function

```
void FWrapLayer::CreateIndirectCommandsLayoutEXT(VkResult Result,VkDevice Device,const VkIndirectCommandsLayoutCreateInfoEXT * CreateInfo,const VkAllocationCallbacks * Allocator,VkIndirectCommandsLayoutEXT * IndirectCommandsLayout)
```

AST · строки 5086–5094

```
5088 Если (Result == VK_RESULT_MAX_ENUM)
5090   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5091     Вызывает PrintfBeginResult(FString::Printf(TEXT("CreateIndirectCommandsLayoutEXT()")))
```

<a id="sym-1597816"></a>

## FWrapLayer::CreateIndirectExecutionSetEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5096 · function

```
void FWrapLayer::CreateIndirectExecutionSetEXT(VkResult Result,VkDevice Device,const VkIndirectExecutionSetCreateInfoEXT * CreateInfo,const VkAllocationCallbacks * Allocator,VkIndirectExecutionSetEXT * IndirectExecutionSet)
```

AST · строки 5096–5104

```
5098 Если (Result == VK_RESULT_MAX_ENUM)
5100   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5101     Вызывает PrintfBeginResult(FString::Printf(TEXT("CreateIndirectExecutionSetEXT()")))
```

<a id="sym-1597817"></a>

## FWrapLayer::DestroyIndirectCommandsLayoutEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5106 · function

```
void FWrapLayer::DestroyIndirectCommandsLayoutEXT(VkResult Result,VkDevice Device,VkIndirectCommandsLayoutEXT IndirectCommandsLayout,const VkAllocationCallbacks * Allocator)
```

AST · строки 5106–5114

```
5108 Если (Result == VK_RESULT_MAX_ENUM)
5110   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5111     Вызывает PrintfBeginResult(FString::Printf(TEXT("DestroyIndirectCommandsLayoutEXT()")))
```

<a id="sym-1597818"></a>

## FWrapLayer::DestroyIndirectExecutionSetEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5116 · function

```
void FWrapLayer::DestroyIndirectExecutionSetEXT(VkResult Result,VkDevice Device,VkIndirectExecutionSetEXT IndirectExecutionSet,const VkAllocationCallbacks * Allocator)
```

AST · строки 5116–5124

```
5118 Если (Result == VK_RESULT_MAX_ENUM)
5120   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5121     Вызывает PrintfBeginResult(FString::Printf(TEXT("DestroyIndirectExecutionSetEXT()")))
```

<a id="sym-1597819"></a>

## FWrapLayer::GetGeneratedCommandsMemoryRequirementsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5126 · function

```
void FWrapLayer::GetGeneratedCommandsMemoryRequirementsEXT(VkResult Result,VkDevice Device,const VkGeneratedCommandsMemoryRequirementsInfoEXT * Info,VkMemoryRequirements2 * MemoryRequirements)
```

AST · строки 5126–5134

```
5128 Если (Result == VK_RESULT_MAX_ENUM)
5130   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5131     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetGeneratedCommandsMemoryRequirementsEXT()")))
```

<a id="sym-1597820"></a>

## FWrapLayer::UpdateIndirectExecutionSetPipelineEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5136 · function

```
void FWrapLayer::UpdateIndirectExecutionSetPipelineEXT(VkResult Result,VkDevice Device,VkIndirectExecutionSetEXT IndirectExecutionSet,uint32_t ExecutionSetWriteCount,const VkWriteIndirectExecutionSetPipelineEXT * ExecutionSetWrites)
```

AST · строки 5136–5144

```
5138 Если (Result == VK_RESULT_MAX_ENUM)
5140   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5141     Вызывает PrintfBeginResult(FString::Printf(TEXT("UpdateIndirectExecutionSetPipelineEXT()")))
```

<a id="sym-1597821"></a>

## FWrapLayer::UpdateIndirectExecutionSetShaderEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5146 · function

```
void FWrapLayer::UpdateIndirectExecutionSetShaderEXT(VkResult Result,VkDevice Device,VkIndirectExecutionSetEXT IndirectExecutionSet,uint32_t ExecutionSetWriteCount,const VkWriteIndirectExecutionSetShaderEXT * ExecutionSetWrites)
```

AST · строки 5146–5154

```
5148 Если (Result == VK_RESULT_MAX_ENUM)
5150   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5151     Вызывает PrintfBeginResult(FString::Printf(TEXT("UpdateIndirectExecutionSetShaderEXT()")))
```

<a id="sym-1597822"></a>

## FWrapLayer::CopyMemoryToImageEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5158 · function

```
void FWrapLayer::CopyMemoryToImageEXT(VkResult Result,VkDevice Device,const VkCopyMemoryToImageInfo * CopyMemoryToImageInfo)
```

AST · строки 5158–5166

```
5160 Если (Result == VK_RESULT_MAX_ENUM)
5162   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5163     Вызывает PrintfBeginResult(FString::Printf(TEXT("CopyMemoryToImageEXT()")))
```

<a id="sym-1597823"></a>

## FWrapLayer::TransitionImageLayoutEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5168 · function

```
void FWrapLayer::TransitionImageLayoutEXT(VkResult Result,VkDevice Device,uint32_t TransitionCount,const VkHostImageLayoutTransitionInfo * Transitions)
```

AST · строки 5168–5176

```
5170 Если (Result == VK_RESULT_MAX_ENUM)
5172   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5173     Вызывает PrintfBeginResult(FString::Printf(TEXT("TransitionImageLayoutEXT()")))
```

<a id="sym-1597824"></a>

## FWrapLayer::GetPastPresentationTimingEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5178 · function

```
void FWrapLayer::GetPastPresentationTimingEXT(VkResult Result,VkDevice Device,const VkPastPresentationTimingInfoEXT * PastPresentationTimingInfo,VkPastPresentationTimingPropertiesEXT * PastPresentationTimingProperties)
```

AST · строки 5178–5186

```
5180 Если (Result == VK_RESULT_MAX_ENUM)
5182   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5183     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetPastPresentationTimingEXT()")))
```

<a id="sym-1597825"></a>

## FWrapLayer::GetSwapchainTimeDomainPropertiesEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5188 · function

```
void FWrapLayer::GetSwapchainTimeDomainPropertiesEXT(VkResult Result,VkDevice Device,VkSwapchainKHR Swapchain,VkSwapchainTimeDomainPropertiesEXT * SwapchainTimeDomainProperties,uint64_t * TimeDomainsCounter)
```

AST · строки 5188–5196

```
5190 Если (Result == VK_RESULT_MAX_ENUM)
5192   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5193     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetSwapchainTimeDomainPropertiesEXT()")))
```

<a id="sym-1597826"></a>

## FWrapLayer::GetSwapchainTimingPropertiesEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5198 · function

```
void FWrapLayer::GetSwapchainTimingPropertiesEXT(VkResult Result,VkDevice Device,VkSwapchainKHR Swapchain,VkSwapchainTimingPropertiesEXT * SwapchainTimingProperties,uint64_t * SwapchainTimingPropertiesCounter)
```

AST · строки 5198–5206

```
5200 Если (Result == VK_RESULT_MAX_ENUM)
5202   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5203     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetSwapchainTimingPropertiesEXT()")))
```

<a id="sym-1597827"></a>

## FWrapLayer::SetSwapchainPresentTimingQueueSizeEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5208 · function

```
void FWrapLayer::SetSwapchainPresentTimingQueueSizeEXT(VkResult Result,VkDevice Device,VkSwapchainKHR Swapchain,uint32_t Size)
```

AST · строки 5208–5216

```
5210 Если (Result == VK_RESULT_MAX_ENUM)
5212   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5213     Вызывает PrintfBeginResult(FString::Printf(TEXT("SetSwapchainPresentTimingQueueSizeEXT()")))
```

<a id="sym-1597828"></a>

## FWrapLayer::CmdBindResourceHeapEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5218 · function

```
void FWrapLayer::CmdBindResourceHeapEXT(VkResult Result,VkCommandBuffer CommandBuffer,const VkBindHeapInfoEXT * BindInfo)
```

AST · строки 5218–5226

```
5220 Если (Result == VK_RESULT_MAX_ENUM)
5222   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5223     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdBindResourceHeapEXT()")))
```

<a id="sym-1597829"></a>

## FWrapLayer::CmdBindSamplerHeapEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5228 · function

```
void FWrapLayer::CmdBindSamplerHeapEXT(VkResult Result,VkCommandBuffer CommandBuffer,const VkBindHeapInfoEXT * BindInfo)
```

AST · строки 5228–5236

```
5230 Если (Result == VK_RESULT_MAX_ENUM)
5232   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5233     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdBindSamplerHeapEXT()")))
```

<a id="sym-1597830"></a>

## FWrapLayer::CmdPushDataEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5238 · function

```
void FWrapLayer::CmdPushDataEXT(VkResult Result,VkCommandBuffer CommandBuffer,const VkPushDataInfoEXT * PushDataInfo)
```

AST · строки 5238–5246

```
5240 Если (Result == VK_RESULT_MAX_ENUM)
5242   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5243     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdPushDataEXT()")))
```

<a id="sym-1597831"></a>

## FWrapLayer::GetPhysicalDeviceDescriptorSizeEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5248 · function

```
void FWrapLayer::GetPhysicalDeviceDescriptorSizeEXT(vkDeviceSize OutSize,VkPhysicalDevice PhysicalDevice,VkDescriptorType DescriptorType)
```

AST · строки 5248–5256

```
5250 Если (OutSize > 0)
5252   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5253     Вызывает PrintfBeginResult(FString::Printf(TEXT("GetPhysicalDeviceDescriptorSizeEXT()")))
```

<a id="sym-1597832"></a>

## FWrapLayer::WriteResourceDescriptorsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5258 · function

```
void FWrapLayer::WriteResourceDescriptorsEXT(VkResult Result,VkDevice Device,uint32_t ResourceCount,const VkResourceDescriptorInfoEXT * Resources,const VkHostAddressRangeEXT * Descriptors)
```

AST · строки 5258–5266

```
5260 Если (Result == VK_RESULT_MAX_ENUM)
5262   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5263     Вызывает PrintfBeginResult(FString::Printf(TEXT("WriteResourceDescriptorsEXT()")))
```

<a id="sym-1597833"></a>

## FWrapLayer::WriteSamplerDescriptorsEXT

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5268 · function

```
void FWrapLayer::WriteSamplerDescriptorsEXT(VkResult Result,VkDevice Device,uint32_t SamplerCount,const VkSamplerCreateInfo * Samplers,const VkHostAddressRangeEXT * Descriptors)
```

AST · строки 5268–5276

```
5270 Если (Result == VK_RESULT_MAX_ENUM)
5272   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5273     Вызывает PrintfBeginResult(FString::Printf(TEXT("WriteSamplerDescriptorsEXT()")))
```

<a id="sym-1597834"></a>

## FWrapLayer::CmdSetRenderingAttachmentLocationsKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5278 · function

```
void FWrapLayer::CmdSetRenderingAttachmentLocationsKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkRenderingAttachmentLocationInfo * LocationInfo)
```

AST · строки 5278–5286

```
5280 Если (Result == VK_RESULT_MAX_ENUM)
5282   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5283     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetRenderingAttachmentLocationsKHR()")))
```

<a id="sym-1597835"></a>

## FWrapLayer::CmdSetRenderingInputAttachmentIndicesKHR

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5288 · function

```
void FWrapLayer::CmdSetRenderingInputAttachmentIndicesKHR(VkResult Result,VkCommandBuffer CommandBuffer,const VkRenderingInputAttachmentIndexInfo * InputAttachmentIndexInfo)
```

AST · строки 5288–5296

```
5290 Если (Result == VK_RESULT_MAX_ENUM)
5292   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
5293     Вызывает PrintfBeginResult(FString::Printf(TEXT("CmdSetRenderingInputAttachmentIndicesKHR()")))
```

<a id="sym-1597836"></a>

## VulkanRHI::BindDebugLabelName

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5306 · function

```
void VulkanRHI::BindDebugLabelName(VkImage Image,const TCHAR * Name)
```

AST · строки 5306–5322

```
5308 Если (Image == VK_NULL_HANDLE)
5310   Завершает вызов без значения
5312 Объявляет — FScopeLock ScopeLock(&GTrackingCS);
5313 Объявляет — FTrackingImage* Found = GVulkanTrackingImageLayouts.Find(Image);
5314 Если (Found)
5316   Записывает в Found->Info.DebugName значение Name ? Name : TEXT("null")
5318 Иначе
5320   Вызывает ensure(0)
```

<a id="sym-1597837"></a>

## VulkanRHI::FGlobalDumpLog::~FGlobalDumpLog

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5333 · function

```
VulkanRHI::FGlobalDumpLog::~FGlobalDumpLog()
```

Передаёт управление FlushDebugWrapperLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5333–5336

```
5335 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597838"></a>

## VulkanRHI::DumpLayerPushMarker

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5340 · function

```
void VulkanRHI::DumpLayerPushMarker(const TCHAR * InName)
```

AST · строки 5340–5354

```
5342 Объявляет — FString String = "***** vkCmdDbgMarkerBeginEXT: ";
5343 Перебор — for (auto& Name : GMarkers)
5345   Обновляет String операцией += с Name
5346   Обновляет String операцией += с TEXT("/")
5348 Вызывает GMarkers.Push(InName)
5349 Обновляет String операцией += с InName
5350 Обновляет String операцией += с TEXT("\n")
5352 Обновляет DebugLog операцией += с String
5353 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597839"></a>

## VulkanRHI::DumpLayerPopMarker

Source/Runtime/VulkanRHI/Private/VulkanDebug.cpp, строка 5356 · function

```
void VulkanRHI::DumpLayerPopMarker()
```

AST · строки 5356–5370

```
5358 Объявляет — FString String = "***** vkCmdDbgMarkerEndEXT: ";
5359 Вызывает GMarkers.Pop()
5360 Перебор — for (auto& Name : GMarkers)
5362   Обновляет String операцией += с Name
5363   Обновляет String операцией += с TEXT("/")
5366 Обновляет String операцией += с TEXT("\n")
5368 Обновляет DebugLog операцией += с String
5369 Вызывает FlushDebugWrapperLog()
```

<a id="sym-1597840"></a>

## FVulkanDescriptorSetsLayoutInfo::FinalizeBindings

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 17 · function

```
void FVulkanDescriptorSetsLayoutInfo::FinalizeBindings(const FVulkanDevice & Device,const FUniformBufferGatherInfo & UBGatherInfo,bool bUsesBindless)
```

AST · строки 17–93

```
20 Объявляет — VkDescriptorSetLayoutBinding Binding;
21 Вызывает FMemory::Memzero(Binding)
22 Записывает в Binding.descriptorCount значение 1
24 Объявляет — const bool bConvertAllUBsToDynamic = !bUsesBindless && (GDynamicGlobalUBs.GetValueOnAnyThread() > 1);
25 Объявляет — const bool bConvertPackedUBsToDynamic = !bUsesBindless && (bConvertAllUBsToDynamic || (GDynamicGlobalUBs.GetValueOnAnyThread() == 1));
26 Объявляет — const uint32 MaxDescriptorSetUniformBuffersDynamic = Device.GetLimits().maxDescriptorSetUniformBuffersDynamic;
28 Цикл — for (int32 Stage = 0; Stage < (bIsCompute ? ShaderStage::NumComputeStages : ShaderStage::NumGraphicsStages); ++Stage)
30   Вызывает checkSlow(StageInfos[Stage].IsEmpty())
32   Если (const FVulkanShaderHeader* ShaderHeader = UBGatherInfo.CodeHeaders[Stage])
34     Объявляет — FStageInfo& StageInfo = StageInfos[Stage];
36     Записывает в Binding.stageFlags значение UEFrequencyToVKStageBit(bIsCompute ? SF_Compute : ShaderStage::GetFrequencyForGfxStage((ShaderStage::EStage)Stage))
38     Записывает в StageInfo.PackedGlobalsSize значение ShaderHeader->PackedGlobalsSize
39     Записывает в StageInfo.NumBoundUniformBuffers значение ShaderHeader->NumBoundUniformBuffers
41     Цикл — for (int32 BindingIndex = 0; BindingIndex < ShaderHeader->Bindings.Num(); ++BindingIndex)
43       Объявляет — const VkDescriptorType DescriptorType = (VkDescriptorType)ShaderHeader->Bindings[BindingIndex].DescriptorType;
45       Объявляет — const bool bIsUniformBuffer = (DescriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER);
46       Объявляет — const bool bIsGlobalPackedConstants = bIsUniformBuffer && ShaderHeader->PackedGlobalsSize && (BindingIndex == 0);
48       Если (bIsGlobalPackedConstants)
50         Объявляет — const VkDescriptorType UBType = bConvertPackedUBsToDynamic ? VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC : VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER;
52         Объявляет — const uint32 NewBindingIndex = StageInfo.Types.Add(UBType);
53         Вызывает checkf(NewBindingIndex == 0, TEXT("Packed globals should always be the first binding!"))
55         Записывает в Binding.binding значение NewBindingIndex
56         Записывает в Binding.descriptorType значение UBType
57         Вызывает AddDescriptor(Stage, Binding)
59       Иначе
59         Если (bIsUniformBuffer)
61           Объявляет — VkDescriptorType UBType = VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER;
62           Если (bConvertAllUBsToDynamic && LayoutTypes[VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC] < MaxDescriptorSetUniformBuffersDynamic)
64             Записывает в UBType значение VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC
68           Записывает в Binding.descriptorType значение UBType
69           Объявляет — const FVulkanShaderHeader::FUniformBufferInfo& UBInfo = ShaderHeader->UniformBufferInfos[BindingIndex];
70           Объявляет — const bool bUBHasConstantData = (BindingIndex < (int32)ShaderHeader->NumBoundUniformBuffers);
71           Если (bUBHasConstantData)
73             Объявляет — const uint32 NewBindingIndex = StageInfo.Types.Add(UBType);
74             Вызывает check(NewBindingIndex == BindingIndex)
75             Записывает в Binding.binding значение NewBindingIndex
76             Вызывает AddDescriptor(Stage, Binding)
79         Иначе
81           Объявляет — const uint32 NewTypeIndex = StageInfo.Types.Add(DescriptorType);
82           Вызывает check(NewTypeIndex == BindingIndex)
83           Записывает в Binding.binding значение BindingIndex
84           Записывает в Binding.descriptorType значение DescriptorType
85           Вызывает AddDescriptor(Stage, Binding)
91 Вызывает CompileTypesUsageID()
92 Вызывает GenerateHash(bIsCompute ? VK_PIPELINE_BIND_POINT_COMPUTE : VK_PIPELINE_BIND_POINT_GRAPHICS)
```

<a id="sym-1597841"></a>

## FVulkanDescriptorSetsLayoutInfo::FinalizeBindings

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 95 · prototype

```
void FVulkanDescriptorSetsLayoutInfo::FinalizeBindings(const FVulkanDevice & Device,const FUniformBufferGatherInfo & UBGatherInfo,bool bUsesBindless)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597840)

<a id="sym-1597842"></a>

## FVulkanDescriptorSetsLayoutInfo::FinalizeBindings

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 96 · prototype

```
void FVulkanDescriptorSetsLayoutInfo::FinalizeBindings(const FVulkanDevice & Device,const FUniformBufferGatherInfo & UBGatherInfo,bool bUsesBindless)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597840)

<a id="sym-1597843"></a>

## IncrementChecked

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 103 · function

```
void IncrementChecked(T & Value)
```

AST · строки 103–107

```
105 Вызывает check(Value < TNumericLimits<T>::Max())
106 Операция — ++Value
```

<a id="sym-1597844"></a>

## FVulkanDescriptorSetsLayoutInfo::AddDescriptor

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 109 · function

```
void FVulkanDescriptorSetsLayoutInfo::AddDescriptor(int32 DescriptorSetIndex,const VkDescriptorSetLayoutBinding & Descriptor)
```

AST · строки 109–157

```
112 Если (LayoutTypes.Contains(Descriptor.descriptorType))
114   Операция — LayoutTypes[Descriptor.descriptorType]++
116 Иначе
118   Вызывает LayoutTypes.Add(Descriptor.descriptorType, 1)
121 Если (DescriptorSetIndex >= SetLayouts.Num())
123   Вызывает SetLayouts.SetNum(DescriptorSetIndex + 1, EAllowShrinking::No)
126 Объявляет — FSetLayout& DescSetLayout = SetLayouts[DescriptorSetIndex];
128 Объявляет — VkDescriptorSetLayoutBinding* Binding = new(DescSetLayout.LayoutBindings) VkDescriptorSetLayoutBinding;
129 Записывает в *Binding значение Descriptor
131 Объявляет — const FStageInfo& SetInfo = StageInfos[DescriptorSetIndex];
132 Вызывает check(SetInfo.Types[Descriptor.binding] == Descriptor.descriptorType)
133 Выбор ветви — switch (Descriptor.descriptorType)
135   Ветка VK_DESCRIPTOR_TYPE_SAMPLER
136   Ветка VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER
137   Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
138   Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
139   Ветка VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT
140     Вызывает IncrementChecked(StageInfos[DescriptorSetIndex].NumImageInfos)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
143   Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
144   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC
145     Вызывает IncrementChecked(StageInfos[DescriptorSetIndex].NumBufferInfos)
146     Выходит из ближайшего цикла или switch — break;
147   Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
148     Вызывает IncrementChecked(StageInfos[DescriptorSetIndex].NumAccelerationStructures)
149     Выходит из ближайшего цикла или switch — break;
150   Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
151   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
152     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Вызывает checkf(0, TEXT("Unsupported descriptor type %d"), (int32)Descriptor.descriptorType)
155     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1597845"></a>

## FVulkanDescriptorSetsLayoutInfo::GenerateHash

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 159 · function

```
void FVulkanDescriptorSetsLayoutInfo::GenerateHash(VkPipelineBindPoint InBindPoint)
```

AST · строки 159–190

```
161 Объявляет — const int32 LayoutCount = SetLayouts.Num();
162 Записывает в Hash значение FCrc::MemCrc32(&TypesUsageID, sizeof(uint32), LayoutCount)
164 Цикл — for (int32 layoutIndex = 0; layoutIndex < LayoutCount; ++layoutIndex)
166   Вызывает SetLayouts[layoutIndex].GenerateHash()
167   Записывает в Hash значение FCrc::MemCrc32(&SetLayouts[layoutIndex].Hash, sizeof(uint32), Hash)
170 Объявляет — const uint32 NumStages = GetNumStagesForBindPoint(InBindPoint);
171 Цикл — for (uint32 RemapingIndex = 0; RemapingIndex < NumStages; ++RemapingIndex)
173   Объявляет — const FStageInfo& StageInfo = StageInfos[RemapingIndex];
175   Записывает в Hash значение FCrc::TypeCrc32(StageInfo.PackedGlobalsSize, Hash)
176   Записывает в Hash значение FCrc::TypeCrc32(StageInfo.NumBoundUniformBuffers, Hash)
177   Записывает в Hash значение FCrc::TypeCrc32(StageInfo.NumImageInfos, Hash)
178   Записывает в Hash значение FCrc::TypeCrc32(StageInfo.NumBufferInfos, Hash)
179   Записывает в Hash значение FCrc::TypeCrc32(StageInfo.NumAccelerationStructures, Hash)
181   Объявляет — const TArray<VkDescriptorType>& Types = StageInfo.Types;
182   Записывает в Hash значение FCrc::MemCrc32(Types.GetData(), sizeof(VkDescriptorType) * Types.Num(), Hash)
186 Записывает в BindPoint значение InBindPoint
189 Записывает в Hash значение FCrc::MemCrc32(&BindPoint, sizeof(BindPoint), Hash)
```

<a id="sym-1597846"></a>

## FVulkanDescriptorSetsLayoutInfo::CompileTypesUsageID

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 193 · function

```
void FVulkanDescriptorSetsLayoutInfo::CompileTypesUsageID()
```

AST · строки 193–220

```
195 Объявляет — FScopeLock ScopeLock(&GTypesUsageCS);
197 Объявляет — static TMap<uint32, uint32> GTypesUsageHashMap;
198 Объявляет — static uint32 GUniqueID = 1;
200 Вызывает LayoutTypes.KeySort([](VkDescriptorType A, VkDescriptorType B) { return static_cast<uint32>(A) < static_cast<uint32>(B); })
205 Объявляет — uint32 TypesUsageHash = 0;
206 Перебор — for (const auto& Elem : LayoutTypes)
208   Записывает в TypesUsageHash значение FCrc::MemCrc32(&Elem.Value, sizeof(uint32), TypesUsageHash)
211 Объявляет — uint32* UniqueID = GTypesUsageHashMap.Find(TypesUsageHash);
212 Если (UniqueID == nullptr)
214   Записывает в TypesUsageID значение GTypesUsageHashMap.Add(TypesUsageHash, GUniqueID++)
216 Иначе
218   Записывает в TypesUsageID значение *UniqueID
```

<a id="sym-1597847"></a>

## FVulkanDescriptorSetsLayoutInfo::CompileTypesUsageID::__anonafe328650102

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 201 · function

```
FVulkanDescriptorSetsLayoutInfo::CompileTypesUsageID::__anonafe328650102(VkDescriptorType A, VkDescriptorType B)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — []
202 Возвращает static_cast<uint32>(A) < static_cast<uint32>(B)
```

<a id="sym-1597848"></a>

## FVulkanDescriptorSetsLayout::FVulkanDescriptorSetsLayout

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 225 · function

```
FVulkanDescriptorSetsLayout::FVulkanDescriptorSetsLayout(FVulkanDevice * InDevice)
```

AST · строки 225–228

```
225 Инициализирует — : Device(InDevice)
227 Пустое тело функции.
```

<a id="sym-1597849"></a>

## FVulkanDescriptorSetsLayout::~FVulkanDescriptorSetsLayout

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 230 · function

```
FVulkanDescriptorSetsLayout::~FVulkanDescriptorSetsLayout()
```

Передаёт управление LayoutHandles.Reset с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 230–234

```
233 Вызывает LayoutHandles.Reset(0)
```

<a id="sym-1597850"></a>

## FVulkanDescriptorSetsLayout::Compile

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 236 · function

```
void FVulkanDescriptorSetsLayout::Compile(FVulkanDescriptorSetLayoutMap & DSetLayoutMap)
```

AST · строки 236–339

```
238 Вызывает check(LayoutHandles.Num() == 0)
241 Объявляет — const VkPhysicalDeviceLimits& Limits = Device->GetLimits();
244 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_SAMPLER] + LayoutTypes[VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER] <= Limits.maxDescriptorSetSamplers)
249 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER] + LayoutTypes[VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC] <= Limits.maxDescriptorSetUniformBuffers)
254 Вызывает check(Device->GetVendorId() == EGpuVendorId::Amd || LayoutTypes[VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC] <= Limits.maxDescriptorSetUniformBuffersDynamic)
259 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_STORAGE_BUFFER] + LayoutTypes[VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC] <= Limits.maxDescriptorSetStorageBuffers)
264 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC] <= Limits.maxDescriptorSetStorageBuffersDynamic)
268 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER] + LayoutTypes[VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE] + LayoutTypes[VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER] <= Limits.maxDescriptorSetSampledImages)
274 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_STORAGE_IMAGE] + LayoutTypes[VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER] <= Limits.maxDescriptorSetStorageImages)
278 Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT] <= Limits.maxDescriptorSetInputAttachments)
280 Если (GRHISupportsRayTracing)
282   Вызывает check(LayoutTypes[VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR] < Device->GetOptionalExtensionProperties().AccelerationStructureProps.maxDescriptorSetAccelerationStructures)
285 Вызывает LayoutHandles.Empty(SetLayouts.Num())
287 Если (UseVulkanDescriptorCache())
289   Вызывает LayoutHandleIds.Empty(SetLayouts.Num())
292 Перебор — for (FSetLayout& Layout : SetLayouts)
294   Объявляет — VkDescriptorSetLayout* LayoutHandle = new(LayoutHandles) VkDescriptorSetLayout;
296   Объявляет — uint32* LayoutHandleId = nullptr;
297   Если (UseVulkanDescriptorCache())
299     Записывает в LayoutHandleId значение new(LayoutHandleIds) uint32
302   Если (FVulkanDescriptorSetLayoutEntry* Found = DSetLayoutMap.Find(Layout))
304     Записывает в *LayoutHandle значение Found->Handle
305     Если (LayoutHandleId)
307       Записывает в *LayoutHandleId значение Found->HandleId
309     Переходит к следующей итерации — continue;
312   Объявляет — VkDescriptorSetLayoutCreateInfo DescriptorLayoutInfo;
313   Вызывает ZeroVulkanStruct(DescriptorLayoutInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO)
314   Записывает в DescriptorLayoutInfo.bindingCount значение Layout.LayoutBindings.Num()
315   Записывает в DescriptorLayoutInfo.pBindings значение Layout.LayoutBindings.GetData()
317   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateDescriptorSetLayout(Device->GetHandle(), &DescriptorLayoutInfo, VULKAN_CPU_ALLOCATOR, LayoutHandle))
319   Если (LayoutHandleId)
321     Записывает в *LayoutHandleId значение ++GVulkanDSetLayoutHandleIdCounter
324   Объявляет — FVulkanDescriptorSetLayoutEntry DescriptorSetLayoutEntry;
325   Записывает в DescriptorSetLayoutEntry.Handle значение *LayoutHandle
326   Записывает в DescriptorSetLayoutEntry.HandleId значение LayoutHandleId ? *LayoutHandleId : 0
328   Вызывает DSetLayoutMap.Add(Layout, DescriptorSetLayoutEntry)
331 Если (TypesUsageID == ~0)
333   Вызывает CompileTypesUsageID()
336 Вызывает ZeroVulkanStruct(DescriptorSetAllocateInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO)
337 Записывает в DescriptorSetAllocateInfo.descriptorSetCount значение LayoutHandles.Num()
338 Записывает в DescriptorSetAllocateInfo.pSetLayouts значение LayoutHandles.GetData()
```

<a id="sym-1597851"></a>

## FVulkanDescriptorSetWriter::SetupDescriptorWrites

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 344 · function

```
uint32 FVulkanDescriptorSetWriter::SetupDescriptorWrites(const TArray<VkDescriptorType> & Types,FVulkanHashableDescriptorInfo * InHashableDescriptorInfos,VkWriteDescriptorSet * InWriteDescriptors,VkDescriptorImageInfo * InImageInfo,VkDescriptorBufferInfo * InBufferInfo,uint8 * InBindingToDynamicOffsetMap,VkWriteDescriptorSetAccelerationStructureKHR * InAccelerationStructuresWriteDescriptors,VkAccelerationStructureKHR * InAccelerationStructures,const FVulkanSamplerState & DefaultSampler,const FVulkanView::FTextureView & DefaultImageView)
```

AST · строки 344–415

```
351 Записывает в HashableDescriptorInfos значение InHashableDescriptorInfos
352 Записывает в WriteDescriptors значение InWriteDescriptors
353 Записывает в NumWrites значение Types.Num()
355 Записывает в BindingToDynamicOffsetMap значение InBindingToDynamicOffsetMap
357 Вызывает InitWrittenMasks(NumWrites)
359 Объявляет — uint32 DynamicOffsetIndex = 0;
361 Цикл — for (int32 Index = 0; Index < Types.Num(); ++Index)
363   Записывает в InWriteDescriptors->sType значение VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET
364   Записывает в InWriteDescriptors->dstBinding значение Index
365   Записывает в InWriteDescriptors->descriptorCount значение 1
366   Записывает в InWriteDescriptors->descriptorType значение Types[Index]
368   Выбор ветви — switch (Types[Index])
370     Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC
371       Записывает в BindingToDynamicOffsetMap[Index] значение DynamicOffsetIndex
372       Операция — ++DynamicOffsetIndex
373       Записывает в InWriteDescriptors->pBufferInfo значение InBufferInfo++
374       Выходит из ближайшего цикла или switch — break;
375     Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
376     Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
377       Записывает в InWriteDescriptors->pBufferInfo значение InBufferInfo++
378       Выходит из ближайшего цикла или switch — break;
379     Ветка VK_DESCRIPTOR_TYPE_SAMPLER
380       Вызывает SetWrittenBase(Index)
381     Ветка VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER
382     Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
383     Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
384     Ветка VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT
386       Если (InHashableDescriptorInfos)
388         Записывает в InHashableDescriptorInfos[Index].Image.SamplerId значение DefaultSampler.SamplerId
389         Записывает в InHashableDescriptorInfos[Index].Image.ImageViewId значение DefaultImageView.ViewId
390         Записывает в InHashableDescriptorInfos[Index].Image.ImageLayout значение static_cast<uint32>(VK_IMAGE_LAYOUT_GENERAL)
392       Записывает в InImageInfo->sampler значение DefaultSampler.Sampler
393       Записывает в InImageInfo->imageView значение DefaultImageView.View
394       Записывает в InImageInfo->imageLayout значение VK_IMAGE_LAYOUT_GENERAL
395       Записывает в InWriteDescriptors->pImageInfo значение InImageInfo++
396       Выходит из ближайшего цикла или switch — break;
397     Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
398     Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
399       Выходит из ближайшего цикла или switch — break;
400     Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
401       Записывает в InAccelerationStructuresWriteDescriptors->sType значение VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR
402       Записывает в InAccelerationStructuresWriteDescriptors->pNext значение nullptr
403       Записывает в InAccelerationStructuresWriteDescriptors->accelerationStructureCount значение 1
404       Записывает в InAccelerationStructuresWriteDescriptors->pAccelerationStructures значение InAccelerationStructures++
405       Записывает в InWriteDescriptors->pNext значение InAccelerationStructuresWriteDescriptors++
406       Выходит из ближайшего цикла или switch — break;
407     Ветка default
408       Вызывает checkf(0, TEXT("Unsupported descriptor type %d"), (int32)Types[Index])
409       Выходит из ближайшего цикла или switch — break;
411   Операция — ++InWriteDescriptors
414 Возвращает DynamicOffsetIndex
```

<a id="sym-1597852"></a>

## FVulkanDescriptorSetWriter::CheckAllWritten

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 417 · function

```
void FVulkanDescriptorSetWriter::CheckAllWritten()
```

AST с фрагментами · строки 417–491

```
419 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
420   Объявляет — auto GetVkDescriptorTypeString = [](VkDescriptorType Type) { switch (Type) { // + 19 to skip "VK_DESCRIPTOR_TYPE_" #define VKSWITCHCASE(x) case x: return FString(&TEXT(#x)[19]); VKSWITCHCASE(VK_DESCRIPTOR_TYPE_SAMPLER) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_IMAGE) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC) VKSWITCHCASE(VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT) #undef VKSWITCHCASE default: break; } return FString::Printf(TEXT("Unknown VkDescriptorType %d"), (int32)Type); };
445   Объявляет — const uint32 Writes = NumWrites;
446   Если (Writes == 0)
447     Завершает вызов без значения
449   Объявляет — auto GetWrittenMask = [WrittenMask=WrittenMask, ExcludedMask=ExcludedMask](int32 Index) { return WrittenMask[Index] | ExcludedMask[Index]; };
454   Объявляет — bool bFail = false;
455   Если (Writes <= 32)
457     Записывает в bFail значение GetWrittenMask(0) != ((1llu << Writes) - 1)
459   Иначе
461     Объявляет — const int32 Last = int32(WrittenMask.Num() - 1);
462     Цикл — for (int32 i = 0; !bFail && i < Last; ++i)
464       Объявляет — const uint64 Mask = GetWrittenMask(i);
465       Записывает в bFail значение bFail || Mask != 0xffffffff
468     Объявляет — const uint32 TailCount = Writes - (Last * 32);
469     Вызывает check(TailCount != 0)
470     Объявляет — const uint32 TailMask = (1llu << TailCount) - 1;
471     Записывает в bFail значение bFail || TailMask != GetWrittenMask(Last)
474   Если (bFail)
476     Объявляет — FString Descriptors;
477     Цикл — for (uint32 i = 0; i < Writes; ++i)
479       Объявляет — uint32 Index = i / 32;
480       Объявляет — uint32 Mask = i % 32;
481       Если (0 == (WrittenMask[Index] & (1llu << Mask)))
483         Объявляет — FString TypeString = GetVkDescriptorTypeString(WriteDescriptors[i].descriptorType);
484         Обновляет Descriptors операцией += с FString::Printf(TEXT("\t\tDescriptorWrite %d/%d Was not written(Type %s)\n"), i, NumWrites, *TypeString)
487     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Not All descriptors where filled out. this can/will cause a driver crash\n%ls\n", *Descriptors)
488     Вызывает ensureMsgf(false, TEXT("Not All descriptors where filled out. this can/will cause a driver crash\n%s\n"), *Descriptors)
```

<a id="sym-1597853"></a>

## FVulkanDescriptorSetWriter::CheckAllWritten::__anonafe328650202

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 421 · function

```
FVulkanDescriptorSetWriter::CheckAllWritten::__anonafe328650202(VkDescriptorType Type)
```

Лямбда AST с фрагментами · строки 421–443

```
420 Захват лямбды — []
422 Выбор ветви — switch (Type)
425   Операция — #define VKSWITCHCASE(x) case x: return FString(&TEXT(#x)[19]);
426   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_SAMPLER)
427   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER)
428   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE)
429   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_IMAGE)
430   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER)
431   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER)
432   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER)
433   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER)
434   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC)
435   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC)
436   Вызывает VKSWITCHCASE(VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT)
437   Операция — #undef VKSWITCHCASE
438   Ветка default
439     Выходит из ближайшего цикла или switch — break;
442 Возвращает FString::Printf(TEXT("Unknown VkDescriptorType %d"), (int32)Type)
```

<a id="sym-1597854"></a>

## FVulkanDescriptorSetWriter::CheckAllWritten::__anonafe328650302

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 450 · function

```
FVulkanDescriptorSetWriter::CheckAllWritten::__anonafe328650302(int32 Index)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [WrittenMask=WrittenMask, ExcludedMask=ExcludedMask]
451 Возвращает WrittenMask[Index] | ExcludedMask[Index]
```

<a id="sym-1597855"></a>

## FVulkanDescriptorSetWriter::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 493 · function

```
void FVulkanDescriptorSetWriter::Reset()
```

AST · строки 493–500

```
495 Записывает в bHasVolatileResources значение false
497 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
498   Записывает в WrittenMask значение BaseWrittenMask
```

<a id="sym-1597856"></a>

## FVulkanDescriptorSetWriter::SetWritten

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 501 · function

```
void FVulkanDescriptorSetWriter::SetWritten(uint32 DescriptorIndex)
```

AST · строки 501–508

```
503 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
504   Объявляет — uint32 Index = DescriptorIndex / 32;
505   Объявляет — uint32 Mask = DescriptorIndex % 32;
506   Обновляет WrittenMask[Index] операцией |= с (1 << Mask)
```

<a id="sym-1597857"></a>

## FVulkanDescriptorSetWriter::SetWrittenBase

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 509 · function

```
void FVulkanDescriptorSetWriter::SetWrittenBase(uint32 DescriptorIndex)
```

AST · строки 509–516

```
511 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
512   Объявляет — uint32 Index = DescriptorIndex / 32;
513   Объявляет — uint32 Mask = DescriptorIndex % 32;
514   Обновляет BaseWrittenMask[Index] операцией |= с (1 << Mask)
```

<a id="sym-1597858"></a>

## FVulkanDescriptorSetWriter::InitWrittenMasks

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 518 · function

```
void FVulkanDescriptorSetWriter::InitWrittenMasks(uint32 NumDescriptorWrites)
```

AST · строки 518–529

```
520 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
521   Объявляет — uint32 Size = (NumDescriptorWrites + 31) / 32;
522   Вызывает WrittenMask.Empty(Size)
523   Вызывает WrittenMask.SetNumZeroed(Size)
524   Вызывает BaseWrittenMask.Empty(Size)
525   Вызывает BaseWrittenMask.SetNumZeroed(Size)
526   Вызывает ExcludedMask.Empty(Size)
527   Вызывает ExcludedMask.SetNumZeroed(Size)
```

<a id="sym-1597859"></a>

## FVulkanDescriptorSetWriter::SetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 531 · function

```
void FVulkanDescriptorSetWriter::SetExcludedResources(const TArrayView<uint32> ExcludedResourceCount)
```

AST · строки 531–541

```
533 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
534   Перебор — for (uint32 DescriptorIndex : ExcludedResourceCount)
536     Объявляет — const uint32 Index = DescriptorIndex / 32;
537     Объявляет — const uint32 Mask = DescriptorIndex % 32;
538     Обновляет ExcludedMask[Index] операцией |= с (1 << Mask)
```

<a id="sym-1597860"></a>

## FVulkanDescriptorSetWriter::WriteBindlessUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.cpp, строка 543 · function

```
bool FVulkanDescriptorSetWriter::WriteBindlessUniformBuffer(FVulkanDevice & Device,uint32 DescriptorIndex,const FVulkanUniformBuffer * UniformBuffer)
```

AST · строки 543–556

```
545 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
547   Записывает в BindlessUBIndices[DescriptorIndex] значение UniformBuffer->GetBindlessHandle().GetIndex()
548   Возвращает true
550 Иначе
552   Объявляет — const VulkanRHI::FVulkanAllocation& Allocation = UniformBuffer->GetAllocation();
553   Объявляет — const VkDeviceSize Range = UniformBuffer->IsUniformView() ? PLATFORM_MAX_UNIFORM_BUFFER_RANGE : UniformBuffer->GetSize();
554   Возвращает WriteUniformBuffer(DescriptorIndex, Allocation.GetBufferHandle(), Allocation.HandleId, UniformBuffer->GetOffset(), Range)
```

<a id="sym-1597861"></a>

## FVulkanDescriptorSetsLayoutInfo::FVulkanDescriptorSetsLayoutInfo

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 35 · function

```
FVulkanDescriptorSetsLayoutInfo::FVulkanDescriptorSetsLayoutInfo()
```

AST · строки 35–44

```
38 Цикл — for (uint32 i = VK_DESCRIPTOR_TYPE_BEGIN_RANGE; i <= VK_DESCRIPTOR_TYPE_END_RANGE; ++i)
40   Вызывает LayoutTypes.Add(static_cast<VkDescriptorType>(i), 0)
43 Вызывает LayoutTypes.Add(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR, 0)
```

<a id="sym-1597862"></a>

## FVulkanDescriptorSetsLayoutInfo::GetTypesUsed

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 46 · function

```
uint32 FVulkanDescriptorSetsLayoutInfo::GetTypesUsed(VkDescriptorType Type) const
```

AST · строки 46–56

```
48 Если (LayoutTypes.Contains(Type))
50   Возвращает LayoutTypes[Type]
52 Иначе
54   Возвращает 0
```

<a id="sym-1597863"></a>

## FVulkanDescriptorSetsLayoutInfo::FSetLayout::GenerateHash

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 63 · function

```
void FVulkanDescriptorSetsLayoutInfo::FSetLayout::GenerateHash()
```

AST · строки 63–66

```
65 Записывает в Hash значение FCrc::MemCrc32(LayoutBindings.GetData(), sizeof(VkDescriptorSetLayoutBinding) * LayoutBindings.Num())
```

<a id="sym-1597864"></a>

## FVulkanDescriptorSetsLayoutInfo::GetTypeHash

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 68 · function

```
uint32 FVulkanDescriptorSetsLayoutInfo::GetTypeHash(const FSetLayout & In)
```

AST · строки 68–71

```
70 Возвращает In.Hash
```

<a id="sym-1597865"></a>

## FVulkanDescriptorSetsLayoutInfo::FSetLayout::operator ==

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 73 · function

```
bool FVulkanDescriptorSetsLayoutInfo::FSetLayout::operator ==(const FSetLayout & In) const
```

AST · строки 73–92

```
75 Если (In.Hash != Hash)
77   Возвращает false
80 Объявляет — const int32 NumBindings = LayoutBindings.Num();
81 Если (In.LayoutBindings.Num() != NumBindings)
83   Возвращает false
86 Если (NumBindings != 0 && FMemory::Memcmp(In.LayoutBindings.GetData(), LayoutBindings.GetData(), NumBindings * sizeof(VkDescriptorSetLayoutBinding)) != 0)
88   Возвращает false
91 Возвращает true
```

<a id="sym-1597866"></a>

## FVulkanDescriptorSetsLayoutInfo::FSetLayout::operator !=

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 94 · function

```
bool FVulkanDescriptorSetsLayoutInfo::FSetLayout::operator !=(const FSetLayout & In) const
```

AST · строки 94–97

```
96 Возвращает !(*this == In)
```

<a id="sym-1597867"></a>

## FVulkanDescriptorSetsLayoutInfo::GetLayouts

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 100 · function

```
const TArray<FSetLayout> & FVulkanDescriptorSetsLayoutInfo::GetLayouts() const
```

Границы Ctags · строки 100–103

```
102 Возвращает SetLayouts
```

<a id="sym-1597868"></a>

## FVulkanDescriptorSetsLayoutInfo::FinalizeBindings

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 106 · prototype

```
void FVulkanDescriptorSetsLayoutInfo::FinalizeBindings(const FVulkanDevice & Device,const FUniformBufferGatherInfo & UBGatherInfo,bool bUsesBindless)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597840)

<a id="sym-1597869"></a>

## FVulkanDescriptorSetsLayoutInfo::GenerateHash

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 108 · prototype

```
void FVulkanDescriptorSetsLayoutInfo::GenerateHash(VkPipelineBindPoint InBindPoint)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597845)

<a id="sym-1597870"></a>

## GetTypeHash

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 110 · function

```
uint32 GetTypeHash(const FVulkanDescriptorSetsLayoutInfo & In)
```

AST · строки 110–113

```
112 Возвращает In.Hash
```

<a id="sym-1597871"></a>

## FVulkanDescriptorSetsLayoutInfo::operator ==

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 115 · function

```
bool FVulkanDescriptorSetsLayoutInfo::operator ==(const FVulkanDescriptorSetsLayoutInfo & In) const
```

AST · строки 115–151

```
117 Если (In.Hash != Hash)
119   Возвращает false
122 Если (In.BindPoint != BindPoint)
124   Возвращает false
127 Если (In.SetLayouts.Num() != SetLayouts.Num())
129   Возвращает false
132 Если (In.TypesUsageID != TypesUsageID)
134   Возвращает false
137 Цикл — for (int32 Index = 0; Index < In.SetLayouts.Num(); ++Index)
139   Если (In.SetLayouts[Index] != SetLayouts[Index])
141     Возвращает false
145 Если (StageInfos != In.StageInfos)
147   Возвращает false
150 Возвращает true
```

<a id="sym-1597872"></a>

## FVulkanDescriptorSetsLayoutInfo::CopyFrom

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 153 · function

```
void FVulkanDescriptorSetsLayoutInfo::CopyFrom(const FVulkanDescriptorSetsLayoutInfo & Info)
```

AST · строки 153–160

```
155 Записывает в LayoutTypes значение Info.LayoutTypes
156 Записывает в Hash значение Info.Hash
157 Записывает в TypesUsageID значение Info.TypesUsageID
158 Записывает в SetLayouts значение Info.SetLayouts
159 Записывает в StageInfos значение Info.StageInfos
```

<a id="sym-1597873"></a>

## FVulkanDescriptorSetsLayoutInfo::GetLayoutTypes

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 162 · function

```
const TMap<VkDescriptorType,uint32> & FVulkanDescriptorSetsLayoutInfo::GetLayoutTypes() const
```

Границы Ctags · строки 162–165

```
164 Возвращает LayoutTypes
```

<a id="sym-1597874"></a>

## FVulkanDescriptorSetsLayoutInfo::GetTypesUsageID

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 167 · function

```
uint32 FVulkanDescriptorSetsLayoutInfo::GetTypesUsageID() const
```

AST · строки 167–170

```
169 Возвращает TypesUsageID
```

<a id="sym-1597875"></a>

## FVulkanDescriptorSetsLayoutInfo::HasInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 172 · function

```
bool FVulkanDescriptorSetsLayoutInfo::HasInputAttachments() const
```

AST · строки 172–175

```
174 Возвращает GetTypesUsed(VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT) > 0
```

<a id="sym-1597876"></a>

## FVulkanDescriptorSetsLayoutInfo::FStageInfo::IsEmpty

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 186 · function

```
bool FVulkanDescriptorSetsLayoutInfo::FStageInfo::IsEmpty() const
```

AST · строки 186–194

```
188 Если ((Types.Num() != 0) || (PackedGlobalsSize != 0) || (NumBoundUniformBuffers != 0))
190   Возвращает false
193 Возвращает true
```

<a id="sym-1597877"></a>

## FVulkanDescriptorSetsLayoutInfo::FStageInfo::operator ==

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 196 · function

```
bool FVulkanDescriptorSetsLayoutInfo::FStageInfo::operator ==(const FStageInfo & In) const
```

AST · строки 196–210

```
198 Если (PackedGlobalsSize != In.PackedGlobalsSize || NumBoundUniformBuffers != In.NumBoundUniformBuffers || NumBufferInfos != In.NumBufferInfos || NumImageInfos != In.NumImageInfos || NumAccelerationStructures != In.NumAccelerationStructures || Types.Num() != In.Types.Num() || FMemory::Memcmp(Types.GetData(), In.Types.GetData(), Types.NumBytes()))
206   Возвращает false
209 Возвращает true
```

<a id="sym-1597878"></a>

## FVulkanDescriptorSetsLayoutInfo::CompileTypesUsageID

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 224 · prototype

```
void FVulkanDescriptorSetsLayoutInfo::CompileTypesUsageID()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597846)

<a id="sym-1597879"></a>

## FVulkanDescriptorSetsLayoutInfo::AddDescriptor

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 226 · prototype

```
void FVulkanDescriptorSetsLayoutInfo::AddDescriptor(int32 DescriptorSetIndex,const VkDescriptorSetLayoutBinding & Descriptor)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597844)

<a id="sym-1597880"></a>

## FVulkanDescriptorSetsLayout::FVulkanDescriptorSetsLayout

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 245 · prototype

```
FVulkanDescriptorSetsLayout::FVulkanDescriptorSetsLayout(FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597848)

<a id="sym-1597881"></a>

## FVulkanDescriptorSetsLayout::~FVulkanDescriptorSetsLayout

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 246 · prototype

```
FVulkanDescriptorSetsLayout::~FVulkanDescriptorSetsLayout()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597849)

<a id="sym-1597882"></a>

## FVulkanDescriptorSetsLayout::Compile

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 249 · prototype

```
void FVulkanDescriptorSetsLayout::Compile(FVulkanDescriptorSetLayoutMap & DSetLayoutMap)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597850)

Комментарий исходника

```
Can be called only once, the idea is that the Layout remains fixed.
```

<a id="sym-1597883"></a>

## FVulkanDescriptorSetsLayout::GetHandles

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 251 · function

```
const TArray<VkDescriptorSetLayout> & FVulkanDescriptorSetsLayout::GetHandles() const
```

Границы Ctags · строки 251–254

```
253 Возвращает LayoutHandles
```

<a id="sym-1597884"></a>

## FVulkanDescriptorSetsLayout::GetHandleIds

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 256 · function

```
const TArray<uint32> & FVulkanDescriptorSetsLayout::GetHandleIds() const
```

Границы Ctags · строки 256–259

```
258 Возвращает LayoutHandleIds
```

<a id="sym-1597885"></a>

## FVulkanDescriptorSetsLayout::GetAllocateInfo

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 261 · function

```
const VkDescriptorSetAllocateInfo & FVulkanDescriptorSetsLayout::GetAllocateInfo() const
```

Границы Ctags · строки 261–264

```
263 Возвращает DescriptorSetAllocateInfo
```

<a id="sym-1597886"></a>

## FVulkanDescriptorSetsLayout::GetHash

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 266 · function

```
uint32 FVulkanDescriptorSetsLayout::GetHash() const
```

AST · строки 266–269

```
268 Возвращает Hash
```

<a id="sym-1597887"></a>

## FVulkanDescriptorPool::FVulkanDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 282 · prototype

```
FVulkanDescriptorPool::FVulkanDescriptorPool(FVulkanDevice * InDevice,const FVulkanDescriptorSetsLayout & Layout,uint32 MaxSetsAllocations)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599178)

<a id="sym-1597888"></a>

## FVulkanDescriptorPool::~FVulkanDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 283 · prototype

```
FVulkanDescriptorPool::~FVulkanDescriptorPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599179)

<a id="sym-1597889"></a>

## FVulkanDescriptorPool::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 285 · function

```
VkDescriptorPool FVulkanDescriptorPool::GetHandle() const
```

AST · строки 285–288

```
287 Возвращает DescriptorPool
```

<a id="sym-1597890"></a>

## FVulkanDescriptorPool::CanAllocate

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 290 · function

```
bool FVulkanDescriptorPool::CanAllocate(const FVulkanDescriptorSetsLayout & InLayout) const
```

AST · строки 290–293

```
292 Возвращает MaxDescriptorSets > NumAllocatedDescriptorSets + InLayout.GetLayouts().Num()
```

<a id="sym-1597891"></a>

## FVulkanDescriptorPool::TrackAddUsage

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 295 · prototype

```
void FVulkanDescriptorPool::TrackAddUsage(const FVulkanDescriptorSetsLayout & InLayout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599180)

<a id="sym-1597892"></a>

## FVulkanDescriptorPool::TrackRemoveUsage

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 296 · prototype

```
void FVulkanDescriptorPool::TrackRemoveUsage(const FVulkanDescriptorSetsLayout & InLayout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599181)

<a id="sym-1597893"></a>

## FVulkanDescriptorPool::IsEmpty

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 298 · function

```
bool FVulkanDescriptorPool::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumAllocatedDescriptorSets и правого операнда 0.

AST · строки 298–301

```
300 Возвращает NumAllocatedDescriptorSets == 0
```

<a id="sym-1597894"></a>

## FVulkanDescriptorPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 303 · prototype

```
void FVulkanDescriptorPool::Reset()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599182)

<a id="sym-1597895"></a>

## FVulkanDescriptorPool::AllocateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 304 · prototype

```
bool FVulkanDescriptorPool::AllocateDescriptorSets(const VkDescriptorSetAllocateInfo & InDescriptorSetAllocateInfo,VkDescriptorSet * OutSets)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599183)

<a id="sym-1597896"></a>

## FVulkanDescriptorPool::GetNumAllocatedDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 305 · function

```
uint32 FVulkanDescriptorPool::GetNumAllocatedDescriptorSets() const
```

AST · строки 305–308

```
307 Возвращает NumAllocatedDescriptorSets
```

<a id="sym-1597897"></a>

## FVulkanTypedDescriptorPoolSet::GetFreePool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 329 · prototype

```
FVulkanDescriptorPool * FVulkanTypedDescriptorPoolSet::GetFreePool(bool bForceNewPool=false)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599186)

<a id="sym-1597898"></a>

## FVulkanTypedDescriptorPoolSet::PushNewPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 330 · prototype

```
FVulkanDescriptorPool * FVulkanTypedDescriptorPoolSet::PushNewPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599185)

<a id="sym-1597899"></a>

## FVulkanTypedDescriptorPoolSet::FVulkanTypedDescriptorPoolSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 336 · function

```
FVulkanTypedDescriptorPoolSet::FVulkanTypedDescriptorPoolSet(FVulkanDevice * InDevice,const FVulkanDescriptorSetsLayout & InLayout)
```

AST · строки 336–342

```
337 Инициализирует — : Device(InDevice) , Layout(InLayout) , PoolsCount(0)
341 Вызывает PushNewPool()
```

<a id="sym-1597900"></a>

## FVulkanTypedDescriptorPoolSet::~FVulkanTypedDescriptorPoolSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 344 · prototype

```
FVulkanTypedDescriptorPoolSet::~FVulkanTypedDescriptorPoolSet()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599184)

<a id="sym-1597901"></a>

## FVulkanTypedDescriptorPoolSet::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 346 · prototype

```
void FVulkanTypedDescriptorPoolSet::Reset()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599188)

<a id="sym-1597902"></a>

## FVulkanTypedDescriptorPoolSet::AllocateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 349 · prototype

```
bool FVulkanTypedDescriptorPoolSet::AllocateDescriptorSets(const FVulkanDescriptorSetsLayout & Layout,VkDescriptorSet * OutSets)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599187)

<a id="sym-1597903"></a>

## FVulkanDescriptorPoolSetContainer::FVulkanDescriptorPoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 363 · function

```
FVulkanDescriptorPoolSetContainer::FVulkanDescriptorPoolSetContainer(FVulkanDevice * InDevice)
```

AST · строки 363–368

```
364 Инициализирует — : Device(InDevice) , LastFrameUsed(GFrameNumberRenderThread) , bUsed(true)
367 Пустое тело функции.
```

<a id="sym-1597904"></a>

## FVulkanDescriptorPoolSetContainer::~FVulkanDescriptorPoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 370 · prototype

```
FVulkanDescriptorPoolSetContainer::~FVulkanDescriptorPoolSetContainer()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599189)

<a id="sym-1597905"></a>

## FVulkanDescriptorPoolSetContainer::AcquireTypedPoolSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 372 · prototype

```
FVulkanTypedDescriptorPoolSet * FVulkanDescriptorPoolSetContainer::AcquireTypedPoolSet(const FVulkanDescriptorSetsLayout & Layout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599190)

<a id="sym-1597906"></a>

## FVulkanDescriptorPoolSetContainer::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 374 · prototype

```
void FVulkanDescriptorPoolSetContainer::Reset()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599191)

<a id="sym-1597907"></a>

## FVulkanDescriptorPoolSetContainer::SetUsed

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 376 · function

```
void FVulkanDescriptorPoolSetContainer::SetUsed(bool bInUsed)
```

AST · строки 376–380

```
378 Записывает в bUsed значение bInUsed
379 Записывает в LastFrameUsed значение bUsed ? GFrameNumberRenderThread : LastFrameUsed
```

<a id="sym-1597908"></a>

## FVulkanDescriptorPoolSetContainer::IsUnused

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 382 · function

```
bool FVulkanDescriptorPoolSetContainer::IsUnused() const
```

Возвращает результат применения оператора ! к bUsed.

AST · строки 382–385

```
384 Возвращает !bUsed
```

<a id="sym-1597909"></a>

## FVulkanDescriptorPoolSetContainer::GetLastFrameUsed

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 387 · function

```
uint32 FVulkanDescriptorPoolSetContainer::GetLastFrameUsed() const
```

AST · строки 387–390

```
389 Возвращает LastFrameUsed
```

<a id="sym-1597910"></a>

## FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::FVulkanAsyncPoolSetDeletionWorker

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 408 · function

```
FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::FVulkanAsyncPoolSetDeletionWorker(FVulkanDescriptorPoolSetContainer * InPoolSet)
```

AST · строки 408–410

```
409 Инициализирует — : PoolSet(InPoolSet)
410 Пустое тело функции.
```

<a id="sym-1597911"></a>

## FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::DoWork

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 412 · function

```
void FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::DoWork()
```

AST · строки 412–419

```
414 Вызывает check(PoolSet != nullptr)
416 Операция — delete PoolSet
418 Записывает в PoolSet значение nullptr
```

<a id="sym-1597912"></a>

## FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::SetPoolSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 421 · function

```
void FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::SetPoolSet(FVulkanDescriptorPoolSetContainer * InPoolSet)
```

AST · строки 421–425

```
423 Вызывает check(PoolSet == nullptr)
424 Записывает в PoolSet значение InPoolSet
```

<a id="sym-1597913"></a>

## FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::GetStatId

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 427 · function

```
TStatId FVulkanDescriptorPoolsManager::FVulkanAsyncPoolSetDeletionWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FVulkanAsyncPoolSetDeletionWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FVulkanAsyncPoolSetDeletionWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1597914"></a>

## FVulkanDescriptorPoolsManager::~FVulkanDescriptorPoolsManager

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 434 · prototype

```
FVulkanDescriptorPoolsManager::~FVulkanDescriptorPoolsManager()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599192)

<a id="sym-1597915"></a>

## FVulkanDescriptorPoolsManager::Init

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 436 · function

```
void FVulkanDescriptorPoolsManager::Init(FVulkanDevice * InDevice)
```

Выполняет присваивание Device из InDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–439

```
438 Записывает в Device значение InDevice
```

<a id="sym-1597916"></a>

## FVulkanDescriptorPoolsManager::AcquirePoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 441 · prototype

```
FVulkanDescriptorPoolSetContainer & FVulkanDescriptorPoolsManager::AcquirePoolSetContainer()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599193)

<a id="sym-1597917"></a>

## FVulkanDescriptorPoolsManager::ReleasePoolSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 442 · prototype

```
void FVulkanDescriptorPoolsManager::ReleasePoolSet(FVulkanDescriptorPoolSetContainer & PoolSet)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599194)

<a id="sym-1597918"></a>

## FVulkanDescriptorPoolsManager::GC

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 443 · prototype

```
void FVulkanDescriptorPoolsManager::GC()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599195)

<a id="sym-1597919"></a>

## FVulkanDescriptorSetWriter::FVulkanDescriptorSetWriter

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 501 · function

```
FVulkanDescriptorSetWriter::FVulkanDescriptorSetWriter()
```

AST · строки 501–509

```
502 Инициализирует — : WriteDescriptors(nullptr) , BindingToDynamicOffsetMap(nullptr) , DynamicOffsets(nullptr) , NumWrites(0) , HashableDescriptorInfos(nullptr) , bIsKeyDirty(true)
508 Пустое тело функции.
```

<a id="sym-1597920"></a>

## FVulkanDescriptorSetWriter::GetKey

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 511 · function

```
const FVulkanDSetKey & FVulkanDescriptorSetWriter::GetKey() const
```

Границы Ctags · строки 511–520

```
513 Вызывает check(UseVulkanDescriptorCache())
514 Если (bIsKeyDirty)
516   Вызывает Key.GenerateFromData(HashableDescriptorInfos, sizeof(FVulkanHashableDescriptorInfo) * (NumWrites + 1))
517   Записывает в bIsKeyDirty значение false
519 Возвращает Key
```

<a id="sym-1597921"></a>

## FVulkanDescriptorSetWriter::GetWriteDescriptors

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 522 · function

```
const VkWriteDescriptorSet * FVulkanDescriptorSetWriter::GetWriteDescriptors() const
```

AST · строки 522–525

```
524 Возвращает WriteDescriptors
```

<a id="sym-1597922"></a>

## FVulkanDescriptorSetWriter::GetNumWrites

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 527 · function

```
const uint32 FVulkanDescriptorSetWriter::GetNumWrites() const
```

AST · строки 527–530

```
529 Возвращает NumWrites
```

<a id="sym-1597923"></a>

## FVulkanDescriptorSetWriter::WriteBindlessUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 532 · prototype

```
bool FVulkanDescriptorSetWriter::WriteBindlessUniformBuffer(FVulkanDevice & Device,uint32 DescriptorIndex,const FVulkanUniformBuffer * UniformBuffer)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597860)

<a id="sym-1597924"></a>

## FVulkanDescriptorSetWriter::WriteUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 534 · function

```
bool FVulkanDescriptorSetWriter::WriteUniformBuffer(uint32 DescriptorIndex,VkBuffer BufferHandle,uint32 HandleId,VkDeviceSize Offset,VkDeviceSize Range)
```

AST · строки 534–537

```
536 Возвращает WriteBuffer<VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER>(DescriptorIndex, BufferHandle, HandleId, Offset, Range)
```

<a id="sym-1597925"></a>

## FVulkanDescriptorSetWriter::WriteDynamicUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 539 · function

```
bool FVulkanDescriptorSetWriter::WriteDynamicUniformBuffer(uint32 DescriptorIndex,VkBuffer BufferHandle,uint32 HandleId,VkDeviceSize Offset,VkDeviceSize Range,uint32 DynamicOffset)
```

AST · строки 539–542

```
541 Возвращает WriteBuffer<VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC>(DescriptorIndex, BufferHandle, HandleId, Offset, Range, DynamicOffset)
```

<a id="sym-1597926"></a>

## FVulkanDescriptorSetWriter::WriteSampler

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 544 · function

```
bool FVulkanDescriptorSetWriter::WriteSampler(uint32 DescriptorIndex,const FVulkanSamplerState & Sampler)
```

AST · строки 544–570

```
546 Вызывает check(DescriptorIndex < NumWrites)
547 Вызывает check(WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_SAMPLER || WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER)
548 Объявляет — VkDescriptorImageInfo* ImageInfo = const_cast<VkDescriptorImageInfo*>(WriteDescriptors[DescriptorIndex].pImageInfo);
549 Вызывает check(ImageInfo)
551 Объявляет — bool bChanged = false;
552 Если (UseVulkanDescriptorCache())
554   Объявляет — FVulkanHashableDescriptorInfo& HashableInfo = HashableDescriptorInfos[DescriptorIndex];
555   Вызывает check(Sampler.SamplerId > 0)
556   Если (HashableInfo.Image.SamplerId != Sampler.SamplerId)
558     Записывает в HashableInfo.Image.SamplerId значение Sampler.SamplerId
559     Записывает в ImageInfo->sampler значение Sampler.Sampler
560     Записывает в bChanged значение true
562   Обновляет bIsKeyDirty операцией |= с bChanged
564 Иначе
566   Записывает в bChanged значение CopyAndReturnNotEqual(ImageInfo->sampler, Sampler.Sampler)
569 Возвращает bChanged
```

<a id="sym-1597927"></a>

## FVulkanDescriptorSetWriter::WriteImage

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 572 · function

```
bool FVulkanDescriptorSetWriter::WriteImage(uint32 DescriptorIndex,const FVulkanView::FTextureView & TextureView,VkImageLayout Layout)
```

AST · строки 572–575

```
574 Возвращает WriteTextureView<VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE>(DescriptorIndex, TextureView, Layout)
```

<a id="sym-1597928"></a>

## FVulkanDescriptorSetWriter::WriteInputAttachment

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 577 · function

```
bool FVulkanDescriptorSetWriter::WriteInputAttachment(uint32 DescriptorIndex,const FVulkanView::FTextureView & TextureView,VkImageLayout Layout)
```

AST · строки 577–580

```
579 Возвращает WriteTextureView<VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT>(DescriptorIndex, TextureView, Layout)
```

<a id="sym-1597929"></a>

## FVulkanDescriptorSetWriter::WriteStorageImage

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 582 · function

```
bool FVulkanDescriptorSetWriter::WriteStorageImage(uint32 DescriptorIndex,const FVulkanView::FTextureView & TextureView,VkImageLayout Layout)
```

AST · строки 582–585

```
584 Возвращает WriteTextureView<VK_DESCRIPTOR_TYPE_STORAGE_IMAGE>(DescriptorIndex, TextureView, Layout)
```

<a id="sym-1597930"></a>

## FVulkanDescriptorSetWriter::WriteStorageTexelBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 587 · function

```
bool FVulkanDescriptorSetWriter::WriteStorageTexelBuffer(uint32 DescriptorIndex,const FVulkanView::FTypedBufferView & View)
```

AST · строки 587–590

```
589 Возвращает WriteBufferView<VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER>(DescriptorIndex, View)
```

<a id="sym-1597931"></a>

## FVulkanDescriptorSetWriter::WriteStorageBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 592 · function

```
bool FVulkanDescriptorSetWriter::WriteStorageBuffer(uint32 DescriptorIndex,const FVulkanView::FStructuredBufferView & View)
```

AST · строки 592–595

```
594 Возвращает WriteBuffer<VK_DESCRIPTOR_TYPE_STORAGE_BUFFER>(DescriptorIndex, View.Buffer, View.HandleId, View.Offset, View.Size)
```

<a id="sym-1597932"></a>

## FVulkanDescriptorSetWriter::WriteUniformTexelBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 597 · function

```
bool FVulkanDescriptorSetWriter::WriteUniformTexelBuffer(uint32 DescriptorIndex,const FVulkanView::FTypedBufferView & View)
```

AST · строки 597–600

```
599 Возвращает WriteBufferView<VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER>(DescriptorIndex, View)
```

<a id="sym-1597933"></a>

## FVulkanDescriptorSetWriter::WriteAccelerationStructure

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 602 · function

```
bool FVulkanDescriptorSetWriter::WriteAccelerationStructure(uint32 DescriptorIndex,VkAccelerationStructureKHR InAccelerationStructure)
```

AST с фрагментами · строки 602–635

```
604 Вызывает checkf(!UseVulkanDescriptorCache(), TEXT("Descriptor cache path for WriteAccelerationStructure() is not implemented"))
606 Вызывает check(DescriptorIndex < NumWrites)
607 Вызывает SetWritten(DescriptorIndex)
609 Вызывает check(WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR)
612 Объявляет — const VkWriteDescriptorSetAccelerationStructureKHR* FoundWrite = nullptr;
613 Объявляет — const VkBaseInStructure* Cursor = reinterpret_cast<const VkBaseInStructure*>(WriteDescriptors[DescriptorIndex].pNext);
614 Цикл с условием — while (Cursor)
616   Если (Cursor->sType == VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR)
618     Записывает в FoundWrite значение reinterpret_cast<const VkWriteDescriptorSetAccelerationStructureKHR*>(Cursor)
619     Выходит из ближайшего цикла или switch — break;
621   Записывает в Cursor значение Cursor->pNext
624 Вызывает checkf(FoundWrite, TEXT("Expected to find a VkWriteDescriptorSetAccelerationStructureKHR that's needed to bind an acceleration structure descriptor. ") TEXT("Possibly something went wrong in SetupDescriptorWrites()."))
628 Вызывает checkf(FoundWrite->accelerationStructureCount == 1, TEXT("Acceleration structure write operation is expected to contain exactly one descriptor"))
630 Объявляет — VkAccelerationStructureKHR& AccelerationStructure = *const_cast<VkAccelerationStructureKHR*>(FoundWrite->pAccelerationStructures);
632 Объявляет — bool bChanged = CopyAndReturnNotEqual(AccelerationStructure, InAccelerationStructure);
634 Возвращает bChanged
```

<a id="sym-1597934"></a>

## FVulkanDescriptorSetWriter::SetDescriptorSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 637 · function

```
void FVulkanDescriptorSetWriter::SetDescriptorSet(VkDescriptorSet DescriptorSet)
```

AST · строки 637–643

```
639 Цикл — for (uint32 Index = 0; Index < NumWrites; ++Index)
641   Записывает в WriteDescriptors[Index].dstSet значение DescriptorSet
```

<a id="sym-1597935"></a>

## FVulkanDescriptorSetWriter::WriteBuffer

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 647 · function

```
bool FVulkanDescriptorSetWriter::WriteBuffer(uint32 DescriptorIndex,VkBuffer BufferHandle,uint32 HandleId,VkDeviceSize Offset,VkDeviceSize Range,uint32 DynamicOffset=0)
```

AST · строки 647–704

```
649 Вызывает check(DescriptorIndex < NumWrites)
650 Вызывает SetWritten(DescriptorIndex)
651 Если (DescriptorType == VK_DESCRIPTOR_TYPE_STORAGE_BUFFER)
653   Вызывает checkf(WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_STORAGE_BUFFER || WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC, TEXT("DescriptorType mismatch at index %d: called WriteBuffer<%s> and was expecting %s."), DescriptorIndex, VK_TYPE_TO_STRING(VkDescriptorType, DescriptorType), VK_TYPE_TO_STRING(VkDescriptorType, WriteDescriptors[DescriptorIndex].descriptorType))
657 Иначе
659   Вызывает checkf(WriteDescriptors[DescriptorIndex].descriptorType == DescriptorType, TEXT("DescriptorType mismatch at index %d: called WriteBuffer<%s> and was expecting %s."), DescriptorIndex, VK_TYPE_TO_STRING(VkDescriptorType, DescriptorType), VK_TYPE_TO_STRING(VkDescriptorType, WriteDescriptors[DescriptorIndex].descriptorType))
663 Объявляет — VkDescriptorBufferInfo* BufferInfo = const_cast<VkDescriptorBufferInfo*>(WriteDescriptors[DescriptorIndex].pBufferInfo);
664 Вызывает check(BufferInfo)
666 Объявляет — bool bChanged = false;
667 Если (UseVulkanDescriptorCache())
669   Объявляет — FVulkanHashableDescriptorInfo& HashableInfo = HashableDescriptorInfos[DescriptorIndex];
670   Вызывает check(HandleId > 0)
671   Если (HashableInfo.Buffer.Id != HandleId)
673     Записывает в HashableInfo.Buffer.Id значение HandleId
674     Записывает в BufferInfo->buffer значение BufferHandle
675     Записывает в bChanged значение true
677   Если (HashableInfo.Buffer.Offset != static_cast<uint32>(Offset))
679     Записывает в HashableInfo.Buffer.Offset значение static_cast<uint32>(Offset)
680     Записывает в BufferInfo->offset значение Offset
681     Записывает в bChanged значение true
683   Если (HashableInfo.Buffer.Range != static_cast<uint32>(Range))
685     Записывает в HashableInfo.Buffer.Range значение static_cast<uint32>(Range)
686     Записывает в BufferInfo->range значение Range
687     Записывает в bChanged значение true
689   Обновляет bIsKeyDirty операцией |= с bChanged
691 Иначе
693   Записывает в bChanged значение CopyAndReturnNotEqual(BufferInfo->buffer, BufferHandle)
694   Обновляет bChanged операцией |= с CopyAndReturnNotEqual(BufferInfo->offset, Offset)
695   Обновляет bChanged операцией |= с CopyAndReturnNotEqual(BufferInfo->range, Range)
698 Если (DescriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC)
700   Объявляет — const uint8 DynamicOffsetIndex = BindingToDynamicOffsetMap[DescriptorIndex];
701   Записывает в DynamicOffsets[DynamicOffsetIndex] значение DynamicOffset
703 Возвращает bChanged
```

<a id="sym-1597936"></a>

## FVulkanDescriptorSetWriter::WriteTextureView

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 707 · function

```
bool FVulkanDescriptorSetWriter::WriteTextureView(uint32 DescriptorIndex,const FVulkanView::FTextureView & TextureView,VkImageLayout Layout)
```

AST · строки 707–760

```
709 Вызывает check(DescriptorIndex < NumWrites)
710 Вызывает SetWritten(DescriptorIndex)
711 Если (DescriptorType == VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE)
713   Вызывает checkf(WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE || WriteDescriptors[DescriptorIndex].descriptorType == VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, TEXT("DescriptorType mismatch at index %d: called WriteTextureView<%d> and was expecting %d."), DescriptorIndex, (uint32)DescriptorType, (uint32)WriteDescriptors[DescriptorIndex].descriptorType)
716   Вызывает ensureMsgf(Layout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL || Layout == VK_IMAGE_LAYOUT_SHARED_PRESENT_KHR || Layout == VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL || Layout == VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL || Layout == VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL || Layout == VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL || Layout == VK_IMAGE_LAYOUT_GENERAL, TEXT("Invalid Layout %s, Index %d, Type %s\n"), VK_TYPE_TO_STRING(VkImageLayout, Layout), DescriptorIndex, VK_TYPE_TO_STRING(VkDescriptorType, WriteDescriptors[DescriptorIndex].descriptorType))
725 Иначе
727   Вызывает checkf(WriteDescriptors[DescriptorIndex].descriptorType == DescriptorType, TEXT("DescriptorType mismatch at index %d: called WriteTextureView<%s> and was expecting %s."), DescriptorIndex, VK_TYPE_TO_STRING(VkDescriptorType, DescriptorType), VK_TYPE_TO_STRING(VkDescriptorType, WriteDescriptors[DescriptorIndex].descriptorType))
731 Объявляет — VkDescriptorImageInfo* ImageInfo = const_cast<VkDescriptorImageInfo*>(WriteDescriptors[DescriptorIndex].pImageInfo);
732 Вызывает check(ImageInfo)
734 Объявляет — bool bChanged = false;
735 Если (UseVulkanDescriptorCache())
737   Объявляет — FVulkanHashableDescriptorInfo& HashableInfo = HashableDescriptorInfos[DescriptorIndex];
738   Вызывает check(TextureView.ViewId > 0)
739   Если (HashableInfo.Image.ImageViewId != TextureView.ViewId)
741     Записывает в HashableInfo.Image.ImageViewId значение TextureView.ViewId
742     Записывает в ImageInfo->imageView значение TextureView.View
743     Записывает в bChanged значение true
745   Если (HashableInfo.Image.ImageLayout != static_cast<uint32>(Layout))
747     Записывает в HashableInfo.Image.ImageLayout значение static_cast<uint32>(Layout)
748     Записывает в ImageInfo->imageLayout значение Layout
749     Записывает в bChanged значение true
751   Обновляет bIsKeyDirty операцией |= с bChanged
753 Иначе
755   Записывает в bChanged значение CopyAndReturnNotEqual(ImageInfo->imageView, TextureView.View)
756   Обновляет bChanged операцией |= с CopyAndReturnNotEqual(ImageInfo->imageLayout, Layout)
759 Возвращает bChanged
```

<a id="sym-1597937"></a>

## FVulkanDescriptorSetWriter::WriteBufferView

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 763 · function

```
bool FVulkanDescriptorSetWriter::WriteBufferView(uint32 DescriptorIndex,const FVulkanView::FTypedBufferView & View)
```

AST · строки 763–793

```
765 Вызывает check(DescriptorIndex < NumWrites)
766 Вызывает checkf(WriteDescriptors[DescriptorIndex].descriptorType == DescriptorType, TEXT("DescriptorType mismatch at index %d: called WriteBufferView<%s> and was expecting %s."), DescriptorIndex, VK_TYPE_TO_STRING(VkDescriptorType, DescriptorType), VK_TYPE_TO_STRING(VkDescriptorType, WriteDescriptors[DescriptorIndex].descriptorType))
769 Вызывает SetWritten(DescriptorIndex)
770 Записывает в WriteDescriptors[DescriptorIndex].pTexelBufferView значение &View.View
772 Объявляет — const bool bVolatile = View.bVolatile;
774 Обновляет bHasVolatileResources операцией |= с bVolatile
776 Если (!bVolatile && UseVulkanDescriptorCache())
778   Объявляет — bool bChanged = false;
779   Объявляет — FVulkanHashableDescriptorInfo& HashableInfo = HashableDescriptorInfos[DescriptorIndex];
780   Вызывает check(View.ViewId > 0)
781   Если (HashableInfo.BufferView.Id != View.ViewId)
783     Записывает в HashableInfo.BufferView.Id значение View.ViewId
784     Записывает в bChanged значение true
786   Обновляет bIsKeyDirty операцией |= с bChanged
787   Возвращает bChanged
789 Иначе
791   Возвращает true
```

<a id="sym-1597938"></a>

## FVulkanDescriptorSetWriter::SetupDescriptorWrites

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 815 · prototype

```
uint32 FVulkanDescriptorSetWriter::SetupDescriptorWrites(const TArray<VkDescriptorType> & Types,FVulkanHashableDescriptorInfo * InHashableDescriptorInfos,VkWriteDescriptorSet * InWriteDescriptors,VkDescriptorImageInfo * InImageInfo,VkDescriptorBufferInfo * InBufferInfo,uint8 * InBindingToDynamicOffsetMap,VkWriteDescriptorSetAccelerationStructureKHR * InAccelerationStructuresWriteDescriptors,VkAccelerationStructureKHR * InAccelerationStructures,const FVulkanSamplerState & DefaultSampler,const FVulkanView::FTextureView & DefaultImageView)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597851)

<a id="sym-1597939"></a>

## FVulkanDescriptorSetWriter::CheckAllWritten

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 833 · prototype

```
void FVulkanDescriptorSetWriter::CheckAllWritten()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597852)

<a id="sym-1597940"></a>

## FVulkanDescriptorSetWriter::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 834 · prototype

```
void FVulkanDescriptorSetWriter::Reset()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597855)

<a id="sym-1597941"></a>

## FVulkanDescriptorSetWriter::SetWritten

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 835 · prototype

```
void FVulkanDescriptorSetWriter::SetWritten(uint32 DescriptorIndex)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597856)

<a id="sym-1597942"></a>

## FVulkanDescriptorSetWriter::SetWrittenBase

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 836 · prototype

```
void FVulkanDescriptorSetWriter::SetWrittenBase(uint32 DescriptorIndex)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597857)

<a id="sym-1597943"></a>

## FVulkanDescriptorSetWriter::InitWrittenMasks

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 837 · prototype

```
void FVulkanDescriptorSetWriter::InitWrittenMasks(uint32 NumDescriptorWrites)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597858)

<a id="sym-1597944"></a>

## FVulkanDescriptorSetWriter::SetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 838 · prototype

```
void FVulkanDescriptorSetWriter::SetExcludedResources(const TArrayView<uint32> ExcludedResourceCount)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597859)

<a id="sym-1597945"></a>

## FVulkanGenericDescriptorPool::FVulkanGenericDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 845 · prototype

```
FVulkanGenericDescriptorPool::FVulkanGenericDescriptorPool(FVulkanDevice * InDevice,uint32 InMaxDescriptorSets,const float PoolSizes[VK_DESCRIPTOR_TYPE_RANGE_SIZE])
```

Реализация для этой записи пока не установлена.

<a id="sym-1597946"></a>

## FVulkanGenericDescriptorPool::~FVulkanGenericDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 846 · prototype

```
FVulkanGenericDescriptorPool::~FVulkanGenericDescriptorPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599205)

<a id="sym-1597947"></a>

## FVulkanGenericDescriptorPool::GetDevice

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 848 · function

```
FVulkanDevice * FVulkanGenericDescriptorPool::GetDevice() const
```

AST · строки 848–851

```
850 Возвращает Device
```

<a id="sym-1597948"></a>

## FVulkanGenericDescriptorPool::GetMaxDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 853 · function

```
uint32 FVulkanGenericDescriptorPool::GetMaxDescriptorSets() const
```

AST · строки 853–856

```
855 Возвращает MaxDescriptorSets
```

<a id="sym-1597949"></a>

## FVulkanGenericDescriptorPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 858 · prototype

```
void FVulkanGenericDescriptorPool::Reset()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599206)

<a id="sym-1597950"></a>

## FVulkanGenericDescriptorPool::AllocateDescriptorSet

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 859 · prototype

```
bool FVulkanGenericDescriptorPool::AllocateDescriptorSet(VkDescriptorSetLayout Layout,VkDescriptorSet & OutSet)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599207)

<a id="sym-1597951"></a>

## FVulkanDescriptorSetCache::FVulkanDescriptorSetCache

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 872 · prototype

```
FVulkanDescriptorSetCache::FVulkanDescriptorSetCache(FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599208)

<a id="sym-1597952"></a>

## FVulkanDescriptorSetCache::~FVulkanDescriptorSetCache

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 873 · prototype

```
FVulkanDescriptorSetCache::~FVulkanDescriptorSetCache()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599209)

<a id="sym-1597953"></a>

## FVulkanDescriptorSetCache::GetDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 875 · prototype

```
void FVulkanDescriptorSetCache::GetDescriptorSets(const FVulkanDSetsKey & DSetsKey,const FVulkanDescriptorSetsLayout & SetsLayout,TArray<FVulkanDescriptorSetWriter> & DSWriters,VkDescriptorSet * OutSets)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599212)

<a id="sym-1597954"></a>

## FVulkanDescriptorSetCache::GC

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 877 · prototype

```
void FVulkanDescriptorSetCache::GC()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599213)

<a id="sym-1597955"></a>

## FVulkanDescriptorSetCache::UpdateAllocRatio

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 880 · prototype

```
void FVulkanDescriptorSetCache::UpdateAllocRatio()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599210)

<a id="sym-1597956"></a>

## FVulkanDescriptorSetCache::AddCachedPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 881 · prototype

```
void FVulkanDescriptorSetCache::AddCachedPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599211)

<a id="sym-1597957"></a>

## FVulkanDescriptorSetCache::FCachedPool::FCachedPool

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 893 · prototype

```
FVulkanDescriptorSetCache::FCachedPool::FCachedPool(FVulkanDevice * InDevice,uint32 InMaxDescriptorSets,const float PoolSizesRatio[VK_DESCRIPTOR_TYPE_RANGE_SIZE])
```

Реализация для этой записи пока не установлена.

<a id="sym-1597958"></a>

## FVulkanDescriptorSetCache::FCachedPool::GetMaxDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 895 · function

```
uint32 FVulkanDescriptorSetCache::FCachedPool::GetMaxDescriptorSets() const
```

Возвращает результат Pool.GetMaxDescriptorSets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–898

```
897 Возвращает Pool.GetMaxDescriptorSets()
```

<a id="sym-1597959"></a>

## FVulkanDescriptorSetCache::FCachedPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 900 · prototype

```
void FVulkanDescriptorSetCache::FCachedPool::Reset()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599217)

<a id="sym-1597960"></a>

## FVulkanDescriptorSetCache::FCachedPool::CanGC

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 901 · prototype

```
bool FVulkanDescriptorSetCache::FCachedPool::CanGC() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599218)

<a id="sym-1597961"></a>

## FVulkanDescriptorSetCache::FCachedPool::CalcAllocRatio

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 902 · prototype

```
float FVulkanDescriptorSetCache::FCachedPool::CalcAllocRatio() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599219)

<a id="sym-1597962"></a>

## FVulkanDescriptorSetCache::FCachedPool::FindDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 904 · prototype

```
bool FVulkanDescriptorSetCache::FCachedPool::FindDescriptorSets(const FVulkanDSetsKey & DSetsKey,VkDescriptorSet * OutSets)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599215)

<a id="sym-1597963"></a>

## FVulkanDescriptorSetCache::FCachedPool::CreateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 905 · prototype

```
bool FVulkanDescriptorSetCache::FCachedPool::CreateDescriptorSets(const FVulkanDSetsKey & DSetsKey,const FVulkanDescriptorSetsLayout & SetsLayout,TArray<FVulkanDescriptorSetWriter> & DSWriters,VkDescriptorSet * OutSets)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599216)

<a id="sym-1597964"></a>

## FVulkanDescriptorSetCache::FCachedPool::CalcPoolSizesRatio

Source/Runtime/VulkanRHI/Private/VulkanDescriptorSets.h, строка 908 · prototype

```
void FVulkanDescriptorSetCache::FCachedPool::CalcPoolSizesRatio(float PoolSizesRatio[VK_DESCRIPTOR_TYPE_RANGE_SIZE])
```

[Разбор связанной реализации](symbols-1600.md#sym-1599220)

<a id="sym-1597965"></a>

## DelayAcquireBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 95 · function

```
EDelayAcquireImageType DelayAcquireBackBuffer()
```

AST · строки 95–99

```
97 Объявляет — const int32 DelayType = CVarDelayAcquireBackBuffer.GetValueOnAnyThread();
98 Возвращает (DelayType == 0) ? EDelayAcquireImageType::None : EDelayAcquireImageType::DelayAcquire
```

<a id="sym-1597966"></a>

## LoadValidationCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 102 · function

```
void LoadValidationCache(VkDevice Device,VkValidationCacheEXT & OutValidationCache)
```

AST · строки 102–157

```
104 Объявляет — VkValidationCacheCreateInfoEXT ValidationCreateInfo;
105 Вызывает ZeroVulkanStruct(ValidationCreateInfo, VK_STRUCTURE_TYPE_VALIDATION_CACHE_CREATE_INFO_EXT)
106 Объявляет — TArray<uint8> InData;
108 Объявляет — const FString& CacheFilename = VulkanRHI::GetValidationCacheFilename();
109 Вызывает UE_LOGF(LogVulkanRHI, Display, "Trying validation cache file %ls", *CacheFilename)
110 Если (FFileHelper::LoadFileToArray(InData, *CacheFilename, FILEREAD_Silent) && InData.Num() > 0)
123   Объявляет — int32* DataPtr = (int32*)InData.GetData();
124   Если (*DataPtr > 0)
126     Операция — ++DataPtr
127     Объявляет — int32 Version = *DataPtr++;
128     Если (Version == VK_PIPELINE_CACHE_HEADER_VERSION_ONE)
130       Обновляет DataPtr операцией += с VK_UUID_SIZE / sizeof(int32)
132     Иначе
134       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Bad validation cache file %ls, version=%d, expected %d", *CacheFilename, Version, VK_PIPELINE_CACHE_HEADER_VERSION_ONE)
135       Вызывает InData.Reset(0)
138   Иначе
140     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Bad validation cache file %ls, header size=%d", *CacheFilename, *DataPtr)
141     Вызывает InData.Reset(0)
145 Записывает в ValidationCreateInfo.initialDataSize значение InData.Num()
146 Записывает в ValidationCreateInfo.pInitialData значение InData.Num() > 0 ? InData.GetData() : nullptr
148 Объявляет — PFN_vkCreateValidationCacheEXT vkCreateValidationCache = (PFN_vkCreateValidationCacheEXT)(void*)VulkanRHI::vkGetDeviceProcAddr(Device, "vkCreateValidationCacheEXT");
149 Если (vkCreateValidationCache)
151   Объявляет — VkResult Result = vkCreateValidationCache(Device, &ValidationCreateInfo, VULKAN_CPU_ALLOCATOR, &OutValidationCache);
152   Если (Result != VK_SUCCESS)
154     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Failed to create Vulkan validation cache, VkResult=%d", Result)
```

<a id="sym-1597967"></a>

## GetBestMatchedShadingRateExtents

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 160 · function

```
VkExtent2D GetBestMatchedShadingRateExtents(uint32 ShadingRate,const TArray<VkPhysicalDeviceFragmentShadingRateKHR> & FragmentShadingRates)
```

AST · строки 160–191

```
164 Объявляет — const VkExtent2D DirectMappedExtent = { 1u << (ShadingRate >> 2), 1u << (ShadingRate & 0x03) };
168 Объявляет — VkExtent2D BestMatchedExtent = { 1, 1 };
170 Если (BestMatchedExtent.width != DirectMappedExtent.width || BestMatchedExtent.height != DirectMappedExtent.height)
173   Перебор — for (auto const& Rate : FragmentShadingRates)
175     Если (Rate.fragmentSize.width == DirectMappedExtent.width && Rate.fragmentSize.height == DirectMappedExtent.height)
178       Записывает в BestMatchedExtent значение DirectMappedExtent
179       Выходит из ближайшего цикла или switch — break;
182     Если ((Rate.fragmentSize.width >= BestMatchedExtent.width && Rate.fragmentSize.width <= DirectMappedExtent.width && Rate.fragmentSize.height <= DirectMappedExtent.height && Rate.fragmentSize.height >= BestMatchedExtent.height) || (Rate.fragmentSize.height >= BestMatchedExtent.height && Rate.fragmentSize.height <= DirectMappedExtent.height && Rate.fragmentSize.width <= DirectMappedExtent.width && Rate.fragmentSize.width >= BestMatchedExtent.width))
185       Записывает в BestMatchedExtent значение Rate.fragmentSize
190 Возвращает BestMatchedExtent
```

<a id="sym-1597968"></a>

## FVulkanPhysicalDeviceFeatures::Query

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 194 · function

```
void FVulkanPhysicalDeviceFeatures::Query(VkPhysicalDevice PhysicalDevice,uint32 APIVersion)
```

AST · строки 194–230

```
196 Объявляет — VkPhysicalDeviceFeatures2 PhysicalDeviceFeatures2;
197 Вызывает ZeroVulkanStruct(PhysicalDeviceFeatures2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2)
199 Записывает в PhysicalDeviceFeatures2.pNext значение &Core_1_1
200 Записывает в Core_1_1.sType значение VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES
202 Если (APIVersion >= VK_API_VERSION_1_2)
204   Записывает в Core_1_1.pNext значение &Core_1_2
205   Записывает в Core_1_2.sType значение VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES
208 Если (APIVersion >= VK_API_VERSION_1_3)
210   Записывает в Core_1_2.pNext значение &Core_1_3
211   Записывает в Core_1_3.sType значение VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES
214 Если (APIVersion >= VK_API_VERSION_1_4)
216   Записывает в Core_1_3.pNext значение &Core_1_4
217   Записывает в Core_1_4.sType значение VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_FEATURES
220 Вызывает VulkanRHI::vkGetPhysicalDeviceFeatures2(PhysicalDevice, &PhysicalDeviceFeatures2)
223 Записывает в Core_1_0 значение PhysicalDeviceFeatures2.features
226 Записывает в Core_1_0.robustBufferAccess значение GCVarRobustBufferAccess.GetValueOnAnyThread() > 0 ? VK_TRUE : VK_FALSE
229 Вызывает FVulkanPlatform::RestrictEnabledPhysicalDeviceFeatures(this)
```

<a id="sym-1597969"></a>

## FVulkanDevice::FVulkanDevice

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 234 · function

```
FVulkanDevice::FVulkanDevice(FVulkanDynamicRHI * InRHI,VkPhysicalDevice InGpu)
```

AST · строки 234–272

```
235 Инициализирует — : Device(VK_NULL_HANDLE) , MemoryManager(*this) , DeferredDeletionQueue(*this) , FenceManager(*this) , Gpu(InGpu) , ImmediateContext(nullptr) , PipelineStateCache(nullptr)
243 Записывает в RHI значение InRHI
244 Вызывает FMemory::Memzero(Queues)
245 Вызывает FMemory::Memzero(GpuProps)
246 Вызывает FMemory::Memzero(FormatProperties)
247 Вызывает FMemory::Memzero(PixelFormatComponentMapping)
249 Вызывает ZeroVulkanStruct(GpuIdProps, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES_KHR)
250 Вызывает ZeroVulkanStruct(GpuSubgroupProps, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES)
253 Объявляет — VkPhysicalDeviceProperties2KHR PhysicalDeviceProperties2;
254 Вызывает ZeroVulkanStruct(PhysicalDeviceProperties2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2_KHR)
255 Записывает в PhysicalDeviceProperties2.pNext значение &GpuIdProps
256 Записывает в GpuIdProps.pNext значение &GpuSubgroupProps
257 Вызывает VulkanRHI::vkGetPhysicalDeviceProperties2(Gpu, &PhysicalDeviceProperties2)
258 Записывает в GpuProps значение PhysicalDeviceProperties2.properties
262 Записывает в VendorId значение RHIConvertToGpuVendorId(GpuProps.vendorID)
264 Вызывает UE_LOGF(LogVulkanRHI, Display, "- DeviceName: %ls", ANSI_TO_TCHAR(GpuProps.deviceName))
265 Вызывает UE_LOGF(LogVulkanRHI, Display, "- API=%d.%d.%d (0x%x) Driver=0x%x VendorId=0x%x", VK_VERSION_MAJOR(GpuProps.apiVersion), VK_VERSION_MINOR(GpuProps.apiVersion), VK_VERSION_PATCH(GpuProps.apiVersion), GpuProps.apiVersion, GpuProps.driverVersion, GpuProps.vendorID)
266 Вызывает UE_LOGF(LogVulkanRHI, Display, "- DeviceID=0x%x Type=%ls", GpuProps.deviceID, VK_TYPE_TO_STRING(VkPhysicalDeviceType, GpuProps.deviceType))
267 Вызывает UE_LOGF(LogVulkanRHI, Display, "- Max Descriptor Sets Bound %d", GpuProps.limits.maxBoundDescriptorSets)
268 Вызывает UE_LOGF(LogVulkanRHI, Display, "- Timestamps:  ComputeAndGraphics=%d  Domain=%ls  Period=%f", GpuProps.limits.timestampComputeAndGraphics, VK_TYPE_TO_STRING(VkTimeDomainKHR, FVulkanPlatform::GetTimeDomain()), GpuProps.limits.timestampPeriod)
271 Вызывает ensureMsgf(VendorId != EGpuVendorId::Unknown, TEXT("Unknown vendor ID 0x%x"), GpuProps.vendorID)
```

<a id="sym-1597970"></a>

## FVulkanDevice::~FVulkanDevice

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 274 · function

```
FVulkanDevice::~FVulkanDevice()
```

AST · строки 274–281

```
276 Если (Device != VK_NULL_HANDLE)
278   Вызывает Destroy()
279   Записывает в Device значение VK_NULL_HANDLE
```

<a id="sym-1597971"></a>

## GetQueueInfoString

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 283 · function

```
FString GetQueueInfoString(const VkQueueFamilyProperties & Props)
```

AST · строки 283–304

```
285 Объявляет — FString Info;
286 Если ((Props.queueFlags & VK_QUEUE_GRAPHICS_BIT) == VK_QUEUE_GRAPHICS_BIT)
288   Обновляет Info операцией += с TEXT(" Gfx")
290 Если ((Props.queueFlags & VK_QUEUE_COMPUTE_BIT) == VK_QUEUE_COMPUTE_BIT)
292   Обновляет Info операцией += с TEXT(" Compute")
294 Если ((Props.queueFlags & VK_QUEUE_TRANSFER_BIT) == VK_QUEUE_TRANSFER_BIT)
296   Обновляет Info операцией += с TEXT(" Xfer")
298 Если ((Props.queueFlags & VK_QUEUE_SPARSE_BINDING_BIT) == VK_QUEUE_SPARSE_BINDING_BIT)
300   Обновляет Info операцией += с TEXT(" Sparse")
303 Возвращает Info
```

<a id="sym-1597972"></a>

## FVulkanDevice::CreateDevice

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 306 · function

```
void FVulkanDevice::CreateDevice(TArray<const ANSICHAR * > & DeviceLayers,FVulkanDeviceExtensionArray & UEExtensions)
```

AST · строки 306–550

```
308 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanMisc)
309 Вызывает check(Device == VK_NULL_HANDLE)
312 Объявляет — VkDeviceCreateInfo DeviceInfo;
313 Вызывает ZeroVulkanStruct(DeviceInfo, VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO)
315 Записывает в DeviceInfo.pEnabledFeatures значение &PhysicalDeviceFeatures.Core_1_0
317 Перебор — for (TUniquePtr<FVulkanDeviceExtension>& UEExtension : UEExtensions)
319   Если (UEExtension->InUse())
321     Вызывает DeviceExtensions.Add(UEExtension->GetExtensionName())
322     Вызывает UEExtension->PreCreateDevice(DeviceInfo)
326 Записывает в DeviceInfo.enabledExtensionCount значение DeviceExtensions.Num()
327 Записывает в DeviceInfo.ppEnabledExtensionNames значение DeviceExtensions.GetData()
329 Записывает в DeviceInfo.enabledLayerCount значение DeviceLayers.Num()
330 Записывает в DeviceInfo.ppEnabledLayerNames значение (DeviceInfo.enabledLayerCount > 0) ? DeviceLayers.GetData() : nullptr
333 Объявляет — TArray<VkDeviceQueueCreateInfo> QueueFamilyInfos;
334 Объявляет — int32 GfxQueueFamilyIndex = -1;
335 Объявляет — int32 ComputeQueueFamilyIndex = -1;
336 Объявляет — int32 TransferQueueFamilyIndex = -1;
337 Вызывает UE_LOGF(LogVulkanRHI, Display, "Found %d Queue Families", QueueFamilyProps.Num())
338 Объявляет — uint32 NumPriorities = 0;
339 Цикл — for (int32 FamilyIndex = 0; FamilyIndex < QueueFamilyProps.Num(); ++FamilyIndex)
341   Объявляет — const VkQueueFamilyProperties& CurrProps = QueueFamilyProps[FamilyIndex];
343   Объявляет — bool bIsValidQueue = false;
344   Если (VKHasAllFlags(CurrProps.queueFlags, VK_QUEUE_GRAPHICS_BIT))
346     Если (GfxQueueFamilyIndex == -1)
348       Записывает в GfxQueueFamilyIndex значение FamilyIndex
349       Записывает в bIsValidQueue значение true
351     Иначе
357   Если (VKHasAllFlags(CurrProps.queueFlags, VK_QUEUE_COMPUTE_BIT))
365     Если ((ComputeQueueFamilyIndex == -1) && (GRHIAllowAsyncComputeCvar.GetValueOnAnyThread() != 0 || GAllowPresentOnComputeQueue.GetValueOnAnyThread() != 0 || FParse::Param(FCommandLine::Get(), TEXT("ForceAsyncCompute"))) && !FParse::Param(FCommandLine::Get(), TEXT("DisableAsyncCompute")) && (GfxQueueFamilyIndex != FamilyIndex) && SupportsParallelRendering() && OptionalDeviceExtensions.HasKHRMaintenance9)
372       Записывает в ComputeQueueFamilyIndex значение FamilyIndex
373       Записывает в bIsValidQueue значение true
377   Если (VKHasAllFlags(CurrProps.queueFlags, VK_QUEUE_TRANSFER_BIT))
386     Если ((TransferQueueFamilyIndex == -1) && !VKHasAnyFlags(CurrProps.queueFlags, VK_QUEUE_GRAPHICS_BIT | VK_QUEUE_COMPUTE_BIT) && (GRHIAllowTransferQueueCvar.GetValueOnAnyThread() != 0) && (GfxQueueFamilyIndex != FamilyIndex) && (ComputeQueueFamilyIndex != FamilyIndex) && SupportsParallelRendering() && OptionalDeviceExtensions.HasKHRMaintenance9)
393       Записывает в TransferQueueFamilyIndex значение FamilyIndex
394       Записывает в bIsValidQueue значение true
398   Если (!bIsValidQueue)
400     Вызывает UE_LOGF(LogVulkanRHI, Display, "Skipping unnecessary Queue Family %d: %d queues%ls", FamilyIndex, CurrProps.queueCount, *GetQueueInfoString(CurrProps))
401     Переходит к следующей итерации — continue;
404   Объявляет — VkDeviceQueueCreateInfo& CurrQueue = QueueFamilyInfos.AddZeroed_GetRef();
405   Записывает в CurrQueue.sType значение VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO
406   Записывает в CurrQueue.queueFamilyIndex значение FamilyIndex
407   Записывает в CurrQueue.queueCount значение CurrProps.queueCount
408   Обновляет NumPriorities операцией += с CurrProps.queueCount
409   Вызывает UE_LOGF(LogVulkanRHI, Display, "Initializing Queue Family %d: %d queues%ls", FamilyIndex, CurrProps.queueCount, *GetQueueInfoString(CurrProps))
412 Объявляет — TArray<float> QueuePriorities;
413 Вызывает QueuePriorities.AddUninitialized(NumPriorities)
414 Объявляет — float* CurrentPriority = QueuePriorities.GetData();
415 Цикл — for (int32 Index = 0; Index < QueueFamilyInfos.Num(); ++Index)
417   Объявляет — VkDeviceQueueCreateInfo& CurrQueue = QueueFamilyInfos[Index];
418   Записывает в CurrQueue.pQueuePriorities значение CurrentPriority
420   Объявляет — const VkQueueFamilyProperties& CurrProps = QueueFamilyProps[CurrQueue.queueFamilyIndex];
421   Цикл — for (int32 QueueIndex = 0; QueueIndex < (int32)CurrProps.queueCount; ++QueueIndex)
423     Записывает в *CurrentPriority++ значение 1.0f
427 Записывает в DeviceInfo.queueCreateInfoCount значение QueueFamilyInfos.Num()
428 Записывает в DeviceInfo.pQueueCreateInfos значение QueueFamilyInfos.GetData()
431 Объявляет — VkResult Result = VulkanRHI::vkCreateDevice(Gpu, &DeviceInfo, VULKAN_CPU_ALLOCATOR, &Device);
432 Если (Result == VK_ERROR_INITIALIZATION_FAILED)
434   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Cannot create a Vulkan device. Try updating your video driver to a more recent version.\n"), TEXT("Vulkan device creation failed"))
435   Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
437 Вызывает VERIFYVULKANRESULT_EXPANDED(Result)
439 Вызывает FVulkanPlatform::NotifyFoundDeviceLayersAndExtensions(Gpu, DeviceLayers, DeviceExtensions)
441 Вызывает ActiveQueueFamilies.Reserve((int32)EVulkanQueueType::Count)
443 Объявляет — const uint32 NumBits = QueueFamilyProps[GfxQueueFamilyIndex].timestampValidBits;
444 Вызывает UE_LOGF(LogVulkanRHI, Display, "TimestampValidBits=%u", NumBits)
447 Записывает в Queues[(int32)EVulkanQueueType::Graphics] значение new FVulkanQueue(*this, GfxQueueFamilyIndex, EVulkanQueueType::Graphics)
448 Вызывает ActiveQueueFamilies.Add(GfxQueueFamilyIndex)
449 Если (ComputeQueueFamilyIndex == -1)
452   Записывает в Queues[(int32)EVulkanQueueType::AsyncCompute] значение nullptr
454 Иначе
456   Вызывает ensure(NumBits == QueueFamilyProps[ComputeQueueFamilyIndex].timestampValidBits)
457   Записывает в Queues[(int32)EVulkanQueueType::AsyncCompute] значение new FVulkanQueue(*this, ComputeQueueFamilyIndex, EVulkanQueueType::AsyncCompute)
458   Вызывает ActiveQueueFamilies.Add(ComputeQueueFamilyIndex)
461 Если (TransferQueueFamilyIndex == -1)
464   Записывает в Queues[(int32)EVulkanQueueType::Transfer] значение nullptr
466 Иначе
468   Записывает в Queues[(int32)EVulkanQueueType::Transfer] значение new FVulkanQueue(*this, TransferQueueFamilyIndex, EVulkanQueueType::Transfer)
469   Вызывает ActiveQueueFamilies.Add(TransferQueueFamilyIndex)
472 Если (HasAsyncComputeQueue() && OptionalDeviceExtensions.HasKHRMaintenance9)
474   Объявляет — TArray<VkQueueFamilyProperties2> QueueFamilyProperties2;
475   Вызывает QueueFamilyProperties2.SetNumZeroed(QueueFamilyProps.Num())
476   Объявляет — TArray<VkQueueFamilyOwnershipTransferPropertiesKHR> OwnershipTransferProperties;
477   Вызывает OwnershipTransferProperties.SetNumUninitialized(QueueFamilyProperties2.Num())
479   Цикл — for (int32 QueueIndex = 0; QueueIndex < QueueFamilyProperties2.Num(); ++QueueIndex)
481     Записывает в OwnershipTransferProperties[QueueIndex] значение { .sType = VK_STRUCTURE_TYPE_QUEUE_FAMILY_OWNERSHIP_TRANSFER_PROPERTIES_KHR, .pNext = nullptr, .optimalImageTransferToQueueFamilies = 0 }
487     Записывает в QueueFamilyProperties2[QueueIndex] значение { .sType = VK_STRUCTURE_TYPE_QUEUE_FAMILY_PROPERTIES_2, .pNext = &OwnershipTransferProperties[QueueIndex], }
493   Объявляет — uint32 QueueCount = QueueFamilyProperties2.Num();
494   Вызывает VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties2(Gpu, &QueueCount, QueueFamilyProperties2.GetData())
496   Объявляет — const bool bGraphicsOwnership = OwnershipTransferProperties[GfxQueueFamilyIndex].optimalImageTransferToQueueFamilies & (1u << ComputeQueueFamilyIndex);
497   Объявляет — const bool bAsyncOwnership = OwnershipTransferProperties[ComputeQueueFamilyIndex].optimalImageTransferToQueueFamilies & (1u << GfxQueueFamilyIndex);
498   Объявляет — const bool bTransferOwnership = (TransferQueueFamilyIndex == -1) || ( (OwnershipTransferProperties[TransferQueueFamilyIndex].optimalImageTransferToQueueFamilies & (1u << GfxQueueFamilyIndex)) && (OwnershipTransferProperties[TransferQueueFamilyIndex].optimalImageTransferToQueueFamilies & (1u << ComputeQueueFamilyIndex)));
501   Если (bGraphicsOwnership && bAsyncOwnership && bTransferOwnership)
504     Записывает в bNeedsQueueFamilyOwnershipTransfers значение false
506   Иначе
509     Записывает в GRHIMultiPipelineMergeableAccessMask значение ERHIAccess::Unknown
514 Если (OptionalDeviceExtensions.HasKHRFragmentShadingRate)
516   Объявляет — uint32 FragmentShadingRateCount = 0;
517   Вызывает VulkanRHI::vkGetPhysicalDeviceFragmentShadingRatesKHR(Gpu, &FragmentShadingRateCount, nullptr)
518   Если (FragmentShadingRateCount != 0)
520     Вызывает FragmentShadingRates.SetNum(FragmentShadingRateCount)
521     Цикл — for (uint32 i = 0; i < FragmentShadingRateCount; ++i)
523       Вызывает ZeroVulkanStruct(FragmentShadingRates[i], VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_KHR)
525     Вызывает VulkanRHI::vkGetPhysicalDeviceFragmentShadingRatesKHR(Gpu, &FragmentShadingRateCount, FragmentShadingRates.GetData())
528     Цикл — for (uint32 ShadingRate = 0u; ShadingRate < (uint32)FragmentSizeMap.Num(); ++ShadingRate)
530       Записывает в FragmentSizeMap[ShadingRate] значение GetBestMatchedShadingRateExtents(ShadingRate, FragmentShadingRates)
535 Вызывает UE_LOGF(LogVulkanRHI, Display, "Using %d device layers%ls", DeviceLayers.Num(), DeviceLayers.Num() ? TEXT(":") : TEXT("."))
536 Перебор — for (const ANSICHAR* Layer : DeviceLayers)
538   Вызывает UE_LOGF(LogVulkanRHI, Display, "* %ls", ANSI_TO_TCHAR(Layer))
541 Вызывает UE_LOGF(LogVulkanRHI, Display, "Using %d device extensions:", DeviceExtensions.Num())
542 Перебор — for (const ANSICHAR* Extension : DeviceExtensions)
544   Вызывает UE_LOGF(LogVulkanRHI, Display, "* %ls", ANSI_TO_TCHAR(Extension))
547 Записывает в GVulkanDelayAcquireImage значение DelayAcquireBackBuffer()
549 Вызывает SetupDrawMarkers()
```

<a id="sym-1597973"></a>

## FVulkanDevice::UseMinimalSubmits

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 552 · function

```
bool FVulkanDevice::UseMinimalSubmits() const
```

AST · строки 552–559

```
554 Возвращает (ActiveQueueFamilies.Num() == 1) && !GRHIGlobals.SupportsParallelRHIExecute && !FVulkanDynamicRHI::Get().HasInterruptThread() && !FVulkanDynamicRHI::Get().HasSubmissionThread() && GCVarVulkanUseMinimalSubmits.GetValueOnRenderThread()
```

<a id="sym-1597974"></a>

## FVulkanDevice::SupportsDeviceLocalHostVisible

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 561 · function

```
bool FVulkanDevice::SupportsDeviceLocalHostVisible() const
```

AST · строки 561–574

```
563 Если (HasUnifiedMemory())
565   Возвращает true
568 Если (DeviceMemoryManager.SupportsMemoryType(VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT | VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT))
570   Возвращает (VendorId == EGpuVendorId::Amd) || (GpuProps.deviceType == VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU)
573 Возвращает false
```

<a id="sym-1597975"></a>

## FVulkanDevice::SetupDrawMarkers

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 589 · function

```
void FVulkanDevice::SetupDrawMarkers()
```

AST с фрагментами · строки 589–728

```
591 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
592   Объявляет — const bool bGPUCrashDebugging = UE::RHI::UseGPUCrashDebugging();
593   Объявляет — bool bTraceToolFound = bGPUCrashDebugging;
595   Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
596     Обновляет bTraceToolFound операцией |= с GRenderDocFound
599   Если (RHI->SupportsDebugUtilsExt() || bUseLegacyDebugMarkerExt)
601     Объявляет — bool bUseLabel = bGPUCrashDebugging;
602     Объявляет — bool bUseName = false;
604     Если (OptionalDeviceExtensions.HasEXTToolingInfo)
606       Объявляет — uint32_t ToolCount = 0;
607       Вызывает VulkanRHI::vkGetPhysicalDeviceToolPropertiesEXT(Gpu, &ToolCount, nullptr)
608       Объявляет — TArray<VkPhysicalDeviceToolPropertiesEXT> ToolProperties;
609       Вызывает ToolProperties.SetNumUninitialized(ToolCount)
610       Перебор — for (VkPhysicalDeviceToolPropertiesEXT& Tool : ToolProperties)
612         Вызывает ZeroVulkanStruct(Tool, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TOOL_PROPERTIES)
615       Вызывает VulkanRHI::vkGetPhysicalDeviceToolPropertiesEXT(Gpu, &ToolCount, ToolProperties.GetData())
616       Перебор — for (VkPhysicalDeviceToolPropertiesEXT const& Tool : ToolProperties)
618         Если (Tool.purposes & VK_TOOL_PURPOSE_DEBUG_MARKERS_BIT_EXT)
620           Записывает в bUseName значение true
621           Если (Tool.purposes & VK_TOOL_PURPOSE_TRACING_BIT_EXT)
623             Записывает в bUseLabel значение true
626         Если (Tool.purposes & VK_TOOL_PURPOSE_TRACING_BIT_EXT)
628           Записывает в bTraceToolFound значение true
630         Вызывает UE_LOGF(LogVulkanRHI, Display, "Tool \"%ls\" version %ls PurposeFlags=0x%x", ANSI_TO_TCHAR(Tool.name), ANSI_TO_TCHAR(Tool.version), Tool.purposes)
634     Объявляет — const int VulkanDebugMarkers = FParse::Param(FCommandLine::Get(), TEXT("forcevulkandrawmarkers")) ? 3 : CVarVulkanDebugMarkers.GetValueOnRenderThread();
635     Если (VulkanDebugMarkers != 4)
637       Записывает в bUseLabel значение bUseLabel || (VulkanDebugMarkers & 2)
638       Записывает в bUseName значение bUseName || (VulkanDebugMarkers & 1)
641     Если (bUseLegacyDebugMarkerExt)
643       Если (bUseLabel)
645         Объявляет — static PFN_vkCmdDebugMarkerBeginEXT LegacyCmdBeginDebugLabel;
646         Объявляет — static PFN_vkCmdDebugMarkerEndEXT LegacyCmdEndDebugLabel;
647         Записывает в LegacyCmdBeginDebugLabel значение (PFN_vkCmdDebugMarkerBeginEXT)(void*)VulkanRHI::vkGetDeviceProcAddr(Device, "vkCmdDebugMarkerBeginEXT")
648         Записывает в LegacyCmdEndDebugLabel значение (PFN_vkCmdDebugMarkerEndEXT)(void*)VulkanRHI::vkGetDeviceProcAddr(Device, "vkCmdDebugMarkerEndEXT")
649         Если (LegacyCmdBeginDebugLabel && LegacyCmdEndDebugLabel)
651           Операция — struct Wrap { static VKAPI_ATTR void VKAPI_CALL CmdBeginDebugLabel(VkCommandBuffer CommandBuffer, const VkDebugUtilsLabelEXT* LabelInfo) { VkDebugMarkerMarkerInfoEXT MarkerInfo{ VK_STRUCTURE_TYPE_DEBUG_MARKER_MARKER_INFO_EXT }; MarkerInfo.pMarkerName = LabelInfo->pLabelName; memcpy(MarkerInfo.color, LabelInfo->color, sizeof(LabelInfo->color)); LegacyCmdBeginDebugLabel(CommandBuffer, &MarkerInfo); } static VKAPI_ATTR void VKAPI_CALL CmdEndDebugLabel(VkCommandBuffer CommandBuffer) { LegacyCmdEndDebugLabel(CommandBuffer); } }
665           Записывает в DebugMarkers.CmdBeginDebugLabel значение &Wrap::CmdBeginDebugLabel
666           Записывает в DebugMarkers.CmdEndDebugLabel значение &Wrap::CmdEndDebugLabel
669       Если (bUseName)
671         Объявляет — static PFN_vkDebugMarkerSetObjectNameEXT LegacySetObjectName;
672         Записывает в LegacySetObjectName значение (PFN_vkDebugMarkerSetObjectNameEXT)(void*)VulkanRHI::vkGetDeviceProcAddr(Device, "vkDebugMarkerSetObjectNameEXT")
673         Если (LegacySetObjectName)
675           Операция — struct Wrap { static VKAPI_ATTR VkResult VKAPI_CALL SetObjectName(VkDevice Device, const VkDebugUtilsObjectNameInfoEXT* NameInfo) { if (NameInfo->objectType <= 25) { VkDebugMarkerObjectNameInfoEXT MarkerInfo{ VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_NAME_INFO_EXT }; MarkerInfo.pObjectName = NameInfo->pObjectName; MarkerInfo.object = NameInfo->objectHandle; MarkerInfo.objectType = static_cast<VkDebugReportObjectTypeEXT>(NameInfo->objectType); LegacySetObjectName(Device, &MarkerInfo); } return VK_SUCCESS; } }
691           Записывает в DebugMarkers.SetDebugName значение &Wrap::SetObjectName
695     Иначе
697       Если (bUseLabel)
699         Записывает в DebugMarkers.CmdBeginDebugLabel значение (PFN_vkCmdBeginDebugUtilsLabelEXT)(void*)VulkanRHI::vkGetInstanceProcAddr(RHI->GetInstance(), "vkCmdBeginDebugUtilsLabelEXT")
700         Записывает в DebugMarkers.CmdEndDebugLabel значение (PFN_vkCmdEndDebugUtilsLabelEXT)(void*)VulkanRHI::vkGetInstanceProcAddr(RHI->GetInstance(), "vkCmdEndDebugUtilsLabelEXT")
701         Записывает в DebugMarkers.CmdInsertLabel значение (PFN_vkCmdInsertDebugUtilsLabelEXT)(void*)VulkanRHI::vkGetInstanceProcAddr(RHI->GetInstance(), "vkCmdInsertDebugUtilsLabelEXT")
703       Если (bUseName)
705         Записывает в DebugMarkers.SetDebugName значение (PFN_vkSetDebugUtilsObjectNameEXT)(void*)VulkanRHI::vkGetInstanceProcAddr(RHI->GetInstance(), "vkSetDebugUtilsObjectNameEXT")
709     Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan debug markers support: resource names %ls, begin/end labels %ls.", bUseName ? TEXT("enabled") : TEXT("disabled"), bUseLabel ? TEXT("enabled") : TEXT("disabled"))
712   Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
713     Если (DebugMarkers.CmdBeginDebugLabel && DebugMarkers.CmdEndDebugLabel && bTraceToolFound)
716       Вызывает FDynamicRHI::EnableIdealGPUCaptureOptions(true)
718     Иначе
718       Если (bTraceToolFound)
720         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Vulkan API trace tool detected but not running in ideal GPU capture mode.")
725 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
726   Вызывает FDynamicRHI::EnableIdealGPUCaptureOptions(true)
```

<a id="sym-1597976"></a>

## FVulkanDevice::SetupDrawMarkers::Wrap::CmdBeginDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 653 · function

```
VKAPI_ATTR void VKAPI_CALL FVulkanDevice::SetupDrawMarkers::Wrap::CmdBeginDebugLabel(VkCommandBuffer CommandBuffer,const VkDebugUtilsLabelEXT * LabelInfo)
```

AST · строки 653–659

```
655 Объявляет — VkDebugMarkerMarkerInfoEXT MarkerInfo{ VK_STRUCTURE_TYPE_DEBUG_MARKER_MARKER_INFO_EXT };
656 Записывает в MarkerInfo.pMarkerName значение LabelInfo->pLabelName
657 Вызывает memcpy(MarkerInfo.color, LabelInfo->color, sizeof(LabelInfo->color))
658 Вызывает LegacyCmdBeginDebugLabel(CommandBuffer, &MarkerInfo)
```

<a id="sym-1597977"></a>

## FVulkanDevice::SetupDrawMarkers::Wrap::CmdEndDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 660 · function

```
VKAPI_ATTR void VKAPI_CALL FVulkanDevice::SetupDrawMarkers::Wrap::CmdEndDebugLabel(VkCommandBuffer CommandBuffer)
```

Передаёт управление LegacyCmdEndDebugLabel с аргументами CommandBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 660–663

```
662 Вызывает LegacyCmdEndDebugLabel(CommandBuffer)
```

<a id="sym-1597978"></a>

## FVulkanDevice::SetupDrawMarkers::Wrap::SetObjectName

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 677 · function

```
VKAPI_ATTR VkResult VKAPI_CALL FVulkanDevice::SetupDrawMarkers::Wrap::SetObjectName(VkDevice Device,const VkDebugUtilsObjectNameInfoEXT * NameInfo)
```

AST · строки 677–688

```
679 Если (NameInfo->objectType <= 25)
681   Объявляет — VkDebugMarkerObjectNameInfoEXT MarkerInfo{ VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_NAME_INFO_EXT };
682   Записывает в MarkerInfo.pObjectName значение NameInfo->pObjectName
683   Записывает в MarkerInfo.object значение NameInfo->objectHandle
684   Записывает в MarkerInfo.objectType значение static_cast<VkDebugReportObjectTypeEXT>(NameInfo->objectType)
685   Вызывает LegacySetObjectName(Device, &MarkerInfo)
687 Возвращает VK_SUCCESS
```

<a id="sym-1597979"></a>

## FVulkanDevice::SetupFormats

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 730 · function

```
void FVulkanDevice::SetupFormats()
```

AST · строки 730–1057

```
732 Цикл — for (uint32 Index = 0; Index < VK_FORMAT_RANGE_SIZE; ++Index)
734   Объявляет — const VkFormat Format = (VkFormat)Index;
735   Вызывает FMemory::Memzero(FormatProperties[Index])
736   Вызывает VulkanRHI::vkGetPhysicalDeviceFormatProperties(Gpu, Format, &FormatProperties[Index])
739 Операция — static_assert(sizeof(VkFormat) <= sizeof(GPixelFormats[0].PlatformFormat), "PlatformFormat must be increased!");
742 Объявляет — const VkComponentMapping ComponentMappingRGBA = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_G, VK_COMPONENT_SWIZZLE_B, VK_COMPONENT_SWIZZLE_A };
743 Объявляет — const VkComponentMapping ComponentMappingRGB1 = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_G, VK_COMPONENT_SWIZZLE_B, VK_COMPONENT_SWIZZLE_ONE };
744 Объявляет — const VkComponentMapping ComponentMappingRG01 = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_G, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ONE };
745 Объявляет — const VkComponentMapping ComponentMappingR001 = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ONE };
746 Объявляет — const VkComponentMapping ComponentMappingRIII = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_IDENTITY, VK_COMPONENT_SWIZZLE_IDENTITY, VK_COMPONENT_SWIZZLE_IDENTITY };
747 Объявляет — const VkComponentMapping ComponentMapping000R = { VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_R };
748 Объявляет — const VkComponentMapping ComponentMappingR000 = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ZERO };
749 Объявляет — const VkComponentMapping ComponentMappingRR01 = { VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_R, VK_COMPONENT_SWIZZLE_ZERO, VK_COMPONENT_SWIZZLE_ONE };
753 Цикл — for (int32 Index = 0; Index < PF_MAX; ++Index)
755   Записывает в GPixelFormats[Index].PlatformFormat значение VK_FORMAT_UNDEFINED
756   Записывает в GPixelFormats[Index].Supported значение false
757   Записывает в GVulkanBufferFormat[Index] значение VK_FORMAT_UNDEFINED
760   Записывает в PixelFormatComponentMapping[Index] значение ComponentMappingRGBA
763 Объявляет — const EPixelFormatCapabilities ColorRenderTargetRequiredCapabilities = (EPixelFormatCapabilities::TextureSample | EPixelFormatCapabilities::RenderTarget);
766 Вызывает MapFormatSupport(PF_B8G8R8A8, { VK_FORMAT_B8G8R8A8_UNORM }, ComponentMappingRGBA)
767 Вызывает MapFormatSupport(PF_G8, { VK_FORMAT_R8_UNORM }, ComponentMappingR001)
768 Вызывает MapFormatSupport(PF_FloatRGB, { VK_FORMAT_B10G11R11_UFLOAT_PACK32, VK_FORMAT_R16G16B16_SFLOAT, VK_FORMAT_R16G16B16A16_SFLOAT }, ComponentMappingRGB1, ColorRenderTargetRequiredCapabilities)
769 Вызывает MapFormatSupport(PF_FloatRGBA, { VK_FORMAT_R16G16B16A16_SFLOAT }, ComponentMappingRGBA, 8)
770 Вызывает MapFormatSupport(PF_ShadowDepth, { VK_FORMAT_D16_UNORM }, ComponentMappingRIII)
771 Вызывает MapFormatSupport(PF_G32R32F, { VK_FORMAT_R32G32_SFLOAT }, ComponentMappingRG01, 8)
772 Вызывает MapFormatSupport(PF_A32B32G32R32F, { VK_FORMAT_R32G32B32A32_SFLOAT }, ComponentMappingRGBA, 16)
773 Вызывает MapFormatSupport(PF_G16R16, { VK_FORMAT_R16G16_UNORM, VK_FORMAT_R16G16_SFLOAT }, ComponentMappingRG01)
774 Вызывает MapFormatSupport(PF_G16R16F, { VK_FORMAT_R16G16_SFLOAT }, ComponentMappingRG01)
775 Вызывает MapFormatSupport(PF_G16R16F_FILTER, { VK_FORMAT_R16G16_SFLOAT }, ComponentMappingRG01)
776 Вызывает MapFormatSupport(PF_R16_UINT, { VK_FORMAT_R16_UINT }, ComponentMappingR001)
777 Вызывает MapFormatSupport(PF_R16_SINT, { VK_FORMAT_R16_SINT }, ComponentMappingR001)
778 Вызывает MapFormatSupport(PF_R32_UINT, { VK_FORMAT_R32_UINT }, ComponentMappingR001)
779 Вызывает MapFormatSupport(PF_R32_SINT, { VK_FORMAT_R32_SINT }, ComponentMappingR001)
780 Вызывает MapFormatSupport(PF_R8_UINT, { VK_FORMAT_R8_UINT }, ComponentMappingR001)
781 Вызывает MapFormatSupport(PF_D24, { VK_FORMAT_X8_D24_UNORM_PACK32, VK_FORMAT_D24_UNORM_S8_UINT, VK_FORMAT_D16_UNORM_S8_UINT, VK_FORMAT_D32_SFLOAT, VK_FORMAT_D32_SFLOAT_S8_UINT }, ComponentMappingR000)
782 Вызывает MapFormatSupport(PF_R16F, { VK_FORMAT_R16_SFLOAT }, ComponentMappingR001)
783 Вызывает MapFormatSupport(PF_R16F_FILTER, { VK_FORMAT_R16_SFLOAT }, ComponentMappingR001)
784 Вызывает MapFormatSupport(PF_FloatR11G11B10, { VK_FORMAT_B10G11R11_UFLOAT_PACK32, VK_FORMAT_R16G16B16_SFLOAT, VK_FORMAT_R16G16B16A16_SFLOAT }, ComponentMappingRGB1, ColorRenderTargetRequiredCapabilities)
785 Вызывает MapFormatSupport(PF_A2B10G10R10, { VK_FORMAT_A2B10G10R10_UNORM_PACK32 }, ComponentMappingRGBA, 4)
786 Вызывает MapFormatSupport(PF_A16B16G16R16, { VK_FORMAT_R16G16B16A16_UNORM, VK_FORMAT_R16G16B16A16_SFLOAT }, ComponentMappingRGBA, 8)
787 Вызывает MapFormatSupport(PF_A8, { VK_FORMAT_R8_UNORM }, ComponentMapping000R)
788 Вызывает MapFormatSupport(PF_R5G6B5_UNORM, { VK_FORMAT_R5G6B5_UNORM_PACK16 }, ComponentMappingRGBA)
789 Вызывает MapFormatSupport(PF_B5G5R5A1_UNORM, { VK_FORMAT_A1R5G5B5_UNORM_PACK16, VK_FORMAT_R5G5B5A1_UNORM_PACK16, VK_FORMAT_B8G8R8A8_UNORM }, ComponentMappingRGBA)
790 Вызывает MapFormatSupport(PF_R8G8B8A8, { VK_FORMAT_R8G8B8A8_UNORM }, ComponentMappingRGBA)
791 Вызывает MapFormatSupport(PF_R8G8B8A8_UINT, { VK_FORMAT_R8G8B8A8_UINT }, ComponentMappingRGBA)
792 Вызывает MapFormatSupport(PF_R8G8B8A8_SNORM, { VK_FORMAT_R8G8B8A8_SNORM }, ComponentMappingRGBA)
793 Вызывает MapFormatSupport(PF_R16G16_UINT, { VK_FORMAT_R16G16_UINT }, ComponentMappingRG01)
794 Вызывает MapFormatSupport(PF_R16G16_SINT, { VK_FORMAT_R16G16_SINT }, ComponentMappingRG01)
795 Вызывает MapFormatSupport(PF_R16G16B16A16_UINT, { VK_FORMAT_R16G16B16A16_UINT }, ComponentMappingRGBA)
796 Вызывает MapFormatSupport(PF_R16G16B16A16_SINT, { VK_FORMAT_R16G16B16A16_SINT }, ComponentMappingRGBA)
797 Вызывает MapFormatSupport(PF_R32G32_UINT, { VK_FORMAT_R32G32_UINT }, ComponentMappingRG01)
798 Вызывает MapFormatSupport(PF_R32G32B32A32_UINT, { VK_FORMAT_R32G32B32A32_UINT }, ComponentMappingRGBA)
799 Вызывает MapFormatSupport(PF_R16G16B16A16_SNORM, { VK_FORMAT_R16G16B16A16_SNORM, VK_FORMAT_R16G16B16A16_SFLOAT }, ComponentMappingRGBA)
800 Вызывает MapFormatSupport(PF_R16G16B16A16_UNORM, { VK_FORMAT_R16G16B16A16_UNORM, VK_FORMAT_R16G16B16A16_SFLOAT }, ComponentMappingRGBA)
801 Вызывает MapFormatSupport(PF_R8G8, { VK_FORMAT_R8G8_UNORM }, ComponentMappingRG01)
802 Вызывает MapFormatSupport(PF_V8U8, { VK_FORMAT_R8G8_UNORM }, ComponentMappingRG01)
803 Вызывает MapFormatSupport(PF_R32_FLOAT, { VK_FORMAT_R32_SFLOAT }, ComponentMappingR001)
804 Вызывает MapFormatSupport(PF_R8, { VK_FORMAT_R8_UNORM }, ComponentMappingR001)
805 Вызывает MapFormatSupport(PF_G16R16_SNORM, { VK_FORMAT_R16G16_SNORM }, ComponentMappingRG01)
806 Вызывает MapFormatSupport(PF_R8G8_UINT, { VK_FORMAT_R8G8_UINT }, ComponentMappingRG01)
807 Вызывает MapFormatSupport(PF_R32G32B32_UINT, { VK_FORMAT_R32G32B32_UINT }, ComponentMappingRGB1)
808 Вызывает MapFormatSupport(PF_R32G32B32_SINT, { VK_FORMAT_R32G32B32_SINT }, ComponentMappingRGB1)
809 Вызывает MapFormatSupport(PF_R32G32B32F, { VK_FORMAT_R32G32B32_SFLOAT }, ComponentMappingRGB1)
810 Вызывает MapFormatSupport(PF_R8_SINT, { VK_FORMAT_R8_SINT }, ComponentMappingR001)
811 Вызывает MapFormatSupport(PF_R8G8B8, { VK_FORMAT_R8G8B8_UNORM }, ComponentMappingRGB1, ColorRenderTargetRequiredCapabilities)
815 Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
817   Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
818     Объявляет — const EPixelFormatCapabilities RequiredCaps64U = GRenderDocFound ? EPixelFormatCapabilities::UAV : (EPixelFormatCapabilities::UAV | EPixelFormatCapabilities::TextureAtomics);
819     Ветка препроцессора — #else
820       Объявляет — const EPixelFormatCapabilities RequiredCaps64U = (EPixelFormatCapabilities::UAV | EPixelFormatCapabilities::TextureAtomics);
822   Вызывает MapFormatSupport(PF_R64_UINT, { VK_FORMAT_R64_UINT, VK_FORMAT_R32G32_UINT }, ComponentMappingR001, RequiredCaps64U)
824   Обновляет GPixelFormats[PF_R64_UINT].Capabilities операцией &= с ~(EPixelFormatCapabilities::AnyTexture | EPixelFormatCapabilities::TextureSample)
825   Если (GRHISupportsAtomicUInt64 && !EnumHasAnyFlags(GPixelFormats[PF_R64_UINT].Capabilities, EPixelFormatCapabilities::UAV))
827     Вызывает UE_LOGF(LogVulkanRHI, Warning, "64bit image atomics were enabled, but the R64 format does not have UAV capabilities.  Disabling support.")
828     Записывает в GRHISupportsAtomicUInt64 значение false
832 Если (CVarVulkanUseD24.GetValueOnAnyThread() != 0)
835   Вызывает MapFormatSupport(PF_DepthStencil, { VK_FORMAT_D24_UNORM_S8_UINT, VK_FORMAT_D32_SFLOAT_S8_UINT, VK_FORMAT_D16_UNORM_S8_UINT }, ComponentMappingRIII)
836   Вызывает MapFormatSupport(PF_X24_G8, { VK_FORMAT_D24_UNORM_S8_UINT, VK_FORMAT_D32_SFLOAT_S8_UINT, VK_FORMAT_D16_UNORM_S8_UINT }, ComponentMappingRR01)
837   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение true
839 Иначе
842   Вызывает MapFormatSupport(PF_DepthStencil, { VK_FORMAT_D32_SFLOAT_S8_UINT, VK_FORMAT_D24_UNORM_S8_UINT, VK_FORMAT_D16_UNORM_S8_UINT }, ComponentMappingRIII)
843   Вызывает MapFormatSupport(PF_X24_G8, { VK_FORMAT_D32_SFLOAT_S8_UINT, VK_FORMAT_D24_UNORM_S8_UINT, VK_FORMAT_D16_UNORM_S8_UINT }, ComponentMappingRR01)
844   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение false
847 Если (FVulkanPlatform::SupportsBCTextureFormats())
849   Вызывает MapFormatSupport(PF_DXT1, { VK_FORMAT_BC1_RGB_UNORM_BLOCK }, ComponentMappingRGB1)
850   Вызывает MapFormatSupport(PF_DXT3, { VK_FORMAT_BC2_UNORM_BLOCK }, ComponentMappingRGBA)
851   Вызывает MapFormatSupport(PF_DXT5, { VK_FORMAT_BC3_UNORM_BLOCK }, ComponentMappingRGBA)
852   Вызывает MapFormatSupport(PF_BC4, { VK_FORMAT_BC4_UNORM_BLOCK }, ComponentMappingRGBA)
853   Вызывает MapFormatSupport(PF_BC5, { VK_FORMAT_BC5_UNORM_BLOCK }, ComponentMappingRGBA)
854   Вызывает MapFormatSupport(PF_BC6H, { VK_FORMAT_BC6H_UFLOAT_BLOCK }, ComponentMappingRGBA)
855   Вызывает MapFormatSupport(PF_BC7, { VK_FORMAT_BC7_UNORM_BLOCK }, ComponentMappingRGBA)
858 Если (FVulkanPlatform::SupportsASTCTextureFormats())
860   Вызывает MapFormatSupport(PF_ASTC_4x4, { VK_FORMAT_ASTC_4x4_UNORM_BLOCK }, ComponentMappingRGBA)
861   Вызывает MapFormatSupport(PF_ASTC_6x6, { VK_FORMAT_ASTC_6x6_UNORM_BLOCK }, ComponentMappingRGBA)
862   Вызывает MapFormatSupport(PF_ASTC_8x8, { VK_FORMAT_ASTC_8x8_UNORM_BLOCK }, ComponentMappingRGBA)
863   Вызывает MapFormatSupport(PF_ASTC_10x10, { VK_FORMAT_ASTC_10x10_UNORM_BLOCK }, ComponentMappingRGBA)
864   Вызывает MapFormatSupport(PF_ASTC_12x12, { VK_FORMAT_ASTC_12x12_UNORM_BLOCK }, ComponentMappingRGBA)
867 Если (FVulkanPlatform::SupportsETC2TextureFormats())
869   Вызывает MapFormatSupport(PF_ETC2_RGB, { VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK }, ComponentMappingRGB1)
870   Вызывает MapFormatSupport(PF_ETC2_RGBA, { VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK }, ComponentMappingRGBA)
871   Вызывает MapFormatSupport(PF_ETC2_R11_EAC, { VK_FORMAT_EAC_R11_UNORM_BLOCK }, ComponentMappingR001)
872   Вызывает MapFormatSupport(PF_ETC2_RG11_EAC, { VK_FORMAT_EAC_R11G11_UNORM_BLOCK }, ComponentMappingRG01)
874 Если (FVulkanPlatform::SupportsR16UnormTextureFormat())
876   Вызывает MapFormatSupport(PF_G16, { VK_FORMAT_R16_UNORM, VK_FORMAT_R16_SFLOAT }, ComponentMappingR001)
878 Иначе
880   Вызывает MapFormatSupport(PF_G16, { VK_FORMAT_R16_SFLOAT, VK_FORMAT_R16_UNORM }, ComponentMappingR001)
883 Если (GetOptionalExtensions().HasEXTTextureCompressionASTCHDR)
885   Вызывает MapFormatSupport(PF_ASTC_4x4_HDR, { VK_FORMAT_ASTC_4x4_SFLOAT_BLOCK_EXT }, ComponentMappingRGBA)
886   Вызывает MapFormatSupport(PF_ASTC_6x6_HDR, { VK_FORMAT_ASTC_6x6_SFLOAT_BLOCK_EXT }, ComponentMappingRGBA)
887   Вызывает MapFormatSupport(PF_ASTC_8x8_HDR, { VK_FORMAT_ASTC_8x8_SFLOAT_BLOCK_EXT }, ComponentMappingRGBA)
888   Вызывает MapFormatSupport(PF_ASTC_10x10_HDR, { VK_FORMAT_ASTC_10x10_SFLOAT_BLOCK_EXT }, ComponentMappingRGBA)
889   Вызывает MapFormatSupport(PF_ASTC_12x12_HDR, { VK_FORMAT_ASTC_12x12_SFLOAT_BLOCK_EXT }, ComponentMappingRGBA)
894 Если (GetOptionalExtensions().HasANDROIDExternalMemoryHardwareBuffer)
896   Обновляет GPixelFormats[PF_Unknown].Capabilities операцией |= с EPixelFormatCapabilities::TextureSample
901 Операция — static_assert(VET_None == 0, "Change loop below to skip VET_None");
902 Цикл — for (int32 VETIndex = (int32)VET_None + 1; VETIndex < VET_MAX; ++VETIndex)
904   Объявляет — const EVertexElementType UEType = (EVertexElementType)VETIndex;
905   Объявляет — const VkFormat VulkanFormat = UEToVkBufferFormat(UEType);
906   Объявляет — const VkFormatProperties& VertexFormatProperties = GetFormatProperties(VulkanFormat);
907   Если (VertexFormatProperties.bufferFeatures == 0)
909     Вызывает UE_LOGF(LogVulkanRHI, Warning, "EVertexElementType(%d) is not supported with VkFormat %d", (int32)UEType, (int32)VulkanFormat)
916 Объявляет — auto GetSRGBMapping = [this](const VkFormat InFormat) { VkFormat SRGBFormat = InFormat; switch (InFormat) { case VK_FORMAT_B8G8R8A8_UNORM: SRGBFormat = VK_FORMAT_B8G8R8A8_SRGB; break; case VK_FORMAT_A8B8G8R8_UNORM_PACK32: SRGBFormat = VK_FORMAT_A8B8G8R8_SRGB_PACK32; break; case VK_FORMAT_R8_UNORM: SRGBFormat = ((GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1) ? VK_FORMAT_R8_UNORM : VK_FORMAT_R8_SRGB); break; case VK_FORMAT_R8G8_UNORM: SRGBFormat = VK_FORMAT_R8G8_SRGB; break; case VK_FORMAT_R8G8B8_UNORM: SRGBFormat = VK_FORMAT_R8G8B8_SRGB; break; case VK_FORMAT_R8G8B8A8_UNORM: SRGBFormat = VK_FORMAT_R8G8B8A8_SRGB; break; case VK_FORMAT_BC1_RGB_UNORM_BLOCK: SRGBFormat = VK_FORMAT_BC1_RGB_SRGB_BLOCK; break; case VK_FORMAT_BC1_RGBA_UNORM_BLOCK: SRGBFormat = VK_FORMAT_BC1_RGBA_SRGB_BLOCK; break; case VK_FORMAT_BC2_UNORM_BLOCK: SRGBFormat = VK_FORMAT_BC2_SRGB_BLOCK; break; case VK_FORMAT_BC3_UNORM_BLOCK: SRGBFormat = VK_FORMAT_BC3_SRGB_BLOCK; break; case VK_FORMAT_BC7_UNORM_BLOCK: SRGBFormat = VK_FORMAT_BC7_SRGB_BLOCK; break; case VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK; break; case VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK; break; case VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK; break; case VK_FORMAT_ASTC_4x4_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_4x4_SRGB_BLOCK; break; case VK_FORMAT_ASTC_5x4_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_5x4_SRGB_BLOCK; break; case VK_FORMAT_ASTC_5x5_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_5x5_SRGB_BLOCK; break; case VK_FORMAT_ASTC_6x5_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_6x5_SRGB_BLOCK; break; case VK_FORMAT_ASTC_6x6_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_6x6_SRGB_BLOCK; break; case VK_FORMAT_ASTC_8x5_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_8x5_SRGB_BLOCK; break; case VK_FORMAT_ASTC_8x6_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_8x6_SRGB_BLOCK; break; case VK_FORMAT_ASTC_8x8_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_8x8_SRGB_BLOCK; break; case VK_FORMAT_ASTC_10x5_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_10x5_SRGB_BLOCK; break; case VK_FORMAT_ASTC_10x6_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_10x6_SRGB_BLOCK; break; case VK_FORMAT_ASTC_10x8_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_10x8_SRGB_BLOCK; break; case VK_FORMAT_ASTC_10x10_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_10x10_SRGB_BLOCK; break; case VK_FORMAT_ASTC_12x10_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_12x10_SRGB_BLOCK; break; case VK_FORMAT_ASTC_12x12_UNORM_BLOCK: SRGBFormat = VK_FORMAT_ASTC_12x12_SRGB_BLOCK; break; // case VK_FORMAT_PVRTC1_2BPP_UNORM_BLOCK_IMG: Format = VK_FORMAT_PVRTC1_2BPP_SRGB_BLOCK_IMG; break; // case VK_FORMAT_PVRTC1_4BPP_UNORM_BLOCK_IMG: Format = VK_FORMAT_PVRTC1_4BPP_SRGB_BLOCK_IMG; break; // case VK_FORMAT_PVRTC2_2BPP_UNORM_BLOCK_IMG: Format = VK_FORMAT_PVRTC2_2BPP_SRGB_BLOCK_IMG; break; // case VK_FORMAT_PVRTC2_4BPP_UNORM_BLOCK_IMG: Format = VK_FORMAT_PVRTC2_4BPP_SRGB_BLOCK_IMG; break; default: break; } // If we're introducing a new format, make sure it's supported if (InFormat != SRGBFormat) { const VkFormatProperties& SRGBFormatProperties = GetFormatProperties(SRGBFormat); if (!VKHasAnyFlags(SRGBFormatProperties.optimalTilingFeatures, VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT)) { // If we can't even sample from it, then reject the suggested SRGB format SRGBFormat = InFormat; } } return SRGBFormat; };
970 Цикл — for (int32 PixelFormatIndex = 0; PixelFormatIndex < PF_MAX; ++PixelFormatIndex)
972   Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[PixelFormatIndex];
973   Если (PixelFormatInfo.Supported)
975     Объявляет — const VkFormat OriginalFormat = (VkFormat)PixelFormatInfo.PlatformFormat;
976     Записывает в GVulkanSRGBFormat[PixelFormatIndex] значение GetSRGBMapping(OriginalFormat)
978   Иначе
980     Записывает в GVulkanSRGBFormat[PixelFormatIndex] значение VK_FORMAT_UNDEFINED
985 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
988   Если (FParse::Param(FCommandLine::Get(), TEXT("PrintVulkanPixelFormatMappings")))
990     Объявляет — auto GetFormatCapabilities = [](EPixelFormatCapabilities FormatCapabilities) { #define VULKAN_CHECK_FORMAT_CAPABILITY(PF_Name) if (EnumHasAllFlags(FormatCapabilities, EPixelFormatCapabilities::PF_Name)) { CapabilitiesString += TEXT(#PF_Name) TEXT(", ");} FString CapabilitiesString; VULKAN_CHECK_FORMAT_CAPABILITY(TextureSample); VULKAN_CHECK_FORMAT_CAPABILITY(TextureCube); VULKAN_CHECK_FORMAT_CAPABILITY(RenderTarget); VULKAN_CHECK_FORMAT_CAPABILITY(DepthStencil); VULKAN_CHECK_FORMAT_CAPABILITY(TextureBlendable); VULKAN_CHECK_FORMAT_CAPABILITY(TextureAtomics); VULKAN_CHECK_FORMAT_CAPABILITY(Buffer); VULKAN_CHECK_FORMAT_CAPABILITY(VertexBuffer); VULKAN_CHECK_FORMAT_CAPABILITY(IndexBuffer); VULKAN_CHECK_FORMAT_CAPABILITY(BufferAtomics); VULKAN_CHECK_FORMAT_CAPABILITY(UAV); return CapabilitiesString; #undef VULKAN_CHECK_FORMAT_CAPABILITY };
1013     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Pixel Format Mappings for Vulkan:")
1014     Вызывает UE_LOGF(LogVulkanRHI, Warning, "%24ls | %24ls | BlockBytes | Components | ComponentMapping | BufferFormat | Capabilities | SRGBFormat", TEXT("PixelFormatName"), TEXT("VulkanFormat"))
1016     Цикл — for (int32 PixelFormatIndex = 0; PixelFormatIndex < PF_MAX; ++PixelFormatIndex)
1018       Если (GPixelFormats[PixelFormatIndex].Supported)
1020         Объявляет — const VkComponentMapping& ComponentMapping = PixelFormatComponentMapping[PixelFormatIndex];
1022         Объявляет — const VkFormat VulkanFormat = (VkFormat)GPixelFormats[PixelFormatIndex].PlatformFormat;
1023         Объявляет — FString VulkanFormatStr(VK_TYPE_TO_STRING(VkFormat, VulkanFormat));
1024         Вызывает VulkanFormatStr.RightChopInline(10)
1026         Объявляет — FString SRGBFormat;
1027         Если (VulkanFormat != GVulkanSRGBFormat[PixelFormatIndex])
1029           Записывает в SRGBFormat значение VK_TYPE_TO_STRING(VkFormat, GVulkanSRGBFormat[PixelFormatIndex])
1030           Вызывает SRGBFormat.RightChopInline(10)
1033         Вызывает UE_LOGF(LogVulkanRHI, Warning, "%24ls | %24ls | %10d | %10d | %10d,%d,%d,%d | %12d |  0x%08X  | %ls", GPixelFormats[PixelFormatIndex].Name, *VulkanFormatStr, GPixelFormats[PixelFormatIndex].BlockBytes, GPixelFormats[PixelFormatIndex].NumComponents, ComponentMapping.r, ComponentMapping.g, ComponentMapping.b, ComponentMapping.a, (int32)GVulkanBufferFormat[PixelFormatIndex], (uint32)GPixelFormats[PixelFormatIndex].Capabilities, *SRGBFormat )
1046     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Pixel Format Capabilities for Vulkan:")
1047     Цикл — for (int32 PixelFormatIndex = 0; PixelFormatIndex < PF_MAX; ++PixelFormatIndex)
1049       Если (GPixelFormats[PixelFormatIndex].Supported)
1051         Объявляет — const FString CapabilitiesString = GetFormatCapabilities(GPixelFormats[PixelFormatIndex].Capabilities);
1052         Вызывает UE_LOGF(LogVulkanRHI, Warning, "%24ls : %ls", GPixelFormats[PixelFormatIndex].Name, *CapabilitiesString)
```

<a id="sym-1597980"></a>

## FVulkanDevice::SetupFormats::__anon03c25c770102

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 917 · function

```
FVulkanDevice::SetupFormats::__anon03c25c770102(const VkFormat InFormat)
```

Лямбда AST · строки 917–968

```
916 Захват лямбды — [this]
918 Объявляет — VkFormat SRGBFormat = InFormat;
919 Выбор ветви — switch (InFormat)
921   Ветка VK_FORMAT_B8G8R8A8_UNORM
921     Записывает в SRGBFormat значение VK_FORMAT_B8G8R8A8_SRGB
921     Выходит из ближайшего цикла или switch — break;
922   Ветка VK_FORMAT_A8B8G8R8_UNORM_PACK32
922     Записывает в SRGBFormat значение VK_FORMAT_A8B8G8R8_SRGB_PACK32
922     Выходит из ближайшего цикла или switch — break;
923   Ветка VK_FORMAT_R8_UNORM
923     Записывает в SRGBFormat значение ((GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1) ? VK_FORMAT_R8_UNORM : VK_FORMAT_R8_SRGB)
923     Выходит из ближайшего цикла или switch — break;
924   Ветка VK_FORMAT_R8G8_UNORM
924     Записывает в SRGBFormat значение VK_FORMAT_R8G8_SRGB
924     Выходит из ближайшего цикла или switch — break;
925   Ветка VK_FORMAT_R8G8B8_UNORM
925     Записывает в SRGBFormat значение VK_FORMAT_R8G8B8_SRGB
925     Выходит из ближайшего цикла или switch — break;
926   Ветка VK_FORMAT_R8G8B8A8_UNORM
926     Записывает в SRGBFormat значение VK_FORMAT_R8G8B8A8_SRGB
926     Выходит из ближайшего цикла или switch — break;
927   Ветка VK_FORMAT_BC1_RGB_UNORM_BLOCK
927     Записывает в SRGBFormat значение VK_FORMAT_BC1_RGB_SRGB_BLOCK
927     Выходит из ближайшего цикла или switch — break;
928   Ветка VK_FORMAT_BC1_RGBA_UNORM_BLOCK
928     Записывает в SRGBFormat значение VK_FORMAT_BC1_RGBA_SRGB_BLOCK
928     Выходит из ближайшего цикла или switch — break;
929   Ветка VK_FORMAT_BC2_UNORM_BLOCK
929     Записывает в SRGBFormat значение VK_FORMAT_BC2_SRGB_BLOCK
929     Выходит из ближайшего цикла или switch — break;
930   Ветка VK_FORMAT_BC3_UNORM_BLOCK
930     Записывает в SRGBFormat значение VK_FORMAT_BC3_SRGB_BLOCK
930     Выходит из ближайшего цикла или switch — break;
931   Ветка VK_FORMAT_BC7_UNORM_BLOCK
931     Записывает в SRGBFormat значение VK_FORMAT_BC7_SRGB_BLOCK
931     Выходит из ближайшего цикла или switch — break;
932   Ветка VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK
932     Записывает в SRGBFormat значение VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK
932     Выходит из ближайшего цикла или switch — break;
933   Ветка VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK
933     Записывает в SRGBFormat значение VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK
933     Выходит из ближайшего цикла или switch — break;
934   Ветка VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK
934     Записывает в SRGBFormat значение VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK
934     Выходит из ближайшего цикла или switch — break;
935   Ветка VK_FORMAT_ASTC_4x4_UNORM_BLOCK
935     Записывает в SRGBFormat значение VK_FORMAT_ASTC_4x4_SRGB_BLOCK
935     Выходит из ближайшего цикла или switch — break;
936   Ветка VK_FORMAT_ASTC_5x4_UNORM_BLOCK
936     Записывает в SRGBFormat значение VK_FORMAT_ASTC_5x4_SRGB_BLOCK
936     Выходит из ближайшего цикла или switch — break;
937   Ветка VK_FORMAT_ASTC_5x5_UNORM_BLOCK
937     Записывает в SRGBFormat значение VK_FORMAT_ASTC_5x5_SRGB_BLOCK
937     Выходит из ближайшего цикла или switch — break;
938   Ветка VK_FORMAT_ASTC_6x5_UNORM_BLOCK
938     Записывает в SRGBFormat значение VK_FORMAT_ASTC_6x5_SRGB_BLOCK
938     Выходит из ближайшего цикла или switch — break;
939   Ветка VK_FORMAT_ASTC_6x6_UNORM_BLOCK
939     Записывает в SRGBFormat значение VK_FORMAT_ASTC_6x6_SRGB_BLOCK
939     Выходит из ближайшего цикла или switch — break;
940   Ветка VK_FORMAT_ASTC_8x5_UNORM_BLOCK
940     Записывает в SRGBFormat значение VK_FORMAT_ASTC_8x5_SRGB_BLOCK
940     Выходит из ближайшего цикла или switch — break;
941   Ветка VK_FORMAT_ASTC_8x6_UNORM_BLOCK
941     Записывает в SRGBFormat значение VK_FORMAT_ASTC_8x6_SRGB_BLOCK
941     Выходит из ближайшего цикла или switch — break;
942   Ветка VK_FORMAT_ASTC_8x8_UNORM_BLOCK
942     Записывает в SRGBFormat значение VK_FORMAT_ASTC_8x8_SRGB_BLOCK
942     Выходит из ближайшего цикла или switch — break;
943   Ветка VK_FORMAT_ASTC_10x5_UNORM_BLOCK
943     Записывает в SRGBFormat значение VK_FORMAT_ASTC_10x5_SRGB_BLOCK
943     Выходит из ближайшего цикла или switch — break;
944   Ветка VK_FORMAT_ASTC_10x6_UNORM_BLOCK
944     Записывает в SRGBFormat значение VK_FORMAT_ASTC_10x6_SRGB_BLOCK
944     Выходит из ближайшего цикла или switch — break;
945   Ветка VK_FORMAT_ASTC_10x8_UNORM_BLOCK
945     Записывает в SRGBFormat значение VK_FORMAT_ASTC_10x8_SRGB_BLOCK
945     Выходит из ближайшего цикла или switch — break;
946   Ветка VK_FORMAT_ASTC_10x10_UNORM_BLOCK
946     Записывает в SRGBFormat значение VK_FORMAT_ASTC_10x10_SRGB_BLOCK
946     Выходит из ближайшего цикла или switch — break;
947   Ветка VK_FORMAT_ASTC_12x10_UNORM_BLOCK
947     Записывает в SRGBFormat значение VK_FORMAT_ASTC_12x10_SRGB_BLOCK
947     Выходит из ближайшего цикла или switch — break;
948   Ветка VK_FORMAT_ASTC_12x12_UNORM_BLOCK
948     Записывает в SRGBFormat значение VK_FORMAT_ASTC_12x12_SRGB_BLOCK
948     Выходит из ближайшего цикла или switch — break;
953   Ветка default
953     Выходит из ближайшего цикла или switch — break;
957 Если (InFormat != SRGBFormat)
959   Объявляет — const VkFormatProperties& SRGBFormatProperties = GetFormatProperties(SRGBFormat);
960   Если (!VKHasAnyFlags(SRGBFormatProperties.optimalTilingFeatures, VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT))
963     Записывает в SRGBFormat значение InFormat
967 Возвращает SRGBFormat
```

<a id="sym-1597981"></a>

## FVulkanDevice::SetupFormats::__anon03c25c770202

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 991 · function

```
FVulkanDevice::SetupFormats::__anon03c25c770202(EPixelFormatCapabilities FormatCapabilities)
```

Лямбда AST · строки 991–1011

```
990 Захват лямбды — []
992 Операция — #define VULKAN_CHECK_FORMAT_CAPABILITY(PF_Name) if (EnumHasAllFlags(FormatCapabilities, EPixelFormatCapabilities::PF_Name)) { CapabilitiesString += TEXT(#PF_Name) TEXT(", ");}
993 Объявляет — FString CapabilitiesString;
995 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(TextureSample)
996 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(TextureCube)
997 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(RenderTarget)
998 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(DepthStencil)
999 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(TextureBlendable)
1000 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(TextureAtomics)
1002 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(Buffer)
1003 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(VertexBuffer)
1004 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(IndexBuffer)
1005 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(BufferAtomics)
1007 Вызывает VULKAN_CHECK_FORMAT_CAPABILITY(UAV)
1009 Возвращает CapabilitiesString
1010 Операция — #undef VULKAN_CHECK_FORMAT_CAPABILITY
```

<a id="sym-1597982"></a>

## FVulkanDevice::GetFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1059 · function

```
const VkFormatProperties & FVulkanDevice::GetFormatProperties(VkFormat InFormat) const
```

Границы Ctags · строки 1059–1078

```
1061 Если (InFormat >= 0 && InFormat < VK_FORMAT_RANGE_SIZE)
1063   Возвращает FormatProperties[InFormat]
1067 Объявляет — const VkFormatProperties* FoundProperties = ExtensionFormatProperties.Find(InFormat);
1068 Если (FoundProperties)
1070   Возвращает *FoundProperties
1074 Объявляет — VkFormatProperties& NewProperties = ExtensionFormatProperties.Add(InFormat);
1075 Вызывает FMemory::Memzero(NewProperties)
1076 Вызывает VulkanRHI::vkGetPhysicalDeviceFormatProperties(Gpu, InFormat, &NewProperties)
1077 Возвращает NewProperties
```

<a id="sym-1597983"></a>

## FVulkanDevice::MapBufferFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1080 · function

```
void FVulkanDevice::MapBufferFormatSupport(FPixelFormatInfo & PixelFormatInfo,EPixelFormat UEFormat,VkFormat VulkanFormat)
```

AST · строки 1080–1121

```
1082 Вызывает check(GVulkanBufferFormat[UEFormat] == VK_FORMAT_UNDEFINED)
1084 Объявляет — const VkFormatProperties& LocalFormatProperties = GetFormatProperties(VulkanFormat);
1085 Объявляет — EPixelFormatCapabilities Capabilities = EPixelFormatCapabilities::None;
1087 Объявляет — auto ConvertBufferCap = [&Capabilities, &LocalFormatProperties](EPixelFormatCapabilities UnrealCap, VkFormatFeatureFlags InFlag) { const bool HasBufferFeature = VKHasAllFlags(LocalFormatProperties.bufferFeatures, InFlag); if (HasBufferFeature) { EnumAddFlags(Capabilities, UnrealCap); } // Make sure we aren't looking in the wrong place for a bit check(!VKHasAnyFlags(LocalFormatProperties.linearTilingFeatures, InFlag)); check(!VKHasAnyFlags(LocalFormatProperties.optimalTilingFeatures, InFlag)); };
1101 Если (LocalFormatProperties.bufferFeatures != 0)
1103   Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::Buffer)
1105   Вызывает ConvertBufferCap(EPixelFormatCapabilities::VertexBuffer, VK_FORMAT_FEATURE_VERTEX_BUFFER_BIT)
1106   Вызывает ConvertBufferCap(EPixelFormatCapabilities::BufferLoad, VK_FORMAT_FEATURE_UNIFORM_TEXEL_BUFFER_BIT)
1107   Вызывает ConvertBufferCap(EPixelFormatCapabilities::BufferStore, VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_BIT)
1108   Вызывает ConvertBufferCap(EPixelFormatCapabilities::BufferAtomics, VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_ATOMIC_BIT)
1112   Если (EnumHasAllFlags(Capabilities, (EPixelFormatCapabilities::BufferLoad | EPixelFormatCapabilities::BufferStore)) && ((VulkanFormat == VK_FORMAT_R16_UINT) || (VulkanFormat == VK_FORMAT_R32_UINT)))
1115     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::IndexBuffer)
1118   Записывает в GVulkanBufferFormat[UEFormat] значение VulkanFormat
1119   Обновляет PixelFormatInfo.Capabilities операцией |= с Capabilities
```

<a id="sym-1597984"></a>

## FVulkanDevice::MapBufferFormatSupport::__anon03c25c770302

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1088 · function

```
FVulkanDevice::MapBufferFormatSupport::__anon03c25c770302(EPixelFormatCapabilities UnrealCap, VkFormatFeatureFlags InFlag)
```

Лямбда AST · строки 1088–1098

```
1087 Захват лямбды — [&Capabilities, &LocalFormatProperties]
1089 Объявляет — const bool HasBufferFeature = VKHasAllFlags(LocalFormatProperties.bufferFeatures, InFlag);
1090 Если (HasBufferFeature)
1092   Вызывает EnumAddFlags(Capabilities, UnrealCap)
1096 Вызывает check(!VKHasAnyFlags(LocalFormatProperties.linearTilingFeatures, InFlag))
1097 Вызывает check(!VKHasAnyFlags(LocalFormatProperties.optimalTilingFeatures, InFlag))
```

<a id="sym-1597985"></a>

## FVulkanDevice::MapImageFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1123 · function

```
void FVulkanDevice::MapImageFormatSupport(FPixelFormatInfo & PixelFormatInfo,const TArrayView<const VkFormat> & PrioritizedFormats,EPixelFormatCapabilities RequiredCapabilities)
```

AST · строки 1123–1219

```
1126 Объявляет — auto SupportsMipMap = [this](VkFormat InFormat) { VkImageFormatProperties ImageFormatProperties; VkResult RetVal = VulkanRHI::vkGetPhysicalDeviceImageFormatProperties(Gpu, InFormat, VK_IMAGE_TYPE_2D, VK_IMAGE_TILING_OPTIMAL, VK_IMAGE_USAGE_SAMPLED_BIT, 0, &ImageFormatProperties); return (RetVal == VK_SUCCESS) && (ImageFormatProperties.maxMipLevels > 1); };
1133 Объявляет — EPixelFormatCapabilities Capabilities = EPixelFormatCapabilities::None;
1134 Объявляет — auto ConvertImageCap = [&Capabilities](const VkFormatProperties& InFormatProperties, EPixelFormatCapabilities UnrealCap, VkFormatFeatureFlags InFlag, bool bOnlyOptimalTiling) { // Do not distinguish between Linear and Optimal for now. bool HasImageFeature = VKHasAllFlags(InFormatProperties.optimalTilingFeatures, InFlag); if (!bOnlyOptimalTiling) { HasImageFeature |= VKHasAllFlags(InFormatProperties.linearTilingFeatures, InFlag); } if (HasImageFeature) { EnumAddFlags(Capabilities, UnrealCap); } // Make sure we aren't looking in the wrong place for a bit check(!VKHasAnyFlags(InFormatProperties.bufferFeatures, InFlag)); };
1153 Цикл — for (int32 FormatIndex = 0; FormatIndex < PrioritizedFormats.Num(); ++FormatIndex)
1155   Записывает в Capabilities значение EPixelFormatCapabilities::None
1157   Объявляет — const VkFormat VulkanFormat = PrioritizedFormats[FormatIndex];
1158   Объявляет — const VkFormatProperties& LocalFormatProperties = GetFormatProperties(VulkanFormat);
1161   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::AnyTexture | EPixelFormatCapabilities::TextureSample | EPixelFormatCapabilities::TextureLoad, VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT, false)
1162   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::DepthStencil, VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT, true)
1163   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::RenderTarget, VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT, true)
1164   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::TextureBlendable, VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BLEND_BIT, true)
1165   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::AllUAVFlags | EPixelFormatCapabilities::TextureStore, VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT, false)
1167   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::TextureAtomics, VK_FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC_BIT, false)
1168   Вызывает ConvertImageCap(LocalFormatProperties, EPixelFormatCapabilities::TextureFilterable, VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT, false)
1170   Если (EnumHasAllFlags(Capabilities, EPixelFormatCapabilities::AnyTexture))
1173     Если (GetPhysicalDeviceFeatures().Core_1_0.shaderImageGatherExtended)
1175       Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureGather)
1178     Если (SupportsMipMap(VulkanFormat))
1180       Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureMipmaps)
1183     Если (OptionalDeviceExtensions.HasEXTImageCompressionControl)
1185       Объявляет — VkImageCompressionPropertiesEXT ImageCompressionProperties{ VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_PROPERTIES_EXT };
1186       Объявляет — VkImageFormatProperties2 ImageFormatProperties{ VK_STRUCTURE_TYPE_IMAGE_FORMAT_PROPERTIES_2 };
1187       Записывает в ImageFormatProperties.pNext значение &ImageCompressionProperties
1188       Объявляет — VkImageCompressionControlEXT CompressionControl{ VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT };
1189       Записывает в CompressionControl.flags значение VK_IMAGE_COMPRESSION_FIXED_RATE_DEFAULT_EXT
1191       Объявляет — VkPhysicalDeviceImageFormatInfo2 ImageFormatInfo{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_FORMAT_INFO_2 };
1192       Записывает в ImageFormatInfo.pNext значение &CompressionControl
1193       Записывает в ImageFormatInfo.format значение VulkanFormat
1194       Записывает в ImageFormatInfo.type значение VK_IMAGE_TYPE_2D
1195       Записывает в ImageFormatInfo.tiling значение VK_IMAGE_TILING_OPTIMAL
1196       Записывает в ImageFormatInfo.usage значение VK_IMAGE_USAGE_SAMPLED_BIT
1198       Если (VulkanRHI::vkGetPhysicalDeviceImageFormatProperties2(Gpu, &ImageFormatInfo, &ImageFormatProperties) == VK_SUCCESS && (ImageCompressionProperties.imageCompressionFlags & VK_IMAGE_COMPRESSION_FIXED_RATE_EXPLICIT_EXT) != 0)
1201         Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::LossyCompressible)
1202       Операция — ;
1206   Если (EnumHasAllFlags(Capabilities, RequiredCapabilities))
1208     Записывает в PixelFormatInfo.PlatformFormat значение VulkanFormat
1209     Обновляет PixelFormatInfo.Capabilities операцией |= с Capabilities
1211     Если (FormatIndex > 0)
1213       Вызывает UE_LOGF(LogVulkanRHI, Display, "MapImageFormatSupport: %ls is not supported with VkFormat %d, falling back to VkFormat %d", PixelFormatInfo.Name, (int32)PrioritizedFormats[0], (int32)PrioritizedFormats[FormatIndex])
1216     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1597986"></a>

## FVulkanDevice::MapImageFormatSupport::__anon03c25c770402

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1127 · function

```
FVulkanDevice::MapImageFormatSupport::__anon03c25c770402(VkFormat InFormat)
```

Лямбда AST · строки 1127–1131

```
1126 Захват лямбды — [this]
1128 Объявляет — VkImageFormatProperties ImageFormatProperties;
1129 Объявляет — VkResult RetVal = VulkanRHI::vkGetPhysicalDeviceImageFormatProperties(Gpu, InFormat, VK_IMAGE_TYPE_2D, VK_IMAGE_TILING_OPTIMAL, VK_IMAGE_USAGE_SAMPLED_BIT, 0, &ImageFormatProperties);
1130 Возвращает (RetVal == VK_SUCCESS) && (ImageFormatProperties.maxMipLevels > 1)
```

<a id="sym-1597987"></a>

## FVulkanDevice::MapImageFormatSupport::__anon03c25c770502

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1135 · function

```
FVulkanDevice::MapImageFormatSupport::__anon03c25c770502(const VkFormatProperties& InFormatProperties, EPixelFormatCapabilities UnrealCap, VkFormatFeatureFlags InFlag, bool bOnlyOptimalTiling)
```

Лямбда AST · строки 1135–1150

```
1134 Захват лямбды — [&Capabilities]
1137 Объявляет — bool HasImageFeature = VKHasAllFlags(InFormatProperties.optimalTilingFeatures, InFlag);
1138 Если (!bOnlyOptimalTiling)
1140   Обновляет HasImageFeature операцией |= с VKHasAllFlags(InFormatProperties.linearTilingFeatures, InFlag)
1143 Если (HasImageFeature)
1145   Вызывает EnumAddFlags(Capabilities, UnrealCap)
1149 Вызывает check(!VKHasAnyFlags(InFormatProperties.bufferFeatures, InFlag))
```

<a id="sym-1597988"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1226 · function

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> InPrioritizedFormats,const VkComponentMapping & ComponentMapping,EPixelFormatCapabilities RequiredCapabilities,int32 BlockBytes)
```

AST · строки 1226–1252

```
1228 Объявляет — TArrayView<const VkFormat> PrioritizedFormats = MakeArrayView(InPrioritizedFormats);
1229 Объявляет — FPixelFormatInfo& PixelFormatInfo = GPixelFormats[UEFormat];
1231 Вызывает check(PrioritizedFormats.Num() > 0)
1232 Вызывает check(!PixelFormatInfo.Supported)
1233 Вызывает check(PixelFormatInfo.Capabilities == EPixelFormatCapabilities::None)
1235 Вызывает MapBufferFormatSupport(PixelFormatInfo, UEFormat, PrioritizedFormats[0])
1236 Вызывает MapImageFormatSupport(PixelFormatInfo, PrioritizedFormats, RequiredCapabilities)
1239 Записывает в PixelFormatInfo.Supported значение EnumHasAllFlags(PixelFormatInfo.Capabilities, RequiredCapabilities) || EnumHasAnyFlags(PixelFormatInfo.Capabilities, EPixelFormatCapabilities::Buffer)
1240 Если (PixelFormatInfo.Supported)
1242   Записывает в PixelFormatComponentMapping[UEFormat] значение ComponentMapping
1243   Если (BlockBytes > 0)
1245     Записывает в PixelFormatInfo.BlockBytes значение BlockBytes
1248 Иначе
1250   Вызывает UE_LOGF(LogVulkanRHI, Error, "MapFormatSupport: %ls is not supported with VkFormat %d", PixelFormatInfo.Name, (int32)PrioritizedFormats[0])
```

<a id="sym-1597989"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1254 · function

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping)
```

Передаёт управление MapFormatSupport с аргументами UEFormat, PrioritizedFormats, ComponentMapping, kDefaultTextureCapabilities, kDefaultBlockBytes. Сам вызов записан как отдельная инструкция.

AST · строки 1254–1257

```
1256 Вызывает MapFormatSupport(UEFormat, PrioritizedFormats, ComponentMapping, kDefaultTextureCapabilities, kDefaultBlockBytes)
```

<a id="sym-1597990"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1258 · function

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping,int32 BlockBytes)
```

Передаёт управление MapFormatSupport с аргументами UEFormat, PrioritizedFormats, ComponentMapping, kDefaultTextureCapabilities, BlockBytes. Сам вызов записан как отдельная инструкция.

AST · строки 1258–1261

```
1260 Вызывает MapFormatSupport(UEFormat, PrioritizedFormats, ComponentMapping, kDefaultTextureCapabilities, BlockBytes)
```

<a id="sym-1597991"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1262 · function

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping,EPixelFormatCapabilities RequiredCapabilities)
```

Передаёт управление MapFormatSupport с аргументами UEFormat, PrioritizedFormats, ComponentMapping, RequiredCapabilities, kDefaultBlockBytes. Сам вызов записан как отдельная инструкция.

AST · строки 1262–1265

```
1264 Вызывает MapFormatSupport(UEFormat, PrioritizedFormats, ComponentMapping, RequiredCapabilities, kDefaultBlockBytes)
```

<a id="sym-1597992"></a>

## FVulkanDevice::SupportsBindless

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1267 · function

```
bool FVulkanDevice::SupportsBindless() const
```

AST · строки 1267–1271

```
1269 Вызывает checkSlow(BindlessDescriptorManager != nullptr)
1270 Возвращает BindlessDescriptorManager->IsSupported()
```

<a id="sym-1597993"></a>

## FVulkanDevice::ChooseVariableRateShadingMethod

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1273 · function

```
void FVulkanDevice::ChooseVariableRateShadingMethod()
```

AST · строки 1273–1359

```
1275 Объявляет — auto IsFragmentShadingRateAvailable = [](VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures) { return FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE; };
1280 Объявляет — auto IsFragmentDensityMapAvailable = [](FOptionalVulkanDeviceExtensions& ExtensionFlags) { return ExtensionFlags.HasEXTFragmentDensityMap == 1; };
1285 Объявляет — auto TurnOffFragmentShadingRate = [](VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures) { FragmentShadingRateFeatures.primitiveFragmentShadingRate = VK_FALSE; FragmentShadingRateFeatures.attachmentFragmentShadingRate = VK_FALSE; FragmentShadingRateFeatures.pipelineFragmentShadingRate = VK_FALSE; GRHISupportsPipelineVariableRateShading = false; GRHISupportsLargerVariableRateShadingSizes = false; };
1294 Объявляет — auto TurnOffFragmentDensityMap = [](FOptionalVulkanDeviceExtensions& ExtensionFlags, VkPhysicalDeviceFragmentDensityMapFeaturesEXT& FragmentDensityMapFeatures, VkPhysicalDeviceFragmentDensityMap2FeaturesEXT& FragmentDensityMap2Features) { ExtensionFlags.HasEXTFragmentDensityMap = 0; FragmentDensityMapFeatures.fragmentDensityMap = VK_FALSE; FragmentDensityMapFeatures.fragmentDensityMapDynamic = VK_FALSE; FragmentDensityMapFeatures.fragmentDensityMapNonSubsampledImages = VK_FALSE; ExtensionFlags.HasEXTFragmentDensityMap2 = 0; FragmentDensityMap2Features.fragmentDensityMapDeferred = VK_FALSE; };
1304 Объявляет — int32 VRSFormatPreference = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Vulkan.VRSFormat"))->GetValueOnAnyThread();
1305 Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan Variable Rate Shading choice: %d.", VRSFormatPreference)
1307 Объявляет — const bool bFSRAvailable = IsFragmentShadingRateAvailable(OptionalDeviceExtensionProperties.FragmentShadingRateFeatures);
1308 Объявляет — const bool bFDMAvailable = IsFragmentDensityMapAvailable(OptionalDeviceExtensions);
1311 Объявляет — const bool bPreferFSR = (VRSFormatPreference <= (uint8)EVulkanVariableRateShadingPreference::RequireFSR);
1314 Объявляет — const bool bAllowFallback = (VRSFormatPreference == (uint8)EVulkanVariableRateShadingPreference::PreferFSR || VRSFormatPreference == (uint8)EVulkanVariableRateShadingPreference::PreferFDM);
1317 Объявляет — const bool bErrorIfUnavailable = !bAllowFallback && (VRSFormatPreference == (uint8)EVulkanVariableRateShadingPreference::RequireFSR || VRSFormatPreference == (uint8)EVulkanVariableRateShadingPreference::RequireFDM);
1319 Объявляет — const bool bPreferredAvailable = bPreferFSR ? bFSRAvailable : bFDMAvailable;
1320 Объявляет — const bool bFallbackAvailable = bAllowFallback && (bPreferFSR ? bFDMAvailable : bFSRAvailable);
1322 Если (bPreferredAvailable)
1324   Вызывает UE_LOGF(LogVulkanRHI, Display, "Fragment %ls was %ls and is available.", bPreferFSR ? TEXT("Shading Rate") : TEXT("Density Map"), bAllowFallback ? TEXT("requested") : TEXT("required"))
1327   Если (bPreferFSR)
1329     Вызывает TurnOffFragmentDensityMap(OptionalDeviceExtensions, OptionalDeviceExtensionProperties.FragmentDensityMapFeatures, OptionalDeviceExtensionProperties.FragmentDensityMap2Features)
1331   Иначе
1333     Вызывает TurnOffFragmentShadingRate(OptionalDeviceExtensionProperties.FragmentShadingRateFeatures)
1336 Иначе
1338   Если (bErrorIfUnavailable)
1340     Вызывает UE_LOGF(LogVulkanRHI, Error, "Fragment %ls was required but is not available.", bPreferFSR ? TEXT("Shading Rate") : TEXT("Density Map"))
1342   Иначе
1344     Вызывает UE_LOGF(LogVulkanRHI, Display, "Fragment %ls was %ls but is not available.", bPreferFSR ? TEXT("Shading Rate") : TEXT("Density Map"), bAllowFallback ? TEXT("requested") : TEXT("required"))
1347   Если (bAllowFallback)
1349     Если (bFallbackAvailable)
1351       Вызывает UE_LOGF(LogVulkanRHI, Display, "Falling back to Fragment %ls.", bPreferFSR ? TEXT("Density Map") : TEXT("Shading Rate"))
1353     Иначе
1355       Вызывает UE_LOGF(LogVulkanRHI, Display, "Fragment %ls is not available as a fallback.", bPreferFSR ? TEXT("Density Map") : TEXT("Shading Rate"))
```

<a id="sym-1597994"></a>

## FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770602

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1276 · function

```
FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770602(VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures)
```

Лямбда AST · строки 1276–1278

```
1275 Захват лямбды — []
1277 Возвращает FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE
```

<a id="sym-1597995"></a>

## FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770702

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1281 · function

```
FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770702(FOptionalVulkanDeviceExtensions& ExtensionFlags)
```

Лямбда AST · строки 1281–1283

```
1280 Захват лямбды — []
1282 Возвращает ExtensionFlags.HasEXTFragmentDensityMap == 1
```

<a id="sym-1597996"></a>

## FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770802

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1286 · function

```
FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770802(VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures)
```

Лямбда AST · строки 1286–1292

```
1285 Захват лямбды — []
1287 Записывает в FragmentShadingRateFeatures.primitiveFragmentShadingRate значение VK_FALSE
1288 Записывает в FragmentShadingRateFeatures.attachmentFragmentShadingRate значение VK_FALSE
1289 Записывает в FragmentShadingRateFeatures.pipelineFragmentShadingRate значение VK_FALSE
1290 Записывает в GRHISupportsPipelineVariableRateShading значение false
1291 Записывает в GRHISupportsLargerVariableRateShadingSizes значение false
```

<a id="sym-1597997"></a>

## FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770902

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1295 · function

```
FVulkanDevice::ChooseVariableRateShadingMethod::__anon03c25c770902(FOptionalVulkanDeviceExtensions& ExtensionFlags, VkPhysicalDeviceFragmentDensityMapFeaturesEXT& FragmentDensityMapFeatures, VkPhysicalDeviceFragmentDensityMap2FeaturesEXT& FragmentDensityMap2Features)
```

Лямбда AST · строки 1295–1302

```
1294 Захват лямбды — []
1296 Записывает в ExtensionFlags.HasEXTFragmentDensityMap значение 0
1297 Записывает в FragmentDensityMapFeatures.fragmentDensityMap значение VK_FALSE
1298 Записывает в FragmentDensityMapFeatures.fragmentDensityMapDynamic значение VK_FALSE
1299 Записывает в FragmentDensityMapFeatures.fragmentDensityMapNonSubsampledImages значение VK_FALSE
1300 Записывает в ExtensionFlags.HasEXTFragmentDensityMap2 значение 0
1301 Записывает в FragmentDensityMap2Features.fragmentDensityMapDeferred значение VK_FALSE
```

<a id="sym-1597998"></a>

## FVulkanDevice::InitGPU

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1361 · function

```
void FVulkanDevice::InitGPU()
```

AST · строки 1361–1515

```
1363 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanMisc)
1365 Объявляет — uint32 QueueCount = 0;
1366 Вызывает VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties(Gpu, &QueueCount, nullptr)
1367 Вызывает check(QueueCount >= 1)
1369 Вызывает QueueFamilyProps.AddUninitialized(QueueCount)
1370 Вызывает VulkanRHI::vkGetPhysicalDeviceQueueFamilyProperties(Gpu, &QueueCount, QueueFamilyProps.GetData())
1373 Вызывает PhysicalDeviceFeatures.Query(Gpu, RHI->GetApiVersion())
1376 Объявляет — FVulkanDeviceExtensionArray UEExtensions = FVulkanDeviceExtension::GetUESupportedDeviceExtensions(this, RHI->GetApiVersion());
1377 Объявляет — TArray<const ANSICHAR*> DeviceLayers = SetupDeviceLayers(UEExtensions);
1381 Объявляет — VkPhysicalDeviceFeatures2 PhysicalDeviceFeatures2;
1382 Вызывает ZeroVulkanStruct(PhysicalDeviceFeatures2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2)
1384 Перебор — for (TUniquePtr<FVulkanDeviceExtension>& UEExtension : UEExtensions)
1386   Если (UEExtension->InUse())
1388     Вызывает UEExtension->PrePhysicalDeviceFeatures(PhysicalDeviceFeatures2)
1392 Вызывает VulkanRHI::vkGetPhysicalDeviceFeatures2(Gpu, &PhysicalDeviceFeatures2)
1394 Перебор — for (TUniquePtr<FVulkanDeviceExtension>& UEExtension : UEExtensions)
1396   Если (UEExtension->InUse())
1398     Вызывает UEExtension->PostPhysicalDeviceFeatures(OptionalDeviceExtensions)
1405 Объявляет — VkPhysicalDeviceProperties2 PhysicalDeviceProperties2;
1406 Вызывает ZeroVulkanStruct(PhysicalDeviceProperties2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2)
1407 Записывает в PhysicalDeviceProperties2.pNext значение &GpuIdProps
1408 Вызывает ZeroVulkanStruct(GpuIdProps, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES)
1410 Перебор — for (TUniquePtr<FVulkanDeviceExtension>& UEExtension : UEExtensions)
1412   Если (UEExtension->InUse())
1414     Вызывает UEExtension->PrePhysicalDeviceProperties(PhysicalDeviceProperties2)
1418 Вызывает VulkanRHI::vkGetPhysicalDeviceProperties2(Gpu, &PhysicalDeviceProperties2)
1420 Перебор — for (TUniquePtr<FVulkanDeviceExtension>& UEExtension : UEExtensions)
1422   Если (UEExtension->InUse())
1424     Вызывает UEExtension->PostPhysicalDeviceProperties(OptionalDeviceExtensions)
1429 Вызывает ChooseVariableRateShadingMethod()
1431 Вызывает UE_LOGF(LogVulkanRHI, Display, "Device properties: Geometry %d BufferAtomic64 %lld ImageAtomic64 %lld", PhysicalDeviceFeatures.Core_1_0.geometryShader, OptionalDeviceExtensions.HasKHRShaderAtomicInt64, OptionalDeviceExtensions.HasImageAtomicInt64)
1434 Вызывает CreateDevice(DeviceLayers, UEExtensions)
1436 Вызывает FVulkanPlatform::InitDevice(this)
1438 Вызывает SetupFormats()
1440 Вызывает DeviceMemoryManager.Init(this)
1442 Вызывает MemoryManager.Init()
1444 Вызывает StagingManager.Init(this)
1448 Объявляет — uint32 BlockAlignment = FMath::Max<uint32>(GetLimits().minUniformBufferOffsetAlignment, 16u);
1449 Объявляет — VkBufferUsageFlags BufferUsageFlags = (GetOptionalExtensions().HasBufferDeviceAddress ? VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT : 0) | VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT;
1453 Если (GetOptionalExtensions().HasRayTracingPipeline)
1455   Обновляет BufferUsageFlags операцией |= с VK_BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR
1456   Записывает в BlockAlignment значение FMath::Max<uint32>(GetOptionalExtensionProperties().RayTracingPipelineProps.shaderGroupBaseAlignment, BlockAlignment)
1459 Объявляет — const int32 VulkanTempBlockSize = GCVarVulkanTempBlockSizeKB.GetValueOnAnyThread() * 1024;
1460 Записывает в TempBlockAllocator значение new VulkanRHI::FTempBlockAllocator(*this, VulkanTempBlockSize, BlockAlignment, BufferUsageFlags)
1463 Записывает в RenderPassManager значение new FVulkanRenderPassManager(*this)
1465 Если (UseVulkanDescriptorCache())
1467   Записывает в DescriptorSetCache значение new FVulkanDescriptorSetCache(this)
1470 Записывает в DescriptorPoolsManager значение new FVulkanDescriptorPoolsManager()
1471 Вызывает DescriptorPoolsManager->Init(this)
1473 Записывает в BindlessDescriptorManager значение new FVulkanBindlessDescriptorManager(*this)
1474 Вызывает BindlessDescriptorManager->Init()
1476 Записывает в ShaderObjectManager значение new FVulkanShaderObjectManager(*this)
1478 Вызывает InitGlobalSamplers()
1480 Если (UE::RHI::UseGPUCrashBreadcrumbs())
1482   Вызывает ForEachQueue([](FVulkanQueue& Queue) { Queue.InitDiagnosticBuffer(); })
1488 Записывает в PipelineStateCache значение new FVulkanPipelineStateCacheManager(this)
1490 Объявляет — TArray<FString> CacheFilenames = FVulkanPlatform::GetPSOCacheFilenames();
1493 Вызывает CacheFilenames.Add(VulkanRHI::GetPipelineCacheFilename())
1495 Записывает в ImmediateContext значение new FVulkanCommandListContext(*this, ERHIPipeline::Graphics, true)
1497 Ветка препроцессора — #if VULKAN_SUPPORTS_VALIDATION_CACHE
1498   Если (OptionalDeviceExtensions.HasEXTValidationCache)
1500     Вызывает LoadValidationCache(Device, ValidationCache)
1504 Вызывает FVulkanChunkedPipelineCacheManager::Init()
1506 Вызывает PipelineStateCache->InitAndLoad(CacheFilenames)
1508 Если (RHISupportsRayTracing(GMaxRHIShaderPlatform) && GetOptionalExtensions().HasRaytracingExtensions())
1510   Вызывает check(RayTracingCompactionRequestHandler == nullptr)
1511   Записывает в RayTracingCompactionRequestHandler значение new FVulkanRayTracingCompactionRequestHandler(*this)
1514 Вызывает FVulkanPlatform::PostInitGPU(*this)
```

<a id="sym-1597999"></a>

## FVulkanDevice::InitGPU::__anon03c25c770a02

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1483 · function

```
FVulkanDevice::InitGPU::__anon03c25c770a02(FVulkanQueue& Queue)
```

Лямбда AST · строки 1483–1485

```
1482 Захват лямбды — []
1484 Вызывает Queue.InitDiagnosticBuffer()
```

<a id="sym-1598000"></a>

## FVulkanDevice::PrepareForDestroy

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1517 · function

```
void FVulkanDevice::PrepareForDestroy()
```

Передаёт управление WaitUntilIdle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает WaitUntilIdle()
```

