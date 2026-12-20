# Записи 1598001–1599000

[По модулям](README.md) · [Предыдущий том](symbols-1598.md) · [Следующий том](symbols-1600.md)

<a id="sym-1598001"></a>

## FVulkanDevice::Destroy

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1522 · function

```
void FVulkanDevice::Destroy()
```

AST · строки 1522–1609

```
1524 Ветка препроцессора — #if VULKAN_SUPPORTS_VALIDATION_CACHE
1525   Если (ValidationCache != VK_NULL_HANDLE)
1527     Объявляет — PFN_vkDestroyValidationCacheEXT vkDestroyValidationCache = (PFN_vkDestroyValidationCacheEXT)(void*)VulkanRHI::vkGetDeviceProcAddr(Device, "vkDestroyValidationCacheEXT");
1528     Если (vkDestroyValidationCache)
1530       Вызывает vkDestroyValidationCache(Device, ValidationCache, VULKAN_CPU_ALLOCATOR)
1531       Записывает в ValidationCache значение VK_NULL_HANDLE
1537 Вызывает ImmediateContext->ReleasePendingState()
1539 Если (TransientHeapCache)
1541   Операция — delete TransientHeapCache
1542   Записывает в TransientHeapCache значение nullptr
1546 Вызывает FRHICommandListExecutor::GetImmediateCommandList().ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1548 Операция — delete DescriptorSetCache
1549 Записывает в DescriptorSetCache значение nullptr
1551 Операция — delete DescriptorPoolsManager
1552 Записывает в DescriptorPoolsManager значение nullptr
1554 Операция — delete ImmediateContext
1555 Записывает в ImmediateContext значение nullptr
1557 Операция — delete RenderPassManager
1558 Записывает в RenderPassManager значение nullptr
1560 Перебор — for (TArray<FVulkanQueryPool*>& PoolArray : FreeQueryPools)
1562   Перебор — for (FVulkanQueryPool* Pool : PoolArray)
1564     Операция — delete Pool
1566   Вызывает PoolArray.Empty()
1569 Операция — delete PipelineStateCache
1570 Записывает в PipelineStateCache значение nullptr
1571 Вызывает StagingManager.Deinit()
1573 Вызывает DeferredDeletionQueue.Clear()
1575 Если (ShaderObjectManager)
1577   Операция — delete ShaderObjectManager
1578   Записывает в ShaderObjectManager значение nullptr
1581 Вызывает BindlessDescriptorManager->Deinit()
1582 Операция — delete BindlessDescriptorManager
1583 Записывает в BindlessDescriptorManager значение nullptr
1585 Вызывает FVulkanUploadContext::DestroyPool()
1587 Перебор — for (VkEvent Event : BarrierEvents)
1589   Вызывает VulkanRHI::vkDestroyEvent(Device, Event, VULKAN_CPU_ALLOCATOR)
1591 Вызывает BarrierEvents.Empty()
1593 Операция — delete TempBlockAllocator
1594 Записывает в TempBlockAllocator значение nullptr
1596 Цикл — for (int32 QueueIndex = 0; QueueIndex < (int32)EVulkanQueueType::Count; ++QueueIndex)
1598   Операция — delete Queues[QueueIndex]
1599   Записывает в Queues[QueueIndex] значение nullptr
1602 Вызывает MemoryManager.Deinit()
1603 Вызывает FenceManager.Deinit()
1604 Вызывает DeviceMemoryManager.Deinit()
1605 Вызывает FVulkanChunkedPipelineCacheManager::Shutdown()
1607 Вызывает VulkanRHI::vkDestroyDevice(Device, VULKAN_CPU_ALLOCATOR)
1608 Записывает в Device значение VK_NULL_HANDLE
```

<a id="sym-1598002"></a>

## FVulkanDevice::WaitUntilIdle

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1611 · function

```
void FVulkanDevice::WaitUntilIdle()
```

AST · строки 1611–1616

```
1613 Вызывает RHI->RHIBlockUntilGPUIdle()
1615 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkDeviceWaitIdle(Device))
```

<a id="sym-1598003"></a>

## FVulkanDevice::GetFormatComponentMapping

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1618 · function

```
const VkComponentMapping & FVulkanDevice::GetFormatComponentMapping(EPixelFormat UEFormat) const
```

Границы Ctags · строки 1618–1622

```
1620 Вызывает check(GPixelFormats[UEFormat].Supported)
1621 Возвращает PixelFormatComponentMapping[UEFormat]
```

<a id="sym-1598004"></a>

## FVulkanDevice::NotifyDeletedImage

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1624 · function

```
void FVulkanDevice::NotifyDeletedImage(VkImage Image,bool bRenderTarget)
```

AST · строки 1624–1633

```
1626 Если (bRenderTarget)
1629   Вызывает GetImmediateContext().NotifyDeletedRenderTarget(Image)
1631   Вызывает GetRenderPassManager().NotifyDeletedRenderTarget(Image)
```

<a id="sym-1598005"></a>

## FVulkanDevice::NotifyDeletedGfxPipeline

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1635 · function

```
void FVulkanDevice::NotifyDeletedGfxPipeline(class FVulkanGraphicsPipelineState * Pipeline)
```

AST · строки 1635–1642

```
1638 Если (ImmediateContext && ImmediateContext->PendingGfxState)
1640   Вызывает ImmediateContext->PendingGfxState->NotifyDeletedPipeline(Pipeline)
```

<a id="sym-1598006"></a>

## FVulkanDevice::NotifyDeletedComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1644 · function

```
void FVulkanDevice::NotifyDeletedComputePipeline(class FVulkanComputePipeline * Pipeline)
```

AST · строки 1644–1656

```
1647 Если (ImmediateContext && ImmediateContext->PendingComputeState)
1649   Вызывает ImmediateContext->PendingComputeState->NotifyDeletedPipeline(Pipeline)
1652 Если (PipelineStateCache)
1654   Вызывает PipelineStateCache->NotifyDeletedComputePipeline(Pipeline)
```

<a id="sym-1598007"></a>

## FVulkanDevice::VulkanSetObjectName

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1658 · function

```
void FVulkanDevice::VulkanSetObjectName(VkObjectType Type,uint64_t Handle,const TCHAR * Name)
```

AST · строки 1658–1672

```
1660 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
1661   Если (DebugMarkers.SetDebugName)
1663     Объявляет — FTCHARToUTF8 Converter(Name);
1664     Объявляет — VkDebugUtilsObjectNameInfoEXT Info;
1665     Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT)
1666     Записывает в Info.objectType значение Type
1667     Записывает в Info.objectHandle значение Handle
1668     Записывает в Info.pObjectName значение Converter.Get()
1669     Вызывает DebugMarkers.SetDebugName(Device, &Info)
```

<a id="sym-1598008"></a>

## FVulkanDevice::GetOrCreateTransientHeapCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1674 · function

```
FVulkanTransientHeapCache & FVulkanDevice::GetOrCreateTransientHeapCache()
```

Границы Ctags · строки 1674–1681

```
1676 Если (!TransientHeapCache)
1678   Записывает в TransientHeapCache значение FVulkanTransientHeapCache::Create(*this)
1680 Возвращает *TransientHeapCache
```

<a id="sym-1598009"></a>

## FVulkanDevice::GetCalibrationTimestamp

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1683 · function

```
void FVulkanDevice::GetCalibrationTimestamp(FVulkanTiming & InOutTiming)
```

AST · строки 1683–1733

```
1686 Записывает в InOutTiming.GPUFrequency значение (uint64)((1000.0 * 1000.0 * 1000.0) / (double)GetDeviceProperties().limits.timestampPeriod)
1687 Записывает в InOutTiming.CPUFrequency значение uint64(1.0 / FPlatformTime::GetSecondsPerCycle64())
1689 Если (GetOptionalExtensions().HasEXTCalibratedTimestamps)
1691   Объявляет — uint64_t Timestamps[2] = { 0, 0 };
1692   Объявляет — uint64_t MaxDeviations[2] = { 0, 0 };
1693   Объявляет — VkCalibratedTimestampInfoKHR CalibratedTimestampInfo[2];
1694   Вызывает ZeroVulkanStruct(CalibratedTimestampInfo[0], VK_STRUCTURE_TYPE_CALIBRATED_TIMESTAMP_INFO_KHR)
1695   Вызывает ZeroVulkanStruct(CalibratedTimestampInfo[1], VK_STRUCTURE_TYPE_CALIBRATED_TIMESTAMP_INFO_KHR)
1696   Записывает в CalibratedTimestampInfo[0].timeDomain значение VK_TIME_DOMAIN_DEVICE_KHR
1697   Записывает в CalibratedTimestampInfo[1].timeDomain значение FVulkanPlatform::GetTimeDomain()
1699   Объявляет — const bool bHasHostTimeDomain = (CalibratedTimestampInfo[1].timeDomain != VK_TIME_DOMAIN_DEVICE_KHR);
1700   Объявляет — const uint32 TimestampCount = bHasHostTimeDomain ? 2 : 1;
1702   Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkGetCalibratedTimestampsEXT(GetHandle(), TimestampCount, CalibratedTimestampInfo, Timestamps, MaxDeviations))
1704   Записывает в InOutTiming.GPUTimestamp значение Timestamps[0]
1705   Выбор ветви — switch (CalibratedTimestampInfo[1].timeDomain)
1707     Ветка VK_TIME_DOMAIN_CLOCK_MONOTONIC_KHR
1709     Ветка препроцессора — #if PLATFORM_ANDROID
1710       Записывает в InOutTiming.CPUTimestamp значение Timestamps[1] / 1000ULL
1711       Ветка препроцессора — #else
1712         Записывает в InOutTiming.CPUTimestamp значение Timestamps[1] / 100ULL
1714     Выходит из ближайшего цикла или switch — break;
1716     Ветка VK_TIME_DOMAIN_QUERY_PERFORMANCE_COUNTER_KHR
1717       Записывает в InOutTiming.CPUTimestamp значение Timestamps[1]
1718       Выходит из ближайшего цикла или switch — break;
1720     Ветка default
1721       Записывает в InOutTiming.CPUTimestamp значение FPlatformTime::Cycles64()
1722       Выходит из ближайшего цикла или switch — break;
1726   Вызывает checkf(InOutTiming.CPUTimestamp <= FPlatformTime::Cycles64(), TEXT("New calibration timestamp (%llu) ahead of current time (%llu)."), InOutTiming.CPUTimestamp, FPlatformTime::Cycles64())
1728 Иначе
1730   Записывает в InOutTiming.GPUTimestamp значение 0
1731   Записывает в InOutTiming.CPUTimestamp значение FPlatformTime::Cycles64()
```

<a id="sym-1598010"></a>

## FVulkanDevice::ForEachQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1735 · function

```
void FVulkanDevice::ForEachQueue(TFunctionRef<void (FVulkanQueue &)> Callback)
```

AST · строки 1735–1744

```
1737 Цикл — for (int32 QueueIndex = 0; QueueIndex < Queues.Num(); ++QueueIndex)
1739   Если (Queues[QueueIndex])
1741     Вызывает Callback(*Queues[QueueIndex])
```

<a id="sym-1598011"></a>

## FVulkanDevice::InitGlobalSamplers

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1746 · function

```
void FVulkanDevice::InitGlobalSamplers()
```

AST · строки 1746–1772

```
1748 Вызывает checkf(SamplerMap.Num() == 0, TEXT("Global Samplers should be the first samplers created."))
1750 Записывает в GlobalSamplers[(uint32)FVulkanShaderHeader::EGlobalSamplerType::PointClampedSampler] значение ResourceCast(RHICreateSamplerState(FSamplerStateInitializerRHI(SF_Point, AM_Clamp, AM_Clamp, AM_Clamp)).GetReference())
1753 Записывает в GlobalSamplers[(uint32)FVulkanShaderHeader::EGlobalSamplerType::PointWrappedSampler] значение ResourceCast(RHICreateSamplerState(FSamplerStateInitializerRHI(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap)).GetReference())
1756 Записывает в GlobalSamplers[(uint32)FVulkanShaderHeader::EGlobalSamplerType::BilinearClampedSampler] значение ResourceCast(RHICreateSamplerState(FSamplerStateInitializerRHI(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp)).GetReference())
1759 Записывает в GlobalSamplers[(uint32)FVulkanShaderHeader::EGlobalSamplerType::BilinearWrappedSampler] значение ResourceCast(RHICreateSamplerState(FSamplerStateInitializerRHI(SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap)).GetReference())
1762 Записывает в GlobalSamplers[(uint32)FVulkanShaderHeader::EGlobalSamplerType::TrilinearClampedSampler] значение ResourceCast(RHICreateSamplerState(FSamplerStateInitializerRHI(SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp)).GetReference())
1765 Записывает в GlobalSamplers[(uint32)FVulkanShaderHeader::EGlobalSamplerType::TrilinearWrappedSampler] значение ResourceCast(RHICreateSamplerState(FSamplerStateInitializerRHI(SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap)).GetReference())
1768 Операция — static_assert((uint32)FVulkanShaderHeader::EGlobalSamplerType::Count == 6, "Need to add new global sampler decl!");
1771 Вызывает check(!GlobalSamplers[0]->GetBindlessHandle().IsValid() || GlobalSamplers[0]->GetBindlessHandle().GetIndex() == 0)
```

<a id="sym-1598012"></a>

## FVulkanDevice::CreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1774 · function

```
VkBuffer FVulkanDevice::CreateBuffer(VkDeviceSize BufferSize,VkBufferUsageFlags BufferUsageFlags,VkBufferCreateFlags BufferCreateFlags) const
```

AST · строки 1774–1797

```
1776 Объявляет — VkBufferCreateInfo BufferCreateInfo = { .sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, .pNext = nullptr, .flags = BufferCreateFlags, .size = BufferSize, .usage = BufferUsageFlags, .sharingMode = VK_SHARING_MODE_EXCLUSIVE, .queueFamilyIndexCount = 0, .pQueueFamilyIndices = nullptr };
1789 Если (GetOptionalExtensions().HasBufferDeviceAddress)
1791   Обновляет BufferCreateInfo.usage операцией |= с VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT
1794 Объявляет — VkBuffer BufferHandle = VK_NULL_HANDLE;
1795 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateBuffer(Device, &BufferCreateInfo, VULKAN_CPU_ALLOCATOR, &BufferHandle))
1796 Возвращает BufferHandle
```

<a id="sym-1598013"></a>

## FVulkanDevice::GetBarrierEvent

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1799 · function

```
VkEvent FVulkanDevice::GetBarrierEvent()
```

AST · строки 1799–1825

```
1801 Вызывает check(SupportsParallelRendering())
1803 Объявляет — VkEvent Handle = VK_NULL_HANDLE;
1807 Объявляет — FScopeLock Lock(&BarrierEventLock);
1808 Если (BarrierEvents.Num())
1810   Записывает в Handle значение BarrierEvents.Pop(EAllowShrinking::No)
1815 Если (!Handle)
1817   Объявляет — VkEventCreateInfo Info;
1818   Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_EVENT_CREATE_INFO)
1819   Записывает в Info.flags значение VK_EVENT_CREATE_DEVICE_ONLY_BIT
1820   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateEvent(Device, &Info, VULKAN_CPU_ALLOCATOR, &Handle))
1821   Вызывает INC_DWORD_STAT(STAT_VulkanNumPooledBarrierEvents)
1824 Возвращает Handle
```

<a id="sym-1598014"></a>

## FVulkanDevice::ReleaseBarrierEvent

Source/Runtime/VulkanRHI/Private/VulkanDevice.cpp, строка 1827 · function

```
void FVulkanDevice::ReleaseBarrierEvent(VkEvent Handle)
```

AST · строки 1827–1831

```
1829 Объявляет — FScopeLock Lock(&BarrierEventLock);
1830 Вызывает BarrierEvents.Add(Handle)
```

<a id="sym-1598015"></a>

## FOptionalVulkanDeviceExtensions::FOptionalVulkanDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 125 · function

```
FOptionalVulkanDeviceExtensions::FOptionalVulkanDeviceExtensions()
```

AST · строки 125–129

```
127 Операция — static_assert(sizeof(Packed) == sizeof(FOptionalVulkanDeviceExtensions), "More bits needed for Packed!");
128 Вызывает FMemory::Memzero(Packed)
```

<a id="sym-1598016"></a>

## FOptionalVulkanDeviceExtensions::HasGPUCrashDumpExtensions

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 131 · function

```
bool FOptionalVulkanDeviceExtensions::HasGPUCrashDumpExtensions() const
```

AST · строки 131–134

```
133 Возвращает HasAMDBufferMarker || HasNVDiagnosticCheckpoints
```

<a id="sym-1598017"></a>

## FOptionalVulkanDeviceExtensions::HasRaytracingExtensions

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 136 · function

```
bool FOptionalVulkanDeviceExtensions::HasRaytracingExtensions() const
```

AST · строки 136–146

```
138 Возвращает HasAccelerationStructure && ((HasRayTracingPipeline && HasKHRPipelineLibrary) || HasRayQuery) && HasEXTDescriptorIndexing && HasBufferDeviceAddress && HasDeferredHostOperations && HasSPIRV_14 && HasShaderFloatControls
```

<a id="sym-1598018"></a>

## FOptionalVulkanDeviceExtensions::HasAnyExtendedDynamicState

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 148 · function

```
bool FOptionalVulkanDeviceExtensions::HasAnyExtendedDynamicState() const
```

AST · строки 148–154

```
150 Возвращает HasEXTExtendedDynamicState1 || HasEXTExtendedDynamicState2 || HasEXTExtendedDynamicState3 || HasEXTVertexInputDynamicState
```

<a id="sym-1598019"></a>

## FOptionalVulkanDeviceExtensionProperties::FOptionalVulkanDeviceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 160 · function

```
FOptionalVulkanDeviceExtensionProperties::FOptionalVulkanDeviceExtensionProperties()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1598020"></a>

## FVulkanPhysicalDeviceFeatures::FVulkanPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 191 · function

```
FVulkanPhysicalDeviceFeatures::FVulkanPhysicalDeviceFeatures()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1598021"></a>

## FVulkanPhysicalDeviceFeatures::Query

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 196 · prototype

```
void FVulkanPhysicalDeviceFeatures::Query(VkPhysicalDevice PhysicalDevice,uint32 APIVersion)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597968)

<a id="sym-1598022"></a>

## VulkanRHI::FDeferredDeletionQueue2::FDeferredDeletionQueue2

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 217 · prototype

```
VulkanRHI::FDeferredDeletionQueue2::FDeferredDeletionQueue2(FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598935)

<a id="sym-1598023"></a>

## VulkanRHI::FDeferredDeletionQueue2::~FDeferredDeletionQueue2

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 218 · prototype

```
VulkanRHI::FDeferredDeletionQueue2::~FDeferredDeletionQueue2()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598936)

<a id="sym-1598024"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueResource

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 244 · function

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueResource(EType Type,T Handle)
```

AST · строки 244–248

```
246 Операция — static_assert(sizeof(T) <= sizeof(uint64), "Vulkan resource handle type size too large.");
247 Вызывает EnqueueGenericResource(Type, (uint64)Handle)
```

<a id="sym-1598025"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueBindlessHandle

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 250 · function

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueBindlessHandle(FRHIDescriptorHandle DescriptorHandle)
```

AST · строки 250–257

```
252 Если (DescriptorHandle.IsValid())
254   Операция — static_assert(sizeof(FRHIDescriptorHandle) <= sizeof(uint64), "FRHIDescriptorHandle is too large");
255   Вызывает EnqueueResource(EType::BindlessHandle, *reinterpret_cast<uint64*>(&DescriptorHandle))
```

<a id="sym-1598026"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueFunc

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 259 · prototype

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueFunc(TUniqueFunction<void (class FVulkanDevice &)> && Func)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598939)

<a id="sym-1598027"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueResourceAllocation

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 260 · prototype

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueResourceAllocation(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598941)

<a id="sym-1598028"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueDeviceAllocation

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 261 · prototype

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueDeviceAllocation(FDeviceMemoryAllocation * DeviceMemoryAllocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598940)

<a id="sym-1598029"></a>

## VulkanRHI::FDeferredDeletionQueue2::ReleaseResources

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 263 · prototype

```
void VulkanRHI::FDeferredDeletionQueue2::ReleaseResources(bool bDeleteImmediately=false)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598942)

<a id="sym-1598030"></a>

## VulkanRHI::FDeferredDeletionQueue2::Clear

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 265 · function

```
void VulkanRHI::FDeferredDeletionQueue2::Clear()
```

Передаёт управление ReleaseResources с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает ReleaseResources(true)
```

<a id="sym-1598031"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueGenericResource

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 271 · prototype

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueGenericResource(EType Type,uint64 Handle)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598937)

<a id="sym-1598032"></a>

## VulkanRHI::FDeferredDeletionQueue2::ReleaseResourcesImmediately

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 283 · prototype

```
void VulkanRHI::FDeferredDeletionQueue2::ReleaseResourcesImmediately(const TArray<FEntry> & InEntries)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598944)

<a id="sym-1598033"></a>

## FVulkanDevice::FVulkanDevice

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 295 · prototype

```
FVulkanDevice::FVulkanDevice(FVulkanDynamicRHI * InRHI,VkPhysicalDevice Gpu)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597969)

<a id="sym-1598034"></a>

## FVulkanDevice::~FVulkanDevice

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 297 · prototype

```
FVulkanDevice::~FVulkanDevice()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597970)

<a id="sym-1598035"></a>

## FVulkanDevice::InitGPU

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 299 · prototype

```
void FVulkanDevice::InitGPU()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597998)

<a id="sym-1598036"></a>

## FVulkanDevice::CreateDevice

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 301 · prototype

```
void FVulkanDevice::CreateDevice(TArray<const ANSICHAR * > & DeviceLayers,FVulkanDeviceExtensionArray & UEExtensions)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597972)

<a id="sym-1598037"></a>

## FVulkanDevice::ChooseVariableRateShadingMethod

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 302 · prototype

```
void FVulkanDevice::ChooseVariableRateShadingMethod()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597993)

<a id="sym-1598038"></a>

## FVulkanDevice::PrepareForDestroy

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 304 · prototype

```
void FVulkanDevice::PrepareForDestroy()
```

[Разбор связанной реализации](symbols-1598.md#sym-1598000)

<a id="sym-1598039"></a>

## FVulkanDevice::Destroy

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 305 · prototype

```
void FVulkanDevice::Destroy()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598001)

<a id="sym-1598040"></a>

## FVulkanDevice::WaitUntilIdle

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 307 · prototype

```
void FVulkanDevice::WaitUntilIdle()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598002)

<a id="sym-1598041"></a>

## FVulkanDevice::GetVendorId

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 309 · function

```
EGpuVendorId FVulkanDevice::GetVendorId() const
```

AST · строки 309–312

```
311 Возвращает VendorId
```

<a id="sym-1598042"></a>

## FVulkanDevice::HasAsyncComputeQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 314 · function

```
bool FVulkanDevice::HasAsyncComputeQueue() const
```

AST · строки 314–317

```
316 Возвращает Queues[(int32)EVulkanQueueType::AsyncCompute] != nullptr
```

<a id="sym-1598043"></a>

## FVulkanDevice::HasTransferQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 319 · function

```
bool FVulkanDevice::HasTransferQueue() const
```

AST · строки 319–322

```
321 Возвращает Queues[(int32)EVulkanQueueType::Transfer] != nullptr
```

<a id="sym-1598044"></a>

## FVulkanDevice::HasMultipleQueues

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 324 · function

```
bool FVulkanDevice::HasMultipleQueues() const
```

AST · строки 324–327

```
326 Возвращает HasAsyncComputeQueue() || HasTransferQueue()
```

<a id="sym-1598045"></a>

## FVulkanDevice::CanPresentOnComputeQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 329 · function

```
bool FVulkanDevice::CanPresentOnComputeQueue() const
```

AST · строки 329–332

```
331 Возвращает bPresentOnComputeQueue
```

<a id="sym-1598046"></a>

## FVulkanDevice::GetQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 334 · function

```
FVulkanQueue * FVulkanDevice::GetQueue(ERHIPipeline Pipeline)
```

AST · строки 334–346

```
336 Если (Pipeline == ERHIPipeline::Graphics)
338   Возвращает GetQueue(EVulkanQueueType::Graphics)
340 Иначе
340   Если (Pipeline == ERHIPipeline::AsyncCompute)
342     Возвращает GetQueue(EVulkanQueueType::AsyncCompute)
344 Вызывает checkNoEntry()
345 Возвращает nullptr
```

<a id="sym-1598047"></a>

## FVulkanDevice::GetQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 348 · function

```
FVulkanQueue * FVulkanDevice::GetQueue(EVulkanQueueType QueueType)
```

AST · строки 348–351

```
350 Возвращает Queues[(int32)QueueType]
```

<a id="sym-1598048"></a>

## FVulkanDevice::GetGraphicsQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 353 · function

```
FVulkanQueue * FVulkanDevice::GetGraphicsQueue()
```

Возвращает результат GetQueue с аргументами EVulkanQueueType::Graphics. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает GetQueue(EVulkanQueueType::Graphics)
```

<a id="sym-1598049"></a>

## FVulkanDevice::GetComputeQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 358 · function

```
FVulkanQueue * FVulkanDevice::GetComputeQueue()
```

Возвращает результат GetQueue с аргументами EVulkanQueueType::AsyncCompute. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает GetQueue(EVulkanQueueType::AsyncCompute)
```

<a id="sym-1598050"></a>

## FVulkanDevice::GetTransferQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 363 · function

```
FVulkanQueue * FVulkanDevice::GetTransferQueue()
```

Возвращает результат GetQueue с аргументами EVulkanQueueType::Transfer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает GetQueue(EVulkanQueueType::Transfer)
```

<a id="sym-1598051"></a>

## FVulkanDevice::GetPresentQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 368 · function

```
FVulkanQueue * FVulkanDevice::GetPresentQueue()
```

AST · строки 368–371

```
370 Возвращает PresentQueue
```

<a id="sym-1598052"></a>

## FVulkanDevice::ForEachQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 373 · prototype

```
void FVulkanDevice::ForEachQueue(TFunctionRef<void (FVulkanQueue &)> Callback)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598010)

<a id="sym-1598053"></a>

## FVulkanDevice::GetPhysicalHandle

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 375 · function

```
VkPhysicalDevice FVulkanDevice::GetPhysicalHandle() const
```

AST · строки 375–378

```
377 Возвращает Gpu
```

<a id="sym-1598054"></a>

## FVulkanDevice::GetDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 380 · function

```
const VkPhysicalDeviceProperties & FVulkanDevice::GetDeviceProperties() const
```

Границы Ctags · строки 380–383

```
382 Возвращает GpuProps
```

<a id="sym-1598055"></a>

## FVulkanDevice::GetBestMatchedFragmentSize

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 385 · function

```
VkExtent2D FVulkanDevice::GetBestMatchedFragmentSize(EVRSShadingRate Rate) const
```

Возвращает результат индексирования FragmentSizeMap значением Rate. Проверка допустимости индекса внутри оператора [] зависит от типа FragmentSizeMap.

AST · строки 385–388

```
387 Возвращает FragmentSizeMap[Rate]
```

<a id="sym-1598056"></a>

## FVulkanDevice::GetLimits

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 390 · function

```
const VkPhysicalDeviceLimits & FVulkanDevice::GetLimits() const
```

Границы Ctags · строки 390–393

```
392 Возвращает GpuProps.limits
```

<a id="sym-1598057"></a>

## FVulkanDevice::GetDeviceIdProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 395 · function

```
const VkPhysicalDeviceIDPropertiesKHR & FVulkanDevice::GetDeviceIdProperties() const
```

Границы Ctags · строки 395–398

```
397 Возвращает GpuIdProps
```

<a id="sym-1598058"></a>

## FVulkanDevice::GetDeviceSubgroupProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 400 · function

```
const VkPhysicalDeviceSubgroupProperties & FVulkanDevice::GetDeviceSubgroupProperties() const
```

Границы Ctags · строки 400–403

```
402 Возвращает GpuSubgroupProps
```

<a id="sym-1598059"></a>

## FVulkanDevice::GetRayTracingCompactionRequestHandler

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 405 · function

```
FVulkanRayTracingCompactionRequestHandler * FVulkanDevice::GetRayTracingCompactionRequestHandler()
```

AST · строки 405–408

```
407 Возвращает RayTracingCompactionRequestHandler
```

<a id="sym-1598060"></a>

## FVulkanDevice::GetRayTracingPipelineLibraryCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 410 · function

```
FVulkanRayTracingPipelineLibraryCache * FVulkanDevice::GetRayTracingPipelineLibraryCache()
```

AST · строки 410–413

```
412 Возвращает RayTracingPipelineLibraryCache
```

<a id="sym-1598061"></a>

## FVulkanDevice::InitializeRayTracing

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 415 · prototype

```
void FVulkanDevice::InitializeRayTracing()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599821)

<a id="sym-1598062"></a>

## FVulkanDevice::CleanUpRayTracing

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 416 · prototype

```
void FVulkanDevice::CleanUpRayTracing()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599823)

<a id="sym-1598063"></a>

## FVulkanDevice::GetValidationCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 419 · function

```
VkValidationCacheEXT FVulkanDevice::GetValidationCache() const
```

AST · строки 419–422

```
421 Возвращает ValidationCache
```

<a id="sym-1598064"></a>

## FVulkanDevice::GetPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 425 · function

```
const FVulkanPhysicalDeviceFeatures & FVulkanDevice::GetPhysicalDeviceFeatures() const
```

Границы Ctags · строки 425–428

```
427 Возвращает PhysicalDeviceFeatures
```

<a id="sym-1598065"></a>

## FVulkanDevice::HasUnifiedMemory

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 430 · function

```
bool FVulkanDevice::HasUnifiedMemory() const
```

Возвращает результат DeviceMemoryManager.HasUnifiedMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает DeviceMemoryManager.HasUnifiedMemory()
```

<a id="sym-1598066"></a>

## FVulkanDevice::SupportsBindless

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 435 · prototype

```
bool FVulkanDevice::SupportsBindless() const
```

[Разбор связанной реализации](symbols-1598.md#sym-1597992)

<a id="sym-1598067"></a>

## FVulkanDevice::GetFormatComponentMapping

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 437 · prototype

```
const VkComponentMapping & FVulkanDevice::GetFormatComponentMapping(EPixelFormat UEFormat) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598003)

<a id="sym-1598068"></a>

## FVulkanDevice::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 439 · function

```
VkDevice FVulkanDevice::GetHandle() const
```

AST · строки 439–442

```
441 Возвращает Device
```

<a id="sym-1598069"></a>

## FVulkanDevice::GetDefaultSampler

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 444 · function

```
const FVulkanSamplerState & FVulkanDevice::GetDefaultSampler() const
```

Возвращает результат GetGlobalSamplers с аргументами FVulkanShaderHeader::EGlobalSamplerType::PointWrappedSampler. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 444–447

```
446 Возвращает GetGlobalSamplers(FVulkanShaderHeader::EGlobalSamplerType::PointWrappedSampler)
```

<a id="sym-1598070"></a>

## FVulkanDevice::GetFormatProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 449 · prototype

```
const VkFormatProperties & FVulkanDevice::GetFormatProperties(VkFormat InFormat) const
```

[Разбор связанной реализации](symbols-1598.md#sym-1597982)

<a id="sym-1598071"></a>

## FVulkanDevice::GetDeviceMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 451 · function

```
VulkanRHI::FDeviceMemoryManager & FVulkanDevice::GetDeviceMemoryManager()
```

Границы Ctags · строки 451–454

```
453 Возвращает DeviceMemoryManager
```

<a id="sym-1598072"></a>

## FVulkanDevice::GetDeviceMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 456 · function

```
const VkPhysicalDeviceMemoryProperties & FVulkanDevice::GetDeviceMemoryProperties() const
```

Возвращает результат DeviceMemoryManager.GetMemoryProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 456–459

```
458 Возвращает DeviceMemoryManager.GetMemoryProperties()
```

<a id="sym-1598073"></a>

## FVulkanDevice::GetMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 461 · function

```
VulkanRHI::FMemoryManager & FVulkanDevice::GetMemoryManager()
```

Границы Ctags · строки 461–464

```
463 Возвращает MemoryManager
```

<a id="sym-1598074"></a>

## FVulkanDevice::GetDeferredDeletionQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 466 · function

```
VulkanRHI::FDeferredDeletionQueue2 & FVulkanDevice::GetDeferredDeletionQueue()
```

Границы Ctags · строки 466–469

```
468 Возвращает DeferredDeletionQueue
```

<a id="sym-1598075"></a>

## FVulkanDevice::GetStagingManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 471 · function

```
VulkanRHI::FStagingManager & FVulkanDevice::GetStagingManager()
```

Границы Ctags · строки 471–474

```
473 Возвращает StagingManager
```

<a id="sym-1598076"></a>

## FVulkanDevice::GetFenceManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 476 · function

```
FVulkanFenceManager & FVulkanDevice::GetFenceManager()
```

Границы Ctags · строки 476–479

```
478 Возвращает FenceManager
```

<a id="sym-1598077"></a>

## FVulkanDevice::GetTempBlockAllocator

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 481 · function

```
VulkanRHI::FTempBlockAllocator & FVulkanDevice::GetTempBlockAllocator()
```

Границы Ctags · строки 481–484

```
483 Возвращает *TempBlockAllocator
```

<a id="sym-1598078"></a>

## FVulkanDevice::GetRenderPassManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 486 · function

```
FVulkanRenderPassManager & FVulkanDevice::GetRenderPassManager()
```

Границы Ctags · строки 486–489

```
488 Возвращает *RenderPassManager
```

<a id="sym-1598079"></a>

## FVulkanDevice::GetDescriptorSetCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 491 · function

```
FVulkanDescriptorSetCache & FVulkanDevice::GetDescriptorSetCache()
```

Границы Ctags · строки 491–494

```
493 Возвращает *DescriptorSetCache
```

<a id="sym-1598080"></a>

## FVulkanDevice::GetDescriptorPoolsManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 496 · function

```
FVulkanDescriptorPoolsManager & FVulkanDevice::GetDescriptorPoolsManager()
```

Границы Ctags · строки 496–499

```
498 Возвращает *DescriptorPoolsManager
```

<a id="sym-1598081"></a>

## FVulkanDevice::GetBindlessDescriptorManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 501 · function

```
FVulkanBindlessDescriptorManager * FVulkanDevice::GetBindlessDescriptorManager()
```

AST · строки 501–504

```
503 Возвращает BindlessDescriptorManager
```

<a id="sym-1598082"></a>

## FVulkanDevice::GetSamplerMap

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 506 · function

```
TMap<uint32,TRefCountPtr<FVulkanSamplerState>> & FVulkanDevice::GetSamplerMap()
```

Границы Ctags · строки 506–509

```
508 Возвращает SamplerMap
```

<a id="sym-1598083"></a>

## FVulkanDevice::GetShaderFactory

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 511 · function

```
FVulkanShaderFactory & FVulkanDevice::GetShaderFactory()
```

Границы Ctags · строки 511–514

```
513 Возвращает ShaderFactory
```

<a id="sym-1598084"></a>

## FVulkanDevice::GetImmediateContext

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 516 · function

```
FVulkanCommandListContext & FVulkanDevice::GetImmediateContext()
```

Границы Ctags · строки 516–519

```
518 Возвращает *ImmediateContext
```

<a id="sym-1598085"></a>

## FVulkanDevice::NotifyDeletedImage

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 521 · prototype

```
void FVulkanDevice::NotifyDeletedImage(VkImage Image,bool bRenderTarget)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598004)

<a id="sym-1598086"></a>

## FVulkanDevice::GetCmdInsertDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 524 · function

```
PFN_vkCmdInsertDebugUtilsLabelEXT FVulkanDevice::GetCmdInsertDebugLabel() const
```

AST · строки 524–527

```
526 Возвращает DebugMarkers.CmdInsertLabel
```

<a id="sym-1598087"></a>

## FVulkanDevice::GetCmdBeginDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 529 · function

```
PFN_vkCmdBeginDebugUtilsLabelEXT FVulkanDevice::GetCmdBeginDebugLabel() const
```

AST · строки 529–532

```
531 Возвращает DebugMarkers.CmdBeginDebugLabel
```

<a id="sym-1598088"></a>

## FVulkanDevice::GetCmdEndDebugLabel

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 534 · function

```
PFN_vkCmdEndDebugUtilsLabelEXT FVulkanDevice::GetCmdEndDebugLabel() const
```

AST · строки 534–537

```
536 Возвращает DebugMarkers.CmdEndDebugLabel
```

<a id="sym-1598089"></a>

## FVulkanDevice::GetSetDebugName

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 539 · function

```
PFN_vkSetDebugUtilsObjectNameEXT FVulkanDevice::GetSetDebugName() const
```

AST · строки 539–542

```
541 Возвращает DebugMarkers.SetDebugName
```

<a id="sym-1598090"></a>

## FVulkanDevice::AcquireOcclusionQueryPool

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 545 · prototype

```
FVulkanQueryPool * FVulkanDevice::AcquireOcclusionQueryPool(uint32 NumQueries)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599554)

<a id="sym-1598091"></a>

## FVulkanDevice::AcquireTimingQueryPool

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 546 · prototype

```
FVulkanQueryPool * FVulkanDevice::AcquireTimingQueryPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599555)

<a id="sym-1598092"></a>

## FVulkanDevice::ReleaseQueryPool

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 547 · prototype

```
void FVulkanDevice::ReleaseQueryPool(FVulkanQueryPool * Pool)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599556)

<a id="sym-1598093"></a>

## FVulkanDevice::RemoveStaleQueryPools

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 548 · prototype

```
void FVulkanDevice::RemoveStaleQueryPools()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599557)

<a id="sym-1598094"></a>

## FVulkanDevice::GetPipelineStateCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 550 · function

```
class:FVulkanPipelineStateCacheManager * FVulkanDevice::GetPipelineStateCache()
```

AST · строки 550–553

```
552 Возвращает PipelineStateCache
```

<a id="sym-1598095"></a>

## FVulkanDevice::NotifyDeletedGfxPipeline

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 555 · prototype

```
void FVulkanDevice::NotifyDeletedGfxPipeline(class FVulkanGraphicsPipelineState * Pipeline)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598005)

<a id="sym-1598096"></a>

## FVulkanDevice::NotifyDeletedComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 556 · prototype

```
void FVulkanDevice::NotifyDeletedComputePipeline(class FVulkanComputePipeline * Pipeline)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598006)

<a id="sym-1598097"></a>

## FVulkanDevice::VulkanSetObjectName

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 558 · prototype

```
void FVulkanDevice::VulkanSetObjectName(VkObjectType Type,uint64_t Handle,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598007)

<a id="sym-1598098"></a>

## FVulkanDevice::GetOptionalExtensions

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 559 · function

```
const FOptionalVulkanDeviceExtensions & FVulkanDevice::GetOptionalExtensions() const
```

Границы Ctags · строки 559–562

```
561 Возвращает OptionalDeviceExtensions
```

<a id="sym-1598099"></a>

## FVulkanDevice::GetOptionalExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 564 · function

```
const FOptionalVulkanDeviceExtensionProperties & FVulkanDevice::GetOptionalExtensionProperties() const
```

Границы Ctags · строки 564–567

```
566 Возвращает OptionalDeviceExtensionProperties
```

<a id="sym-1598100"></a>

## FVulkanDevice::NeedsAllPlanes

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 569 · function

```
bool FVulkanDevice::NeedsAllPlanes() const
```

AST · строки 569–572

```
571 Возвращает !SupportsParallelRendering()
```

<a id="sym-1598101"></a>

## FVulkanDevice::SupportsParallelRendering

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 574 · function

```
bool FVulkanDevice::SupportsParallelRendering() const
```

AST · строки 574–577

```
576 Возвращает OptionalDeviceExtensions.HasSeparateDepthStencilLayouts && OptionalDeviceExtensions.HasKHRSynchronization2 && OptionalDeviceExtensions.HasKHRRenderPass2
```

<a id="sym-1598102"></a>

## FVulkanDevice::SupportsGraphicPipelineLibraries

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 579 · function

```
bool FVulkanDevice::SupportsGraphicPipelineLibraries() const
```

AST · строки 579–593

```
581 Возвращает OptionalDeviceExtensions.HasEXTGraphicsPipelineLibrary && // Extended dynamic states make it possible to create the pipeline library at shader creation, // and they allow for a single library for vertex_input and fragment_output_state OptionalDeviceExtensions.HasEXTExtendedDynamicState1 && OptionalDeviceExtensions.HasEXTExtendedDynamicState2 && OptionalDeviceExtensions.HasEXTExtendedDynamicState3 && // use a single vertex input stage for all pipelines OptionalDeviceExtensions.HasEXTVertexInputDynamicState && // dynamic rendering removes need for renderpass at pipeline creation OptionalDeviceExtensions.HasKHRDynamicRendering && // in bindless a single pipeline layout is needed SupportsBindless()
```

<a id="sym-1598103"></a>

## FVulkanDevice::GetShaderObjectManager

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 595 · function

```
FVulkanShaderObjectManager * FVulkanDevice::GetShaderObjectManager()
```

AST · строки 595–598

```
597 Возвращает ShaderObjectManager
```

<a id="sym-1598104"></a>

## FVulkanDevice::SupportsShaderObjects

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 600 · function

```
bool FVulkanDevice::SupportsShaderObjects() const
```

AST · строки 600–608

```
603 Возвращает OptionalDeviceExtensions.HasEXTShaderObject && // dynamic rendering removes need for renderpass at pipeline creation OptionalDeviceExtensions.HasKHRDynamicRendering && // in bindless a single pipeline layout is needed SupportsBindless()
```

<a id="sym-1598105"></a>

## FVulkanDevice::SetupPresentQueue

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 610 · prototype

```
void FVulkanDevice::SetupPresentQueue(VkSurfaceKHR Surface)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600383)

<a id="sym-1598106"></a>

## FVulkanDevice::GetQueueFamilyProps

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 612 · function

```
const TArray<VkQueueFamilyProperties> & FVulkanDevice::GetQueueFamilyProps()
```

Границы Ctags · строки 612–615

```
614 Возвращает QueueFamilyProps
```

<a id="sym-1598107"></a>

## FVulkanDevice::NeedsQueueFamilyOwnershipTransfers

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 617 · function

```
bool FVulkanDevice::NeedsQueueFamilyOwnershipTransfers() const
```

AST · строки 617–620

```
619 Возвращает bNeedsQueueFamilyOwnershipTransfers
```

<a id="sym-1598108"></a>

## FVulkanDevice::GetOrCreateTransientHeapCache

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 622 · prototype

```
FVulkanTransientHeapCache & FVulkanDevice::GetOrCreateTransientHeapCache()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598008)

<a id="sym-1598109"></a>

## FVulkanDevice::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 624 · function

```
const TArray<const ANSICHAR * > & FVulkanDevice::GetDeviceExtensions()
```

Границы Ctags · строки 624–624

```
624 Возвращает DeviceExtensions
```

<a id="sym-1598110"></a>

## FVulkanDevice::GetCalibrationTimestamp

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 626 · prototype

```
void FVulkanDevice::GetCalibrationTimestamp(FVulkanTiming & InOutTiming)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598009)

<a id="sym-1598111"></a>

## FVulkanDevice::GetGlobalSamplers

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 628 · function

```
const FVulkanSamplerState & FVulkanDevice::GetGlobalSamplers(FVulkanShaderHeader::EGlobalSamplerType Type) const
```

Границы Ctags · строки 628–631

```
630 Возвращает *GlobalSamplers[(uint32)Type]
```

<a id="sym-1598112"></a>

## FVulkanDevice::GetBarrierEvent

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 633 · prototype

```
VkEvent FVulkanDevice::GetBarrierEvent()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598013)

<a id="sym-1598113"></a>

## FVulkanDevice::ReleaseBarrierEvent

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 634 · prototype

```
void FVulkanDevice::ReleaseBarrierEvent(VkEvent Handle)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598014)

<a id="sym-1598114"></a>

## FVulkanDevice::CreateBuffer

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 636 · prototype

```
VkBuffer FVulkanDevice::CreateBuffer(VkDeviceSize BufferSize,VkBufferUsageFlags BufferUsageFlags,VkBufferCreateFlags BufferCreateFlags=0) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598012)

<a id="sym-1598115"></a>

## FVulkanDevice::GetActiveQueueFamilies

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 638 · function

```
const TArray<uint32> & FVulkanDevice::GetActiveQueueFamilies() const
```

Границы Ctags · строки 638–641

```
640 Возвращает ActiveQueueFamilies
```

<a id="sym-1598116"></a>

## FVulkanDevice::UseMinimalSubmits

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 643 · prototype

```
bool FVulkanDevice::UseMinimalSubmits() const
```

[Разбор связанной реализации](symbols-1598.md#sym-1597973)

<a id="sym-1598117"></a>

## FVulkanDevice::SupportsDeviceLocalHostVisible

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 645 · prototype

```
bool FVulkanDevice::SupportsDeviceLocalHostVisible() const
```

[Разбор связанной реализации](symbols-1598.md#sym-1597974)

<a id="sym-1598118"></a>

## FVulkanDevice::MapBufferFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 648 · prototype

```
void FVulkanDevice::MapBufferFormatSupport(FPixelFormatInfo & PixelFormatInfo,EPixelFormat UEFormat,VkFormat VulkanFormat)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597983)

<a id="sym-1598119"></a>

## FVulkanDevice::MapImageFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 649 · prototype

```
void FVulkanDevice::MapImageFormatSupport(FPixelFormatInfo & PixelFormatInfo,const TArrayView<const VkFormat> & PrioritizedFormats,EPixelFormatCapabilities RequiredCapabilities)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597985)

<a id="sym-1598120"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 650 · prototype

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping,EPixelFormatCapabilities RequiredCapabilities,int32 BlockBytes)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597988)

<a id="sym-1598121"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 651 · prototype

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597989)

<a id="sym-1598122"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 652 · prototype

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping,int32 BlockBytes)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597990)

<a id="sym-1598123"></a>

## FVulkanDevice::MapFormatSupport

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 653 · prototype

```
void FVulkanDevice::MapFormatSupport(EPixelFormat UEFormat,std::initializer_list<VkFormat> PrioritizedFormats,const VkComponentMapping & ComponentMapping,EPixelFormatCapabilities RequiredCapabilities)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597991)

<a id="sym-1598124"></a>

## FVulkanDevice::InitGlobalSamplers

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 655 · prototype

```
void FVulkanDevice::InitGlobalSamplers()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598011)

<a id="sym-1598125"></a>

## FVulkanDevice::SetupDeviceLayers

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 732 · prototype

```
TArray<const ANSICHAR * > FVulkanDevice::SetupDeviceLayers(FVulkanDeviceExtensionArray & UEExtensions)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598745)

<a id="sym-1598126"></a>

## FVulkanDevice::SetupFormats

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 738 · prototype

```
void FVulkanDevice::SetupFormats()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597979)

<a id="sym-1598127"></a>

## FVulkanDevice::SetupDrawMarkers

Source/Runtime/VulkanRHI/Private/VulkanDevice.h, строка 755 · prototype

```
void FVulkanDevice::SetupDrawMarkers()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597975)

<a id="sym-1598128"></a>

## FOptionalVulkanInstanceExtensions::FOptionalVulkanInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 41 · function

```
FOptionalVulkanInstanceExtensions::FOptionalVulkanInstanceExtensions()
```

AST · строки 41–45

```
43 Операция — static_assert(sizeof(Packed) == sizeof(FOptionalVulkanInstanceExtensions), "More bits needed!");
44 Записывает в Packed значение 0
```

<a id="sym-1598129"></a>

## FVulkanTiming::FVulkanTiming

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 52 · prototype

```
FVulkanTiming::FVulkanTiming(FVulkanQueue & InQueue)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599669)

<a id="sym-1598130"></a>

## FVulkanDynamicRHI::Get

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 70 · function

```
FVulkanDynamicRHI & FVulkanDynamicRHI::Get()
```

Границы Ctags · строки 70–70

```
70 Возвращает *GetDynamicRHI<FVulkanDynamicRHI>()
```

<a id="sym-1598131"></a>

## FVulkanDynamicRHI::FVulkanDynamicRHI

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 73 · prototype

```
FVulkanDynamicRHI::FVulkanDynamicRHI()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599655)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1598132"></a>

## FVulkanDynamicRHI::~FVulkanDynamicRHI

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 76 · prototype

```
FVulkanDynamicRHI::~FVulkanDynamicRHI()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599656)

Комментарий исходника

```
Destructor
```

<a id="sym-1598133"></a>

## FVulkanDynamicRHI::RHIGetVulkanVersion

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 79 · prototype

```
uint32 FVulkanDynamicRHI::RHIGetVulkanVersion() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599677)

Комментарий исходника

```
IVulkanDynamicRHI interface
```

<a id="sym-1598134"></a>

## FVulkanDynamicRHI::RHIGetVkInstance

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 80 · prototype

```
VkInstance FVulkanDynamicRHI::RHIGetVkInstance() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599678)

<a id="sym-1598135"></a>

## FVulkanDynamicRHI::RHIGetVkDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 81 · prototype

```
VkDevice FVulkanDynamicRHI::RHIGetVkDevice() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599679)

<a id="sym-1598136"></a>

## FVulkanDynamicRHI::RHIGetVulkanDeviceUUID

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 82 · prototype

```
const uint8 * FVulkanDynamicRHI::RHIGetVulkanDeviceUUID() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599680)

<a id="sym-1598137"></a>

## FVulkanDynamicRHI::RHIGetVkPhysicalDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 83 · prototype

```
VkPhysicalDevice FVulkanDynamicRHI::RHIGetVkPhysicalDevice() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599681)

<a id="sym-1598138"></a>

## FVulkanDynamicRHI::RHIGetVkAllocationCallbacks

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 84 · prototype

```
const VkAllocationCallbacks * FVulkanDynamicRHI::RHIGetVkAllocationCallbacks()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599682)

<a id="sym-1598139"></a>

## FVulkanDynamicRHI::RHIGetVulkanMemoryAllocator

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 85 · prototype

```
IVulkanMemoryAllocator * FVulkanDynamicRHI::RHIGetVulkanMemoryAllocator()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598976)

<a id="sym-1598140"></a>

## FVulkanDynamicRHI::RHIGetGraphicsVkQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 86 · prototype

```
VkQueue FVulkanDynamicRHI::RHIGetGraphicsVkQueue() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599683)

<a id="sym-1598141"></a>

## FVulkanDynamicRHI::RHIGetGraphicsQueueIndex

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 87 · prototype

```
uint32 FVulkanDynamicRHI::RHIGetGraphicsQueueIndex() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599684)

<a id="sym-1598142"></a>

## FVulkanDynamicRHI::RHIGetGraphicsQueueFamilyIndex

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 88 · prototype

```
uint32 FVulkanDynamicRHI::RHIGetGraphicsQueueFamilyIndex() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599685)

<a id="sym-1598143"></a>

## FVulkanDynamicRHI::RHIGetVkCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 89 · prototype

```
VkCommandBuffer FVulkanDynamicRHI::RHIGetVkCommandBuffer(FRHICommandListBase & ExecutingCmdList) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599686)

<a id="sym-1598144"></a>

## FVulkanDynamicRHI::RHIGetGraphicsAdapterLUID

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 90 · prototype

```
uint64 FVulkanDynamicRHI::RHIGetGraphicsAdapterLUID(VkPhysicalDevice InPhysicalDevice) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599687)

<a id="sym-1598145"></a>

## FVulkanDynamicRHI::RHIDoesAdapterMatchDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 91 · prototype

```
bool FVulkanDynamicRHI::RHIDoesAdapterMatchDevice(const void * InAdapterId) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599688)

<a id="sym-1598146"></a>

## FVulkanDynamicRHI::RHIGetVkDeviceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 92 · prototype

```
void * FVulkanDynamicRHI::RHIGetVkDeviceProcAddr(const char * InName) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599689)

<a id="sym-1598147"></a>

## FVulkanDynamicRHI::RHIGetVkInstanceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 93 · prototype

```
void * FVulkanDynamicRHI::RHIGetVkInstanceProcAddr(const char * InName) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599690)

<a id="sym-1598148"></a>

## FVulkanDynamicRHI::RHIGetVkInstanceGlobalProcAddr

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 94 · prototype

```
void * FVulkanDynamicRHI::RHIGetVkInstanceGlobalProcAddr(const char * InName) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599691)

<a id="sym-1598149"></a>

## FVulkanDynamicRHI::RHIGetSwapChainVkFormat

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 95 · prototype

```
VkFormat FVulkanDynamicRHI::RHIGetSwapChainVkFormat(EPixelFormat InFormat) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599692)

<a id="sym-1598150"></a>

## FVulkanDynamicRHI::RHISupportsEXTFragmentDensityMap2

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 96 · prototype

```
bool FVulkanDynamicRHI::RHISupportsEXTFragmentDensityMap2() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599693)

<a id="sym-1598151"></a>

## FVulkanDynamicRHI::RHIGetAllInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 97 · prototype

```
TArray<VkExtensionProperties> FVulkanDynamicRHI::RHIGetAllInstanceExtensions() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599694)

<a id="sym-1598152"></a>

## FVulkanDynamicRHI::RHIGetAllDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 98 · prototype

```
TArray<VkExtensionProperties> FVulkanDynamicRHI::RHIGetAllDeviceExtensions(VkPhysicalDevice InPhysicalDevice) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599695)

<a id="sym-1598153"></a>

## FVulkanDynamicRHI::RHIGetLoadedDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 99 · prototype

```
TArray<FAnsiString> FVulkanDynamicRHI::RHIGetLoadedDeviceExtensions() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599696)

<a id="sym-1598154"></a>

## FVulkanDynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 100 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 NumMips,uint32 NumSamples,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent,const FVulkanRHIExternalImageDeleteCallbackInfo & ExternalImageDeleteCallbackInfo={})
```

[Разбор связанной реализации](symbols-1600.md#sym-1599711)

<a id="sym-1598155"></a>

## FVulkanDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 102 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer(AHardwareBuffer * HardwareBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599712)

<a id="sym-1598156"></a>

## FVulkanDynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 104 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599713)

<a id="sym-1598157"></a>

## FVulkanDynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 105 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,uint32 Size,bool bArray,uint32 ArraySize,uint32 NumMips,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding=FClearValueBinding::Transparent)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599714)

<a id="sym-1598158"></a>

## FVulkanDynamicRHI::RHIGetVkImage

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 106 · prototype

```
VkImage FVulkanDynamicRHI::RHIGetVkImage(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599697)

<a id="sym-1598159"></a>

## FVulkanDynamicRHI::RHIGetViewVkFormat

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 107 · prototype

```
VkFormat FVulkanDynamicRHI::RHIGetViewVkFormat(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599698)

<a id="sym-1598160"></a>

## FVulkanDynamicRHI::RHIGetAllocationInfo

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 108 · prototype

```
FVulkanRHIAllocationInfo FVulkanDynamicRHI::RHIGetAllocationInfo(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599699)

<a id="sym-1598161"></a>

## FVulkanDynamicRHI::RHIGetImageViewInfo

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 109 · prototype

```
FVulkanRHIImageViewInfo FVulkanDynamicRHI::RHIGetImageViewInfo(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599700)

<a id="sym-1598162"></a>

## FVulkanDynamicRHI::RHIGetAllocationInfo

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 110 · prototype

```
FVulkanRHIAllocationInfo FVulkanDynamicRHI::RHIGetAllocationInfo(FRHIBuffer * InBuffer) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599701)

<a id="sym-1598163"></a>

## FVulkanDynamicRHI::RHIFinishExternalComputeWork

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 111 · prototype

```
void FVulkanDynamicRHI::RHIFinishExternalComputeWork(VkCommandBuffer InCommandBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599702)

<a id="sym-1598164"></a>

## FVulkanDynamicRHI::RHIVerifyResult

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 112 · prototype

```
void FVulkanDynamicRHI::RHIVerifyResult(VkResult Result,const ANSICHAR * VkFuntion,const ANSICHAR * Filename,uint32 Line)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599703)

<a id="sym-1598165"></a>

## FVulkanDynamicRHI::Init

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 115 · prototype

```
void FVulkanDynamicRHI::Init()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599657)

Комментарий исходника

```
FDynamicRHI interface.
```

<a id="sym-1598166"></a>

## FVulkanDynamicRHI::PostInit

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 116 · prototype

```
void FVulkanDynamicRHI::PostInit()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599658)

<a id="sym-1598167"></a>

## FVulkanDynamicRHI::Shutdown

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 117 · prototype

```
void FVulkanDynamicRHI::Shutdown()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599659)

<a id="sym-1598168"></a>

## FVulkanDynamicRHI::GetName

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 118 · function

```
const TCHAR * FVulkanDynamicRHI::GetName()
```

Возвращает результат TEXT с аргументами "Vulkan". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает TEXT("Vulkan")
```

<a id="sym-1598169"></a>

## FVulkanDynamicRHI::InitInstance

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 120 · prototype

```
void FVulkanDynamicRHI::InitInstance()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599662)

<a id="sym-1598170"></a>

## FVulkanDynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 122 · prototype

```
void FVulkanDynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599663)

<a id="sym-1598171"></a>

## FVulkanDynamicRHI::RHIEndFrame

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 123 · prototype

```
void FVulkanDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599666)

<a id="sym-1598172"></a>

## FVulkanDynamicRHI::RHICreateSamplerState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 125 · prototype

```
FSamplerStateRHIRef FVulkanDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600309)

<a id="sym-1598173"></a>

## FVulkanDynamicRHI::RHICreateRasterizerState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 126 · prototype

```
FRasterizerStateRHIRef FVulkanDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600310)

<a id="sym-1598174"></a>

## FVulkanDynamicRHI::RHICreateDepthStencilState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 127 · prototype

```
FDepthStencilStateRHIRef FVulkanDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600311)

<a id="sym-1598175"></a>

## FVulkanDynamicRHI::RHICreateBlendState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 128 · prototype

```
FBlendStateRHIRef FVulkanDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600312)

<a id="sym-1598176"></a>

## FVulkanDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 129 · prototype

```
FVertexDeclarationRHIRef FVulkanDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600653)

<a id="sym-1598177"></a>

## FVulkanDynamicRHI::RHICreatePixelShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 130 · prototype

```
FPixelShaderRHIRef FVulkanDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600285)

<a id="sym-1598178"></a>

## FVulkanDynamicRHI::RHICreateVertexShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 131 · prototype

```
FVertexShaderRHIRef FVulkanDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600284)

<a id="sym-1598179"></a>

## FVulkanDynamicRHI::RHICreateMeshShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 132 · prototype

```
FMeshShaderRHIRef FVulkanDynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600286)

<a id="sym-1598180"></a>

## FVulkanDynamicRHI::RHICreateAmplificationShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 133 · prototype

```
FAmplificationShaderRHIRef FVulkanDynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600287)

<a id="sym-1598181"></a>

## FVulkanDynamicRHI::RHICreateGeometryShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 134 · prototype

```
FGeometryShaderRHIRef FVulkanDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600288)

<a id="sym-1598182"></a>

## FVulkanDynamicRHI::RHICreateComputeShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 135 · prototype

```
FComputeShaderRHIRef FVulkanDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600289)

<a id="sym-1598183"></a>

## FVulkanDynamicRHI::RHICreateGPUFence

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 136 · prototype

```
FGPUFenceRHIRef FVulkanDynamicRHI::RHICreateGPUFence(const FName & Name)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600577)

<a id="sym-1598184"></a>

## FVulkanDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 137 · prototype

```
void FVulkanDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600578)

<a id="sym-1598185"></a>

## FVulkanDynamicRHI::RHICreateTransition

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 138 · prototype

```
void FVulkanDynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596737)

<a id="sym-1598186"></a>

## FVulkanDynamicRHI::RHIReleaseTransition

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 139 · prototype

```
void FVulkanDynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596738)

<a id="sym-1598187"></a>

## FVulkanDynamicRHI::RHICreateStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 140 · prototype

```
FStagingBufferRHIRef FVulkanDynamicRHI::RHICreateStagingBuffer()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600569)

<a id="sym-1598188"></a>

## FVulkanDynamicRHI::RHICreateBoundShaderState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 141 · prototype

```
FBoundShaderStateRHIRef FVulkanDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600293)

<a id="sym-1598189"></a>

## FVulkanDynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 142 · prototype

```
FGraphicsPipelineStateRHIRef FVulkanDynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599340)

<a id="sym-1598190"></a>

## FVulkanDynamicRHI::RHICreateComputePipelineState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 143 · prototype

```
FComputePipelineStateRHIRef FVulkanDynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599342)

<a id="sym-1598191"></a>

## FVulkanDynamicRHI::RHICreateUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 144 · prototype

```
FUniformBufferRHIRef FVulkanDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600557)

<a id="sym-1598192"></a>

## FVulkanDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 145 · prototype

```
void FVulkanDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600558)

<a id="sym-1598193"></a>

## FVulkanDynamicRHI::RHICreateBufferInitializer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 147 · prototype

```
FRHIBufferInitializer FVulkanDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596869)

<a id="sym-1598194"></a>

## FVulkanDynamicRHI::RHIReplaceResources

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 149 · prototype

```
void FVulkanDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599733)

<a id="sym-1598195"></a>

## FVulkanDynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 150 · prototype

```
void FVulkanDynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599735)

<a id="sym-1598196"></a>

## FVulkanDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 152 · prototype

```
void * FVulkanDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596872)

<a id="sym-1598197"></a>

## FVulkanDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 153 · prototype

```
void FVulkanDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596873)

<a id="sym-1598198"></a>

## FVulkanDynamicRHI::RHILockBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 154 · prototype

```
void * FVulkanDynamicRHI::RHILockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596874)

<a id="sym-1598199"></a>

## FVulkanDynamicRHI::RHIUnlockBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 155 · prototype

```
void FVulkanDynamicRHI::RHIUnlockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596875)

<a id="sym-1598200"></a>

## FVulkanDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 158 · prototype

```
void FVulkanDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596876)

<a id="sym-1598201"></a>

## FVulkanDynamicRHI::RHICreateTextureReference

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 161 · prototype

```
FTextureReferenceRHIRef FVulkanDynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600466)

<a id="sym-1598202"></a>

## FVulkanDynamicRHI::RHIUpdateTextureReference

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 162 · prototype

```
void FVulkanDynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600467)

<a id="sym-1598203"></a>

## FVulkanDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 163 · prototype

```
FRHICalcTextureSizeResult FVulkanDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600511)

<a id="sym-1598204"></a>

## FVulkanDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 164 · prototype

```
void FVulkanDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600461)

<a id="sym-1598205"></a>

## FVulkanDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 165 · prototype

```
bool FVulkanDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600462)

<a id="sym-1598206"></a>

## FVulkanDynamicRHI::BeginCreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 175 · prototype

```
FCreateTextureResult FVulkanDynamicRHI::BeginCreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,const FRHITransientHeapAllocation * InTransientHeapAllocation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600469)

<a id="sym-1598207"></a>

## FVulkanDynamicRHI::FinalizeCreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 176 · prototype

```
FVulkanTexture * FVulkanDynamicRHI::FinalizeCreateTextureInternal(FRHICommandListBase & RHICmdList,FCreateTextureResult CreateResult)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600470)

<a id="sym-1598208"></a>

## FVulkanDynamicRHI::CreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 178 · prototype

```
FVulkanTexture * FVulkanDynamicRHI::CreateTextureInternal(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600477)

<a id="sym-1598209"></a>

## FVulkanDynamicRHI::CreateTextureInternal

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 179 · prototype

```
FVulkanTexture * FVulkanDynamicRHI::CreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,const FRHITransientHeapAllocation & InTransientHeapAllocation)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600478)

<a id="sym-1598210"></a>

## FVulkanDynamicRHI::RHICreateTextureInitializer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 181 · prototype

```
FRHITextureInitializer FVulkanDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600479)

<a id="sym-1598211"></a>

## FVulkanDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 183 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600484)

<a id="sym-1598212"></a>

## FVulkanDynamicRHI::RHIComputeMemorySize

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 184 · prototype

```
uint32 FVulkanDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600463)

<a id="sym-1598213"></a>

## FVulkanDynamicRHI::RHIGetMemoryStats

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 186 · prototype

```
void FVulkanDynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599708)

<a id="sym-1598214"></a>

## FVulkanDynamicRHI::RHILockTexture

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 188 · prototype

```
FRHILockTextureResult FVulkanDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600485)

<a id="sym-1598215"></a>

## FVulkanDynamicRHI::RHIUnlockTexture

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 189 · prototype

```
void FVulkanDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600486)

<a id="sym-1598216"></a>

## FVulkanDynamicRHI::RHIUpdateTexture2D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 191 · function

```
void FVulkanDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

Передаёт управление InternalUpdateTexture2D с аргументами RHICmdList, Texture, MipIndex, UpdateRegion, SourcePitch, SourceData. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает InternalUpdateTexture2D(RHICmdList, Texture, MipIndex, UpdateRegion, SourcePitch, SourceData)
```

<a id="sym-1598217"></a>

## FVulkanDynamicRHI::RHIUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 195 · function

```
void FVulkanDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

Передаёт управление InternalUpdateTexture3D с аргументами RHICmdList, Texture, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает InternalUpdateTexture3D(RHICmdList, Texture, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData)
```

<a id="sym-1598218"></a>

## FVulkanDynamicRHI::RHIBindDebugLabelName

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 199 · prototype

```
void FVulkanDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600510)

<a id="sym-1598219"></a>

## FVulkanDynamicRHI::RHIReadSurfaceData

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 200 · prototype

```
void FVulkanDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599914)

<a id="sym-1598220"></a>

## FVulkanDynamicRHI::RHIReadSurfaceData

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 201 · prototype

```
void FVulkanDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599915)

<a id="sym-1598221"></a>

## FVulkanDynamicRHI::RHIMapStagingSurface

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 202 · prototype

```
void FVulkanDynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599916)

<a id="sym-1598222"></a>

## FVulkanDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 203 · prototype

```
void FVulkanDynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599917)

<a id="sym-1598223"></a>

## FVulkanDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 205 · prototype

```
void FVulkanDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599918)

<a id="sym-1598224"></a>

## FVulkanDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 206 · prototype

```
void FVulkanDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599921)

<a id="sym-1598225"></a>

## FVulkanDynamicRHI::RHICreateRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 207 · prototype

```
FRenderQueryRHIRef FVulkanDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599560)

<a id="sym-1598226"></a>

## FVulkanDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 208 · prototype

```
void FVulkanDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599562)

<a id="sym-1598227"></a>

## FVulkanDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 209 · prototype

```
void FVulkanDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599564)

<a id="sym-1598228"></a>

## FVulkanDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 210 · prototype

```
void FVulkanDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599565)

<a id="sym-1598229"></a>

## FVulkanDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 211 · prototype

```
bool FVulkanDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599561)

<a id="sym-1598230"></a>

## FVulkanDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 212 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600710)

<a id="sym-1598231"></a>

## FVulkanDynamicRHI::RHIAliasTextureResources

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 213 · prototype

```
void FVulkanDynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTexture,FTextureRHIRef & SrcTexture)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599715)

<a id="sym-1598232"></a>

## FVulkanDynamicRHI::RHICreateAliasedTexture

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 214 · prototype

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599716)

<a id="sym-1598233"></a>

## FVulkanDynamicRHI::RHICreateViewport

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 215 · prototype

```
FViewportRHIRef FVulkanDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600707)

<a id="sym-1598234"></a>

## FVulkanDynamicRHI::RHIResizeViewport

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 216 · prototype

```
void FVulkanDynamicRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600708)

<a id="sym-1598235"></a>

## FVulkanDynamicRHI::RHIEndDrawingViewport

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 217 · prototype

```
void FVulkanDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599670)

<a id="sym-1598236"></a>

## FVulkanDynamicRHI::RHITick

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 218 · prototype

```
void FVulkanDynamicRHI::RHITick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600690)

<a id="sym-1598237"></a>

## FVulkanDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 219 · prototype

```
void FVulkanDynamicRHI::RHIBlockUntilGPUIdle()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600352)

<a id="sym-1598238"></a>

## FVulkanDynamicRHI::RHISuspendRendering

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 220 · prototype

```
void FVulkanDynamicRHI::RHISuspendRendering()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597343)

<a id="sym-1598239"></a>

## FVulkanDynamicRHI::RHIResumeRendering

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 221 · prototype

```
void FVulkanDynamicRHI::RHIResumeRendering()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597344)

<a id="sym-1598240"></a>

## FVulkanDynamicRHI::RHIIsRenderingSuspended

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 222 · prototype

```
bool FVulkanDynamicRHI::RHIIsRenderingSuspended()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597345)

<a id="sym-1598241"></a>

## FVulkanDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 223 · prototype

```
bool FVulkanDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599676)

<a id="sym-1598242"></a>

## FVulkanDynamicRHI::RHIGetSupportedResolution

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 224 · prototype

```
void FVulkanDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599675)

<a id="sym-1598243"></a>

## FVulkanDynamicRHI::RHIGetNativeDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 225 · prototype

```
void * FVulkanDynamicRHI::RHIGetNativeDevice()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599704)

<a id="sym-1598244"></a>

## FVulkanDynamicRHI::RHIGetNativePhysicalDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 226 · prototype

```
void * FVulkanDynamicRHI::RHIGetNativePhysicalDevice()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599705)

<a id="sym-1598245"></a>

## FVulkanDynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 227 · prototype

```
void * FVulkanDynamicRHI::RHIGetNativeGraphicsQueue()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599706)

<a id="sym-1598246"></a>

## FVulkanDynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 228 · prototype

```
void * FVulkanDynamicRHI::RHIGetNativeComputeQueue()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599707)

<a id="sym-1598247"></a>

## FVulkanDynamicRHI::RHIGetDefaultContext

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 229 · prototype

```
class:IRHICommandContext * FVulkanDynamicRHI::RHIGetDefaultContext()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599709)

<a id="sym-1598248"></a>

## FVulkanDynamicRHI::RHIGetCommandContext

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 230 · prototype

```
IRHIComputeContext * FVulkanDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1598.md#sym-1597349)

<a id="sym-1598249"></a>

## FVulkanDynamicRHI::RHIGetUploadContext

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 231 · prototype

```
IRHIUploadContext * FVulkanDynamicRHI::RHIGetUploadContext()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597378)

<a id="sym-1598250"></a>

## FVulkanDynamicRHI::RHIFinalizeContexts

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 232 · prototype

```
FRHIFinalizeContextsResult FVulkanDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600339)

<a id="sym-1598251"></a>

## FVulkanDynamicRHI::RHISubmitCommandLists

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 233 · prototype

```
void FVulkanDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600349)

<a id="sym-1598252"></a>

## FVulkanDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 234 · prototype

```
uint64 FVulkanDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599710)

<a id="sym-1598253"></a>

## FVulkanDynamicRHI::RHIGetParallelCommandContext

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 236 · prototype

```
IRHICommandContext * FVulkanDynamicRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600340)

<a id="sym-1598254"></a>

## FVulkanDynamicRHI::RHICreateTransientResourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 239 · prototype

```
IRHITransientResourceAllocator * FVulkanDynamicRHI::RHICreateTransientResourceAllocator()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599728)

Комментарий исходника

```
Transient Resource Functions and Helpers
```

<a id="sym-1598255"></a>

## FVulkanDynamicRHI::GetPrecachePSOHashVersion

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 242 · prototype

```
uint32 FVulkanDynamicRHI::GetPrecachePSOHashVersion()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599729)

Комментарий исходника

```
version of the RHIComputePrecachePSOHash
```

<a id="sym-1598256"></a>

## FVulkanDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 243 · prototype

```
uint64 FVulkanDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599731)

<a id="sym-1598257"></a>

## FVulkanDynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 244 · prototype

```
uint64 FVulkanDynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599730)

<a id="sym-1598258"></a>

## FVulkanDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 245 · prototype

```
bool FVulkanDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599732)

<a id="sym-1598259"></a>

## FVulkanDynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 247 · prototype

```
FUpdateTexture3DData FVulkanDynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600490)

<a id="sym-1598260"></a>

## FVulkanDynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 248 · prototype

```
void FVulkanDynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600491)

<a id="sym-1598261"></a>

## FVulkanDynamicRHI::RHICreateShaderResourceView

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 251 · prototype

```
FShaderResourceViewRHIRef FVulkanDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600245)

Комментарий исходника

```
SRV / UAV creation functions
```

<a id="sym-1598262"></a>

## FVulkanDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 252 · prototype

```
FUnorderedAccessViewRHIRef FVulkanDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600548)

<a id="sym-1598263"></a>

## FVulkanDynamicRHI::RHICreateResourceCollection

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 255 · prototype

```
FRHIResourceCollectionRef FVulkanDynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599737)

<a id="sym-1598264"></a>

## FVulkanDynamicRHI::RHIUpdateResourceCollection

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 256 · prototype

```
void FVulkanDynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599738)

<a id="sym-1598265"></a>

## FVulkanDynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 259 · prototype

```
FRayTracingAccelerationStructureSize FVulkanDynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599802)

<a id="sym-1598266"></a>

## FVulkanDynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 260 · prototype

```
FRayTracingAccelerationStructureSize FVulkanDynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599803)

<a id="sym-1598267"></a>

## FVulkanDynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 261 · prototype

```
FRayTracingGeometryRHIRef FVulkanDynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599805)

<a id="sym-1598268"></a>

## FVulkanDynamicRHI::RHICreateRayTracingScene

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 262 · prototype

```
FRayTracingSceneRHIRef FVulkanDynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599804)

<a id="sym-1598269"></a>

## FVulkanDynamicRHI::RHICreateRayTracingShader

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 263 · prototype

```
FRayTracingShaderRHIRef FVulkanDynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600290)

<a id="sym-1598270"></a>

## FVulkanDynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 264 · prototype

```
FRayTracingPipelineStateRHIRef FVulkanDynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599806)

<a id="sym-1598271"></a>

## FVulkanDynamicRHI::RHICreateShaderBindingTable

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 266 · prototype

```
FShaderBindingTableRHIRef FVulkanDynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599807)

<a id="sym-1598272"></a>

## FVulkanDynamicRHI::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 271 · function

```
const TArray<const ANSICHAR * > & FVulkanDynamicRHI::GetInstanceExtensions() const
```

Границы Ctags · строки 271–274

```
273 Возвращает InstanceExtensions
```

<a id="sym-1598273"></a>

## FVulkanDynamicRHI::GetInstanceLayers

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 276 · function

```
const TArray<const ANSICHAR * > & FVulkanDynamicRHI::GetInstanceLayers() const
```

Границы Ctags · строки 276–279

```
278 Возвращает InstanceLayers
```

<a id="sym-1598274"></a>

## FVulkanDynamicRHI::GetInstance

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 281 · function

```
VkInstance FVulkanDynamicRHI::GetInstance() const
```

AST · строки 281–284

```
283 Возвращает Instance
```

<a id="sym-1598275"></a>

## FVulkanDynamicRHI::GetDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 286 · function

```
FVulkanDevice * FVulkanDynamicRHI::GetDevice() const
```

AST · строки 286–289

```
288 Возвращает Device
```

<a id="sym-1598276"></a>

## FVulkanDynamicRHI::SupportsDebugUtilsExt

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 291 · function

```
bool FVulkanDynamicRHI::SupportsDebugUtilsExt() const
```

AST · строки 291–294

```
293 Возвращает (ActiveDebugLayerExtension == EActiveDebugLayerExtension::DebugUtilsExtension)
```

<a id="sym-1598277"></a>

## FVulkanDynamicRHI::GetOptionalExtensions

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 296 · function

```
const FOptionalVulkanInstanceExtensions & FVulkanDynamicRHI::GetOptionalExtensions() const
```

Границы Ctags · строки 296–299

```
298 Возвращает OptionalInstanceExtensions
```

<a id="sym-1598278"></a>

## FVulkanDynamicRHI::VulkanSetImageLayout

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 301 · prototype

```
void FVulkanDynamicRHI::VulkanSetImageLayout(VkCommandBuffer CmdBuffer,VkImage Image,VkImageLayout OldLayout,VkImageLayout NewLayout,const VkImageSubresourceRange & SubresourceRange)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599727)

<a id="sym-1598279"></a>

## FVulkanDynamicRHI::RHILockStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 303 · prototype

```
void * FVulkanDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600570)

<a id="sym-1598280"></a>

## FVulkanDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 304 · prototype

```
void FVulkanDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600571)

<a id="sym-1598281"></a>

## FVulkanDynamicRHI::GetViewports

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 306 · function

```
TArray<FVulkanViewport * > & FVulkanDynamicRHI::GetViewports()
```

Границы Ctags · строки 306–309

```
308 Возвращает Viewports
```

<a id="sym-1598282"></a>

## FVulkanDynamicRHI::GetApiVersion

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 311 · function

```
uint32 FVulkanDynamicRHI::GetApiVersion() const
```

AST · строки 311–314

```
313 Возвращает ApiVersion
```

<a id="sym-1598283"></a>

## FVulkanDynamicRHI::RHIRunOnQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 317 · prototype

```
void FVulkanDynamicRHI::RHIRunOnQueue(EVulkanRHIRunOnQueueType QueueType,TFunction<void (VkQueue)> && CodeToRun,bool bWaitForSubmission)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600356)

Комментарий исходника

```
Runs code on SubmissionThread with access to VkQueue.  Useful for plugins.
```

<a id="sym-1598284"></a>

## FVulkanDynamicRHI::RHISetFDMOffsets

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 319 · prototype

```
void FVulkanDynamicRHI::RHISetFDMOffsets(const FVector2f GazePoint[2],FIntPoint FramebufferSize)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599739)

<a id="sym-1598285"></a>

## FVulkanDynamicRHI::DumpCrashMarkers

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 321 · prototype

```
void FVulkanDynamicRHI::DumpCrashMarkers()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600582)

<a id="sym-1598286"></a>

## FVulkanDynamicRHI::SavePipelineCache

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 323 · prototype

```
void FVulkanDynamicRHI::SavePipelineCache()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599719)

<a id="sym-1598287"></a>

## FVulkanDynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 325 · prototype

```
void FVulkanDynamicRHI::ProcessInterruptQueueUntil(FVulkanSyncPointRef SyncPoint)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600347)

<a id="sym-1598288"></a>

## FVulkanDynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 326 · prototype

```
void FVulkanDynamicRHI::ProcessInterruptQueueUntil(FGraphEvent * GraphEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600348)

<a id="sym-1598289"></a>

## FVulkanDynamicRHI::EnqueueEndOfPipeTask

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 327 · prototype

```
void FVulkanDynamicRHI::EnqueueEndOfPipeTask(TUniqueFunction<void ()> TaskFunc,TUniqueFunction<void (FVulkanPayload &)> ModifyPayloadCallback={})
```

[Разбор связанной реализации](symbols-1601.md#sym-1600350)

<a id="sym-1598290"></a>

## FVulkanDynamicRHI::CompletePayload

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 328 · prototype

```
void FVulkanDynamicRHI::CompletePayload(FVulkanPayload * Payload)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600354)

<a id="sym-1598291"></a>

## FVulkanDynamicRHI::IsInInterruptThread

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 334 · prototype

```
bool FVulkanDynamicRHI::IsInInterruptThread() const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600358)

Комментарий исходника

```
Returns true if the calling thread is the interrupt thread
(or acting as the interrupt thread when USE_INTERRUPT_THREAD is zero).
```

<a id="sym-1598292"></a>

## FVulkanDynamicRHI::ProcessInterruptQueueOnGPUCrash

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 337 · prototype

```
void FVulkanDynamicRHI::ProcessInterruptQueueOnGPUCrash()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600357)

Комментарий исходника

```
Called when the GPU has crashed. This function will not return.
```

<a id="sym-1598293"></a>

## FVulkanDynamicRHI::TerminateOnGPUCrash

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 338 · prototype

```
void FVulkanDynamicRHI::TerminateOnGPUCrash(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600589)

<a id="sym-1598294"></a>

## FVulkanDynamicRHI::HasInterruptThread

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 340 · function

```
bool FVulkanDynamicRHI::HasInterruptThread() const
```

AST · строки 340–343

```
342 Возвращает (InterruptThread != nullptr)
```

<a id="sym-1598295"></a>

## FVulkanDynamicRHI::HasSubmissionThread

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 345 · function

```
bool FVulkanDynamicRHI::HasSubmissionThread() const
```

AST · строки 345–348

```
347 Возвращает (SubmissionThread != nullptr)
```

<a id="sym-1598296"></a>

## FVulkanDynamicRHI::KickSubmissionThread

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 350 · prototype

```
void FVulkanDynamicRHI::KickSubmissionThread(bool bForce=false)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600338)

<a id="sym-1598297"></a>

## FVulkanDynamicRHI::InitializeSubmissionPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 353 · prototype

```
void FVulkanDynamicRHI::InitializeSubmissionPipe()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600334)

<a id="sym-1598298"></a>

## FVulkanDynamicRHI::ShutdownSubmissionPipe

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 354 · prototype

```
void FVulkanDynamicRHI::ShutdownSubmissionPipe()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600336)

<a id="sym-1598299"></a>

## FVulkanDynamicRHI::ProcessSubmissionQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 355 · prototype

```
bool FVulkanDynamicRHI::ProcessSubmissionQueue()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600341)

<a id="sym-1598300"></a>

## FVulkanDynamicRHI::ProcessInterruptQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 356 · prototype

```
bool FVulkanDynamicRHI::ProcessInterruptQueue()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600345)

<a id="sym-1598301"></a>

## FVulkanDynamicRHI::WaitAndProcessInterruptQueue

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 357 · prototype

```
bool FVulkanDynamicRHI::WaitAndProcessInterruptQueue()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600343)

<a id="sym-1598302"></a>

## FVulkanDynamicRHI::KickInterruptThread

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 358 · prototype

```
void FVulkanDynamicRHI::KickInterruptThread()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600337)

<a id="sym-1598303"></a>

## FVulkanDynamicRHI::FVulkanTimingArray::CreateNew

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 362 · function

```
FVulkanTiming * FVulkanDynamicRHI::FVulkanTimingArray::CreateNew(FVulkanQueue & Queue)
```

AST · строки 362–365

```
364 Возвращает Emplace_GetRef(MakeUnique<FVulkanTiming>(Queue)).Get()
```

<a id="sym-1598304"></a>

## FVulkanDynamicRHI::CreateInstance

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 393 · prototype

```
void FVulkanDynamicRHI::CreateInstance()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599660)

<a id="sym-1598305"></a>

## FVulkanDynamicRHI::SelectDevice

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 394 · prototype

```
void FVulkanDynamicRHI::SelectDevice()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599661)

<a id="sym-1598306"></a>

## FVulkanDynamicRHI::SetupInstanceLayers

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 404 · prototype

```
TArray<const ANSICHAR * > FVulkanDynamicRHI::SetupInstanceLayers(FVulkanInstanceExtensionArray & UEExtensions)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598744)

<a id="sym-1598307"></a>

## FVulkanDynamicRHI::RebuildPipelineCache

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 412 · prototype

```
void FVulkanDynamicRHI::RebuildPipelineCache()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599720)

<a id="sym-1598308"></a>

## FVulkanDynamicRHI::SaveValidationCache

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 414 · prototype

```
void FVulkanDynamicRHI::SaveValidationCache()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599721)

<a id="sym-1598309"></a>

## FVulkanDynamicRHI::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 424 · prototype

```
void FVulkanDynamicRHI::DumpMemory()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599722)

<a id="sym-1598310"></a>

## FVulkanDynamicRHI::DumpMemoryFull

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 425 · prototype

```
void FVulkanDynamicRHI::DumpMemoryFull()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599723)

<a id="sym-1598311"></a>

## FVulkanDynamicRHI::DumpStagingMemory

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 426 · prototype

```
void FVulkanDynamicRHI::DumpStagingMemory()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599724)

<a id="sym-1598312"></a>

## FVulkanDynamicRHI::DumpLRU

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 427 · prototype

```
void FVulkanDynamicRHI::DumpLRU()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599725)

<a id="sym-1598313"></a>

## FVulkanDynamicRHI::TrimLRU

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 428 · prototype

```
void FVulkanDynamicRHI::TrimLRU()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599726)

<a id="sym-1598314"></a>

## FVulkanDynamicRHI::SetupDebugCallbacks

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 449 · prototype

```
void FVulkanDynamicRHI::SetupDebugCallbacks()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597495)

<a id="sym-1598315"></a>

## FVulkanDynamicRHI::RemoveDebugCallbacks

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 450 · prototype

```
void FVulkanDynamicRHI::RemoveDebugCallbacks()
```

[Разбор связанной реализации](symbols-1598.md#sym-1597496)

<a id="sym-1598316"></a>

## FVulkanDynamicRHI::InternalUpdateTexture2D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 455 · prototype

```
void FVulkanDynamicRHI::InternalUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600488)

<a id="sym-1598317"></a>

## FVulkanDynamicRHI::InternalUpdateTexture3D

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 456 · prototype

```
void FVulkanDynamicRHI::InternalUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600492)

<a id="sym-1598318"></a>

## FVulkanDynamicRHI::SetupValidationRequests

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 458 · prototype

```
void FVulkanDynamicRHI::SetupValidationRequests()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598746)

<a id="sym-1598319"></a>

## FVulkanDynamicRHIModule::StartupModule

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 473 · prototype

```
void FVulkanDynamicRHIModule::StartupModule()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599650)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1598320"></a>

## FVulkanDynamicRHIModule::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 476 · prototype

```
bool FVulkanDynamicRHIModule::IsSupported()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599651)

Комментарий исходника

```
IDynamicRHIModule
```

<a id="sym-1598321"></a>

## FVulkanDynamicRHIModule::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 477 · prototype

```
bool FVulkanDynamicRHIModule::IsSupported(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599652)

<a id="sym-1598322"></a>

## FVulkanDynamicRHIModule::CreateRHI

Source/Runtime/VulkanRHI/Private/VulkanDynamicRHI.h, строка 479 · prototype

```
FDynamicRHI * FVulkanDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599653)

<a id="sym-1598323"></a>

## FVulkanDeviceExtension::GetDeviceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 185 · function

```
struct:FOptionalVulkanDeviceExtensionProperties & FVulkanDeviceExtension::GetDeviceExtensionProperties()
```

Границы Ctags · строки 185–189

```
187 Объявляет — const FOptionalVulkanDeviceExtensionProperties& ExtensionProperties = Device->GetOptionalExtensionProperties();
188 Возвращает const_cast<FOptionalVulkanDeviceExtensionProperties&>(ExtensionProperties)
```

<a id="sym-1598324"></a>

## FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 201 · function

```
TArray<VkExtensionProperties> FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions(VkPhysicalDevice Gpu,const ANSICHAR * LayerName)
```

AST · строки 201–213

```
203 Объявляет — TArray<VkExtensionProperties> OutDeviceExtensions;
204 Объявляет — uint32 Count = 0;
205 Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateDeviceExtensionProperties(Gpu, LayerName, &Count, nullptr))
206 Если (Count > 0)
208   Вызывает OutDeviceExtensions.AddZeroed(Count)
209   Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateDeviceExtensionProperties(Gpu, LayerName, &Count, OutDeviceExtensions.GetData()))
211 Вызывает OutDeviceExtensions.Sort([](const VkExtensionProperties& A, const VkExtensionProperties& B) { return FCStringAnsi::Strcmp(A.extensionName, B.extensionName) < 0; })
212 Возвращает OutDeviceExtensions
```

<a id="sym-1598325"></a>

## FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions::__anondbbe57770102

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 211 · function

```
FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions::__anondbbe57770102(const VkExtensionProperties& A, const VkExtensionProperties& B)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — []
211 Возвращает FCStringAnsi::Strcmp(A.extensionName, B.extensionName) < 0
```

<a id="sym-1598326"></a>

## FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 215 · function

```
TArray<VkExtensionProperties> FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions(const ANSICHAR * LayerName)
```

AST · строки 215–227

```
217 Объявляет — TArray<VkExtensionProperties> OutInstanceExtensions;
218 Объявляет — uint32 Count = 0;
219 Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateInstanceExtensionProperties(LayerName, &Count, nullptr))
220 Если (Count > 0)
222   Вызывает OutInstanceExtensions.AddZeroed(Count)
223   Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateInstanceExtensionProperties(LayerName, &Count, OutInstanceExtensions.GetData()))
225 Вызывает OutInstanceExtensions.Sort([](const VkExtensionProperties& A, const VkExtensionProperties& B) { return FCStringAnsi::Strcmp(A.extensionName, B.extensionName) < 0; })
226 Возвращает OutInstanceExtensions
```

<a id="sym-1598327"></a>

## FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions::__anondbbe57770202

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 225 · function

```
FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions::__anondbbe57770202(const VkExtensionProperties& A, const VkExtensionProperties& B)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает FCStringAnsi::Strcmp(A.extensionName, B.extensionName) < 0
```

<a id="sym-1598328"></a>

## FVulkanKHRMaintenance4Extension::FVulkanKHRMaintenance4Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 248 · function

```
FVulkanKHRMaintenance4Extension::FVulkanKHRMaintenance4Extension(FVulkanDevice * InDevice)
```

AST · строки 248–250

```
249 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_MAINTENANCE_4_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
250 Пустое тело функции.
```

<a id="sym-1598329"></a>

## FVulkanKHRMaintenance4Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 252 · function

```
void FVulkanKHRMaintenance4Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 252–256

```
254 Вызывает ZeroVulkanStruct(Maintenance4Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_FEATURES_KHR)
255 Вызывает AddToPNext(PhysicalDeviceFeatures2, Maintenance4Features)
```

<a id="sym-1598330"></a>

## FVulkanKHRMaintenance4Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 258 · function

```
void FVulkanKHRMaintenance4Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 258–262

```
260 Записывает в bRequirementsPassed значение (Maintenance4Features.maintenance4 == VK_TRUE)
261 Записывает в ExtensionFlags.HasKHRMaintenance4 значение bRequirementsPassed
```

<a id="sym-1598331"></a>

## FVulkanKHRMaintenance4Extension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 264 · function

```
void FVulkanKHRMaintenance4Extension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 264–271

```
266 Если (bRequirementsPassed)
268   Вызывает ZeroVulkanStruct(Maintenance4Properties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_PROPERTIES_KHR)
269   Вызывает AddToPNext(PhysicalDeviceProperties2, Maintenance4Properties)
```

<a id="sym-1598332"></a>

## FVulkanKHRMaintenance4Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 273 · function

```
void FVulkanKHRMaintenance4Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 273–281

```
275 Если (bRequirementsPassed)
277   Вызывает AddToPNext(DeviceCreateInfo, Maintenance4Features)
279   Записывает в GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer значение FMath::Min<uint64>(Maintenance4Properties.maxBufferSize, GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer)
```

<a id="sym-1598333"></a>

## FVulkanKHRMaintenance5Extension::FVulkanKHRMaintenance5Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 294 · function

```
FVulkanKHRMaintenance5Extension::FVulkanKHRMaintenance5Extension(FVulkanDevice * InDevice)
```

AST · строки 294–296

```
295 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_MAINTENANCE_5_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4)
296 Пустое тело функции.
```

<a id="sym-1598334"></a>

## FVulkanKHRMaintenance5Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 298 · function

```
void FVulkanKHRMaintenance5Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 298–302

```
300 Вызывает ZeroVulkanStruct(Maintenance5Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_FEATURES_KHR)
301 Вызывает AddToPNext(PhysicalDeviceFeatures2, Maintenance5Features)
```

<a id="sym-1598335"></a>

## FVulkanKHRMaintenance5Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 304 · function

```
void FVulkanKHRMaintenance5Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 304–311

```
306 Записывает в bRequirementsPassed значение (Maintenance5Features.maintenance5 == VK_TRUE)
307 Если (bRequirementsPassed)
309   Записывает в ExtensionFlags.HasKHRMaintenance5 значение true
```

<a id="sym-1598336"></a>

## FVulkanKHRMaintenance5Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 313 · function

```
void FVulkanKHRMaintenance5Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 313–319

```
315 Если (bRequirementsPassed)
317   Вызывает AddToPNext(DeviceCreateInfo, Maintenance5Features)
```

<a id="sym-1598337"></a>

## FVulkanKHRMaintenance6Extension::FVulkanKHRMaintenance6Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 330 · function

```
FVulkanKHRMaintenance6Extension::FVulkanKHRMaintenance6Extension(FVulkanDevice * InDevice)
```

AST · строки 330–333

```
331 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_MAINTENANCE_6_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4)
332 Пустое тело функции.
```

<a id="sym-1598338"></a>

## FVulkanKHRMaintenance6Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 335 · function

```
void FVulkanKHRMaintenance6Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 335–339

```
337 Вызывает ZeroVulkanStruct(Maintenance6Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_FEATURES_KHR)
338 Вызывает AddToPNext(PhysicalDeviceFeatures2, Maintenance6Features)
```

<a id="sym-1598339"></a>

## FVulkanKHRMaintenance6Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 341 · function

```
void FVulkanKHRMaintenance6Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 341–348

```
343 Записывает в bRequirementsPassed значение (Maintenance6Features.maintenance6 == VK_TRUE)
344 Если (bRequirementsPassed)
346   Записывает в ExtensionFlags.HasKHRMaintenance6 значение true
```

<a id="sym-1598340"></a>

## FVulkanKHRMaintenance6Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 350 · function

```
void FVulkanKHRMaintenance6Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 350–356

```
352 Если (bRequirementsPassed)
354   Вызывает AddToPNext(DeviceCreateInfo, Maintenance6Features)
```

<a id="sym-1598341"></a>

## FVulkanKHRMaintenance7Extension::FVulkanKHRMaintenance7Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 367 · function

```
FVulkanKHRMaintenance7Extension::FVulkanKHRMaintenance7Extension(FVulkanDevice * InDevice)
```

AST · строки 367–370

```
368 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_MAINTENANCE_7_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
369 Пустое тело функции.
```

<a id="sym-1598342"></a>

## FVulkanKHRMaintenance7Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 372 · function

```
void FVulkanKHRMaintenance7Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 372–376

```
374 Вызывает ZeroVulkanStruct(Maintenance7Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_FEATURES_KHR)
375 Вызывает AddToPNext(PhysicalDeviceFeatures2, Maintenance7Features)
```

<a id="sym-1598343"></a>

## FVulkanKHRMaintenance7Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 378 · function

```
void FVulkanKHRMaintenance7Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 378–385

```
380 Записывает в bRequirementsPassed значение (Maintenance7Features.maintenance7 == VK_TRUE)
381 Если (bRequirementsPassed)
383   Записывает в ExtensionFlags.HasKHRMaintenance7 значение true
```

<a id="sym-1598344"></a>

## FVulkanKHRMaintenance7Extension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 387 · function

```
void FVulkanKHRMaintenance7Extension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 387–395

```
389 Если (bRequirementsPassed)
391   Объявляет — VkPhysicalDeviceMaintenance7PropertiesKHR& PhysicalDeviceMaintenance7Properties = GetDeviceExtensionProperties().PhysicalDeviceMaintenance7Properties;
392   Вызывает ZeroVulkanStruct(PhysicalDeviceMaintenance7Properties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_PROPERTIES_KHR)
393   Вызывает AddToPNext(PhysicalDeviceProperties2, PhysicalDeviceMaintenance7Properties)
```

<a id="sym-1598345"></a>

## FVulkanKHRMaintenance7Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 397 · function

```
void FVulkanKHRMaintenance7Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 397–403

```
399 Если (bRequirementsPassed)
401   Вызывает AddToPNext(DeviceCreateInfo, Maintenance7Features)
```

<a id="sym-1598346"></a>

## FVulkanKHRMaintenance9Extension::FVulkanKHRMaintenance9Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 414 · function

```
FVulkanKHRMaintenance9Extension::FVulkanKHRMaintenance9Extension(FVulkanDevice * InDevice)
```

AST · строки 414–417

```
415 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_MAINTENANCE_9_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
416 Пустое тело функции.
```

<a id="sym-1598347"></a>

## FVulkanKHRMaintenance9Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 419 · function

```
void FVulkanKHRMaintenance9Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 419–423

```
421 Вызывает ZeroVulkanStruct(Maintenance9Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_FEATURES_KHR)
422 Вызывает AddToPNext(PhysicalDeviceFeatures2, Maintenance9Features)
```

<a id="sym-1598348"></a>

## FVulkanKHRMaintenance9Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 425 · function

```
void FVulkanKHRMaintenance9Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 425–432

```
427 Записывает в bRequirementsPassed значение (Maintenance9Features.maintenance9 == VK_TRUE)
428 Если (bRequirementsPassed)
430   Записывает в ExtensionFlags.HasKHRMaintenance9 значение true
```

<a id="sym-1598349"></a>

## FVulkanKHRMaintenance9Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 434 · function

```
void FVulkanKHRMaintenance9Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 434–440

```
436 Если (bRequirementsPassed)
438   Вызывает AddToPNext(DeviceCreateInfo, Maintenance9Features)
```

<a id="sym-1598350"></a>

## FVulkanKHRDriverPropertiesExtension::FVulkanKHRDriverPropertiesExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 451 · function

```
FVulkanKHRDriverPropertiesExtension::FVulkanKHRDriverPropertiesExtension(FVulkanDevice * InDevice)
```

AST · строки 451–453

```
452 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_DRIVER_PROPERTIES_EXTENSION_NAME, VULKAN_SUPPORTS_DRIVER_PROPERTIES, VK_API_VERSION_1_2)
453 Пустое тело функции.
```

<a id="sym-1598351"></a>

## FVulkanKHRDriverPropertiesExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 455 · function

```
void FVulkanKHRDriverPropertiesExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 455–460

```
457 Объявляет — VkPhysicalDeviceDriverPropertiesKHR& PhysicalDeviceDriverProperties = GetDeviceExtensionProperties().PhysicalDeviceDriverProperties;
458 Вызывает ZeroVulkanStruct(PhysicalDeviceDriverProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES_KHR)
459 Вызывает AddToPNext(PhysicalDeviceProperties2, PhysicalDeviceDriverProperties)
```

<a id="sym-1598352"></a>

## FVulkanKHRDriverPropertiesExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 462 · function

```
void FVulkanKHRDriverPropertiesExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 462–468

```
464 Объявляет — const VkPhysicalDeviceDriverPropertiesKHR& PhysicalDeviceDriverProperties = GetDeviceExtensionProperties().PhysicalDeviceDriverProperties;
465 Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan Physical Device Driver Properties:")
466 Вызывает UE_LOGF(LogVulkanRHI, Display, "- driverName: %s", PhysicalDeviceDriverProperties.driverName)
467 Вызывает UE_LOGF(LogVulkanRHI, Display, "- driverInfo: %s", PhysicalDeviceDriverProperties.driverInfo)
```

<a id="sym-1598353"></a>

## FVulkanShaderAtomicInt64Extension::FVulkanShaderAtomicInt64Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 478 · function

```
FVulkanShaderAtomicInt64Extension::FVulkanShaderAtomicInt64Extension(FVulkanDevice * InDevice)
```

AST · строки 478–482

```
479 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_SHADER_ATOMIC_INT64_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2)
481 Записывает в bEnabledInCode значение bEnabledInCode && (GRHIAllow64bitShaderAtomicsCvar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598354"></a>

## FVulkanShaderAtomicInt64Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 484 · function

```
void FVulkanShaderAtomicInt64Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 484–488

```
486 Вызывает ZeroVulkanStruct(BufferAtomicFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_INT64_FEATURES_KHR)
487 Вызывает AddToPNext(PhysicalDeviceFeatures2, BufferAtomicFeatures)
```

<a id="sym-1598355"></a>

## FVulkanShaderAtomicInt64Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 490 · function

```
void FVulkanShaderAtomicInt64Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 490–494

```
492 Записывает в bRequirementsPassed значение (BufferAtomicFeatures.shaderBufferInt64Atomics == VK_TRUE)
493 Записывает в ExtensionFlags.HasKHRShaderAtomicInt64 значение bRequirementsPassed
```

<a id="sym-1598356"></a>

## FVulkanShaderAtomicInt64Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 496 · function

```
void FVulkanShaderAtomicInt64Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 496–502

```
498 Если (bRequirementsPassed)
500   Вызывает AddToPNext(DeviceCreateInfo, BufferAtomicFeatures)
```

<a id="sym-1598357"></a>

## FVulkanShaderImageAtomicInt64Extension::FVulkanShaderImageAtomicInt64Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 514 · function

```
FVulkanShaderImageAtomicInt64Extension::FVulkanShaderImageAtomicInt64Extension(FVulkanDevice * InDevice)
```

AST · строки 514–518

```
515 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_SHADER_IMAGE_ATOMIC_INT64_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
517 Записывает в bEnabledInCode значение bEnabledInCode && (GRHIAllow64bitShaderAtomicsCvar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598358"></a>

## FVulkanShaderImageAtomicInt64Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 520 · function

```
void FVulkanShaderImageAtomicInt64Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 520–524

```
522 Вызывает ZeroVulkanStruct(ImageAtomicFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_ATOMIC_INT64_FEATURES_EXT)
523 Вызывает AddToPNext(PhysicalDeviceFeatures2, ImageAtomicFeatures)
```

<a id="sym-1598359"></a>

## FVulkanShaderImageAtomicInt64Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 526 · function

```
void FVulkanShaderImageAtomicInt64Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 526–530

```
528 Записывает в bRequirementsPassed значение (ImageAtomicFeatures.shaderImageInt64Atomics == VK_TRUE)
529 Записывает в ExtensionFlags.HasImageAtomicInt64 значение bRequirementsPassed
```

<a id="sym-1598360"></a>

## FVulkanShaderImageAtomicInt64Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 532 · function

```
void FVulkanShaderImageAtomicInt64Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 532–542

```
535 Объявляет — const FOptionalVulkanDeviceExtensions& ExtensionFlags = Device->GetOptionalExtensions();
536 Записывает в GRHISupportsAtomicUInt64 значение ExtensionFlags.HasKHRShaderAtomicInt64 && ExtensionFlags.HasImageAtomicInt64
538 Если (bRequirementsPassed)
540   Вызывает AddToPNext(DeviceCreateInfo, ImageAtomicFeatures)
```

<a id="sym-1598361"></a>

## FVulkanEXTShaderViewportIndexLayerExtension::FVulkanEXTShaderViewportIndexLayerExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 554 · function

```
FVulkanEXTShaderViewportIndexLayerExtension::FVulkanEXTShaderViewportIndexLayerExtension(FVulkanDevice * InDevice)
```

AST · строки 554–556

```
555 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_SHADER_VIEWPORT_INDEX_LAYER_EXTENSION_NAME, VULKAN_SUPPORTS_SHADER_VIEWPORT_INDEX_LAYER, VK_API_VERSION_1_2)
556 Пустое тело функции.
```

<a id="sym-1598362"></a>

## FVulkanEXTShaderViewportIndexLayerExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 558 · function

```
void FVulkanEXTShaderViewportIndexLayerExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

Выполняет присваивание GRHISupportsArrayIndexFromAnyShader из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 558–561

```
560 Записывает в GRHISupportsArrayIndexFromAnyShader значение true
```

<a id="sym-1598363"></a>

## FVulkanKHRSeparateDepthStencilLayoutsExtension::FVulkanKHRSeparateDepthStencilLayoutsExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 571 · function

```
FVulkanKHRSeparateDepthStencilLayoutsExtension::FVulkanKHRSeparateDepthStencilLayoutsExtension(FVulkanDevice * InDevice)
```

AST · строки 571–575

```
572 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_SEPARATE_DEPTH_STENCIL_LAYOUTS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2)
574 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowSync2BarriersCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598364"></a>

## FVulkanKHRSeparateDepthStencilLayoutsExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 577 · function

```
void FVulkanKHRSeparateDepthStencilLayoutsExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 577–581

```
579 Вызывает ZeroVulkanStruct(SeparateDepthStencilLayoutsFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SEPARATE_DEPTH_STENCIL_LAYOUTS_FEATURES_KHR)
580 Вызывает AddToPNext(PhysicalDeviceFeatures2, SeparateDepthStencilLayoutsFeatures)
```

<a id="sym-1598365"></a>

## FVulkanKHRSeparateDepthStencilLayoutsExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 583 · function

```
void FVulkanKHRSeparateDepthStencilLayoutsExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 583–587

```
585 Записывает в bRequirementsPassed значение (SeparateDepthStencilLayoutsFeatures.separateDepthStencilLayouts == VK_TRUE)
586 Записывает в ExtensionFlags.HasSeparateDepthStencilLayouts значение bRequirementsPassed
```

<a id="sym-1598366"></a>

## FVulkanKHRSeparateDepthStencilLayoutsExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 589 · function

```
void FVulkanKHRSeparateDepthStencilLayoutsExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 589–595

```
591 Если (bRequirementsPassed)
593   Вызывает AddToPNext(DeviceCreateInfo, SeparateDepthStencilLayoutsFeatures)
```

<a id="sym-1598367"></a>

## FVulkanKHRSynchronization2::FVulkanKHRSynchronization2

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 608 · function

```
FVulkanKHRSynchronization2::FVulkanKHRSynchronization2(FVulkanDevice * InDevice)
```

AST · строки 608–612

```
609 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_SYNCHRONIZATION_2_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
611 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowSync2BarriersCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598368"></a>

## FVulkanKHRSynchronization2::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 614 · function

```
void FVulkanKHRSynchronization2::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 614–618

```
616 Вызывает ZeroVulkanStruct(Synchronization2Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES)
617 Вызывает AddToPNext(PhysicalDeviceFeatures2, Synchronization2Features)
```

<a id="sym-1598369"></a>

## FVulkanKHRSynchronization2::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 620 · function

```
void FVulkanKHRSynchronization2::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 620–624

```
622 Записывает в bRequirementsPassed значение (Synchronization2Features.synchronization2 == VK_TRUE)
623 Записывает в ExtensionFlags.HasKHRSynchronization2 значение bRequirementsPassed
```

<a id="sym-1598370"></a>

## FVulkanKHRSynchronization2::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 626 · function

```
void FVulkanKHRSynchronization2::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 626–632

```
628 Если (bRequirementsPassed)
630   Вызывает AddToPNext(DeviceCreateInfo, Synchronization2Features)
```

<a id="sym-1598371"></a>

## FVulkanKHRMultiviewExtension::FVulkanKHRMultiviewExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 645 · function

```
FVulkanKHRMultiviewExtension::FVulkanKHRMultiviewExtension(FVulkanDevice * InDevice)
```

AST · строки 645–647

```
646 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_MULTIVIEW_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_1)
647 Пустое тело функции.
```

<a id="sym-1598372"></a>

## FVulkanKHRMultiviewExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 649 · function

```
void FVulkanKHRMultiviewExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 649–653

```
651 Вызывает ZeroVulkanStruct(DeviceMultiviewFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_FEATURES)
652 Вызывает AddToPNext(PhysicalDeviceFeatures2, DeviceMultiviewFeatures)
```

<a id="sym-1598373"></a>

## FVulkanKHRMultiviewExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 655 · function

```
void FVulkanKHRMultiviewExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 655–659

```
657 Записывает в bRequirementsPassed значение (DeviceMultiviewFeatures.multiview == VK_TRUE)
658 Записывает в ExtensionFlags.HasKHRMultiview значение bRequirementsPassed
```

<a id="sym-1598374"></a>

## FVulkanKHRMultiviewExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 661 · function

```
void FVulkanKHRMultiviewExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 661–667

```
663 Если (bRequirementsPassed)
665   Вызывает AddToPNext(DeviceCreateInfo, DeviceMultiviewFeatures)
```

<a id="sym-1598375"></a>

## FVulkanEXTScalarBlockLayoutExtension::FVulkanEXTScalarBlockLayoutExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 680 · function

```
FVulkanEXTScalarBlockLayoutExtension::FVulkanEXTScalarBlockLayoutExtension(FVulkanDevice * InDevice)
```

AST · строки 680–682

```
681 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_SCALAR_BLOCK_LAYOUT_EXTENSION_NAME, VULKAN_SUPPORTS_SCALAR_BLOCK_LAYOUT, VK_API_VERSION_1_2)
682 Пустое тело функции.
```

<a id="sym-1598376"></a>

## FVulkanEXTScalarBlockLayoutExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 684 · function

```
void FVulkanEXTScalarBlockLayoutExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 684–688

```
686 Вызывает ZeroVulkanStruct(ScalarBlockLayoutFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCALAR_BLOCK_LAYOUT_FEATURES_EXT)
687 Вызывает AddToPNext(PhysicalDeviceFeatures2, ScalarBlockLayoutFeatures)
```

<a id="sym-1598377"></a>

## FVulkanEXTScalarBlockLayoutExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 690 · function

```
void FVulkanEXTScalarBlockLayoutExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 690–694

```
692 Записывает в bRequirementsPassed значение (ScalarBlockLayoutFeatures.scalarBlockLayout == VK_TRUE)
693 Записывает в ExtensionFlags.HasEXTScalarBlockLayout значение bRequirementsPassed
```

<a id="sym-1598378"></a>

## FVulkanEXTScalarBlockLayoutExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 696 · function

```
void FVulkanEXTScalarBlockLayoutExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 696–702

```
698 Если (bRequirementsPassed)
700   Вызывает AddToPNext(DeviceCreateInfo, ScalarBlockLayoutFeatures)
```

<a id="sym-1598379"></a>

## FVulkanEXTDescriptorIndexingExtension::FVulkanEXTDescriptorIndexingExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 715 · function

```
FVulkanEXTDescriptorIndexingExtension::FVulkanEXTDescriptorIndexingExtension(FVulkanDevice * InDevice)
```

AST · строки 715–717

```
716 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DESCRIPTOR_INDEXING_EXTENSION_NAME, VULKAN_SUPPORTS_DESCRIPTOR_INDEXING, VK_API_VERSION_1_2)
717 Пустое тело функции.
```

<a id="sym-1598380"></a>

## FVulkanEXTDescriptorIndexingExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 719 · function

```
void FVulkanEXTDescriptorIndexingExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 719–723

```
721 Вызывает ZeroVulkanStruct(DescriptorIndexingFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES)
722 Вызывает AddToPNext(PhysicalDeviceFeatures2, DescriptorIndexingFeatures)
```

<a id="sym-1598381"></a>

## FVulkanEXTDescriptorIndexingExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 725 · function

```
void FVulkanEXTDescriptorIndexingExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 725–733

```
727 Записывает в bRequirementsPassed значение (DescriptorIndexingFeatures.runtimeDescriptorArray == VK_TRUE) && (DescriptorIndexingFeatures.descriptorBindingPartiallyBound == VK_TRUE) && (DescriptorIndexingFeatures.descriptorBindingUpdateUnusedWhilePending == VK_TRUE) && (DescriptorIndexingFeatures.descriptorBindingVariableDescriptorCount == VK_TRUE)
732 Записывает в ExtensionFlags.HasEXTDescriptorIndexing значение bRequirementsPassed
```

<a id="sym-1598382"></a>

## FVulkanEXTDescriptorIndexingExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 735 · function

```
void FVulkanEXTDescriptorIndexingExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 735–741

```
737 Если (bRequirementsPassed)
739   Вызывает AddToPNext(DeviceCreateInfo, DescriptorIndexingFeatures)
```

<a id="sym-1598383"></a>

## FVulkanKHRFragmentShadingRateExtension::FVulkanKHRFragmentShadingRateExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 754 · function

```
FVulkanKHRFragmentShadingRateExtension::FVulkanKHRFragmentShadingRateExtension(FVulkanDevice * InDevice)
```

AST · строки 754–762

```
755 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_FRAGMENT_SHADING_RATE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
757 Обновляет bEnabledInCode операцией &= с HardwareVariableRateShadingSupportedByPlatform(GMaxRHIShaderPlatform)
760 Объявляет — int32 VRSFormatPreference = GVulkanVariableRateShadingFormatCVar->GetInt();
761 Обновляет bEnabledInCode операцией &= с (VRSFormatPreference <= (uint8) EVulkanVariableRateShadingPreference::PreferFDM)
```

<a id="sym-1598384"></a>

## FVulkanKHRFragmentShadingRateExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 764 · function

```
void FVulkanKHRFragmentShadingRateExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 764–768

```
766 Вызывает ZeroVulkanStruct(FragmentShadingRateProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_PROPERTIES_KHR)
767 Вызывает AddToPNext(PhysicalDeviceProperties2, FragmentShadingRateProperties)
```

<a id="sym-1598385"></a>

## FVulkanKHRFragmentShadingRateExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 770 · function

```
void FVulkanKHRFragmentShadingRateExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 770–788

```
772 Записывает в ExtensionFlags.HasKHRFragmentShadingRate значение 1
774 Объявляет — VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures = GetDeviceExtensionProperties().FragmentShadingRateFeatures;
775 Записывает в GRHISupportsAttachmentVariableRateShading значение (FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE)
776 Записывает в GRHISupportsPipelineVariableRateShading значение (FragmentShadingRateFeatures.pipelineFragmentShadingRate == VK_TRUE)
778 Если (FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE)
780   Записывает в GRHIVariableRateShadingImageDataType значение VRSImage_Palette
781   Записывает в GRHIVariableRateShadingImageFormat значение PF_R8_UINT
783 Иначе
785   Записывает в GRHIVariableRateShadingImageDataType значение VRSImage_NotSupported
786   Записывает в GRHIVariableRateShadingImageFormat значение PF_Unknown
```

<a id="sym-1598386"></a>

## FVulkanKHRFragmentShadingRateExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 790 · function

```
void FVulkanKHRFragmentShadingRateExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 790–810

```
792 Объявляет — VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures = GetDeviceExtensionProperties().FragmentShadingRateFeatures;
793 Если (FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE)
795   Записывает в GRHIVariableRateShadingImageTileMinWidth значение FragmentShadingRateProperties.minFragmentShadingRateAttachmentTexelSize.width
796   Записывает в GRHIVariableRateShadingImageTileMinHeight значение FragmentShadingRateProperties.minFragmentShadingRateAttachmentTexelSize.height
797   Записывает в GRHIVariableRateShadingImageTileMaxWidth значение FragmentShadingRateProperties.maxFragmentShadingRateAttachmentTexelSize.width
798   Записывает в GRHIVariableRateShadingImageTileMaxHeight значение FragmentShadingRateProperties.maxFragmentShadingRateAttachmentTexelSize.height
800   Если (FragmentShadingRateProperties.maxFragmentSize.width >= 4 && FragmentShadingRateProperties.maxFragmentSize.height >= 4)
803     Записывает в GRHISupportsLargerVariableRateShadingSizes значение GRHISupportsPipelineVariableRateShading
808   Вызывает UE_LOGF(LogVulkanRHI, Verbose, "Image-based Variable Rate Shading supported via KHRFragmentShadingRate extension. Selected VRS tile size %u by %u pixels per VRS image texel.", GRHIVariableRateShadingImageTileMinWidth, GRHIVariableRateShadingImageTileMinHeight)
```

<a id="sym-1598387"></a>

## FVulkanKHRFragmentShadingRateExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 812 · function

```
void FVulkanKHRFragmentShadingRateExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 812–817

```
814 Объявляет — VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures = GetDeviceExtensionProperties().FragmentShadingRateFeatures;
815 Вызывает ZeroVulkanStruct(FragmentShadingRateFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_FEATURES_KHR)
816 Вызывает AddToPNext(PhysicalDeviceFeatures2, FragmentShadingRateFeatures)
```

<a id="sym-1598388"></a>

## FVulkanKHRFragmentShadingRateExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 819 · function

```
void FVulkanKHRFragmentShadingRateExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 819–826

```
821 Объявляет — VkPhysicalDeviceFragmentShadingRateFeaturesKHR& FragmentShadingRateFeatures = GetDeviceExtensionProperties().FragmentShadingRateFeatures;
822 Если (FragmentShadingRateFeatures.attachmentFragmentShadingRate == VK_TRUE || FragmentShadingRateFeatures.pipelineFragmentShadingRate == VK_TRUE)
824   Вызывает AddToPNext(DeviceCreateInfo, FragmentShadingRateFeatures)
```

<a id="sym-1598389"></a>

## FVulkanEXTFragmentDensityMapExtension::FVulkanEXTFragmentDensityMapExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 839 · function

```
FVulkanEXTFragmentDensityMapExtension::FVulkanEXTFragmentDensityMapExtension(FVulkanDevice * InDevice)
```

AST · строки 839–847

```
840 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_FRAGMENT_DENSITY_MAP_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
842 Обновляет bEnabledInCode операцией &= с HardwareVariableRateShadingSupportedByPlatform(GMaxRHIShaderPlatform)
845 Объявляет — int32 VRSFormatPreference = GVulkanVariableRateShadingFormatCVar->GetInt();
846 Обновляет bEnabledInCode операцией &= с (VRSFormatPreference >= (uint8) EVulkanVariableRateShadingPreference::PreferFDM || VRSFormatPreference == (uint8) EVulkanVariableRateShadingPreference::PreferFSR)
```

<a id="sym-1598390"></a>

## FVulkanEXTFragmentDensityMapExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 849 · function

```
void FVulkanEXTFragmentDensityMapExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 849–853

```
851 Вызывает ZeroVulkanStruct(FragmentDensityMapProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_PROPERTIES_EXT)
852 Вызывает AddToPNext(PhysicalDeviceProperties2, FragmentDensityMapProperties)
```

<a id="sym-1598391"></a>

## FVulkanEXTFragmentDensityMapExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 855 · function

```
void FVulkanEXTFragmentDensityMapExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 855–860

```
857 Объявляет — VkPhysicalDeviceFragmentDensityMapFeaturesEXT& FragmentDensityMapFeatures = GetDeviceExtensionProperties().FragmentDensityMapFeatures;
858 Записывает в bRequirementsPassed значение (FragmentDensityMapFeatures.fragmentDensityMap == VK_TRUE)
859 Записывает в ExtensionFlags.HasEXTFragmentDensityMap значение bRequirementsPassed
```

<a id="sym-1598392"></a>

## FVulkanEXTFragmentDensityMapExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 862 · function

```
void FVulkanEXTFragmentDensityMapExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 862–867

```
864 Объявляет — VkPhysicalDeviceFragmentDensityMapFeaturesEXT& FragmentDensityMapFeatures = GetDeviceExtensionProperties().FragmentDensityMapFeatures;
865 Вызывает ZeroVulkanStruct(FragmentDensityMapFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_FEATURES_EXT)
866 Вызывает AddToPNext(PhysicalDeviceFeatures2, FragmentDensityMapFeatures)
```

<a id="sym-1598393"></a>

## FVulkanEXTFragmentDensityMapExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 869 · function

```
void FVulkanEXTFragmentDensityMapExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 869–892

```
874 Если ((!GRHISupportsAttachmentVariableRateShading || (GVulkanVariableRateShadingFormatCVar->GetInt() >= (uint8) EVulkanVariableRateShadingPreference::PreferFDM)) && bRequirementsPassed)
876   Записывает в GRHISupportsAttachmentVariableRateShading значение true
882   Записывает в GRHIVariableRateShadingImageTileMinWidth значение FragmentDensityMapProperties.minFragmentDensityTexelSize.width
883   Записывает в GRHIVariableRateShadingImageTileMinHeight значение FragmentDensityMapProperties.minFragmentDensityTexelSize.height
884   Записывает в GRHIVariableRateShadingImageTileMaxWidth значение FragmentDensityMapProperties.maxFragmentDensityTexelSize.width
885   Записывает в GRHIVariableRateShadingImageTileMaxHeight значение FragmentDensityMapProperties.maxFragmentDensityTexelSize.height
887   Записывает в GRHIVariableRateShadingImageDataType значение VRSImage_Fractional
888   Записывает в GRHIVariableRateShadingImageFormat значение PF_R8G8
890   Вызывает UE_LOGF(LogVulkanRHI, Display, "Image-based Variable Rate Shading supported via EXTFragmentDensityMap extension. Selected VRS tile size %u by %u pixels per VRS image texel.", GRHIVariableRateShadingImageTileMinWidth, GRHIVariableRateShadingImageTileMinHeight)
```

<a id="sym-1598394"></a>

## FVulkanEXTFragmentDensityMapExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 894 · function

```
void FVulkanEXTFragmentDensityMapExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 894–901

```
896 Если (bRequirementsPassed)
898   Объявляет — VkPhysicalDeviceFragmentDensityMapFeaturesEXT& FragmentDensityMapFeatures = GetDeviceExtensionProperties().FragmentDensityMapFeatures;
899   Вызывает AddToPNext(DeviceCreateInfo, FragmentDensityMapFeatures)
```

<a id="sym-1598395"></a>

## FVulkanEXTFragmentDensityMap2Extension::FVulkanEXTFragmentDensityMap2Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 914 · function

```
FVulkanEXTFragmentDensityMap2Extension::FVulkanEXTFragmentDensityMap2Extension(FVulkanDevice * InDevice)
```

AST · строки 914–918

```
915 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_FRAGMENT_DENSITY_MAP_2_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
917 Обновляет bEnabledInCode операцией &= с HardwareVariableRateShadingSupportedByPlatform(GMaxRHIShaderPlatform)
```

<a id="sym-1598396"></a>

## FVulkanEXTFragmentDensityMap2Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 920 · function

```
void FVulkanEXTFragmentDensityMap2Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 920–925

```
922 Объявляет — VkPhysicalDeviceFragmentDensityMap2FeaturesEXT& FragmentDensityMap2Features = GetDeviceExtensionProperties().FragmentDensityMap2Features;
923 Вызывает ZeroVulkanStruct(FragmentDensityMap2Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_FEATURES_EXT)
924 Вызывает AddToPNext(PhysicalDeviceFeatures2, FragmentDensityMap2Features)
```

<a id="sym-1598397"></a>

## FVulkanEXTFragmentDensityMap2Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 927 · function

```
void FVulkanEXTFragmentDensityMap2Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 927–934

```
929 Объявляет — VkPhysicalDeviceFragmentDensityMap2FeaturesEXT& FragmentDensityMap2Features = GetDeviceExtensionProperties().FragmentDensityMap2Features;
930 Записывает в bRequirementsPassed значение (FragmentDensityMap2Features.fragmentDensityMapDeferred == VK_TRUE)
931 Записывает в ExtensionFlags.HasEXTFragmentDensityMap2 значение bRequirementsPassed
933 Записывает в GRHISupportsLateVariableRateShadingUpdate значение bRequirementsPassed
```

<a id="sym-1598398"></a>

## FVulkanEXTFragmentDensityMap2Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 936 · function

```
void FVulkanEXTFragmentDensityMap2Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 936–943

```
938 Если (bRequirementsPassed)
940   Объявляет — VkPhysicalDeviceFragmentDensityMap2FeaturesEXT& FragmentDensityMap2Features = GetDeviceExtensionProperties().FragmentDensityMap2Features;
941   Вызывает AddToPNext(DeviceCreateInfo, FragmentDensityMap2Features)
```

<a id="sym-1598399"></a>

## FVulkanEXTFragmentDensityMapOffsetExtension::FVulkanEXTFragmentDensityMapOffsetExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 950 · function

```
FVulkanEXTFragmentDensityMapOffsetExtension::FVulkanEXTFragmentDensityMapOffsetExtension(FVulkanDevice * InDevice)
```

AST · строки 950–955

```
951 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_FRAGMENT_DENSITY_MAP_OFFSET_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
953 Записывает в bEnabledInCode значение bEnabledInCode && HardwareVariableRateShadingSupportedByPlatform(GMaxRHIShaderPlatform) && GVulkanAllowFDMOffsetCVar.GetValueOnAnyThread()
```

<a id="sym-1598400"></a>

## FVulkanEXTFragmentDensityMapOffsetExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 957 · function

```
void FVulkanEXTFragmentDensityMapOffsetExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 957–961

```
959 Вызывает ZeroVulkanStruct(FragmentDensityMapOffsetFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_FEATURES_EXT)
960 Вызывает AddToPNext(PhysicalDeviceFeatures2, FragmentDensityMapOffsetFeatures)
```

<a id="sym-1598401"></a>

## FVulkanEXTFragmentDensityMapOffsetExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 963 · function

```
void FVulkanEXTFragmentDensityMapOffsetExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 963–967

```
965 Записывает в bRequirementsPassed значение (FragmentDensityMapOffsetFeatures.fragmentDensityMapOffset == VK_TRUE) && (ExtensionFlags.HasEXTFragmentDensityMap || ExtensionFlags.HasEXTFragmentDensityMap2)
966 Записывает в ExtensionFlags.HasEXTFragmentDensityMapOffset значение bRequirementsPassed
```

<a id="sym-1598402"></a>

## FVulkanEXTFragmentDensityMapOffsetExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 969 · function

```
void FVulkanEXTFragmentDensityMapOffsetExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 969–973

```
971 Вызывает ZeroVulkanStruct(FragmentDensityMapOffsetProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_PROPERTIES_EXT)
972 Вызывает AddToPNext(PhysicalDeviceProperties2, FragmentDensityMapOffsetProperties)
```

<a id="sym-1598403"></a>

## FVulkanEXTFragmentDensityMapOffsetExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 975 · function

```
void FVulkanEXTFragmentDensityMapOffsetExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 975–984

```
977 Если (bRequirementsPassed)
979   Записывает в GRHISupportsVariableRateShadingImageOffsets значение true
981   Записывает в GRHIVariableRateShadingImageOffsetGranularity.X значение FragmentDensityMapOffsetProperties.fragmentDensityOffsetGranularity.width
982   Записывает в GRHIVariableRateShadingImageOffsetGranularity.Y значение FragmentDensityMapOffsetProperties.fragmentDensityOffsetGranularity.height
```

<a id="sym-1598404"></a>

## FVulkanKHRFragmentShaderBarycentricExtension::FVulkanKHRFragmentShaderBarycentricExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 997 · function

```
FVulkanKHRFragmentShaderBarycentricExtension::FVulkanKHRFragmentShaderBarycentricExtension(FVulkanDevice * InDevice)
```

AST · строки 997–1000

```
998 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_FRAGMENT_SHADER_BARYCENTRIC_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
999 Пустое тело функции.
```

<a id="sym-1598405"></a>

## FVulkanKHRFragmentShaderBarycentricExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1002 · function

```
void FVulkanKHRFragmentShaderBarycentricExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1002–1007

```
1004 Объявляет — VkPhysicalDeviceFragmentShaderBarycentricPropertiesKHR& FragmentShaderBarycentricProps = GetDeviceExtensionProperties().FragmentShaderBarycentricProps;
1005 Вызывает ZeroVulkanStruct(FragmentShaderBarycentricProps, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_PROPERTIES_KHR)
1006 Вызывает AddToPNext(PhysicalDeviceProperties2, FragmentShaderBarycentricProps)
```

<a id="sym-1598406"></a>

## FVulkanKHRFragmentShaderBarycentricExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1009 · function

```
void FVulkanKHRFragmentShaderBarycentricExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1009–1013

```
1011 Вызывает ZeroVulkanStruct(FragmentShaderBarycentricFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_FEATURES_KHR)
1012 Вызывает AddToPNext(PhysicalDeviceFeatures2, FragmentShaderBarycentricFeatures)
```

<a id="sym-1598407"></a>

## FVulkanKHRFragmentShaderBarycentricExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1015 · function

```
void FVulkanKHRFragmentShaderBarycentricExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1015–1022

```
1017 Записывает в bRequirementsPassed значение (FragmentShaderBarycentricFeatures.fragmentShaderBarycentric == VK_TRUE)
1020 Записывает в ExtensionFlags.HasKHRFragmentShaderBarycentric значение bRequirementsPassed
1021 Записывает в GRHIGlobals.SupportsBarycentricsSemantic значение bRequirementsPassed
```

<a id="sym-1598408"></a>

## FVulkanKHRFragmentShaderBarycentricExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1024 · function

```
void FVulkanKHRFragmentShaderBarycentricExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1024–1028

```
1026 Объявляет — VkPhysicalDeviceFragmentShaderBarycentricPropertiesKHR& FragmentShaderBarycentricProps = GetDeviceExtensionProperties().FragmentShaderBarycentricProps;
```

<a id="sym-1598409"></a>

## FVulkanKHRFragmentShaderBarycentricExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1030 · function

```
void FVulkanKHRFragmentShaderBarycentricExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1030–1038

```
1034 Если (bRequirementsPassed)
1036   Вызывает AddToPNext(DeviceCreateInfo, FragmentShaderBarycentricFeatures)
```

<a id="sym-1598410"></a>

## FVulkanKHRComputeShaderDerivatives::FVulkanKHRComputeShaderDerivatives

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1050 · function

```
FVulkanKHRComputeShaderDerivatives::FVulkanKHRComputeShaderDerivatives(FVulkanDevice * InDevice)
```

AST · строки 1050–1053

```
1051 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_COMPUTE_SHADER_DERIVATIVES_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1052 Пустое тело функции.
```

<a id="sym-1598411"></a>

## FVulkanKHRComputeShaderDerivatives::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1055 · function

```
void FVulkanKHRComputeShaderDerivatives::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1055–1060

```
1057 Объявляет — VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR& ComputeShaderDerivativesFeatures = GetDeviceExtensionProperties().ComputeShaderDerivativesFeatures;
1058 Вызывает ZeroVulkanStruct(ComputeShaderDerivativesFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_FEATURES_KHR)
1059 Вызывает AddToPNext(PhysicalDeviceFeatures2, ComputeShaderDerivativesFeatures)
```

<a id="sym-1598412"></a>

## FVulkanKHRComputeShaderDerivatives::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1062 · function

```
void FVulkanKHRComputeShaderDerivatives::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1062–1067

```
1064 Объявляет — VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR& ComputeShaderDerivativesFeatures = GetDeviceExtensionProperties().ComputeShaderDerivativesFeatures;
1065 Записывает в bRequirementsPassed значение (ComputeShaderDerivativesFeatures.computeDerivativeGroupLinear == VK_TRUE)
```

<a id="sym-1598413"></a>

## FVulkanKHRComputeShaderDerivatives::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1069 · function

```
void FVulkanKHRComputeShaderDerivatives::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1069–1076

```
1071 Если (bRequirementsPassed)
1073   Объявляет — VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR& ComputeShaderDerivativesFeatures = GetDeviceExtensionProperties().ComputeShaderDerivativesFeatures;
1074   Вызывает AddToPNext(DeviceCreateInfo, ComputeShaderDerivativesFeatures)
```

<a id="sym-1598414"></a>

## FVulkanKHRGetMemoryRequirements2Extension::FVulkanKHRGetMemoryRequirements2Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1086 · function

```
FVulkanKHRGetMemoryRequirements2Extension::FVulkanKHRGetMemoryRequirements2Extension(FVulkanDevice * InDevice)
```

AST · строки 1086–1088

```
1087 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_GET_MEMORY_REQUIREMENTS_2_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_1)
1088 Пустое тело функции.
```

<a id="sym-1598415"></a>

## FVulkanKHRBufferDeviceAddressExtension::FVulkanKHRBufferDeviceAddressExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1098 · function

```
FVulkanKHRBufferDeviceAddressExtension::FVulkanKHRBufferDeviceAddressExtension(FVulkanDevice * InDevice)
```

AST · строки 1098–1099

```
1099 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_BUFFER_DEVICE_ADDRESS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2)
1099 Пустое тело функции.
```

<a id="sym-1598416"></a>

## FVulkanKHRBufferDeviceAddressExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1101 · function

```
void FVulkanKHRBufferDeviceAddressExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1101–1105

```
1103 Вызывает ZeroVulkanStruct(BufferDeviceAddressFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES)
1104 Вызывает AddToPNext(PhysicalDeviceFeatures2, BufferDeviceAddressFeatures)
```

<a id="sym-1598417"></a>

## FVulkanKHRBufferDeviceAddressExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1107 · function

```
void FVulkanKHRBufferDeviceAddressExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1107–1111

```
1109 Записывает в bRequirementsPassed значение (BufferDeviceAddressFeatures.bufferDeviceAddress == VK_TRUE)
1110 Записывает в ExtensionFlags.HasBufferDeviceAddress значение bRequirementsPassed
```

<a id="sym-1598418"></a>

## FVulkanKHRBufferDeviceAddressExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1113 · function

```
void FVulkanKHRBufferDeviceAddressExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1113–1119

```
1115 Если (bRequirementsPassed)
1117   Вызывает AddToPNext(DeviceCreateInfo, BufferDeviceAddressFeatures)
```

<a id="sym-1598419"></a>

## FVulkanKHRAccelerationStructureExtension::FVulkanKHRAccelerationStructureExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1132 · function

```
FVulkanKHRAccelerationStructureExtension::FVulkanKHRAccelerationStructureExtension(FVulkanDevice * InDevice)
```

AST · строки 1132–1136

```
1133 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_ACCELERATION_STRUCTURE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1135 Записывает в bEnabledInCode значение bEnabledInCode && GVulkanRayTracingCVar.GetValueOnAnyThread() && !FParse::Param(FCommandLine::Get(), TEXT("noraytracing"))
```

<a id="sym-1598420"></a>

## FVulkanKHRAccelerationStructureExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1138 · function

```
void FVulkanKHRAccelerationStructureExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1138–1142

```
1140 Вызывает ZeroVulkanStruct(AccelerationStructureFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR)
1141 Вызывает AddToPNext(PhysicalDeviceFeatures2, AccelerationStructureFeatures)
```

<a id="sym-1598421"></a>

## FVulkanKHRAccelerationStructureExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1144 · function

```
void FVulkanKHRAccelerationStructureExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1144–1150

```
1146 Записывает в bRequirementsPassed значение (AccelerationStructureFeatures.accelerationStructure == VK_TRUE) && (AccelerationStructureFeatures.descriptorBindingAccelerationStructureUpdateAfterBind == VK_TRUE)
1149 Записывает в ExtensionFlags.HasAccelerationStructure значение bRequirementsPassed
```

<a id="sym-1598422"></a>

## FVulkanKHRAccelerationStructureExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1152 · function

```
void FVulkanKHRAccelerationStructureExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1152–1157

```
1154 Объявляет — VkPhysicalDeviceAccelerationStructurePropertiesKHR& AccelerationStructure = GetDeviceExtensionProperties().AccelerationStructureProps;
1155 Вызывает ZeroVulkanStruct(AccelerationStructure, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR)
1156 Вызывает AddToPNext(PhysicalDeviceProperties2, AccelerationStructure)
```

<a id="sym-1598423"></a>

## FVulkanKHRAccelerationStructureExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1159 · function

```
void FVulkanKHRAccelerationStructureExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1159–1165

```
1161 Если (bRequirementsPassed)
1163   Вызывает AddToPNext(DeviceCreateInfo, AccelerationStructureFeatures)
```

<a id="sym-1598424"></a>

## FVulkanKHRRayTracingPipelineExtension::FVulkanKHRRayTracingPipelineExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1178 · function

```
FVulkanKHRRayTracingPipelineExtension::FVulkanKHRRayTracingPipelineExtension(FVulkanDevice * InDevice)
```

AST · строки 1178–1182

```
1179 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_RAY_TRACING_PIPELINE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1181 Записывает в bEnabledInCode значение bEnabledInCode && GVulkanRayTracingCVar.GetValueOnAnyThread() && !FParse::Param(FCommandLine::Get(), TEXT("noraytracing"))
```

<a id="sym-1598425"></a>

## FVulkanKHRRayTracingPipelineExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1184 · function

```
void FVulkanKHRRayTracingPipelineExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1184–1188

```
1186 Вызывает ZeroVulkanStruct(RayTracingPipelineFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_FEATURES_KHR)
1187 Вызывает AddToPNext(PhysicalDeviceFeatures2, RayTracingPipelineFeatures)
```

<a id="sym-1598426"></a>

## FVulkanKHRRayTracingPipelineExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1190 · function

```
void FVulkanKHRRayTracingPipelineExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1190–1196

```
1192 Записывает в bRequirementsPassed значение (RayTracingPipelineFeatures.rayTracingPipeline == VK_TRUE) && (RayTracingPipelineFeatures.rayTraversalPrimitiveCulling == VK_TRUE)
1195 Записывает в ExtensionFlags.HasRayTracingPipeline значение bRequirementsPassed
```

<a id="sym-1598427"></a>

## FVulkanKHRRayTracingPipelineExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1198 · function

```
void FVulkanKHRRayTracingPipelineExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1198–1203

```
1200 Объявляет — VkPhysicalDeviceRayTracingPipelinePropertiesKHR& RayTracingPipeline = GetDeviceExtensionProperties().RayTracingPipelineProps;
1201 Вызывает ZeroVulkanStruct(RayTracingPipeline, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_PROPERTIES_KHR)
1202 Вызывает AddToPNext(PhysicalDeviceProperties2, RayTracingPipeline)
```

<a id="sym-1598428"></a>

## FVulkanKHRRayTracingPipelineExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1205 · function

```
void FVulkanKHRRayTracingPipelineExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1205–1213

```
1207 Если (bRequirementsPassed)
1209   Вызывает AddToPNext(DeviceCreateInfo, RayTracingPipelineFeatures)
1211   Записывает в GRHISupportsRayTracingDispatchIndirect значение (RayTracingPipelineFeatures.rayTracingPipelineTraceRaysIndirect == VK_TRUE)
```

<a id="sym-1598429"></a>

## FVulkanKHRRayQueryExtension::FVulkanKHRRayQueryExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1226 · function

```
FVulkanKHRRayQueryExtension::FVulkanKHRRayQueryExtension(FVulkanDevice * InDevice)
```

AST · строки 1226–1230

```
1227 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_RAY_QUERY_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1229 Записывает в bEnabledInCode значение bEnabledInCode && GVulkanRayTracingCVar.GetValueOnAnyThread() && !FParse::Param(FCommandLine::Get(), TEXT("noraytracing"))
```

<a id="sym-1598430"></a>

## FVulkanKHRRayQueryExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1232 · function

```
void FVulkanKHRRayQueryExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1232–1236

```
1234 Вызывает ZeroVulkanStruct(RayQueryFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR)
1235 Вызывает AddToPNext(PhysicalDeviceFeatures2, RayQueryFeatures)
```

<a id="sym-1598431"></a>

## FVulkanKHRRayQueryExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1238 · function

```
void FVulkanKHRRayQueryExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1238–1242

```
1240 Записывает в bRequirementsPassed значение (RayQueryFeatures.rayQuery == VK_TRUE)
1241 Записывает в ExtensionFlags.HasRayQuery значение bRequirementsPassed
```

<a id="sym-1598432"></a>

## FVulkanKHRRayQueryExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1244 · function

```
void FVulkanKHRRayQueryExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1244–1250

```
1246 Если (bRequirementsPassed)
1248   Вызывает AddToPNext(DeviceCreateInfo, RayQueryFeatures)
```

<a id="sym-1598433"></a>

## FVulkanKHRRayTracingPositionFetchExtension::FVulkanKHRRayTracingPositionFetchExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1262 · function

```
FVulkanKHRRayTracingPositionFetchExtension::FVulkanKHRRayTracingPositionFetchExtension(FVulkanDevice * InDevice)
```

AST · строки 1262–1266

```
1263 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_RAY_TRACING_POSITION_FETCH_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1265 Записывает в bEnabledInCode значение bEnabledInCode && GVulkanRayTracingCVar.GetValueOnAnyThread() && !FParse::Param(FCommandLine::Get(), TEXT("noraytracing"))
```

<a id="sym-1598434"></a>

## FVulkanKHRRayTracingPositionFetchExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1268 · function

```
void FVulkanKHRRayTracingPositionFetchExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1268–1272

```
1270 Вызывает ZeroVulkanStruct(RayTracingPositionFetchFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR)
1271 Вызывает AddToPNext(PhysicalDeviceFeatures2, RayTracingPositionFetchFeatures)
```

<a id="sym-1598435"></a>

## FVulkanKHRRayTracingPositionFetchExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1274 · function

```
void FVulkanKHRRayTracingPositionFetchExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1274–1277

```
1276 Записывает в bRequirementsPassed значение (RayTracingPositionFetchFeatures.rayTracingPositionFetch == VK_TRUE)
```

<a id="sym-1598436"></a>

## FVulkanKHRRayTracingPositionFetchExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1279 · function

```
void FVulkanKHRRayTracingPositionFetchExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1279–1285

```
1281 Если (bRequirementsPassed)
1283   Вызывает AddToPNext(DeviceCreateInfo, RayTracingPositionFetchFeatures)
```

<a id="sym-1598437"></a>

## FVulkanKHRTimelineSemaphoreExtension::FVulkanKHRTimelineSemaphoreExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1296 · function

```
FVulkanKHRTimelineSemaphoreExtension::FVulkanKHRTimelineSemaphoreExtension(FVulkanDevice * InDevice)
```

AST · строки 1296–1299

```
1297 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_TIMELINE_SEMAPHORE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2)
1298 Пустое тело функции.
```

<a id="sym-1598438"></a>

## FVulkanKHRTimelineSemaphoreExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1301 · function

```
void FVulkanKHRTimelineSemaphoreExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1301–1305

```
1303 Вызывает ZeroVulkanStruct(TimelineSemaphoreFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES)
1304 Вызывает AddToPNext(PhysicalDeviceFeatures2, TimelineSemaphoreFeatures)
```

<a id="sym-1598439"></a>

## FVulkanKHRTimelineSemaphoreExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1307 · function

```
void FVulkanKHRTimelineSemaphoreExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1307–1311

```
1309 Записывает в bRequirementsPassed значение (TimelineSemaphoreFeatures.timelineSemaphore == VK_TRUE)
1310 Записывает в ExtensionFlags.HasKHRTimelineSemaphore значение bRequirementsPassed
```

<a id="sym-1598440"></a>

## FVulkanKHRTimelineSemaphoreExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1313 · function

```
void FVulkanKHRTimelineSemaphoreExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1313–1319

```
1315 Если (bRequirementsPassed)
1317   Вызывает AddToPNext(DeviceCreateInfo, TimelineSemaphoreFeatures)
```

<a id="sym-1598441"></a>

## FVulkanEXTMeshShaderExtension::FVulkanEXTMeshShaderExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1331 · function

```
FVulkanEXTMeshShaderExtension::FVulkanEXTMeshShaderExtension(FVulkanDevice * InDevice)
```

AST · строки 1331–1334

```
1332 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_MESH_SHADER_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1333 Пустое тело функции.
```

<a id="sym-1598442"></a>

## FVulkanEXTMeshShaderExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1336 · function

```
void FVulkanEXTMeshShaderExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1336–1340

```
1338 Вызывает ZeroVulkanStruct(MeshShaderFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_EXT)
1339 Вызывает AddToPNext(PhysicalDeviceFeatures2, MeshShaderFeatures)
```

<a id="sym-1598443"></a>

## FVulkanEXTMeshShaderExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1342 · function

```
void FVulkanEXTMeshShaderExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1342–1346

```
1344 Записывает в bRequirementsPassed значение (MeshShaderFeatures.meshShader == VK_TRUE) && (MeshShaderFeatures.multiviewMeshShader == VK_TRUE)
1345 Записывает в ExtensionFlags.HasEXTMeshShader значение bRequirementsPassed
```

<a id="sym-1598444"></a>

## FVulkanEXTMeshShaderExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1348 · function

```
void FVulkanEXTMeshShaderExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1348–1353

```
1350 Объявляет — VkPhysicalDeviceMeshShaderPropertiesEXT& MeshShaderProperties = GetDeviceExtensionProperties().MeshShaderProperties;
1351 Вызывает ZeroVulkanStruct(MeshShaderProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_EXT)
1352 Вызывает AddToPNext(PhysicalDeviceProperties2, MeshShaderProperties)
```

<a id="sym-1598445"></a>

## FVulkanEXTMeshShaderExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1355 · function

```
void FVulkanEXTMeshShaderExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1355–1366

```
1357 Если (bRequirementsPassed)
1359   Если (!GetDeviceExtensionProperties().FragmentShadingRateFeatures.primitiveFragmentShadingRate)
1361     Записывает в MeshShaderFeatures.primitiveFragmentShadingRateMeshShader значение VK_FALSE
1364   Вызывает AddToPNext(DeviceCreateInfo, MeshShaderFeatures)
```

<a id="sym-1598446"></a>

## FVulkanAMDBufferMarkerExtension::FVulkanAMDBufferMarkerExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1378 · function

```
FVulkanAMDBufferMarkerExtension::FVulkanAMDBufferMarkerExtension(FVulkanDevice * InDevice)
```

AST · строки 1378–1382

```
1379 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_AMD_BUFFER_MARKER_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1381 Записывает в bEnabledInCode значение bEnabledInCode && UE::RHI::UseGPUCrashBreadcrumbs() && UE::RHICore::AllowVendorDevice()
```

<a id="sym-1598447"></a>

## FVulkanAMDBufferMarkerExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1384 · function

```
void FVulkanAMDBufferMarkerExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

Выполняет присваивание ExtensionFlags.HasAMDBufferMarker из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1384–1387

```
1386 Записывает в ExtensionFlags.HasAMDBufferMarker значение 1
```

<a id="sym-1598448"></a>

## FVulkanNVDeviceDiagnosticCheckpointsExtension::FVulkanNVDeviceDiagnosticCheckpointsExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1397 · function

```
FVulkanNVDeviceDiagnosticCheckpointsExtension::FVulkanNVDeviceDiagnosticCheckpointsExtension(FVulkanDevice * InDevice)
```

AST · строки 1397–1401

```
1398 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1400 Записывает в bEnabledInCode значение bEnabledInCode && UE::RHI::UseGPUCrashDebugging() && UE::RHICore::AllowVendorDevice()
```

<a id="sym-1598449"></a>

## FVulkanNVDeviceDiagnosticCheckpointsExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1403 · function

```
void FVulkanNVDeviceDiagnosticCheckpointsExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

Выполняет присваивание ExtensionFlags.HasNVDiagnosticCheckpoints из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1403–1406

```
1405 Записывает в ExtensionFlags.HasNVDiagnosticCheckpoints значение 1
```

<a id="sym-1598450"></a>

## FVulkanNVDeviceDiagnosticConfigExtension::FVulkanNVDeviceDiagnosticConfigExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1416 · function

```
FVulkanNVDeviceDiagnosticConfigExtension::FVulkanNVDeviceDiagnosticConfigExtension(FVulkanDevice * InDevice)
```

AST · строки 1416–1420

```
1417 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_NV_DEVICE_DIAGNOSTICS_CONFIG_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1419 Записывает в bEnabledInCode значение bEnabledInCode && UE::RHI::UseGPUCrashDebugging() && UE::RHICore::AllowVendorDevice()
```

<a id="sym-1598451"></a>

## FVulkanNVDeviceDiagnosticConfigExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1423 · function

```
void FVulkanNVDeviceDiagnosticConfigExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1423–1427

```
1425 Вызывает ZeroVulkanStruct(DeviceDiagnosticsConfigFeaturesNV, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DIAGNOSTICS_CONFIG_FEATURES_NV)
1426 Вызывает AddToPNext(PhysicalDeviceFeatures2, DeviceDiagnosticsConfigFeaturesNV)
```

<a id="sym-1598452"></a>

## FVulkanNVDeviceDiagnosticConfigExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1429 · function

```
void FVulkanNVDeviceDiagnosticConfigExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1429–1433

```
1431 Записывает в bRequirementsPassed значение (DeviceDiagnosticsConfigFeaturesNV.diagnosticsConfig == VK_TRUE)
1432 Записывает в ExtensionFlags.HasNVDeviceDiagnosticConfig значение bRequirementsPassed
```

<a id="sym-1598453"></a>

## FVulkanNVDeviceDiagnosticConfigExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1435 · function

```
void FVulkanNVDeviceDiagnosticConfigExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1435–1452

```
1437 Если (bRequirementsPassed)
1439   Вызывает AddToPNext(DeviceCreateInfo, DeviceDiagnosticsConfigFeaturesNV)
1441   Вызывает ZeroVulkanStruct(DeviceDiagnosticsConfigCreateInfoNV, VK_STRUCTURE_TYPE_DEVICE_DIAGNOSTICS_CONFIG_CREATE_INFO_NV)
1442   Записывает в DeviceDiagnosticsConfigCreateInfoNV.flags значение VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_SHADER_DEBUG_INFO_BIT_NV | VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_RESOURCE_TRACKING_BIT_NV | VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_AUTOMATIC_CHECKPOINTS_BIT_NV
1443   Вызывает AddToPNext(DeviceCreateInfo, DeviceDiagnosticsConfigCreateInfoNV)
1445   Ветка препроцессора — #if NV_AFTERMATH
1446     Вызывает UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation()
1448     Объявляет — extern void AftermathLateAssociate(float TimeLimitSeconds, uint32 FrameLimit);
1449     Вызывает UE::RHICore::Nvidia::Aftermath::SetLateShaderAssociateCallback(AftermathLateAssociate)
```

<a id="sym-1598454"></a>

## FVulkanNVRayTracingValidationExtension::FVulkanNVRayTracingValidationExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1464 · function

```
FVulkanNVRayTracingValidationExtension::FVulkanNVRayTracingValidationExtension(FVulkanDevice * InDevice)
```

AST · строки 1464–1472

```
1465 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_NV_RAY_TRACING_VALIDATION_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1467 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
1468   Записывает в bEnabledInCode значение bEnabledInCode && (GValidationCvar.GetValueOnAnyThread() > 0) && UE::RHICore::AllowVendorDevice()
1469   Ветка препроцессора — #else
1470     Записывает в bEnabledInCode значение false
```

<a id="sym-1598455"></a>

## FVulkanNVRayTracingValidationExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1474 · function

```
void FVulkanNVRayTracingValidationExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1474–1478

```
1476 Вызывает ZeroVulkanStruct(RayTracingValidationFeaturesNV, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_VALIDATION_FEATURES_NV)
1477 Вызывает AddToPNext(PhysicalDeviceFeatures2, RayTracingValidationFeaturesNV)
```

<a id="sym-1598456"></a>

## FVulkanNVRayTracingValidationExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1480 · function

```
void FVulkanNVRayTracingValidationExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1480–1483

```
1482 Записывает в bRequirementsPassed значение (RayTracingValidationFeaturesNV.rayTracingValidation == VK_TRUE)
```

<a id="sym-1598457"></a>

## FVulkanNVRayTracingValidationExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1485 · function

```
void FVulkanNVRayTracingValidationExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1485–1491

```
1487 Если (bRequirementsPassed)
1489   Вызывает AddToPNext(DeviceCreateInfo, RayTracingValidationFeaturesNV)
```

<a id="sym-1598458"></a>

## FVulkanNVRayTracingLinearSweptSphereExtension::FVulkanNVRayTracingLinearSweptSphereExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1502 · function

```
FVulkanNVRayTracingLinearSweptSphereExtension::FVulkanNVRayTracingLinearSweptSphereExtension(FVulkanDevice * InDevice)
```

AST · строки 1502–1506

```
1503 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_NV_RAY_TRACING_LINEAR_SWEPT_SPHERES_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1505 Записывает в bEnabledInCode значение bEnabledInCode && UE::RHICore::AllowVendorDevice()
```

<a id="sym-1598459"></a>

## FVulkanNVRayTracingLinearSweptSphereExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1508 · function

```
void FVulkanNVRayTracingLinearSweptSphereExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1508–1512

```
1510 Вызывает ZeroVulkanStruct(LinearSweptSphereFeaturesNV, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_LINEAR_SWEPT_SPHERES_FEATURES_NV)
1511 Вызывает AddToPNext(PhysicalDeviceFeatures2, LinearSweptSphereFeaturesNV)
```

<a id="sym-1598460"></a>

## FVulkanNVRayTracingLinearSweptSphereExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1514 · function

```
void FVulkanNVRayTracingLinearSweptSphereExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1514–1517

```
1516 Записывает в bRequirementsPassed значение (LinearSweptSphereFeaturesNV.linearSweptSpheres == VK_TRUE)
```

<a id="sym-1598461"></a>

## FVulkanNVRayTracingLinearSweptSphereExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1519 · function

```
void FVulkanNVRayTracingLinearSweptSphereExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1519–1528

```
1521 Записывает в GRHIGlobals.RayTracing.SupportsLinearSweptSpheres значение false
1522 Если (bRequirementsPassed)
1524   Вызывает AddToPNext(DeviceCreateInfo, LinearSweptSphereFeaturesNV)
1526   Записывает в GRHIGlobals.RayTracing.SupportsLinearSweptSpheres значение (LinearSweptSphereFeaturesNV.linearSweptSpheres == VK_TRUE)
```

<a id="sym-1598462"></a>

## FVulkanEXTDeviceFaultExtension::FVulkanEXTDeviceFaultExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1539 · function

```
FVulkanEXTDeviceFaultExtension::FVulkanEXTDeviceFaultExtension(FVulkanDevice * InDevice)
```

AST · строки 1539–1542

```
1540 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DEVICE_FAULT_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1541 Пустое тело функции.
```

<a id="sym-1598463"></a>

## FVulkanEXTDeviceFaultExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1544 · function

```
void FVulkanEXTDeviceFaultExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1544–1548

```
1546 Вызывает ZeroVulkanStruct(DeviceFaultFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_EXT)
1547 Вызывает AddToPNext(PhysicalDeviceFeatures2, DeviceFaultFeatures)
```

<a id="sym-1598464"></a>

## FVulkanEXTDeviceFaultExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1550 · function

```
void FVulkanEXTDeviceFaultExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1550–1554

```
1552 Записывает в bRequirementsPassed значение (DeviceFaultFeatures.deviceFault == VK_TRUE)
1553 Записывает в ExtensionFlags.HasEXTDeviceFault значение bRequirementsPassed
```

<a id="sym-1598465"></a>

## FVulkanEXTDeviceFaultExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1556 · function

```
void FVulkanEXTDeviceFaultExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1556–1562

```
1558 Если (bRequirementsPassed)
1560   Вызывает AddToPNext(DeviceCreateInfo, DeviceFaultFeatures)
```

<a id="sym-1598466"></a>

## FVulkanEXTDeviceAddressBindingReportExtension::FVulkanEXTDeviceAddressBindingReportExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1573 · function

```
FVulkanEXTDeviceAddressBindingReportExtension::FVulkanEXTDeviceAddressBindingReportExtension(FVulkanDevice * InDevice)
```

AST · строки 1573–1577

```
1574 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DEVICE_ADDRESS_BINDING_REPORT_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1576 Записывает в bEnabledInCode значение bEnabledInCode && UE::RHI::UseGPUCrashDebugging() && GVulkanAllowAddressBindingReport.GetValueOnAnyThread()
```

<a id="sym-1598467"></a>

## FVulkanEXTDeviceAddressBindingReportExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1579 · function

```
void FVulkanEXTDeviceAddressBindingReportExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1579–1583

```
1581 Вызывает ZeroVulkanStruct(DeviceAddressBindingReportFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ADDRESS_BINDING_REPORT_FEATURES_EXT)
1582 Вызывает AddToPNext(PhysicalDeviceFeatures2, DeviceAddressBindingReportFeatures)
```

<a id="sym-1598468"></a>

## FVulkanEXTDeviceAddressBindingReportExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1585 · function

```
void FVulkanEXTDeviceAddressBindingReportExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1585–1589

```
1587 Записывает в bRequirementsPassed значение (DeviceAddressBindingReportFeatures.reportAddressBinding == VK_TRUE)
1588 Записывает в ExtensionFlags.HasEXTDeviceAddressBindingReport значение bRequirementsPassed
```

<a id="sym-1598469"></a>

## FVulkanEXTDeviceAddressBindingReportExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1591 · function

```
void FVulkanEXTDeviceAddressBindingReportExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1591–1597

```
1593 Если (bRequirementsPassed)
1595   Вызывает AddToPNext(DeviceCreateInfo, DeviceAddressBindingReportFeatures)
```

<a id="sym-1598470"></a>

## FVulkanEXTHostQueryResetExtension::FVulkanEXTHostQueryResetExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1608 · function

```
FVulkanEXTHostQueryResetExtension::FVulkanEXTHostQueryResetExtension(FVulkanDevice * InDevice)
```

AST · строки 1608–1612

```
1609 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_HOST_QUERY_RESET_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2)
1611 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowHostQueryResetCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598471"></a>

## FVulkanEXTHostQueryResetExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1614 · function

```
void FVulkanEXTHostQueryResetExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1614–1618

```
1616 Вызывает ZeroVulkanStruct(HostQueryResetFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_QUERY_RESET_FEATURES)
1617 Вызывает AddToPNext(PhysicalDeviceFeatures2, HostQueryResetFeatures)
```

<a id="sym-1598472"></a>

## FVulkanEXTHostQueryResetExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1620 · function

```
void FVulkanEXTHostQueryResetExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1620–1624

```
1622 Записывает в bRequirementsPassed значение (HostQueryResetFeatures.hostQueryReset == VK_TRUE)
1623 Записывает в ExtensionFlags.HasEXTHostQueryReset значение bRequirementsPassed
```

<a id="sym-1598473"></a>

## FVulkanEXTHostQueryResetExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1626 · function

```
void FVulkanEXTHostQueryResetExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1626–1632

```
1628 Если (bRequirementsPassed)
1630   Вызывает AddToPNext(DeviceCreateInfo, HostQueryResetFeatures)
```

<a id="sym-1598474"></a>

## FVulkanEXTSubgroupSizeControlExtension::FVulkanEXTSubgroupSizeControlExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1643 · function

```
FVulkanEXTSubgroupSizeControlExtension::FVulkanEXTSubgroupSizeControlExtension(FVulkanDevice * InDevice)
```

AST · строки 1643–1646

```
1644 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_SUBGROUP_SIZE_CONTROL_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
1645 Пустое тело функции.
```

<a id="sym-1598475"></a>

## FVulkanEXTSubgroupSizeControlExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1648 · function

```
void FVulkanEXTSubgroupSizeControlExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1648–1652

```
1650 Вызывает ZeroVulkanStruct(SubgroupSizeControlFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_FEATURES)
1651 Вызывает AddToPNext(PhysicalDeviceFeatures2, SubgroupSizeControlFeatures)
```

<a id="sym-1598476"></a>

## FVulkanEXTSubgroupSizeControlExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1654 · function

```
void FVulkanEXTSubgroupSizeControlExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1654–1658

```
1656 Записывает в bRequirementsPassed значение (SubgroupSizeControlFeatures.subgroupSizeControl == VK_TRUE)
1657 Записывает в ExtensionFlags.HasEXTSubgroupSizeControl значение bRequirementsPassed
```

<a id="sym-1598477"></a>

## FVulkanEXTSubgroupSizeControlExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1660 · function

```
void FVulkanEXTSubgroupSizeControlExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1660–1668

```
1662 Если (bRequirementsPassed)
1664   Объявляет — VkPhysicalDeviceSubgroupSizeControlPropertiesEXT& SubgroupSizeControlProperties = GetDeviceExtensionProperties().SubgroupSizeControlProperties;
1665   Вызывает ZeroVulkanStruct(SubgroupSizeControlProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES)
1666   Вызывает AddToPNext(PhysicalDeviceProperties2, SubgroupSizeControlProperties)
```

<a id="sym-1598478"></a>

## FVulkanEXTSubgroupSizeControlExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1670 · function

```
void FVulkanEXTSubgroupSizeControlExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1670–1681

```
1672 Если (bRequirementsPassed)
1674   Объявляет — VkPhysicalDeviceSubgroupSizeControlPropertiesEXT& SubgroupSizeControlProperties = GetDeviceExtensionProperties().SubgroupSizeControlProperties;
1676   Записывает в GRHIMinimumWaveSize значение SubgroupSizeControlProperties.minSubgroupSize
1677   Записывает в GRHIMaximumWaveSize значение SubgroupSizeControlProperties.maxSubgroupSize
1679   Вызывает AddToPNext(DeviceCreateInfo, SubgroupSizeControlFeatures)
```

<a id="sym-1598479"></a>

## FVulkanEXTShaderDemoteToHelperInvocationExtension::FVulkanEXTShaderDemoteToHelperInvocationExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1693 · function

```
FVulkanEXTShaderDemoteToHelperInvocationExtension::FVulkanEXTShaderDemoteToHelperInvocationExtension(FVulkanDevice * InDevice)
```

AST · строки 1693–1696

```
1694 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
1695 Пустое тело функции.
```

<a id="sym-1598480"></a>

## FVulkanEXTShaderDemoteToHelperInvocationExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1698 · function

```
void FVulkanEXTShaderDemoteToHelperInvocationExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1698–1702

```
1700 Вызывает ZeroVulkanStruct(ShaderDemoteToHelperInvocationFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES)
1701 Вызывает AddToPNext(PhysicalDeviceFeatures2, ShaderDemoteToHelperInvocationFeatures)
```

<a id="sym-1598481"></a>

## FVulkanEXTShaderDemoteToHelperInvocationExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1704 · function

```
void FVulkanEXTShaderDemoteToHelperInvocationExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1704–1707

```
1706 Записывает в bRequirementsPassed значение (ShaderDemoteToHelperInvocationFeatures.shaderDemoteToHelperInvocation == VK_TRUE)
```

<a id="sym-1598482"></a>

## FVulkanEXTShaderDemoteToHelperInvocationExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1709 · function

```
void FVulkanEXTShaderDemoteToHelperInvocationExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1709–1715

```
1711 Если (bRequirementsPassed)
1713   Вызывает AddToPNext(DeviceCreateInfo, ShaderDemoteToHelperInvocationFeatures)
```

<a id="sym-1598483"></a>

## FVulkanEXTCalibratedTimestampsExtension::FVulkanEXTCalibratedTimestampsExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1726 · function

```
FVulkanEXTCalibratedTimestampsExtension::FVulkanEXTCalibratedTimestampsExtension(FVulkanDevice * InDevice)
```

AST · строки 1726–1729

```
1727 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_CALIBRATED_TIMESTAMPS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED)
1728 Пустое тело функции.
```

<a id="sym-1598484"></a>

## FVulkanEXTCalibratedTimestampsExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1731 · function

```
void FVulkanEXTCalibratedTimestampsExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1731–1748

```
1733 Объявляет — uint32 TimeDomainCount = 0;
1734 Вызывает VulkanRHI::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT(Device->GetPhysicalHandle(), &TimeDomainCount, nullptr)
1736 Объявляет — TArray<VkTimeDomainEXT, TInlineAllocator<4>> TimeDomains;
1737 Вызывает TimeDomains.SetNumZeroed(TimeDomainCount)
1738 Вызывает VulkanRHI::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT(Device->GetPhysicalHandle(), &TimeDomainCount, &TimeDomains[0])
1740 Перебор — for (VkTimeDomainEXT TimeDomain : TimeDomains)
1742   Если (TimeDomain == VK_TIME_DOMAIN_DEVICE_EXT)
1744     Записывает в ExtensionFlags.HasEXTCalibratedTimestamps значение 1
1745     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1598485"></a>

## FVulkanEXTDescriptorBuffer::FVulkanEXTDescriptorBuffer

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1756 · function

```
FVulkanEXTDescriptorBuffer::FVulkanEXTDescriptorBuffer(FVulkanDevice * InDevice)
```

AST · строки 1756–1761

```
1757 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DESCRIPTOR_BUFFER_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED)
1760 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowSync2BarriersCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598486"></a>

## FVulkanEXTDescriptorBuffer::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1763 · function

```
void FVulkanEXTDescriptorBuffer::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1763–1767

```
1765 Вызывает ZeroVulkanStruct(DescriptorBufferFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES_EXT)
1766 Вызывает AddToPNext(PhysicalDeviceFeatures2, DescriptorBufferFeatures)
```

<a id="sym-1598487"></a>

## FVulkanEXTDescriptorBuffer::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1769 · function

```
void FVulkanEXTDescriptorBuffer::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1769–1774

```
1772 Записывает в bRequirementsPassed значение (DescriptorBufferFeatures.descriptorBuffer == VK_TRUE)
1773 Записывает в ExtensionFlags.HasEXTDescriptorBuffer значение bRequirementsPassed
```

<a id="sym-1598488"></a>

## FVulkanEXTDescriptorBuffer::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1776 · function

```
void FVulkanEXTDescriptorBuffer::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1776–1784

```
1778 Если (bRequirementsPassed)
1780   Объявляет — VkPhysicalDeviceDescriptorBufferPropertiesEXT& DescriptorBufferProperties = GetDeviceExtensionProperties().DescriptorBufferProps;
1781   Вызывает ZeroVulkanStruct(DescriptorBufferProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES_EXT)
1782   Вызывает AddToPNext(PhysicalDeviceProperties2, DescriptorBufferProperties)
```

<a id="sym-1598489"></a>

## FVulkanEXTDescriptorBuffer::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1786 · function

```
void FVulkanEXTDescriptorBuffer::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1786–1799

```
1788 Если (bRequirementsPassed)
1790   Объявляет — const VkPhysicalDeviceDescriptorBufferPropertiesEXT& DescriptorBufferProperties = GetDeviceExtensionProperties().DescriptorBufferProps;
1792   Если (DescriptorBufferProperties.bufferlessPushDescriptors == VK_FALSE)
1794     Вызывает UE_LOGF(LogVulkanRHI, Display, "Disabling Vulkan Descriptor Buffers because bufferless isn't supported.")
1796     Записывает в ExtensionFlags.HasEXTDescriptorBuffer значение false
```

<a id="sym-1598490"></a>

## FVulkanEXTDescriptorBuffer::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1801 · function

```
void FVulkanEXTDescriptorBuffer::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1801–1823

```
1803 Если (bRequirementsPassed)
1805   Объявляет — const VkPhysicalDeviceDescriptorBufferPropertiesEXT& DescriptorBufferProperties = GetDeviceExtensionProperties().DescriptorBufferProps;
1807   Вызывает UE_LOGF(LogVulkanRHI, Display, "Enabling Vulkan Descriptor Buffers with: " "allowSamplerImageViewPostSubmitCreation=%u, maxDescriptorBufferBindings=%u, " "maxSamplerDescriptorBufferBindings=%u, maxResourceDescriptorBufferBindings=%u, " "samplerDescriptorBufferAddressSpaceSize=%llu, resourceDescriptorBufferAddressSpaceSize=%llu, " "maxSamplerDescriptorBufferRange=%llu, maxResourceDescriptorBufferRange=%llu, " "descriptorBufferAddressSpaceSize=%llu, descriptorBufferOffsetAlignment=%llu, " "samplerDescriptorSize=%llu", DescriptorBufferProperties.allowSamplerImageViewPostSubmitCreation, DescriptorBufferProperties.maxDescriptorBufferBindings, DescriptorBufferProperties.maxSamplerDescriptorBufferBindings, DescriptorBufferProperties.maxResourceDescriptorBufferBindings, DescriptorBufferProperties.samplerDescriptorBufferAddressSpaceSize, DescriptorBufferProperties.resourceDescriptorBufferAddressSpaceSize, DescriptorBufferProperties.maxSamplerDescriptorBufferRange, DescriptorBufferProperties.maxResourceDescriptorBufferRange, DescriptorBufferProperties.descriptorBufferAddressSpaceSize, DescriptorBufferProperties.descriptorBufferOffsetAlignment, DescriptorBufferProperties.samplerDescriptorSize)
1821   Вызывает AddToPNext(DeviceCreateInfo, DescriptorBufferFeatures)
```

<a id="sym-1598491"></a>

## FVulkanKHRShaderUntypedPointersExtension::FVulkanKHRShaderUntypedPointersExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1835 · function

```
FVulkanKHRShaderUntypedPointersExtension::FVulkanKHRShaderUntypedPointersExtension(FVulkanDevice * InDevice)
```

AST · строки 1835–1838

```
1836 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_SHADER_UNTYPED_POINTERS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1837 Пустое тело функции.
```

<a id="sym-1598492"></a>

## FVulkanKHRShaderUntypedPointersExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1840 · function

```
void FVulkanKHRShaderUntypedPointersExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1840–1844

```
1842 Вызывает ZeroVulkanStruct(ShaderUntypedPointersFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNTYPED_POINTERS_FEATURES_KHR)
1843 Вызывает AddToPNext(PhysicalDeviceFeatures2, ShaderUntypedPointersFeatures)
```

<a id="sym-1598493"></a>

## FVulkanKHRShaderUntypedPointersExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1846 · function

```
void FVulkanKHRShaderUntypedPointersExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1846–1849

```
1848 Записывает в bRequirementsPassed значение ShaderUntypedPointersFeatures.shaderUntypedPointers == VK_TRUE
```

<a id="sym-1598494"></a>

## FVulkanKHRShaderUntypedPointersExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1851 · function

```
void FVulkanKHRShaderUntypedPointersExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1851–1857

```
1853 Если (bRequirementsPassed)
1855   Вызывает AddToPNext(DeviceCreateInfo, ShaderUntypedPointersFeatures)
```

<a id="sym-1598495"></a>

## FVulkanEXTDescriptorHeapExtension::FVulkanEXTDescriptorHeapExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1868 · function

```
FVulkanEXTDescriptorHeapExtension::FVulkanEXTDescriptorHeapExtension(FVulkanDevice * InDevice)
```

AST · строки 1868–1871

```
1869 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DESCRIPTOR_HEAP_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1870 Пустое тело функции.
```

<a id="sym-1598496"></a>

## FVulkanEXTDescriptorHeapExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1873 · function

```
void FVulkanEXTDescriptorHeapExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1873–1877

```
1875 Вызывает ZeroVulkanStruct(DescriptorHeapFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_FEATURES_EXT)
1876 Вызывает AddToPNext(PhysicalDeviceFeatures2, DescriptorHeapFeatures)
```

<a id="sym-1598497"></a>

## FVulkanEXTDescriptorHeapExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1879 · function

```
void FVulkanEXTDescriptorHeapExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1879–1883

```
1881 Записывает в bRequirementsPassed значение DescriptorHeapFeatures.descriptorHeap == VK_TRUE
1882 Записывает в ExtensionFlags.HasEXTDescriptorHeap значение bRequirementsPassed
```

<a id="sym-1598498"></a>

## FVulkanEXTDescriptorHeapExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1885 · function

```
void FVulkanEXTDescriptorHeapExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 1885–1893

```
1887 Если (bRequirementsPassed)
1889   Объявляет — VkPhysicalDeviceDescriptorHeapPropertiesEXT& DescriptorHeapProperties = GetDeviceExtensionProperties().DescriptorHeapProps;
1890   Вызывает ZeroVulkanStruct(DescriptorHeapProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_PROPERTIES_EXT)
1891   Вызывает AddToPNext(PhysicalDeviceProperties2, DescriptorHeapProperties)
```

<a id="sym-1598499"></a>

## FVulkanEXTDescriptorHeapExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1895 · function

```
void FVulkanEXTDescriptorHeapExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1895–1909

```
1897 Если (bRequirementsPassed)
1899   Объявляет — const VkPhysicalDeviceDescriptorHeapPropertiesEXT& DescriptorBufferProperties = GetDeviceExtensionProperties().DescriptorHeapProps;
1900   Вызывает UE_LOGF(LogVulkanRHI, Display, "Descriptor Heap is supported with following properties: " "maxSamplerHeapSize=%llu, maxResourceHeapSize=%llu, maxPushDataSize=%llu, " "samplerDescriptorAlignment=%llu, imageDescriptorAlignment=%llu, bufferDescriptorAlignment=%llu, " "samplerDescriptorSize=%llu, imageDescriptorSize=%llu, bufferDescriptorSize=%llu, ", DescriptorBufferProperties.maxSamplerHeapSize, DescriptorBufferProperties.maxResourceHeapSize, DescriptorBufferProperties.maxPushDataSize, DescriptorBufferProperties.samplerDescriptorAlignment, DescriptorBufferProperties.imageDescriptorAlignment, DescriptorBufferProperties.bufferDescriptorAlignment, DescriptorBufferProperties.samplerDescriptorSize, DescriptorBufferProperties.imageDescriptorSize, DescriptorBufferProperties.bufferDescriptorSize )
```

<a id="sym-1598500"></a>

## FVulkanEXTDescriptorHeapExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1911 · function

```
void FVulkanEXTDescriptorHeapExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1911–1917

```
1913 Если (bRequirementsPassed)
1915   Вызывает AddToPNext(DeviceCreateInfo, DescriptorHeapFeatures)
```

<a id="sym-1598501"></a>

## FVulkanKHR16BitStorageExtension::FVulkanKHR16BitStorageExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1928 · function

```
FVulkanKHR16BitStorageExtension::FVulkanKHR16BitStorageExtension(FVulkanDevice * InDevice)
```

AST · строки 1928–1932

```
1929 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_16BIT_STORAGE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1931 Записывает в bEnabledInCode значение bEnabledInCode && (GRHIAllow16bitOps.GetValueOnAnyThread() != 0)
```

<a id="sym-1598502"></a>

## FVulkanKHR16BitStorageExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1934 · function

```
void FVulkanKHR16BitStorageExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1934–1938

```
1936 Вызывает ZeroVulkanStruct(Device16BitStorageFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_16BIT_STORAGE_FEATURES_KHR)
1937 Вызывает AddToPNext(PhysicalDeviceFeatures2, Device16BitStorageFeatures)
```

<a id="sym-1598503"></a>

## FVulkanKHR16BitStorageExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1940 · function

```
void FVulkanKHR16BitStorageExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1940–1947

```
1942 Записывает в bRequirementsPassed значение ( Device16BitStorageFeatures.storageBuffer16BitAccess == VK_TRUE && Device16BitStorageFeatures.uniformAndStorageBuffer16BitAccess == VK_TRUE && Device16BitStorageFeatures.storagePushConstant16 == VK_TRUE)
1946 Записывает в ExtensionFlags.HasKHR16bitStorage значение bRequirementsPassed
```

<a id="sym-1598504"></a>

## FVulkanKHR16BitStorageExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1949 · function

```
void FVulkanKHR16BitStorageExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1949–1955

```
1951 Если (bRequirementsPassed)
1953   Вызывает AddToPNext(DeviceCreateInfo, Device16BitStorageFeatures)
```

<a id="sym-1598505"></a>

## FVulkanKHRShaderFloat16Int8Extension::FVulkanKHRShaderFloat16Int8Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1965 · function

```
FVulkanKHRShaderFloat16Int8Extension::FVulkanKHRShaderFloat16Int8Extension(FVulkanDevice * InDevice)
```

AST · строки 1965–1969

```
1966 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_SHADER_FLOAT16_INT8_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
1968 Записывает в bEnabledInCode значение bEnabledInCode && (GRHIAllow16bitOps.GetValueOnAnyThread() != 0)
```

<a id="sym-1598506"></a>

## FVulkanKHRShaderFloat16Int8Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1971 · function

```
void FVulkanKHRShaderFloat16Int8Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 1971–1975

```
1973 Вызывает ZeroVulkanStruct(ShaderFloat16Int8Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT16_INT8_FEATURES_KHR)
1974 Вызывает AddToPNext(PhysicalDeviceFeatures2, ShaderFloat16Int8Features)
```

<a id="sym-1598507"></a>

## FVulkanKHRShaderFloat16Int8Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1977 · function

```
void FVulkanKHRShaderFloat16Int8Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 1977–1981

```
1979 Записывает в bRequirementsPassed значение (ShaderFloat16Int8Features.shaderFloat16 == VK_TRUE)
1980 Записывает в ExtensionFlags.HasKHRShaderFloat16 значение bRequirementsPassed
```

<a id="sym-1598508"></a>

## FVulkanKHRShaderFloat16Int8Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 1983 · function

```
void FVulkanKHRShaderFloat16Int8Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 1983–1994

```
1986 Объявляет — const FOptionalVulkanDeviceExtensions& ExtensionFlags = Device->GetOptionalExtensions();
1987 Записывает в GRHIGlobals.SupportsNative16BitOps значение ExtensionFlags.HasKHR16bitStorage && ExtensionFlags.HasKHRShaderFloat16 && (FDataDrivenShaderPlatformInfo::GetSupportsRealTypes(GMaxRHIShaderPlatform) != ERHIFeatureSupport::Unsupported)
1990 Если (bRequirementsPassed)
1992   Вызывает AddToPNext(DeviceCreateInfo, ShaderFloat16Int8Features)
```

<a id="sym-1598509"></a>

## FVulkanKHRDepthStencilResolveExtension::FVulkanKHRDepthStencilResolveExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2004 · function

```
FVulkanKHRDepthStencilResolveExtension::FVulkanKHRDepthStencilResolveExtension(FVulkanDevice * InDevice)
```

AST · строки 2004–2007

```
2005 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_DEPTH_STENCIL_RESOLVE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2006 Пустое тело функции.
```

<a id="sym-1598510"></a>

## FVulkanKHRDepthStencilResolveExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2009 · function

```
void FVulkanKHRDepthStencilResolveExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2009–2013

```
2011 Записывает в ExtensionFlags.HasKHRDepthStencilResolve значение 1
2012 Записывает в GRHISupportsDepthStencilResolve значение ExtensionFlags.HasKHRDepthStencilResolve
```

<a id="sym-1598511"></a>

## FVulkanEXTImageRobustnessExtension::FVulkanEXTImageRobustnessExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2021 · function

```
FVulkanEXTImageRobustnessExtension::FVulkanEXTImageRobustnessExtension(FVulkanDevice * InDevice)
```

AST · строки 2021–2025

```
2022 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_IMAGE_ROBUSTNESS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2024 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowImageRobustness.GetValueOnAnyThread() != 0)
```

<a id="sym-1598512"></a>

## FVulkanEXTImageRobustnessExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2027 · function

```
void FVulkanEXTImageRobustnessExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2027–2031

```
2029 Вызывает ZeroVulkanStruct(ImageRobustnessFeature, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ROBUSTNESS_FEATURES_EXT)
2030 Вызывает AddToPNext(PhysicalDeviceFeatures2, ImageRobustnessFeature)
```

<a id="sym-1598513"></a>

## FVulkanEXTImageRobustnessExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2033 · function

```
void FVulkanEXTImageRobustnessExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2033–2037

```
2035 Записывает в bRequirementsPassed значение (ImageRobustnessFeature.robustImageAccess == VK_TRUE)
2036 Записывает в ExtensionFlags.HasEXTImageRobustness значение bRequirementsPassed
```

<a id="sym-1598514"></a>

## FVulkanEXTImageRobustnessExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2039 · function

```
void FVulkanEXTImageRobustnessExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2039–2045

```
2041 Если (bRequirementsPassed)
2043   Вызывает AddToPNext(DeviceCreateInfo, ImageRobustnessFeature)
```

<a id="sym-1598515"></a>

## FVulkanEXTPipelineCreationCacheControlExtension::FVulkanEXTPipelineCreationCacheControlExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2055 · function

```
FVulkanEXTPipelineCreationCacheControlExtension::FVulkanEXTPipelineCreationCacheControlExtension(FVulkanDevice * InDevice)
```

AST · строки 2055–2057

```
2056 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_PIPELINE_CREATION_CACHE_CONTROL_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
2057 Пустое тело функции.
```

<a id="sym-1598516"></a>

## FVulkanEXTPipelineCreationCacheControlExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2059 · function

```
void FVulkanEXTPipelineCreationCacheControlExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2059–2063

```
2061 Вызывает ZeroVulkanStruct(PhysicalDevicePipelineCreationCacheControlFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CREATION_CACHE_CONTROL_FEATURES)
2062 Вызывает AddToPNext(PhysicalDeviceFeatures2, PhysicalDevicePipelineCreationCacheControlFeatures)
```

<a id="sym-1598517"></a>

## FVulkanEXTPipelineCreationCacheControlExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2065 · function

```
void FVulkanEXTPipelineCreationCacheControlExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2065–2069

```
2067 Записывает в bRequirementsPassed значение (PhysicalDevicePipelineCreationCacheControlFeatures.pipelineCreationCacheControl == VK_TRUE)
2068 Записывает в ExtensionFlags.HasEXTPipelineCreationCacheControl значение bRequirementsPassed
```

<a id="sym-1598518"></a>

## FVulkanEXTPipelineCreationCacheControlExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2071 · function

```
void FVulkanEXTPipelineCreationCacheControlExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2071–2077

```
2073 Если (bRequirementsPassed)
2075   Вызывает AddToPNext(DeviceCreateInfo, PhysicalDevicePipelineCreationCacheControlFeatures)
```

<a id="sym-1598519"></a>

## FVulkanKHRSamplerYcbcrConversionExtension::FVulkanKHRSamplerYcbcrConversionExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2087 · function

```
FVulkanKHRSamplerYcbcrConversionExtension::FVulkanKHRSamplerYcbcrConversionExtension(FVulkanDevice * InDevice)
```

AST · строки 2087–2090

```
2088 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_1)
2089 Пустое тело функции.
```

<a id="sym-1598520"></a>

## FVulkanKHRSamplerYcbcrConversionExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2092 · function

```
void FVulkanKHRSamplerYcbcrConversionExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2092–2096

```
2094 Вызывает ZeroVulkanStruct(PhysicalDeviceSamplerYcbcrConversionFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_YCBCR_CONVERSION_FEATURES)
2095 Вызывает AddToPNext(PhysicalDeviceFeatures2, PhysicalDeviceSamplerYcbcrConversionFeatures)
```

<a id="sym-1598521"></a>

## FVulkanKHRSamplerYcbcrConversionExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2098 · function

```
void FVulkanKHRSamplerYcbcrConversionExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2098–2102

```
2100 Записывает в bRequirementsPassed значение (PhysicalDeviceSamplerYcbcrConversionFeatures.samplerYcbcrConversion == VK_TRUE)
2101 Записывает в ExtensionFlags.HasKHRSamplerYcbcrConversion значение bRequirementsPassed
```

<a id="sym-1598522"></a>

## FVulkanKHRSamplerYcbcrConversionExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2104 · function

```
void FVulkanKHRSamplerYcbcrConversionExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2104–2110

```
2106 Если (bRequirementsPassed)
2108   Вызывает AddToPNext(DeviceCreateInfo, PhysicalDeviceSamplerYcbcrConversionFeatures)
```

<a id="sym-1598523"></a>

## FVulkanEXTImageCompressionControlExtension::FVulkanEXTImageCompressionControlExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2121 · function

```
FVulkanEXTImageCompressionControlExtension::FVulkanEXTImageCompressionControlExtension(FVulkanDevice * InDevice)
```

AST · строки 2121–2124

```
2122 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_IMAGE_COMPRESSION_CONTROL_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2123 Пустое тело функции.
```

<a id="sym-1598524"></a>

## FVulkanEXTImageCompressionControlExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2126 · function

```
void FVulkanEXTImageCompressionControlExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2126–2130

```
2128 Вызывает ZeroVulkanStruct(PhysicalDeviceImageCompressionControlFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_FEATURES_EXT)
2129 Вызывает AddToPNext(PhysicalDeviceFeatures2, PhysicalDeviceImageCompressionControlFeatures)
```

<a id="sym-1598525"></a>

## FVulkanEXTImageCompressionControlExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2132 · function

```
void FVulkanEXTImageCompressionControlExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2132–2140

```
2134 Записывает в bRequirementsPassed значение (PhysicalDeviceImageCompressionControlFeatures.imageCompressionControl == VK_TRUE)
2135 Записывает в ExtensionFlags.HasEXTImageCompressionControl значение bRequirementsPassed
2136 Если (ExtensionFlags.HasEXTImageCompressionControl && !ExtensionFlags.HasKHRMaintenance5 && !VulkanDynamicAPI::vkGetImageSubresourceLayout2KHR)
2138   Записывает в VulkanDynamicAPI::vkGetImageSubresourceLayout2KHR значение VulkanDynamicAPI::vkGetImageSubresourceLayout2EXT
```

<a id="sym-1598526"></a>

## FVulkanEXTImageCompressionControlExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2142 · function

```
void FVulkanEXTImageCompressionControlExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2142–2148

```
2144 Если (bRequirementsPassed)
2146   Вызывает AddToPNext(DeviceCreateInfo, PhysicalDeviceImageCompressionControlFeatures)
```

<a id="sym-1598527"></a>

## FVulkanEXTGraphicsPipelineLibraryExtension::FVulkanEXTGraphicsPipelineLibraryExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2160 · function

```
FVulkanEXTGraphicsPipelineLibraryExtension::FVulkanEXTGraphicsPipelineLibraryExtension(FVulkanDevice * InDevice)
```

AST · строки 2160–2164

```
2161 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_GRAPHICS_PIPELINE_LIBRARY_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2163 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowGraphicPipelineLibraryCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598528"></a>

## FVulkanEXTGraphicsPipelineLibraryExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2166 · function

```
void FVulkanEXTGraphicsPipelineLibraryExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2166–2170

```
2168 Вызывает ZeroVulkanStruct(GraphicsPipelineLibraryFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_FEATURES_EXT)
2169 Вызывает AddToPNext(PhysicalDeviceFeatures2, GraphicsPipelineLibraryFeatures)
```

<a id="sym-1598529"></a>

## FVulkanEXTGraphicsPipelineLibraryExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2172 · function

```
void FVulkanEXTGraphicsPipelineLibraryExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2172–2176

```
2174 Записывает в bRequirementsPassed значение (GraphicsPipelineLibraryFeatures.graphicsPipelineLibrary == VK_TRUE)
2175 Записывает в ExtensionFlags.HasEXTGraphicsPipelineLibrary значение bRequirementsPassed
```

<a id="sym-1598530"></a>

## FVulkanEXTGraphicsPipelineLibraryExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2178 · function

```
void FVulkanEXTGraphicsPipelineLibraryExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 2178–2186

```
2180 Если (bRequirementsPassed)
2182   Объявляет — VkPhysicalDeviceGraphicsPipelineLibraryPropertiesEXT& GraphicsPipelineLibraryProperties = GetDeviceExtensionProperties().GraphicsPipelineLibraryProperties;
2183   Вызывает ZeroVulkanStruct(GraphicsPipelineLibraryProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_PROPERTIES_EXT)
2184   Вызывает AddToPNext(PhysicalDeviceProperties2, GraphicsPipelineLibraryProperties)
```

<a id="sym-1598531"></a>

## FVulkanEXTGraphicsPipelineLibraryExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2188 · function

```
void FVulkanEXTGraphicsPipelineLibraryExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2188–2194

```
2190 Если (bRequirementsPassed)
2192   Вызывает AddToPNext(DeviceCreateInfo, GraphicsPipelineLibraryFeatures)
```

<a id="sym-1598532"></a>

## FVulkanEXTMutableDescriptorTypeExtension::FVulkanEXTMutableDescriptorTypeExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2204 · function

```
FVulkanEXTMutableDescriptorTypeExtension::FVulkanEXTMutableDescriptorTypeExtension(FVulkanDevice * InDevice)
```

AST · строки 2204–2207

```
2205 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_MUTABLE_DESCRIPTOR_TYPE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2206 Пустое тело функции.
```

<a id="sym-1598533"></a>

## FVulkanEXTMutableDescriptorTypeExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2209 · function

```
void FVulkanEXTMutableDescriptorTypeExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2209–2213

```
2211 Вызывает ZeroVulkanStruct(MutableDescriptorTypeFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MUTABLE_DESCRIPTOR_TYPE_FEATURES_EXT)
2212 Вызывает AddToPNext(PhysicalDeviceFeatures2, MutableDescriptorTypeFeatures)
```

<a id="sym-1598534"></a>

## FVulkanEXTMutableDescriptorTypeExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2215 · function

```
void FVulkanEXTMutableDescriptorTypeExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2215–2219

```
2217 Записывает в bRequirementsPassed значение (MutableDescriptorTypeFeatures.mutableDescriptorType == VK_TRUE)
2218 Записывает в ExtensionFlags.HasEXTMutableDescriptorType значение bRequirementsPassed
```

<a id="sym-1598535"></a>

## FVulkanEXTMutableDescriptorTypeExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2221 · function

```
void FVulkanEXTMutableDescriptorTypeExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2221–2227

```
2223 Если (bRequirementsPassed)
2225   Вызывает AddToPNext(DeviceCreateInfo, MutableDescriptorTypeFeatures)
```

<a id="sym-1598536"></a>

## FVulkanKHRDynamicRenderingExtension::FVulkanKHRDynamicRenderingExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2237 · function

```
FVulkanKHRDynamicRenderingExtension::FVulkanKHRDynamicRenderingExtension(FVulkanDevice * InDevice)
```

AST · строки 2237–2240

```
2238 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_DYNAMIC_RENDERING_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
2239 Пустое тело функции.
```

<a id="sym-1598537"></a>

## FVulkanKHRDynamicRenderingExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2242 · function

```
void FVulkanKHRDynamicRenderingExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2242–2246

```
2244 Вызывает ZeroVulkanStruct(DynamicRenderingFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES)
2245 Вызывает AddToPNext(PhysicalDeviceFeatures2, DynamicRenderingFeatures)
```

<a id="sym-1598538"></a>

## FVulkanKHRDynamicRenderingExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2248 · function

```
void FVulkanKHRDynamicRenderingExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2248–2257

```
2250 Записывает в bRequirementsPassed значение (DynamicRenderingFeatures.dynamicRendering == VK_TRUE)
2253 Если (GVulkanAllowDynamicRenderingCVar.GetValueOnAnyThread() != 0)
2255   Записывает в ExtensionFlags.HasKHRDynamicRendering значение bRequirementsPassed
```

<a id="sym-1598539"></a>

## FVulkanKHRDynamicRenderingExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2259 · function

```
void FVulkanKHRDynamicRenderingExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2259–2265

```
2261 Если (bRequirementsPassed)
2263   Вызывает AddToPNext(DeviceCreateInfo, DynamicRenderingFeatures)
```

<a id="sym-1598540"></a>

## FVulkanKHRDynamicRenderingLocalReadExtension::FVulkanKHRDynamicRenderingLocalReadExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2275 · function

```
FVulkanKHRDynamicRenderingLocalReadExtension::FVulkanKHRDynamicRenderingLocalReadExtension(FVulkanDevice * InDevice)
```

AST · строки 2275–2279

```
2276 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_KHR_DYNAMIC_RENDERING_LOCAL_READ_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4)
2278 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowDynamicRenderingCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598541"></a>

## FVulkanKHRDynamicRenderingLocalReadExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2281 · function

```
void FVulkanKHRDynamicRenderingLocalReadExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2281–2285

```
2283 Вызывает ZeroVulkanStruct(DynamicRenderingLocalReadFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_LOCAL_READ_FEATURES)
2284 Вызывает AddToPNext(PhysicalDeviceFeatures2, DynamicRenderingLocalReadFeatures)
```

<a id="sym-1598542"></a>

## FVulkanKHRDynamicRenderingLocalReadExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2287 · function

```
void FVulkanKHRDynamicRenderingLocalReadExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2287–2299

```
2290 Если (ExtensionFlags.HasKHRDynamicRendering)
2292   Записывает в bRequirementsPassed значение (DynamicRenderingLocalReadFeatures.dynamicRenderingLocalRead == VK_TRUE)
2293   Записывает в ExtensionFlags.HasKHRDynamicRendering значение bRequirementsPassed
2295 Иначе
2297   Записывает в bRequirementsPassed значение false
```

<a id="sym-1598543"></a>

## FVulkanKHRDynamicRenderingLocalReadExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2301 · function

```
void FVulkanKHRDynamicRenderingLocalReadExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2301–2307

```
2303 Если (bRequirementsPassed)
2305   Вызывает AddToPNext(DeviceCreateInfo, DynamicRenderingLocalReadFeatures)
```

<a id="sym-1598544"></a>

## FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::FVulkanKHRDynamicRenderingUnusedAttachmentsExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2317 · function

```
FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::FVulkanKHRDynamicRenderingUnusedAttachmentsExtension(FVulkanDevice * InDevice)
```

AST · строки 2317–2321

```
2318 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2320 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowDynamicRenderingCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598545"></a>

## FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2323 · function

```
void FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2323–2327

```
2325 Вызывает ZeroVulkanStruct(DynamicRenderingUnusedAttachmentsFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_FEATURES_EXT)
2326 Вызывает AddToPNext(PhysicalDeviceFeatures2, DynamicRenderingUnusedAttachmentsFeatures)
```

<a id="sym-1598546"></a>

## FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2329 · function

```
void FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2329–2341

```
2332 Если (ExtensionFlags.HasKHRDynamicRendering)
2334   Записывает в bRequirementsPassed значение (DynamicRenderingUnusedAttachmentsFeatures.dynamicRenderingUnusedAttachments == VK_TRUE)
2335   Записывает в ExtensionFlags.HasKHRDynamicRendering значение bRequirementsPassed
2337 Иначе
2339   Записывает в bRequirementsPassed значение false
```

<a id="sym-1598547"></a>

## FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2343 · function

```
void FVulkanKHRDynamicRenderingUnusedAttachmentsExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2343–2349

```
2345 Если (bRequirementsPassed)
2347   Вызывает AddToPNext(DeviceCreateInfo, DynamicRenderingUnusedAttachmentsFeatures)
```

<a id="sym-1598548"></a>

## FVulkanEXTExtendedDynamicStateExtension::FVulkanEXTExtendedDynamicStateExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2359 · function

```
FVulkanEXTExtendedDynamicStateExtension::FVulkanEXTExtendedDynamicStateExtension(FVulkanDevice * InDevice)
```

AST · строки 2359–2363

```
2360 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_EXTENDED_DYNAMIC_STATE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
2362 Записывает в bEnabledInCode значение bEnabledInCode && ((GVulkanAllowDynamicStatesCVar.GetValueOnAnyThread() & 1) != 0)
```

<a id="sym-1598549"></a>

## FVulkanEXTExtendedDynamicStateExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2365 · function

```
void FVulkanEXTExtendedDynamicStateExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2365–2369

```
2367 Вызывает ZeroVulkanStruct(ExtendedDynamicStateFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_FEATURES_EXT)
2368 Вызывает AddToPNext(PhysicalDeviceFeatures2, ExtendedDynamicStateFeatures)
```

<a id="sym-1598550"></a>

## FVulkanEXTExtendedDynamicStateExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2371 · function

```
void FVulkanEXTExtendedDynamicStateExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2371–2375

```
2373 Записывает в bRequirementsPassed значение (ExtendedDynamicStateFeatures.extendedDynamicState == VK_TRUE)
2374 Записывает в ExtensionFlags.HasEXTExtendedDynamicState1 значение bRequirementsPassed
```

<a id="sym-1598551"></a>

## FVulkanEXTExtendedDynamicStateExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2377 · function

```
void FVulkanEXTExtendedDynamicStateExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2377–2383

```
2379 Если (bRequirementsPassed)
2381   Вызывает AddToPNext(DeviceCreateInfo, ExtendedDynamicStateFeatures)
```

<a id="sym-1598552"></a>

## FVulkanEXTExtendedDynamicState2Extension::FVulkanEXTExtendedDynamicState2Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2393 · function

```
FVulkanEXTExtendedDynamicState2Extension::FVulkanEXTExtendedDynamicState2Extension(FVulkanDevice * InDevice)
```

AST · строки 2393–2397

```
2394 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_EXTENDED_DYNAMIC_STATE_2_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_3)
2396 Записывает в bEnabledInCode значение bEnabledInCode && ((GVulkanAllowDynamicStatesCVar.GetValueOnAnyThread() & 2) != 0)
```

<a id="sym-1598553"></a>

## FVulkanEXTExtendedDynamicState2Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2399 · function

```
void FVulkanEXTExtendedDynamicState2Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2399–2403

```
2401 Вызывает ZeroVulkanStruct(ExtendedDynamicState2Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_2_FEATURES_EXT)
2402 Вызывает AddToPNext(PhysicalDeviceFeatures2, ExtendedDynamicState2Features)
```

<a id="sym-1598554"></a>

## FVulkanEXTExtendedDynamicState2Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2405 · function

```
void FVulkanEXTExtendedDynamicState2Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2405–2409

```
2407 Записывает в bRequirementsPassed значение (ExtendedDynamicState2Features.extendedDynamicState2 == VK_TRUE)
2408 Записывает в ExtensionFlags.HasEXTExtendedDynamicState2 значение bRequirementsPassed
```

<a id="sym-1598555"></a>

## FVulkanEXTExtendedDynamicState2Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2411 · function

```
void FVulkanEXTExtendedDynamicState2Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2411–2417

```
2413 Если (bRequirementsPassed)
2415   Вызывает AddToPNext(DeviceCreateInfo, ExtendedDynamicState2Features)
```

<a id="sym-1598556"></a>

## FVulkanEXTExtendedDynamicState3Extension::FVulkanEXTExtendedDynamicState3Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2427 · function

```
FVulkanEXTExtendedDynamicState3Extension::FVulkanEXTExtendedDynamicState3Extension(FVulkanDevice * InDevice)
```

AST · строки 2427–2431

```
2428 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_EXTENDED_DYNAMIC_STATE_3_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2430 Записывает в bEnabledInCode значение bEnabledInCode && ((GVulkanAllowDynamicStatesCVar.GetValueOnAnyThread() & 4) != 0)
```

<a id="sym-1598557"></a>

## FVulkanEXTExtendedDynamicState3Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2433 · function

```
void FVulkanEXTExtendedDynamicState3Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2433–2437

```
2435 Вызывает ZeroVulkanStruct(ExtendedDynamicState3Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_FEATURES_EXT)
2436 Вызывает AddToPNext(PhysicalDeviceFeatures2, ExtendedDynamicState3Features)
```

<a id="sym-1598558"></a>

## FVulkanEXTExtendedDynamicState3Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2439 · function

```
void FVulkanEXTExtendedDynamicState3Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2439–2449

```
2441 Записывает в bRequirementsPassed значение (ExtendedDynamicState3Features.extendedDynamicState3PolygonMode == VK_TRUE) && (ExtendedDynamicState3Features.extendedDynamicState3ColorBlendEnable == VK_TRUE) && (ExtendedDynamicState3Features.extendedDynamicState3ColorBlendEquation == VK_TRUE) && (ExtendedDynamicState3Features.extendedDynamicState3ColorWriteMask == VK_TRUE) && (ExtendedDynamicState3Features.extendedDynamicState3RasterizationSamples == VK_TRUE) && (ExtendedDynamicState3Features.extendedDynamicState3AlphaToCoverageEnable == VK_TRUE)
2448 Записывает в ExtensionFlags.HasEXTExtendedDynamicState3 значение bRequirementsPassed
```

<a id="sym-1598559"></a>

## FVulkanEXTExtendedDynamicState3Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2451 · function

```
void FVulkanEXTExtendedDynamicState3Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2451–2457

```
2453 Если (bRequirementsPassed)
2455   Вызывает AddToPNext(DeviceCreateInfo, ExtendedDynamicState3Features)
```

<a id="sym-1598560"></a>

## FVulkanEXTVertexInputDynamicStateExtension::FVulkanEXTVertexInputDynamicStateExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2467 · function

```
FVulkanEXTVertexInputDynamicStateExtension::FVulkanEXTVertexInputDynamicStateExtension(FVulkanDevice * InDevice)
```

AST · строки 2467–2471

```
2468 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_VERTEX_INPUT_DYNAMIC_STATE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2470 Записывает в bEnabledInCode значение bEnabledInCode && ((GVulkanAllowDynamicStatesCVar.GetValueOnAnyThread() & 8) != 0)
```

<a id="sym-1598561"></a>

## FVulkanEXTVertexInputDynamicStateExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2473 · function

```
void FVulkanEXTVertexInputDynamicStateExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2473–2477

```
2475 Вызывает ZeroVulkanStruct(VertexInputDynamicStateFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_INPUT_DYNAMIC_STATE_FEATURES_EXT)
2476 Вызывает AddToPNext(PhysicalDeviceFeatures2, VertexInputDynamicStateFeatures)
```

<a id="sym-1598562"></a>

## FVulkanEXTVertexInputDynamicStateExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2479 · function

```
void FVulkanEXTVertexInputDynamicStateExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2479–2483

```
2481 Записывает в bRequirementsPassed значение (VertexInputDynamicStateFeatures.vertexInputDynamicState == VK_TRUE)
2482 Записывает в ExtensionFlags.HasEXTVertexInputDynamicState значение bRequirementsPassed
```

<a id="sym-1598563"></a>

## FVulkanEXTVertexInputDynamicStateExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2485 · function

```
void FVulkanEXTVertexInputDynamicStateExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2485–2491

```
2487 Если (bRequirementsPassed)
2489   Вызывает AddToPNext(DeviceCreateInfo, VertexInputDynamicStateFeatures)
```

<a id="sym-1598564"></a>

## FVulkanEXTShaderObjectExtension::FVulkanEXTShaderObjectExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2501 · function

```
FVulkanEXTShaderObjectExtension::FVulkanEXTShaderObjectExtension(FVulkanDevice * InDevice)
```

AST · строки 2501–2505

```
2502 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_SHADER_OBJECT_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2504 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowShaderObjectCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598565"></a>

## FVulkanEXTShaderObjectExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2507 · function

```
void FVulkanEXTShaderObjectExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2507–2511

```
2509 Вызывает ZeroVulkanStruct(ShaderObjectFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_FEATURES_EXT)
2510 Вызывает AddToPNext(PhysicalDeviceFeatures2, ShaderObjectFeatures)
```

<a id="sym-1598566"></a>

## FVulkanEXTShaderObjectExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2513 · function

```
void FVulkanEXTShaderObjectExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2513–2517

```
2515 Записывает в bRequirementsPassed значение (ShaderObjectFeatures.shaderObject == VK_TRUE)
2516 Записывает в ExtensionFlags.HasEXTShaderObject значение bRequirementsPassed
```

<a id="sym-1598567"></a>

## FVulkanEXTShaderObjectExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2519 · function

```
void FVulkanEXTShaderObjectExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2519–2525

```
2521 Если (bRequirementsPassed)
2523   Вызывает AddToPNext(DeviceCreateInfo, ShaderObjectFeatures)
```

<a id="sym-1598568"></a>

## FVulkanEXTHostImageCopyExtension::FVulkanEXTHostImageCopyExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2536 · function

```
FVulkanEXTHostImageCopyExtension::FVulkanEXTHostImageCopyExtension(FVulkanDevice * InDevice)
```

AST · строки 2536–2540

```
2537 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_HOST_IMAGE_COPY_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4)
2539 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowHostImageCopyCVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598569"></a>

## FVulkanEXTHostImageCopyExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2542 · function

```
void FVulkanEXTHostImageCopyExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2542–2546

```
2544 Вызывает ZeroVulkanStruct(HostImageCopyFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_FEATURES)
2545 Вызывает AddToPNext(PhysicalDeviceFeatures2, HostImageCopyFeatures)
```

<a id="sym-1598570"></a>

## FVulkanEXTHostImageCopyExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2548 · function

```
void FVulkanEXTHostImageCopyExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2548–2551

```
2550 Записывает в bRequirementsPassed значение (HostImageCopyFeatures.hostImageCopy == VK_TRUE)
```

<a id="sym-1598571"></a>

## FVulkanEXTHostImageCopyExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2553 · function

```
void FVulkanEXTHostImageCopyExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 2553–2560

```
2555 Если (bRequirementsPassed)
2557   Вызывает ZeroVulkanStruct(HostImageCopyProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_PROPERTIES)
2558   Вызывает AddToPNext(PhysicalDeviceProperties2, HostImageCopyProperties)
```

<a id="sym-1598572"></a>

## FVulkanEXTHostImageCopyExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2562 · function

```
void FVulkanEXTHostImageCopyExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2562–2571

```
2564 Записывает в bRequirementsPassed значение bRequirementsPassed && (HostImageCopyProperties.identicalMemoryTypeRequirements == VK_TRUE)
2565 Записывает в ExtensionFlags.HasEXTHostImageCopy значение bRequirementsPassed
2566 Если (bRequirementsPassed)
2568   Вызывает UE_LOGF(LogVulkanRHI, Display, "Host Image Copy Enabled (SrcCount=%d, DstCount=%d)", HostImageCopyProperties.copySrcLayoutCount, HostImageCopyProperties.copyDstLayoutCount)
```

<a id="sym-1598573"></a>

## FVulkanEXTHostImageCopyExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2573 · function

```
void FVulkanEXTHostImageCopyExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2573–2579

```
2575 Если (bRequirementsPassed)
2577   Вызывает AddToPNext(DeviceCreateInfo, HostImageCopyFeatures)
```

<a id="sym-1598574"></a>

## FVulkanEXTDeviceGeneratedCommandsExtension::FVulkanEXTDeviceGeneratedCommandsExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2591 · function

```
FVulkanEXTDeviceGeneratedCommandsExtension::FVulkanEXTDeviceGeneratedCommandsExtension(FVulkanDevice * InDevice)
```

AST · строки 2591–2596

```
2592 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_DEVICE_GENERATED_COMMANDS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4) , DeviceGeneratedCommandsProperties(GetDeviceExtensionProperties().DeviceGeneratedCommandsProperties)
2595 Записывает в bEnabledInCode значение bEnabledInCode && FDataDrivenShaderPlatformInfo::GetSupportsShaderBundleDispatch(GMaxRHIShaderPlatform)
```

<a id="sym-1598575"></a>

## FVulkanEXTDeviceGeneratedCommandsExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2598 · function

```
void FVulkanEXTDeviceGeneratedCommandsExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2598–2602

```
2600 Вызывает ZeroVulkanStruct(DeviceGeneratedCommandsFeatures, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_EXT)
2601 Вызывает AddToPNext(PhysicalDeviceFeatures2, DeviceGeneratedCommandsFeatures)
```

<a id="sym-1598576"></a>

## FVulkanEXTDeviceGeneratedCommandsExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2604 · function

```
void FVulkanEXTDeviceGeneratedCommandsExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2604–2607

```
2606 Записывает в bRequirementsPassed значение (DeviceGeneratedCommandsFeatures.deviceGeneratedCommands == VK_TRUE)
```

<a id="sym-1598577"></a>

## FVulkanEXTDeviceGeneratedCommandsExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2609 · function

```
void FVulkanEXTDeviceGeneratedCommandsExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 2609–2616

```
2611 Если (bRequirementsPassed)
2613   Вызывает ZeroVulkanStruct(DeviceGeneratedCommandsProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_EXT)
2614   Вызывает AddToPNext(PhysicalDeviceProperties2, DeviceGeneratedCommandsProperties)
```

<a id="sym-1598578"></a>

## FVulkanEXTDeviceGeneratedCommandsExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2618 · function

```
void FVulkanEXTDeviceGeneratedCommandsExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2618–2630

```
2620 Записывает в bRequirementsPassed значение bRequirementsPassed && (DeviceGeneratedCommandsProperties.maxIndirectCommandsTokenCount >= 32)
2621 Записывает в ExtensionFlags.HasEXTDeviceGeneratedCommands значение bRequirementsPassed
2622 Если (bRequirementsPassed)
2624   Вызывает UE_LOGF(LogVulkanRHI, Display, "Device Generated Commands Enabled (PipelineCount=%d, SequenceCount=%d)", DeviceGeneratedCommandsProperties.maxIndirectPipelineCount, DeviceGeneratedCommandsProperties.maxIndirectSequenceCount)
2627   Записывает в GRHISupportsShaderBundleDispatch значение true
2628   Записывает в GRHISupportsShaderBundleParallel значение false
```

<a id="sym-1598579"></a>

## FVulkanEXTDeviceGeneratedCommandsExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2632 · function

```
void FVulkanEXTDeviceGeneratedCommandsExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2632–2638

```
2634 Если (bRequirementsPassed)
2636   Вызывает AddToPNext(DeviceCreateInfo, DeviceGeneratedCommandsFeatures)
```

<a id="sym-1598580"></a>

## FVulkanEXTRobustness2Extension::FVulkanEXTRobustness2Extension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2650 · function

```
FVulkanEXTRobustness2Extension::FVulkanEXTRobustness2Extension(FVulkanDevice * InDevice)
```

AST · строки 2650–2654

```
2651 Инициализирует — : FVulkanDeviceExtension(InDevice, VK_EXT_ROBUSTNESS_2_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED)
2653 Записывает в bEnabledInCode значение bEnabledInCode && (GVulkanAllowRobustness2CVar.GetValueOnAnyThread() != 0)
```

<a id="sym-1598581"></a>

## FVulkanEXTRobustness2Extension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2656 · function

```
void FVulkanEXTRobustness2Extension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2656–2660

```
2658 Вызывает ZeroVulkanStruct(Robustness2Features, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_FEATURES_EXT)
2659 Вызывает AddToPNext(PhysicalDeviceFeatures2, Robustness2Features)
```

<a id="sym-1598582"></a>

## FVulkanEXTRobustness2Extension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2662 · function

```
void FVulkanEXTRobustness2Extension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2662–2665

```
2664 Записывает в bRequirementsPassed значение Robustness2Features.robustBufferAccess2 || Robustness2Features.robustImageAccess2 || Robustness2Features.nullDescriptor
```

<a id="sym-1598583"></a>

## FVulkanEXTRobustness2Extension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2667 · function

```
void FVulkanEXTRobustness2Extension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 2667–2674

```
2669 Если (bRequirementsPassed)
2671   Вызывает ZeroVulkanStruct(Robustness2Properties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_PROPERTIES_EXT)
2672   Вызывает AddToPNext(PhysicalDeviceProperties2, Robustness2Properties)
```

<a id="sym-1598584"></a>

## FVulkanEXTRobustness2Extension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2676 · function

```
void FVulkanEXTRobustness2Extension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2676–2685

```
2678 Если (bRequirementsPassed)
2680   Вызывает UE_LOGF(LogVulkanRHI, Display, "Robustness2 Enabled: Buffer=%d (Align SB/UB=%u/%u), Image=%d, NullDescriptor=%d", Robustness2Features.robustBufferAccess2, (uint32)Robustness2Properties.robustStorageBufferAccessSizeAlignment, (uint32)Robustness2Properties.robustUniformBufferAccessSizeAlignment, Robustness2Features.robustImageAccess2, Robustness2Features.nullDescriptor)
```

<a id="sym-1598585"></a>

## FVulkanEXTRobustness2Extension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2687 · function

```
void FVulkanEXTRobustness2Extension::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2687–2693

```
2689 Если (bRequirementsPassed)
2691   Вызывает AddToPNext(DeviceCreateInfo, Robustness2Features)
```

<a id="sym-1598586"></a>

## FlagExtensionSupport

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2702 · function

```
void FlagExtensionSupport(const TArray<VkExtensionProperties> & ExtensionProperties,TArray<TUniquePtr<ExtensionType>> & UEExtensions,uint32 ApiVersion,const ANSICHAR * ExtensionTypeName)
```

AST · строки 2702–2721

```
2705 Вызывает UE_LOGF(LogVulkanRHI, Display, "Found %d available %s extensions :", ExtensionProperties.Num(), ExtensionTypeName)
2706 Перебор — for (const VkExtensionProperties& Extension : ExtensionProperties)
2708   Объявляет — const int32 ExtensionIndex = ExtensionType::FindExtension(UEExtensions, Extension.extensionName);
2709   Объявляет — const bool bFound = (ExtensionIndex != INDEX_NONE);
2710   Объявляет — bool bIsCore = false;
2711   Если (bFound)
2713     Вызывает UEExtensions[ExtensionIndex]->SetSupported()
2716     Записывает в bIsCore значение UEExtensions[ExtensionIndex]->SetCore(ApiVersion)
2719   Вызывает UE_LOGF(LogVulkanRHI, Display, "  %s %s", bIsCore ? "*" : bFound ? "+" : "-", Extension.extensionName)
```

<a id="sym-1598587"></a>

## FVulkanExternalDeviceExtensionWrapper::FVulkanExternalDeviceExtensionWrapper

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2727 · function

```
FVulkanExternalDeviceExtensionWrapper::FVulkanExternalDeviceExtensionWrapper(FVulkanDevice * InDevice,TSharedRef<FVulkanRHIExternalDeviceExtensionBase> InExternalDeviceExtensionBase)
```

AST · строки 2727–2731

```
2728 Инициализирует — : FVulkanDeviceExtension(InDevice, *InExternalDeviceExtensionBase->ExtensionName, VULKAN_EXTENSION_ENABLED) , ExternalDeviceExtensionBase(InExternalDeviceExtensionBase)
2730 Пустое тело функции.
```

<a id="sym-1598588"></a>

## FVulkanExternalDeviceExtensionWrapper::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2733 · function

```
void FVulkanExternalDeviceExtensionWrapper::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 2733–2741

```
2735 Объявляет — VkBaseOutStructure* PropertiesStruct = bRequirementsPassed ? ExternalDeviceExtensionBase->GetPropertiesStruct() : nullptr;
2736 Если (PropertiesStruct)
2738   Записывает в PropertiesStruct->pNext значение (VkBaseOutStructure*)PhysicalDeviceProperties2.pNext
2739   Записывает в PhysicalDeviceProperties2.pNext значение PropertiesStruct
```

<a id="sym-1598589"></a>

## FVulkanExternalDeviceExtensionWrapper::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2743 · function

```
void FVulkanExternalDeviceExtensionWrapper::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2743–2749

```
2745 Если (bRequirementsPassed)
2747   Записывает в bRequirementsPassed значение ExternalDeviceExtensionBase->PropertiesCallback()
```

<a id="sym-1598590"></a>

## FVulkanExternalDeviceExtensionWrapper::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2751 · function

```
void FVulkanExternalDeviceExtensionWrapper::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 2751–2759

```
2753 Объявляет — VkBaseOutStructure* FeaturesStruct = bRequirementsPassed ? ExternalDeviceExtensionBase->GetFeaturesStruct() : nullptr;
2754 Если (FeaturesStruct)
2756   Записывает в FeaturesStruct->pNext значение (VkBaseOutStructure*)PhysicalDeviceFeatures2.pNext
2757   Записывает в PhysicalDeviceFeatures2.pNext значение FeaturesStruct
```

<a id="sym-1598591"></a>

## FVulkanExternalDeviceExtensionWrapper::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2761 · function

```
void FVulkanExternalDeviceExtensionWrapper::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 2761–2767

```
2763 Если (bRequirementsPassed)
2765   Записывает в bRequirementsPassed значение ExternalDeviceExtensionBase->FeaturesCallback()
```

<a id="sym-1598592"></a>

## FVulkanExternalDeviceExtensionWrapper::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2769 · function

```
void FVulkanExternalDeviceExtensionWrapper::PreCreateDevice(VkDeviceCreateInfo & DeviceCreateInfo)
```

AST · строки 2769–2777

```
2771 Объявляет — VkBaseOutStructure* FeaturesStruct = bRequirementsPassed ? ExternalDeviceExtensionBase->GetFeaturesStruct() : nullptr;
2772 Если (FeaturesStruct)
2774   Записывает в FeaturesStruct->pNext значение (VkBaseOutStructure*)DeviceCreateInfo.pNext
2775   Записывает в DeviceCreateInfo.pNext значение FeaturesStruct
```

<a id="sym-1598593"></a>

## FVulkanDeviceExtension::GetUESupportedDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2785 · function

```
FVulkanDeviceExtensionArray FVulkanDeviceExtension::GetUESupportedDeviceExtensions(FVulkanDevice * InDevice,uint32 ApiVersion)
```

AST с фрагментами · строки 2785–2941

```
2787 Объявляет — FVulkanDeviceExtensionArray OutUEDeviceExtensions;
2789 Операция — #define ADD_SIMPLE_EXTENSION(EXTENSION_NAME, ENABLED_IN_CODE, PROMOTED_VER, FLAG_SETTER) \ OutUEDeviceExtensions.Add(MakeUnique<FVulkanDeviceExtension>(InDevice, EXTENSION_NAME, ENABLED_IN_CODE, PROMOTED_VER, FLAG_SETTER, FVulkanExtensionBase::AutoActivate))
2792 Операция — #define ADD_EXTERNAL_EXTENSION(EXTENSION_NAME, ENABLED_IN_CODE, PROMOTED_VER, FLAG_SETTER) \ OutUEDeviceExtensions.Add(MakeUnique<FVulkanDeviceExtension>(InDevice, EXTENSION_NAME, ENABLED_IN_CODE, PROMOTED_VER, FLAG_SETTER, FVulkanExtensionBase::ManuallyActivate))
2795 Операция — #define ADD_CUSTOM_EXTENSION(EXTENSION_CLASS) \ OutUEDeviceExtensions.Add(MakeUnique<EXTENSION_CLASS>(InDevice));
2801 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_SWAPCHAIN_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED, nullptr)
2802 Вызывает ADD_SIMPLE_EXTENSION(VK_EXT_MEMORY_BUDGET_EXTENSION_NAME, VULKAN_SUPPORTS_MEMORY_BUDGET, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasMemoryBudget))
2803 Вызывает ADD_SIMPLE_EXTENSION(VK_EXT_MEMORY_PRIORITY_EXTENSION_NAME, VULKAN_SUPPORTS_MEMORY_PRIORITY, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasMemoryPriority))
2804 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_CREATE_RENDERPASS_2_EXTENSION_NAME, VULKAN_SUPPORTS_RENDERPASS2, VK_API_VERSION_1_2, DEVICE_EXT_FLAG_SETTER(HasKHRRenderPass2))
2805 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_DEFERRED_HOST_OPERATIONS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasDeferredHostOperations))
2806 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_SPIRV_1_4_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2, DEVICE_EXT_FLAG_SETTER(HasSPIRV_14))
2807 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_SHADER_FLOAT_CONTROLS_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2, DEVICE_EXT_FLAG_SETTER(HasShaderFloatControls))
2808 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_IMAGE_FORMAT_LIST_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_2, DEVICE_EXT_FLAG_SETTER(HasKHRImageFormatList))
2809 Вызывает ADD_SIMPLE_EXTENSION(VK_EXT_VALIDATION_CACHE_EXTENSION_NAME, VULKAN_SUPPORTS_VALIDATION_CACHE, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasEXTValidationCache))
2810 Вызывает ADD_SIMPLE_EXTENSION(VK_EXT_LOAD_STORE_OP_NONE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4, DEVICE_EXT_FLAG_SETTER(HasEXTLoadStoreOpNone))
2811 Вызывает ADD_SIMPLE_EXTENSION(VK_QCOM_RENDER_PASS_SHADER_RESOLVE_EXTENSION_NAME, VULKAN_SUPPORTS_QCOM_RENDERPASS_SHADER_RESOLVE, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasQcomRenderPassShaderResolve))
2812 Вызывает ADD_SIMPLE_EXTENSION(VK_EXT_TOOLING_INFO_EXTENSION_NAME, VULKAN_HAS_DEBUGGING_ENABLED || VULKAN_ENABLE_DRAW_MARKERS, VK_API_VERSION_1_3, DEVICE_EXT_FLAG_SETTER(HasEXTToolingInfo))
2813 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_PIPELINE_LIBRARY_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED, DEVICE_EXT_FLAG_SETTER(HasKHRPipelineLibrary))
2814 Вызывает ADD_SIMPLE_EXTENSION(VK_KHR_PUSH_DESCRIPTOR_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VK_API_VERSION_1_4, DEVICE_EXT_FLAG_SETTER(HasKHRPushDescriptors))
2817 Вызывает ADD_EXTERNAL_EXTENSION(VK_EXT_DEBUG_MARKER_EXTENSION_NAME, VULKAN_HAS_DEBUGGING_ENABLED || VULKAN_ENABLE_DRAW_MARKERS, VULKAN_EXTENSION_NOT_PROMOTED, nullptr)
2821 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRDriverPropertiesExtension)
2822 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRMaintenance4Extension)
2823 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRMaintenance5Extension)
2824 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRMaintenance6Extension)
2825 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRMaintenance7Extension)
2826 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRMaintenance9Extension)
2827 Вызывает ADD_CUSTOM_EXTENSION(FVulkanShaderAtomicInt64Extension)
2828 Вызывает ADD_CUSTOM_EXTENSION(FVulkanShaderImageAtomicInt64Extension)
2829 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTScalarBlockLayoutExtension)
2830 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTShaderViewportIndexLayerExtension)
2831 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRSeparateDepthStencilLayoutsExtension)
2832 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRSynchronization2)
2833 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRFragmentShadingRateExtension)
2834 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTFragmentDensityMapExtension)
2835 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTFragmentDensityMap2Extension)
2836 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTFragmentDensityMapOffsetExtension)
2837 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRMultiviewExtension)
2838 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRGetMemoryRequirements2Extension)
2839 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTDescriptorIndexingExtension)
2840 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTHostQueryResetExtension)
2841 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTSubgroupSizeControlExtension)
2842 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTCalibratedTimestampsExtension)
2843 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTDescriptorBuffer)
2844 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTDeviceFaultExtension)
2845 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTDeviceAddressBindingReportExtension)
2846 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTShaderDemoteToHelperInvocationExtension)
2847 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHR16BitStorageExtension)
2848 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRShaderFloat16Int8Extension)
2849 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRDepthStencilResolveExtension)
2850 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTImageRobustnessExtension)
2851 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTPipelineCreationCacheControlExtension)
2852 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRFragmentShaderBarycentricExtension)
2853 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRComputeShaderDerivatives)
2854 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRSamplerYcbcrConversionExtension)
2855 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRTimelineSemaphoreExtension)
2856 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTMeshShaderExtension)
2857 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTImageCompressionControlExtension)
2858 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTGraphicsPipelineLibraryExtension)
2859 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTMutableDescriptorTypeExtension)
2860 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRDynamicRenderingExtension)
2861 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRDynamicRenderingLocalReadExtension)
2862 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRDynamicRenderingUnusedAttachmentsExtension)
2863 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTExtendedDynamicStateExtension)
2864 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTExtendedDynamicState2Extension)
2865 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTExtendedDynamicState3Extension)
2866 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTVertexInputDynamicStateExtension)
2867 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTShaderObjectExtension)
2868 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTHostImageCopyExtension)
2869 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTDeviceGeneratedCommandsExtension)
2870 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTRobustness2Extension)
2871 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRShaderUntypedPointersExtension)
2872 Вызывает ADD_CUSTOM_EXTENSION(FVulkanEXTDescriptorHeapExtension)
2875 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRBufferDeviceAddressExtension)
2876 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRAccelerationStructureExtension)
2877 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRRayTracingPipelineExtension)
2878 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRRayQueryExtension)
2879 Вызывает ADD_CUSTOM_EXTENSION(FVulkanKHRRayTracingPositionFetchExtension)
2882 Вызывает ADD_CUSTOM_EXTENSION(FVulkanAMDBufferMarkerExtension)
2883 Вызывает ADD_CUSTOM_EXTENSION(FVulkanNVDeviceDiagnosticCheckpointsExtension)
2884 Вызывает ADD_CUSTOM_EXTENSION(FVulkanNVDeviceDiagnosticConfigExtension)
2885 Вызывает ADD_CUSTOM_EXTENSION(FVulkanNVRayTracingValidationExtension)
2886 Вызывает ADD_CUSTOM_EXTENSION(FVulkanNVRayTracingLinearSweptSphereExtension)
2889 Вызывает FVulkanPlatform::GetDeviceExtensions(InDevice, OutUEDeviceExtensions)
2892 Перебор — for (TSharedRef<FVulkanRHIExternalDeviceExtensionBase>& ExtensionBase : ExternalExtensions)
2894   Объявляет — const int32 ExtensionIndex = FindExtension(OutUEDeviceExtensions, *ExtensionBase->ExtensionName);
2895   Если (ExtensionIndex == INDEX_NONE)
2897     Вызывает OutUEDeviceExtensions.Add(MakeUnique<FVulkanExternalDeviceExtensionWrapper>(InDevice, ExtensionBase))
2898     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Adding externally requested extension: %s", *ExtensionBase->ExtensionName)
2900   Иначе
2902     Вызывает OutUEDeviceExtensions[ExtensionIndex]->SetActivated()
2903     Вызывает ExtensionBase->DuplicateCallback()
2908 Вызывает FVulkanDeviceExtension::ExternalExtensions.Empty()
2912 Если (IHeadMountedDisplayModule::IsAvailable())
2914   Записывает в FVulkanDynamicRHI::HMDVulkanExtensions значение IHeadMountedDisplayModule::Get().GetVulkanExtensions()
2916 Если (FVulkanDynamicRHI::HMDVulkanExtensions.IsValid())
2918   Объявляет — TArray<const ANSICHAR*> HMDExtensions;
2919   Вызывает FVulkanDynamicRHI::HMDVulkanExtensions->GetVulkanDeviceExtensionsRequired(InDevice->GetPhysicalHandle(), HMDExtensions)
2921   Перебор — for (const ANSICHAR* ExtensionName : HMDExtensions)
2923     Объявляет — const int32 ExtensionIndex = FindExtension(OutUEDeviceExtensions, ExtensionName);
2924     Если (ExtensionIndex == INDEX_NONE)
2926       Вызывает OutUEDeviceExtensions.Add(MakeUnique<FVulkanExternalDeviceExtensionWrapper>(InDevice, MakeShared<FVulkanRHIExternalDeviceExtensionBase>(ExtensionName)))
2927       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Adding HMD requested extension: %s", ExtensionName)
2934 Вызывает FlagExtensionSupport(GetDriverSupportedDeviceExtensions(InDevice->GetPhysicalHandle()), OutUEDeviceExtensions, ApiVersion, "device")
2936 Операция — #undef ADD_SIMPLE_EXTENSION
2937 Операция — #undef ADD_EXTERNAL_EXTENSION
2938 Операция — #undef ADD_CUSTOM_EXTENSION
2940 Возвращает OutUEDeviceExtensions
```

<a id="sym-1598594"></a>

## FVulkanEXTValidationFeaturesExtension::FVulkanEXTValidationFeaturesExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2965 · function

```
FVulkanEXTValidationFeaturesExtension::FVulkanEXTValidationFeaturesExtension()
```

AST · строки 2965–2967

```
2966 Инициализирует — : FVulkanInstanceExtension(VK_EXT_VALIDATION_FEATURES_EXTENSION_NAME, VULKAN_HAS_DEBUGGING_ENABLED & VULKAN_HAS_VALIDATION_FEATURES, VULKAN_EXTENSION_NOT_PROMOTED, nullptr, FVulkanExtensionBase::ManuallyActivate)
2967 Пустое тело функции.
```

<a id="sym-1598595"></a>

## FVulkanEXTValidationFeaturesExtension::PreCreateInstance

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2969 · function

```
void FVulkanEXTValidationFeaturesExtension::PreCreateInstance(VkInstanceCreateInfo & InstanceCreateInfo,FOptionalVulkanInstanceExtensions & ExtensionFlags)
```

AST · строки 2969–3010

```
2971 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
2972   Вызывает check(GValidationCvar.GetValueOnAnyThread() > 0)
2974   Объявляет — auto GetValidationFeaturesEnabled = []() { TArray<VkValidationFeatureEnableEXT> Features; const int32 GPUValidationValue = GGPUValidationCvar.GetValueOnAnyThread(); if (GPUValidationValue > 0) { Features.Add(VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_EXT); if (GPUValidationValue > 1) { Features.Add(VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_RESERVE_BINDING_SLOT_EXT); } } if (FParse::Param(FCommandLine::Get(), TEXT("vulkanbestpractices"))) { Features.Add(VK_VALIDATION_FEATURE_ENABLE_BEST_PRACTICES_EXT); } if (FParse::Param(FCommandLine::Get(), TEXT("vulkandebugsync"))) { Features.Add(VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT); } return Features; };
3000   Записывает в ValidationFeaturesEnabled значение GetValidationFeaturesEnabled()
3002   Если (ValidationFeaturesEnabled.Num())
3004     Вызывает ZeroVulkanStruct(ValidationFeatures, VK_STRUCTURE_TYPE_VALIDATION_FEATURES_EXT)
3005     Записывает в ValidationFeatures.enabledValidationFeatureCount значение (uint32)ValidationFeaturesEnabled.Num()
3006     Записывает в ValidationFeatures.pEnabledValidationFeatures значение ValidationFeaturesEnabled.GetData()
3007     Вызывает AddToPNext(InstanceCreateInfo, ValidationFeatures)
```

<a id="sym-1598596"></a>

## FVulkanEXTValidationFeaturesExtension::PreCreateInstance::__anondbbe57770302

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 2975 · function

```
FVulkanEXTValidationFeaturesExtension::PreCreateInstance::__anondbbe57770302()
```

Лямбда AST · строки 2975–2998

```
2974 Захват лямбды — []
2976 Объявляет — TArray<VkValidationFeatureEnableEXT> Features;
2977 Объявляет — const int32 GPUValidationValue = GGPUValidationCvar.GetValueOnAnyThread();
2978 Если (GPUValidationValue > 0)
2980   Вызывает Features.Add(VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_EXT)
2981   Если (GPUValidationValue > 1)
2983     Вызывает Features.Add(VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_RESERVE_BINDING_SLOT_EXT)
2987 Если (FParse::Param(FCommandLine::Get(), TEXT("vulkanbestpractices")))
2989   Вызывает Features.Add(VK_VALIDATION_FEATURE_ENABLE_BEST_PRACTICES_EXT)
2992 Если (FParse::Param(FCommandLine::Get(), TEXT("vulkandebugsync")))
2994   Вызывает Features.Add(VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT)
2997 Возвращает Features
```

<a id="sym-1598597"></a>

## FVulkanInstanceExtension::GetUESupportedInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 3020 · function

```
FVulkanInstanceExtensionArray FVulkanInstanceExtension::GetUESupportedInstanceExtensions(uint32 ApiVersion)
```

AST · строки 3020–3077

```
3022 Объявляет — FVulkanInstanceExtensionArray OutUEInstanceExtensions;
3025 Вызывает OutUEInstanceExtensions.Add(MakeUnique<FVulkanInstanceExtension>(VK_KHR_SURFACE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
3026 Вызывает OutUEInstanceExtensions.Add(MakeUnique<FVulkanInstanceExtension>(VK_EXT_SWAPCHAIN_COLOR_SPACE_EXTENSION_NAME, VULKAN_EXTENSION_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED))
3029 Вызывает OutUEInstanceExtensions.Add(MakeUnique<FVulkanInstanceExtension>(VK_EXT_DEBUG_UTILS_EXTENSION_NAME, VULKAN_HAS_DEBUGGING_ENABLED, VULKAN_EXTENSION_NOT_PROMOTED, nullptr, FVulkanExtensionBase::ManuallyActivate))
3032 Вызывает OutUEInstanceExtensions.Add(MakeUnique<FVulkanEXTValidationFeaturesExtension>())
3036 Вызывает FVulkanPlatform::GetInstanceExtensions(OutUEInstanceExtensions)
3039 Объявляет — auto ActivateExternalExtensions = [&] (TArray<const ANSICHAR*> Extensions, const ANSICHAR* Requester) { for (const ANSICHAR* ExtensionName : Extensions) { const int32 ExtensionIndex = FindExtension(OutUEInstanceExtensions, ExtensionName); if (ExtensionIndex == INDEX_NONE) { OutUEInstanceExtensions.Add(MakeUnique<FVulkanInstanceExtension>(ExtensionName, VULKAN_EXTENSION_ENABLED)); UE_LOGF(LogVulkanRHI, Warning, "%s requested instance extension [%s] isn't part of the engine's core extension list. Adding it on-the-fly...", Requester, ExtensionName); } else { OutUEInstanceExtensions[ExtensionIndex]->SetActivated(); } } };
3058 Если (IHeadMountedDisplayModule::IsAvailable())
3060   Записывает в FVulkanDynamicRHI::HMDVulkanExtensions значение IHeadMountedDisplayModule::Get().GetVulkanExtensions()
3062 Если (FVulkanDynamicRHI::HMDVulkanExtensions.IsValid())
3064   Объявляет — TArray<const ANSICHAR*> HMDExtensions;
3065   Вызывает FVulkanDynamicRHI::HMDVulkanExtensions->GetVulkanInstanceExtensionsRequired(HMDExtensions)
3066   Вызывает ActivateExternalExtensions(HMDExtensions, "HMD")
3071 Вызывает ActivateExternalExtensions(ExternalExtensions, "Externally")
3074 Вызывает FlagExtensionSupport(GetDriverSupportedInstanceExtensions(), OutUEInstanceExtensions, ApiVersion, "instance")
3076 Возвращает OutUEInstanceExtensions
```

<a id="sym-1598598"></a>

## FVulkanInstanceExtension::GetUESupportedInstanceExtensions::__anondbbe57770402

Source/Runtime/VulkanRHI/Private/VulkanExtensions.cpp, строка 3039 · function

```
FVulkanInstanceExtension::GetUESupportedInstanceExtensions::__anondbbe57770402(TArray<const ANSICHAR*> Extensions, const ANSICHAR* Requester)
```

Лямбда AST · строки 3039–3053

```
3039 Захват лямбды — [&]
3040 Перебор — for (const ANSICHAR* ExtensionName : Extensions)
3042   Объявляет — const int32 ExtensionIndex = FindExtension(OutUEInstanceExtensions, ExtensionName);
3043   Если (ExtensionIndex == INDEX_NONE)
3045     Вызывает OutUEInstanceExtensions.Add(MakeUnique<FVulkanInstanceExtension>(ExtensionName, VULKAN_EXTENSION_ENABLED))
3046     Вызывает UE_LOGF(LogVulkanRHI, Warning, "%s requested instance extension [%s] isn't part of the engine's core extension list. Adding it on-the-fly...", Requester, ExtensionName)
3048   Иначе
3050     Вызывает OutUEInstanceExtensions[ExtensionIndex]->SetActivated()
```

<a id="sym-1598599"></a>

## FVulkanExtensionBase::FVulkanExtensionBase

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 44 · function

```
FVulkanExtensionBase::FVulkanExtensionBase(const ANSICHAR * InExtensionName,int32 InEnabledInCode,uint32 InPromotedVersion,EExtensionActivation InActivation)
```

AST · строки 44–51

```
45 Инициализирует — : ExtensionName(InExtensionName) , PromotedVersion(InPromotedVersion) , bEnabledInCode(InEnabledInCode == VULKAN_EXTENSION_ENABLED) , bSupported(false) , bActivated(InActivation == EExtensionActivation::AutoActivate) , bCore(false)
51 Пустое тело функции.
```

<a id="sym-1598600"></a>

## FVulkanExtensionBase::~FVulkanExtensionBase

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 53 · prototype

```
FVulkanExtensionBase::~FVulkanExtensionBase()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1598601"></a>

## FVulkanExtensionBase::SetSupported

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 55 · function

```
void FVulkanExtensionBase::SetSupported()
```

Выполняет присваивание bSupported из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в bSupported значение true
```

<a id="sym-1598602"></a>

## FVulkanExtensionBase::SetActivated

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 56 · function

```
void FVulkanExtensionBase::SetActivated()
```

Выполняет присваивание bActivated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в bActivated значение true
```

<a id="sym-1598603"></a>

## FVulkanExtensionBase::SetCore

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 57 · function

```
bool FVulkanExtensionBase::SetCore(uint32 ApiVersion)
```

AST · строки 57–57

```
57 Возвращает (bCore = (ApiVersion >= PromotedVersion))
```

<a id="sym-1598604"></a>

## FVulkanExtensionBase::GetExtensionName

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 59 · function

```
const ANSICHAR * FVulkanExtensionBase::GetExtensionName() const
```

AST · строки 59–59

```
59 Возвращает ExtensionName
```

<a id="sym-1598605"></a>

## FVulkanExtensionBase::IsEnabled

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 60 · function

```
bool FVulkanExtensionBase::IsEnabled() const
```

AST · строки 60–60

```
60 Возвращает bEnabledInCode
```

<a id="sym-1598606"></a>

## FVulkanExtensionBase::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 61 · function

```
bool FVulkanExtensionBase::IsSupported() const
```

AST · строки 61–61

```
61 Возвращает bSupported
```

<a id="sym-1598607"></a>

## FVulkanExtensionBase::IsCore

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 62 · function

```
bool FVulkanExtensionBase::IsCore()
```

AST · строки 62–62

```
62 Возвращает bCore
```

<a id="sym-1598608"></a>

## FVulkanExtensionBase::InUse

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 64 · function

```
bool FVulkanExtensionBase::InUse() const
```

AST · строки 64–67

```
66 Возвращает bEnabledInCode && bSupported && bActivated
```

<a id="sym-1598609"></a>

## FVulkanExtensionBase::FindExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 70 · function

```
int32 FVulkanExtensionBase::FindExtension(const TArray<TUniquePtr<ExtensionType>> & UEExtensions,const ANSICHAR * ExtensionName)
```

AST · строки 70–80

```
72 Цикл — for (int32 Index = 0; Index < UEExtensions.Num(); ++Index)
74   Если (!FCStringAnsi::Strcmp(UEExtensions[Index]->GetExtensionName(), ExtensionName))
76     Возвращает Index
79 Возвращает INDEX_NONE
```

<a id="sym-1598610"></a>

## FVulkanDeviceExtension::FVulkanDeviceExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 105 · function

```
FVulkanDeviceExtension::FVulkanDeviceExtension(FVulkanDevice * InDevice,const ANSICHAR * InExtensionName,int32 InEnabledInCode,uint32 InPromotedVersion=VULKAN_EXTENSION_NOT_PROMOTED,TUniqueFunction<void (FOptionalVulkanDeviceExtensions & ExtensionFlags)> && InFlagSetter=nullptr,EExtensionActivation InActivation=FVulkanExtensionBase::AutoActivate)
```

AST · строки 105–110

```
106 Инициализирует — : FVulkanExtensionBase(InExtensionName, InEnabledInCode, InPromotedVersion, InActivation) , Device(InDevice) , FlagSetter(MoveTemp(InFlagSetter)) , bRequirementsPassed(true)
110 Пустое тело функции.
```

<a id="sym-1598611"></a>

## FVulkanDeviceExtension::GetUESupportedDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 112 · prototype

```
FVulkanDeviceExtensionArray FVulkanDeviceExtension::GetUESupportedDeviceExtensions(FVulkanDevice * InDevice,uint32 ApiVersion)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598593)

<a id="sym-1598612"></a>

## FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 113 · prototype

```
TArray<VkExtensionProperties> FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions(VkPhysicalDevice Gpu,const ANSICHAR * LayerName=nullptr)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598324)

<a id="sym-1598613"></a>

## FVulkanDeviceExtension::PrePhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 115 · function

```
void FVulkanDeviceExtension::PrePhysicalDeviceProperties(VkPhysicalDeviceProperties2KHR & PhysicalDeviceProperties2)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1598614"></a>

## FVulkanDeviceExtension::PostPhysicalDeviceProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 116 · function

```
void FVulkanDeviceExtension::PostPhysicalDeviceProperties(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1598615"></a>

## FVulkanDeviceExtension::PrePhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 118 · function

```
void FVulkanDeviceExtension::PrePhysicalDeviceFeatures(VkPhysicalDeviceFeatures2KHR & PhysicalDeviceFeatures2)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1598616"></a>

## FVulkanDeviceExtension::PostPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 119 · function

```
void FVulkanDeviceExtension::PostPhysicalDeviceFeatures(FOptionalVulkanDeviceExtensions & ExtensionFlags)
```

AST · строки 119–125

```
121 Если (FlagSetter)
123   Вызывает FlagSetter(ExtensionFlags)
```

<a id="sym-1598617"></a>

## FVulkanDeviceExtension::PreCreateDevice

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 127 · function

```
void FVulkanDeviceExtension::PreCreateDevice(VkDeviceCreateInfo & DeviceInfo)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1598618"></a>

## FVulkanDeviceExtension::GetDeviceExtensionProperties

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 133 · prototype

```
struct:FOptionalVulkanDeviceExtensionProperties & FVulkanDeviceExtension::GetDeviceExtensionProperties()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598323)

<a id="sym-1598619"></a>

## FVulkanInstanceExtension::FVulkanInstanceExtension

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 148 · function

```
FVulkanInstanceExtension::FVulkanInstanceExtension(const ANSICHAR * InExtensionName,int32 InEnabledInCode,uint32 InPromotedVersion=VULKAN_EXTENSION_NOT_PROMOTED,TUniqueFunction<void (FOptionalVulkanInstanceExtensions & ExtensionFlags)> && InFlagSetter=nullptr,EExtensionActivation InActivation=FVulkanExtensionBase::AutoActivate)
```

AST · строки 148–151

```
149 Инициализирует — : FVulkanExtensionBase(InExtensionName, InEnabledInCode, InPromotedVersion, InActivation) , FlagSetter(MoveTemp(InFlagSetter))
151 Пустое тело функции.
```

<a id="sym-1598620"></a>

## FVulkanInstanceExtension::GetUESupportedInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 153 · prototype

```
FVulkanInstanceExtensionArray FVulkanInstanceExtension::GetUESupportedInstanceExtensions(uint32 ApiVersion)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598597)

<a id="sym-1598621"></a>

## FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 154 · prototype

```
TArray<VkExtensionProperties> FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions(const ANSICHAR * LayerName=nullptr)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598326)

<a id="sym-1598622"></a>

## FVulkanInstanceExtension::PreCreateInstance

Source/Runtime/VulkanRHI/Private/VulkanExtensions.h, строка 156 · function

```
void FVulkanInstanceExtension::PreCreateInstance(VkInstanceCreateInfo & CreateInfo,FOptionalVulkanInstanceExtensions & ExtensionFlags)
```

AST · строки 156–162

```
158 Если (FlagSetter)
160   Вызывает FlagSetter(ExtensionFlags)
```

<a id="sym-1598623"></a>

## FVulkanFramebuffer::FVulkanFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 8 · function

```
FVulkanFramebuffer::FVulkanFramebuffer(FVulkanDevice & Device,const FRHISetRenderTargetsInfo & InRTInfo,const FVulkanRenderTargetLayout & RTLayout,const FVulkanRenderPass & RenderPass)
```

AST · строки 8–118

```
9 Инициализирует — : Framebuffer(VK_NULL_HANDLE) , NumColorRenderTargets(InRTInfo.NumColorRenderTargets) , NumColorAttachments(0) , DepthStencilRenderTargetImage(VK_NULL_HANDLE) , DepthStencilResolveRenderTargetImage(VK_NULL_HANDLE) , FragmentDensityImage(VK_NULL_HANDLE)
16 Вызывает FMemory::Memzero(ColorRenderTargetImages)
17 Вызывает FMemory::Memzero(ColorResolveTargetImages)
19 Вызывает AttachmentTextureViews.Empty(RTLayout.GetNumAttachmentDescriptions())
21 Объявляет — uint32 MipIndex = 0;
23 Объявляет — const VkExtent3D& RTExtents = RTLayout.GetExtent3D();
25 Вызывает check(RTExtents.width != 0 && RTExtents.height != 0)
26 Объявляет — uint32 NumLayers = RTExtents.depth;
28 Цикл — for (int32 Index = 0; Index < InRTInfo.NumColorRenderTargets; ++Index)
30   Объявляет — FRHITexture* RHITexture = InRTInfo.ColorRenderTarget[Index].Texture;
31   Если (!RHITexture)
33     Переходит к следующей итерации — continue;
36   Объявляет — FVulkanTexture* Texture = ResourceCast(RHITexture);
38   Записывает в ColorRenderTargetImages[Index] значение Texture->Image
39   Записывает в MipIndex значение InRTInfo.ColorRenderTarget[Index].MipIndex
41   Объявляет — FVulkanView* View = GetColorRenderTargetViewDesc(Texture, MipIndex, InRTInfo.ColorRenderTarget[Index].ArraySliceIndex, RTLayout.GetMultiViewCount(), NumLayers);
42   Вызывает AttachmentTextureViews.Add(View)
44   Операция — ++NumColorAttachments
48   Если (InRTInfo.bHasResolveAttachments && RTLayout.GetHasResolveAttachments() && RTLayout.GetResolveAttachmentReferences()[Index].layout != VK_IMAGE_LAYOUT_UNDEFINED)
50     Объявляет — FRHITexture* ResolveRHITexture = InRTInfo.ColorResolveRenderTarget[Index].Texture;
51     Объявляет — FVulkanTexture* ResolveTexture = ResourceCast(ResolveRHITexture);
52     Записывает в ColorResolveTargetImages[Index] значение ResolveTexture->Image
54     Если (FVulkanView* ResolveView = GetColorResolveTargetViewDesc(ResolveTexture, MipIndex, InRTInfo.ColorRenderTarget[Index].ArraySliceIndex))
56       Вызывает AttachmentTextureViews.Add(ResolveView)
61 Если (RTLayout.GetHasDepthStencil())
63   Объявляет — FVulkanTexture* Texture = ResourceCast(InRTInfo.DepthStencilRenderTarget.Texture);
64   Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
65   Записывает в DepthStencilRenderTargetImage значение Texture->Image
67   Вызывает check(Texture->PartialView)
68   Записывает в PartialDepthTextureView значение Texture->PartialView
70   Объявляет — FVulkanView* View = GetDepthStencilTargetViewDesc(Texture, InRTInfo.NumColorRenderTargets, MipIndex, RTLayout.GetMultiViewCount(), NumLayers);
71   Вызывает AttachmentTextureViews.Add(View)
73   Если (RTLayout.GetHasDepthStencilResolve() && RTLayout.GetDepthStencilResolveAttachmentReference()->layout != VK_IMAGE_LAYOUT_UNDEFINED)
75     Объявляет — FRHITexture* ResolveRHITexture = InRTInfo.DepthStencilResolveRenderTarget.Texture;
76     Объявляет — FVulkanTexture* ResolveTexture = ResourceCast(ResolveRHITexture);
77     Записывает в DepthStencilResolveRenderTargetImage значение ResolveTexture->Image
79     Если (FVulkanView* ResolveView = GetDepthStencilResolveTargetViewDesc(ResolveTexture, MipIndex))
81       Вызывает AttachmentTextureViews.Add(ResolveView)
86 Если (GRHISupportsAttachmentVariableRateShading && RTLayout.GetHasFragmentDensityAttachment())
88   Объявляет — FVulkanTexture* Texture = ResourceCast(InRTInfo.ShadingRateTexture);
89   Записывает в FragmentDensityImage значение Texture->Image
90   Объявляет — FVulkanView* View = GetFragmentDensityAttachmentViewDesc(Texture, MipIndex);
91   Вызывает AttachmentTextureViews.Add(View)
94 Объявляет — TArray<VkImageView> AttachmentViews;
95 Вызывает AttachmentViews.Reserve(AttachmentTextureViews.Num())
96 Перебор — for (FVulkanView const* View : AttachmentTextureViews)
98   Вызывает AttachmentViews.Add(View->GetTextureView().View)
101 Объявляет — VkFramebufferCreateInfo CreateInfo;
102 Вызывает ZeroVulkanStruct(CreateInfo, VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO)
103 Записывает в CreateInfo.renderPass значение RenderPass.GetHandle()
104 Записывает в CreateInfo.attachmentCount значение AttachmentViews.Num()
105 Записывает в CreateInfo.pAttachments значение AttachmentViews.GetData()
106 Записывает в CreateInfo.width значение RTExtents.width
107 Записывает в CreateInfo.height значение RTExtents.height
108 Записывает в CreateInfo.layers значение NumLayers
110 Вызывает VERIFYVULKANRESULT_EXPANDED(VulkanRHI::vkCreateFramebuffer(Device.GetHandle(), &CreateInfo, VULKAN_CPU_ALLOCATOR, &Framebuffer))
112 Записывает в RenderArea.offset.x значение 0
113 Записывает в RenderArea.offset.y значение 0
114 Записывает в RenderArea.extent.width значение RTExtents.width
115 Записывает в RenderArea.extent.height значение RTExtents.height
117 Вызывает INC_DWORD_STAT(STAT_VulkanNumFrameBuffers)
```

<a id="sym-1598624"></a>

## FVulkanFramebuffer::~FVulkanFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 120 · function

```
FVulkanFramebuffer::~FVulkanFramebuffer()
```

Передаёт управление ensure с аргументами Framebuffer == VK_NULL_HANDLE. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает ensure(Framebuffer == VK_NULL_HANDLE)
```

<a id="sym-1598625"></a>

## FVulkanFramebuffer::GetColorRenderTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 125 · function

```
FVulkanView * FVulkanFramebuffer::GetColorRenderTargetViewDesc(FVulkanTexture * Texture,uint32 MipIndex,int32 SliceIndex,uint32 MultiViewCount,uint32 & InOutNumLayers)
```

AST · строки 125–176

```
127 Если (!ensure(Texture->Image != VK_NULL_HANDLE))
129   Вызывает UE_LOGF(LogVulkanRHI, Error, "[%hs] VK_NULL_HANDLE", __FUNCTION__)
130   Возвращает nullptr
133 Объявляет — FVulkanTextureViewDesc ViewDesc = GetDefaultRenderTargetViewDesc(*Texture, MipIndex, SliceIndex);
134 Объявляет — const VkImageViewType TextureType = Texture->GetViewType();
135 Если (TextureType == VK_IMAGE_VIEW_TYPE_2D || TextureType == VK_IMAGE_VIEW_TYPE_2D_ARRAY)
137   Если (SliceIndex == -1)
139     Записывает в ViewDesc.ArraySliceIndex значение 0
141   Иначе
143     Записывает в ViewDesc.NumArraySlices значение 1
144     Вызывает check(static_cast<uint32>(SliceIndex) < Texture->GetNumberOfArrayLevels())
149   Записывает в InOutNumLayers значение MultiViewCount == 0 && SliceIndex == -1 ? Texture->GetNumberOfArrayLevels() : 1
151 Иначе
151   Если (TextureType == VK_IMAGE_VIEW_TYPE_CUBE || TextureType == VK_IMAGE_VIEW_TYPE_CUBE_ARRAY)
154     Вызывает INC_DWORD_STAT(STAT_VulkanNumImageViews)
156     Записывает в ViewDesc.ViewType значение VK_IMAGE_VIEW_TYPE_2D
157     Записывает в ViewDesc.ArraySliceIndex значение SliceIndex
158     Записывает в ViewDesc.NumArraySlices значение 1
160   Иначе
160     Если (TextureType == VK_IMAGE_VIEW_TYPE_3D)
162       Записывает в ViewDesc.ViewType значение VK_IMAGE_VIEW_TYPE_2D_ARRAY
163       Записывает в ViewDesc.ArraySliceIndex значение 0
164       Записывает в ViewDesc.NumArraySlices значение Texture->GetDesc().Depth
166     Иначе
168       Вызывает ensure(false)
169       Вызывает UE_LOGF(LogVulkanRHI, Error, "[%hs] Invalid texture type", __FUNCTION__)
170       Возвращает nullptr
173 Объявляет — const VkImageUsageFlags ImageUsageFlags = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | (Texture->ImageUsageFlags & VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT);
174 Записывает в ViewDesc.ImageUsageFlags значение ImageUsageFlags
175 Возвращает Texture->FindOrAddInternalView(ViewDesc)
```

<a id="sym-1598626"></a>

## FVulkanFramebuffer::GetColorResolveTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 178 · function

```
FVulkanView * FVulkanFramebuffer::GetColorResolveTargetViewDesc(FVulkanTexture * ResolveTexture,uint32 MipIndex,int32 ArraySliceIndex)
```

AST · строки 178–185

```
181 Возвращает ensure(ResolveTexture->GetViewType() == VK_IMAGE_VIEW_TYPE_2D || ResolveTexture->GetViewType() == VK_IMAGE_VIEW_TYPE_2D_ARRAY) ? ResolveTexture->FindOrAddInternalView(GetDefaultRenderTargetViewDesc(*ResolveTexture, MipIndex, FMath::Max(0, ArraySliceIndex))) : nullptr
```

<a id="sym-1598627"></a>

## FVulkanFramebuffer::GetDepthStencilTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 187 · function

```
FVulkanView * FVulkanFramebuffer::GetDepthStencilTargetViewDesc(FVulkanTexture * Texture,uint32 NumColorAttachments,uint32 MipIndex,uint32 MultiViewCount,uint32 & InOutNumLayers)
```

AST · строки 187–218

```
189 Объявляет — const VkImageViewType TextureType = Texture->GetViewType();
190 Если (!ensure(TextureType == VK_IMAGE_VIEW_TYPE_2D || TextureType == VK_IMAGE_VIEW_TYPE_2D_ARRAY || TextureType == VK_IMAGE_VIEW_TYPE_CUBE))
192   Возвращает nullptr
195 Объявляет — FVulkanTextureViewDesc ViewDesc = GetDefaultRenderTargetViewDesc(*Texture, MipIndex, MultiViewCount);
196 Если (NumColorAttachments == 0 && TextureType == VK_IMAGE_VIEW_TYPE_CUBE)
198   Записывает в InOutNumLayers значение 6
199   Записывает в ViewDesc.ArraySliceIndex значение 0
200   Записывает в ViewDesc.NumArraySlices значение 6
201   Возвращает Texture->FindOrAddInternalView(ViewDesc)
203 Иначе
203   Если (TextureType == VK_IMAGE_VIEW_TYPE_2D || TextureType == VK_IMAGE_VIEW_TYPE_2D_ARRAY)
206     Записывает в ViewDesc.ArraySliceIndex значение 0
210     Записывает в InOutNumLayers значение MultiViewCount == 0 ? Texture->GetNumberOfArrayLevels() : 1
212     Возвращает Texture->FindOrAddInternalView(ViewDesc)
214   Иначе
216     Возвращает Texture->DefaultView
```

<a id="sym-1598628"></a>

## FVulkanFramebuffer::GetDepthStencilResolveTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 220 · function

```
FVulkanView * FVulkanFramebuffer::GetDepthStencilResolveTargetViewDesc(FVulkanTexture * ResolveTexture,uint32 MipIndex)
```

AST · строки 220–227

```
223 Возвращает ensure(ResolveTexture->GetViewType() == VK_IMAGE_VIEW_TYPE_2D || ResolveTexture->GetViewType() == VK_IMAGE_VIEW_TYPE_2D_ARRAY) ? ResolveTexture->FindOrAddInternalView(GetDefaultRenderTargetViewDesc(*ResolveTexture, MipIndex, 0)) : nullptr
```

<a id="sym-1598629"></a>

## FVulkanFramebuffer::GetFragmentDensityAttachmentViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 229 · function

```
FVulkanView * FVulkanFramebuffer::GetFragmentDensityAttachmentViewDesc(FVulkanTexture * Texture,uint32 MipIndex)
```

AST · строки 229–235

```
231 Возвращает ensure(Texture->GetViewType() == VK_IMAGE_VIEW_TYPE_2D || Texture->GetViewType() == VK_IMAGE_VIEW_TYPE_2D_ARRAY) ? Texture->FindOrAddInternalView(GetDefaultRenderTargetViewDesc(*Texture, MipIndex, 0)) : nullptr
```

<a id="sym-1598630"></a>

## FVulkanFramebuffer::GetDefaultRenderTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 237 · function

```
FVulkanTextureViewDesc FVulkanFramebuffer::GetDefaultRenderTargetViewDesc(const FVulkanTexture & Texture,const uint32 MipIndex,const int32 SliceIndex)
```

AST · строки 237–250

```
239 Объявляет — FVulkanTextureViewDesc ViewDesc;
240 Записывает в ViewDesc.ViewType значение Texture.GetViewType()
241 Записывает в ViewDesc.AspectFlags значение Texture.GetFullAspectMask()
242 Записывает в ViewDesc.UEFormat значение Texture.GetDesc().Format
243 Записывает в ViewDesc.Format значение Texture.ViewFormat
244 Записывает в ViewDesc.FirstMip значение MipIndex
245 Записывает в ViewDesc.NumMips значение 1
246 Записывает в ViewDesc.ArraySliceIndex значение SliceIndex
247 Записывает в ViewDesc.NumArraySlices значение Texture.GetNumberOfArrayLevels()
248 Записывает в ViewDesc.bUseIdentitySwizzle значение true
249 Возвращает ViewDesc
```

<a id="sym-1598631"></a>

## FVulkanFramebuffer::Destroy

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 252 · function

```
void FVulkanFramebuffer::Destroy(FVulkanDevice & Device)
```

AST · строки 252–261

```
254 Объявляет — VulkanRHI::FDeferredDeletionQueue2& Queue = Device.GetDeferredDeletionQueue();
257 Вызывает Queue.EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Framebuffer, Framebuffer)
258 Записывает в Framebuffer значение VK_NULL_HANDLE
260 Вызывает DEC_DWORD_STAT(STAT_VulkanNumFrameBuffers)
```

<a id="sym-1598632"></a>

## FVulkanFramebuffer::Matches

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.cpp, строка 263 · function

```
bool FVulkanFramebuffer::Matches(const FRHISetRenderTargetsInfo & InRTInfo) const
```

AST · строки 263–340

```
265 Если (NumColorRenderTargets != InRTInfo.NumColorRenderTargets)
267   Возвращает false
271 Объявляет — const FRHIDepthRenderTargetView& B = InRTInfo.DepthStencilRenderTarget;
272 Если (B.Texture)
274   Объявляет — VkImage AImage = DepthStencilRenderTargetImage;
275   Объявляет — VkImage BImage = ResourceCast(B.Texture)->Image;
276   Если (AImage != BImage)
278     Возвращает false
284 Объявляет — const FRHIDepthRenderTargetView& R = InRTInfo.DepthStencilResolveRenderTarget;
285 Если (R.Texture)
287   Объявляет — VkImage AImage = DepthStencilResolveRenderTargetImage;
288   Объявляет — VkImage BImage = ResourceCast(R.Texture)->Image;
289   Если (AImage != BImage)
291     Возвращает false
297 Объявляет — FRHITexture* Texture = InRTInfo.ShadingRateTexture;
298 Если (Texture)
300   Объявляет — VkImage AImage = FragmentDensityImage;
301   Объявляет — VkImage BImage = ResourceCast(Texture)->Image;
302   Если (AImage != BImage)
304     Возвращает false
309 Объявляет — int32 AttachementIndex = 0;
310 Цикл — for (int32 Index = 0; Index < InRTInfo.NumColorRenderTargets; ++Index)
312   Если (InRTInfo.bHasResolveAttachments)
314     Объявляет — const FRHIRenderTargetView& R = InRTInfo.ColorResolveRenderTarget[Index];
315     Если (R.Texture)
317       Объявляет — VkImage AImage = ColorResolveTargetImages[AttachementIndex];
318       Объявляет — VkImage BImage = ResourceCast(R.Texture)->Image;
319       Если (AImage != BImage)
321         Возвращает false
326   Объявляет — const FRHIRenderTargetView& B = InRTInfo.ColorRenderTarget[Index];
327   Если (B.Texture)
329     Объявляет — VkImage AImage = ColorRenderTargetImages[AttachementIndex];
330     Объявляет — VkImage BImage = ResourceCast(B.Texture)->Image;
331     Если (AImage != BImage)
333       Возвращает false
335     Операция — AttachementIndex++
339 Возвращает true
```

<a id="sym-1598633"></a>

## FVulkanFramebuffer::FVulkanFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 10 · prototype

```
FVulkanFramebuffer::FVulkanFramebuffer(FVulkanDevice & Device,const FRHISetRenderTargetsInfo & InRTInfo,const FVulkanRenderTargetLayout & RTLayout,const FVulkanRenderPass & RenderPass)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598623)

<a id="sym-1598634"></a>

## FVulkanFramebuffer::~FVulkanFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 11 · prototype

```
FVulkanFramebuffer::~FVulkanFramebuffer()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598624)

<a id="sym-1598635"></a>

## FVulkanFramebuffer::Matches

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 13 · prototype

```
bool FVulkanFramebuffer::Matches(const FRHISetRenderTargetsInfo & RTInfo) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598632)

<a id="sym-1598636"></a>

## FVulkanFramebuffer::GetNumColorAttachments

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 15 · function

```
uint32 FVulkanFramebuffer::GetNumColorAttachments() const
```

AST · строки 15–18

```
17 Возвращает NumColorAttachments
```

<a id="sym-1598637"></a>

## FVulkanFramebuffer::Destroy

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 20 · prototype

```
void FVulkanFramebuffer::Destroy(FVulkanDevice & Device)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598631)

<a id="sym-1598638"></a>

## FVulkanFramebuffer::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 22 · function

```
VkFramebuffer FVulkanFramebuffer::GetHandle()
```

AST · строки 22–25

```
24 Возвращает Framebuffer
```

<a id="sym-1598639"></a>

## FVulkanFramebuffer::GetPartialDepthTextureView

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 27 · function

```
const FVulkanView::FTextureView & FVulkanFramebuffer::GetPartialDepthTextureView() const
```

Границы Ctags · строки 27–31

```
29 Вызывает check(PartialDepthTextureView)
30 Возвращает PartialDepthTextureView->GetTextureView()
```

<a id="sym-1598640"></a>

## FVulkanFramebuffer::ContainsRenderTarget

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 38 · function

```
bool FVulkanFramebuffer::ContainsRenderTarget(FRHITexture * Texture) const
```

AST · строки 38–43

```
40 Вызывает ensure(Texture)
41 Объявляет — FVulkanTexture* VulkanTexture = ResourceCast(Texture);
42 Возвращает ContainsRenderTarget(VulkanTexture->Image)
```

<a id="sym-1598641"></a>

## FVulkanFramebuffer::ContainsRenderTarget

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 45 · function

```
bool FVulkanFramebuffer::ContainsRenderTarget(VkImage Image) const
```

AST · строки 45–57

```
47 Вызывает ensure(Image != VK_NULL_HANDLE)
48 Цикл — for (uint32 Index = 0; Index < NumColorAttachments; ++Index)
50   Если (ColorRenderTargetImages[Index] == Image)
52     Возвращает true
56 Возвращает (DepthStencilRenderTargetImage == Image)
```

<a id="sym-1598642"></a>

## FVulkanFramebuffer::GetRenderArea

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 59 · function

```
VkRect2D FVulkanFramebuffer::GetRenderArea() const
```

AST · строки 59–62

```
61 Возвращает RenderArea
```

<a id="sym-1598643"></a>

## FVulkanFramebuffer::GetColorRenderTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 65 · prototype

```
FVulkanView * FVulkanFramebuffer::GetColorRenderTargetViewDesc(FVulkanTexture * Texture,uint32 MipIndex,int32 ArraySliceIndex,uint32 MultiViewCount,uint32 & InOutNumLayers)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598625)

Комментарий исходника

```
Expose the view creation logic so it can be reused for dynamic rendering
```

<a id="sym-1598644"></a>

## FVulkanFramebuffer::GetColorResolveTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 66 · prototype

```
FVulkanView * FVulkanFramebuffer::GetColorResolveTargetViewDesc(FVulkanTexture * ResolveTexture,uint32 MipIndex,int32 ArraySliceIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598626)

<a id="sym-1598645"></a>

## FVulkanFramebuffer::GetDepthStencilTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 67 · prototype

```
FVulkanView * FVulkanFramebuffer::GetDepthStencilTargetViewDesc(FVulkanTexture * Texture,uint32 NumColorAttachments,uint32 MipIndex,uint32 MultiViewCount,uint32 & InOutNumLayers)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598627)

<a id="sym-1598646"></a>

## FVulkanFramebuffer::GetDepthStencilResolveTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 68 · prototype

```
FVulkanView * FVulkanFramebuffer::GetDepthStencilResolveTargetViewDesc(FVulkanTexture * ResolveTexture,uint32 MipIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598628)

<a id="sym-1598647"></a>

## FVulkanFramebuffer::GetFragmentDensityAttachmentViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 69 · prototype

```
FVulkanView * FVulkanFramebuffer::GetFragmentDensityAttachmentViewDesc(FVulkanTexture * Texture,uint32 MipIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598629)

<a id="sym-1598648"></a>

## FVulkanFramebuffer::GetDefaultRenderTargetViewDesc

Source/Runtime/VulkanRHI/Private/VulkanFramebuffer.h, строка 72 · prototype

```
FVulkanTextureViewDesc FVulkanFramebuffer::GetDefaultRenderTargetViewDesc(const FVulkanTexture & Texture,const uint32 MipIndex,const int32 SliceIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598630)

<a id="sym-1598649"></a>

## FVulkanGenericPlatform::SetupFeatureLevels

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 29 · function

```
void FVulkanGenericPlatform::SetupFeatureLevels(TArrayView<EShaderPlatform> ShaderPlatformForFeatureLevel)
```

AST · строки 29–38

```
31 Вызывает checkf(ERHIFeatureLevel::Num == ShaderPlatformForFeatureLevel.Num(), TEXT("ShaderPlatformForFeatureLevel is not the right size to fit all Feature Level values."))
33 Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
34 Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_VULKAN_PCES3_1
35 Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
36 Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_VULKAN_SM5
37 Записывает в ShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_VULKAN_SM6
```

<a id="sym-1598650"></a>

## FVulkanGenericPlatform::GetFeatureLevel

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 40 · function

```
ERHIFeatureLevel::Type FVulkanGenericPlatform::GetFeatureLevel(ERHIFeatureLevel::Type InRequestedFeatureLevel)
```

AST · строки 40–47

```
42 Объявляет — const bool bForceES3_1 = (FVulkanPlatform::RequiresMobileRenderer() || (InRequestedFeatureLevel == ERHIFeatureLevel::ES3_1) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES31")) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES3_1")));
46 Возвращает (!GIsEditor && bForceES3_1) ? ERHIFeatureLevel::ES3_1 : InRequestedFeatureLevel
```

<a id="sym-1598651"></a>

## FVulkanGenericPlatform::PSOBinaryCacheMatches

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 49 · function

```
bool FVulkanGenericPlatform::PSOBinaryCacheMatches(FVulkanDevice * Device,const TArray<uint8> & DeviceCache)
```

AST · строки 49–81

```
51 Если (DeviceCache.Num() > 4)
53   Объявляет — uint32* Data = (uint32*)DeviceCache.GetData();
54   Объявляет — uint32 HeaderSize = *Data++;
56   Если (HeaderSize == 16 + VK_UUID_SIZE)
58     Объявляет — uint32 HeaderVersion = *Data++;
59     Если (HeaderVersion == VK_PIPELINE_CACHE_HEADER_VERSION_ONE)
61       Объявляет — uint32 VendorID = *Data++;
62       Объявляет — const VkPhysicalDeviceProperties& DeviceProperties = Device->GetDeviceProperties();
63       Если (VendorID == DeviceProperties.vendorID)
65         Объявляет — uint32 DeviceID = *Data++;
66         Если (DeviceID == DeviceProperties.deviceID)
68           Объявляет — uint8* Uuid = (uint8*)Data;
69           Если (FMemory::Memcmp(DeviceProperties.pipelineCacheUUID, Uuid, VK_UUID_SIZE) == 0)
72             Возвращает true
80 Возвращает false
```

<a id="sym-1598652"></a>

## FVulkanGenericPlatform::CreatePSOBinaryCacheFilename

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 83 · function

```
FString FVulkanGenericPlatform::CreatePSOBinaryCacheFilename(FVulkanDevice * Device,FString CacheFilename)
```

AST · строки 83–93

```
85 Объявляет — const VkPhysicalDeviceProperties& DeviceProperties = Device->GetDeviceProperties();
86 Объявляет — FString BinaryCacheAppendage = FString::Printf(TEXT(".%x.%x"), DeviceProperties.vendorID, DeviceProperties.deviceID);
87 Если (!CacheFilename.EndsWith(BinaryCacheAppendage))
89   Обновляет CacheFilename операцией += с BinaryCacheAppendage
92 Возвращает CacheFilename
```

<a id="sym-1598653"></a>

## FVulkanGenericPlatform::GetCompiledPSOCacheTopFolderPath

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 95 · function

```
FString FVulkanGenericPlatform::GetCompiledPSOCacheTopFolderPath()
```

AST · строки 95–98

```
97 Возвращает FPaths::ProjectSavedDir() / TEXT("VulkanProgramBinaryCache")
```

<a id="sym-1598654"></a>

## FVulkanGenericPlatform::GetPSOCacheFilenames

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 100 · function

```
TArray<FString> FVulkanGenericPlatform::GetPSOCacheFilenames()
```

AST · строки 100–115

```
102 Объявляет — TArray<FString> CacheFilenames;
103 Объявляет — FString StagedCacheDirectory = FPaths::ProjectDir() / TEXT("Build") / TEXT("ShaderCaches") / FPlatformProperties::IniPlatformName();
106 Объявляет — TArray<FString> StagedCaches;
107 Вызывает IFileManager::Get().FindFiles(StagedCaches, *StagedCacheDirectory, TEXT("cache"))
109 Перебор — for (const FString& Filename : StagedCaches)
111   Вызывает CacheFilenames.Add(StagedCacheDirectory / Filename)
114 Возвращает CacheFilenames
```

<a id="sym-1598655"></a>

## FVulkanGenericPlatform::RestrictEnabledPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 117 · function

```
void FVulkanGenericPlatform::RestrictEnabledPhysicalDeviceFeatures(FVulkanPhysicalDeviceFeatures * InOutFeaturesToEnable)
```

AST · строки 117–133

```
119 Если (CVarVulkanAllowSparseResidency.GetValueOnAnyThread() == 0)
122   Записывает в InOutFeaturesToEnable->Core_1_0.shaderResourceResidency значение VK_FALSE
123   Записывает в InOutFeaturesToEnable->Core_1_0.shaderResourceMinLod значение VK_FALSE
124   Записывает в InOutFeaturesToEnable->Core_1_0.sparseBinding значение VK_FALSE
125   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidencyBuffer значение VK_FALSE
126   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidencyImage2D значение VK_FALSE
127   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidencyImage3D значение VK_FALSE
128   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidency2Samples значение VK_FALSE
129   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidency4Samples значение VK_FALSE
130   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidency8Samples значение VK_FALSE
131   Записывает в InOutFeaturesToEnable->Core_1_0.sparseResidencyAliased значение VK_FALSE
```

<a id="sym-1598656"></a>

## FVulkanGenericPlatform::Present

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 135 · function

```
VkResult FVulkanGenericPlatform::Present(VkQueue Queue,VkPresentInfoKHR & PresentInfo)
```

Возвращает результат VulkanRHI::vkQueuePresentKHR с аргументами Queue, &PresentInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает VulkanRHI::vkQueuePresentKHR(Queue, &PresentInfo)
```

<a id="sym-1598657"></a>

## FVulkanGenericPlatform::CreateSwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 140 · function

```
VkResult FVulkanGenericPlatform::CreateSwapchainKHR(FVulkanGenericPlatformWindowContext & WindowContext,VkPhysicalDevice PhysicalDevice,VkDevice Device,const VkSwapchainCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSwapchainKHR * Swapchain)
```

Возвращает результат VulkanRHI::vkCreateSwapchainKHR с аргументами Device, CreateInfo, Allocator, Swapchain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает VulkanRHI::vkCreateSwapchainKHR(Device, CreateInfo, Allocator, Swapchain)
```

<a id="sym-1598658"></a>

## FVulkanGenericPlatform::DestroySwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 145 · function

```
void FVulkanGenericPlatform::DestroySwapchainKHR(VkDevice Device,VkSwapchainKHR Swapchain,const VkAllocationCallbacks * Allocator)
```

Передаёт управление VulkanRHI::vkDestroySwapchainKHR с аргументами Device, Swapchain, Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает VulkanRHI::vkDestroySwapchainKHR(Device, Swapchain, Allocator)
```

<a id="sym-1598659"></a>

## FVulkanGenericPlatform::DestroySurface

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 150 · function

```
void FVulkanGenericPlatform::DestroySurface(uint32,VkInstance Instance,VkSurfaceKHR Surface)
```

Передаёт управление VulkanRHI::vkDestroySurfaceKHR с аргументами Instance, Surface, VULKAN_CPU_ALLOCATOR. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает VulkanRHI::vkDestroySurfaceKHR(Instance, Surface, VULKAN_CPU_ALLOCATOR)
```

<a id="sym-1598660"></a>

## FVulkanGenericPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 156 · function

```
PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS bool FVulkanGenericPlatform::LoadVulkanInstanceFunctions(VkInstance InInstance)
```

AST · строки 156–178

```
158 Если (VulkanDynamicAPI::vkGetInstanceProcAddr != nullptr)
160   Объявляет — bool bFoundAllEntryPoints = true;
162   Операция — #define GETINSTANCE_VK_ENTRYPOINTS(Type, Func) VulkanDynamicAPI::Func = (Type)VulkanDynamicAPI::vkGetInstanceProcAddr(InInstance, #Func);
163   Операция — #define CHECK_VK_ENTRYPOINTS(Type,Func) if (VulkanDynamicAPI::Func == nullptr) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
166   Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
167   Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(CHECK_VK_ENTRYPOINTS)
170   Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(GETINSTANCE_VK_ENTRYPOINTS)
172   Операция — #undef GETINSTANCE_VK_ENTRYPOINTS
173   Операция — #undef CHECK_VK_ENTRYPOINTS
175   Возвращает bFoundAllEntryPoints
177 Возвращает false
```

<a id="sym-1598661"></a>

## FVulkanGenericPlatform::ClearVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 182 · function

```
PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS void FVulkanGenericPlatform::ClearVulkanInstanceFunctions()
```

AST · строки 182–189

```
185 Операция — #define CLEAR_VK_ENTRYPOINTS(Type, Func) VulkanDynamicAPI::Func = nullptr;
186 Вызывает ENUM_VK_ENTRYPOINTS_INSTANCE(CLEAR_VK_ENTRYPOINTS)
187 Вызывает ENUM_VK_ENTRYPOINTS_OPTIONAL_INSTANCE(CLEAR_VK_ENTRYPOINTS)
188 Операция — #undef CLEAR_VK_ENTRYPOINTS
```

<a id="sym-1598662"></a>

## FVulkanGenericPlatform::SupportsProfileChecks

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 191 · function

```
bool FVulkanGenericPlatform::SupportsProfileChecks()
```

AST · строки 191–195

```
193 Возвращает (CVarVulkanUseProfileCheck.GetValueOnAnyThread() != 0) && !FParse::Param(FCommandLine::Get(), TEXT("SkipVulkanProfileCheck"))
```

<a id="sym-1598663"></a>

## FVulkanGenericPlatform::GetVulkanProfileNameForFeatureLevel

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 197 · function

```
FString FVulkanGenericPlatform::GetVulkanProfileNameForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bRaytracing)
```

AST · строки 197–205

```
199 Объявляет — FString ProfileName = TEXT("VP_UE_Vulkan_") + LexToString(FeatureLevel);
200 Если (bRaytracing)
202   Обновляет ProfileName операцией += с TEXT("_RT")
204 Возвращает ProfileName
```

<a id="sym-1598664"></a>

## FVulkanGenericPlatform::OnCreatePipelineCrash

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 208 · function

```
void FVulkanGenericPlatform::OnCreatePipelineCrash(FCrashContextExtendedWriter & Writer,TConstArrayView<FVulkanShader * > Shaders,TStringView<TCHAR> ExtraInfo,bool bIsPrecache)
```

AST · строки 208–287

```
210 Объявляет — auto GetHash = [](const FVulkanShader* Shader) { switch (Shader->Frequency) { case SF_Vertex: return static_cast<const FVulkanVertexShader*>(Shader)->GetHash(); case SF_Pixel: return static_cast<const FVulkanPixelShader*>(Shader)->GetHash(); case SF_Mesh: return static_cast<const FVulkanMeshShader*>(Shader)->GetHash(); case SF_Amplification: return static_cast<const FVulkanTaskShader*>(Shader)->GetHash(); case SF_Geometry: return static_cast<const FVulkanGeometryShader*>(Shader)->GetHash(); case SF_Compute: return static_cast<const FVulkanComputeShader*>(Shader)->GetHash(); case SF_RayGen: case SF_RayMiss: case SF_RayHitGroup: case SF_RayCallable: return static_cast<const FVulkanRayTracingShader*>(Shader)->GetHash(); default: return FShaderHash(); } };
232 Объявляет — constexpr int32 SizeOfHashString = (sizeof(uint64) * 2) + 1;
235 Объявляет — auto HashToString = [SizeOfHashString](const FShaderHash& ShaderHash, TCHAR(&Output)[SizeOfHashString]) { uint8 Bytes[sizeof(uint64)]; ShaderHash.ToByteArray(Bytes); static_assert(sizeof(Bytes) * 2 < SizeOfHashString); UE::String::BytesToHex(MakeArrayView(Bytes), Output); Output[sizeof(Bytes) * 2] = '\0'; };
244 Объявляет — bool bFirstShader = true;
245 Объявляет — int32 StrLength = 0;
246 Объявляет — TCHAR CrashString[4096] = { 0 };
247 Перебор — for (const FVulkanShader* Shader : Shaders)
249   Если (Shader)
251     Объявляет — const FShaderHash Hash = GetHash(Shader);
252     Объявляет — TCHAR HashString[SizeOfHashString] = { 0 };
253     Вызывает HashToString(Hash, HashString)
254     Объявляет — const int32 Ret = FCString::Snprintf( &CrashString[StrLength], UE_ARRAY_COUNT(CrashString) - StrLength, TEXT("%s%s=%s"), bFirstShader ? TEXT("") : TEXT(", "), GetShaderFrequencyString(Shader->Frequency, false), HashString );
263     Если (Ret > 0)
265       Обновляет StrLength операцией += с Ret
268     Записывает в bFirstShader значение false
272 Если (!ExtraInfo.IsEmpty())
274   Объявляет — const int32 Ret = FCString::Snprintf( &CrashString[StrLength], UE_ARRAY_COUNT(CrashString) - StrLength, TEXT(" %.*s"), ExtraInfo.Len(), ExtraInfo.GetData());
279   Если (Ret > 0)
281     Обновляет StrLength операцией += с Ret
285 Вызывает Writer.AddString(TEXT("VKhashes"), CrashString)
286 Вызывает UE_LOGF(LogVulkanRHI, Log, "CreatePipeline: %ls", CrashString)
```

<a id="sym-1598665"></a>

## FVulkanGenericPlatform::OnCreatePipelineCrash::__anonab94b7c90102

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 211 · function

```
FVulkanGenericPlatform::OnCreatePipelineCrash::__anonab94b7c90102(const FVulkanShader* Shader)
```

Лямбда AST · строки 211–230

```
210 Захват лямбды — []
212 Выбор ветви — switch (Shader->Frequency)
214   Ветка SF_Vertex
214     Возвращает static_cast<const FVulkanVertexShader*>(Shader)->GetHash()
215   Ветка SF_Pixel
215     Возвращает static_cast<const FVulkanPixelShader*>(Shader)->GetHash()
216   Ветка SF_Mesh
216     Возвращает static_cast<const FVulkanMeshShader*>(Shader)->GetHash()
217   Ветка SF_Amplification
217     Возвращает static_cast<const FVulkanTaskShader*>(Shader)->GetHash()
218   Ветка SF_Geometry
218     Возвращает static_cast<const FVulkanGeometryShader*>(Shader)->GetHash()
220   Ветка SF_Compute
220     Возвращает static_cast<const FVulkanComputeShader*>(Shader)->GetHash()
222   Ветка SF_RayGen
223   Ветка SF_RayMiss
224   Ветка SF_RayHitGroup
225   Ветка SF_RayCallable
226     Возвращает static_cast<const FVulkanRayTracingShader*>(Shader)->GetHash()
228   Ветка default
228     Возвращает FShaderHash()
```

<a id="sym-1598666"></a>

## FVulkanGenericPlatform::OnCreatePipelineCrash::__anonab94b7c90202

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.cpp, строка 236 · function

```
FVulkanGenericPlatform::OnCreatePipelineCrash::__anonab94b7c90202(const FShaderHash& ShaderHash, TCHAR(&Output)[SizeOfHashString])
```

Лямбда AST · строки 236–242

```
235 Захват лямбды — [SizeOfHashString]
237 Объявляет — uint8 Bytes[sizeof(uint64)];
238 Вызывает ShaderHash.ToByteArray(Bytes)
239 Операция — static_assert(sizeof(Bytes) * 2 < SizeOfHashString);
240 Вызывает UE::String::BytesToHex(MakeArrayView(Bytes), Output)
241 Записывает в Output[sizeof(Bytes) * 2] значение '\0'
```

<a id="sym-1598667"></a>

## FVulkanGenericPlatformWindowContext::FVulkanGenericPlatformWindowContext

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 32 · function

```
FVulkanGenericPlatformWindowContext::FVulkanGenericPlatformWindowContext(void * WindowHandleIn)
```

AST · строки 32–32

```
32 Инициализирует — : WindowHandle(WindowHandleIn)
32 Пустое тело функции.
```

<a id="sym-1598668"></a>

## FVulkanGenericPlatformWindowContext::GetWindowHandle

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 33 · function

```
void * FVulkanGenericPlatformWindowContext::GetWindowHandle() const
```

AST · строки 33–33

```
33 Возвращает WindowHandle
```

<a id="sym-1598669"></a>

## FVulkanGenericPlatformWindowContext::GetWindowId

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 37 · function

```
uint32 FVulkanGenericPlatformWindowContext::GetWindowId() const
```

AST · строки 37–37

```
37 Возвращает 0
```

<a id="sym-1598670"></a>

## FVulkanGenericPlatformWindowContext::CanCreateSwapchainOnDemand

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 39 · function

```
bool FVulkanGenericPlatformWindowContext::CanCreateSwapchainOnDemand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1598671"></a>

## FVulkanGenericPlatformWindowContext::IsValid

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 40 · function

```
bool FVulkanGenericPlatformWindowContext::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1598672"></a>

## FVulkanGenericPlatform::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 48 · function

```
bool FVulkanGenericPlatform::IsSupported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1598673"></a>

## FVulkanGenericPlatform::LoadVulkanLibrary

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 50 · function

```
bool FVulkanGenericPlatform::LoadVulkanLibrary()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1598674"></a>

## FVulkanGenericPlatform::LoadVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 51 · prototype

```
bool FVulkanGenericPlatform::LoadVulkanInstanceFunctions(VkInstance inInstance)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 327](symbols-1600.md#sym-1599649)

<a id="sym-1598675"></a>

## FVulkanGenericPlatform::ClearVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 52 · prototype

```
void FVulkanGenericPlatform::ClearVulkanInstanceFunctions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1598676"></a>

## FVulkanGenericPlatform::FreeVulkanLibrary

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 53 · function

```
void FVulkanGenericPlatform::FreeVulkanLibrary()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1598677"></a>

## FVulkanGenericPlatform::InitDevice

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 55 · function

```
void FVulkanGenericPlatform::InitDevice(FVulkanDevice * InDevice)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1598678"></a>

## FVulkanGenericPlatform::PostInitGPU

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 56 · function

```
void FVulkanGenericPlatform::PostInitGPU(const FVulkanDevice & InDevice)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1598679"></a>

## FVulkanGenericPlatform::NotifyFoundInstanceLayersAndExtensions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 59 · function

```
void FVulkanGenericPlatform::NotifyFoundInstanceLayersAndExtensions(const TArray<const ANSICHAR * > & Layers,const TArray<const ANSICHAR * > & Extensions)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1598680"></a>

## FVulkanGenericPlatform::NotifyFoundDeviceLayersAndExtensions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 60 · function

```
void FVulkanGenericPlatform::NotifyFoundDeviceLayersAndExtensions(VkPhysicalDevice PhysicalDevice,const TArray<const ANSICHAR * > & Layers,const TArray<const ANSICHAR * > & Extensions)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1598681"></a>

## FVulkanGenericPlatform::GetInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 63 · prototype

```
void FVulkanGenericPlatform::GetInstanceExtensions(FVulkanInstanceExtensionArray & OutExtensions)
```

Комментарий исходника

```
Array of required extensions for the platform (Required!)
```

<a id="sym-1598682"></a>

## FVulkanGenericPlatform::GetInstanceLayers

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 64 · function

```
void FVulkanGenericPlatform::GetInstanceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1598683"></a>

## FVulkanGenericPlatform::GetDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 65 · prototype

```
void FVulkanGenericPlatform::GetDeviceExtensions(FVulkanDevice * Device,FVulkanDeviceExtensionArray & OutExtensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1598684"></a>

## FVulkanGenericPlatform::GetDeviceLayers

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 66 · function

```
void FVulkanGenericPlatform::GetDeviceLayers(TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1598685"></a>

## FVulkanGenericPlatform::OnGPUCrash

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 69 · function

```
void FVulkanGenericPlatform::OnGPUCrash(const TCHAR * Message)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1598686"></a>

## FVulkanGenericPlatform::CreateSurface

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 72 · prototype

```
void FVulkanGenericPlatform::CreateSurface(VkSurfaceKHR * OutSurface)
```

Комментарий исходника

```
create/destroy the platform-specific surface object - required
```

<a id="sym-1598687"></a>

## FVulkanGenericPlatform::DestroySurface

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 73 · prototype

```
void FVulkanGenericPlatform::DestroySurface(uint32 WindowId,VkInstance Instance,VkSurfaceKHR Surface)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598659)

<a id="sym-1598688"></a>

## FVulkanGenericPlatform::SupportsBCTextureFormats

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 76 · function

```
bool FVulkanGenericPlatform::SupportsBCTextureFormats()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-1598689"></a>

## FVulkanGenericPlatform::SupportsASTCTextureFormats

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 77 · function

```
bool FVulkanGenericPlatform::SupportsASTCTextureFormats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-1598690"></a>

## FVulkanGenericPlatform::SupportsETC2TextureFormats

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 78 · function

```
bool FVulkanGenericPlatform::SupportsETC2TextureFormats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1598691"></a>

## FVulkanGenericPlatform::SupportsR16UnormTextureFormat

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 79 · function

```
bool FVulkanGenericPlatform::SupportsR16UnormTextureFormat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-1598692"></a>

## FVulkanGenericPlatform::SupportsQuerySurfaceProperties

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 82 · function

```
bool FVulkanGenericPlatform::SupportsQuerySurfaceProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-1598693"></a>

## FVulkanGenericPlatform::SetupFeatureLevels

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 84 · prototype

```
void FVulkanGenericPlatform::SetupFeatureLevels(TArrayView<EShaderPlatform> ShaderPlatformForFeatureLevel)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598649)

<a id="sym-1598694"></a>

## FVulkanGenericPlatform::SupportsTimestampRenderQueries

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 86 · function

```
bool FVulkanGenericPlatform::SupportsTimestampRenderQueries()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1598695"></a>

## FVulkanGenericPlatform::RequiresMobileRenderer

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 88 · function

```
bool FVulkanGenericPlatform::RequiresMobileRenderer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1598696"></a>

## FVulkanGenericPlatform::GetFeatureLevel

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 90 · prototype

```
ERHIFeatureLevel::Type FVulkanGenericPlatform::GetFeatureLevel(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598650)

<a id="sym-1598697"></a>

## FVulkanGenericPlatform::OverridePlatformHandlers

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 93 · function

```
void FVulkanGenericPlatform::OverridePlatformHandlers(bool bInit)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1598698"></a>

## FVulkanGenericPlatform::RequiresPresentLayoutFix

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 96 · function

```
bool FVulkanGenericPlatform::RequiresPresentLayoutFix()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1598699"></a>

## FVulkanGenericPlatform::HasUnifiedMemory

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 98 · function

```
bool FVulkanGenericPlatform::HasUnifiedMemory()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1598700"></a>

## FVulkanGenericPlatform::RestrictEnabledPhysicalDeviceFeatures

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 101 · prototype

```
void FVulkanGenericPlatform::RestrictEnabledPhysicalDeviceFeatures(FVulkanPhysicalDeviceFeatures * InOutFeaturesToEnable)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598655)

Комментарий исходника

```
Allow the platform code to restrict the device features
```

<a id="sym-1598701"></a>

## FVulkanGenericPlatform::SupportParallelRenderingTasks

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 103 · function

```
bool FVulkanGenericPlatform::SupportParallelRenderingTasks()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1598702"></a>

## FVulkanGenericPlatform::SupportsDynamicResolution

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 106 · function

```
bool FVulkanGenericPlatform::SupportsDynamicResolution()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-1598703"></a>

## FVulkanGenericPlatform::SupportsVolumeTextureRendering

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 108 · function

```
bool FVulkanGenericPlatform::SupportsVolumeTextureRendering()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-1598704"></a>

## FVulkanGenericPlatform::RequiresSwapchainGeneralInitialLayout

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 110 · function

```
bool FVulkanGenericPlatform::RequiresSwapchainGeneralInitialLayout()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1598705"></a>

## FVulkanGenericPlatform::FramePace

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 113 · function

```
bool FVulkanGenericPlatform::FramePace(FVulkanDevice & Device,void * WindowHandle,VkSwapchainKHR Swapchain,uint32 PresentID,VkPresentInfoKHR & Info)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1598706"></a>

## FVulkanGenericPlatform::Present

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 116 · prototype

```
VkResult FVulkanGenericPlatform::Present(VkQueue Queue,VkPresentInfoKHR & PresentInfo)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598656)

Комментарий исходника

```
Allow platforms to do extra work on present
```

<a id="sym-1598707"></a>

## FVulkanGenericPlatform::CreateSwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 119 · prototype

```
VkResult FVulkanGenericPlatform::CreateSwapchainKHR(FVulkanGenericPlatformWindowContext & WindowContext,VkPhysicalDevice PhysicalDevice,VkDevice Device,const VkSwapchainCreateInfoKHR * CreateInfo,const VkAllocationCallbacks * Allocator,VkSwapchainKHR * Swapchain)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598657)

Комментарий исходника

```
Allow platforms to track swapchain creation
```

<a id="sym-1598708"></a>

## FVulkanGenericPlatform::DestroySwapchainKHR

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 122 · prototype

```
void FVulkanGenericPlatform::DestroySwapchainKHR(VkDevice Device,VkSwapchainKHR Swapchain,const VkAllocationCallbacks * Allocator)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598658)

Комментарий исходника

```
Allow platforms to track swapchain destruction
```

<a id="sym-1598709"></a>

## FVulkanGenericPlatform::RecreateSwapchainOnFail

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 125 · function

```
bool FVulkanGenericPlatform::RecreateSwapchainOnFail()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-1598710"></a>

## FVulkanGenericPlatform::IsWindowValid

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 129 · function

```
bool FVulkanGenericPlatform::IsWindowValid(void * WindowHandle)
```

Результат определяет оператор != для левого операнда WindowHandle и правого операнда nullptr.

AST · строки 129–129

```
129 Возвращает WindowHandle != nullptr
```

<a id="sym-1598711"></a>

## FVulkanGenericPlatform::TryConsumeSwapchainRecreateRequest

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 132 · function

```
bool FVulkanGenericPlatform::TryConsumeSwapchainRecreateRequest(void * WindowHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1598712"></a>

## FVulkanGenericPlatform::RequiresWaitingForFrameCompletionEvent

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 135 · function

```
bool FVulkanGenericPlatform::RequiresWaitingForFrameCompletionEvent()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–135

```
135 Возвращает true
```

<a id="sym-1598713"></a>

## FVulkanGenericPlatform::SupportsNullPixelShader

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 138 · function

```
bool FVulkanGenericPlatform::SupportsNullPixelShader()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–138

```
138 Возвращает true
```

<a id="sym-1598714"></a>

## FVulkanGenericPlatform::RequiresDepthStencilFullWrite

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 141 · function

```
bool FVulkanGenericPlatform::RequiresDepthStencilFullWrite()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1598715"></a>

## FVulkanGenericPlatform::RequiresMergedDepthStencilLayout

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 144 · function

```
bool FVulkanGenericPlatform::RequiresMergedDepthStencilLayout()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-1598716"></a>

## FVulkanGenericPlatform::PSOBinaryCacheMatches

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 147 · prototype

```
bool FVulkanGenericPlatform::PSOBinaryCacheMatches(FVulkanDevice * Device,const TArray<uint8> & DeviceCache)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598651)

Комментарий исходника

```
Checks if the PSO cache matches the expected vulkan device properties
```

<a id="sym-1598717"></a>

## FVulkanGenericPlatform::CreatePSOBinaryCacheFilename

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 150 · prototype

```
FString FVulkanGenericPlatform::CreatePSOBinaryCacheFilename(FVulkanDevice * Device,FString CacheFilename)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598652)

Комментарий исходника

```
Will create the correct format from a generic pso filename
```

<a id="sym-1598718"></a>

## FVulkanGenericPlatform::GetCompiledPSOCacheTopFolderPath

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 153 · prototype

```
FString FVulkanGenericPlatform::GetCompiledPSOCacheTopFolderPath()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598653)

Комментарий исходника

```
Get top-level path for pso cache files (defaults to ProjectSavedDir/VulkanProgramBinaryCache)
```

<a id="sym-1598719"></a>

## FVulkanGenericPlatform::GetPSOCacheFilenames

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 156 · prototype

```
TArray<FString> FVulkanGenericPlatform::GetPSOCacheFilenames()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598654)

Комментарий исходника

```
Gathers a list of pso cache filenames to attempt to load
```

<a id="sym-1598720"></a>

## FVulkanGenericPlatform::PrecompilePSO

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 159 · function

```
VkPipelineCache FVulkanGenericPlatform::PrecompilePSO(FVulkanDevice * Device,const TArrayView<const uint8> ContextData,const TArrayView<const uint8> OptionalPSOCacheData,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,const VkGraphicsPipelineCreateInfo * PipelineInfo,const FGfxPipelineDesc * GfxEntry,const FVulkanRenderTargetLayout * RTLayout,TArrayView<const uint32_t> VS,TArrayView<const uint32_t> PS,size_t & AfterSize,FString * FailureMessageOUT=nullptr)
```

AST · строки 159–159

```
159 Возвращает VK_NULL_HANDLE
```

<a id="sym-1598721"></a>

## FVulkanGenericPlatform::DebugReportFunction

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 162 · function

```
VkBool32 FVulkanGenericPlatform::DebugReportFunction(VkDebugReportFlagsEXT MsgFlags,VkDebugReportObjectTypeEXT ObjType,uint64_t SrcObject,size_t Location,int32 MsgCode,const ANSICHAR * LayerPrefix,const ANSICHAR * Msg,void * UserData)
```

AST · строки 162–162

```
162 Возвращает VK_TRUE
```

<a id="sym-1598722"></a>

## FVulkanGenericPlatform::SetImageMemoryRequirementWorkaround

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 165 · function

```
void FVulkanGenericPlatform::SetImageMemoryRequirementWorkaround(VkImageCreateInfo & ImageCreateInfo)
```

Границы Ctags · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1598723"></a>

## FVulkanGenericPlatform::SupportsProfileChecks

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 168 · prototype

```
bool FVulkanGenericPlatform::SupportsProfileChecks()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598662)

Комментарий исходника

```
Returns the profile name to look up for a given feature level on a platform
```

<a id="sym-1598724"></a>

## FVulkanGenericPlatform::GetVulkanProfileNameForFeatureLevel

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 169 · prototype

```
FString FVulkanGenericPlatform::GetVulkanProfileNameForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bRaytracing)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598663)

<a id="sym-1598725"></a>

## FVulkanGenericPlatform::RequiredWaveOpsShaderStageFlags

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 172 · function

```
VkShaderStageFlags FVulkanGenericPlatform::RequiredWaveOpsShaderStageFlags(VkShaderStageFlags VulkanDeviceShaderStageFlags)
```

AST · строки 172–172

```
172 Возвращает VulkanDeviceShaderStageFlags
```

<a id="sym-1598726"></a>

## FVulkanGenericPlatform::GetTimeDomain

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 174 · function

```
VkTimeDomainKHR FVulkanGenericPlatform::GetTimeDomain()
```

AST · строки 174–174

```
174 Возвращает VK_TIME_DOMAIN_DEVICE_KHR
```

<a id="sym-1598727"></a>

## FVulkanGenericPlatform::OnCreatePipelineCrash

Source/Runtime/VulkanRHI/Private/VulkanGenericPlatform.h, строка 177 · prototype

```
void FVulkanGenericPlatform::OnCreatePipelineCrash(struct FCrashContextExtendedWriter & Writer,TConstArrayView<FVulkanShader * > Shaders,TStringView<TCHAR> ExtraInfo,bool bIsPrecache)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598664)

<a id="sym-1598728"></a>

## VulkanLLM::Initialize

Source/Runtime/VulkanRHI/Private/VulkanLLM.cpp, строка 58 · function

```
void VulkanLLM::Initialize()
```

AST · строки 58–69

```
60 Объявляет — const int32 TagCount = sizeof(ELLMTagNamesVulkan) / sizeof(FLLMTagInfoVulkan);
62 Цикл — for (int32 Index = 0; Index < TagCount; ++Index)
64   Объявляет — int32 Tag = (int32)ELLMTag::PlatformTagStart + Index;
65   Объявляет — const FLLMTagInfoVulkan& TagInfo = ELLMTagNamesVulkan[Index];
67   Вызывает FLowLevelMemTracker::Get().RegisterPlatformTag(Tag, TagInfo.Name, TagInfo.StatName, TagInfo.SummaryStatName)
```

<a id="sym-1598729"></a>

## VulkanLLM::Initialize

Source/Runtime/VulkanRHI/Private/VulkanLLM.h, строка 44 · prototype

```
void VulkanLLM::Initialize()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598728)

<a id="sym-1598730"></a>

## FVulkanIntanceSetupHelper::EnumerateLayerProperties

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 75 · function

```
TArray<FLayerWithExtensions> FVulkanIntanceSetupHelper::EnumerateLayerProperties() const
```

AST · строки 75–99

```
77 Объявляет — TArray<FLayerWithExtensions> OutLayerProperties;
78 Объявляет — TArray<VkLayerProperties> TempLayerProperties;
79 Объявляет — uint32 Count = 0;
80 Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateInstanceLayerProperties(&Count, nullptr))
81 Если (Count > 0)
83   Вызывает TempLayerProperties.AddZeroed(Count)
84   Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateInstanceLayerProperties(&Count, TempLayerProperties.GetData()))
85   Вызывает OutLayerProperties.SetNum(Count)
86   Цикл — for (uint32 i=0; i < Count; ++i)
88     Записывает в OutLayerProperties[i].LayerProperties значение TempLayerProperties[i]
89     Записывает в OutLayerProperties[i].ExtensionProperties значение FVulkanInstanceExtension::GetDriverSupportedInstanceExtensions(TempLayerProperties[i].layerName)
91     Вызывает UE_LOGF(LogVulkanRHI, Display, "Intance Layer %ls provides %d extensions:", ANSI_TO_TCHAR(TempLayerProperties[i].layerName), (int)OutLayerProperties[i].ExtensionProperties.Num())
92     Перебор — for (VkExtensionProperties ep : OutLayerProperties[i].ExtensionProperties)
94       Вызывает UE_LOGF(LogVulkanRHI, Display, "  %ls", ANSI_TO_TCHAR(ep.extensionName))
98 Возвращает OutLayerProperties
```

<a id="sym-1598731"></a>

## FVulkanIntanceSetupHelper::GetPlatformLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 101 · function

```
TArray<const ANSICHAR * > FVulkanIntanceSetupHelper::GetPlatformLayers()
```

AST · строки 101–106

```
103 Объявляет — TArray<const ANSICHAR*> OutPlatformLayers;
104 Вызывает FVulkanPlatform::GetInstanceLayers(OutPlatformLayers)
105 Возвращает OutPlatformLayers
```

<a id="sym-1598732"></a>

## FVulkanIntanceSetupHelper::AddDebugLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 108 · prototype

```
void FVulkanIntanceSetupHelper::AddDebugLayers(const TArray<FLayerWithExtensions> & LayerProperties,FVulkanInstanceExtensionArray & UEExtensions,TArray<const ANSICHAR * > & OutLayers)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598747)

<a id="sym-1598733"></a>

## FVulkanDeviceSetupHelper::EnumerateLayerProperties

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 121 · function

```
TArray<FLayerWithExtensions> FVulkanDeviceSetupHelper::EnumerateLayerProperties() const
```

AST · строки 121–145

```
123 Объявляет — TArray<FLayerWithExtensions> OutLayerProperties;
124 Объявляет — TArray<VkLayerProperties> TempLayerProperties;
125 Объявляет — uint32 Count = 0;
126 Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateDeviceLayerProperties(Gpu, &Count, nullptr))
127 Если (Count > 0)
129   Вызывает TempLayerProperties.AddZeroed(Count)
130   Вызывает VERIFYVULKANRESULT_INIT(VulkanRHI::vkEnumerateDeviceLayerProperties(Gpu, &Count, TempLayerProperties.GetData()))
131   Вызывает OutLayerProperties.SetNum(Count)
132   Цикл — for (uint32 i = 0; i < Count; ++i)
134     Записывает в OutLayerProperties[i].LayerProperties значение TempLayerProperties[i]
135     Записывает в OutLayerProperties[i].ExtensionProperties значение FVulkanDeviceExtension::GetDriverSupportedDeviceExtensions(Gpu, TempLayerProperties[i].layerName)
137     Вызывает UE_LOGF(LogVulkanRHI, Display, "Device Layer %ls provides %d extensions:", ANSI_TO_TCHAR(TempLayerProperties[i].layerName), (int)OutLayerProperties[i].ExtensionProperties.Num())
138     Перебор — for (VkExtensionProperties ep : OutLayerProperties[i].ExtensionProperties)
140       Вызывает UE_LOGF(LogVulkanRHI, Display, "  %ls", ANSI_TO_TCHAR(ep.extensionName))
144 Возвращает OutLayerProperties
```

<a id="sym-1598734"></a>

## FVulkanDeviceSetupHelper::GetPlatformLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 147 · function

```
TArray<const ANSICHAR * > FVulkanDeviceSetupHelper::GetPlatformLayers()
```

AST · строки 147–152

```
149 Объявляет — TArray<const ANSICHAR*> OutPlatformLayers;
150 Вызывает FVulkanPlatform::GetDeviceLayers(OutPlatformLayers)
151 Возвращает OutPlatformLayers
```

<a id="sym-1598735"></a>

## FVulkanDeviceSetupHelper::AddDebugLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 154 · prototype

```
void FVulkanDeviceSetupHelper::AddDebugLayers(const TArray<FLayerWithExtensions> & LayerProperties,FVulkanDeviceExtensionArray & UEExtensions,TArray<const ANSICHAR * > & OutLayers)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598750)

<a id="sym-1598736"></a>

## FindLayerIndexInList

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 171 · function

```
int32 FindLayerIndexInList(const char * LayerName,const TArray<FLayerWithExtensions> & LayerProperties)
```

AST · строки 171–182

```
173 Цикл — for (int32 Index = 0; Index < LayerProperties.Num(); ++Index)
175   Если (!FCStringAnsi::Strcmp(LayerProperties[Index].LayerProperties.layerName, LayerName))
177     Возвращает Index
181 Возвращает INDEX_NONE
```

<a id="sym-1598737"></a>

## AddRequestedLayer

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 188 · function

```
bool AddRequestedLayer(const ANSICHAR * LayerName,const TArray<FLayerWithExtensions> & LayerProperties,TArray<TUniquePtr<ExtensionType>> & UEExtensions,TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 188–222

```
191 Объявляет — int32 LayerIndex = FindLayerIndexInList(LayerName, LayerProperties);
192 Если (LayerIndex == INDEX_NONE)
194   Возвращает false
198 Вызывает OutLayers.Add(LayerName)
202 Объявляет — auto FlagExtensionSupport = [](TArray<TUniquePtr<ExtensionType>>& UEExtensions, const ANSICHAR* ExtensionName) { for (TUniquePtr<ExtensionType>& Extension : UEExtensions) { if (!FCStringAnsi::Strcmp(Extension->GetExtensionName(), ExtensionName)) { Extension->SetSupported(); return true; } } return false; };
216 Перебор — for (const VkExtensionProperties& ExtensionProperties : LayerProperties[LayerIndex].ExtensionProperties)
218   Вызывает FlagExtensionSupport(UEExtensions, ExtensionProperties.extensionName)
221 Возвращает true
```

<a id="sym-1598738"></a>

## AddRequestedLayer::__anon06fc65970102

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 203 · function

```
AddRequestedLayer::__anon06fc65970102(TArray<TUniquePtr<ExtensionType>>& UEExtensions, const ANSICHAR* ExtensionName)
```

Лямбда AST · строки 203–213

```
202 Захват лямбды — []
204 Перебор — for (TUniquePtr<ExtensionType>& Extension : UEExtensions)
206   Если (!FCStringAnsi::Strcmp(Extension->GetExtensionName(), ExtensionName))
208     Вызывает Extension->SetSupported()
209     Возвращает true
212 Возвращает false
```

<a id="sym-1598739"></a>

## SetupLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 227 · function

```
TArray<const ANSICHAR * > SetupLayers(SetupHelperType & VulkanSetupHelper,TArray<TUniquePtr<ExtensionType>> & UEExtensions)
```

AST · строки 227–292

```
229 Объявляет — TArray<const ANSICHAR*> OutLayers;
232 Объявляет — TArray<FLayerWithExtensions> LayerProperties = VulkanSetupHelper.EnumerateLayerProperties();
233 Вызывает LayerProperties.Sort([](const FLayerWithExtensions& A, const FLayerWithExtensions& B) { return FCStringAnsi::Strcmp(A.LayerProperties.layerName, B.LayerProperties.layerName) < 0; })
235 Вызывает UE_LOGF(LogVulkanRHI, Display, "Found %d available %ls layers %ls", LayerProperties.Num(), VulkanSetupHelper.HelperTypeName, LayerProperties.Num() ? TEXT(":") : TEXT("!"))
236 Перебор — for (const FLayerWithExtensions& Prop : LayerProperties)
238   Вызывает UE_LOGF(LogVulkanRHI, Display, "  * %ls", ANSI_TO_TCHAR(Prop.LayerProperties.layerName))
242 Перебор — for (const ANSICHAR* VulkanBridgeLayer : VulkanSetupHelper.ExternalLayers)
244   Если (!AddRequestedLayer(VulkanBridgeLayer, LayerProperties, UEExtensions, OutLayers))
246     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to find VulkanExternalExtensions %ls layer '%ls'", VulkanSetupHelper.HelperTypeName, ANSI_TO_TCHAR(VulkanBridgeLayer))
251 Объявляет — TArray<const ANSICHAR*> PlatformLayers = VulkanSetupHelper.GetPlatformLayers();
252 Перебор — for (const ANSICHAR* PlatformLayer : PlatformLayers)
254   Если (!AddRequestedLayer(PlatformLayer, LayerProperties, UEExtensions, OutLayers))
256     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to find platform %ls layer '%ls'", VulkanSetupHelper.HelperTypeName, ANSI_TO_TCHAR(PlatformLayer))
261 Вызывает VulkanSetupHelper.AddDebugLayers(LayerProperties, UEExtensions, OutLayers)
264 Если (OutLayers.Num() > 0)
266   Объявляет — auto TrimDuplicates = [](TArray<const ANSICHAR*>& Array) { for (int32 OuterIndex = Array.Num() - 1; OuterIndex >= 0; --OuterIndex) { bool bFound = false; for (int32 InnerIndex = OuterIndex - 1; InnerIndex >= 0; --InnerIndex) { if (!FCStringAnsi::Strcmp(Array[OuterIndex], Array[InnerIndex])) { bFound = true; break; } } if (bFound) { Array.RemoveAtSwap(OuterIndex, EAllowShrinking::No); } } };
287   Вызывает TrimDuplicates(OutLayers)
289 Вызывает OutLayers.Sort()
291 Возвращает OutLayers
```

<a id="sym-1598740"></a>

## SetupLayers::__anon06fc65970202

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 233 · function

```
SetupLayers::__anon06fc65970202(const FLayerWithExtensions& A, const FLayerWithExtensions& B)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает FCStringAnsi::Strcmp(A.LayerProperties.layerName, B.LayerProperties.layerName) < 0
```

<a id="sym-1598741"></a>

## SetupLayers::__anon06fc65970302

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 267 · function

```
SetupLayers::__anon06fc65970302(TArray<const ANSICHAR*>& Array)
```

Лямбда AST · строки 267–285

```
266 Захват лямбды — []
268 Цикл — for (int32 OuterIndex = Array.Num() - 1; OuterIndex >= 0; --OuterIndex)
270   Объявляет — bool bFound = false;
271   Цикл — for (int32 InnerIndex = OuterIndex - 1; InnerIndex >= 0; --InnerIndex)
273     Если (!FCStringAnsi::Strcmp(Array[OuterIndex], Array[InnerIndex]))
275       Записывает в bFound значение true
276       Выходит из ближайшего цикла или switch — break;
280   Если (bFound)
282     Вызывает Array.RemoveAtSwap(OuterIndex, EAllowShrinking::No)
```

<a id="sym-1598742"></a>

## IVulkanDynamicRHI::AddEnabledInstanceExtensionsAndLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 295 · function

```
void IVulkanDynamicRHI::AddEnabledInstanceExtensionsAndLayers(TArrayView<const ANSICHAR * const> InInstanceExtensions,TArrayView<const ANSICHAR * const> InInstanceLayers)
```

AST · строки 295–300

```
297 Вызывает checkf(!GVulkanRHI, TEXT("AddEnabledInstanceExtensionsAndLayers should be called before the VulkanRHI has been created"))
298 Вызывает FVulkanInstanceExtension::ExternalExtensions.Append(InInstanceExtensions.GetData(), InInstanceExtensions.Num())
299 Вызывает FVulkanIntanceSetupHelper::ExternalLayers.Append(InInstanceLayers.GetData(), InInstanceLayers.Num())
```

<a id="sym-1598743"></a>

## IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 302 · function

```
void IVulkanDynamicRHI::AddEnabledDeviceExtensionsAndLayers(TArrayView<TSharedRef<FVulkanRHIExternalDeviceExtensionBase>> InDeviceExtensions,TArrayView<const ANSICHAR * const> InDeviceLayers)
```

AST · строки 302–307

```
304 Вызывает checkf(!GVulkanRHI, TEXT("AddEnabledDeviceExtensionsAndLayers should be called before the VulkanRHI has been created"))
305 Вызывает FVulkanDeviceExtension::ExternalExtensions.Append(InDeviceExtensions.GetData(), InDeviceExtensions.Num())
306 Вызывает FVulkanDeviceSetupHelper::ExternalLayers.Append(InDeviceLayers.GetData(), InDeviceLayers.Num())
```

<a id="sym-1598744"></a>

## FVulkanDynamicRHI::SetupInstanceLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 309 · function

```
TArray<const ANSICHAR * > FVulkanDynamicRHI::SetupInstanceLayers(FVulkanInstanceExtensionArray & UEExtensions)
```

AST · строки 309–315

```
311 Объявляет — FVulkanIntanceSetupHelper InstanceHelper;
312 Объявляет — TArray<const ANSICHAR*> OutInstanceLayers = SetupLayers(InstanceHelper, UEExtensions);
313 Записывает в ActiveDebugLayerExtension значение InstanceHelper.ActiveDebugLayerExtension
314 Возвращает OutInstanceLayers
```

<a id="sym-1598745"></a>

## FVulkanDevice::SetupDeviceLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 317 · function

```
TArray<const ANSICHAR * > FVulkanDevice::SetupDeviceLayers(FVulkanDeviceExtensionArray & UEExtensions)
```

AST · строки 317–327

```
319 Объявляет — FVulkanDeviceSetupHelper DeviceHelper;
320 Записывает в DeviceHelper.Gpu значение Gpu
321 Записывает в DeviceHelper.bSupportsDebugUtilsExt значение RHI->SupportsDebugUtilsExt()
322 Объявляет — TArray<const ANSICHAR*> OutDeviceLayers = SetupLayers(DeviceHelper, UEExtensions);
323 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
324   Записывает в bUseLegacyDebugMarkerExt значение !DeviceHelper.bSupportsDebugUtilsExt && DeviceHelper.bSupportsDebugMarkerExt
326 Возвращает OutDeviceLayers
```

<a id="sym-1598746"></a>

## FVulkanDynamicRHI::SetupValidationRequests

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 329 · function

```
void FVulkanDynamicRHI::SetupValidationRequests()
```

AST · строки 329–355

```
331 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
332   Объявляет — int32 VulkanValidationOption = GValidationCvar.GetValueOnAnyThread();
335   Если (FParse::Param(FCommandLine::Get(), TEXT("vulkandebug")))
338     Вызывает GValidationCvar->Set(2, ECVF_SetByCommandline)
340   Иначе
340     Если (FParse::Value(FCommandLine::Get(), TEXT("vulkanvalidation="), VulkanValidationOption))
342       Вызывает GValidationCvar->Set(VulkanValidationOption, ECVF_SetByCommandline)
345   Если (FParse::Param(FCommandLine::Get(), TEXT("gpuvalidation")))
347     Если (GValidationCvar->GetInt() < 2)
349       Вызывает GValidationCvar->Set(2, ECVF_SetByCommandline)
351     Вызывает GGPUValidationCvar->Set(2, ECVF_SetByCommandline)
353   Записывает в GRHIGlobals.IsDebugLayerEnabled значение (GValidationCvar.GetValueOnAnyThread() > 0)
```

<a id="sym-1598747"></a>

## FVulkanIntanceSetupHelper::AddDebugLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 359 · function

```
void FVulkanIntanceSetupHelper::AddDebugLayers(const TArray<FLayerWithExtensions> & LayerProperties,FVulkanInstanceExtensionArray & UEExtensions,TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 359–468

```
361 Если (FParse::Param(FCommandLine::Get(), TEXT("vktrace")))
363   Объявляет — const char* GfxReconstructName = "VK_LAYER_LUNARG_gfxreconstruct";
364   Если (AddRequestedLayer(GfxReconstructName, LayerProperties, UEExtensions, OutLayers))
366     Записывает в ActiveDebugLayerExtension значение FVulkanDynamicRHI::EActiveDebugLayerExtension::GfxReconstructLayer
368   Иначе
370     Объявляет — const char* VkTraceName = "VK_LAYER_LUNARG_vktrace";
371     Если (AddRequestedLayer(VkTraceName, LayerProperties, UEExtensions, OutLayers))
373       Записывает в ActiveDebugLayerExtension значение FVulkanDynamicRHI::EActiveDebugLayerExtension::VkTraceLayer
378 Объявляет — const bool bGfxReconstructOrVkTrace = (ActiveDebugLayerExtension != FVulkanDynamicRHI::EActiveDebugLayerExtension::None);
380 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
381   Если (FParse::Param(FCommandLine::Get(), TEXT("vulkanapidump")))
383     Если (bGfxReconstructOrVkTrace)
385       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Can't enable api_dump when GfxReconstruct/VkTrace is enabled.")
387     Иначе
389       Объявляет — const char* VkApiDumpName = "VK_LAYER_LUNARG_api_dump";
390       Объявляет — const bool bApiDumpFound = AddRequestedLayer(VkApiDumpName, LayerProperties, UEExtensions, OutLayers);
391       Если (bApiDumpFound)
393         Объявляет — const FString ApiDumpFileName = FString::Printf(TEXT("%s/vk_apidump.%s.txt"), *FPaths::ProjectLogDir(), *FDateTime::Now().ToString());
394         Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("VK_APIDUMP_LOG_FILENAME"), *ApiDumpFileName)
395         Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("VK_APIDUMP_DETAILED"), TEXT("true"))
396         Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("VK_APIDUMP_FLUSH"), TEXT("true"))
397         Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("VK_APIDUMP_OUTPUT_FORMAT"), TEXT("text"))
399       Иначе
401         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to find Vulkan instance layer %ls", ANSI_TO_TCHAR(VkApiDumpName))
407   Объявляет — const bool bUseVulkanValidation = GRHIGlobals.IsDebugLayerEnabled;
408   Если (!bGfxReconstructOrVkTrace && bUseVulkanValidation)
410     Если (!AddRequestedLayer(KHRONOS_STANDARD_VALIDATION_LAYER_NAME, LayerProperties, UEExtensions, OutLayers))
412       Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
414         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to find Vulkan instance validation layer %ls;  Do you have the Vulkan SDK Installed?", TEXT(KHRONOS_STANDARD_VALIDATION_LAYER_NAME))
415         Ветка препроцессора — #else
416           Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to find Vulkan instance validation layer %ls", TEXT(KHRONOS_STANDARD_VALIDATION_LAYER_NAME))
421   Объявляет — bool bVulkanEnableDrawMarkers = VULKAN_ENABLE_DRAW_MARKERS;
422   Объявляет — const bool bForceDebugUtils = bVulkanEnableDrawMarkers || FParse::Param(FCommandLine::Get(), TEXT("vulkandebugutils"));
423   Если ((bUseVulkanValidation || bForceDebugUtils) && (ActiveDebugLayerExtension == FVulkanDynamicRHI::EActiveDebugLayerExtension::None))
425     Объявляет — auto FindLayerContainingExtension = [](const ANSICHAR* ExtensionName, const TArray<FLayerWithExtensions>& LayerProperties) { for (int32 LayerIndex = 0; LayerIndex < LayerProperties.Num(); ++LayerIndex) { for (int32 ExtIndex = 0; ExtIndex < LayerProperties[LayerIndex].ExtensionProperties.Num(); ++ExtIndex) { if (!FCStringAnsi::Strcmp(LayerProperties[LayerIndex].ExtensionProperties[ExtIndex].extensionName, ExtensionName)) { return LayerIndex; } } } return (int32)INDEX_NONE; };
440     Объявляет — auto ActivateDebuggingExtension = [&](const ANSICHAR* ExtensionName) { const int32 ExtensionIndex = FVulkanInstanceExtension::FindExtension(UEExtensions, ExtensionName); check(ExtensionIndex != INDEX_NONE); // If the extension is supported, activate it and set it as our active debugging extension if (UEExtensions[ExtensionIndex]->IsSupported()) { UEExtensions[ExtensionIndex]->SetActivated(); return true; } return false; };
454     Если (ActivateDebuggingExtension(VK_EXT_DEBUG_UTILS_EXTENSION_NAME))
456       Записывает в ActiveDebugLayerExtension значение FVulkanDynamicRHI::EActiveDebugLayerExtension::DebugUtilsExtension
459     Объявляет — const bool bRequiresValidationFeatures = (GGPUValidationCvar.GetValueOnAnyThread() != 0) || (FParse::Param(FCommandLine::Get(), TEXT("vulkanbestpractices"))) || (FParse::Param(FCommandLine::Get(), TEXT("vulkandebugsync")));
462     Если (bRequiresValidationFeatures)
464       Вызывает ActivateDebuggingExtension(VK_EXT_VALIDATION_FEATURES_EXTENSION_NAME)
```

<a id="sym-1598748"></a>

## FVulkanIntanceSetupHelper::AddDebugLayers::__anon06fc65970402

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 426 · function

```
FVulkanIntanceSetupHelper::AddDebugLayers::__anon06fc65970402(const ANSICHAR* ExtensionName, const TArray<FLayerWithExtensions>& LayerProperties)
```

Лямбда AST · строки 426–438

```
425 Захват лямбды — []
427 Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerProperties.Num(); ++LayerIndex)
429   Цикл — for (int32 ExtIndex = 0; ExtIndex < LayerProperties[LayerIndex].ExtensionProperties.Num(); ++ExtIndex)
431     Если (!FCStringAnsi::Strcmp(LayerProperties[LayerIndex].ExtensionProperties[ExtIndex].extensionName, ExtensionName))
433       Возвращает LayerIndex
437 Возвращает (int32)INDEX_NONE
```

<a id="sym-1598749"></a>

## FVulkanIntanceSetupHelper::AddDebugLayers::__anon06fc65970502

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 440 · function

```
FVulkanIntanceSetupHelper::AddDebugLayers::__anon06fc65970502(const ANSICHAR* ExtensionName)
```

Лямбда AST · строки 440–452

```
440 Захват лямбды — [&]
442 Объявляет — const int32 ExtensionIndex = FVulkanInstanceExtension::FindExtension(UEExtensions, ExtensionName);
443 Вызывает check(ExtensionIndex != INDEX_NONE)
446 Если (UEExtensions[ExtensionIndex]->IsSupported())
448   Вызывает UEExtensions[ExtensionIndex]->SetActivated()
449   Возвращает true
451 Возвращает false
```

<a id="sym-1598750"></a>

## FVulkanDeviceSetupHelper::AddDebugLayers

Source/Runtime/VulkanRHI/Private/VulkanLayers.cpp, строка 471 · function

```
void FVulkanDeviceSetupHelper::AddDebugLayers(const TArray<FLayerWithExtensions> & LayerProperties,FVulkanDeviceExtensionArray & UEExtensions,TArray<const ANSICHAR * > & OutLayers)
```

AST · строки 471–496

```
473 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
474   Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
475     Записывает в GRenderDocFound значение (FindLayerIndexInList(RENDERDOC_LAYER_NAME, LayerProperties) != INDEX_NONE)
476     Ветка препроцессора — #else
477       Записывает в GRenderDocFound значение false
481 Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
483   Если (!bSupportsDebugUtilsExt)
485     Объявляет — const int32 ExtensionIndex = FVulkanDeviceExtension::FindExtension(UEExtensions, VK_EXT_DEBUG_MARKER_EXTENSION_NAME);
486     Вызывает check(ExtensionIndex != INDEX_NONE)
489     Если (UEExtensions[ExtensionIndex]->IsSupported())
491       Вызывает UEExtensions[ExtensionIndex]->SetActivated()
492       Записывает в bSupportsDebugMarkerExt значение true
```

<a id="sym-1598751"></a>

## FVulkanLayout::FVulkanLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.cpp, строка 6 · function

```
FVulkanLayout::FVulkanLayout(FVulkanDevice & InDevice,bool InGfxLayout,bool InUsesBindless)
```

AST · строки 6–13

```
7 Инициализирует — : Device(InDevice) , DescriptorSetLayout(&InDevice) , PipelineLayout(VK_NULL_HANDLE) , bIsGfxLayout(InGfxLayout) , bUsesBindless(InUsesBindless)
12 Пустое тело функции.
```

<a id="sym-1598752"></a>

## FVulkanLayout::~FVulkanLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.cpp, строка 15 · function

```
FVulkanLayout::~FVulkanLayout()
```

AST · строки 15–22

```
17 Если (!bUsesBindless && PipelineLayout != VK_NULL_HANDLE)
19   Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::PipelineLayout, PipelineLayout)
20   Записывает в PipelineLayout значение VK_NULL_HANDLE
```

<a id="sym-1598753"></a>

## FVulkanLayout::Compile

Source/Runtime/VulkanRHI/Private/VulkanLayout.cpp, строка 24 · function

```
void FVulkanLayout::Compile(FVulkanDescriptorSetLayoutMap & DSetLayoutMap)
```

AST · строки 24–46

```
26 Вызывает check(PipelineLayout == VK_NULL_HANDLE)
28 Вызывает DescriptorSetLayout.Compile(DSetLayoutMap)
30 Если (bUsesBindless)
33   Записывает в PipelineLayout значение Device.GetBindlessDescriptorManager()->GetPipelineLayout()
35 Иначе
37   Объявляет — VkPipelineLayoutCreateInfo PipelineLayoutCreateInfo;
38   Вызывает ZeroVulkanStruct(PipelineLayoutCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO)
40   Объявляет — const TArray<VkDescriptorSetLayout>& LayoutHandles = DescriptorSetLayout.GetHandles();
41   Записывает в PipelineLayoutCreateInfo.setLayoutCount значение LayoutHandles.Num()
42   Записывает в PipelineLayoutCreateInfo.pSetLayouts значение LayoutHandles.GetData()
44   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineLayout(Device.GetHandle(), &PipelineLayoutCreateInfo, VULKAN_CPU_ALLOCATOR, &PipelineLayout))
```

<a id="sym-1598754"></a>

## FVulkanLayout::FVulkanLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 12 · prototype

```
FVulkanLayout::FVulkanLayout(FVulkanDevice & InDevice,bool InGfxLayout,bool InUsesBindless)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598751)

<a id="sym-1598755"></a>

## FVulkanLayout::~FVulkanLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 13 · prototype

```
FVulkanLayout::~FVulkanLayout()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598752)

<a id="sym-1598756"></a>

## FVulkanLayout::GetDescriptorSetsLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 15 · function

```
const FVulkanDescriptorSetsLayout & FVulkanLayout::GetDescriptorSetsLayout() const
```

Границы Ctags · строки 15–18

```
17 Возвращает DescriptorSetLayout
```

<a id="sym-1598757"></a>

## FVulkanLayout::GetPipelineLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 20 · function

```
VkPipelineLayout FVulkanLayout::GetPipelineLayout() const
```

AST · строки 20–23

```
22 Возвращает PipelineLayout
```

<a id="sym-1598758"></a>

## FVulkanLayout::HasDescriptors

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 25 · function

```
bool FVulkanLayout::HasDescriptors() const
```

AST · строки 25–28

```
27 Возвращает DescriptorSetLayout.GetLayouts().Num() > 0
```

<a id="sym-1598759"></a>

## FVulkanLayout::GetDescriptorSetLayoutHash

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 30 · function

```
uint32 FVulkanLayout::GetDescriptorSetLayoutHash() const
```

Возвращает результат DescriptorSetLayout.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает DescriptorSetLayout.GetHash()
```

<a id="sym-1598760"></a>

## FVulkanLayout::IsGfxLayout

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 35 · function

```
bool FVulkanLayout::IsGfxLayout() const
```

AST · строки 35–38

```
37 Возвращает bIsGfxLayout
```

<a id="sym-1598761"></a>

## FVulkanLayout::Compile

Source/Runtime/VulkanRHI/Private/VulkanLayout.h, строка 48 · prototype

```
void FVulkanLayout::Compile(FVulkanDescriptorSetLayoutMap & DSetLayoutMap)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598753)

<a id="sym-1598762"></a>

## VulkanDynamicAPI::ENUM_VK_ENTRYPOINTS_ALL

Source/Runtime/VulkanRHI/Private/VulkanLoader.h, строка 322 · prototype

```
VulkanDynamicAPI::ENUM_VK_ENTRYPOINTS_ALL(DECLARE_VK_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-516)

<a id="sym-1598763"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 106 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_UniformBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598764"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 107 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_MultiBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598765"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 108 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_RingBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598766"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 109 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_FrameTempBuffer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598767"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 110 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_ImageRenderTarget)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598768"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 111 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_ImageOther)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598769"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 112 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_BufferUAV)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598770"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 113 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_BufferStaging)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598771"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 114 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_BufferOther)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598772"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 115 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_TempBlocks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598773"></a>

## DEFINE_STAT

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 116 · prototype

```
DEFINE_STAT(STAT_VulkanAllocation_Allocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1598774"></a>

## DumpRenderTargetPoolMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 304 · prototype

```
void DumpRenderTargetPoolMemory(FOutputDevice & OutputDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1598775"></a>

## FVulkanTrackInfo::FVulkanTrackInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 319 · function

```
FVulkanTrackInfo::FVulkanTrackInfo()
```

AST · строки 319–323

```
320 Инициализирует — : Data(0) , SizeOrLine(0)
322 Пустое тело функции.
```

<a id="sym-1598776"></a>

## VulkanTrackGetString

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 335 · function

```
FString VulkanTrackGetString(FVulkanTrackInfo & Track)
```

AST · строки 335–356

```
337 Если (Track.SizeOrLine < 0)
339   Объявляет — const size_t STRING_SIZE = 16 * 1024;
340   Объявляет — ANSICHAR StackTraceString[STRING_SIZE];
341   Объявляет — uint64* Stack = (uint64*)Track.Data;
342   Вызывает FMemory::Memset(StackTraceString, 0, sizeof(StackTraceString))
343   Объявляет — SIZE_T StringSize = STRING_SIZE;
344   Цикл — for (int32 Index = 0; Index < -Track.SizeOrLine; ++Index)
346     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Index, Stack[Index], StackTraceString, StringSize, 0)
347     Вызывает FCStringAnsi::StrncatTruncateDest(StackTraceString, (int32)StringSize, LINE_TERMINATOR_ANSI)
349   Объявляет — FString Out = FString::Printf(TEXT("\n%S\n"), StackTraceString);
350   Возвращает Out
352 Иначе
354   Возвращает FString::Printf(TEXT("\n%S:%d\n"), (const char*)Track.Data, Track.SizeOrLine)
```

<a id="sym-1598777"></a>

## VulkanTrackFillInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 358 · function

```
void VulkanTrackFillInfo(FVulkanTrackInfo & Track,const char * File,uint32 Line)
```

AST · строки 358–372

```
360 Если (GVulkanMemoryBackTrace > 0)
362   Объявляет — uint64* Stack = ((Track.Data != nullptr) && (Track.SizeOrLine < 0)) ? (uint64*)Track.Data : new uint64[GVulkanMemoryBackTrace];
363   Объявляет — int32 Depth = FPlatformStackWalk::CaptureStackBackTrace(Stack, GVulkanMemoryBackTrace);
364   Записывает в Track.SizeOrLine значение -Depth
365   Записывает в Track.Data значение Stack
367 Иначе
369   Записывает в Track.Data значение (void*)File
370   Записывает в Track.SizeOrLine значение Line
```

<a id="sym-1598778"></a>

## VulkanTrackFreeInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 373 · function

```
void VulkanTrackFreeInfo(FVulkanTrackInfo & Track)
```

AST с фрагментами · строки 373–381

```
375 Если (Track.SizeOrLine < 0)
377   Операция — delete[] (uint64*)Track.Data
379 Записывает в Track.Data значение 0
380 Записывает в Track.SizeOrLine значение 0
```

<a id="sym-1598779"></a>

## VulkanRHI::FResourceHeapStats::operator +=

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 415 · function

```
FResourceHeapStats & VulkanRHI::FResourceHeapStats::operator +=(const FResourceHeapStats & Other)
```

Границы Ctags · строки 415–426

```
417 Обновляет BufferAllocations операцией += с Other.BufferAllocations
418 Обновляет ImageAllocations операцией += с Other.ImageAllocations
419 Обновляет UsedImageMemory операцией += с Other.UsedImageMemory
420 Обновляет UsedBufferMemory операцией += с Other.UsedBufferMemory
421 Обновляет TotalMemory операцией += с Other.TotalMemory
422 Обновляет Pages операцией += с Other.Pages
423 Обновляет ImagePages операцией += с Other.ImagePages
424 Обновляет BufferPages операцией += с Other.BufferPages
425 Возвращает *this
```

<a id="sym-1598780"></a>

## VulkanRHI::IterateVulkanAllocations

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 430 · function

```
void VulkanRHI::IterateVulkanAllocations(Callback F,uint32 AllocatorIndex)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает checkNoEntry()
```

<a id="sym-1598781"></a>

## VulkanRHI::VulkanAllocationTypeToString

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 449 · function

```
const TCHAR * VulkanRHI::VulkanAllocationTypeToString(EVulkanAllocationType Type)
```

AST · строки 449–462

```
451 Выбор ветви — switch (Type)
453   Ветка EVulkanAllocationEmpty
453     Возвращает TEXT("Empty")
454   Ветка EVulkanAllocationPooledBuffer
454     Возвращает TEXT("PooledBuffer")
455   Ветка EVulkanAllocationBuffer
455     Возвращает TEXT("Buffer")
456   Ветка EVulkanAllocationImage
456     Возвращает TEXT("Image")
457   Ветка EVulkanAllocationImageDedicated
457     Возвращает TEXT("ImageDedicated")
458   Ветка default
459     Вызывает checkNoEntry()
461 Возвращает TEXT("")
```

<a id="sym-1598782"></a>

## VulkanRHI::VulkanAllocationMetaTypeToString

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 463 · function

```
const TCHAR * VulkanRHI::VulkanAllocationMetaTypeToString(EVulkanAllocationMetaType MetaType)
```

AST · строки 463–481

```
465 Выбор ветви — switch(MetaType)
467   Ветка EVulkanAllocationMetaUnknown
467     Возвращает TEXT("Unknown")
468   Ветка EVulkanAllocationMetaUniformBuffer
468     Возвращает TEXT("UBO")
469   Ветка EVulkanAllocationMetaMultiBuffer
469     Возвращает TEXT("MultiBuf")
470   Ветка EVulkanAllocationMetaRingBuffer
470     Возвращает TEXT("RingBuf")
471   Ветка EVulkanAllocationMetaFrameTempBuffer
471     Возвращает TEXT("FrameTemp")
472   Ветка EVulkanAllocationMetaImageRenderTarget
472     Возвращает TEXT("ImageRT")
473   Ветка EVulkanAllocationMetaImageOther
473     Возвращает TEXT("Image")
474   Ветка EVulkanAllocationMetaBufferUAV
474     Возвращает TEXT("BufferUAV")
475   Ветка EVulkanAllocationMetaBufferStaging
475     Возвращает TEXT("BufferStg")
476   Ветка EVulkanAllocationMetaBufferOther
476     Возвращает TEXT("BufOthr")
477   Ветка default
478     Вызывает checkNoEntry()
480 Возвращает TEXT("")
```

<a id="sym-1598783"></a>

## VulkanRHI::DecMetaStats

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 483 · function

```
void VulkanRHI::DecMetaStats(EVulkanAllocationMetaType MetaType,uint32 Size)
```

AST · строки 483–518

```
485 Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_Allocated, Size)
486 Выбор ветви — switch (MetaType)
488   Ветка EVulkanAllocationMetaUniformBuffer
489     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_UniformBuffer, Size)
490     Выходит из ближайшего цикла или switch — break;
491   Ветка EVulkanAllocationMetaMultiBuffer
492     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_MultiBuffer, Size)
493     Выходит из ближайшего цикла или switch — break;
494   Ветка EVulkanAllocationMetaRingBuffer
495     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_RingBuffer, Size)
496     Выходит из ближайшего цикла или switch — break;
497   Ветка EVulkanAllocationMetaFrameTempBuffer
498     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_FrameTempBuffer, Size)
499     Выходит из ближайшего цикла или switch — break;
500   Ветка EVulkanAllocationMetaImageRenderTarget
501     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_ImageRenderTarget, Size)
502     Выходит из ближайшего цикла или switch — break;
503   Ветка EVulkanAllocationMetaImageOther
504     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_ImageOther, Size)
505     Выходит из ближайшего цикла или switch — break;
506   Ветка EVulkanAllocationMetaBufferUAV
507     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferUAV, Size)
508     Выходит из ближайшего цикла или switch — break;
509   Ветка EVulkanAllocationMetaBufferStaging
510     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferStaging, Size)
511     Выходит из ближайшего цикла или switch — break;
512   Ветка EVulkanAllocationMetaBufferOther
513     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferOther, Size)
514     Выходит из ближайшего цикла или switch — break;
515   Ветка default
516     Вызывает checkNoEntry()
```

<a id="sym-1598784"></a>

## VulkanRHI::IncMetaStats

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 519 · function

```
void VulkanRHI::IncMetaStats(EVulkanAllocationMetaType MetaType,uint32 Size)
```

AST · строки 519–555

```
521 Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_Allocated, Size)
523 Выбор ветви — switch (MetaType)
525   Ветка EVulkanAllocationMetaUniformBuffer
526     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_UniformBuffer, Size)
527     Выходит из ближайшего цикла или switch — break;
528   Ветка EVulkanAllocationMetaMultiBuffer
529     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_MultiBuffer, Size)
530     Выходит из ближайшего цикла или switch — break;
531   Ветка EVulkanAllocationMetaRingBuffer
532     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_RingBuffer, Size)
533     Выходит из ближайшего цикла или switch — break;
534   Ветка EVulkanAllocationMetaFrameTempBuffer
535     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_FrameTempBuffer, Size)
536     Выходит из ближайшего цикла или switch — break;
537   Ветка EVulkanAllocationMetaImageRenderTarget
538     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_ImageRenderTarget, Size)
539     Выходит из ближайшего цикла или switch — break;
540   Ветка EVulkanAllocationMetaImageOther
541     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_ImageOther, Size)
542     Выходит из ближайшего цикла или switch — break;
543   Ветка EVulkanAllocationMetaBufferUAV
544     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferUAV, Size)
545     Выходит из ближайшего цикла или switch — break;
546   Ветка EVulkanAllocationMetaBufferStaging
547     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferStaging, Size)
548     Выходит из ближайшего цикла или switch — break;
549   Ветка EVulkanAllocationMetaBufferOther
550     Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferOther, Size)
551     Выходит из ближайшего цикла или switch — break;
552   Ветка default
553     Вызывает checkNoEntry()
```

<a id="sym-1598785"></a>

## VulkanRHI::FDeviceMemoryManager::FDeviceMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 557 · function

```
VulkanRHI::FDeviceMemoryManager::FDeviceMemoryManager()
```

AST · строки 557–569

```
557 Инициализирует — : MemoryUpdateTime(0.0), DeviceHandle(VK_NULL_HANDLE), Device(nullptr), NumAllocations(0), PeakNumAllocations(0), bHasUnifiedMemory(false), bSupportsMemoryless(false), PrimaryHeapIndex(-1)
567 Вызывает FMemory::Memzero(MemoryBudget)
568 Вызывает FMemory::Memzero(MemoryProperties)
```

<a id="sym-1598786"></a>

## VulkanRHI::FDeviceMemoryManager::~FDeviceMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 571 · function

```
VulkanRHI::FDeviceMemoryManager::~FDeviceMemoryManager()
```

Передаёт управление Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает Deinit()
```

<a id="sym-1598787"></a>

## VulkanRHI::FDeviceMemoryManager::UpdateMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 576 · function

```
void VulkanRHI::FDeviceMemoryManager::UpdateMemoryProperties()
```

AST · строки 576–663

```
578 Объявляет — const bool bHasMemoryBudget = Device->GetOptionalExtensions().HasMemoryBudget;
580 Если (bHasMemoryBudget)
582   Объявляет — VkPhysicalDeviceMemoryProperties2 MemoryProperties2;
583   Вызывает ZeroVulkanStruct(MemoryBudget, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT)
584   Вызывает ZeroVulkanStruct(MemoryProperties2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2)
585   Записывает в MemoryProperties2.pNext значение &MemoryBudget
586   Вызывает VulkanRHI::vkGetPhysicalDeviceMemoryProperties2(Device->GetPhysicalHandle(), &MemoryProperties2)
587   Вызывает FMemory::Memcpy(MemoryProperties, MemoryProperties2.memoryProperties)
589   Цикл — for (uint32 Heap = 0; Heap < VK_MAX_MEMORY_HEAPS; ++Heap)
591     Записывает в MemoryBudget.heapBudget[Heap] значение GVulkanBudgetPercentageScale * MemoryBudget.heapBudget[Heap] / 100
594   Объявляет — VkDeviceSize BudgetX = 0;
595   Цикл — for (uint32 Heap = 6; Heap < VK_MAX_MEMORY_HEAPS; ++Heap)
597     Обновляет BudgetX операцией += с MemoryBudget.heapBudget[Heap]
599   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudget0, MemoryBudget.heapBudget[0])
600   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudget1, MemoryBudget.heapBudget[1])
601   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudget2, MemoryBudget.heapBudget[2])
602   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudget3, MemoryBudget.heapBudget[3])
603   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudget4, MemoryBudget.heapBudget[4])
604   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudget5, MemoryBudget.heapBudget[5])
605   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryBudgetX, BudgetX)
607   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryUsage0, MemoryBudget.heapUsage[0])
608   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryUsage1, MemoryBudget.heapUsage[1])
609   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryUsage2, MemoryBudget.heapUsage[2])
610   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryUsage3, MemoryBudget.heapUsage[3])
611   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryUsage4, MemoryBudget.heapUsage[4])
612   Вызывает SET_DWORD_STAT(STAT_VulkanMemoryUsage5, MemoryBudget.heapUsage[5])
614 Иначе
616   Вызывает VulkanRHI::vkGetPhysicalDeviceMemoryProperties(Device->GetPhysicalHandle(), &MemoryProperties)
620 Записывает в MemoryStats значение FRHIMemoryStats{}
621 Объявляет — uint64 HeapBudget, HeapUsed;
623 Цикл — for (uint32 HeapIndex = 0; HeapIndex < MemoryProperties.memoryHeapCount; ++HeapIndex)
625   Объявляет — const bool bLocalHeap = (MemoryProperties.memoryHeaps[HeapIndex].flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT) != 0;
627   Если (bHasMemoryBudget)
629     Записывает в HeapBudget значение MemoryBudget.heapBudget[HeapIndex]
630     Записывает в HeapUsed значение MemoryBudget.heapUsage[HeapIndex]
632   Иначе
634     Записывает в HeapBudget значение MemoryProperties.memoryHeaps[HeapIndex].size
636     Если (HeapIndex < (uint32)HeapInfos.Num())
638       Записывает в HeapUsed значение HeapInfos[HeapIndex].UsedSize
640     Иначе
642       Записывает в HeapUsed значение 0
646   Если (bLocalHeap)
648     Обновляет MemoryStats.BudgetLocal операцией += с HeapBudget
649     Обновляет MemoryStats.UsedLocal операцией += с HeapUsed
651   Иначе
653     Обновляет MemoryStats.BudgetSystem операцией += с HeapBudget
654     Обновляет MemoryStats.UsedSystem операцией += с HeapUsed
658 Записывает в MemoryStats.AvailableLocal значение (MemoryStats.UsedLocal < MemoryStats.BudgetLocal) ? (MemoryStats.BudgetLocal - MemoryStats.UsedLocal) : 0
659 Записывает в MemoryStats.AvailableSystem значение (MemoryStats.UsedSystem < MemoryStats.BudgetSystem) ? (MemoryStats.BudgetSystem - MemoryStats.UsedSystem) : 0
661 Записывает в MemoryStats.DemotedLocal значение (MemoryStats.UsedLocal > MemoryStats.BudgetLocal) ? (MemoryStats.UsedLocal - MemoryStats.BudgetLocal) : 0
662 Записывает в MemoryStats.DemotedSystem значение (MemoryStats.UsedSystem > MemoryStats.BudgetSystem) ? (MemoryStats.UsedSystem - MemoryStats.BudgetSystem) : 0
```

<a id="sym-1598788"></a>

## VulkanRHI::FDeviceMemoryManager::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 665 · function

```
void VulkanRHI::FDeviceMemoryManager::Init(FVulkanDevice * InDevice)
```

AST · строки 665–712

```
667 Вызывает check(Device == nullptr)
668 Записывает в Device значение InDevice
669 Записывает в NumAllocations значение 0
670 Записывает в PeakNumAllocations значение 0
672 Записывает в bHasUnifiedMemory значение FVulkanPlatform::HasUnifiedMemory()
674 Записывает в DeviceHandle значение Device->GetHandle()
675 Вызывает UpdateMemoryProperties()
677 Записывает в PrimaryHeapIndex значение -1
678 Объявляет — uint64 PrimaryHeapSize = 0;
679 Объявляет — uint32 NonLocalHeaps = 0;
681 Цикл — for(uint32 i = 0; i < MemoryProperties.memoryHeapCount; ++i)
684   Если (VKHasAllFlags(MemoryProperties.memoryHeaps[i].flags, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT))
686     Если (MemoryProperties.memoryHeaps[i].size > PrimaryHeapSize)
688       Записывает в PrimaryHeapIndex значение i
689       Записывает в PrimaryHeapSize значение MemoryProperties.memoryHeaps[i].size
692   Иначе
694     Операция — NonLocalHeaps++
697 Если (0 == NonLocalHeaps)
699   Записывает в PrimaryHeapIndex значение -1
703 Записывает в bSupportsMemoryless значение false
704 Цикл — for (uint32 i = 0; i < MemoryProperties.memoryTypeCount && !bSupportsMemoryless; ++i)
706   Записывает в bSupportsMemoryless значение VKHasAllFlags(MemoryProperties.memoryTypes[i].propertyFlags, VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT)
709 Вызывает HeapInfos.AddDefaulted(MemoryProperties.memoryHeapCount)
711 Вызывает PrintMemInfo()
```

<a id="sym-1598789"></a>

## VulkanRHI::MetaTypeCanEvict

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 714 · function

```
bool VulkanRHI::MetaTypeCanEvict(EVulkanAllocationMetaType MetaType)
```

AST · строки 714–727

```
716 Выбор ветви — switch(MetaType)
718   Ветка EVulkanAllocationMetaImageOther
718     Возвращает true
720   Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
721     Ветка EVulkanAllocationMetaMultiBuffer
721       Возвращает (GVulkanEvictionAllowBuffers != 0)
722     Ветка EVulkanAllocationMetaImageRenderTarget
722       Возвращает (GVulkanEvictionAllowRenderTargets != 0)
725   Ветка default
725     Возвращает false
```

<a id="sym-1598790"></a>

## VulkanRHI::FDeviceMemoryManager::PrintMemInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 731 · function

```
void VulkanRHI::FDeviceMemoryManager::PrintMemInfo() const
```

AST · строки 731–793

```
733 Объявляет — auto ToMB = [](uint64 ByteSize) { return (float)ByteSize / (1024.f * 1024.f); };
734 Объявляет — auto ToPct = [](uint64 Used, uint64 Total) { return 100.f * (float)Used / (float)Total; };
736 Объявляет — const uint32 MaxAllocations = Device->GetLimits().maxMemoryAllocationCount;
737 Вызывает VULKAN_LOGMEMORY(TEXT("Max memory allocations %u."), MaxAllocations)
739 Вызывает VULKAN_LOGMEMORY(TEXT("%d Device Memory Heaps:"), MemoryProperties.memoryHeapCount)
740 Цикл — for (uint32 HeapIndex = 0; HeapIndex < MemoryProperties.memoryHeapCount; ++HeapIndex)
742   Объявляет — const bool bIsGPUHeap = VKHasAllFlags(MemoryProperties.memoryHeaps[HeapIndex].flags, VK_MEMORY_HEAP_DEVICE_LOCAL_BIT);
743   Объявляет — const VkDeviceSize UsedMemory = (HeapIndex < (uint32)HeapInfos.Num()) ? HeapInfos[HeapIndex].UsedSize : 0;
745   Вызывает VULKAN_LOGMEMORY(TEXT(" %2d: Flags 0x%x - Size %llu (%.2f MB) - Used %llu (%.2f%%)%s%s"), HeapIndex, MemoryProperties.memoryHeaps[HeapIndex].flags, MemoryProperties.memoryHeaps[HeapIndex].size, ToMB(MemoryProperties.memoryHeaps[HeapIndex].size), UsedMemory, ToPct(UsedMemory, MemoryProperties.memoryHeaps[HeapIndex].size), bIsGPUHeap ? TEXT(" - DeviceLocal") : TEXT(""), (PrimaryHeapIndex == (int32)HeapIndex) ? TEXT(" - PrimaryHeap") : TEXT(""))
756 Вызывает VULKAN_LOGMEMORY(TEXT("%d Device Memory Types (%sunified):"), MemoryProperties.memoryTypeCount, bHasUnifiedMemory ? TEXT("") : TEXT("Not "))
757 Цикл — for (uint32 HeapIndex = 0; HeapIndex < MemoryProperties.memoryHeapCount; ++HeapIndex)
759   Цикл — for (uint32 TypeIndex = 0; TypeIndex < MemoryProperties.memoryTypeCount; ++TypeIndex)
761     Если (HeapIndex == MemoryProperties.memoryTypes[TypeIndex].heapIndex)
763       Объявляет — const VkMemoryPropertyFlags MemoryPropertyFlags = MemoryProperties.memoryTypes[TypeIndex].propertyFlags;
764       Вызывает VULKAN_LOGMEMORY(TEXT(" %2d: Flags 0x%05x - Heap %2d - %s"), TypeIndex, MemoryPropertyFlags, HeapIndex, MemoryPropertyFlags ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, MemoryPropertyFlags) : TEXT(""))
771 Если (Device->GetOptionalExtensions().HasMemoryBudget)
773   Вызывает VULKAN_LOGMEMORY(TEXT("Memory Budget Extension:"))
774   Вызывает VULKAN_LOGMEMORY(TEXT("\t         | Usage                     | Budget          | Size            |"))
775   Вызывает VULKAN_LOGMEMORY(TEXT("\t---------|------------------------------------------------------------------|"))
776   Цикл — for(uint32 HeapIndex = 0; HeapIndex < VK_MAX_MEMORY_HEAPS; ++HeapIndex)
778     Объявляет — const VkDeviceSize Budget = MemoryBudget.heapBudget[HeapIndex];
779     Объявляет — const VkDeviceSize Usage = MemoryBudget.heapUsage[HeapIndex];
780     Если (0 != Budget || 0 != Usage)
782       Объявляет — const VkDeviceSize Size = MemoryProperties.memoryHeaps[HeapIndex].size;
783       Вызывает VULKAN_LOGMEMORY(TEXT("\t HEAP %02d | %6.2f%% / %13.2f MB | %13.2f MB | %13.2f MB |"), HeapIndex, ToPct(Usage, Size), ToMB(Usage), ToMB(Budget), ToMB(Size))
787   Вызывает VULKAN_LOGMEMORY(TEXT("\t---------|------------------------------------------------------------------|"))
789 Иначе
791   Вызывает VULKAN_LOGMEMORY(TEXT("Memory Budget unavailable"))
```

<a id="sym-1598791"></a>

## VulkanRHI::FDeviceMemoryManager::PrintMemInfo::__anoncc15b2c00202

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 733 · function

```
VulkanRHI::FDeviceMemoryManager::PrintMemInfo::__anoncc15b2c00202(uint64 ByteSize)
```

Лямбда AST · строки 733–733

```
733 Захват лямбды — []
733 Возвращает (float)ByteSize / (1024.f * 1024.f)
```

<a id="sym-1598792"></a>

## VulkanRHI::FDeviceMemoryManager::PrintMemInfo::__anoncc15b2c00302

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 734 · function

```
VulkanRHI::FDeviceMemoryManager::PrintMemInfo::__anoncc15b2c00302(uint64 Used, uint64 Total)
```

Лямбда AST · строки 734–734

```
734 Захват лямбды — []
734 Возвращает 100.f * (float)Used / (float)Total
```

<a id="sym-1598793"></a>

## VulkanRHI::FDeviceMemoryManager::GetEvictedMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 795 · function

```
uint32 VulkanRHI::FDeviceMemoryManager::GetEvictedMemoryProperties()
```

AST · строки 795–809

```
797 Если (Device->GetVendorId() == EGpuVendorId::Amd)
799   Возвращает VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
801 Иначе
801   Если (Device->GetVendorId() == EGpuVendorId::Nvidia)
803     Возвращает 0
805   Иначе
807     Возвращает 0
```

<a id="sym-1598794"></a>

## VulkanRHI::FDeviceMemoryManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 812 · function

```
void VulkanRHI::FDeviceMemoryManager::Deinit()
```

AST · строки 812–824

```
814 Вызывает TrimMemory(true)
815 Цикл — for (int32 Index = 0; Index < HeapInfos.Num(); ++Index)
817   Если (HeapInfos[Index].Allocations.Num())
819     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Found %d unfreed allocations!", HeapInfos[Index].Allocations.Num())
820     Вызывает DumpMemory()
823 Записывает в NumAllocations значение 0
```

<a id="sym-1598795"></a>

## VulkanRHI::FDeviceMemoryManager::SupportsMemoryType

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 826 · function

```
bool VulkanRHI::FDeviceMemoryManager::SupportsMemoryType(VkMemoryPropertyFlags Properties) const
```

AST · строки 826–836

```
828 Цикл — for (uint32 Index = 0; Index < MemoryProperties.memoryTypeCount; ++Index)
830   Если (MemoryProperties.memoryTypes[Index].propertyFlags == Properties)
832     Возвращает true
835 Возвращает false
```

<a id="sym-1598796"></a>

## VulkanRHI::FDeviceMemoryManager::GetPrimaryHeapStatus

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 838 · function

```
void VulkanRHI::FDeviceMemoryManager::GetPrimaryHeapStatus(uint64 & OutAllocated,uint64 & OutLimit)
```

AST · строки 838–850

```
840 Если (PrimaryHeapIndex < 0)
842   Записывает в OutAllocated значение 0
843   Записывает в OutLimit значение 1
845 Иначе
847   Записывает в OutAllocated значение HeapInfos[PrimaryHeapIndex].UsedSize
848   Записывает в OutLimit значение GetBaseHeapSize(PrimaryHeapIndex)
```

<a id="sym-1598797"></a>

## VulkanRHI::FDeviceMemoryManager::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 852 · function

```
FDeviceMemoryAllocation * VulkanRHI::FDeviceMemoryManager::Alloc(bool bCanFail,VkDeviceSize AllocationSize,uint32 MemoryTypeBits,VkMemoryPropertyFlags MemoryPropertyFlags,void * DedicatedAllocateInfo,float Priority,bool bExternal,const char * File,uint32 Line)
```

AST · строки 852–857

```
854 Объявляет — uint32 MemoryTypeIndex = ~0;
855 Вызывает VERIFYVULKANRESULT(this->GetMemoryTypeFromProperties(MemoryTypeBits, MemoryPropertyFlags, &MemoryTypeIndex))
856 Возвращает Alloc(bCanFail, AllocationSize, MemoryTypeIndex, DedicatedAllocateInfo, Priority, bExternal, File, Line)
```

<a id="sym-1598798"></a>

## VulkanRHI::FDeviceMemoryManager::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 859 · function

```
FDeviceMemoryAllocation * VulkanRHI::FDeviceMemoryManager::Alloc(bool bCanFail,VkDeviceSize AllocationSize,uint32 MemoryTypeIndex,void * DedicatedAllocateInfo,float Priority,bool bExternal,const char * File,uint32 Line)
```

AST с фрагментами · строки 859–1058

```
861 Вызывает SCOPED_NAMED_EVENT(FDeviceMemoryManager_Alloc, FColor::Cyan)
862 Объявляет — FScopeLock Lock(&DeviceMemLock);
864 Если (!DedicatedAllocateInfo)
866   Объявляет — FDeviceMemoryBlockKey Key = {MemoryTypeIndex, AllocationSize};
867   Объявляет — FDeviceMemoryBlock& Block = Allocations.FindOrAdd(Key);
868   Если (Block.Allocations.Num() > 0)
870     Объявляет — FDeviceMemoryBlock::FFreeBlock Alloc = Block.Allocations.Pop();
872     Выбор ветви — switch (MemoryTypeIndex)
874       Ветка 0
875         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory0, AllocationSize)
876         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory0Reserved, AllocationSize)
877         Выходит из ближайшего цикла или switch — break;
878       Ветка 1
879         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory1, AllocationSize)
880         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory1Reserved, AllocationSize)
881         Выходит из ближайшего цикла или switch — break;
882       Ветка 2
883         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory2, AllocationSize)
884         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory2Reserved, AllocationSize)
885         Выходит из ближайшего цикла или switch — break;
886       Ветка 3
887         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory3, AllocationSize)
888         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory3Reserved, AllocationSize)
889         Выходит из ближайшего цикла или switch — break;
890       Ветка 4
891         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory4, AllocationSize)
892         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory4Reserved, AllocationSize)
893         Выходит из ближайшего цикла или switch — break;
894       Ветка 5
895         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory5, AllocationSize)
896         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory5Reserved, AllocationSize)
897         Выходит из ближайшего цикла или switch — break;
898       Ветка default
899         Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemoryX, AllocationSize)
900         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryXReserved, AllocationSize)
901         Выходит из ближайшего цикла или switch — break;
903     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryReserved, AllocationSize)
904     Возвращает Alloc.Allocation
908 Вызывает check(AllocationSize > 0)
909 Вызывает check(MemoryTypeIndex < MemoryProperties.memoryTypeCount)
911 Объявляет — VkMemoryAllocateInfo Info;
912 Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO)
913 Записывает в Info.allocationSize значение AllocationSize
914 Записывает в Info.memoryTypeIndex значение MemoryTypeIndex
917 Ветка препроцессора — #if VULKAN_SUPPORTS_MEMORY_PRIORITY
918   Объявляет — VkMemoryPriorityAllocateInfoEXT Prio;
919   Если (Device->GetOptionalExtensions().HasMemoryPriority)
921     Вызывает ZeroVulkanStruct(Prio, VK_STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT)
922     Записывает в Prio.priority значение Priority
923     Записывает в Info.pNext значение &Prio
927 Ветка препроцессора — #if VULKAN_SUPPORTS_DEDICATED_ALLOCATION
928   Если (DedicatedAllocateInfo)
930     Записывает в ((VkMemoryDedicatedAllocateInfoKHR*)DedicatedAllocateInfo)->pNext значение Info.pNext
931     Записывает в Info.pNext значение DedicatedAllocateInfo
932     Вызывает INC_DWORD_STAT_BY(STAT_VulkanDedicatedMemory, AllocationSize)
933     Вызывает IncMetaStats(EVulkanAllocationMetaImageRenderTarget, AllocationSize)
937 Объявляет — VkExportMemoryAllocateInfoKHR VulkanExportMemoryAllocateInfoKHR = {};
938 Ветка препроцессора — #if PLATFORM_WINDOWS
939   Объявляет — VkExportMemoryWin32HandleInfoKHR VulkanExportMemoryWin32HandleInfoKHR = {};
941 Если (bExternal)
943   Вызывает ZeroVulkanStruct(VulkanExportMemoryAllocateInfoKHR, VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_KHR)
944   Ветка препроцессора — #if PLATFORM_WINDOWS
945     Вызывает ZeroVulkanStruct(VulkanExportMemoryWin32HandleInfoKHR, VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_KHR)
946     Записывает в VulkanExportMemoryWin32HandleInfoKHR.pNext значение Info.pNext
947     Записывает в VulkanExportMemoryWin32HandleInfoKHR.pAttributes значение NULL
948     Записывает в VulkanExportMemoryWin32HandleInfoKHR.dwAccess значение GENERIC_ALL
949     Записывает в VulkanExportMemoryWin32HandleInfoKHR.name значение (LPCWSTR)nullptr
950     Записывает в VulkanExportMemoryAllocateInfoKHR.pNext значение IsWindows8OrGreater() ? &VulkanExportMemoryWin32HandleInfoKHR : nullptr
951     Записывает в VulkanExportMemoryAllocateInfoKHR.handleTypes значение IsWindows8OrGreater() ? VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT : VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT
952     Ветка препроцессора — #else
953       Записывает в VulkanExportMemoryAllocateInfoKHR.pNext значение Info.pNext
954       Записывает в VulkanExportMemoryAllocateInfoKHR.handleTypes значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT_KHR
956   Записывает в Info.pNext значение &VulkanExportMemoryAllocateInfoKHR
959 Объявляет — VkMemoryAllocateFlagsInfo MemoryAllocateFlagsInfo;
960 Если (Device->GetOptionalExtensions().HasBufferDeviceAddress)
962   Вызывает ZeroVulkanStruct(MemoryAllocateFlagsInfo, VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO)
963   Записывает в MemoryAllocateFlagsInfo.flags значение VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT_KHR
964   Записывает в MemoryAllocateFlagsInfo.pNext значение Info.pNext
965   Записывает в Info.pNext значение &MemoryAllocateFlagsInfo
968 Объявляет — VkDeviceMemory Handle;
969 Объявляет — VkResult Result;
971 Ветка препроцессора — #if !UE_BUILD_SHIPPING
972   Если (MemoryTypeIndex == PrimaryHeapIndex && GVulkanFakeMemoryLimit && ((uint64)GVulkanFakeMemoryLimit << 20llu) < HeapInfos[PrimaryHeapIndex].UsedSize )
974     Записывает в Handle значение 0
975     Записывает в Result значение VK_ERROR_OUT_OF_DEVICE_MEMORY
977   Фрагмент с неоднозначным синтаксисом — else
980 Вызывает SCOPED_NAMED_EVENT(vkAllocateMemory, FColor::Cyan)
981 Записывает в Result значение VulkanRHI::vkAllocateMemory(DeviceHandle, &Info, VULKAN_CPU_ALLOCATOR, &Handle)
984 Если (Result == VK_ERROR_OUT_OF_DEVICE_MEMORY || Result == VK_ERROR_OUT_OF_HOST_MEMORY)
986   Если (bCanFail)
988     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Failed to allocate Device Memory, Requested=%.2fKb MemTypeIndex=%d", (float)Info.allocationSize / 1024.0f, Info.memoryTypeIndex)
989     Возвращает nullptr
991   Объявляет — const TCHAR* MemoryType = TEXT("?");
992   Выбор ветви — switch (Result)
994     Ветка VK_ERROR_OUT_OF_HOST_MEMORY
994       Записывает в MemoryType значение TEXT("Host")
994       Выходит из ближайшего цикла или switch — break;
995     Ветка VK_ERROR_OUT_OF_DEVICE_MEMORY
995       Записывает в MemoryType значение TEXT("Local")
995       Выходит из ближайшего цикла или switch — break;
997   Вызывает DumpRenderTargetPoolMemory(*GLog)
998   Вызывает Device->GetMemoryManager().DumpMemory()
999   Вызывает GLog->Panic()
1001   Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Out of %ls Memory, Requested%.2fKB MemTypeIndex=%d\n", MemoryType, AllocationSize / 1024.f, MemoryTypeIndex)
1003 Иначе
1005   Вызывает VERIFYVULKANRESULT(Result)
1008 Объявляет — FDeviceMemoryAllocation* NewAllocation = new FDeviceMemoryAllocation;
1009 Записывает в NewAllocation->DeviceHandle значение DeviceHandle
1010 Записывает в NewAllocation->Handle значение Handle
1011 Записывает в NewAllocation->Size значение AllocationSize
1012 Записывает в NewAllocation->MemoryTypeIndex значение MemoryTypeIndex
1013 Записывает в NewAllocation->bCanBeMapped значение VKHasAllFlags(MemoryProperties.memoryTypes[MemoryTypeIndex].propertyFlags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)
1014 Записывает в NewAllocation->bIsCoherent значение VKHasAllFlags(MemoryProperties.memoryTypes[MemoryTypeIndex].propertyFlags, VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)
1015 Записывает в NewAllocation->bIsCached значение VKHasAllFlags(MemoryProperties.memoryTypes[MemoryTypeIndex].propertyFlags, VK_MEMORY_PROPERTY_HOST_CACHED_BIT)
1016 Ветка препроцессора — #if VULKAN_SUPPORTS_DEDICATED_ALLOCATION
1017   Записывает в NewAllocation->bDedicatedMemory значение DedicatedAllocateInfo != 0
1018   Ветка препроцессора — #else
1019     Записывает в NewAllocation->bDedicatedMemory значение 0
1021 Вызывает VULKAN_FILL_TRACK_INFO(NewAllocation->Track, File, Line)
1022 Операция — ++NumAllocations
1023 Записывает в PeakNumAllocations значение FMath::Max(NumAllocations, PeakNumAllocations)
1025 Если (NumAllocations == Device->GetLimits().maxMemoryAllocationCount && !GVulkanSingleAllocationPerResource)
1027   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Hit Maximum # of allocations (%d) reported by device!", NumAllocations)
1030 Объявляет — uint32 HeapIndex = MemoryProperties.memoryTypes[MemoryTypeIndex].heapIndex;
1031 Вызывает HeapInfos[HeapIndex].Allocations.Add(NewAllocation)
1032 Обновляет HeapInfos[HeapIndex].UsedSize операцией += с AllocationSize
1033 Записывает в HeapInfos[HeapIndex].PeakSize значение FMath::Max(HeapInfos[HeapIndex].PeakSize, HeapInfos[HeapIndex].UsedSize)
1035 Ветка препроцессора — #if VULKAN_USE_LLM
1036   Вызывает LLM_PLATFORM_SCOPE_VULKAN(ELLMTagVulkan::VulkanDriverMemoryGPU)
1037   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, (void*)NewAllocation->Handle, AllocationSize, ELLMTag::GraphicsPlatform, ELLMAllocType::System))
1038   Вызывает LLM_TRACK_VULKAN_SPARE_MEMORY_GPU((int64)AllocationSize)
1039   Ветка препроцессора — #else
1040     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, (void*)NewAllocation->Handle, AllocationSize, ELLMTag::GraphicsPlatform))
1041     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, (void*)NewAllocation->Handle, AllocationSize, ELLMTag::Untagged))
1044 Вызывает INC_DWORD_STAT(STAT_VulkanNumPhysicalMemAllocations)
1045 Выбор ветви — switch(MemoryTypeIndex)
1047   Ветка 0
1047     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory0, AllocationSize)
1047     Выходит из ближайшего цикла или switch — break;
1048   Ветка 1
1048     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory1, AllocationSize)
1048     Выходит из ближайшего цикла или switch — break;
1049   Ветка 2
1049     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory2, AllocationSize)
1049     Выходит из ближайшего цикла или switch — break;
1050   Ветка 3
1050     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory3, AllocationSize)
1050     Выходит из ближайшего цикла или switch — break;
1051   Ветка 4
1051     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory4, AllocationSize)
1051     Выходит из ближайшего цикла или switch — break;
1052   Ветка 5
1052     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory5, AllocationSize)
1052     Выходит из ближайшего цикла или switch — break;
1053   Ветка default
1053     Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemoryX, AllocationSize)
1053     Выходит из ближайшего цикла или switch — break;
1055 Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemoryTotal, AllocationSize)
1057 Возвращает NewAllocation
```

<a id="sym-1598799"></a>

## VulkanRHI::FDeviceMemoryManager::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1060 · function

```
void VulkanRHI::FDeviceMemoryManager::Free(FDeviceMemoryAllocation * & Allocation)
```

AST · строки 1060–1113

```
1062 Вызывает SCOPED_NAMED_EVENT(FDeviceMemoryManager_Free, FColor::Cyan)
1063 Объявляет — FScopeLock Lock(&DeviceMemLock);
1065 Вызывает check(Allocation)
1066 Вызывает check(Allocation->Handle != VK_NULL_HANDLE)
1067 Вызывает check(!Allocation->bFreedBySystem)
1068 Если (Allocation->bDedicatedMemory)
1070   Вызывает DEC_DWORD_STAT_BY(STAT_VulkanDedicatedMemory, Allocation->Size)
1071   Вызывает DecMetaStats(EVulkanAllocationMetaImageRenderTarget, Allocation->Size)
1073 Выбор ветви — switch (Allocation->MemoryTypeIndex)
1075   Ветка 0
1075     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory0, Allocation->Size)
1075     Выходит из ближайшего цикла или switch — break;
1076   Ветка 1
1076     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory1, Allocation->Size)
1076     Выходит из ближайшего цикла или switch — break;
1077   Ветка 2
1077     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory2, Allocation->Size)
1077     Выходит из ближайшего цикла или switch — break;
1078   Ветка 3
1078     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory3, Allocation->Size)
1078     Выходит из ближайшего цикла или switch — break;
1079   Ветка 4
1079     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory4, Allocation->Size)
1079     Выходит из ближайшего цикла или switch — break;
1080   Ветка 5
1080     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory5, Allocation->Size)
1080     Выходит из ближайшего цикла или switch — break;
1081   Ветка default
1081     Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryX, Allocation->Size)
1081     Выходит из ближайшего цикла или switch — break;
1083 Если (!Allocation->bDedicatedMemory)
1085   Объявляет — VkDeviceSize AllocationSize = Allocation->Size;
1086   Объявляет — FDeviceMemoryBlockKey Key = { Allocation->MemoryTypeIndex, AllocationSize };
1087   Объявляет — FDeviceMemoryBlock& Block = Allocations.FindOrAdd(Key);
1088   Объявляет — FDeviceMemoryBlock::FFreeBlock FreeBlock = {Allocation, GFrameNumberRenderThread};
1089   Вызывает Block.Allocations.Add(FreeBlock)
1092   Выбор ветви — switch (Allocation->MemoryTypeIndex)
1094     Ветка 0
1094       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory0Reserved, AllocationSize)
1094       Выходит из ближайшего цикла или switch — break;
1095     Ветка 1
1095       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory1Reserved, AllocationSize)
1095       Выходит из ближайшего цикла или switch — break;
1096     Ветка 2
1096       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory2Reserved, AllocationSize)
1096       Выходит из ближайшего цикла или switch — break;
1097     Ветка 3
1097       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory3Reserved, AllocationSize)
1097       Выходит из ближайшего цикла или switch — break;
1098     Ветка 4
1098       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory4Reserved, AllocationSize)
1098       Выходит из ближайшего цикла или switch — break;
1099     Ветка 5
1099       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemory5Reserved, AllocationSize)
1099       Выходит из ближайшего цикла или switch — break;
1100     Ветка default
1101       Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemoryXReserved, AllocationSize)
1102       Выходит из ближайшего цикла или switch — break;
1104   Вызывает INC_DWORD_STAT_BY(STAT_VulkanMemoryReserved, AllocationSize)
1107   Записывает в Allocation значение nullptr
1108   Завершает вызов без значения
1111 Вызывает FreeInternal(Allocation)
1112 Записывает в Allocation значение nullptr
```

<a id="sym-1598800"></a>

## VulkanRHI::FDeviceMemoryManager::FreeInternal

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1114 · function

```
void VulkanRHI::FDeviceMemoryManager::FreeInternal(FDeviceMemoryAllocation * Allocation)
```

AST · строки 1114–1140

```
1116 Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryTotal, Allocation->Size)
1117 Вызывает VulkanRHI::vkFreeMemory(DeviceHandle, Allocation->Handle, VULKAN_CPU_ALLOCATOR)
1119 Ветка препроцессора — #if VULKAN_USE_LLM
1120   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (void*)Allocation->Handle, ELLMAllocType::System))
1121   Вызывает LLM_TRACK_VULKAN_SPARE_MEMORY_GPU(-(int64)Allocation->Size)
1122   Ветка препроцессора — #else
1123     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (void*)Allocation->Handle))
1124     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, (void*)Allocation->Handle))
1127 Операция — --NumAllocations
1129 Вызывает DEC_DWORD_STAT(STAT_VulkanNumPhysicalMemAllocations)
1131 Объявляет — uint32 HeapIndex = MemoryProperties.memoryTypes[Allocation->MemoryTypeIndex].heapIndex;
1133 Обновляет HeapInfos[HeapIndex].UsedSize операцией -= с Allocation->Size
1134 Вызывает HeapInfos[HeapIndex].Allocations.RemoveSwap(Allocation)
1135 Записывает в Allocation->bFreedBySystem значение true
1137 Операция — delete Allocation
1138 Записывает в Allocation значение nullptr
```

<a id="sym-1598801"></a>

## VulkanRHI::FDeviceMemoryManager::TrimMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1141 · function

```
void VulkanRHI::FDeviceMemoryManager::TrimMemory(bool bFullTrim)
```

AST · строки 1141–1228

```
1143 Объявляет — FScopeLock Lock(&DeviceMemLock);
1145 Объявляет — const uint32 FrameThresholdFull = 100;
1148 Объявляет — const uint32 FrameThresholdPartial = 10;
1149 Объявляет — const uint32 LargeThresholdPartial = 5;
1150 Объявляет — const uint32 SmallThresholdPartial = 10;
1151 Объявляет — const uint64 SmallPageSize = (8llu << 20);
1153 Объявляет — uint32 Frame = GFrameNumberRenderThread;
1154 Перебор — for(TPair<FDeviceMemoryBlockKey, FDeviceMemoryBlock>& Pair : Allocations)
1156   Объявляет — FDeviceMemoryBlock& Block = Pair.Value;
1157   Объявляет — const uint32 ThresholdPartial = Block.Key.BlockSize <= SmallPageSize ? SmallThresholdPartial : LargeThresholdPartial;
1159   Объявляет — uint32 AbovePartialThreshold = 0;
1160   Объявляет — int32 Index = 0;
1161   Цикл с условием — while(Index < Block.Allocations.Num())
1163     Объявляет — FDeviceMemoryBlock::FFreeBlock& FreeBlock = Block.Allocations[Index];
1164     Если (FreeBlock.FrameFreed + FrameThresholdFull < Frame || bFullTrim)
1166       Объявляет — VkDeviceSize AllocationSize = FreeBlock.Allocation->GetSize();
1167       Выбор ветви — switch (FreeBlock.Allocation->MemoryTypeIndex)
1169         Ветка 0
1169           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory0Reserved, AllocationSize)
1169           Выходит из ближайшего цикла или switch — break;
1170         Ветка 1
1170           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory1Reserved, AllocationSize)
1170           Выходит из ближайшего цикла или switch — break;
1171         Ветка 2
1171           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory2Reserved, AllocationSize)
1171           Выходит из ближайшего цикла или switch — break;
1172         Ветка 3
1172           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory3Reserved, AllocationSize)
1172           Выходит из ближайшего цикла или switch — break;
1173         Ветка 4
1173           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory4Reserved, AllocationSize)
1173           Выходит из ближайшего цикла или switch — break;
1174         Ветка 5
1174           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory5Reserved, AllocationSize)
1174           Выходит из ближайшего цикла или switch — break;
1175         Ветка default
1176           Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryXReserved, AllocationSize)
1177           Выходит из ближайшего цикла или switch — break;
1179       Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryReserved, AllocationSize)
1181       Вызывает FreeInternal(FreeBlock.Allocation)
1182       Вызывает Block.Allocations.RemoveAt(Index)
1183       Переходит к следующей итерации — continue;
1185     Иначе
1185       Если (FreeBlock.FrameFreed + FrameThresholdPartial < Frame)
1187         Операция — AbovePartialThreshold++
1189     Операция — Index++
1191   Если (AbovePartialThreshold > ThresholdPartial)
1193     Объявляет — uint32 BlocksToFree = AbovePartialThreshold - ThresholdPartial;
1194     Записывает в Index значение 0
1195     Цикл с условием — while(Index < Block.Allocations.Num() && BlocksToFree > 0)
1197       Объявляет — FDeviceMemoryBlock::FFreeBlock& FreeBlock = Block.Allocations[Index];
1198       Если (FreeBlock.FrameFreed + FrameThresholdPartial < Frame)
1200         Объявляет — VkDeviceSize AllocationSize = FreeBlock.Allocation->GetSize();
1201         Выбор ветви — switch (FreeBlock.Allocation->MemoryTypeIndex)
1203           Ветка 0
1203             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory0Reserved, AllocationSize)
1203             Выходит из ближайшего цикла или switch — break;
1204           Ветка 1
1204             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory1Reserved, AllocationSize)
1204             Выходит из ближайшего цикла или switch — break;
1205           Ветка 2
1205             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory2Reserved, AllocationSize)
1205             Выходит из ближайшего цикла или switch — break;
1206           Ветка 3
1206             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory3Reserved, AllocationSize)
1206             Выходит из ближайшего цикла или switch — break;
1207           Ветка 4
1207             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory4Reserved, AllocationSize)
1207             Выходит из ближайшего цикла или switch — break;
1208           Ветка 5
1208             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemory5Reserved, AllocationSize)
1208             Выходит из ближайшего цикла или switch — break;
1209           Ветка default
1210             Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryXReserved, AllocationSize)
1211             Выходит из ближайшего цикла или switch — break;
1213         Вызывает DEC_DWORD_STAT_BY(STAT_VulkanMemoryReserved, AllocationSize)
1216         Вызывает FreeInternal(FreeBlock.Allocation)
1217         Вызывает Block.Allocations.RemoveAt(Index)
1218         Операция — BlocksToFree--
1219         Переходит к следующей итерации — continue;
1221       Иначе
1223         Операция — Index++
```

<a id="sym-1598802"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryDump

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1229 · function

```
void VulkanRHI::FDeviceMemoryManager::GetMemoryDump(TArray<FResourceHeapStats> & OutDeviceHeapsStats)
```

AST · строки 1229–1270

```
1231 Вызывает OutDeviceHeapsStats.SetNum(0)
1232 Цикл — for (int32 Index = 0; Index < HeapInfos.Num(); ++Index)
1234   Объявляет — FResourceHeapStats Stat;
1235   Записывает в Stat.MemoryFlags значение 0
1236   Объявляет — FHeapInfo& HeapInfo = HeapInfos[Index];
1237   Записывает в Stat.TotalMemory значение MemoryProperties.memoryHeaps[Index].size
1238   Цикл — for (uint32 TypeIndex = 0; TypeIndex < MemoryProperties.memoryTypeCount; ++TypeIndex)
1240     Если (MemoryProperties.memoryTypes[TypeIndex].heapIndex == Index)
1242       Обновляет Stat.MemoryFlags операцией |= с MemoryProperties.memoryTypes[TypeIndex].propertyFlags
1246   Цикл — for (int32 SubIndex = 0; SubIndex < HeapInfo.Allocations.Num(); ++SubIndex)
1248     Объявляет — FDeviceMemoryAllocation* Allocation = HeapInfo.Allocations[SubIndex];
1249     Обновляет Stat.BufferAllocations операцией += с 1
1250     Обновляет Stat.UsedBufferMemory операцией += с Allocation->Size
1251     Обновляет Stat.Pages операцией += с 1
1255   Перебор — for (TPair<FDeviceMemoryBlockKey, FDeviceMemoryBlock>& Pair : Allocations)
1257     Объявляет — uint32 MemoryType = Pair.Key.MemoryTypeIndex;
1258     Если (MemoryProperties.memoryTypes[MemoryType].heapIndex == Index)
1260       Перебор — for(FDeviceMemoryBlock::FFreeBlock& FreeBlock : Pair.Value.Allocations)
1262         Обновляет Stat.ImageAllocations операцией += с 1
1263         Обновляет Stat.UsedImageMemory операцией += с FreeBlock.Allocation->GetSize()
1264         Обновляет Stat.Pages операцией += с 1
1268   Вызывает OutDeviceHeapsStats.Add(Stat)
```

<a id="sym-1598803"></a>

## VulkanRHI::FDeviceMemoryManager::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1273 · function

```
void VulkanRHI::FDeviceMemoryManager::DumpMemory()
```

AST · строки 1273–1361

```
1275 Вызывает VULKAN_LOGMEMORY(TEXT("/******************************************* Device Memory ********************************************\\"))
1276 Вызывает PrintMemInfo()
1277 Вызывает VULKAN_LOGMEMORY(TEXT("Device Memory: %d allocations on %d heaps"), NumAllocations, HeapInfos.Num())
1278 Цикл — for (int32 Index = 0; Index < HeapInfos.Num(); ++Index)
1280   Объявляет — FHeapInfo& HeapInfo = HeapInfos[Index];
1281   Вызывает VULKAN_LOGMEMORY(TEXT("\tHeap %d, %d allocations"), Index, HeapInfo.Allocations.Num())
1282   Объявляет — uint64 TotalSize = 0;
1284   Если (HeapInfo.Allocations.Num() > 0)
1286     Вызывает VULKAN_LOGMEMORY(TEXT("\t\tAlloc AllocSize(MB) TotalSize(MB)    Handle"))
1289   Цикл — for (int32 SubIndex = 0; SubIndex < HeapInfo.Allocations.Num(); ++SubIndex)
1291     Объявляет — FDeviceMemoryAllocation* Allocation = HeapInfo.Allocations[SubIndex];
1292     Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%5d %13.3f %13.3f %p"), SubIndex, Allocation->Size / 1024.f / 1024.f, TotalSize / 1024.0f / 1024.0f, (void*)Allocation->Handle)
1293     Обновляет TotalSize операцией += с Allocation->Size
1295   Вызывает VULKAN_LOGMEMORY(TEXT("\t\tTotal Allocated %.2f MB, Peak %.2f MB"), TotalSize / 1024.0f / 1024.0f, HeapInfo.PeakSize / 1024.0f / 1024.0f)
1297 Вызывает VULKAN_LOGMEMORY(TEXT("Blocks Kept alive Current Frame (%d) "), GFrameNumberRenderThread)
1298 Вызывает VULKAN_LOGMEMORY(TEXT("Free Blocks in Allocations:"))
1299 Перебор — for (TPair<FDeviceMemoryBlockKey, FDeviceMemoryBlock>& Pair : Allocations)
1301   Объявляет — FDeviceMemoryBlock& Block = Pair.Value;
1302   Объявляет — FDeviceMemoryBlockKey& Key = Pair.Key;
1303   Перебор — for(FDeviceMemoryBlock::FFreeBlock& FreeBlock : Block.Allocations)
1305     Вызывает VULKAN_LOGMEMORY(TEXT("%02d %12lld : %p/Frame %05d :: Size %6.2fMB"), Key.MemoryTypeIndex, Key.BlockSize, FreeBlock.Allocation, FreeBlock.FrameFreed, FreeBlock.Allocation->GetSize() / (1024.f * 1024.f))
1309 Ветка препроцессора — #if VULKAN_OBJECT_TRACKING
1311   Объявляет — TSortedMap<uint32, FVulkanMemoryBucket> AllocationBuckets;
1312   Объявляет — auto Collector = [&](const TCHAR* Name, FName ResourceName, void* Address, void* RHIRes, uint32 Width, uint32 Height, uint32 Depth, uint32 Format) { uint32 BytesPerPixel = (Format != VK_FORMAT_UNDEFINED ? GetNumBitsPerPixel((VkFormat)Format) : 8) / 8; uint32 Size = FPlatformMath::Max(Width,1u) * FPlatformMath::Max(Height,1u) * FPlatformMath::Max(Depth, 1u) * BytesPerPixel; uint32 Bucket = Size; if(Bucket >= (1<<20)) { Bucket = (Bucket + ((1 << 20) - 1)) & ~((1 << 20)-1); } else { Bucket = (Bucket + ((1 << 10) - 1)) & ~((1 << 10)-1); } FVulkanMemoryAllocation Allocation = { Name, ResourceName, Address, RHIRes, Size, Width, Height, Depth, BytesPerPixel }; FVulkanMemoryBucket& ActualBucket = AllocationBuckets.FindOrAdd(Bucket); ActualBucket.Allocations.Add(Allocation); };
1334   Вызывает TVulkanTrackBase<FVulkanTexture>::CollectAll(Collector)
1335   Вызывает TVulkanTrackBase<FVulkanBuffer>::CollectAll(Collector)
1336   Перебор — for(auto& Itr : AllocationBuckets)
1338     Вызывает VULKAN_LOGMEMORY(TEXT("***** BUCKET < %d kb *****"), Itr.Key/1024)
1339     Объявляет — FVulkanMemoryBucket& B = Itr.Value;
1340     Объявляет — uint32 Size = 0;
1341     Перебор — for (FVulkanMemoryAllocation& A : B.Allocations)
1343       Обновляет Size операцией += с A.Size
1345     Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%d / %d kb"), B.Allocations.Num(), Size / 1024)
1348     Вызывает B.Allocations.Sort([](const FVulkanMemoryAllocation& L, const FVulkanMemoryAllocation& R) { return L.Address < R.Address; } )
1353     Перебор — for(FVulkanMemoryAllocation& A : B.Allocations)
1355       Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%p/%p %6.2fkb (%d) %5d/%5d/%5d %s ::: %s"), A.Address, A.RHIResouce, A.Size / 1024.f, A.Size, A.Width, A.Height, A.Depth, A.Name, *A.ResourceName.ToString())
```

<a id="sym-1598804"></a>

## VulkanRHI::FDeviceMemoryManager::DumpMemory::__anoncc15b2c00402

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1313 · function

```
VulkanRHI::FDeviceMemoryManager::DumpMemory::__anoncc15b2c00402(const TCHAR* Name, FName ResourceName, void* Address, void* RHIRes, uint32 Width, uint32 Height, uint32 Depth, uint32 Format)
```

Лямбда AST · строки 1313–1331

```
1312 Захват лямбды — [&]
1314 Объявляет — uint32 BytesPerPixel = (Format != VK_FORMAT_UNDEFINED ? GetNumBitsPerPixel((VkFormat)Format) : 8) / 8;
1315 Объявляет — uint32 Size = FPlatformMath::Max(Width,1u) * FPlatformMath::Max(Height,1u) * FPlatformMath::Max(Depth, 1u) * BytesPerPixel;
1316 Объявляет — uint32 Bucket = Size;
1317 Если (Bucket >= (1<<20))
1319   Записывает в Bucket значение (Bucket + ((1 << 20) - 1)) & ~((1 << 20)-1)
1321 Иначе
1323   Записывает в Bucket значение (Bucket + ((1 << 10) - 1)) & ~((1 << 10)-1)
1325 Объявляет — FVulkanMemoryAllocation Allocation = { Name, ResourceName, Address, RHIRes, Size, Width, Height, Depth, BytesPerPixel };
1329 Объявляет — FVulkanMemoryBucket& ActualBucket = AllocationBuckets.FindOrAdd(Bucket);
1330 Вызывает ActualBucket.Allocations.Add(Allocation)
```

<a id="sym-1598805"></a>

## VulkanRHI::FDeviceMemoryManager::DumpMemory::__anoncc15b2c00502

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1349 · function

```
VulkanRHI::FDeviceMemoryManager::DumpMemory::__anoncc15b2c00502(const FVulkanMemoryAllocation& L, const FVulkanMemoryAllocation& R)
```

Лямбда AST · строки 1349–1351

```
1348 Захват лямбды — []
1350 Возвращает L.Address < R.Address
```

<a id="sym-1598806"></a>

## VulkanRHI::FDeviceMemoryManager::GetTotalMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1363 · function

```
uint64 VulkanRHI::FDeviceMemoryManager::GetTotalMemory(bool bGPU) const
```

AST · строки 1363–1376

```
1365 Объявляет — uint64 TotalMemory = 0;
1366 Цикл — for (uint32 Index = 0; Index < MemoryProperties.memoryHeapCount; ++Index)
1368   Объявляет — const bool bIsGPUHeap = ((MemoryProperties.memoryHeaps[Index].flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT) == VK_MEMORY_HEAP_DEVICE_LOCAL_BIT);
1370   Если (bIsGPUHeap == bGPU)
1372     Обновляет TotalMemory операцией += с MemoryProperties.memoryHeaps[Index].size
1375 Возвращает TotalMemory
```

<a id="sym-1598807"></a>

## VulkanRHI::FDeviceMemoryAllocation::~FDeviceMemoryAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1378 · function

```
VulkanRHI::FDeviceMemoryAllocation::~FDeviceMemoryAllocation()
```

AST · строки 1378–1381

```
1380 Вызывает checkf(bFreedBySystem, TEXT("Memory has to released calling FDeviceMemory::Free()!"))
```

<a id="sym-1598808"></a>

## VulkanRHI::FDeviceMemoryAllocation::Map

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1383 · function

```
void * VulkanRHI::FDeviceMemoryAllocation::Map(VkDeviceSize InSize,VkDeviceSize Offset)
```

AST · строки 1383–1393

```
1385 Вызывает check(bCanBeMapped)
1386 Если (!MappedPointer)
1388   Вызывает check(!MappedPointer)
1389   Вызывает checkf(InSize == VK_WHOLE_SIZE || InSize + Offset <= Size, TEXT("Failed to Map %llu bytes, Offset %llu, AllocSize %llu bytes"), InSize, Offset, Size)
1390   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkMapMemory(DeviceHandle, Handle, Offset, InSize, 0, &MappedPointer))
1392 Возвращает MappedPointer
```

<a id="sym-1598809"></a>

## VulkanRHI::FDeviceMemoryAllocation::Unmap

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1395 · function

```
void VulkanRHI::FDeviceMemoryAllocation::Unmap()
```

AST · строки 1395–1400

```
1397 Вызывает check(MappedPointer)
1398 Вызывает VulkanRHI::vkUnmapMemory(DeviceHandle, Handle)
1399 Записывает в MappedPointer значение nullptr
```

<a id="sym-1598810"></a>

## VulkanRHI::FDeviceMemoryAllocation::FlushMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1402 · function

```
void VulkanRHI::FDeviceMemoryAllocation::FlushMappedMemory(VkDeviceSize InOffset,VkDeviceSize InSize)
```

AST · строки 1402–1417

```
1404 Если (!IsCoherent() || GForceCoherent != 0)
1406   Вызывает check(IsMapped())
1407   Вызывает check(InOffset + InSize <= Size)
1408   Объявляет — const VkMappedMemoryRange Range = { .sType = VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE, .pNext = nullptr, .memory = Handle, .offset = InOffset, .size = InSize };
1415   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkFlushMappedMemoryRanges(DeviceHandle, 1, &Range))
```

<a id="sym-1598811"></a>

## VulkanRHI::FDeviceMemoryAllocation::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1419 · function

```
void VulkanRHI::FDeviceMemoryAllocation::InvalidateMappedMemory(VkDeviceSize InOffset,VkDeviceSize InSize)
```

AST · строки 1419–1434

```
1421 Если (!IsCoherent() || GForceCoherent != 0)
1423   Вызывает check(IsMapped())
1424   Вызывает check(InOffset + InSize <= Size)
1425   Объявляет — const VkMappedMemoryRange Range = { .sType = VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE, .pNext = nullptr, .memory = Handle, .offset = InOffset, .size = InSize };
1432   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkInvalidateMappedMemoryRanges(DeviceHandle, 1, &Range))
```

<a id="sym-1598812"></a>

## VulkanRHI::FRange::JoinConsecutiveRanges

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1436 · function

```
void VulkanRHI::FRange::JoinConsecutiveRanges(TArray<FRange> & Ranges)
```

AST · строки 1436–1461

```
1438 Если (Ranges.Num() > 1)
1440   Ветка препроцессора — #if !UE_VK_MEMORY_KEEP_FREELIST_SORTED
1441     Вызывает Ranges.Sort()
1442     Ветка препроцессора — #else
1443       Ветка препроцессора — #if UE_VK_MEMORY_KEEP_FREELIST_SORTED_CATCHBUGS
1444         Вызывает SanityCheck(Ranges)
1448   Ветка препроцессора — #if !UE_VK_MEMORY_JOIN_FREELIST_ON_THE_FLY
1449     Цикл — for (int32 Index = Ranges.Num() - 1; Index > 0; --Index)
1451       Объявляет — FRange& Current = Ranges[Index];
1452       Объявляет — FRange& Prev = Ranges[Index - 1];
1453       Если (Prev.Offset + Prev.Size == Current.Offset)
1455         Обновляет Prev.Size операцией += с Current.Size
1456         Вызывает Ranges.RemoveAt(Index, 1, false)
```

<a id="sym-1598813"></a>

## VulkanRHI::FRange::InsertAndTryToMerge

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1463 · function

```
int32 VulkanRHI::FRange::InsertAndTryToMerge(TArray<FRange> & Ranges,const FRange & Item,int32 ProposedIndex)
```

AST с фрагментами · строки 1463–1531

```
1465 Ветка препроцессора — #if !UE_VK_MEMORY_JOIN_FREELIST_ON_THE_FLY
1466   Объявляет — int32 Ret = Ranges.Insert(Item, ProposedIndex);
1467   Ветка препроцессора — #else
1476     Вызывает checkf(Item.Offset < Ranges[ProposedIndex].Offset, TEXT("FRange::InsertAndTryToMerge() was called to append an element - internal logic error, FRange::AppendAndTryToMerge() should have been called instead."))
1477     Объявляет — int32 Ret = ProposedIndex;
1478     Если (UNLIKELY(ProposedIndex == 0))
1481       Объявляет — FRange& NextRange = Ranges[Ret];
1483       Если (UNLIKELY(NextRange.Offset == Item.Offset + Item.Size))
1485         Записывает в NextRange.Offset значение Item.Offset
1486         Обновляет NextRange.Size операцией += с Item.Size
1488       Иначе
1490         Записывает в Ret значение Ranges.Insert(Item, ProposedIndex)
1493     Иначе
1496       Объявляет — FRange& NextRange = Ranges[ProposedIndex];
1497       Объявляет — FRange& PrevRange = Ranges[ProposedIndex - 1];
1500       Если (UNLIKELY(PrevRange.Offset + PrevRange.Size == Item.Offset))
1503         Обновляет PrevRange.Size операцией += с Item.Size
1505         Если (UNLIKELY(PrevRange.Offset + PrevRange.Size == NextRange.Offset))
1508           Обновляет PrevRange.Size операцией += с NextRange.Size
1509           Вызывает Ranges.RemoveAt(ProposedIndex)
1510           Записывает в Ret значение ProposedIndex - 1
1513       Иначе
1513         Если (UNLIKELY(Item.Offset + Item.Size == NextRange.Offset))
1516           Записывает в NextRange.Offset значение Item.Offset
1517           Обновляет NextRange.Size операцией += с Item.Size
1519         Иначе
1522           Записывает в Ret значение Ranges.Insert(Item, ProposedIndex)
1527 Ветка препроцессора — #if UE_VK_MEMORY_KEEP_FREELIST_SORTED_CATCHBUGS
1528   Вызывает SanityCheck(Ranges)
1530 Возвращает Ret
```

<a id="sym-1598814"></a>

## VulkanRHI::FRange::AppendAndTryToMerge

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1533 · function

```
int32 VulkanRHI::FRange::AppendAndTryToMerge(TArray<FRange> & Ranges,const FRange & Item)
```

AST · строки 1533–1556

```
1535 Ветка препроцессора — #if !UE_VK_MEMORY_JOIN_FREELIST_ON_THE_FLY
1536   Объявляет — int32 Ret = Ranges.Add(Item);
1537   Ветка препроцессора — #else
1538     Объявляет — int32 Ret = Ranges.Num() - 1;
1540     Вызывает checkf(Ret >= 0, TEXT("FRange::AppendAndTryToMerge() was called on an empty array."))
1541     Объявляет — FRange& PrevRange = Ranges[Ret];
1542     Если (UNLIKELY(PrevRange.Offset + PrevRange.Size == Item.Offset))
1544       Обновляет PrevRange.Size операцией += с Item.Size
1546     Иначе
1548       Записывает в Ret значение Ranges.Add(Item)
1552 Ветка препроцессора — #if UE_VK_MEMORY_KEEP_FREELIST_SORTED_CATCHBUGS
1553   Вызывает SanityCheck(Ranges)
1555 Возвращает Ret
```

<a id="sym-1598815"></a>

## VulkanRHI::FRange::AllocateFromEntry

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1558 · function

```
void VulkanRHI::FRange::AllocateFromEntry(TArray<FRange> & Ranges,int32 Index,uint32 SizeToAllocate)
```

AST · строки 1558–1575

```
1560 Объявляет — FRange& Entry = Ranges[Index];
1561 Если (SizeToAllocate < Entry.Size)
1564   Обновляет Entry.Size операцией -= с SizeToAllocate
1565   Обновляет Entry.Offset операцией += с SizeToAllocate
1567 Иначе
1570   Вызывает Ranges.RemoveAt(Index, EAllowShrinking::No)
1571   Ветка препроцессора — #if UE_VK_MEMORY_KEEP_FREELIST_SORTED_CATCHBUGS
1572     Вызывает SanityCheck(Ranges)
```

<a id="sym-1598816"></a>

## VulkanRHI::FRange::SanityCheck

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1577 · function

```
void VulkanRHI::FRange::SanityCheck(TArray<FRange> & Ranges)
```

AST · строки 1577–1596

```
1579 Если (UE_VK_MEMORY_KEEP_FREELIST_SORTED_CATCHBUGS)
1581   Объявляет — int32 Num = Ranges.Num();
1582   Если (Num > 1)
1584     Цикл — for (int32 ChkIndex = 0; ChkIndex < Num - 1; ++ChkIndex)
1586       Вызывает checkf(Ranges[ChkIndex].Offset < Ranges[ChkIndex + 1].Offset, TEXT("Array is not sorted!"))
1588       Ветка препроцессора — #if UE_VK_MEMORY_JOIN_FREELIST_ON_THE_FLY
1589         Вызывает checkf(Ranges[ChkIndex].Offset + Ranges[ChkIndex].Size < Ranges[ChkIndex + 1].Offset, TEXT("Ranges are overlapping or adjoining!"))
1590         Ветка препроцессора — #else
1591           Вызывает checkf(Ranges[ChkIndex].Offset + Ranges[ChkIndex].Size <= Ranges[ChkIndex + 1].Offset, TEXT("Ranges are overlapping!"))
```

<a id="sym-1598817"></a>

## VulkanRHI::FRange::Add

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1599 · function

```
int32 VulkanRHI::FRange::Add(TArray<FRange> & Ranges,const FRange & Item)
```

AST · строки 1599–1623

```
1601 Ветка препроцессора — #if UE_VK_MEMORY_KEEP_FREELIST_SORTED
1603   Объявляет — int32 NumRanges = Ranges.Num();
1604   Если (LIKELY(NumRanges <= 0))
1606     Возвращает Ranges.Add(Item)
1609   Объявляет — FRange* Data = Ranges.GetData();
1610   Цикл — for (int32 Index = 0; Index < NumRanges; ++Index)
1612     Если (UNLIKELY(Data[Index].Offset > Item.Offset))
1614       Возвращает InsertAndTryToMerge(Ranges, Item, Index)
1619   Возвращает AppendAndTryToMerge(Ranges, Item)
1620   Ветка препроцессора — #else
1621     Возвращает Ranges.Add(Item)
```

<a id="sym-1598818"></a>

## VulkanRHI::FDeviceMemoryManager::GetBaseHeapSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1625 · function

```
VkDeviceSize VulkanRHI::FDeviceMemoryManager::GetBaseHeapSize(uint32 HeapIndex) const
```

AST · строки 1625–1635

```
1627 Объявляет — VkDeviceSize HeapSize = MemoryProperties.memoryHeaps[HeapIndex].size;
1628 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1629   Если (GVulkanFakeMemoryLimit && PrimaryHeapIndex == HeapIndex)
1631     Записывает в HeapSize значение FMath::Min<VkDeviceSize>((uint64)GVulkanFakeMemoryLimit << 20llu, HeapSize)
1634 Возвращает HeapSize
```

<a id="sym-1598819"></a>

## VulkanRHI::FVulkanResourceHeap::GetPageSizeBucket

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1638 · function

```
uint32 VulkanRHI::FVulkanResourceHeap::GetPageSizeBucket(FVulkanPageSizeBucket & BucketOut,EType Type,uint32 AllocationSize,bool bForceSingleAllocation)
```

AST · строки 1638–1659

```
1640 Если (bForceSingleAllocation)
1642   Объявляет — uint32 Bucket = PageSizeBuckets.Num()-1;
1643   Записывает в BucketOut значение PageSizeBuckets[Bucket]
1644   Возвращает Bucket
1646 Объявляет — uint32 Mask = 0;
1647 Обновляет Mask операцией |= с (Type == EType::Image) ? FVulkanPageSizeBucket::BUCKET_MASK_IMAGE : 0
1648 Обновляет Mask операцией |= с (Type == EType::Buffer) ? FVulkanPageSizeBucket::BUCKET_MASK_BUFFER: 0
1649 Перебор — for(FVulkanPageSizeBucket& B : PageSizeBuckets)
1651   Если (Mask == (B.BucketMask & Mask) && AllocationSize <= B.AllocationMax)
1653     Записывает в BucketOut значение B
1654     Возвращает &B - &PageSizeBuckets[0]
1657 Вызывает checkNoEntry()
1658 Возвращает 0xffffffff
```

<a id="sym-1598820"></a>

## VulkanRHI::FDeviceMemoryManager::GetHeapIndex

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1661 · function

```
uint32 VulkanRHI::FDeviceMemoryManager::GetHeapIndex(uint32 MemoryTypeIndex)
```

AST · строки 1661–1664

```
1663 Возвращает MemoryProperties.memoryTypes[MemoryTypeIndex].heapIndex
```

<a id="sym-1598821"></a>

## VulkanRHI::FVulkanResourceHeap::FVulkanResourceHeap

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1669 · function

```
VulkanRHI::FVulkanResourceHeap::FVulkanResourceHeap(FMemoryManager * InOwner,uint32 InMemoryTypeIndex,uint32 InOverridePageSize)
```

AST · строки 1669–1680

```
1670 Инициализирует — : Owner(InOwner) , MemoryTypeIndex((uint16)InMemoryTypeIndex) , HeapIndex((uint16)InOwner->GetDevice().GetDeviceMemoryManager().GetHeapIndex(InMemoryTypeIndex)) , bIsHostCachedSupported(false) , bIsLazilyAllocatedSupported(false) , OverridePageSize(InOverridePageSize) , PeakPageSize(0) , UsedMemory(0) , PageIDCounter(0)
1679 Пустое тело функции.
```

<a id="sym-1598822"></a>

## VulkanRHI::FVulkanResourceHeap::~FVulkanResourceHeap

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1682 · function

```
VulkanRHI::FVulkanResourceHeap::~FVulkanResourceHeap()
```

AST · строки 1682–1707

```
1684 Объявляет — auto DeletePages = [&](TArray<FVulkanSubresourceAllocator*>& UsedPages, const TCHAR* Name) { bool bLeak = false; for (int32 Index = UsedPages.Num() - 1; Index >= 0; --Index) { FVulkanSubresourceAllocator* Page = UsedPages[Index]; bLeak |= !Page->JoinFreeBlocks(); Owner->GetDevice().GetDeviceMemoryManager().Free(Page->MemoryAllocation); delete Page; } UsedPages.Reset(0); return bLeak; };
1697 Объявляет — bool bDump = false;
1698 Перебор — for(TArray<FVulkanSubresourceAllocator*>& Pages : ActivePages)
1700   Записывает в bDump значение bDump || DeletePages(Pages, TEXT("Pages"))
1702 Если (bDump)
1704   Вызывает Owner->GetDevice().GetMemoryManager().DumpMemory()
1705   Вызывает GLog->Flush()
```

<a id="sym-1598823"></a>

## VulkanRHI::FVulkanResourceHeap::~FVulkanResourceHeap::__anoncc15b2c00602

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1685 · function

```
VulkanRHI::FVulkanResourceHeap::~FVulkanResourceHeap::__anoncc15b2c00602(TArray<FVulkanSubresourceAllocator*>& UsedPages, const TCHAR* Name)
```

Лямбда AST · строки 1685–1696

```
1684 Захват лямбды — [&]
1686 Объявляет — bool bLeak = false;
1687 Цикл — for (int32 Index = UsedPages.Num() - 1; Index >= 0; --Index)
1689   Объявляет — FVulkanSubresourceAllocator* Page = UsedPages[Index];
1690   Обновляет bLeak операцией |= с !Page->JoinFreeBlocks()
1691   Вызывает Owner->GetDevice().GetDeviceMemoryManager().Free(Page->MemoryAllocation)
1692   Операция — delete Page
1694 Вызывает UsedPages.Reset(0)
1695 Возвращает bLeak
```

<a id="sym-1598824"></a>

## VulkanRHI::FVulkanResourceHeap::ReleasePage

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1708 · function

```
void VulkanRHI::FVulkanResourceHeap::ReleasePage(FVulkanSubresourceAllocator * InPage)
```

AST · строки 1708–1716

```
1710 Вызывает Owner->UnregisterSubresourceAllocator(InPage)
1711 Объявляет — FDeviceMemoryAllocation* Allocation = InPage->MemoryAllocation;
1712 Записывает в InPage->MemoryAllocation значение 0
1713 Вызывает Owner->GetDevice().GetDeviceMemoryManager().Free(Allocation )
1714 Обновляет UsedMemory операцией -= с InPage->MaxSize
1715 Операция — delete InPage
```

<a id="sym-1598825"></a>

## VulkanRHI::FVulkanResourceHeap::FreePage

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1718 · function

```
void VulkanRHI::FVulkanResourceHeap::FreePage(FVulkanSubresourceAllocator * InPage)
```

AST · строки 1718–1754

```
1720 Объявляет — FScopeLock ScopeLock(&PagesLock);
1721 Вызывает check(InPage->JoinFreeBlocks())
1722 Объявляет — int32 Index = -1;
1724 Записывает в InPage->FrameFreed значение GFrameNumberRenderThread
1726 Если (InPage->GetType() == EVulkanAllocationImageDedicated)
1728   Если (UsedDedicatedImagePages.Find(InPage, Index))
1730     Вызывает UsedDedicatedImagePages.RemoveAtSwap(Index, EAllowShrinking::No)
1732   Иначе
1734     Вызывает checkNoEntry()
1737 Иначе
1739   Объявляет — uint8 BucketId = InPage->BucketId;
1741   Объявляет — TArray<FVulkanSubresourceAllocator*>& Pages = ActivePages[BucketId];
1742   Если (Pages.Find(InPage, Index))
1744     Вызывает Pages.RemoveAtSwap(Index, EAllowShrinking::No)
1746   Иначе
1748     Вызывает checkNoEntry()
1750   Вызывает check(!Pages.Find(InPage, Index))
1753 Вызывает ReleasePage(InPage)
```

<a id="sym-1598826"></a>

## VulkanRHI::FVulkanResourceHeap::EvictOne

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1756 · function

```
uint64 VulkanRHI::FVulkanResourceHeap::EvictOne(FVulkanDevice & Device,const FVulkanContextArray & Contexts)
```

AST · строки 1756–1772

```
1758 Объявляет — FScopeLock ScopeLock(&PagesLock);
1759 Цикл — for(int32 Index = MAX_BUCKETS - 2; Index >= 0; Index--)
1761   Объявляет — TArray<FVulkanSubresourceAllocator*>& Pages = ActivePages[Index];
1762   Цикл — for (int32 Index2 = 0; Index2 < Pages.Num(); ++Index2)
1764     Объявляет — FVulkanSubresourceAllocator* Allocator = Pages[Index2];
1765     Если (!Allocator->bIsEvicting && Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict)
1767       Возвращает Allocator->EvictToHost(Device, Contexts)
1771 Возвращает 0
```

<a id="sym-1598827"></a>

## VulkanRHI::FVulkanResourceHeap::SetDefragging

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1774 · function

```
void VulkanRHI::FVulkanResourceHeap::SetDefragging(FVulkanSubresourceAllocator * Allocator)
```

AST · строки 1774–1806

```
1776 Объявляет — uint32 Flags = Allocator->GetSubresourceAllocatorFlags();
1777 Объявляет — int32 CurrentIndex = -1;
1778 Объявляет — int32 LastIndex = -1;
1779 Объявляет — uint32 BucketId = Allocator->BucketId;
1780 Объявляет — TArray<FVulkanSubresourceAllocator*>& Pages = ActivePages[BucketId];
1781 Цикл — for(int32 Index = 0; Index < Pages.Num(); ++Index)
1783   Объявляет — FVulkanSubresourceAllocator* Used = Pages[Index];
1784   Если (Flags == (Allocator->GetSubresourceAllocatorFlags()))
1786     Если (Used == Allocator)
1788       Записывает в CurrentIndex значение Index
1789       Вызывает Used->SetIsDefragging(true)
1791     Иначе
1793       Записывает в LastIndex значение Index
1794       Вызывает Used->SetIsDefragging(false)
1798 Вызывает check(CurrentIndex != -1)
1801 Если (LastIndex > CurrentIndex)
1803   Записывает в Pages[CurrentIndex] значение Pages[LastIndex]
1804   Записывает в Pages[LastIndex] значение Allocator
```

<a id="sym-1598828"></a>

## VulkanRHI::FVulkanResourceHeap::GetIsDefragging

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1808 · function

```
bool VulkanRHI::FVulkanResourceHeap::GetIsDefragging(FVulkanSubresourceAllocator * Allocator)
```

Возвращает результат Allocator->GetIsDefragging без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1808–1811

```
1810 Возвращает Allocator->GetIsDefragging()
```

<a id="sym-1598829"></a>

## VulkanRHI::FVulkanResourceHeap::DefragTick

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1813 · function

```
void VulkanRHI::FVulkanResourceHeap::DefragTick(FVulkanDevice & Device,const FVulkanContextArray & Contexts,uint32 Count)
```

AST · строки 1813–1923

```
1815 Вызывает SCOPED_NAMED_EVENT(FVulkanSubresourceAllocator_DefragTick, FColor::Cyan)
1817 Объявляет — FScopeLock ScopeLock(&PagesLock);
1819 Объявляет — FVulkanSubresourceAllocator* CurrentDefragTarget = 0;
1821 Перебор — for(TArray<FVulkanSubresourceAllocator*>& Pages : ActivePages)
1823   Цикл — for (int32 Index = 0; Index < Pages.Num(); ++Index)
1825     Объявляет — FVulkanSubresourceAllocator* Allocator = Pages[Index];
1826     Если (GetIsDefragging(Allocator))
1828       Записывает в CurrentDefragTarget значение Allocator
1834 Если (!GVulkanDefragPaused && !CurrentDefragTarget && (GVulkanDefragSizeFactor > 0.f || GVulkanDefragOnce == 1))
1840   Операция — struct FPotentialDefragMove { uint64 Key; FVulkanSubresourceAllocator* Allocator; }
1845   Объявляет — const uint32 FrameNumber = GFrameNumberRenderThread;
1846   Объявляет — TArray<FPotentialDefragMove> PotentialDefrag;
1847   Перебор — for (TArray<FVulkanSubresourceAllocator*>& Pages : ActivePages)
1849     Объявляет — uint32 FreeSpace = 0;
1850     Цикл — for (int32 Index = 0; Index < Pages.Num(); ++Index)
1852       Объявляет — FVulkanSubresourceAllocator* Allocator = Pages[Index];
1853       Если (0 == (Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict))
1856         Объявляет — uint32 MaxSize = Allocator->GetMaxSize();
1857         Объявляет — uint32 UsedSize = Allocator->GetUsedSize();
1858         Обновляет FreeSpace операцией += с MaxSize - UsedSize
1862     Цикл — for (int32 Index = 0; Index < Pages.Num(); ++Index)
1864       Объявляет — FVulkanSubresourceAllocator* Allocator = Pages[Index];
1865       Если (0 == (Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict) && Allocator->CanDefrag())
1867         Объявляет — uint32 MaxSize = Allocator->GetMaxSize();
1868         Объявляет — uint32 UsedSize = Allocator->GetUsedSize();
1869         Объявляет — uint32 Age = FrameNumber - Allocator->LastDefragFrame;
1870         Если ( FreeSpace > UsedSize && UsedSize * GVulkanDefragSizeFactor < FreeSpace - UsedSize && UsedSize < MaxSize * GVulkanDefragSizeFraction && Age > (uint32)GVulkanDefragAgeDelay)
1875           Объявляет — float FillPrc = 1.f - (float(UsedSize) / MaxSize);
1876           Объявляет — uint32 SortLow = uint16(FillPrc * 0xffff);
1877           Объявляет — uint64 SortKey = (uint64(Age) << 32) | SortLow;
1878           Объявляет — FPotentialDefragMove Potential = {SortKey, Allocator};
1879           Вызывает PotentialDefrag.Add(Potential)
1884   Если (PotentialDefrag.Num())
1886     Вызывает PotentialDefrag.Sort([](const FPotentialDefragMove& LHS, const FPotentialDefragMove& RHS) { return LHS.Key < RHS.Key; })
1890     Записывает в CurrentDefragTarget значение PotentialDefrag[0].Allocator
1891     Вызывает SetDefragging(CurrentDefragTarget)
1892     Записывает в DefragCountDown значение 3
1897 Если (CurrentDefragTarget)
1899   Объявляет — uint32 MaxSize = CurrentDefragTarget->GetMaxSize();
1900   Объявляет — uint32 UsedSize = CurrentDefragTarget->GetUsedSize();
1901   Объявляет — uint32 FreeSpace = MaxSize - UsedSize;
1903   Если (GVulkanLogDefrag)
1905     Вызывает VULKAN_LOGMEMORY(TEXT("Defragging heap [%d] Max %6.2fMB Free %6.2fMB   %2d"), CurrentDefragTarget->AllocatorIndex, MaxSize / (1024.f*1024.f), FreeSpace / (1024.f * 1024.f), DefragCountDown)
1907   Если (CurrentDefragTarget->DefragTick(Device, Contexts, this, Count) > 0)
1909     Записывает в DefragCountDown значение 3
1911   Иначе
1913     Если (0 == --DefragCountDown)
1915       Если (GVulkanDefragAutoPause)
1917         Записывает в GVulkanDefragPaused значение 1
1919       Вызывает CurrentDefragTarget->SetIsDefragging(false)
```

<a id="sym-1598830"></a>

## VulkanRHI::FVulkanResourceHeap::DefragTick::__anoncc15b2c00702

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1887 · function

```
VulkanRHI::FVulkanResourceHeap::DefragTick::__anoncc15b2c00702(const FPotentialDefragMove& LHS, const FPotentialDefragMove& RHS)
```

Лямбда AST · строки 1887–1889

```
1886 Захват лямбды — []
1888 Возвращает LHS.Key < RHS.Key
```

<a id="sym-1598831"></a>

## VulkanRHI::FVulkanResourceHeap::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1926 · function

```
void VulkanRHI::FVulkanResourceHeap::DumpMemory(FResourceHeapStats & Stats)
```

AST · строки 1926–1974

```
1928 Объявляет — auto DumpPages = [&](TArray<FVulkanSubresourceAllocator*>& UsedPages, const TCHAR* TypeName, bool bIsImage) { uint64 SubAllocUsedMemory = 0; uint64 SubAllocAllocatedMemory = 0; uint32 NumSuballocations = 0; for (int32 Index = 0; Index < UsedPages.Num(); ++Index) { Stats.Pages++; Stats.TotalMemory += UsedPages[Index]->MaxSize; if(bIsImage) { Stats.UsedImageMemory += UsedPages[Index]->UsedSize; Stats.ImageAllocations += UsedPages[Index]->NumSubAllocations; Stats.ImagePages++; } else { Stats.UsedBufferMemory += UsedPages[Index]->UsedSize; Stats.BufferAllocations += UsedPages[Index]->NumSubAllocations; Stats.BufferPages++; } SubAllocUsedMemory += UsedPages[Index]->UsedSize; SubAllocAllocatedMemory += UsedPages[Index]->MaxSize; NumSuballocations += UsedPages[Index]->NumSubAllocations; VULKAN_LOGMEMORY(TEXT("\t\t%s%d:(%6.2fmb/%6.2fmb) ID %4d %4d suballocs, %4d free chunks,DeviceMemory %p"), TypeName, Index, UsedPages[Index]->UsedSize / (1024.f*1024.f), UsedPages[Index]->MaxSize / (1024.f*1024.f), UsedPages[Index]->GetHandleId(), UsedPages[Index]->NumSubAllocations, UsedPages[Index]->FreeList.Num(), (void*)UsedPages[Index]->MemoryAllocation->GetHandle()); } };
1966 Объявляет — int32 Index = 0;
1968 Перебор — for(TArray<FVulkanSubresourceAllocator*>& Page : ActivePages)
1970   Объявляет — bool bIsImage = Index < PageSizeBuckets.Num() && (PageSizeBuckets[Index].BucketMask & FVulkanPageSizeBucket::BUCKET_MASK_IMAGE) == FVulkanPageSizeBucket::BUCKET_MASK_IMAGE;
1971   Операция — Index++
1972   Вызывает DumpPages(Page, TEXT("ActivePages"), bIsImage)
```

<a id="sym-1598832"></a>

## VulkanRHI::FVulkanResourceHeap::DumpMemory::__anoncc15b2c00802

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1929 · function

```
VulkanRHI::FVulkanResourceHeap::DumpMemory::__anoncc15b2c00802(TArray<FVulkanSubresourceAllocator*>& UsedPages, const TCHAR* TypeName, bool bIsImage)
```

Лямбда AST · строки 1929–1964

```
1928 Захват лямбды — [&]
1930 Объявляет — uint64 SubAllocUsedMemory = 0;
1931 Объявляет — uint64 SubAllocAllocatedMemory = 0;
1932 Объявляет — uint32 NumSuballocations = 0;
1933 Цикл — for (int32 Index = 0; Index < UsedPages.Num(); ++Index)
1935   Операция — Stats.Pages++
1936   Обновляет Stats.TotalMemory операцией += с UsedPages[Index]->MaxSize
1937   Если (bIsImage)
1939     Обновляет Stats.UsedImageMemory операцией += с UsedPages[Index]->UsedSize
1940     Обновляет Stats.ImageAllocations операцией += с UsedPages[Index]->NumSubAllocations
1941     Операция — Stats.ImagePages++
1943   Иначе
1945     Обновляет Stats.UsedBufferMemory операцией += с UsedPages[Index]->UsedSize
1946     Обновляет Stats.BufferAllocations операцией += с UsedPages[Index]->NumSubAllocations
1947     Операция — Stats.BufferPages++
1950   Обновляет SubAllocUsedMemory операцией += с UsedPages[Index]->UsedSize
1951   Обновляет SubAllocAllocatedMemory операцией += с UsedPages[Index]->MaxSize
1952   Обновляет NumSuballocations операцией += с UsedPages[Index]->NumSubAllocations
1954   Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%s%d:(%6.2fmb/%6.2fmb) ID %4d %4d suballocs, %4d free chunks,DeviceMemory %p"), TypeName, Index, UsedPages[Index]->UsedSize / (1024.f*1024.f), UsedPages[Index]->MaxSize / (1024.f*1024.f), UsedPages[Index]->GetHandleId(), UsedPages[Index]->NumSubAllocations, UsedPages[Index]->FreeList.Num(), (void*)UsedPages[Index]->MemoryAllocation->GetHandle())
```

<a id="sym-1598833"></a>

## VulkanRHI::FVulkanResourceHeap::TryRealloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 1977 · function

```
bool VulkanRHI::FVulkanResourceHeap::TryRealloc(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,EType Type,uint32 Size,uint32 Alignment,EVulkanAllocationMetaType MetaType)
```

AST · строки 1977–2010

```
1979 Объявляет — FDeviceMemoryManager& DeviceMemoryManager = Owner->GetDevice().GetDeviceMemoryManager();
1980 Объявляет — FVulkanPageSizeBucket MemoryBucket;
1981 Объявляет — uint32 BucketId = GetPageSizeBucket(MemoryBucket, Type, Size, false);
1984 Объявляет — bool bHasUnifiedMemory = DeviceMemoryManager.HasUnifiedMemory();
1986 Объявляет — TArray<FVulkanSubresourceAllocator*>& UsedPages = ActivePages[BucketId];
1987 Объявляет — EVulkanAllocationType AllocationType = (Type == EType::Image) ? EVulkanAllocationImage : EVulkanAllocationBuffer;
1988 Объявляет — uint8 AllocationFlags = (!bHasUnifiedMemory && MetaTypeCanEvict(MetaType)) ? VulkanAllocationFlagsCanEvict : 0;
1990 Вызывает check(Size <= MemoryBucket.AllocationMax)
1993 Цикл — for (int32 Index = 0; Index < UsedPages.Num(); ++Index)
1995   Объявляет — FVulkanSubresourceAllocator* Page = UsedPages[Index];
1996   Если (!Page->bLocked)
1998     Если (Page->GetSubresourceAllocatorFlags() == AllocationFlags)
2000       Если (Page->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, __FILE__, __LINE__))
2002         Вызывает IncMetaStats(MetaType, OutAllocation.Size)
2003         Возвращает true
2009 Возвращает false
```

<a id="sym-1598834"></a>

## VulkanRHI::FVulkanResourceHeap::AllocateResource

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2013 · function

```
bool VulkanRHI::FVulkanResourceHeap::AllocateResource(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,EType Type,uint32 Size,uint32 Alignment,bool bMapAllocation,bool bForceSeparateAllocation,EVulkanAllocationMetaType MetaType,bool bExternal,const char * File,uint32 Line)
```

AST · строки 2013–2105

```
2015 Вызывает SCOPED_NAMED_EVENT(FResourceHeap_AllocateResource, FColor::Cyan)
2016 Объявляет — FScopeLock ScopeLock(&PagesLock);
2018 Записывает в bForceSeparateAllocation значение bForceSeparateAllocation || GVulkanSingleAllocationPerResource != 0
2020 Объявляет — FDeviceMemoryManager& DeviceMemoryManager = Owner->GetDevice().GetDeviceMemoryManager();
2021 Объявляет — FVulkanPageSizeBucket MemoryBucket;
2022 Объявляет — uint32 BucketId = GetPageSizeBucket(MemoryBucket, Type, Size, bForceSeparateAllocation);
2024 Объявляет — bool bHasUnifiedMemory = DeviceMemoryManager.HasUnifiedMemory();
2025 Объявляет — TArray<FVulkanSubresourceAllocator*>& UsedPages = ActivePages[BucketId];
2026 Объявляет — EVulkanAllocationType AllocationType = (Type == EType::Image) ? EVulkanAllocationImage : EVulkanAllocationBuffer;
2027 Объявляет — uint8 AllocationFlags = (!bHasUnifiedMemory && MetaTypeCanEvict(MetaType)) ? VulkanAllocationFlagsCanEvict : 0;
2028 Если (bMapAllocation)
2030   Обновляет AllocationFlags операцией |= с VulkanAllocationFlagsMapped
2033 Объявляет — uint32 AllocationSize;
2035 Если (!bForceSeparateAllocation)
2037   Если (Size < MemoryBucket.PageSize)
2040     Цикл — for (int32 Index = 0; Index < UsedPages.Num(); ++Index)
2042       Объявляет — FVulkanSubresourceAllocator* Page = UsedPages[Index];
2043       Если (Page->GetSubresourceAllocatorFlags() == AllocationFlags)
2045         Вызывает check(Page->MemoryAllocation->IsMapped() == bMapAllocation)
2046         Если (Page->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, File, Line))
2048           Вызывает IncMetaStats(MetaType, OutAllocation.Size)
2049           Возвращает true
2054   Записывает в AllocationSize значение FMath::Max(Size, MemoryBucket.PageSize)
2056 Иначе
2059   Записывает в AllocationSize значение Size
2062 Объявляет — FDeviceMemoryAllocation* DeviceMemoryAllocation = DeviceMemoryManager.Alloc(true, AllocationSize, MemoryTypeIndex, nullptr, VULKAN_MEMORY_HIGHEST_PRIORITY, bExternal, File, Line);
2063 Если (!DeviceMemoryAllocation && Size != AllocationSize)
2066   Записывает в DeviceMemoryAllocation значение DeviceMemoryManager.Alloc(true, Size, MemoryTypeIndex, nullptr, VULKAN_MEMORY_HIGHEST_PRIORITY, bExternal, File, Line)
2067   Если (!DeviceMemoryAllocation)
2069     Возвращает false
2072 Если (!DeviceMemoryAllocation)
2074   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Out of memory on Vulkan; MemoryTypeIndex=%d, AllocSize=%0.3fMB", MemoryTypeIndex, (float)AllocationSize / 1048576.0f)
2075   Возвращает false
2077 Если (bMapAllocation)
2079   Вызывает DeviceMemoryAllocation->Map(AllocationSize, 0)
2082 Объявляет — uint32 BufferId = 0;
2083 Если (UseVulkanDescriptorCache())
2085   Записывает в BufferId значение ++GVulkanBufferHandleIdCounter
2088 Операция — ++PageIDCounter
2089 Объявляет — FVulkanSubresourceAllocator* Page = new FVulkanSubresourceAllocator(AllocationType, Owner, AllocationFlags, DeviceMemoryAllocation, MemoryTypeIndex, BufferId);
2090 Вызывает Owner->RegisterSubresourceAllocator(Page)
2091 Записывает в Page->BucketId значение BucketId
2092 Вызывает ActivePages[BucketId].Add(Page)
2094 Обновляет UsedMemory операцией += с AllocationSize
2096 Записывает в PeakPageSize значение FMath::Max(PeakPageSize, AllocationSize)
2099 Объявляет — bool bOk = Page->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, File, Line);
2100 Если (bOk)
2102   Вызывает IncMetaStats(MetaType, OutAllocation.Size)
2104 Возвращает bOk
```

<a id="sym-1598835"></a>

## VulkanRHI::FVulkanResourceHeap::AllocateDedicatedImage

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2107 · function

```
bool VulkanRHI::FVulkanResourceHeap::AllocateDedicatedImage(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,VkImage Image,uint32 Size,uint32 Alignment,EVulkanAllocationMetaType MetaType,bool bExternal,const char * File,uint32 Line)
```

AST · строки 2107–2145

```
2109 Ветка препроцессора — #if VULKAN_SUPPORTS_DEDICATED_ALLOCATION
2110   Объявляет — FScopeLock ScopeLock(&PagesLock);
2112   Объявляет — uint32 AllocationSize = Size;
2114   Вызывает check(Image != VK_NULL_HANDLE)
2115   Объявляет — VkMemoryDedicatedAllocateInfoKHR DedicatedAllocInfo;
2116   Вызывает ZeroVulkanStruct(DedicatedAllocInfo, VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO_KHR)
2117   Записывает в DedicatedAllocInfo.image значение Image
2118   Объявляет — FDeviceMemoryAllocation* DeviceMemoryAllocation = Owner->GetDevice().GetDeviceMemoryManager().Alloc(true, AllocationSize, MemoryTypeIndex, &DedicatedAllocInfo, VULKAN_MEMORY_HIGHEST_PRIORITY, bExternal, File, Line);
2119   Если (!DeviceMemoryAllocation)
2121     Возвращает false
2125   Объявляет — uint32 BufferId = 0;
2126   Если (UseVulkanDescriptorCache())
2128     Записывает в BufferId значение ++GVulkanBufferHandleIdCounter
2131   Операция — ++PageIDCounter
2132   Объявляет — FVulkanSubresourceAllocator* NewPage = new FVulkanSubresourceAllocator(EVulkanAllocationImageDedicated, Owner, 0, DeviceMemoryAllocation, MemoryTypeIndex, BufferId);
2133   Вызывает Owner->RegisterSubresourceAllocator(NewPage)
2134   Записывает в NewPage->BucketId значение 0xff
2135   Вызывает UsedDedicatedImagePages.Add(NewPage)
2137   Обновляет UsedMemory операцией += с AllocationSize
2139   Записывает в PeakPageSize значение FMath::Max(PeakPageSize, AllocationSize)
2140   Возвращает NewPage->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, File, Line)
2141   Ветка препроцессора — #else
2142     Вызывает checkNoEntry()
2143     Возвращает false
```

<a id="sym-1598836"></a>

## VulkanRHI::FMemoryManager::FMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2147 · function

```
VulkanRHI::FMemoryManager::FMemoryManager(FVulkanDevice & InDevice)
```

AST · строки 2147–2152

```
2148 Инициализирует — : Device(InDevice) , DeviceMemoryManager(&InDevice.GetDeviceMemoryManager()) , AllBufferAllocationsFreeListHead(-1)
2151 Пустое тело функции.
```

<a id="sym-1598837"></a>

## VulkanRHI::FMemoryManager::~FMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2154 · function

```
VulkanRHI::FMemoryManager::~FMemoryManager()
```

Передаёт управление Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2154–2157

```
2156 Вызывает Deinit()
```

<a id="sym-1598838"></a>

## VulkanRHI::FMemoryManager::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2159 · function

```
void VulkanRHI::FMemoryManager::Init()
```

AST · строки 2159–2256

```
2161 Объявляет — const uint32 TypeBits = (1 << DeviceMemoryManager->GetNumMemoryTypes()) - 1;
2163 Объявляет — const VkPhysicalDeviceMemoryProperties& MemoryProperties = DeviceMemoryManager->GetMemoryProperties();
2165 Вызывает ResourceTypeHeaps.AddZeroed(MemoryProperties.memoryTypeCount)
2169 Объявляет — uint32 TypeIndex = 0;
2170 Вызывает VERIFYVULKANRESULT(DeviceMemoryManager->GetMemoryTypeFromProperties(TypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, &TypeIndex))
2171 Объявляет — uint64 HeapSize = MemoryProperties.memoryHeaps[MemoryProperties.memoryTypes[TypeIndex].heapIndex].size;
2172 Записывает в ResourceTypeHeaps[TypeIndex] значение new FVulkanResourceHeap(this, TypeIndex, STAGING_HEAP_PAGE_SIZE)
2174 Объявляет — auto& PageSizeBuckets = ResourceTypeHeaps[TypeIndex]->PageSizeBuckets;
2175 Объявляет — FVulkanPageSizeBucket Bucket0 = {STAGING_HEAP_PAGE_SIZE, STAGING_HEAP_PAGE_SIZE, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE | FVulkanPageSizeBucket::BUCKET_MASK_BUFFER};
2176 Объявляет — FVulkanPageSizeBucket Bucket1 = { UINT64_MAX, 0, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE | FVulkanPageSizeBucket::BUCKET_MASK_BUFFER};
2177 Вызывает PageSizeBuckets.Add(Bucket0)
2178 Вызывает PageSizeBuckets.Add(Bucket1)
2183 Объявляет — uint32 TypeIndex = 0;
2185 Объявляет — uint32 HostVisCachedIndex = 0;
2186 Объявляет — VkResult HostCachedResult = DeviceMemoryManager->GetMemoryTypeFromProperties(TypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT, &HostVisCachedIndex);
2187 Объявляет — uint32 HostVisIndex = 0;
2188 Объявляет — VkResult HostResult = DeviceMemoryManager->GetMemoryTypeFromProperties(TypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT, &HostVisIndex);
2189 Если (HostCachedResult == VK_SUCCESS)
2191   Записывает в TypeIndex значение HostVisCachedIndex
2193 Иначе
2193   Если (HostResult == VK_SUCCESS)
2195     Записывает в TypeIndex значение HostVisIndex
2197   Иначе
2200     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "No Memory Type found supporting VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT!")
2203 Объявляет — uint64 HeapSize = MemoryProperties.memoryHeaps[MemoryProperties.memoryTypes[TypeIndex].heapIndex].size;
2204 Записывает в ResourceTypeHeaps[TypeIndex] значение new FVulkanResourceHeap(this, TypeIndex, STAGING_HEAP_PAGE_SIZE)
2206 Объявляет — auto& PageSizeBuckets = ResourceTypeHeaps[TypeIndex]->PageSizeBuckets;
2207 Объявляет — FVulkanPageSizeBucket Bucket0 = { STAGING_HEAP_PAGE_SIZE, STAGING_HEAP_PAGE_SIZE, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE | FVulkanPageSizeBucket::BUCKET_MASK_BUFFER };
2208 Объявляет — FVulkanPageSizeBucket Bucket1 = { UINT64_MAX, 0, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE | FVulkanPageSizeBucket::BUCKET_MASK_BUFFER };
2209 Вызывает PageSizeBuckets.Add(Bucket0)
2210 Вызывает PageSizeBuckets.Add(Bucket1)
2216 Объявляет — uint32 Index;
2217 Вызывает check(DeviceMemoryManager->GetMemoryTypeFromProperties(TypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT, &Index) == VK_SUCCESS)
2219 Цикл — for (Index = 0; Index < MemoryProperties.memoryTypeCount; ++Index)
2221   Объявляет — const int32 HeapIndex = MemoryProperties.memoryTypes[Index].heapIndex;
2222   Объявляет — const VkDeviceSize HeapSize = MemoryProperties.memoryHeaps[HeapIndex].size;
2223   Если (!ResourceTypeHeaps[Index] )
2225     Записывает в ResourceTypeHeaps[Index] значение new FVulkanResourceHeap(this, Index)
2226     Записывает в ResourceTypeHeaps[Index]->bIsHostCachedSupported значение VKHasAllFlags(MemoryProperties.memoryTypes[Index].propertyFlags, VK_MEMORY_PROPERTY_HOST_CACHED_BIT)
2227     Записывает в ResourceTypeHeaps[Index]->bIsLazilyAllocatedSupported значение VKHasAllFlags(MemoryProperties.memoryTypes[Index].propertyFlags, VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT)
2228     Объявляет — auto& PageSizeBuckets = ResourceTypeHeaps[Index]->PageSizeBuckets;
2230     Ветка препроцессора — #if PLATFORM_ANDROID
2231       Объявляет — FVulkanPageSizeBucket BucketImage= { UINT64_MAX, (uint32)ANDROID_MAX_HEAP_IMAGE_PAGE_SIZE, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE };
2232       Объявляет — FVulkanPageSizeBucket BucketBuffer = { UINT64_MAX, (uint32)ANDROID_MAX_HEAP_BUFFER_PAGE_SIZE, FVulkanPageSizeBucket::BUCKET_MASK_BUFFER };
2233       Вызывает PageSizeBuckets.Add(BucketImage)
2234       Вызывает PageSizeBuckets.Add(BucketBuffer)
2235       Ветка препроцессора — #else
2236         Объявляет — uint32 SmallAllocationThreshold = 2 << 20;
2237         Объявляет — uint32 LargeAllocationThreshold = UE_VK_MEMORY_MAX_SUB_ALLOCATION;
2238         Объявляет — VkDeviceSize SmallPageSize = 8llu << 20;
2239         Объявляет — VkDeviceSize LargePageSize = FMath::Min<VkDeviceSize>(HeapSize / 8, GPU_ONLY_HEAP_PAGE_SIZE);
2242         Объявляет — FVulkanPageSizeBucket BucketSmallImage = { SmallAllocationThreshold, (uint32)SmallPageSize, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE };
2243         Объявляет — FVulkanPageSizeBucket BucketLargeImage = { LargeAllocationThreshold, (uint32)LargePageSize, FVulkanPageSizeBucket::BUCKET_MASK_IMAGE };
2244         Объявляет — FVulkanPageSizeBucket BucketSmallBuffer = { SmallAllocationThreshold, (uint32)SmallPageSize, FVulkanPageSizeBucket::BUCKET_MASK_BUFFER };
2245         Объявляет — FVulkanPageSizeBucket BucketLargeBuffer = { LargeAllocationThreshold, (uint32)LargePageSize, FVulkanPageSizeBucket::BUCKET_MASK_BUFFER };
2246         Объявляет — FVulkanPageSizeBucket BucketRemainder = { UINT64_MAX, 0, FVulkanPageSizeBucket::BUCKET_MASK_BUFFER|FVulkanPageSizeBucket::BUCKET_MASK_IMAGE };
2247         Вызывает PageSizeBuckets.Add(BucketSmallImage)
2248         Вызывает PageSizeBuckets.Add(BucketLargeImage)
2249         Вызывает PageSizeBuckets.Add(BucketSmallBuffer)
2250         Вызывает PageSizeBuckets.Add(BucketLargeBuffer)
2251         Вызывает PageSizeBuckets.Add(BucketRemainder)
```

<a id="sym-1598839"></a>

## VulkanRHI::FMemoryManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2258 · function

```
void VulkanRHI::FMemoryManager::Deinit()
```

AST · строки 2258–2272

```
2261 Вызывает ProcessPendingUBFreesNoLock(true)
2262 Вызывает check(UBAllocations.PendingFree.Num() == 0)
2264 Вызывает DestroyResourceAllocations()
2266 Цикл — for (int32 Index = 0; Index < ResourceTypeHeaps.Num(); ++Index)
2268   Операция — delete ResourceTypeHeaps[Index]
2269   Записывает в ResourceTypeHeaps[Index] значение nullptr
2271 Вызывает ResourceTypeHeaps.Empty(0)
```

<a id="sym-1598840"></a>

## VulkanRHI::FMemoryManager::DestroyResourceAllocations

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2274 · function

```
void VulkanRHI::FMemoryManager::DestroyResourceAllocations()
```

AST · строки 2274–2306

```
2276 Вызывает ReleaseFreedResources(true)
2278 Перебор — for (auto& UsedAllocations : UsedBufferAllocations)
2280   Цикл — for (int32 Index = UsedAllocations.Num() - 1; Index >= 0; --Index)
2282     Объявляет — FVulkanSubresourceAllocator* BufferAllocation = UsedAllocations[Index];
2283     Если (!BufferAllocation->JoinFreeBlocks())
2285       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Suballocation(s) for Buffer %p were not released.%ls", (void*)BufferAllocation->Buffer, *VULKAN_TRACK_STRING(BufferAllocation->Track))
2288     Вызывает BufferAllocation->Destroy(&Device)
2289     Вызывает Device.GetDeviceMemoryManager().Free(BufferAllocation->MemoryAllocation)
2290     Операция — delete BufferAllocation
2292   Вызывает UsedAllocations.Empty(0)
2295 Перебор — for (auto& FreeAllocations : FreeBufferAllocations)
2297   Цикл — for (int32 Index = 0; Index < FreeAllocations.Num(); ++Index)
2299     Объявляет — FVulkanSubresourceAllocator* BufferAllocation = FreeAllocations[Index];
2300     Вызывает BufferAllocation->Destroy(&Device)
2301     Вызывает Device.GetDeviceMemoryManager().Free(BufferAllocation->MemoryAllocation)
2302     Операция — delete BufferAllocation
2304   Вызывает FreeAllocations.Empty(0)
```

<a id="sym-1598841"></a>

## VulkanRHI::FMemoryManager::ReleaseFreedResources

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2308 · function

```
void VulkanRHI::FMemoryManager::ReleaseFreedResources(bool bImmediately)
```

AST · строки 2308–2338

```
2310 Объявляет — TArray<FVulkanSubresourceAllocator*> BufferAllocationsToRelease;
2312 Объявляет — FScopeLock ScopeLock(&UsedFreeBufferAllocationsLock);
2313 Перебор — for (auto& FreeAllocations : FreeBufferAllocations)
2315   Цикл — for (int32 Index = 0; Index < FreeAllocations.Num(); ++Index)
2317     Объявляет — FVulkanSubresourceAllocator* BufferAllocation = FreeAllocations[Index];
2318     Если (bImmediately || BufferAllocation->FrameFreed + GVulkanNumFramesToWaitForResourceDelete < GFrameNumberRenderThread)
2320       Вызывает BufferAllocationsToRelease.Add(BufferAllocation)
2321       Вызывает FreeAllocations.RemoveAtSwap(Index, EAllowShrinking::No)
2327 Цикл — for (int32 Index = 0; Index < BufferAllocationsToRelease.Num(); ++Index)
2329   Объявляет — FVulkanSubresourceAllocator* BufferAllocation = BufferAllocationsToRelease[Index];
2331   Вызывает BufferAllocation->Destroy(&Device)
2333   Объявляет — FVulkanResourceHeap* Heap = ResourceTypeHeaps[BufferAllocation->MemoryTypeIndex];
2334   Вызывает Heap->ReleasePage(BufferAllocation)
2337 Вызывает DeviceMemoryManager->TrimMemory(bImmediately)
```

<a id="sym-1598842"></a>

## VulkanRHI::FMemoryManager::ReleaseFreedPages

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2340 · function

```
void VulkanRHI::FMemoryManager::ReleaseFreedPages(const FVulkanContextArray & Contexts)
```

AST · строки 2340–2442

```
2342 Объявляет — auto CanDefragHeap = [](FVulkanResourceHeap* Heap) { if (!GVulkanEnableDefrag) { return false; } for(TArray<FVulkanSubresourceAllocator*>& Pages : Heap->ActivePages) { for(FVulkanSubresourceAllocator* Allocator : Pages) { if(0 == (Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict) && Allocator->CanDefrag()) { return true; } } } return false; };
2362 Объявляет — auto CanEvictHeap = [](FVulkanResourceHeap* Heap) { if (!GVulkanEnableDefrag) { return false; } for(TArray<FVulkanSubresourceAllocator*>& Pages : Heap->ActivePages) { for(FVulkanSubresourceAllocator* Allocator : Pages) { if(VulkanAllocationFlagsCanEvict == (Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict)) { return true; } } } return false; };
2382 Вызывает ReleaseFreedResources(false)
2384 Объявляет — const int32 PrimaryHeapIndex = DeviceMemoryManager->PrimaryHeapIndex;
2385 Объявляет — FVulkanResourceHeap* BestEvictHeap = 0;
2386 Объявляет — uint64 BestEvictHeapSize = 0;
2388 Объявляет — FVulkanResourceHeap* BestDefragHeap = 0;
2389 Объявляет — uint64 BestDefragHeapSize = 0;
2392 Перебор — for (FVulkanResourceHeap* Heap : ResourceTypeHeaps)
2394   Если (Heap->HeapIndex == PrimaryHeapIndex)
2396     Объявляет — FScopeLock ScopeLock(&Heap->PagesLock);
2398     Объявляет — uint64 UsedSize = Heap->UsedMemory;
2399     Если (CanDefragHeap(Heap) && BestDefragHeapSize < UsedSize)
2401       Записывает в BestDefragHeap значение Heap
2402       Записывает в BestDefragHeapSize значение UsedSize
2404     Если (CanEvictHeap(Heap) && BestEvictHeapSize < UsedSize)
2406       Записывает в BestEvictHeap значение Heap
2407       Записывает в BestEvictHeapSize значение UsedSize
2413 Если (BestEvictHeap && ((GVulkanEvictOnePage || UpdateEvictThreshold(true)) && PrimaryHeapIndex >= 0))
2415   Записывает в GVulkanEvictOnePage значение 0
2416   Обновляет PendingEvictBytes операцией += с BestEvictHeap->EvictOne(Device, Contexts)
2419 Ветка препроцессора — #if !PLATFORM_ANDROID
2420   Если (BestDefragHeap)
2422     Объявляет — uint32 Count = 1;
2423     Если (GVulkanDefragOnce)
2425       Записывает в Count значение 0x7fffffff
2428     Если (GVulkanDefragOnce)
2430       Вызывает DumpMemory()
2432     Вызывает BestDefragHeap->DefragTick(Device, Contexts, Count)
2434     Если (GVulkanDefragOnce)
2436       Вызывает DumpMemory()
2437       Записывает в GVulkanDefragOnce значение 0
2441 Вызывает DeviceMemoryManager->TrimMemory(false)
```

<a id="sym-1598843"></a>

## VulkanRHI::FMemoryManager::ReleaseFreedPages::__anoncc15b2c00902

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2343 · function

```
VulkanRHI::FMemoryManager::ReleaseFreedPages::__anoncc15b2c00902(FVulkanResourceHeap* Heap)
```

Лямбда AST · строки 2343–2360

```
2342 Захват лямбды — []
2344 Если (!GVulkanEnableDefrag)
2346   Возвращает false
2349 Перебор — for(TArray<FVulkanSubresourceAllocator*>& Pages : Heap->ActivePages)
2351   Перебор — for(FVulkanSubresourceAllocator* Allocator : Pages)
2353     Если (0 == (Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict) && Allocator->CanDefrag())
2355       Возвращает true
2359 Возвращает false
```

<a id="sym-1598844"></a>

## VulkanRHI::FMemoryManager::ReleaseFreedPages::__anoncc15b2c00a02

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2363 · function

```
VulkanRHI::FMemoryManager::ReleaseFreedPages::__anoncc15b2c00a02(FVulkanResourceHeap* Heap)
```

Лямбда AST · строки 2363–2380

```
2362 Захват лямбды — []
2364 Если (!GVulkanEnableDefrag)
2366   Возвращает false
2369 Перебор — for(TArray<FVulkanSubresourceAllocator*>& Pages : Heap->ActivePages)
2371   Перебор — for(FVulkanSubresourceAllocator* Allocator : Pages)
2373     Если (VulkanAllocationFlagsCanEvict == (Allocator->GetSubresourceAllocatorFlags() & VulkanAllocationFlagsCanEvict))
2375       Возвращает true
2379 Возвращает false
```

<a id="sym-1598845"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationPooledBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2444 · function

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationPooledBuffer(FVulkanAllocation & Allocation)
```

AST · строки 2444–2450

```
2446 Вызывает SCOPED_NAMED_EVENT(FResourceHeapManager_FreeVulkanAllocationPooledBuffer, FColor::Cyan)
2447 Вызывает DecMetaStats(Allocation.MetaType, Allocation.Size)
2448 Объявляет — const uint32 Index = Allocation.AllocatorIndex;
2449 Вызывает GetSubresourceAllocator(Index)->Free(Allocation)
```

<a id="sym-1598846"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2451 · function

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationBuffer(FVulkanAllocation & Allocation)
```

AST · строки 2451–2457

```
2453 Вызывает SCOPED_NAMED_EVENT(FResourceHeapManager_FreeVulkanAllocationBuffer, FColor::Cyan)
2454 Вызывает DecMetaStats(Allocation.MetaType, Allocation.Size)
2455 Объявляет — const uint32 Index = Allocation.AllocatorIndex;
2456 Вызывает GetSubresourceAllocator(Index)->Free(Allocation)
```

<a id="sym-1598847"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationImage

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2459 · function

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationImage(FVulkanAllocation & Allocation)
```

AST · строки 2459–2465

```
2461 Вызывает SCOPED_NAMED_EVENT(FResourceHeapManager_FreeVulkanAllocationImage, FColor::Cyan)
2462 Вызывает DecMetaStats(Allocation.MetaType, Allocation.Size)
2463 Объявляет — const uint32 Index = Allocation.AllocatorIndex;
2464 Вызывает GetSubresourceAllocator(Index)->Free(Allocation)
```

<a id="sym-1598848"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationImageDedicated

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2466 · function

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationImageDedicated(FVulkanAllocation & Allocation)
```

AST · строки 2466–2472

```
2468 Вызывает SCOPED_NAMED_EVENT(FResourceHeapManager_FreeVulkanAllocationImageDedicated, FColor::Cyan)
2469 Вызывает DecMetaStats(Allocation.MetaType, Allocation.Size)
2470 Объявляет — const uint32 Index = Allocation.AllocatorIndex;
2471 Вызывает GetSubresourceAllocator(Index)->Free(Allocation)
```

<a id="sym-1598849"></a>

## VulkanRHI::FVulkanSubresourceAllocator::SetFreePending

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2474 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::SetFreePending(FVulkanAllocation & Allocation)
```

AST · строки 2474–2483

```
2476 Вызывает check(Allocation.GetType() == Type)
2477 Вызывает check(Allocation.AllocatorIndex == GetAllocatorIndex())
2479 Объявляет — FScopeLock ScopeLock(&SubresourceAllocatorCS);
2480 Объявляет — FVulkanAllocationInternal& Data = InternalData[Allocation.AllocationIndex];
2481 Записывает в Data.State значение FVulkanAllocationInternal::EFREEPENDING
```

<a id="sym-1598850"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2487 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::Free(FVulkanAllocation & Allocation)
```

AST · строки 2487–2538

```
2489 Вызывает check(Allocation.Type == Type)
2490 Вызывает check(Allocation.AllocatorIndex == GetAllocatorIndex())
2491 Объявляет — bool bTryFree = false;
2493 Объявляет — FScopeLock ScopeLock(&SubresourceAllocatorCS);
2494 Операция — FreeCalls++
2495 Объявляет — uint32 AllocationOffset;
2496 Объявляет — uint32 AllocationSize;
2498 Объявляет — FVulkanAllocationInternal& Data = InternalData[Allocation.AllocationIndex];
2499 Объявляет — bool bWasDiscarded = Data.State == FVulkanAllocationInternal::EFREEDISCARDED;
2500 Вызывает check(Data.State == FVulkanAllocationInternal::EALLOCATED || Data.State == FVulkanAllocationInternal::EFREEPENDING || Data.State == FVulkanAllocationInternal::EFREEDISCARDED)
2501 Записывает в AllocationOffset значение Data.AllocationOffset
2502 Записывает в AllocationSize значение Data.AllocationSize
2503 Если (!bWasDiscarded)
2505   Обновляет MemoryUsed[Allocation.MetaType] операцией -= с AllocationSize
2506   Вызывает LLM_TRACK_VULKAN_HIGH_LEVEL_FREE(Data)
2507   Вызывает LLM_TRACK_VULKAN_SPARE_MEMORY_GPU((int64)Allocation.Size)
2508   Вызывает VULKAN_FREE_TRACK_INFO(Data.Track)
2510 Записывает в Data.State значение FVulkanAllocationInternal::EFREED
2511 Вызывает FreeInternalData(Allocation.AllocationIndex)
2512 Записывает в Allocation.AllocationIndex значение -1
2513 Если (bWasDiscarded)
2516   Завершает вызов без значения
2519 Объявляет — FRange NewFree;
2520 Записывает в NewFree.Offset значение AllocationOffset
2521 Записывает в NewFree.Size значение AllocationSize
2522 Вызывает check(NewFree.Offset <= GetMaxSize())
2523 Вызывает check(NewFree.Offset + NewFree.Size <= GetMaxSize())
2524 Вызывает FRange::Add(FreeList, NewFree)
2525 Обновляет UsedSize операцией -= с AllocationSize
2526 Операция — NumSubAllocations--
2527 Вызывает check(UsedSize >= 0)
2528 Если (JoinFreeBlocks())
2530   Записывает в bTryFree значение true
2534 Если (bTryFree)
2536   Вызывает Owner->ReleaseSubresourceAllocator(this)
```

<a id="sym-1598851"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2540 · function

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocation(FVulkanAllocation & Allocation,EVulkanFreeFlags FreeFlags)
```

AST · строки 2540–2571

```
2543 Если (FreeFlags & EVulkanFreeFlag_DontDefer)
2545   Выбор ветви — switch (Allocation.Type)
2547     Ветка EVulkanAllocationEmpty
2548       Выходит из ближайшего цикла или switch — break;
2549     Ветка EVulkanAllocationPooledBuffer
2550       Вызывает FreeVulkanAllocationPooledBuffer(Allocation)
2551       Выходит из ближайшего цикла или switch — break;
2552     Ветка EVulkanAllocationBuffer
2553       Вызывает FreeVulkanAllocationBuffer(Allocation)
2554       Выходит из ближайшего цикла или switch — break;
2555     Ветка EVulkanAllocationImage
2556       Вызывает FreeVulkanAllocationImage(Allocation)
2557       Выходит из ближайшего цикла или switch — break;
2558     Ветка EVulkanAllocationImageDedicated
2559       Вызывает FreeVulkanAllocationImageDedicated(Allocation)
2560       Выходит из ближайшего цикла или switch — break;
2562   Вызывает FMemory::Memzero(&Allocation, sizeof(Allocation))
2563   Записывает в Allocation.Type значение EVulkanAllocationEmpty
2565 Иначе
2567   Вызывает GetSubresourceAllocator(Allocation.AllocatorIndex)->SetFreePending(Allocation)
2568   Вызывает Device.GetDeferredDeletionQueue().EnqueueResourceAllocation(Allocation)
2570 Вызывает check(!Allocation.HasAllocation())
```

<a id="sym-1598852"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Destroy

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2574 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::Destroy(FVulkanDevice * Device)
```

AST · строки 2574–2582

```
2577 Если (Buffer != VK_NULL_HANDLE)
2579   Вызывает VulkanRHI::vkDestroyBuffer(Device->GetHandle(), Buffer, VULKAN_CPU_ALLOCATOR)
2580   Записывает в Buffer значение VK_NULL_HANDLE
```

<a id="sym-1598853"></a>

## VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2584 · function

```
VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator(EVulkanAllocationType InType,FMemoryManager * InOwner,uint8 InSubresourceAllocatorFlags,FDeviceMemoryAllocation * InDeviceMemoryAllocation,uint32 InMemoryTypeIndex,VkMemoryPropertyFlags InMemoryPropertyFlags,uint32 InAlignment,VkBuffer InBuffer,uint32 InBufferSize,uint32 InBufferId,VkBufferUsageFlags InBufferUsageFlags,int32 InPoolSizeIndex)
```

AST · строки 2584–2621

```
2587 Инициализирует — : Type(InType) , Owner(InOwner) , MemoryTypeIndex(InMemoryTypeIndex) , MemoryPropertyFlags(InMemoryPropertyFlags) , MemoryAllocation(InDeviceMemoryAllocation) , MaxSize(InBufferSize) , Alignment(InAlignment) , FrameFreed(0) , UsedSize(0) , BufferUsageFlags(InBufferUsageFlags) , Buffer(InBuffer) , BufferId(InBufferId) , PoolSizeIndex(InPoolSizeIndex) , AllocatorIndex(0xffffffff) , SubresourceAllocatorFlags(InSubresourceAllocatorFlags)
2604 Вызывает FMemory::Memzero(MemoryUsed)
2606 Если (InDeviceMemoryAllocation->IsMapped())
2608   Обновляет SubresourceAllocatorFlags операцией |= с VulkanAllocationFlagsMapped
2610 Иначе
2612   Обновляет SubresourceAllocatorFlags операцией &= с ~VulkanAllocationFlagsMapped
2615 Объявляет — FRange FullRange;
2616 Записывает в FullRange.Offset значение 0
2617 Записывает в FullRange.Size значение MaxSize
2618 Вызывает FreeList.Add(FullRange)
2620 Вызывает VULKAN_FILL_TRACK_INFO(Track, __FILE__, __LINE__)
```

<a id="sym-1598854"></a>

## VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2623 · function

```
VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator(EVulkanAllocationType InType,FMemoryManager * InOwner,uint8 InSubresourceAllocatorFlags,FDeviceMemoryAllocation * InDeviceMemoryAllocation,uint32 InMemoryTypeIndex,uint32 BufferId)
```

AST · строки 2623–2659

```
2625 Инициализирует — : Type(InType) , Owner(InOwner) , MemoryTypeIndex(InMemoryTypeIndex) , MemoryPropertyFlags(0) , MemoryAllocation(InDeviceMemoryAllocation) , Alignment(0) , FrameFreed(0) , UsedSize(0) , BufferUsageFlags(0) , Buffer(VK_NULL_HANDLE) , BufferId(BufferId) , PoolSizeIndex(0x7fffffff) , AllocatorIndex(0xffffffff) , SubresourceAllocatorFlags(InSubresourceAllocatorFlags)
2641 Вызывает FMemory::Memzero(MemoryUsed)
2642 Записывает в MaxSize значение InDeviceMemoryAllocation->GetSize()
2644 Если (InDeviceMemoryAllocation->IsMapped())
2646   Обновляет SubresourceAllocatorFlags операцией |= с VulkanAllocationFlagsMapped
2648 Иначе
2650   Обновляет SubresourceAllocatorFlags операцией &= с ~VulkanAllocationFlagsMapped
2653 Объявляет — FRange FullRange;
2654 Записывает в FullRange.Offset значение 0
2655 Записывает в FullRange.Size значение MaxSize
2656 Вызывает FreeList.Add(FullRange)
2658 Вызывает VULKAN_FILL_TRACK_INFO(Track, __FILE__, __LINE__)
```

<a id="sym-1598855"></a>

## VulkanRHI::FVulkanSubresourceAllocator::~FVulkanSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2661 · function

```
VulkanRHI::FVulkanSubresourceAllocator::~FVulkanSubresourceAllocator()
```

AST · строки 2661–2677

```
2663 Если (!JoinFreeBlocks())
2665   Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanSubresourceAllocator %p has unfreed %ls resources %ls", (void*)this, VulkanAllocationTypeToString(Type), *VULKAN_TRACK_STRING(Track))
2666   Объявляет — uint32 LeakCount = 0;
2667   Перебор — for (FVulkanAllocationInternal& Data : InternalData)
2669     Если (Data.State == FVulkanAllocationInternal::EALLOCATED)
2671       Вызывает UE_LOGF(LogVulkanRHI, Warning, " ** LEAK %03d [%08x-%08x] %u  %ls \n%ls", LeakCount++, Data.AllocationOffset, Data.AllocationSize, Data.Size, VulkanAllocationMetaTypeToString(Data.MetaType), *VULKAN_TRACK_STRING(Data.Track))
2675 Вызывает check(0 == MemoryAllocation)
2676 Вызывает VULKAN_FREE_TRACK_INFO(Track)
```

<a id="sym-1598856"></a>

## VulkanRHI::CalculateBufferAlignmentFromVKUsageFlags

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2679 · function

```
uint32 VulkanRHI::CalculateBufferAlignmentFromVKUsageFlags(FVulkanDevice & InDevice,const VkBufferUsageFlags BufferUsageFlags)
```

AST · строки 2679–2715

```
2681 Объявляет — const VkPhysicalDeviceLimits& Limits = InDevice.GetLimits();
2683 Объявляет — const bool bIsTexelBuffer = VKHasAnyFlags(BufferUsageFlags, (VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT | VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT));
2684 Объявляет — const bool bIsStorageBuffer = VKHasAnyFlags(BufferUsageFlags, VK_BUFFER_USAGE_STORAGE_BUFFER_BIT);
2685 Объявляет — const bool bIsVertexOrIndexBuffer = VKHasAnyFlags(BufferUsageFlags, (VK_BUFFER_USAGE_VERTEX_BUFFER_BIT | VK_BUFFER_USAGE_INDEX_BUFFER_BIT));
2686 Объявляет — const bool bIsAccelerationStructureBuffer = VKHasAnyFlags(BufferUsageFlags, VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR);
2687 Объявляет — const bool bIsUniformBuffer = VKHasAnyFlags(BufferUsageFlags, VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT);
2690 Объявляет — uint32 Alignment = 16u;
2692 Если (bIsTexelBuffer || bIsStorageBuffer)
2694   Записывает в Alignment значение FMath::Max(Alignment, (uint32)Limits.minTexelBufferOffsetAlignment)
2695   Записывает в Alignment значение FMath::Max(Alignment, (uint32)Limits.minStorageBufferOffsetAlignment)
2697 Иначе
2697   Если (bIsVertexOrIndexBuffer)
2701   Иначе
2701     Если (bIsAccelerationStructureBuffer)
2703       Записывает в Alignment значение FMath::Max(Alignment, GRHIRayTracingAccelerationStructureAlignment)
2705     Иначе
2705       Если (bIsUniformBuffer)
2707         Записывает в Alignment значение FMath::Max(Alignment, (uint32)Limits.minUniformBufferOffsetAlignment)
2709       Иначе
2711         Вызывает checkf(false, TEXT("Unknown buffer alignment for VkBufferUsageFlags combination: 0x%x (%s)"), BufferUsageFlags, VK_FLAGS_TO_STRING(VkBufferUsageFlags, BufferUsageFlags))
2714 Возвращает Alignment
```

<a id="sym-1598857"></a>

## VulkanRHI::FMemoryManager::CalculateBufferAlignment

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2717 · function

```
uint32 VulkanRHI::FMemoryManager::CalculateBufferAlignment(FVulkanDevice & InDevice,EBufferUsageFlags InUEUsage,bool bZeroSize)
```

AST · строки 2717–2729

```
2719 Объявляет — const VkBufferUsageFlags VulkanBufferUsage = FVulkanBuffer::UEToVKBufferUsageFlags(InDevice, InUEUsage, bZeroSize);
2721 Объявляет — uint32 Alignment = CalculateBufferAlignmentFromVKUsageFlags(InDevice, VulkanBufferUsage);
2723 Если (EnumHasAllFlags(InUEUsage, BUF_RayTracingScratch))
2725   Записывает в Alignment значение GRHIRayTracingScratchBufferAlignment
2728 Возвращает Alignment
```

<a id="sym-1598858"></a>

## VulkanRHI::FMemoryManager::CalculateBufferPriority

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2731 · function

```
float VulkanRHI::FMemoryManager::CalculateBufferPriority(const VkBufferUsageFlags BufferUsageFlags)
```

AST · строки 2731–2764

```
2733 Объявляет — float Priority = VULKAN_MEMORY_MEDIUM_PRIORITY;
2735 Если (VKHasAnyFlags(BufferUsageFlags, (VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT | VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT)))
2737   Записывает в Priority значение VULKAN_MEMORY_HIGHEST_PRIORITY
2739 Иначе
2739   Если (VKHasAnyFlags(BufferUsageFlags, (VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT | VK_BUFFER_USAGE_STORAGE_BUFFER_BIT)))
2741     Записывает в Priority значение VULKAN_MEMORY_MEDIUM_PRIORITY
2743   Иначе
2743     Если (VKHasAnyFlags(BufferUsageFlags, (VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR | VK_BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR | VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR)))
2748       Записывает в Priority значение VULKAN_MEMORY_MEDIUM_PRIORITY
2750     Иначе
2750       Если (VKHasAnyFlags(BufferUsageFlags, (VK_BUFFER_USAGE_VERTEX_BUFFER_BIT | VK_BUFFER_USAGE_INDEX_BUFFER_BIT)))
2752         Записывает в Priority значение VULKAN_MEMORY_LOW_PRIORITY
2754       Иначе
2754         Если (VKHasAnyFlags(BufferUsageFlags, VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT))
2756           Записывает в Priority значение VULKAN_MEMORY_HIGHER_PRIORITY
2758         Иначе
2760           Вызывает checkf(false, TEXT("Unknown priority for VkBufferUsageFlags combination: 0x%x (%s)"), BufferUsageFlags, VK_FLAGS_TO_STRING(VkBufferUsageFlags, BufferUsageFlags))
2763 Возвращает Priority
```

<a id="sym-1598859"></a>

## VulkanRHI::GetMemoryPropertyFlags

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2766 · function

```
VkMemoryPropertyFlags VulkanRHI::GetMemoryPropertyFlags(EVulkanAllocationFlags AllocFlags,bool bHasUnifiedMemory)
```

AST · строки 2766–2805

```
2768 Объявляет — VkMemoryPropertyFlags MemFlags = 0;
2770 Вызывает checkf(!(EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::PreferBAR) && !EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::HostVisible)), TEXT("PreferBAR should always be used with HostVisible."))
2772 Если (EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::HostCached))
2774   Записывает в MemFlags значение VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT
2776 Иначе
2776   Если (EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::HostVisible))
2778     Записывает в MemFlags значение VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
2780     Если (EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::PreferBAR))
2782       Обновляет MemFlags операцией |= с VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
2785   Иначе
2787     Записывает в MemFlags значение VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
2789     Если (EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::Protected))
2791       Обновляет MemFlags операцией |= с VK_MEMORY_PROPERTY_PROTECTED_BIT
2793     Иначе
2793       Если (bHasUnifiedMemory)
2795         Обновляет MemFlags операцией |= с (VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)
2799 Если (EnumHasAnyFlags(AllocFlags, EVulkanAllocationFlags::Memoryless))
2801   Записывает в MemFlags значение VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT
2804 Возвращает MemFlags
```

<a id="sym-1598860"></a>

## VulkanRHI::FMemoryManager::AllocateBufferPooled

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2807 · function

```
bool VulkanRHI::FMemoryManager::AllocateBufferPooled(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,uint32 Size,uint32 MinAlignment,VkBufferUsageFlags BufferUsageFlags,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,const char * File,uint32 Line)
```

AST · строки 2807–2921

```
2809 Вызывает SCOPED_NAMED_EVENT(FResourceHeapManager_AllocateBufferPooled, FColor::Cyan)
2810 Вызывает check(OutAllocation.Type == EVulkanAllocationEmpty)
2812 Объявляет — uint32 Alignment = FMath::Max(MinAlignment, CalculateBufferAlignmentFromVKUsageFlags(Device, BufferUsageFlags));
2813 Объявляет — const float Priority = CalculateBufferPriority(BufferUsageFlags);
2815 Объявляет — const int32 PoolSize = (int32)GetPoolTypeForAlloc(Size, Alignment);
2816 Если (PoolSize != (int32)EPoolSizes::SizesCount)
2818   Записывает в Size значение PoolSizes[PoolSize]
2821 Объявляет — const bool bHasUnifiedMemory = DeviceMemoryManager->HasUnifiedMemory();
2823 Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
2824   Объявляет — const bool bCanEvict = MetaTypeCanEvict(MetaType);
2825   Если (!bHasUnifiedMemory && bCanEvict && (MemoryPropertyFlags == VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT) && UpdateEvictThreshold(false))
2827     Записывает в MemoryPropertyFlags значение DeviceMemoryManager->GetEvictedMemoryProperties()
2831 Объявляет — FScopeLock ScopeLock(&UsedFreeBufferAllocationsLock);
2833 Цикл — for (int32 Index = 0; Index < UsedBufferAllocations[PoolSize].Num(); ++Index)
2835   Объявляет — FVulkanSubresourceAllocator* SubresourceAllocator = UsedBufferAllocations[PoolSize][Index];
2836   Если ((SubresourceAllocator->BufferUsageFlags & BufferUsageFlags) == BufferUsageFlags && (SubresourceAllocator->MemoryPropertyFlags & MemoryPropertyFlags) == MemoryPropertyFlags)
2840     Если (SubresourceAllocator->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, File, Line))
2842       Вызывает IncMetaStats(MetaType, OutAllocation.Size)
2843       Возвращает true
2848 Цикл — for (int32 Index = 0; Index < FreeBufferAllocations[PoolSize].Num(); ++Index)
2850   Объявляет — FVulkanSubresourceAllocator* SubresourceAllocator = FreeBufferAllocations[PoolSize][Index];
2851   Если ((SubresourceAllocator->BufferUsageFlags & BufferUsageFlags) == BufferUsageFlags && (SubresourceAllocator->MemoryPropertyFlags & MemoryPropertyFlags) == MemoryPropertyFlags)
2854     Если (SubresourceAllocator->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, File, Line))
2856       Вызывает IncMetaStats(MetaType, OutAllocation.Size)
2857       Вызывает FreeBufferAllocations[PoolSize].RemoveAtSwap(Index, EAllowShrinking::No)
2858       Вызывает UsedBufferAllocations[PoolSize].Add(SubresourceAllocator)
2859       Возвращает true
2865 Объявляет — const uint32 BufferSize = FMath::Max(Size, BufferSizes[PoolSize]);
2866 Объявляет — VkBuffer Buffer = Device.CreateBuffer(BufferSize, BufferUsageFlags);
2868 Объявляет — VkMemoryRequirements MemReqs;
2869 Вызывает VulkanRHI::vkGetBufferMemoryRequirements(Device.GetHandle(), Buffer, &MemReqs)
2870 Записывает в Alignment значение FMath::Max((uint32)MemReqs.alignment, Alignment)
2871 Вызывает ensure(MemReqs.size >= BufferSize)
2873 Объявляет — uint32 MemoryTypeIndex;
2874 Вызывает VERIFYVULKANRESULT(Device.GetDeviceMemoryManager().GetMemoryTypeFromProperties(MemReqs.memoryTypeBits, MemoryPropertyFlags, &MemoryTypeIndex))
2876 Объявляет — FDeviceMemoryAllocation* DeviceMemoryAllocation = DeviceMemoryManager->Alloc(true, MemReqs.size, MemoryTypeIndex, nullptr, Priority, false, File, Line);
2877 Если (!DeviceMemoryAllocation)
2879   Обновляет MemoryPropertyFlags операцией &= с (~VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
2880   Объявляет — const uint32 ForbiddenMemoryTypeIndex = MemoryTypeIndex;
2881   Если (GVulkanMemoryMemoryFallbackToHost && VK_SUCCESS == Device.GetDeviceMemoryManager().GetMemoryTypeFromPropertiesExcluding(MemReqs.memoryTypeBits, MemoryPropertyFlags, ForbiddenMemoryTypeIndex, &MemoryTypeIndex))
2883     Записывает в DeviceMemoryAllocation значение DeviceMemoryManager->Alloc(false, MemReqs.size, MemoryTypeIndex, nullptr, Priority, false, File, Line)
2886 Если (!DeviceMemoryAllocation)
2888   Вызывает HandleOOM(false)
2889   Вызывает checkNoEntry()
2891 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkBindBufferMemory(Device.GetHandle(), Buffer, DeviceMemoryAllocation->GetHandle(), 0))
2892 Объявляет — uint8 AllocationFlags = 0;
2893 Если (!bHasUnifiedMemory && MetaTypeCanEvict(MetaType))
2895   Обновляет AllocationFlags операцией |= с VulkanAllocationFlagsCanEvict
2897 Если (DeviceMemoryAllocation->CanBeMapped())
2899   Вызывает DeviceMemoryAllocation->Map(BufferSize, 0)
2902 Объявляет — uint32 BufferId = 0;
2903 Если (UseVulkanDescriptorCache())
2905   Записывает в BufferId значение ++GVulkanBufferHandleIdCounter
2907 Объявляет — FVulkanSubresourceAllocator* SubresourceAllocator = new FVulkanSubresourceAllocator(EVulkanAllocationPooledBuffer, this, AllocationFlags, DeviceMemoryAllocation, MemoryTypeIndex, MemoryPropertyFlags, MemReqs.alignment, Buffer, BufferSize, BufferId, BufferUsageFlags, PoolSize);
2910 Вызывает RegisterSubresourceAllocator(SubresourceAllocator)
2911 Вызывает UsedBufferAllocations[PoolSize].Add(SubresourceAllocator)
2913 Если (SubresourceAllocator->TryAllocate2(OutAllocation, AllocationOwner, Size, Alignment, MetaType, File, Line))
2915   Вызывает IncMetaStats(MetaType, OutAllocation.Size)
2916   Возвращает true
2918 Вызывает HandleOOM(false)
2919 Вызывает checkNoEntry()
2920 Возвращает false
```

<a id="sym-1598861"></a>

## VulkanRHI::FMemoryManager::RegisterSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2923 · function

```
void VulkanRHI::FMemoryManager::RegisterSubresourceAllocator(FVulkanSubresourceAllocator * SubresourceAllocator)
```

AST · строки 2923–2940

```
2925 Вызывает check(SubresourceAllocator->AllocatorIndex == 0xffffffff)
2926 Объявляет — FRWScopeLock ScopedLock(AllBufferAllocationsLock, SLT_Write);
2927 Если (AllBufferAllocationsFreeListHead != (PTRINT)-1)
2929   Объявляет — const uint32 Index = AllBufferAllocationsFreeListHead;
2930   Записывает в AllBufferAllocationsFreeListHead значение (PTRINT)AllBufferAllocations[Index]
2931   Записывает в SubresourceAllocator->AllocatorIndex значение Index
2932   Записывает в AllBufferAllocations[Index] значение SubresourceAllocator
2934 Иначе
2936   Записывает в SubresourceAllocator->AllocatorIndex значение AllBufferAllocations.Num()
2937   Вызывает AllBufferAllocations.Add(SubresourceAllocator)
```

<a id="sym-1598862"></a>

## VulkanRHI::FMemoryManager::UnregisterSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2942 · function

```
void VulkanRHI::FMemoryManager::UnregisterSubresourceAllocator(FVulkanSubresourceAllocator * SubresourceAllocator)
```

AST · строки 2942–2953

```
2944 Если (SubresourceAllocator->bIsEvicting)
2946   Обновляет PendingEvictBytes операцией -= с SubresourceAllocator->GetMemoryAllocation()->GetSize()
2948 Объявляет — FRWScopeLock ScopedLock(AllBufferAllocationsLock, SLT_Write);
2949 Объявляет — const uint32 Index = SubresourceAllocator->AllocatorIndex;
2950 Вызывает check(Index != 0xffffffff)
2951 Записывает в AllBufferAllocations[Index] значение (FVulkanSubresourceAllocator*)AllBufferAllocationsFreeListHead
2952 Записывает в AllBufferAllocationsFreeListHead значение Index
```

<a id="sym-1598863"></a>

## VulkanRHI::FMemoryManager::ReleaseSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2955 · function

```
bool VulkanRHI::FMemoryManager::ReleaseSubresourceAllocator(FVulkanSubresourceAllocator * SubresourceAllocator)
```

AST · строки 2955–2978

```
2958 Объявляет — FScopeLock ScopeLockBufferAllocations(&UsedFreeBufferAllocationsLock);
2959 Объявляет — FScopeLock ScopeLockPages(&ResourceTypeHeaps[SubresourceAllocator->MemoryTypeIndex]->PagesLock);
2961 Если (SubresourceAllocator->JoinFreeBlocks())
2963   Если (SubresourceAllocator->Type == EVulkanAllocationPooledBuffer)
2965     Вызывает UsedBufferAllocations[SubresourceAllocator->PoolSizeIndex].RemoveSingleSwap(SubresourceAllocator, EAllowShrinking::No)
2966     Записывает в SubresourceAllocator->FrameFreed значение GFrameNumberRenderThread
2967     Вызывает FreeBufferAllocations[SubresourceAllocator->PoolSizeIndex].Add(SubresourceAllocator)
2969   Иначе
2971     Объявляет — FVulkanResourceHeap* Heap = ResourceTypeHeaps[SubresourceAllocator->MemoryTypeIndex];
2972     Вызывает Heap->FreePage(SubresourceAllocator)
2975   Возвращает true
2977 Возвращает false
```

<a id="sym-1598864"></a>

## VulkanRHI::FMemoryManager::UpdateEvictThreshold

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 2980 · function

```
bool VulkanRHI::FMemoryManager::UpdateEvictThreshold(bool bLog)
```

AST · строки 2980–2999

```
2982 Объявляет — uint64 PrimaryAllocated, PrimaryLimit;
2983 Вызывает DeviceMemoryManager->GetPrimaryHeapStatus(PrimaryAllocated, PrimaryLimit)
2984 Объявляет — double AllocatedPercentage = 100.0 * (PrimaryAllocated - PendingEvictBytes) / PrimaryLimit;
2986 Объявляет — double EvictionLimit = GVulkanEvictionLimitPercentage;
2987 Объявляет — double EvictionLimitLowered = EvictionLimit * (GVulkanEvictionLimitPercentageReenableLimit / 100.f);
2988 Если (bIsEvicting)
2990   Записывает в EvictionLimit значение EvictionLimitLowered
2992 Если (bLog && GVulkanLogEvictStatus)
2994   Вызывает VULKAN_LOGMEMORY(TEXT("EVICT STATUS %6.2f%%/%6.2f%% :: A:%8.3fMB / E:%8.3fMB / T:%8.3fMB\n"), AllocatedPercentage, EvictionLimit, PrimaryAllocated / (1024.f*1024.f), PendingEvictBytes/ (1024.f*1024.f), PrimaryLimit / (1024.f*1024.f))
2997 Записывает в bIsEvicting значение AllocatedPercentage > EvictionLimit
2998 Возвращает bIsEvicting
```

<a id="sym-1598865"></a>

## VulkanRHI::FMemoryManager::AllocateImageMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3001 · function

```
bool VulkanRHI::FMemoryManager::AllocateImageMemory(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,const VkMemoryRequirements & MemoryReqs,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,bool bExternal,const char * File,uint32 Line)
```

AST · строки 3001–3051

```
3003 Объявляет — const bool bHasUnifiedMemory = DeviceMemoryManager->HasUnifiedMemory();
3004 Объявляет — const bool bCanEvict = MetaTypeCanEvict(MetaType);
3005 Если (!bHasUnifiedMemory && bCanEvict && MemoryPropertyFlags == VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT && UpdateEvictThreshold(false))
3007   Записывает в MemoryPropertyFlags значение DeviceMemoryManager->GetEvictedMemoryProperties()
3009 Объявляет — bool bMapped = VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT);
3010 Объявляет — uint32 TypeIndex = 0;
3012 Если (DeviceMemoryManager->GetMemoryTypeFromProperties(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, &TypeIndex) != VK_SUCCESS)
3014   Если (VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT))
3017     Записывает в MemoryPropertyFlags значение MemoryPropertyFlags & ~VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT
3018     Вызывает VERIFYVULKANRESULT(DeviceMemoryManager->GetMemoryTypeFromProperties(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, &TypeIndex))
3020   Иначе
3022     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Cannot find memory type for MemSize %d, MemPropTypeBits %u, MemPropertyFlags %u, %ls(%d)", (uint32)MemoryReqs.size, (uint32)MemoryReqs.memoryTypeBits, (uint32)MemoryPropertyFlags, ANSI_TO_TCHAR(File), Line)
3025 Если (!ResourceTypeHeaps[TypeIndex])
3027   Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Missing memory type index %d, MemSize %d, MemPropTypeBits %u, MemPropertyFlags %u, %ls(%d)", TypeIndex, (uint32)MemoryReqs.size, (uint32)MemoryReqs.memoryTypeBits, (uint32)MemoryPropertyFlags, ANSI_TO_TCHAR(File), Line)
3030 Вызывает check(MemoryReqs.size <= (uint64)MAX_uint32)
3032 Объявляет — const bool bForceSeparateAllocation = bExternal || VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT);
3033 Если (!ResourceTypeHeaps[TypeIndex]->AllocateResource(OutAllocation, AllocationOwner, EType::Image, MemoryReqs.size, MemoryReqs.alignment, bMapped, bForceSeparateAllocation, MetaType, bExternal, File, Line))
3035   Если (GVulkanMemoryMemoryFallbackToHost)
3037     Обновляет MemoryPropertyFlags операцией &= с (~VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
3040   Вызывает VERIFYVULKANRESULT(DeviceMemoryManager->GetMemoryTypeFromPropertiesExcluding(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, TypeIndex, &TypeIndex))
3041   Записывает в bMapped значение VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)
3042   Если (!ResourceTypeHeaps[TypeIndex]->AllocateResource(OutAllocation, AllocationOwner, EType::Image, MemoryReqs.size, MemoryReqs.alignment, bMapped, bForceSeparateAllocation, MetaType, bExternal, File, Line))
3044     Вызывает DumpMemory()
3045     Записывает в FPlatformMemory::bIsOOM значение true
3046     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Out Of Memory, trying to allocate %lld bytes\n", MemoryReqs.size)
3047     Возвращает false
3050 Возвращает true
```

<a id="sym-1598866"></a>

## VulkanRHI::FMemoryManager::AllocateBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3053 · function

```
bool VulkanRHI::FMemoryManager::AllocateBufferMemory(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,const VkMemoryRequirements & MemoryReqs,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,bool bExternal,bool bForceSeparateAllocation,const char * File,uint32 Line)
```

AST · строки 3053–3119

```
3055 Вызывает SCOPED_NAMED_EVENT(FResourceHeapManager_AllocateBufferMemory, FColor::Cyan)
3056 Объявляет — uint32 TypeIndex = 0;
3057 Объявляет — VkResult Result = DeviceMemoryManager->GetMemoryTypeFromProperties(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, &TypeIndex);
3058 Объявляет — const bool bPreferBAR = VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT | VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
3059 Объявляет — bool bMapped = VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT);
3060 Если ((Result != VK_SUCCESS) || !ResourceTypeHeaps[TypeIndex])
3062   Если (VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_HOST_CACHED_BIT))
3065     Записывает в MemoryPropertyFlags значение MemoryPropertyFlags & ~VK_MEMORY_PROPERTY_HOST_CACHED_BIT
3068   Если (VKHasAllFlags(MemoryPropertyFlags, VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT))
3071     Записывает в MemoryPropertyFlags значение MemoryPropertyFlags & ~VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT
3074   Если (bPreferBAR)
3077     Записывает в MemoryPropertyFlags значение MemoryPropertyFlags & ~VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
3081   Объявляет — uint32 OriginalTypeIndex = TypeIndex;
3082   Если (DeviceMemoryManager->GetMemoryTypeFromPropertiesExcluding(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, (Result == VK_SUCCESS) ? TypeIndex : (uint32)-1, &TypeIndex) != VK_SUCCESS)
3084     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Unable to find alternate type for index %d, MemSize %d, MemPropTypeBits %u, MemPropertyFlags %u, %ls(%d)", OriginalTypeIndex, (uint32)MemoryReqs.size, (uint32)MemoryReqs.memoryTypeBits, (uint32)MemoryPropertyFlags, ANSI_TO_TCHAR(File), Line)
3087   Если (!ResourceTypeHeaps[TypeIndex])
3089     Вызывает DumpMemory()
3090     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Missing memory type index %d (originally requested %d), MemSize %d, MemPropTypeBits %u, MemPropertyFlags %u, %ls(%d)", TypeIndex, OriginalTypeIndex, (uint32)MemoryReqs.size, (uint32)MemoryReqs.memoryTypeBits, (uint32)MemoryPropertyFlags, ANSI_TO_TCHAR(File), Line)
3094 Вызывает check(MemoryReqs.size <= (uint64)MAX_uint32)
3096 Если (!ResourceTypeHeaps[TypeIndex]->AllocateResource(OutAllocation, AllocationOwner, EType::Buffer, MemoryReqs.size, MemoryReqs.alignment, bMapped, bForceSeparateAllocation, MetaType, bExternal, File, Line))
3099   Если (bPreferBAR)
3102     Записывает в MemoryPropertyFlags значение MemoryPropertyFlags & ~VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
3104   Вызывает VERIFYVULKANRESULT(DeviceMemoryManager->GetMemoryTypeFromPropertiesExcluding(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, TypeIndex, &TypeIndex))
3105   Записывает в bMapped значение (MemoryPropertyFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) == VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
3106   Если (!ResourceTypeHeaps[TypeIndex])
3108     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Missing memory type index %d, MemSize %d, MemPropTypeBits %u, MemPropertyFlags %u, %ls(%d)", TypeIndex, (uint32)MemoryReqs.size, (uint32)MemoryReqs.memoryTypeBits, (uint32)MemoryPropertyFlags, ANSI_TO_TCHAR(File), Line)
3110   Если (!ResourceTypeHeaps[TypeIndex]->AllocateResource(OutAllocation, AllocationOwner, EType::Buffer, MemoryReqs.size, MemoryReqs.alignment, bMapped, bForceSeparateAllocation, MetaType, bExternal, File, Line))
3112     Вызывает DumpMemory()
3113     Записывает в FPlatformMemory::bIsOOM значение true
3114     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Out Of Memory, trying to allocate %lld bytes\n", MemoryReqs.size)
3115     Возвращает false
3118 Возвращает true
```

<a id="sym-1598867"></a>

## VulkanRHI::FMemoryManager::AllocateBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3121 · function

```
bool VulkanRHI::FMemoryManager::AllocateBufferMemory(FVulkanAllocation & OutAllocation,VkBuffer InBuffer,EVulkanAllocationFlags InAllocFlags,const TCHAR * InDebugName,uint32 InForceMinAlignment)
```

AST · строки 3121–3180

```
3123 Вызывает SCOPED_NAMED_EVENT(FMemoryManager_AllocateBufferMemory, FColor::Cyan)
3125 Объявляет — VkBufferMemoryRequirementsInfo2 BufferMemoryRequirementsInfo;
3126 Вызывает ZeroVulkanStruct(BufferMemoryRequirementsInfo, VK_STRUCTURE_TYPE_BUFFER_MEMORY_REQUIREMENTS_INFO_2)
3127 Записывает в BufferMemoryRequirementsInfo.buffer значение InBuffer
3129 Объявляет — VkMemoryDedicatedRequirements DedicatedRequirements;
3130 Вызывает ZeroVulkanStruct(DedicatedRequirements, VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS)
3132 Объявляет — VkMemoryRequirements2 MemoryRequirements;
3133 Вызывает ZeroVulkanStruct(MemoryRequirements, VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2)
3134 Записывает в MemoryRequirements.pNext значение &DedicatedRequirements
3136 Вызывает VulkanRHI::vkGetBufferMemoryRequirements2(Device.GetHandle(), &BufferMemoryRequirementsInfo, &MemoryRequirements)
3139 Записывает в MemoryRequirements.memoryRequirements.alignment значение FMath::Max(MemoryRequirements.memoryRequirements.alignment, (VkDeviceSize)InForceMinAlignment)
3141 Если (DedicatedRequirements.requiresDedicatedAllocation || DedicatedRequirements.prefersDedicatedAllocation)
3143   Обновляет InAllocFlags операцией |= с EVulkanAllocationFlags::Dedicated
3147 Объявляет — const VkMemoryPropertyFlags MemoryPropertyFlags = GetMemoryPropertyFlags(InAllocFlags, DeviceMemoryManager->HasUnifiedMemory());
3148 Объявляет — const bool bExternal = EnumHasAllFlags(InAllocFlags, EVulkanAllocationFlags::External);
3149 Объявляет — const bool bForceSeparateAllocation = EnumHasAllFlags(InAllocFlags, EVulkanAllocationFlags::Dedicated);
3150 Вызывает AllocateBufferMemory(OutAllocation, nullptr, MemoryRequirements.memoryRequirements, MemoryPropertyFlags, EVulkanAllocationMetaBufferOther, bExternal, bForceSeparateAllocation, __FILE__, __LINE__)
3152 Если (OutAllocation.IsValid())
3154   Если (EnumHasAllFlags(InAllocFlags, EVulkanAllocationFlags::AutoBind))
3156     Объявляет — VkBindBufferMemoryInfo BindBufferMemoryInfo;
3157     Вызывает ZeroVulkanStruct(BindBufferMemoryInfo, VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_INFO)
3158     Записывает в BindBufferMemoryInfo.buffer значение InBuffer
3159     Записывает в BindBufferMemoryInfo.memory значение OutAllocation.GetDeviceMemoryHandle(&Device)
3160     Записывает в BindBufferMemoryInfo.memoryOffset значение OutAllocation.Offset
3162     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkBindBufferMemory2(Device.GetHandle(), 1, &BindBufferMemoryInfo))
3165   Если (InDebugName)
3167     Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_BUFFER, InBuffer, TEXT("%s"), InDebugName)
3170 Иначе
3172   Если (!EnumHasAllFlags(InAllocFlags, EVulkanAllocationFlags::NoError))
3174     Объявляет — const bool IsHostMemory = EnumHasAnyFlags(InAllocFlags, EVulkanAllocationFlags::HostVisible | EVulkanAllocationFlags::HostCached);
3175     Вызывает HandleOOM(false, IsHostMemory ? VK_ERROR_OUT_OF_HOST_MEMORY : VK_ERROR_OUT_OF_DEVICE_MEMORY, MemoryRequirements.memoryRequirements.size)
3179 Возвращает OutAllocation.IsValid()
```

<a id="sym-1598868"></a>

## VulkanRHI::FMemoryManager::AllocateDedicatedImageMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3182 · function

```
bool VulkanRHI::FMemoryManager::AllocateDedicatedImageMemory(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,VkImage Image,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,bool bExternal,bool bForceDedicatedAllocation,const char * File,uint32 Line)
```

AST · строки 3182–3231

```
3184 Вызывает SCOPED_NAMED_EVENT(FVulkanMemoryManager_AllocateDedicatedImageMemory, FColor::Cyan)
3185 Объявляет — VkImageMemoryRequirementsInfo2KHR ImageMemoryReqs2;
3186 Вызывает ZeroVulkanStruct(ImageMemoryReqs2, VK_STRUCTURE_TYPE_IMAGE_MEMORY_REQUIREMENTS_INFO_2_KHR)
3187 Записывает в ImageMemoryReqs2.image значение Image
3189 Объявляет — VkMemoryDedicatedRequirementsKHR DedMemoryReqs;
3190 Вызывает ZeroVulkanStruct(DedMemoryReqs, VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS_KHR)
3192 Объявляет — VkMemoryRequirements2 MemoryReqs2;
3193 Вызывает ZeroVulkanStruct(MemoryReqs2, VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2_KHR)
3194 Записывает в MemoryReqs2.pNext значение &DedMemoryReqs
3196 Вызывает VulkanRHI::vkGetImageMemoryRequirements2(Device.GetHandle(), &ImageMemoryReqs2, &MemoryReqs2)
3197 Объявляет — const VkMemoryRequirements& MemoryReqs = MemoryReqs2.memoryRequirements;
3199 Объявляет — const bool bUseDedicated = bForceDedicatedAllocation || (DedMemoryReqs.prefersDedicatedAllocation != VK_FALSE || DedMemoryReqs.requiresDedicatedAllocation != VK_FALSE);
3200 Если (bUseDedicated)
3202   Объявляет — uint32 TypeIndex = 0;
3203   Вызывает VERIFYVULKANRESULT(DeviceMemoryManager->GetMemoryTypeFromProperties(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, &TypeIndex))
3204   Вызывает ensure((MemoryPropertyFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) != VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)
3205   Вызывает check(MemoryReqs.size <= (uint64)MAX_uint32)
3206   Если (!ResourceTypeHeaps[TypeIndex])
3208     Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Missing memory type index %d, MemSize %d, MemPropTypeBits %u, MemPropertyFlags %u, %ls(%d)", TypeIndex, (uint32)MemoryReqs.size, (uint32)MemoryReqs.memoryTypeBits, (uint32)MemoryPropertyFlags, ANSI_TO_TCHAR(File), Line)
3210   Если (!ResourceTypeHeaps[TypeIndex]->AllocateDedicatedImage(OutAllocation, AllocationOwner, Image, MemoryReqs.size, MemoryReqs.alignment, MetaType, bExternal, File, Line))
3212     Если (GVulkanMemoryMemoryFallbackToHost)
3214       Обновляет MemoryPropertyFlags операцией &= с (~VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
3216     Если (VK_SUCCESS == DeviceMemoryManager->GetMemoryTypeFromPropertiesExcluding(MemoryReqs.memoryTypeBits, MemoryPropertyFlags, TypeIndex, &TypeIndex))
3218       Если (ResourceTypeHeaps[TypeIndex]->AllocateDedicatedImage(OutAllocation, AllocationOwner, Image, MemoryReqs.size, MemoryReqs.alignment, MetaType, bExternal, File, Line))
3220         Возвращает true
3223     Возвращает false
3225   Возвращает true
3227 Иначе
3229   Возвращает AllocateImageMemory(OutAllocation, AllocationOwner, MemoryReqs, MemoryPropertyFlags, MetaType, bExternal, File, Line)
```

<a id="sym-1598869"></a>

## VulkanRHI::FMemoryManager::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3234 · function

```
void VulkanRHI::FMemoryManager::DumpMemory(bool bFullDump)
```

AST · строки 3234–3713

```
3236 Объявляет — FScopeLock ScopeLock(&UsedFreeBufferAllocationsLock);
3237 Вызывает Device.GetDeviceMemoryManager().DumpMemory()
3238 Вызывает VULKAN_LOGMEMORY(TEXT("/******************************************* FMemoryManager ********************************************\\"))
3239 Вызывает VULKAN_LOGMEMORY(TEXT("HEAP DUMP"))
3241 Объявляет — const VkPhysicalDeviceMemoryProperties& MemoryProperties = DeviceMemoryManager->GetMemoryProperties();
3243 Объявляет — TArray<FResourceHeapStats> HeapSummary;
3244 Вызывает HeapSummary.SetNum(MemoryProperties.memoryHeapCount)
3245 Цикл — for(uint32 HeapIndex = 0; HeapIndex < MemoryProperties.memoryHeapCount; ++HeapIndex)
3247   Записывает в HeapSummary[HeapIndex].MemoryFlags значение 0
3248   Цикл — for (uint32 TypeIndex = 0; TypeIndex < MemoryProperties.memoryTypeCount; ++TypeIndex)
3250     Если (MemoryProperties.memoryTypes[TypeIndex].heapIndex == HeapIndex)
3252       Обновляет HeapSummary[HeapIndex].MemoryFlags операцией |= с MemoryProperties.memoryTypes[TypeIndex].propertyFlags
3257 Объявляет — TArray<FResourceHeapStats> OverallSummary;
3258 Объявляет — const uint32 NumSmallAllocators = UE_ARRAY_COUNT(UsedBufferAllocations);
3259 Объявляет — const uint32 NumResourceHeaps = ResourceTypeHeaps.Num();
3261 Вызывает OverallSummary.SetNum(NumResourceHeaps + NumSmallAllocators * 2 + 1)
3262 Объявляет — const uint32 SmallAllocatorsBegin = NumResourceHeaps;
3263 Объявляет — const uint32 SmallAllocatorsEnd = NumResourceHeaps + NumSmallAllocators * 2;
3264 Объявляет — const uint32 DedicatedAllocatorSummary = SmallAllocatorsEnd;
3267 Цикл — for (int32 TypeIndex = 0; TypeIndex < ResourceTypeHeaps.Num(); ++TypeIndex)
3269   Если (ResourceTypeHeaps[TypeIndex])
3271     Объявляет — const uint32 MemoryTypeIndex = ResourceTypeHeaps[TypeIndex]->MemoryTypeIndex;
3272     Вызывает VULKAN_LOGMEMORY(TEXT("ResourceHeap %d, Memory Type Index %d"), TypeIndex, MemoryTypeIndex)
3273     Записывает в OverallSummary[TypeIndex].MemoryFlags значение MemoryProperties.memoryTypes[MemoryTypeIndex].propertyFlags
3274     Вызывает ResourceTypeHeaps[TypeIndex]->DumpMemory(OverallSummary[TypeIndex])
3275     Объявляет — const uint32 HeapIndex = MemoryProperties.memoryTypes[MemoryTypeIndex].heapIndex;
3276     Обновляет HeapSummary[HeapIndex] операцией += с OverallSummary[TypeIndex]
3278   Иначе
3280     Вызывает VULKAN_LOGMEMORY(TEXT("ResourceHeap %d, NOT USED"), TypeIndex)
3284 Вызывает VULKAN_LOGMEMORY(TEXT("BUFFER DUMP"))
3285 Объявляет — uint64 UsedBinnedTotal = 0;
3286 Объявляет — uint64 AllocBinnedTotal = 0;
3287 Объявляет — uint64 UsedLargeTotal = 0;
3288 Объявляет — uint64 AllocLargeTotal = 0;
3289 Цикл — for (int32 PoolSizeIndex = 0; PoolSizeIndex < UE_ARRAY_COUNT(UsedBufferAllocations); PoolSizeIndex++)
3291   Объявляет — FResourceHeapStats& StatsLocal = OverallSummary[NumResourceHeaps + PoolSizeIndex];
3292   Объявляет — FResourceHeapStats& StatsHost = OverallSummary[NumResourceHeaps + NumSmallAllocators + PoolSizeIndex];
3293   Объявляет — TArray<FVulkanSubresourceAllocator*>& UsedAllocations = UsedBufferAllocations[PoolSizeIndex];
3294   Объявляет — TArray<FVulkanSubresourceAllocator*>& FreeAllocations = FreeBufferAllocations[PoolSizeIndex];
3295   Если (PoolSizeIndex == (int32)EPoolSizes::SizesCount)
3297     Вызывает VULKAN_LOGMEMORY(TEXT("Buffer of large size Allocations: %d Used / %d Free"), UsedAllocations.Num(), FreeAllocations.Num())
3299   Иначе
3301     Вызывает VULKAN_LOGMEMORY(TEXT("Buffer of %d size Allocations: %d Used / %d Free"), PoolSizes[PoolSizeIndex], UsedAllocations.Num(), FreeAllocations.Num())
3305   Цикл — for (int32 Index = 0; Index < FreeAllocations.Num(); ++Index)
3307     Объявляет — FVulkanSubresourceAllocator* BA = FreeAllocations[Index];
3308     Если (VKHasAnyFlags(BA->MemoryPropertyFlags, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT))
3310       Обновляет StatsLocal.Pages операцией += с 1
3311       Обновляет StatsLocal.BufferPages операцией += с 1
3312       Обновляет StatsLocal.TotalMemory операцией += с BA->MaxSize
3313       Обновляет StatsLocal.MemoryFlags операцией |= с BA->MemoryPropertyFlags
3315     Иначе
3317       Обновляет StatsHost.Pages операцией += с 1
3318       Обновляет StatsHost.BufferPages операцией += с 1
3319       Обновляет StatsHost.TotalMemory операцией += с BA->MaxSize
3320       Обновляет StatsHost.MemoryFlags операцией |= с BA->MemoryPropertyFlags
3323     Объявляет — const uint32 HeapIndex = MemoryProperties.memoryTypes[BA->MemoryTypeIndex].heapIndex;
3324     Объявляет — FResourceHeapStats& HeapStats = HeapSummary[HeapIndex];
3325     Обновляет HeapStats.Pages операцией += с 1
3326     Обновляет HeapStats.BufferPages операцией += с 1
3327     Обновляет HeapStats.TotalMemory операцией += с BA->MaxSize
3330   Если (UsedAllocations.Num() > 0)
3332     Объявляет — uint64 _UsedBinnedTotal = 0;
3333     Объявляет — uint64 _AllocBinnedTotal = 0;
3334     Объявляет — uint64 _UsedLargeTotal = 0;
3335     Объявляет — uint64 _AllocLargeTotal = 0;
3337     Вызывает VULKAN_LOGMEMORY(TEXT("Index  BufferHandle       DeviceMemoryHandle MemFlags BufferFlags #Suballocs #FreeChunks UsedSize/MaxSize"))
3338     Цикл — for (int32 Index = 0; Index < UsedAllocations.Num(); ++Index)
3340       Объявляет — FVulkanSubresourceAllocator* BA = UsedAllocations[Index];
3341       Вызывает VULKAN_LOGMEMORY(TEXT("%6d 0x%016llx 0x%016llx 0x%06x 0x%08x %6d   %6d        %llu/%u"), Index, (void*)BA->Buffer, (void*)BA->MemoryAllocation->GetHandle(), BA->MemoryPropertyFlags, BA->BufferUsageFlags, BA->NumSubAllocations, BA->FreeList.Num(), BA->UsedSize, BA->MaxSize)
3343       Если (PoolSizeIndex == (int32)EPoolSizes::SizesCount)
3345         Обновляет _UsedLargeTotal операцией += с BA->UsedSize
3346         Обновляет _AllocLargeTotal операцией += с BA->MaxSize
3347         Обновляет UsedLargeTotal операцией += с BA->UsedSize
3348         Обновляет AllocLargeTotal операцией += с BA->MaxSize
3350       Иначе
3352         Обновляет _UsedBinnedTotal операцией += с BA->UsedSize
3353         Обновляет _AllocBinnedTotal операцией += с BA->MaxSize
3354         Обновляет UsedBinnedTotal операцией += с BA->UsedSize
3355         Обновляет AllocBinnedTotal операцией += с BA->MaxSize
3358       Если (VKHasAnyFlags(BA->MemoryPropertyFlags, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT))
3360         Обновляет StatsLocal.Pages операцией += с 1
3361         Обновляет StatsLocal.BufferPages операцией += с 1
3362         Обновляет StatsLocal.UsedBufferMemory операцией += с BA->UsedSize
3363         Обновляет StatsLocal.TotalMemory операцией += с BA->MaxSize
3364         Обновляет StatsLocal.BufferAllocations операцией += с BA->NumSubAllocations
3365         Обновляет StatsLocal.MemoryFlags операцией |= с BA->MemoryPropertyFlags
3367       Иначе
3369         Обновляет StatsHost.Pages операцией += с 1
3370         Обновляет StatsHost.BufferPages операцией += с 1
3371         Обновляет StatsHost.UsedBufferMemory операцией += с BA->UsedSize
3372         Обновляет StatsHost.TotalMemory операцией += с BA->MaxSize
3373         Обновляет StatsHost.BufferAllocations операцией += с BA->NumSubAllocations
3374         Обновляет StatsHost.MemoryFlags операцией |= с BA->MemoryPropertyFlags
3376       Объявляет — const uint32 HeapIndex = MemoryProperties.memoryTypes[BA->MemoryTypeIndex].heapIndex;
3377       Объявляет — FResourceHeapStats& HeapStats = HeapSummary[HeapIndex];
3378       Обновляет HeapStats.Pages операцией += с 1
3379       Обновляет HeapStats.BufferPages операцией += с 1
3380       Обновляет HeapStats.UsedBufferMemory операцией += с BA->UsedSize
3381       Обновляет HeapStats.TotalMemory операцией += с BA->MaxSize
3382       Обновляет HeapStats.BufferAllocations операцией += с BA->NumSubAllocations
3385     Если (PoolSizeIndex == (int32)EPoolSizes::SizesCount)
3387       Вызывает VULKAN_LOGMEMORY(TEXT(" Large Alloc Used/Max %llu/%llu %6.2f%%"), _UsedLargeTotal, _AllocLargeTotal, 100.0f * (float)_UsedLargeTotal / (float)_AllocLargeTotal)
3389     Иначе
3391       Вызывает VULKAN_LOGMEMORY(TEXT(" Binned [%d] Alloc Used/Max %llu/%llu %6.2f%%"), PoolSizes[PoolSizeIndex], _UsedBinnedTotal, _AllocBinnedTotal, 100.0f * (float)_UsedBinnedTotal / (float)_AllocBinnedTotal)
3396 Вызывает VULKAN_LOGMEMORY(TEXT("::Totals::"))
3397 Вызывает VULKAN_LOGMEMORY(TEXT("Large Alloc Used/Max %llu/%llu %.2f%%"), UsedLargeTotal, AllocLargeTotal, AllocLargeTotal > 0 ? 100.0f * (float)UsedLargeTotal / (float)AllocLargeTotal : 0.0f)
3398 Вызывает VULKAN_LOGMEMORY(TEXT("Binned Alloc Used/Max %llu/%llu %.2f%%"), UsedBinnedTotal, AllocBinnedTotal, AllocBinnedTotal > 0 ? 100.0f * (float)UsedBinnedTotal / (float)AllocBinnedTotal : 0.0f)
3400 Объявляет — FResourceHeapStats& DedicatedStats = OverallSummary[DedicatedAllocatorSummary];
3402 Цикл — for (int32 TypeIndex = 0; TypeIndex < ResourceTypeHeaps.Num(); ++TypeIndex)
3404   Объявляет — FVulkanResourceHeap* ResourceHeap = ResourceTypeHeaps[TypeIndex];
3405   Если (ResourceHeap)
3407     Объявляет — FResourceHeapStats AccumulatedStats;
3408     Перебор — for (FVulkanSubresourceAllocator* Allocator : ResourceHeap->UsedDedicatedImagePages)
3410       Операция — AccumulatedStats.Pages++
3411       Обновляет AccumulatedStats.TotalMemory операцией += с Allocator->MaxSize
3412       Обновляет AccumulatedStats.UsedImageMemory операцией += с Allocator->UsedSize
3413       Обновляет AccumulatedStats.ImageAllocations операцией += с Allocator->NumSubAllocations
3416     Объявляет — const uint32 MemoryTypeIndex = ResourceTypeHeaps[TypeIndex]->MemoryTypeIndex;
3417     Объявляет — const uint32 HeapIndex = MemoryProperties.memoryTypes[MemoryTypeIndex].heapIndex;
3418     Обновляет HeapSummary[HeapIndex] операцией += с AccumulatedStats
3420     Обновляет DedicatedStats операцией += с AccumulatedStats
3426 Объявляет — auto WriteLogLine = [](const FString& Name, FResourceHeapStats& Stat) { const uint64 FreeMemory = Stat.TotalMemory - FMath::Min<uint64>(Stat.TotalMemory, Stat.UsedBufferMemory + Stat.UsedImageMemory); FString HostString = (Stat.MemoryFlags != 0) ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, Stat.MemoryFlags) : TEXT(""); VULKAN_LOGMEMORY(TEXT("\t\t%-33s  |%8.2fmb / %8.2fmb / %11.2fmb / %11.2fmb | %10lld %10lld | %6lld %6lld %6lld | %05x | %s"), *Name, Stat.UsedBufferMemory / (1024.f * 1024.f), Stat.UsedImageMemory / (1024.f * 1024.f), FreeMemory / (1024.f * 1024.f), Stat.TotalMemory / (1024.f * 1024.f), Stat.BufferAllocations, Stat.ImageAllocations, Stat.Pages, Stat.BufferPages, Stat.ImagePages, Stat.MemoryFlags, *HostString); };
3447 Объявляет — FResourceHeapStats Staging;
3448 Объявляет — TArray<FResourceHeapStats> DeviceHeaps;
3449 Вызывает Device.GetStagingManager().GetMemoryDump(Staging)
3450 Вызывает Device.GetDeviceMemoryManager().GetMemoryDump(DeviceHeaps)
3452 Вызывает VULKAN_LOGMEMORY(TEXT("SUMMARY"))
3453 Вызывает VULKAN_LOGMEMORY(TEXT("\t\tDevice Heaps                       |    Memory       Reserved      FreeMem       TotalMem   |  Allocs     -         |  Allocs              | Flags | Type   "))
3454 Операция — #define VULKAN_LOGMEMORY_PAD TEXT("\t\t---------------------------------------------------------------------------------------------------------------------------------------------------------")
3455 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3456 Цикл — for (int32 Index = 0; Index < DeviceHeaps.Num(); ++Index)
3458   Объявляет — FResourceHeapStats& Stat = DeviceHeaps[Index];
3459   Вызывает WriteLogLine(FString::Printf(TEXT("Device Heap %d"), Index), Stat)
3461 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3462 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3463 Вызывает VULKAN_LOGMEMORY(TEXT("\t\tAllocators                         |    BufMem       ImgMem        FreeMem       TotalMem   |  BufAllocs  ImgAllocs |  Pages BufPgs ImgPgs | Flags | Type   "))
3464 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3467 Объявляет — FResourceHeapStats Total;
3468 Объявляет — FResourceHeapStats TotalHost;
3469 Объявляет — FResourceHeapStats TotalLocal;
3470 Цикл — for (int32 Index = 0; Index < OverallSummary.Num(); ++Index)
3472   Объявляет — FResourceHeapStats& Stat = OverallSummary[Index];
3473   Обновляет Total операцией += с Stat
3474   Если (VKHasAnyFlags(Stat.MemoryFlags, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT))
3476     Обновляет TotalLocal операцией += с Stat
3477     Обновляет TotalLocal.MemoryFlags операцией |= с Stat.MemoryFlags
3479   Иначе
3481     Обновляет TotalHost операцией += с Stat
3482     Обновляет TotalHost.MemoryFlags операцией |= с Stat.MemoryFlags
3484   Если (Index == DedicatedAllocatorSummary)
3486     Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3487     Вызывает WriteLogLine(TEXT("Dedicated Pages"), Stat)
3489   Иначе
3489     Если (Index >= (int32)SmallAllocatorsBegin && Index < (int32)SmallAllocatorsEnd)
3491       Объявляет — int PoolSizeIndex = (Index - NumResourceHeaps) % NumSmallAllocators;
3492       Объявляет — uint32 PoolSize = PoolSizeIndex >= (int32)EPoolSizes::SizesCount ? -1 : PoolSizes[PoolSizeIndex];
3493       Если (0 == PoolSizeIndex)
3495         Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3497       Вызывает WriteLogLine(FString::Printf(TEXT("Pool %d"), PoolSize), Stat)
3499     Иначе
3501       Вызывает WriteLogLine(FString::Printf(TEXT("ResourceHeap %d"), Index), Stat)
3504 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3505 Вызывает WriteLogLine(TEXT("TotalHost"), TotalHost)
3506 Вызывает WriteLogLine(TEXT("TotalLocal"), TotalLocal)
3507 Вызывает WriteLogLine(TEXT("Total"), Total)
3508 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3509 Цикл — for (int32 HeapIndex = 0; HeapIndex < HeapSummary.Num(); ++HeapIndex)
3511   Объявляет — FResourceHeapStats& Stat = HeapSummary[HeapIndex];
3513   Записывает в Stat.TotalMemory значение MemoryProperties.memoryHeaps[HeapIndex].size
3514   Вызывает WriteLogLine(FString::Printf(TEXT("Allocated Device Heap %d"), HeapIndex), Stat)
3516 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3517 Вызывает VULKAN_LOGMEMORY(TEXT("\t\tSubsystems                         |    BufMem       ImgMem        FreeMem       TotalMem   |  BufAllocs  ImgAllocs |  Pages BufPgs ImgPgs | Flags | Type   "))
3518 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3519 Вызывает WriteLogLine(TEXT("Staging"), Staging)
3520 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD)
3522 Операция — #define VULKAN_LOGMEMORY_PAD2 TEXT("\t\t------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------")
3524 Вызывает VULKAN_LOGMEMORY(TEXT("\n\nSubAllocator Dump\n\n"))
3525 Объявляет — auto WriteLogLineSubAllocator = [](const FString& Name, const FString& MemoryString, FVulkanSubresourceAllocator& Allocator) { TArrayView<uint32> MemoryUsed = Allocator.GetMemoryUsed(); uint32 NumAllocations = Allocator.GetNumSubAllocations(); uint32 TotalMemory = Allocator.GetMaxSize(); uint32 TotalUsed = 0; uint32 FreeCount = Allocator.FreeList.Num(); uint32 LargestFree = 0; for(FRange& R : Allocator.FreeList) { LargestFree = FMath::Max(LargestFree, R.Size); } for(uint32 Used : MemoryUsed) { TotalUsed += Used; } uint64 Free= TotalMemory - TotalUsed; uint8 AllocatorFlags = Allocator.GetSubresourceAllocatorFlags(); VULKAN_LOGMEMORY(TEXT("\t\t%-45s  | %4d %8d | %3d%% / %8.2fmb / %8.2fmb / %8.2fmb / %8.2fmb | %8.2fmb / %8.2fmb / %8.2fmb / %8.2fmb | %8.2fmb / %8.2fmb | %8.2fmb / %8.2fmb / %8.2fmb | %d %d | %s"), *Name, FreeCount, NumAllocations, int(100 * (TotalMemory-Free) / TotalMemory), TotalUsed / (1024.f * 1024.f), Free / (1024.f * 1024.f), TotalMemory / (1024.f * 1024.f), LargestFree / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaUnknown] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaUniformBuffer] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaMultiBuffer] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaFrameTempBuffer] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaImageRenderTarget] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaImageOther] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaBufferUAV] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaBufferStaging] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaBufferOther] / (1024.f * 1024.f), AllocatorFlags & VulkanAllocationFlagsMapped ? 1 : 0, AllocatorFlags & VulkanAllocationFlagsCanEvict ? 1 : 0, *MemoryString ); };
3566 Объявляет — auto DumpAllocatorRange = [&](FString Name, TArray<FVulkanSubresourceAllocator*>& Allocators) { uint32 Index = 0; for (FVulkanSubresourceAllocator* Allocator : Allocators) { VkMemoryPropertyFlags Flags = Allocator->MemoryPropertyFlags; if(!Flags) { Flags = MemoryProperties.memoryTypes[Allocator->MemoryTypeIndex].propertyFlags; } FString MemoryString = (Flags != 0) ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, Flags) : TEXT(""); FString NameId = FString::Printf(TEXT("%s [%4d]"), *Name, Allocator->AllocatorIndex); WriteLogLineSubAllocator(NameId, MemoryString, *Allocator); } };
3581 Объявляет — auto DumpAllocatorRangeContents = [&](FString Name, TArray<FVulkanSubresourceAllocator*>& Allocators) { uint32 Index = 0; for (FVulkanSubresourceAllocator* Allocator : Allocators) { VkMemoryPropertyFlags Flags = Allocator->MemoryPropertyFlags; if (!Flags) { Flags = MemoryProperties.memoryTypes[Allocator->MemoryTypeIndex].propertyFlags; } FString MemoryString = (Flags != 0) ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, Flags) : TEXT(""); VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2); VULKAN_LOGMEMORY(TEXT("\t\t%-45s  | %4s %8s | %4s / %10s / %10s / %10s / %10s | %10s / %10s / %10s / %10s | %10s / %10s | %10s / %10s / %10s | Mapped/Evictable |"), TEXT(""), TEXT("Free"), TEXT("Count"), TEXT("Fill"), TEXT("Used"), TEXT("Free"), TEXT("Total"), TEXT("Largest"), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaUnknown), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaUniformBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaMultiBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaFrameTempBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaImageRenderTarget), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaImageOther), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferUAV), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferStaging), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferOther) ); VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2); FString NameId = FString::Printf(TEXT("%s %d"), *Name, Index++); WriteLogLineSubAllocator(NameId, MemoryString, *Allocator); Allocator->DumpFullHeap(); } };
3625 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3626 Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%-45s  | %4s %8s | %4s / %10s / %10s / %10s / %10s | %10s / %10s / %10s / %10s | %10s / %10s | %10s / %10s / %10s |"), TEXT(""), TEXT("Free"), TEXT("Count"), TEXT("Fill"), TEXT("Used"), TEXT("Free"), TEXT("Total"), TEXT("Largest"), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaUnknown), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaUniformBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaMultiBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaFrameTempBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaImageRenderTarget), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaImageOther), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferUAV), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferStaging), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferOther) )
3645 Объявляет — auto PageSuffix = [this](uint32 TypeIndex, uint32 BucketIndex) { auto& PageSizeBuckets = ResourceTypeHeaps[TypeIndex]->PageSizeBuckets; uint32 Mask = 0; if (BucketIndex < (uint32)PageSizeBuckets.Num()) { Mask = PageSizeBuckets[BucketIndex].BucketMask; } switch(Mask) { case FVulkanPageSizeBucket::BUCKET_MASK_IMAGE: return TEXT("I "); case FVulkanPageSizeBucket::BUCKET_MASK_BUFFER: return TEXT("B "); case FVulkanPageSizeBucket::BUCKET_MASK_IMAGE|FVulkanPageSizeBucket::BUCKET_MASK_BUFFER: return TEXT("IB"); default: return TEXT("??"); } };
3663 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3664 Цикл — for (int32 TypeIndex = 0; TypeIndex < ResourceTypeHeaps.Num(); ++TypeIndex)
3666   Если (ResourceTypeHeaps[TypeIndex])
3668     Цикл — for (uint32 SubIndex = 0; SubIndex < FVulkanResourceHeap::MAX_BUCKETS; ++SubIndex)
3670       Объявляет — TArray<FVulkanSubresourceAllocator*>& PageArray = ResourceTypeHeaps[TypeIndex]->ActivePages[SubIndex];
3671       Вызывает DumpAllocatorRange(FString::Printf(TEXT("Page[%s] - ResTypeHeaps[%d] ActivePages[%d]"), PageSuffix(TypeIndex, SubIndex), TypeIndex, SubIndex), PageArray)
3673     Вызывает DumpAllocatorRange(FString::Printf(TEXT("UsedDedicatedImagePages - ResTypeHeaps[%d]"), TypeIndex), ResourceTypeHeaps[TypeIndex]->UsedDedicatedImagePages)
3677 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3678 Цикл — for (int32 PoolSizeIndex = 0; PoolSizeIndex < UE_ARRAY_COUNT(UsedBufferAllocations); PoolSizeIndex++)
3680   Объявляет — FString NameUsed = FString::Printf(TEXT("PoolUsed %d"), PoolSizeIndex);
3681   Объявляет — FString NameFree = FString::Printf(TEXT("PoolFree %d"), PoolSizeIndex);
3682   Объявляет — TArray<FVulkanSubresourceAllocator*>& UsedAllocations = UsedBufferAllocations[PoolSizeIndex];
3683   Объявляет — TArray<FVulkanSubresourceAllocator*>& FreeAllocations = FreeBufferAllocations[PoolSizeIndex];
3684   Вызывает DumpAllocatorRange(NameUsed, UsedAllocations)
3685   Вызывает DumpAllocatorRange(NameFree, FreeAllocations)
3687 Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3689 Если (bFullDump)
3691   Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3692   Цикл — for (int32 TypeIndex = 0; TypeIndex < ResourceTypeHeaps.Num(); ++TypeIndex)
3694     Если (ResourceTypeHeaps[TypeIndex])
3696       Цикл — for (uint32 SubIndex = 0; SubIndex < FVulkanResourceHeap::MAX_BUCKETS; ++SubIndex)
3698         Объявляет — TArray<FVulkanSubresourceAllocator*>& PageArray = ResourceTypeHeaps[TypeIndex]->ActivePages[SubIndex];
3699         Вызывает DumpAllocatorRangeContents(FString::Printf(TEXT("Page[%s] - ResTypeHeaps[%d] ActivePages[%d]"), PageSuffix(TypeIndex, SubIndex), TypeIndex, SubIndex), PageArray)
3701       Вызывает DumpAllocatorRangeContents(FString::Printf(TEXT("UsedDedicatedImagePages - ResTypeHeaps[%d]"), TypeIndex), ResourceTypeHeaps[TypeIndex]->UsedDedicatedImagePages)
3708 Вызывает GLog->Flush()
3711 Операция — #undef VULKAN_LOGMEMORY_PAD
3712 Операция — #undef VULKAN_LOGMEMORY_PAD2
```

<a id="sym-1598870"></a>

## VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00b02

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3427 · function

```
VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00b02(const FString& Name, FResourceHeapStats& Stat)
```

Лямбда AST · строки 3427–3443

```
3426 Захват лямбды — []
3428 Объявляет — const uint64 FreeMemory = Stat.TotalMemory - FMath::Min<uint64>(Stat.TotalMemory, Stat.UsedBufferMemory + Stat.UsedImageMemory);
3429 Объявляет — FString HostString = (Stat.MemoryFlags != 0) ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, Stat.MemoryFlags) : TEXT("");
3430 Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%-33s  |%8.2fmb / %8.2fmb / %11.2fmb / %11.2fmb | %10lld %10lld | %6lld %6lld %6lld | %05x | %s"), *Name, Stat.UsedBufferMemory / (1024.f * 1024.f), Stat.UsedImageMemory / (1024.f * 1024.f), FreeMemory / (1024.f * 1024.f), Stat.TotalMemory / (1024.f * 1024.f), Stat.BufferAllocations, Stat.ImageAllocations, Stat.Pages, Stat.BufferPages, Stat.ImagePages, Stat.MemoryFlags, *HostString)
```

<a id="sym-1598871"></a>

## VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00c02

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3526 · function

```
VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00c02(const FString& Name, const FString& MemoryString, FVulkanSubresourceAllocator& Allocator)
```

Лямбда AST · строки 3526–3565

```
3525 Захват лямбды — []
3527 Объявляет — TArrayView<uint32> MemoryUsed = Allocator.GetMemoryUsed();
3528 Объявляет — uint32 NumAllocations = Allocator.GetNumSubAllocations();
3529 Объявляет — uint32 TotalMemory = Allocator.GetMaxSize();
3530 Объявляет — uint32 TotalUsed = 0;
3531 Объявляет — uint32 FreeCount = Allocator.FreeList.Num();
3532 Объявляет — uint32 LargestFree = 0;
3533 Перебор — for(FRange& R : Allocator.FreeList)
3535   Записывает в LargestFree значение FMath::Max(LargestFree, R.Size)
3537 Перебор — for(uint32 Used : MemoryUsed)
3539   Обновляет TotalUsed операцией += с Used
3541 Объявляет — uint64 Free= TotalMemory - TotalUsed;
3542 Объявляет — uint8 AllocatorFlags = Allocator.GetSubresourceAllocatorFlags();
3543 Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%-45s  | %4d %8d | %3d%% / %8.2fmb / %8.2fmb / %8.2fmb / %8.2fmb | %8.2fmb / %8.2fmb / %8.2fmb / %8.2fmb | %8.2fmb / %8.2fmb | %8.2fmb / %8.2fmb / %8.2fmb | %d %d | %s"), *Name, FreeCount, NumAllocations, int(100 * (TotalMemory-Free) / TotalMemory), TotalUsed / (1024.f * 1024.f), Free / (1024.f * 1024.f), TotalMemory / (1024.f * 1024.f), LargestFree / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaUnknown] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaUniformBuffer] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaMultiBuffer] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaFrameTempBuffer] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaImageRenderTarget] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaImageOther] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaBufferUAV] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaBufferStaging] / (1024.f * 1024.f), MemoryUsed[EVulkanAllocationMetaBufferOther] / (1024.f * 1024.f), AllocatorFlags & VulkanAllocationFlagsMapped ? 1 : 0, AllocatorFlags & VulkanAllocationFlagsCanEvict ? 1 : 0, *MemoryString )
```

<a id="sym-1598872"></a>

## VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00d02

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3567 · function

```
VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00d02(FString Name, TArray<FVulkanSubresourceAllocator*>& Allocators)
```

Лямбда AST · строки 3567–3580

```
3566 Захват лямбды — [&]
3568 Объявляет — uint32 Index = 0;
3569 Перебор — for (FVulkanSubresourceAllocator* Allocator : Allocators)
3571   Объявляет — VkMemoryPropertyFlags Flags = Allocator->MemoryPropertyFlags;
3572   Если (!Flags)
3574     Записывает в Flags значение MemoryProperties.memoryTypes[Allocator->MemoryTypeIndex].propertyFlags
3576   Объявляет — FString MemoryString = (Flags != 0) ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, Flags) : TEXT("");
3577   Объявляет — FString NameId = FString::Printf(TEXT("%s [%4d]"), *Name, Allocator->AllocatorIndex);
3578   Вызывает WriteLogLineSubAllocator(NameId, MemoryString, *Allocator)
```

<a id="sym-1598873"></a>

## VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00e02

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3582 · function

```
VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00e02(FString Name, TArray<FVulkanSubresourceAllocator*>& Allocators)
```

Лямбда AST · строки 3582–3620

```
3581 Захват лямбды — [&]
3583 Объявляет — uint32 Index = 0;
3584 Перебор — for (FVulkanSubresourceAllocator* Allocator : Allocators)
3586   Объявляет — VkMemoryPropertyFlags Flags = Allocator->MemoryPropertyFlags;
3587   Если (!Flags)
3589     Записывает в Flags значение MemoryProperties.memoryTypes[Allocator->MemoryTypeIndex].propertyFlags
3591   Объявляет — FString MemoryString = (Flags != 0) ? VK_FLAGS_TO_STRING(VkMemoryPropertyFlags, Flags) : TEXT("");
3592   Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3593   Вызывает VULKAN_LOGMEMORY(TEXT("\t\t%-45s  | %4s %8s | %4s / %10s / %10s / %10s / %10s | %10s / %10s / %10s / %10s | %10s / %10s | %10s / %10s / %10s | Mapped/Evictable |"), TEXT(""), TEXT("Free"), TEXT("Count"), TEXT("Fill"), TEXT("Used"), TEXT("Free"), TEXT("Total"), TEXT("Largest"), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaUnknown), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaUniformBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaMultiBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaFrameTempBuffer), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaImageRenderTarget), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaImageOther), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferUAV), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferStaging), VulkanAllocationMetaTypeToString(EVulkanAllocationMetaBufferOther) )
3612   Вызывает VULKAN_LOGMEMORY(VULKAN_LOGMEMORY_PAD2)
3614   Объявляет — FString NameId = FString::Printf(TEXT("%s %d"), *Name, Index++);
3615   Вызывает WriteLogLineSubAllocator(NameId, MemoryString, *Allocator)
3616   Вызывает Allocator->DumpFullHeap()
```

<a id="sym-1598874"></a>

## VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00f02

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3646 · function

```
VulkanRHI::FMemoryManager::DumpMemory::__anoncc15b2c00f02(uint32 TypeIndex, uint32 BucketIndex)
```

Лямбда AST · строки 3646–3662

```
3645 Захват лямбды — [this]
3647 Объявляет — auto& PageSizeBuckets = ResourceTypeHeaps[TypeIndex]->PageSizeBuckets;
3648 Объявляет — uint32 Mask = 0;
3649 Если (BucketIndex < (uint32)PageSizeBuckets.Num())
3651   Записывает в Mask значение PageSizeBuckets[BucketIndex].BucketMask
3654 Выбор ветви — switch(Mask)
3656   Ветка FVulkanPageSizeBucket::BUCKET_MASK_IMAGE
3656     Возвращает TEXT("I ")
3657   Ветка FVulkanPageSizeBucket::BUCKET_MASK_BUFFER
3657     Возвращает TEXT("B ")
3658   Ветка FVulkanPageSizeBucket::BUCKET_MASK_IMAGE|FVulkanPageSizeBucket::BUCKET_MASK_BUFFER
3658     Возвращает TEXT("IB")
3659   Ветка default
3659     Возвращает TEXT("??")
```

<a id="sym-1598875"></a>

## VulkanRHI::FMemoryManager::HandleOOM

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3716 · function

```
void VulkanRHI::FMemoryManager::HandleOOM(bool bCanResume,VkResult Result,uint64 AllocationSize,uint32 MemoryTypeIndex)
```

AST · строки 3716–3734

```
3718 Если (!bCanResume)
3720   Объявляет — const TCHAR* MemoryType = TEXT("?");
3721   Выбор ветви — switch(Result)
3723     Ветка VK_ERROR_OUT_OF_HOST_MEMORY
3723       Записывает в MemoryType значение TEXT("Host")
3723       Выходит из ближайшего цикла или switch — break;
3724     Ветка VK_ERROR_OUT_OF_DEVICE_MEMORY
3724       Записывает в MemoryType значение TEXT("Local")
3724       Выходит из ближайшего цикла или switch — break;
3726   Вызывает DumpMemory()
3727   Вызывает GLog->Panic()
3728   Вызывает DumpRenderTargetPoolMemory(*GLog)
3729   Вызывает GLog->Flush()
3731   Записывает в FPlatformMemory::bIsOOM значение true
3732   Вызывает UE_LOGF(LogVulkanRHI, Fatal, "Out of %ls Memory, Requested%.2fKB MemTypeIndex=%d\n", MemoryType, float(AllocationSize), MemoryTypeIndex)
```

<a id="sym-1598876"></a>

## VulkanRHI::FMemoryManager::AllocUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3736 · function

```
void VulkanRHI::FMemoryManager::AllocUniformBuffer(FVulkanAllocation & OutAllocation,uint32 Size)
```

AST · строки 3736–3746

```
3738 Объявляет — const int32 UBAlignment = FMath::Max<uint32>(Device.GetLimits().minUniformBufferOffsetAlignment, 16u);
3739 Если (!AllocateBufferPooled(OutAllocation, nullptr, Size, UBAlignment, VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, EVulkanAllocationMetaUniformBuffer, __FILE__, __LINE__))
3741   Вызывает HandleOOM(false)
3742   Вызывает checkNoEntry()
3745 Вызывает INC_MEMORY_STAT_BY(STAT_UniformBufferMemory, OutAllocation.Size)
```

<a id="sym-1598877"></a>

## VulkanRHI::FMemoryManager::FreeUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3747 · function

```
void VulkanRHI::FMemoryManager::FreeUniformBuffer(FVulkanAllocation & InAllocation)
```

AST · строки 3747–3767

```
3749 Если (InAllocation.bTempBlockAllocator)
3751   Вызывает Device.GetDeferredDeletionQueue().EnqueueFunc([InAllocation](FVulkanDevice& Device) { Device.GetTempBlockAllocator().FreeReference(InAllocation); })
3756 Иначе
3756   Если (InAllocation.HasAllocation())
3758     Вызывает DEC_MEMORY_STAT_BY(STAT_UniformBufferMemory, InAllocation.Size)
3760     Объявляет — FScopeLock ScopeLock(&UBAllocations.CS);
3761     Вызывает ProcessPendingUBFreesNoLock(false)
3762     Объявляет — FUBPendingFree& Pending = UBAllocations.PendingFree.AddDefaulted_GetRef();
3763     Записывает в Pending.Frame значение GFrameNumberRenderThread
3764     Вызывает Pending.Allocation.Swap(InAllocation)
3765     Записывает в UBAllocations.Peak значение FMath::Max(UBAllocations.Peak, (uint32)UBAllocations.PendingFree.Num())
```

<a id="sym-1598878"></a>

## VulkanRHI::FMemoryManager::FreeUniformBuffer::__anoncc15b2c01002

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3752 · function

```
VulkanRHI::FMemoryManager::FreeUniformBuffer::__anoncc15b2c01002(FVulkanDevice& Device)
```

Лямбда AST · строки 3752–3754

```
3751 Захват лямбды — [InAllocation]
3753 Вызывает Device.GetTempBlockAllocator().FreeReference(InAllocation)
```

<a id="sym-1598879"></a>

## VulkanRHI::FMemoryManager::ProcessPendingUBFreesNoLock

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3769 · function

```
void VulkanRHI::FMemoryManager::ProcessPendingUBFreesNoLock(bool bForce)
```

AST · строки 3769–3830

```
3772 Объявляет — static uint32 GFrameNumberRenderThread_WhenWeCanDelete = 0;
3774 Если (UNLIKELY(bForce))
3776   Объявляет — int32 NumAlloc = UBAllocations.PendingFree.Num();
3777   Цикл — for (int32 Index = 0; Index < NumAlloc; ++Index)
3779     Объявляет — FUBPendingFree& Alloc = UBAllocations.PendingFree[Index];
3780     Вызывает FreeVulkanAllocation(Alloc.Allocation, EVulkanFreeFlag_DontDefer)
3782   Вызывает UBAllocations.PendingFree.Empty()
3785   Записывает в GFrameNumberRenderThread_WhenWeCanDelete значение 0
3787 Иначе
3789   Если (LIKELY(GFrameNumberRenderThread < GFrameNumberRenderThread_WhenWeCanDelete))
3792     Завершает вызов без значения
3796   Объявляет — int32 OldestFrameToKeep = GFrameNumberRenderThread - GVulkanNumFramesToWaitForResourceDelete;
3797   Объявляет — int32 NumAlloc = UBAllocations.PendingFree.Num();
3798   Объявляет — int32 Index = 0;
3799   Цикл — for (; Index < NumAlloc; ++Index)
3801     Объявляет — FUBPendingFree& Alloc = UBAllocations.PendingFree[Index];
3802     Если (LIKELY(Alloc.Frame < OldestFrameToKeep))
3804       Вызывает FreeVulkanAllocation(Alloc.Allocation, EVulkanFreeFlag_DontDefer)
3806     Иначе
3809       Записывает в GFrameNumberRenderThread_WhenWeCanDelete значение Alloc.Frame + GVulkanNumFramesToWaitForResourceDelete + 1
3810       Выходит из ближайшего цикла или switch — break;
3814   Объявляет — int32 ElementsLeft = NumAlloc - Index;
3815   Если (ElementsLeft > 0 && ElementsLeft != NumAlloc)
3818     Вызывает FMemory::Memmove(UBAllocations.PendingFree.GetData(), UBAllocations.PendingFree.GetData() + Index, ElementsLeft * sizeof(FUBPendingFree))
3819     Цикл — for(int32 EndIndex = ElementsLeft; EndIndex < UBAllocations.PendingFree.Num(); ++EndIndex)
3821       Объявляет — auto& E = UBAllocations.PendingFree[EndIndex];
3822       Если (E.Allocation.HasAllocation())
3824         Вызывает E.Allocation.Disown()
3828   Вызывает UBAllocations.PendingFree.SetNum(NumAlloc - Index, EAllowShrinking::No)
```

<a id="sym-1598880"></a>

## VulkanRHI::FMemoryManager::ProcessPendingUBFrees

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3832 · function

```
void VulkanRHI::FMemoryManager::ProcessPendingUBFrees(bool bForce)
```

AST · строки 3832–3836

```
3834 Объявляет — FScopeLock ScopeLock(&UBAllocations.CS);
3835 Вызывает ProcessPendingUBFreesNoLock(bForce)
```

<a id="sym-1598881"></a>

## VulkanRHI::FVulkanSubresourceAllocator::JoinFreeBlocks

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3838 · function

```
bool VulkanRHI::FVulkanSubresourceAllocator::JoinFreeBlocks()
```

AST · строки 3838–3855

```
3840 Объявляет — FScopeLock ScopeLock(&SubresourceAllocatorCS);
3841 Ветка препроцессора — #if !UE_VK_MEMORY_JOIN_FREELIST_ON_THE_FLY
3842   Вызывает FRange::JoinConsecutiveRanges(FreeList)
3845 Если (FreeList.Num() == 1)
3847   Если (NumSubAllocations == 0)
3849     Вызывает check(UsedSize == 0)
3850     Вызывает checkf(FreeList[0].Offset == 0 && FreeList[0].Size == MaxSize, TEXT("Resource Suballocation leak, should have %d free, only have %d; missing %d bytes"), MaxSize, FreeList[0].Size, MaxSize - FreeList[0].Size)
3851     Возвращает true
3854 Возвращает false
```

<a id="sym-1598882"></a>

## VulkanRHI::FVulkanAllocation::FVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3857 · function

```
VulkanRHI::FVulkanAllocation::FVulkanAllocation()
```

AST · строки 3857–3861

```
3858 Инициализирует — : bHasOwnership(0), bTransient(false), bTempBlockAllocator(false)
3860 Вызывает SetType(EVulkanAllocationEmpty)
```

<a id="sym-1598883"></a>

## VulkanRHI::FVulkanAllocation::~FVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3862 · function

```
VulkanRHI::FVulkanAllocation::~FVulkanAllocation()
```

AST · строки 3862–3865

```
3864 Вызывает check(!HasAllocation())
```

<a id="sym-1598884"></a>

## VulkanRHI::FVulkanAllocationInternal::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3868 · function

```
void VulkanRHI::FVulkanAllocationInternal::Init(const FVulkanAllocation & Alloc,FVulkanEvictable * InAllocationOwner,uint32 InAllocationOffset,uint32 InAllocationSize,uint32 InAlignment)
```

AST · строки 3868–3880

```
3870 Вызывает check(State == EUNUSED)
3871 Записывает в State значение EALLOCATED
3872 Записывает в Type значение Alloc.GetType()
3873 Записывает в MetaType значение Alloc.MetaType
3875 Записывает в Size значение Alloc.Size
3876 Записывает в AllocationSize значение InAllocationSize
3877 Записывает в AllocationOffset значение InAllocationOffset
3878 Записывает в AllocationOwner значение InAllocationOwner
3879 Записывает в Alignment значение InAlignment
```

<a id="sym-1598885"></a>

## VulkanRHI::FVulkanAllocation::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3882 · function

```
void VulkanRHI::FVulkanAllocation::Init(EVulkanAllocationType InType,EVulkanAllocationMetaType InMetaType,uint64 Handle,uint32 InSize,uint32 InAlignedOffset,uint32 InAllocatorIndex,uint32 InAllocationIndex,uint32 BufferId)
```

AST · строки 3882–3897

```
3884 Вызывает check(!HasAllocation())
3885 Записывает в bHasOwnership значение 1
3886 Вызывает SetType(InType)
3887 Записывает в MetaType значение InMetaType
3888 Записывает в Size значение InSize
3889 Записывает в Offset значение InAlignedOffset
3890 Вызывает check(InAllocatorIndex < (uint32)MAX_uint16)
3891 Записывает в AllocatorIndex значение InAllocatorIndex
3892 Записывает в AllocationIndex значение InAllocationIndex
3893 Записывает в VulkanHandle значение Handle
3894 Записывает в HandleId значение BufferId
3896 Вызывает ensure(!UseVulkanDescriptorCache() || HandleId != 0)
```

<a id="sym-1598886"></a>

## VulkanRHI::FVulkanAllocation::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3899 · function

```
void VulkanRHI::FVulkanAllocation::Free(FVulkanDevice & Device)
```

AST · строки 3899–3906

```
3901 Если (HasAllocation())
3903   Вызывает Device.GetMemoryManager().FreeVulkanAllocation(*this)
3904   Вызывает check(EVulkanAllocationEmpty != Type)
```

<a id="sym-1598887"></a>

## VulkanRHI::FVulkanAllocation::Swap

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3907 · function

```
void VulkanRHI::FVulkanAllocation::Swap(FVulkanAllocation & Other)
```

AST · строки 3907–3910

```
3909 Вызывает ::Swap(*this, Other)
```

<a id="sym-1598888"></a>

## VulkanRHI::FVulkanAllocation::Reference

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3912 · function

```
void VulkanRHI::FVulkanAllocation::Reference(const FVulkanAllocation & Other)
```

AST · строки 3912–3916

```
3914 Вызывает FMemory::Memcpy(*this, Other)
3915 Записывает в bHasOwnership значение 0
```

<a id="sym-1598889"></a>

## VulkanRHI::FVulkanAllocation::HasAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3917 · function

```
bool VulkanRHI::FVulkanAllocation::HasAllocation() const
```

AST · строки 3917–3920

```
3919 Возвращает Type != EVulkanAllocationEmpty && bHasOwnership
```

<a id="sym-1598890"></a>

## VulkanRHI::FVulkanAllocation::Disown

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3922 · function

```
void VulkanRHI::FVulkanAllocation::Disown()
```

AST · строки 3922–3926

```
3924 Вызывает check(bHasOwnership)
3925 Записывает в bHasOwnership значение 0
```

<a id="sym-1598891"></a>

## VulkanRHI::FVulkanAllocation::Own

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3927 · function

```
void VulkanRHI::FVulkanAllocation::Own()
```

AST · строки 3927–3931

```
3929 Вызывает check(!bHasOwnership)
3930 Записывает в bHasOwnership значение 1
```

<a id="sym-1598892"></a>

## VulkanRHI::FVulkanAllocation::IsValid

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3932 · function

```
bool VulkanRHI::FVulkanAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Size и правого операнда 0.

AST · строки 3932–3935

```
3934 Возвращает Size != 0
```

<a id="sym-1598893"></a>

## VulkanRHI::FVulkanAllocation::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3936 · function

```
void * VulkanRHI::FVulkanAllocation::GetMappedPointer(FVulkanDevice * Device)
```

AST · строки 3936–3942

```
3938 Объявляет — FVulkanSubresourceAllocator* Allocator = GetSubresourceAllocator(Device);
3939 Объявляет — uint8* pMappedPointer = (uint8*)Allocator->GetMappedPointer();
3940 Вызывает check(pMappedPointer)
3941 Возвращает Offset + pMappedPointer
```

<a id="sym-1598894"></a>

## VulkanRHI::FVulkanAllocation::FlushMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3944 · function

```
void VulkanRHI::FVulkanAllocation::FlushMappedMemory(FVulkanDevice * Device)
```

AST · строки 3944–3948

```
3946 Объявляет — FVulkanSubresourceAllocator* Allocator = GetSubresourceAllocator(Device);
3947 Вызывает Allocator->Flush(Offset, Size)
```

<a id="sym-1598895"></a>

## VulkanRHI::FVulkanAllocation::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3950 · function

```
void VulkanRHI::FVulkanAllocation::InvalidateMappedMemory(FVulkanDevice * Device)
```

AST · строки 3950–3954

```
3952 Объявляет — FVulkanSubresourceAllocator* Allocator = GetSubresourceAllocator(Device);
3953 Вызывает Allocator->Invalidate(Offset, Size)
```

<a id="sym-1598896"></a>

## VulkanRHI::FVulkanAllocation::GetBufferHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3956 · function

```
VkBuffer VulkanRHI::FVulkanAllocation::GetBufferHandle() const
```

AST · строки 3956–3959

```
3958 Возвращает (VkBuffer)VulkanHandle
```

<a id="sym-1598897"></a>

## VulkanRHI::FVulkanAllocation::GetBufferAlignment

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3960 · function

```
uint32 VulkanRHI::FVulkanAllocation::GetBufferAlignment(FVulkanDevice * Device) const
```

AST · строки 3960–3964

```
3962 Объявляет — FVulkanSubresourceAllocator* Allocator = GetSubresourceAllocator(Device);
3963 Возвращает Allocator->GetAlignment()
```

<a id="sym-1598898"></a>

## VulkanRHI::FVulkanAllocation::GetDeviceMemoryHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3965 · function

```
VkDeviceMemory VulkanRHI::FVulkanAllocation::GetDeviceMemoryHandle(FVulkanDevice * Device) const
```

AST · строки 3965–3969

```
3967 Объявляет — FVulkanSubresourceAllocator* Allocator = GetSubresourceAllocator(Device);
3968 Возвращает Allocator->GetMemoryAllocation()->GetHandle()
```

<a id="sym-1598899"></a>

## VulkanRHI::FVulkanAllocation::BindBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3971 · function

```
void VulkanRHI::FVulkanAllocation::BindBuffer(FVulkanDevice * Device,VkBuffer Buffer)
```

AST · строки 3971–3980

```
3973 Объявляет — VkDeviceMemory MemoryHandle = GetDeviceMemoryHandle(Device);
3974 Объявляет — VkResult Result = VulkanRHI::vkBindBufferMemory(Device->GetHandle(), Buffer, MemoryHandle, Offset);
3975 Если (Result == VK_ERROR_OUT_OF_DEVICE_MEMORY || Result == VK_ERROR_OUT_OF_HOST_MEMORY)
3977   Вызывает Device->GetMemoryManager().DumpMemory()
3979 Вызывает VERIFYVULKANRESULT(Result)
```

<a id="sym-1598900"></a>

## VulkanRHI::FVulkanAllocation::BindImage

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3981 · function

```
void VulkanRHI::FVulkanAllocation::BindImage(FVulkanDevice * Device,VkImage Image)
```

AST · строки 3981–3990

```
3983 Объявляет — VkDeviceMemory MemoryHandle = GetDeviceMemoryHandle(Device);
3984 Объявляет — VkResult Result = VulkanRHI::vkBindImageMemory(Device->GetHandle(), Image, MemoryHandle, Offset);
3985 Если (Result == VK_ERROR_OUT_OF_DEVICE_MEMORY || Result == VK_ERROR_OUT_OF_HOST_MEMORY)
3987   Вызывает Device->GetMemoryManager().DumpMemory()
3989 Вызывает VERIFYVULKANRESULT(Result)
```

<a id="sym-1598901"></a>

## VulkanRHI::FVulkanAllocation::GetSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 3991 · function

```
FVulkanSubresourceAllocator * VulkanRHI::FVulkanAllocation::GetSubresourceAllocator(FVulkanDevice * Device) const
```

AST · строки 3991–4006

```
3993 Выбор ветви — switch(Type)
3995   Ветка EVulkanAllocationEmpty
3996     Возвращает 0
3997   Ветка EVulkanAllocationPooledBuffer
3998   Ветка EVulkanAllocationBuffer
3999   Ветка EVulkanAllocationImage
4000   Ветка EVulkanAllocationImageDedicated
4001     Возвращает Device->GetMemoryManager().GetSubresourceAllocator(AllocatorIndex)
4002   Ветка default
4003     Вызывает check(0)
4005 Возвращает 0
```

<a id="sym-1598902"></a>

## VulkanRHI::FVulkanAllocation::GetMemoryPropertyFlags

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4007 · function

```
VkMemoryPropertyFlags VulkanRHI::FVulkanAllocation::GetMemoryPropertyFlags(FVulkanDevice * Device) const
```

AST · строки 4007–4013

```
4009 Объявляет — const VkPhysicalDeviceMemoryProperties& MemoryProperties = Device->GetDeviceMemoryManager().GetMemoryProperties();
4010 Объявляет — const uint32 MemoryTypeIndex = GetSubresourceAllocator(Device)->GetMemoryTypeIndex();
4011 Вызывает check(MemoryTypeIndex < MemoryProperties.memoryTypeCount)
4012 Возвращает MemoryProperties.memoryTypes[MemoryTypeIndex].propertyFlags
```

<a id="sym-1598903"></a>

## VulkanRHI::FVulkanSubresourceAllocator::FreeInternalData

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4015 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::FreeInternalData(int32 Index)
```

AST · строки 4015–4022

```
4017 Вызывает check(InternalData[Index].State == FVulkanAllocationInternal::EUNUSED || InternalData[Index].State ==FVulkanAllocationInternal::EFREED)
4018 Вызывает check(InternalData[Index].NextFree == -1)
4019 Записывает в InternalData[Index].NextFree значение InternalFreeList
4020 Записывает в InternalFreeList значение Index
4021 Записывает в InternalData[Index].State значение FVulkanAllocationInternal::EUNUSED
```

<a id="sym-1598904"></a>

## VulkanRHI::FVulkanSubresourceAllocator::AllocateInternalData

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4026 · function

```
int32 VulkanRHI::FVulkanSubresourceAllocator::AllocateInternalData()
```

AST · строки 4026–4042

```
4028 Объявляет — int32 FreeListHead = InternalFreeList;
4029 Если (FreeListHead < 0)
4031   Объявляет — int32 Result = InternalData.AddZeroed(1);
4032   Записывает в InternalData[Result].NextFree значение -1
4033   Возвращает Result
4036 Иначе
4038   Записывает в InternalFreeList значение InternalData[FreeListHead].NextFree
4039   Записывает в InternalData[FreeListHead].NextFree значение -1
4040   Возвращает FreeListHead
```

<a id="sym-1598905"></a>

## VulkanRHI::FVulkanSubresourceAllocator::TryAllocate2

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4046 · function

```
bool VulkanRHI::FVulkanSubresourceAllocator::TryAllocate2(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,uint32 InSize,uint32 InAlignment,EVulkanAllocationMetaType InMetaType,const char * File,uint32 Line)
```

AST · строки 4046–4083

```
4048 Объявляет — FScopeLock ScopeLock(&SubresourceAllocatorCS);
4049 Если (bIsEvicting || bLocked)
4051   Возвращает false
4053 Записывает в InAlignment значение FMath::Max(InAlignment, Alignment)
4054 Цикл — for (int32 Index = 0; Index < FreeList.Num(); ++Index)
4056   Объявляет — FRange& Entry = FreeList[Index];
4057   Объявляет — uint32 AllocatedOffset = Entry.Offset;
4058   Объявляет — uint32 AlignedOffset = Align(Entry.Offset, InAlignment);
4059   Объявляет — uint32 AlignmentAdjustment = AlignedOffset - Entry.Offset;
4060   Объявляет — uint32 AllocatedSize = AlignmentAdjustment + InSize;
4061   Если (AllocatedSize <= Entry.Size)
4063     Вызывает FRange::AllocateFromEntry(FreeList, Index, AllocatedSize)
4065     Обновляет UsedSize операцией += с AllocatedSize
4066     Объявляет — int32 ExtraOffset = AllocateInternalData();
4067     Вызывает OutAllocation.Init(Type, InMetaType, (uint64)Buffer, InSize, AlignedOffset, GetAllocatorIndex(), ExtraOffset, BufferId)
4068     Обновляет MemoryUsed[InMetaType] операцией += с AllocatedSize
4069     Объявляет — static uint32 UIDCounter = 0;
4070     Операция — UIDCounter++
4071     Вызывает InternalData[ExtraOffset].Init(OutAllocation, AllocationOwner, AllocatedOffset, AllocatedSize, InAlignment)
4072     Вызывает VULKAN_FILL_TRACK_INFO(InternalData[ExtraOffset].Track, File, Line)
4073     Операция — AllocCalls++
4074     Операция — NumSubAllocations++
4076     Вызывает LLM_TRACK_VULKAN_HIGH_LEVEL_ALLOC(InternalData[ExtraOffset], OutAllocation.Size)
4077     Вызывает LLM_TRACK_VULKAN_SPARE_MEMORY_GPU(-(int64)OutAllocation.Size)
4078     Записывает в bIsDefragging значение false
4079     Возвращает true
4082 Возвращает false
```

<a id="sym-1598906"></a>

## VulkanRHI::AdjustToNonCoherentAtomSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4085 · function

```
VkDeviceSize VulkanRHI::AdjustToNonCoherentAtomSize(const VkDeviceSize RequestedOffset,const VkDeviceSize RequestedSize,const VkDeviceSize WholeAllocationSize,const VkDeviceSize NonCoherentAtomSize)
```

AST · строки 4085–4095

```
4087 Если (RequestedSize == VK_WHOLE_SIZE)
4089   Возвращает RequestedSize
4092 Вызывает check(RequestedOffset + RequestedSize <= WholeAllocationSize)
4094 Возвращает FMath::Min(WholeAllocationSize - RequestedOffset, AlignArbitrary(RequestedSize, NonCoherentAtomSize))
```

<a id="sym-1598907"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Flush

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4097 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::Flush(VkDeviceSize Offset,VkDeviceSize AllocationSize)
```

AST · строки 4097–4104

```
4099 Если (!MemoryAllocation->IsCoherent() || GForceCoherent != 0)
4101   Объявляет — const VkDeviceSize NonCoherentAtomSize = Owner->GetDevice().GetLimits().nonCoherentAtomSize;
4102   Вызывает MemoryAllocation->FlushMappedMemory(Offset, AdjustToNonCoherentAtomSize(Offset, AllocationSize, MemoryAllocation->GetSize(), NonCoherentAtomSize))
```

<a id="sym-1598908"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Invalidate

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4105 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::Invalidate(VkDeviceSize Offset,VkDeviceSize AllocationSize)
```

AST · строки 4105–4112

```
4107 Если (!MemoryAllocation->IsCoherent() || GForceCoherent != 0)
4109   Объявляет — const VkDeviceSize NonCoherentAtomSize = Owner->GetDevice().GetLimits().nonCoherentAtomSize;
4110   Вызывает MemoryAllocation->InvalidateMappedMemory(Offset, AdjustToNonCoherentAtomSize(Offset, AllocationSize, MemoryAllocation->GetSize(), NonCoherentAtomSize))
```

<a id="sym-1598909"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetMemoryUsed

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4114 · function

```
TArrayView<uint32> VulkanRHI::FVulkanSubresourceAllocator::GetMemoryUsed()
```

AST · строки 4114–4118

```
4116 Возвращает MemoryUsed
```

<a id="sym-1598910"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetNumSubAllocations

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4119 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetNumSubAllocations()
```

AST · строки 4119–4123

```
4121 Возвращает NumSubAllocations
```

<a id="sym-1598911"></a>

## VulkanRHI::FVulkanSubresourceAllocator::DumpFullHeap

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4137 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::DumpFullHeap()
```

AST · строки 4137–4209

```
4139 Объявляет — TArray<SDumpHeapEntry> Entries;
4140 Перебор — for (FVulkanAllocationInternal& Alloc : InternalData)
4142   Если (Alloc.State != FVulkanAllocationInternal::EUNUSED)
4144     Объявляет — int32 Index = (int32)(&Alloc - &InternalData[0]);
4145     Объявляет — SDumpHeapEntry H;
4146     Записывает в H.Offset значение Alloc.AllocationOffset
4147     Записывает в H.Size значение Alloc.AllocationSize
4148     Записывает в H.InternalIndex значение Index
4149     Вызывает Entries.Add(H)
4152 Перебор — for(FRange& R : FreeList)
4154   Объявляет — int32 Index = &R - &FreeList[0];
4155   Объявляет — SDumpHeapEntry H;
4156   Записывает в H.Offset значение R.Offset
4157   Записывает в H.Size значение R.Size
4158   Записывает в H.FreeListIndex значение Index
4159   Вызывает Entries.Add(H)
4161 Вызывает Entries.Sort([](const SDumpHeapEntry& L, const SDumpHeapEntry& R) -> bool { return L.Offset < R.Offset; } )
4167 Перебор — for(SDumpHeapEntry& Entry : Entries)
4169   Если (Entry.FreeListIndex >= 0)
4171     Вызывает VULKAN_LOGMEMORY(TEXT("\t\t    [%08x - %08x]  | %11.3fMB | **FREE** "), Entry.Offset, Entry.Offset + Entry.Size, Entry.Size / (1024.f * 1024.f))
4173   Иначе
4175     Вызывает check(Entry.InternalIndex >= 0)
4176     Объявляет — FVulkanAllocationInternal& Alloc = InternalData[Entry.InternalIndex];
4178     Если (Alloc.State == FVulkanAllocationInternal::EALLOCATED)
4180       Объявляет — const TCHAR* TypeStr = VulkanAllocationMetaTypeToString(Alloc.MetaType);
4181       Объявляет — const TCHAR* Name = TEXT("< ? >");
4182       Объявляет — FString Tmp;
4184       Если (Alloc.MetaType == EVulkanAllocationMetaImageRenderTarget)
4186         Объявляет — FVulkanEvictable* Evictable = Alloc.AllocationOwner;
4187         Объявляет — FVulkanTexture* Texture = Evictable->GetEvictableTexture();
4188         Если (Texture)
4190           Записывает в Tmp значение Texture->GetName().ToString()
4191           Записывает в Name значение *Tmp
4195       Вызывает VULKAN_LOGMEMORY(TEXT("\t\t    [%08x - %08x]  | %11.3fMB | %20s   %s"), Entry.Offset, Entry.Offset + Entry.Size, Entry.Size / (1024.f * 1024.f), TypeStr, Name)
4197     Иначе
4199       Объявляет — const TCHAR* StateStr = (Alloc.State == FVulkanAllocationInternal::EFREED) ? TEXT("**Freed**") : (Alloc.State == FVulkanAllocationInternal::EFREEPENDING) ? TEXT("**FreePending**") : (Alloc.State == FVulkanAllocationInternal::EFREEDISCARDED) ? TEXT("**FreeDiscarded**") : TEXT("< ? >");
4205       Вызывает VULKAN_LOGMEMORY(TEXT("\t\t    [%08x - %08x]  | %11.3fMB | %s"), Entry.Offset, Entry.Offset + Entry.Size, Entry.Size / (1024.f * 1024.f), StateStr)
```

<a id="sym-1598912"></a>

## VulkanRHI::FVulkanSubresourceAllocator::DumpFullHeap::__anoncc15b2c01202

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4162 · function

```
bool VulkanRHI::FVulkanSubresourceAllocator::DumpFullHeap::__anoncc15b2c01202(const SDumpHeapEntry& L, const SDumpHeapEntry& R)
```

Лямбда AST · строки 4162–4164

```
4161 Захват лямбды — []
4163 Возвращает L.Offset < R.Offset
```

<a id="sym-1598913"></a>

## VulkanRHI::FVulkanSubresourceAllocator::CanDefrag

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4211 · function

```
bool VulkanRHI::FVulkanSubresourceAllocator::CanDefrag()
```

AST · строки 4211–4225

```
4213 Перебор — for (FVulkanAllocationInternal& Alloc : InternalData)
4215   Если (Alloc.State == FVulkanAllocationInternal::EALLOCATED)
4217     Объявляет — FVulkanEvictable* EvictableOwner = Alloc.AllocationOwner;
4218     Если ((EvictableOwner == nullptr) || !EvictableOwner->CanMove())
4220       Возвращает false
4224 Возвращает true
```

<a id="sym-1598914"></a>

## VulkanRHI::FVulkanSubresourceAllocator::DefragTick

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4230 · function

```
int32 VulkanRHI::FVulkanSubresourceAllocator::DefragTick(FVulkanDevice & Device,const FVulkanContextArray & Contexts,FVulkanResourceHeap * Heap,uint32 Count_)
```

AST · строки 4230–4317

```
4232 Записывает в LastDefragFrame значение GFrameNumberRenderThread
4233 Объявляет — int32 DefragCount = 0;
4234 Объявляет — int32 Count = (int32)Count_;
4235 Записывает в bLocked значение true
4237 Объявляет — auto PrintFreeList = [&](int32 id) { uint32 mmin = 0xffffffff; uint32 mmax = 0x0; for (FRange& R : FreeList) { mmin = FMath::Min(R.Size, mmin); mmax = FMath::Max(R.Size, mmax); } VULKAN_LOGMEMORY(TEXT("**** %d   %02d  %6.2fMB   %6.2fMB     : "), id, FreeList.Num(), mmax / (1024.f * 1024.f), mmin / (1024.f * 1024.f)); for (FRange& R : FreeList) { VULKAN_LOGMEMORY(TEXT("[%08x / %6.2fMB / %08x]"), R.Offset, R.Size / (1024.f * 1024.f), R.Offset + R.Size); } VULKAN_LOGMEMORY(TEXT("\n")); };
4256 Объявляет — FScopeLock ScopeLock(&SubresourceAllocatorCS);
4259 Перебор — for (FVulkanAllocationInternal& Alloc : InternalData)
4261   Если (Alloc.State == FVulkanAllocationInternal::EALLOCATED)
4263     Объявляет — FVulkanEvictable* EvictableOwner = Alloc.AllocationOwner;
4264     Выбор ветви — switch (Alloc.MetaType)
4266       Ветка EVulkanAllocationMetaImageRenderTarget
4268         Объявляет — FVulkanTexture* Texture = EvictableOwner->GetEvictableTexture();
4271         Если (Texture)
4273           Объявляет — FVulkanAllocation Allocation;
4275           Если (Heap->TryRealloc(Allocation, EvictableOwner, EType::Image, Alloc.Size, Alloc.Alignment, Alloc.MetaType))
4277             Вызывает check(Allocation.HasAllocation())
4279             Если (GVulkanLogDefrag)
4281               Вызывает VULKAN_LOGMEMORY(TEXT("Moving %6.2fMB : %d:%08x -> %d/%08x\n"), Alloc.Size / (1024.f * 1024.f), AllocatorIndex, Alloc.AllocationOffset, Allocation.AllocatorIndex, Allocation.Offset)
4290             Вызывает Texture->Move(Device, Contexts, Allocation)
4291             Операция — DefragCount++
4292             Вызывает Device.GetMemoryManager().FreeVulkanAllocation(Allocation)
4294             Вызывает check(Alloc.State != FVulkanAllocationInternal::EALLOCATED)
4295             Вызывает check(!Allocation.HasAllocation())
4297           Иначе
4299             Вызывает check(!Allocation.HasAllocation())
4300             Записывает в bLocked значение false
4301             Возвращает DefragCount
4305         Выходит из ближайшего цикла или switch — break;
4306       Ветка default
4307         Вызывает checkNoEntry()
4309     Если (0 >= --Count)
4311       Выходит из ближайшего цикла или switch — break;
4315 Записывает в bLocked значение false
4316 Возвращает DefragCount
```

<a id="sym-1598915"></a>

## VulkanRHI::FVulkanSubresourceAllocator::DefragTick::__anoncc15b2c01302

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4238 · function

```
VulkanRHI::FVulkanSubresourceAllocator::DefragTick::__anoncc15b2c01302(int32 id)
```

Лямбда AST · строки 4238–4254

```
4237 Захват лямбды — [&]
4239 Объявляет — uint32 mmin = 0xffffffff;
4240 Объявляет — uint32 mmax = 0x0;
4241 Перебор — for (FRange& R : FreeList)
4243   Записывает в mmin значение FMath::Min(R.Size, mmin)
4244   Записывает в mmax значение FMath::Max(R.Size, mmax)
4247 Вызывает VULKAN_LOGMEMORY(TEXT("**** %d   %02d  %6.2fMB   %6.2fMB     : "), id, FreeList.Num(), mmax / (1024.f * 1024.f), mmin / (1024.f * 1024.f))
4248 Перебор — for (FRange& R : FreeList)
4250   Вызывает VULKAN_LOGMEMORY(TEXT("[%08x / %6.2fMB / %08x]"), R.Offset, R.Size / (1024.f * 1024.f), R.Offset + R.Size)
4252 Вызывает VULKAN_LOGMEMORY(TEXT("\n"))
```

<a id="sym-1598916"></a>

## VulkanRHI::FVulkanSubresourceAllocator::EvictToHost

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4319 · function

```
uint64 VulkanRHI::FVulkanSubresourceAllocator::EvictToHost(FVulkanDevice & Device,const FVulkanContextArray & Contexts)
```

AST · строки 4319–4347

```
4321 Объявляет — FScopeLock ScopeLock(&SubresourceAllocatorCS);
4322 Записывает в bIsEvicting значение true
4323 Перебор — for (FVulkanAllocationInternal& Alloc : InternalData)
4325   Если (Alloc.State == FVulkanAllocationInternal::EALLOCATED)
4327     Выбор ветви — switch(Alloc.MetaType)
4329       Ветка EVulkanAllocationMetaImageOther
4331         Объявляет — FVulkanEvictable* Texture = Alloc.AllocationOwner;
4332         Если (Texture->CanEvict())
4334           Вызывает Texture->Evict(Device, Contexts)
4337         Выходит из ближайшего цикла или switch — break;
4338       Ветка default
4340         Вызывает checkNoEntry()
4346 Возвращает MemoryAllocation->GetSize()
```

<a id="sym-1598917"></a>

## VulkanRHI::FStagingBuffer::FStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4349 · function

```
VulkanRHI::FStagingBuffer::FStagingBuffer(FVulkanDevice * InDevice)
```

AST · строки 4349–4355

```
4350 Инициализирует — : Device(InDevice) , Buffer(VK_NULL_HANDLE) , MemoryReadFlags(VK_MEMORY_PROPERTY_HOST_COHERENT_BIT) , BufferSize(0)
4354 Пустое тело функции.
```

<a id="sym-1598918"></a>

## VulkanRHI::FStagingBuffer::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4356 · function

```
VkBuffer VulkanRHI::FStagingBuffer::GetHandle() const
```

AST · строки 4356–4359

```
4358 Возвращает Buffer
```

<a id="sym-1598919"></a>

## VulkanRHI::FStagingBuffer::~FStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4361 · function

```
VulkanRHI::FStagingBuffer::~FStagingBuffer()
```

AST · строки 4361–4364

```
4363 Вызывает Device->GetMemoryManager().FreeVulkanAllocation(Allocation)
```

<a id="sym-1598920"></a>

## VulkanRHI::FStagingBuffer::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4367 · function

```
void * VulkanRHI::FStagingBuffer::GetMappedPointer()
```

Возвращает результат Allocation.GetMappedPointer с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4367–4370

```
4369 Возвращает Allocation.GetMappedPointer(Device)
```

<a id="sym-1598921"></a>

## VulkanRHI::FStagingBuffer::GetSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4372 · function

```
uint32 VulkanRHI::FStagingBuffer::GetSize() const
```

AST · строки 4372–4375

```
4374 Возвращает BufferSize
```

<a id="sym-1598922"></a>

## VulkanRHI::FStagingBuffer::GetDeviceMemoryHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4377 · function

```
VkDeviceMemory VulkanRHI::FStagingBuffer::GetDeviceMemoryHandle() const
```

Возвращает результат Allocation.GetDeviceMemoryHandle с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4377–4380

```
4379 Возвращает Allocation.GetDeviceMemoryHandle(Device)
```

<a id="sym-1598923"></a>

## VulkanRHI::FStagingBuffer::FlushMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4382 · function

```
void VulkanRHI::FStagingBuffer::FlushMappedMemory()
```

Передаёт управление Allocation.FlushMappedMemory с аргументами Device. Сам вызов записан как отдельная инструкция.

AST · строки 4382–4385

```
4384 Вызывает Allocation.FlushMappedMemory(Device)
```

<a id="sym-1598924"></a>

## VulkanRHI::FStagingBuffer::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4387 · function

```
void VulkanRHI::FStagingBuffer::InvalidateMappedMemory()
```

Передаёт управление Allocation.InvalidateMappedMemory с аргументами Device. Сам вызов записан как отдельная инструкция.

AST · строки 4387–4390

```
4389 Вызывает Allocation.InvalidateMappedMemory(Device)
```

<a id="sym-1598925"></a>

## VulkanRHI::FStagingBuffer::Destroy

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4393 · function

```
void VulkanRHI::FStagingBuffer::Destroy()
```

AST · строки 4393–4399

```
4396 Вызывает VulkanRHI::vkDestroyBuffer(Device->GetHandle(), Buffer, VULKAN_CPU_ALLOCATOR)
4397 Записывает в Buffer значение VK_NULL_HANDLE
4398 Вызывает Device->GetMemoryManager().FreeVulkanAllocation(Allocation)
```

<a id="sym-1598926"></a>

## VulkanRHI::FStagingManager::FStagingManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4401 · function

```
VulkanRHI::FStagingManager::FStagingManager()
```

AST · строки 4401–4403

```
4402 Пустое тело функции.
```

<a id="sym-1598927"></a>

## VulkanRHI::FStagingManager::~FStagingManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4405 · function

```
VulkanRHI::FStagingManager::~FStagingManager()
```

AST · строки 4405–4407

```
4406 Пустое тело функции.
```

<a id="sym-1598928"></a>

## VulkanRHI::FStagingManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4409 · function

```
void VulkanRHI::FStagingManager::Deinit()
```

AST · строки 4409–4419

```
4411 Вызывает ProcessPendingFree(true, true)
4413 Если ((UsedStagingBuffers.Num() != 0) || (PendingFreeStagingBuffers.Num() != 0) || (FreeStagingBuffers.Num() != 0))
4415   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Some resources in the FStagingManager were not freed!  (UsedBuffer=%d, PendingFree=%d, FreeBuffer=%d)", UsedStagingBuffers.Num(), PendingFreeStagingBuffers.Num(), FreeStagingBuffers.Num())
```

<a id="sym-1598929"></a>

## VulkanRHI::FStagingManager::AcquireBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4421 · function

```
FStagingBuffer * VulkanRHI::FStagingManager::AcquireBuffer(uint32 Size,VkBufferUsageFlags InUsageFlags,VkMemoryPropertyFlagBits InMemoryReadFlags)
```

AST · строки 4421–4491

```
4423 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
4424   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanStagingBuffer)
4426 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanStagingBuffers)
4428 Объявляет — const bool IsHostCached = (InMemoryReadFlags == VK_MEMORY_PROPERTY_HOST_CACHED_BIT);
4429 Если (IsHostCached)
4431   Записывает в Size значение AlignArbitrary(Size, (uint32)Device->GetLimits().nonCoherentAtomSize)
4435 Если ((InUsageFlags & (VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT)) != 0)
4437   Обновляет InUsageFlags операцией |= с (VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT)
4441 Если (Device->GetOptionalExtensions().HasBufferDeviceAddress)
4443   Обновляет InUsageFlags операцией |= с VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT
4448 Объявляет — FScopeLock Lock(&StagingLock);
4449 Цикл — for (int32 Index = 0; Index < FreeStagingBuffers.Num(); ++Index)
4451   Объявляет — FFreeEntry& FreeBuffer = FreeStagingBuffers[Index];
4452   Если (FreeBuffer.StagingBuffer->GetSize() == Size && FreeBuffer.StagingBuffer->MemoryReadFlags == InMemoryReadFlags)
4454     Объявляет — FStagingBuffer* Buffer = FreeBuffer.StagingBuffer;
4455     Вызывает FreeStagingBuffers.RemoveAtSwap(Index, EAllowShrinking::No)
4456     Вызывает UsedStagingBuffers.Add(Buffer)
4457     Вызывает VULKAN_FILL_TRACK_INFO(Buffer->Track, __FILE__, __LINE__)
4458     Вызывает check(Buffer->GetHandle())
4459     Возвращает Buffer
4464 Объявляет — FStagingBuffer* StagingBuffer = new FStagingBuffer(Device);
4465 Записывает в StagingBuffer->MemoryReadFlags значение InMemoryReadFlags
4466 Записывает в StagingBuffer->BufferSize значение Size
4467 Записывает в StagingBuffer->Buffer значение Device->CreateBuffer(Size, InUsageFlags)
4470 Объявляет — uint32 ForcedMinAlignment = 16u;
4471 Объявляет — static const bool bIsAmd = (Device->GetDeviceProperties().vendorID == (uint32)EGpuVendorId::Amd);
4472 Если (IsHostCached || bIsAmd)
4474   Записывает в ForcedMinAlignment значение AlignArbitrary(ForcedMinAlignment, (uint32)Device->GetLimits().nonCoherentAtomSize)
4477 Объявляет — const EVulkanAllocationFlags AllocFlags = EVulkanAllocationFlags::AutoBind | (IsHostCached ? EVulkanAllocationFlags::HostCached : EVulkanAllocationFlags::HostVisible);
4480 Вызывает Device->GetMemoryManager().AllocateBufferMemory(StagingBuffer->Allocation, StagingBuffer->Buffer, AllocFlags, TEXT("StagingBuffer"), ForcedMinAlignment)
4483 Объявляет — FScopeLock Lock(&StagingLock);
4484 Вызывает UsedStagingBuffers.Add(StagingBuffer)
4485 Обновляет UsedMemory операцией += с StagingBuffer->GetSize()
4486 Записывает в PeakUsedMemory значение FMath::Max(UsedMemory, PeakUsedMemory)
4489 Вызывает VULKAN_FILL_TRACK_INFO(StagingBuffer->Track, __FILE__, __LINE__)
4490 Возвращает StagingBuffer
```

<a id="sym-1598930"></a>

## VulkanRHI::FStagingManager::ReleaseBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4493 · function

```
void VulkanRHI::FStagingManager::ReleaseBuffer(FVulkanContextCommon * Context,FStagingBuffer * & StagingBuffer)
```

AST · строки 4493–4512

```
4495 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
4496   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanStagingBuffer)
4499 Объявляет — FScopeLock Lock(&StagingLock);
4500 Вызывает UsedStagingBuffers.RemoveSingleSwap(StagingBuffer, EAllowShrinking::No)
4502 Если (Context)
4504   Объявляет — TArray<FStagingBuffer*>& BufferArray = PendingFreeStagingBuffers.FindOrAdd(Context->GetContextSyncPoint());
4505   Вызывает BufferArray.Add(StagingBuffer)
4507 Иначе
4509   Вызывает FreeStagingBuffers.Add({StagingBuffer, GFrameNumberRenderThread})
4511 Записывает в StagingBuffer значение nullptr
```

<a id="sym-1598931"></a>

## VulkanRHI::FStagingManager::GetMemoryDump

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4514 · function

```
void VulkanRHI::FStagingManager::GetMemoryDump(FResourceHeapStats & Stats)
```

AST · строки 4514–4543

```
4516 Цикл — for (int32 Index = 0; Index < UsedStagingBuffers.Num(); ++Index)
4518   Объявляет — FStagingBuffer* Buffer = UsedStagingBuffers[Index];
4519   Обновляет Stats.BufferAllocations операцией += с 1
4520   Обновляет Stats.UsedBufferMemory операцией += с Buffer->BufferSize
4521   Обновляет Stats.TotalMemory операцией += с Buffer->BufferSize
4522   Обновляет Stats.MemoryFlags операцией |= с Buffer->MemoryReadFlags|VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4525 Перебор — for (auto& Pair : PendingFreeStagingBuffers)
4527   Перебор — for (FStagingBuffer* StagingBuffer : Pair.Value)
4529     Обновляет Stats.BufferAllocations операцией += с 1
4530     Обновляет Stats.UsedBufferMemory операцией += с StagingBuffer->BufferSize
4531     Обновляет Stats.TotalMemory операцией += с StagingBuffer->BufferSize
4532     Обновляет Stats.MemoryFlags операцией |= с StagingBuffer->MemoryReadFlags | VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
4536 Цикл — for (int32 Index = 0; Index < FreeStagingBuffers.Num(); ++Index)
4538   Объявляет — FFreeEntry& Entry = FreeStagingBuffers[Index];
4539   Обновляет Stats.BufferAllocations операцией += с 1
4540   Обновляет Stats.TotalMemory операцией += с Entry.StagingBuffer->BufferSize
4541   Обновляет Stats.MemoryFlags операцией |= с Entry.StagingBuffer->MemoryReadFlags|VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
```

<a id="sym-1598932"></a>

## VulkanRHI::FStagingManager::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4545 · function

```
void VulkanRHI::FStagingManager::DumpMemory()
```

AST · строки 4545–4573

```
4547 Вызывает VULKAN_LOGMEMORY(TEXT("/******************************************* STAGING *******************************************\\"))
4548 Вызывает VULKAN_LOGMEMORY(TEXT("StagingManager %d Used %d Pending Free %d Free"), UsedStagingBuffers.Num(), PendingFreeStagingBuffers.Num(), FreeStagingBuffers.Num())
4549 Вызывает VULKAN_LOGMEMORY(TEXT("Used   BufferHandle       ResourceAllocation Size"))
4550 Цикл — for (int32 Index = 0; Index < UsedStagingBuffers.Num(); ++Index)
4552   Объявляет — FStagingBuffer* Buffer = UsedStagingBuffers[Index];
4553   Вызывает VULKAN_LOGMEMORY(TEXT("%6d 0x%016llx 0x%016llx %6d"), Index, (void*)Buffer->GetHandle(), (void*)Buffer->Allocation.GetBufferHandle(), Buffer->BufferSize)
4556 Вызывает VULKAN_LOGMEMORY(TEXT("Pending Fence    BufferHandle       ResourceAllocation Size"))
4557 Объявляет — int32 PendingFreeIndex = 0;
4558 Перебор — for (auto& Pair : PendingFreeStagingBuffers)
4560   Перебор — for (FStagingBuffer* StagingBuffer : Pair.Value)
4562     Вызывает VULKAN_LOGMEMORY(TEXT("%6d  %p 0x%016llx 0x%016llx %6d"), PendingFreeIndex++, Pair.Key.GetReference(), (void*)StagingBuffer->GetHandle(), (void*)StagingBuffer->Allocation.GetBufferHandle(), StagingBuffer->BufferSize)
4567 Вызывает VULKAN_LOGMEMORY(TEXT("Free   BufferHandle     ResourceAllocation Size"))
4568 Цикл — for (int32 Index = 0; Index < FreeStagingBuffers.Num(); ++Index)
4570   Объявляет — FFreeEntry& Entry = FreeStagingBuffers[Index];
4571   Вызывает VULKAN_LOGMEMORY(TEXT("%6d 0x%016llx 0x%016llx %6d"), Index, (void*)Entry.StagingBuffer->GetHandle(), (void*)Entry.StagingBuffer->Allocation.GetBufferHandle(), Entry.StagingBuffer->BufferSize)
```

<a id="sym-1598933"></a>

## VulkanRHI::FStagingManager::ProcessPendingFreeNoLock

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4576 · function

```
void VulkanRHI::FStagingManager::ProcessPendingFreeNoLock(bool bImmediately,bool bFreeToOS)
```

AST · строки 4576–4612

```
4578 Объявляет — const int32 NumOriginalFreeBuffers = FreeStagingBuffers.Num();
4580 Объявляет — TArray<FVulkanSyncPoint*> Completed;
4581 Перебор — for (auto& Pair : PendingFreeStagingBuffers)
4583   Если (bImmediately || Pair.Key->IsComplete())
4585     Перебор — for (FStagingBuffer* StagingBuffer : Pair.Value)
4587       Вызывает FreeStagingBuffers.Add({ StagingBuffer, GFrameNumberRenderThread })
4589     Вызывает Completed.Add(Pair.Key)
4592 Перебор — for (FVulkanSyncPoint* SyncPoint : Completed)
4594   Вызывает PendingFreeStagingBuffers.Remove(SyncPoint)
4597 Если (bFreeToOS)
4599   Объявляет — int32 NumFreeBuffers = bImmediately ? FreeStagingBuffers.Num() : NumOriginalFreeBuffers;
4600   Цикл — for (int32 Index = NumFreeBuffers - 1; Index >= 0; --Index)
4602     Объявляет — FFreeEntry& Entry = FreeStagingBuffers[Index];
4603     Если (bImmediately || Entry.FrameNumber + GVulkanNumFramesToWaitForResourceDelete < GFrameNumberRenderThread)
4605       Обновляет UsedMemory операцией -= с Entry.StagingBuffer->GetSize()
4606       Вызывает Entry.StagingBuffer->Destroy()
4607       Операция — delete Entry.StagingBuffer
4608       Вызывает FreeStagingBuffers.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-1598934"></a>

## VulkanRHI::FStagingManager::ProcessPendingFree

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4614 · function

```
void VulkanRHI::FStagingManager::ProcessPendingFree(bool bImmediately,bool bFreeToOS)
```

AST · строки 4614–4622

```
4616 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
4617   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanStagingBuffer)
4620 Объявляет — FScopeLock Lock(&StagingLock);
4621 Вызывает ProcessPendingFreeNoLock(bImmediately, bFreeToOS)
```

<a id="sym-1598935"></a>

## VulkanRHI::FDeferredDeletionQueue2::FDeferredDeletionQueue2

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4624 · function

```
VulkanRHI::FDeferredDeletionQueue2::FDeferredDeletionQueue2(FVulkanDevice & InDevice)
```

AST · строки 4624–4627

```
4625 Инициализирует — : Device(InDevice)
4626 Пустое тело функции.
```

<a id="sym-1598936"></a>

## VulkanRHI::FDeferredDeletionQueue2::~FDeferredDeletionQueue2

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4629 · function

```
VulkanRHI::FDeferredDeletionQueue2::~FDeferredDeletionQueue2()
```

AST · строки 4629–4632

```
4631 Вызывает checkf(Entries.Num() == 0, TEXT("There are %d entries remaining in the Deferred Deletion Queue!"), Entries.Num())
```

<a id="sym-1598937"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueGenericResource

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4634 · function

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueGenericResource(EType Type,uint64 Handle)
```

AST · строки 4634–4653

```
4636 Объявляет — FEntry Entry;
4637 Записывает в Entry.StructureType значение Type
4638 Записывает в Entry.FrameNumber значение GVulkanRHIDeletionFrameNumber
4639 Записывает в Entry.Handle значение Handle
4641 Объявляет — FScopeLock ScopeLock(&CS);
4643 Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
4644   Объявляет — FEntry* ExistingEntry = Entries.FindByPredicate([&](const FEntry& InEntry) { return (InEntry.Handle == Entry.Handle) && (InEntry.StructureType == Entry.StructureType); });
4648   Вызывает checkf(ExistingEntry == nullptr, TEXT("Attempt to double-delete resource, FDeferredDeletionQueue2::EType: %d, Handle: %llu"), (int32)Type, Handle)
4651 Вызывает Entries.Add(Entry)
```

<a id="sym-1598938"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueGenericResource::__anoncc15b2c01402

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4645 · function

```
VulkanRHI::FDeferredDeletionQueue2::EnqueueGenericResource::__anoncc15b2c01402(const FEntry& InEntry)
```

Лямбда AST · строки 4645–4647

```
4644 Захват лямбды — [&]
4646 Возвращает (InEntry.Handle == Entry.Handle) && (InEntry.StructureType == Entry.StructureType)
```

<a id="sym-1598939"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueFunc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4655 · function

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueFunc(TUniqueFunction<void (FVulkanDevice &)> && Func)
```

AST · строки 4655–4665

```
4657 Объявляет — FEntry Entry;
4658 Записывает в Entry.StructureType значение EType::Func
4659 Записывает в Entry.FrameNumber значение GVulkanRHIDeletionFrameNumber
4660 Записывает в Entry.Func значение new TUniqueFunction<void(FVulkanDevice&)>(MoveTemp(Func))
4662 Объявляет — FScopeLock ScopeLock(&CS);
4663 Вызывает Entries.Add(Entry)
```

<a id="sym-1598940"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueDeviceAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4667 · function

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueDeviceAllocation(FDeviceMemoryAllocation * DeviceMemoryAllocation)
```

AST · строки 4667–4679

```
4669 Вызывает check(DeviceMemoryAllocation)
4671 Объявляет — FEntry Entry;
4672 Записывает в Entry.StructureType значение EType::DeviceMemoryAllocation
4673 Записывает в Entry.FrameNumber значение GVulkanRHIDeletionFrameNumber
4674 Записывает в Entry.DeviceMemoryAllocation значение DeviceMemoryAllocation
4676 Объявляет — FScopeLock ScopeLock(&CS);
4677 Вызывает Entries.Add(Entry)
```

<a id="sym-1598941"></a>

## VulkanRHI::FDeferredDeletionQueue2::EnqueueResourceAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4681 · function

```
void VulkanRHI::FDeferredDeletionQueue2::EnqueueResourceAllocation(FVulkanAllocation & Allocation)
```

AST · строки 4681–4698

```
4683 Если (!Allocation.HasAllocation())
4685   Завершает вызов без значения
4687 Вызывает Allocation.Disown()
4689 Объявляет — FEntry Entry;
4690 Записывает в Entry.StructureType значение EType::ResourceAllocation
4691 Записывает в Entry.FrameNumber значение GVulkanRHIDeletionFrameNumber
4692 Записывает в Entry.Allocation значение Allocation
4694 Объявляет — FScopeLock ScopeLock(&CS);
4695 Вызывает Entries.Add(Entry)
4697 Вызывает check(!Allocation.HasAllocation())
```

<a id="sym-1598942"></a>

## VulkanRHI::FDeferredDeletionQueue2::ReleaseResources

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4701 · function

```
void VulkanRHI::FDeferredDeletionQueue2::ReleaseResources(bool bDeleteImmediately)
```

AST · строки 4701–4745

```
4703 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
4704   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDeletionQueue)
4707 Если (bDeleteImmediately)
4709   Объявляет — FScopeLock ScopeLock(&CS);
4710   Вызывает ReleaseResourcesImmediately(Entries)
4711   Вызывает Entries.Reset()
4713 Иначе
4715   Объявляет — TArray<FEntry> TempEntries;
4717   Объявляет — FScopeLock ScopeLock(&CS);
4718   Если (GVulkanNumFramesToWaitForResourceDelete)
4720     Вызывает TempEntries.Reserve(Entries.Num()/2)
4721     Цикл — for (int32 Index = Entries.Num() - 1; Index >= 0; --Index)
4723       Объявляет — FEntry& Entry = Entries[Index];
4724       Если (GVulkanRHIDeletionFrameNumber > Entry.FrameNumber + GVulkanNumFramesToWaitForResourceDelete)
4726         Вызывает TempEntries.Add(Entry)
4727         Вызывает Entries.RemoveAtSwap(Index, EAllowShrinking::No)
4731   Иначе
4733     Записывает в TempEntries значение MoveTemp(Entries)
4737   Если (TempEntries.Num())
4739     Вызывает FVulkanDynamicRHI::Get().EnqueueEndOfPipeTask([&Device = Device, Array = MoveTemp(TempEntries)]() { Device.GetDeferredDeletionQueue().ReleaseResourcesImmediately(Array); })
```

<a id="sym-1598943"></a>

## VulkanRHI::FDeferredDeletionQueue2::ReleaseResources::__anoncc15b2c01502

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4740 · function

```
VulkanRHI::FDeferredDeletionQueue2::ReleaseResources::__anoncc15b2c01502()
```

Лямбда AST · строки 4740–4742

```
4739 Захват лямбды — [&Device = Device, Array = MoveTemp(TempEntries)]
4741 Вызывает Device.GetDeferredDeletionQueue().ReleaseResourcesImmediately(Array)
```

<a id="sym-1598944"></a>

## VulkanRHI::FDeferredDeletionQueue2::ReleaseResourcesImmediately

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4747 · function

```
void VulkanRHI::FDeferredDeletionQueue2::ReleaseResourcesImmediately(const TArray<FEntry> & InEntries)
```

AST · строки 4747–4809

```
4749 Объявляет — VkDevice DeviceHandle = Device.GetHandle();
4752 Перебор — for (const FEntry& Entry : InEntries)
4754   Выбор ветви — switch (Entry.StructureType)
4756     Операция — #define VKSWITCH(Type, ...) case EType::Type: __VA_ARGS__; VulkanRHI::vkDestroy##Type(DeviceHandle, (Vk##Type)Entry.Handle, VULKAN_CPU_ALLOCATOR); break
4757     Вызывает VKSWITCH(RenderPass)
4758     Вызывает VKSWITCH(Buffer)
4759     Вызывает VKSWITCH(BufferView)
4760     Вызывает VKSWITCH(Image)
4761     Вызывает VKSWITCH(ImageView)
4762     Вызывает VKSWITCH(Pipeline, DEC_DWORD_STAT(STAT_VulkanNumPSOs))
4763     Вызывает VKSWITCH(PipelineLayout)
4764     Вызывает VKSWITCH(Framebuffer)
4765     Вызывает VKSWITCH(DescriptorSetLayout)
4766     Вызывает VKSWITCH(Sampler)
4767     Вызывает VKSWITCH(Semaphore)
4768     Вызывает VKSWITCH(ShaderModule)
4769     Вызывает VKSWITCH(Event)
4770     Операция — #undef VKSWITCH
4771     Ветка EType::ResourceAllocation
4773       Объявляет — FVulkanAllocation Allocation = Entry.Allocation;
4774       Вызывает Allocation.Own()
4775       Вызывает Device.GetMemoryManager().FreeVulkanAllocation(Allocation, EVulkanFreeFlag_DontDefer)
4776       Выходит из ближайшего цикла или switch — break;
4778     Ветка EType::DeviceMemoryAllocation
4780       Вызывает check(Entry.DeviceMemoryAllocation)
4781       Объявляет — FDeviceMemoryAllocation* DeviceMemoryAllocation = Entry.DeviceMemoryAllocation;
4782       Вызывает Device.GetDeviceMemoryManager().Free(DeviceMemoryAllocation)
4783       Выходит из ближайшего цикла или switch — break;
4785     Ветка EType::AccelerationStructure
4787       Вызывает VulkanDynamicAPI::vkDestroyAccelerationStructureKHR(DeviceHandle, (VkAccelerationStructureKHR)Entry.Handle, VULKAN_CPU_ALLOCATOR)
4788       Выходит из ближайшего цикла или switch — break;
4790     Ветка EType::BindlessHandle
4792       Вызывает check(Device.SupportsBindless())
4793       Объявляет — const FRHIDescriptorHandle& DescriptorHandle = reinterpret_cast<const FRHIDescriptorHandle&>(Entry.Handle);
4794       Вызывает Device.GetBindlessDescriptorManager()->FreeDescriptor(DescriptorHandle)
4795       Выходит из ближайшего цикла или switch — break;
4797     Ветка EType::Func
4799       Вызывает (*Entry.Func)(Device)
4800       Операция — delete Entry.Func
4801       Выходит из ближайшего цикла или switch — break;
4804     Ветка default
4805       Вызывает check(0)
4806       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1598945"></a>

## VulkanRHI::FTempBlockAllocator::FTempBlockAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4813 · function

```
VulkanRHI::FTempBlockAllocator::FTempBlockAllocator(FVulkanDevice & InDevice,uint32 InBlockSize,uint32 InBlockAlignment,VkBufferUsageFlags InBufferUsage)
```

AST · строки 4813–4820

```
4814 Инициализирует — : Device(InDevice) , BlockSize(InBlockSize) , BlockAlignment(InBlockAlignment) , BufferUsage(InBufferUsage)
4819 Записывает в CurrentBlock значение AllocBlock()
```

<a id="sym-1598946"></a>

## VulkanRHI::FTempBlockAllocator::~FTempBlockAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4822 · function

```
VulkanRHI::FTempBlockAllocator::~FTempBlockAllocator()
```

AST · строки 4822–4845

```
4824 Объявляет — auto FreeBlock = [](FVulkanDevice& InDevice, FTempMemoryBlock* Block) { VulkanRHI::vkDestroyBuffer(InDevice.GetHandle(), Block->Buffer, VULKAN_CPU_ALLOCATOR); InDevice.GetMemoryManager().FreeVulkanAllocation(Block->Allocation, VulkanRHI::EVulkanFreeFlag_DontDefer); delete Block; };
4831 Перебор — for (FTempMemoryBlock* Block : AvailableBlocks)
4833   Вызывает FreeBlock(Device, Block)
4835 Вызывает AvailableBlocks.Empty()
4837 Перебор — for (FTempMemoryBlock* Block : BusyBlocks)
4839   Вызывает FreeBlock(Device, Block)
4841 Вызывает BusyBlocks.Empty()
4843 Вызывает FreeBlock(Device, CurrentBlock)
4844 Записывает в CurrentBlock значение nullptr
```

<a id="sym-1598947"></a>

## VulkanRHI::FTempBlockAllocator::~FTempBlockAllocator::__anoncc15b2c01602

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4825 · function

```
VulkanRHI::FTempBlockAllocator::~FTempBlockAllocator::__anoncc15b2c01602(FVulkanDevice& InDevice, FTempMemoryBlock* Block)
```

Лямбда AST · строки 4825–4829

```
4824 Захват лямбды — []
4826 Вызывает VulkanRHI::vkDestroyBuffer(InDevice.GetHandle(), Block->Buffer, VULKAN_CPU_ALLOCATOR)
4827 Вызывает InDevice.GetMemoryManager().FreeVulkanAllocation(Block->Allocation, VulkanRHI::EVulkanFreeFlag_DontDefer)
4828 Операция — delete Block
```

<a id="sym-1598948"></a>

## VulkanRHI::FTempBlockAllocator::AllocBlock

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4847 · function

```
FTempBlockAllocator::FTempMemoryBlock * VulkanRHI::FTempBlockAllocator::AllocBlock()
```

AST · строки 4847–4882

```
4849 Объявляет — FTempMemoryBlock* NewBlock = new FTempMemoryBlock;
4853 Записывает в NewBlock->Buffer значение Device.CreateBuffer(BlockSize, BufferUsage)
4858 Объявляет — const VulkanRHI::EVulkanAllocationFlags AllocFlags = VulkanRHI::EVulkanAllocationFlags::HostVisible | VulkanRHI::EVulkanAllocationFlags::PreferBAR | VulkanRHI::EVulkanAllocationFlags::AutoBind | VulkanRHI::EVulkanAllocationFlags::Dedicated;
4863 Вызывает Device.GetMemoryManager().AllocateBufferMemory(NewBlock->Allocation, NewBlock->Buffer, AllocFlags, TEXT("FTempBlockAllocator"), BlockAlignment)
4866 Вызывает DEC_DWORD_STAT_BY(STAT_VulkanAllocation_BufferOther, NewBlock->Allocation.Size)
4867 Вызывает INC_DWORD_STAT_BY(STAT_VulkanAllocation_TempBlocks, NewBlock->Allocation.Size)
4869 Записывает в NewBlock->MappedPointer значение (uint8*)NewBlock->Allocation.GetMappedPointer(&Device)
4873 Если (VKHasAllFlags(BufferUsage, VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT) && Device.GetOptionalExtensions().HasBufferDeviceAddress)
4875   Объявляет — VkBufferDeviceAddressInfo BufferInfo;
4876   Вызывает ZeroVulkanStruct(BufferInfo, VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO)
4877   Записывает в BufferInfo.buffer значение NewBlock->Buffer
4878   Записывает в NewBlock->BufferAddress значение VulkanRHI::vkGetBufferDeviceAddressKHR(Device.GetHandle(), &BufferInfo)
4881 Возвращает NewBlock
```

<a id="sym-1598949"></a>

## VulkanRHI::FTempBlockAllocator::InternalAlloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4884 · function

```
FTempBlockAllocator::FInternalAlloc VulkanRHI::FTempBlockAllocator::InternalAlloc(uint32 InSize,FVulkanContextCommon * Context)
```

AST · строки 4884–4952

```
4886 Объявляет — const uint32 AlignedSize = Align(InSize, BlockAlignment);
4887 Вызывает checkfSlow(BlockAlignment < BlockSize, TEXT("Requested size of %d (%d aligned) is too large for block size of %d"), InSize, AlignedSize, BlockSize)
4891 Объявляет — FReadScopeLock ScopeLock(RWLock);
4893 Если (!Context || CurrentBlock->SyncPoints.Contains(Context->GetContextSyncPoint()))
4895   Объявляет — const uint32 AllocOffset = CurrentBlock->CurrentOffset.fetch_add(AlignedSize);
4896   Если (AllocOffset + InSize < BlockSize)
4898     Если (!Context)
4900       Операция — CurrentBlock->References++
4903     Возвращает FInternalAlloc{ CurrentBlock, AllocOffset }
4910 Объявляет — FWriteScopeLock ScopeLock(RWLock);
4913 Объявляет — uint32 AllocOffset = CurrentBlock->CurrentOffset.fetch_add(AlignedSize);
4914 Если (AllocOffset + InSize < BlockSize)
4916   Если (Context)
4918     Вызывает CurrentBlock->SyncPoints.AddUnique(Context->GetContextSyncPoint())
4920   Иначе
4922     Операция — CurrentBlock->References++
4924   Возвращает FInternalAlloc{ CurrentBlock, AllocOffset }
4928 Вызывает BusyBlocks.Add(CurrentBlock)
4929 Если (AvailableBlocks.Num())
4931   Записывает в CurrentBlock значение AvailableBlocks.Pop(EAllowShrinking::No)
4933 Иначе
4935   Записывает в CurrentBlock значение AllocBlock()
4938 Если (Context)
4940   Вызывает CurrentBlock->SyncPoints.AddUnique(Context->GetContextSyncPoint())
4942 Иначе
4944   Операция — CurrentBlock->References++
4947 Записывает в AllocOffset значение CurrentBlock->CurrentOffset.fetch_add(AlignedSize)
4948 Вызывает checkSlow(AllocOffset == 0)
4949 Вызывает checkSlow(AllocOffset + InSize < BlockSize)
4950 Возвращает FInternalAlloc{ CurrentBlock, AllocOffset }
```

<a id="sym-1598950"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4954 · function

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,FVulkanContextCommon & Context,VkDescriptorBufferBindingInfoEXT & OutBindingInfo,VkDeviceSize & OutOffset)
```

AST · строки 4954–4963

```
4956 Объявляет — FInternalAlloc Alloc = InternalAlloc(InSize, &Context);
4958 Вызывает ZeroVulkanStruct(OutBindingInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT)
4959 Записывает в OutBindingInfo.address значение Alloc.Block->BufferAddress
4960 Записывает в OutBindingInfo.usage значение BufferUsage
4961 Записывает в OutOffset значение Alloc.Offset
4962 Возвращает Alloc.Block->MappedPointer + Alloc.Offset
```

<a id="sym-1598951"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4965 · function

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,uint32 InAlignment,FVulkanContextCommon * Context,FVulkanAllocation & OutAllocation,VkDescriptorAddressInfoEXT * OutDescriptorAddressInfo)
```

AST · строки 4965–4986

```
4967 Объявляет — const uint32 AlignedSize = Align(InSize, BlockAlignment);
4968 Вызывает checkfSlow(AlignedSize < BlockSize, TEXT("Requested size of %d (%d aligned) is too large for block size of %d"), InSize, AlignedSize, BlockSize)
4970 Объявляет — FInternalAlloc Alloc = InternalAlloc(InSize, Context);
4972 Вызывает OutAllocation.Reference(Alloc.Block->Allocation)
4973 Записывает в OutAllocation.VulkanHandle значение (uint64)Alloc.Block->Buffer
4974 Записывает в OutAllocation.Size значение InSize
4975 Обновляет OutAllocation.Offset операцией += с Alloc.Offset
4976 Записывает в OutAllocation.bTempBlockAllocator значение (Context == nullptr)
4978 Если (OutDescriptorAddressInfo)
4980   Вызывает ZeroVulkanStruct(*OutDescriptorAddressInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT)
4981   Записывает в OutDescriptorAddressInfo->address значение Alloc.Block->BufferAddress + Alloc.Offset
4982   Записывает в OutDescriptorAddressInfo->range значение InSize
4985 Возвращает Alloc.Block->MappedPointer + Alloc.Offset
```

<a id="sym-1598952"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 4988 · function

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,FVulkanContextCommon & Context,VkStridedDeviceAddressRegionKHR * OutStridedDeviceAddressRegion)
```

AST · строки 4988–4999

```
4990 Объявляет — const uint32 AlignedSize = Align(InSize, BlockAlignment);
4991 Вызывает checkfSlow(AlignedSize < BlockSize, TEXT("Requested size of %d (%d aligned) is too large for block size of %d"), InSize, AlignedSize, BlockSize)
4992 Вызывает checkSlow(OutStridedDeviceAddressRegion)
4994 Объявляет — FInternalAlloc Alloc = InternalAlloc(InSize, &Context);
4995 Записывает в OutStridedDeviceAddressRegion->deviceAddress значение Alloc.Block->BufferAddress + Alloc.Offset
4996 Записывает в OutStridedDeviceAddressRegion->size значение InSize
4997 Записывает в OutStridedDeviceAddressRegion->stride значение OutStridedDeviceAddressRegion->size
4998 Возвращает Alloc.Block->MappedPointer + Alloc.Offset
```

<a id="sym-1598953"></a>

## VulkanRHI::FTempBlockAllocator::FreeReference

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5001 · function

```
void VulkanRHI::FTempBlockAllocator::FreeReference(const FVulkanAllocation & InAllocation)
```

AST · строки 5001–5028

```
5003 Объявляет — FReadScopeLock ScopeLock(RWLock);
5005 Если ((InAllocation.VulkanHandle == (uint64)CurrentBlock->Buffer) && (InAllocation.AllocatorIndex == CurrentBlock->Allocation.AllocatorIndex) && (InAllocation.AllocationIndex == CurrentBlock->Allocation.AllocationIndex))
5009   Операция — CurrentBlock->References--
5010   Завершает вызов без значения
5013 Цикл — for (int32 Index = 0; Index < BusyBlocks.Num(); ++Index)
5015   Объявляет — FTempMemoryBlock* Block = BusyBlocks[Index];
5016   Объявляет — FVulkanAllocation& BlockAllocation = Block->Allocation;
5017   Если ((InAllocation.VulkanHandle == (uint64)Block->Buffer) && (InAllocation.AllocatorIndex == BlockAllocation.AllocatorIndex) && (InAllocation.AllocationIndex == BlockAllocation.AllocationIndex))
5021     Вызывает check(Block->References > 0)
5022     Операция — Block->References--
5023     Завершает вызов без значения
5027 Вызывает checkf(false, TEXT("Freed allocation's block was not found in the temp allocator!"))
```

<a id="sym-1598954"></a>

## VulkanRHI::FTempBlockAllocator::UpdateBlocks

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5030 · function

```
void VulkanRHI::FTempBlockAllocator::UpdateBlocks()
```

AST · строки 5030–5060

```
5032 Объявляет — FWriteScopeLock ScopeLock(RWLock);
5034 Цикл — for (int32 Index = BusyBlocks.Num() - 1; Index >= 0; --Index)
5036   Объявляет — FTempMemoryBlock* Block = BusyBlocks[Index];
5038   Объявляет — bool BlockReady = (Block->References == 0);
5040   Если (BlockReady)
5042     Перебор — for (FVulkanSyncPointRef& SyncPoint : Block->SyncPoints)
5044       Если (!SyncPoint->IsComplete())
5046         Записывает в BlockReady значение false
5047         Выходит из ближайшего цикла или switch — break;
5052   Если (BlockReady)
5054     Вызывает Block->SyncPoints.Empty()
5055     Записывает в Block->CurrentOffset значение 0
5056     Вызывает BusyBlocks.RemoveAtSwap(Index, EAllowShrinking::No)
5057     Вызывает AvailableBlocks.Add(Block)
```

<a id="sym-1598955"></a>

## FVulkanCustomMemManager::FVulkanCustomMemManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5075 · function

```
FVulkanCustomMemManager::FVulkanCustomMemManager()
```

AST · строки 5075–5083

```
5077 Записывает в VulkanRHI::GAllocationCallbacks.pUserData значение nullptr
5078 Записывает в VulkanRHI::GAllocationCallbacks.pfnAllocation значение (PFN_vkAllocationFunction)&FVulkanCustomMemManager::Alloc
5079 Записывает в VulkanRHI::GAllocationCallbacks.pfnReallocation значение (PFN_vkReallocationFunction)&FVulkanCustomMemManager::Realloc
5080 Записывает в VulkanRHI::GAllocationCallbacks.pfnFree значение (PFN_vkFreeFunction)&FVulkanCustomMemManager::Free
5081 Записывает в VulkanRHI::GAllocationCallbacks.pfnInternalAllocation значение (PFN_vkInternalAllocationNotification)&FVulkanCustomMemManager::InternalAllocationNotification
5082 Записывает в VulkanRHI::GAllocationCallbacks.pfnInternalFree значение (PFN_vkInternalFreeNotification)&FVulkanCustomMemManager::InternalFreeNotification
```

<a id="sym-1598956"></a>

## FVulkanCustomMemManager::GetType

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5085 · function

```
FVulkanCustomMemManager::FType & FVulkanCustomMemManager::GetType(void * UserData,VkSystemAllocationScope AllocScope)
```

Границы Ctags · строки 5085–5089

```
5087 Вызывает check(AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE)
5088 Возвращает GVulkanInstrumentedMemMgr.Types[AllocScope]
```

<a id="sym-1598957"></a>

## FVulkanCustomMemManager::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5091 · function

```
void * FVulkanCustomMemManager::Alloc(void * UserData,size_t Size,size_t Alignment,VkSystemAllocationScope AllocScope)
```

AST · строки 5091–5104

```
5093 Вызывает check(AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE)
5094 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanDriverMemoryCPU)
5095 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
5097 Объявляет — FScopeLock Lock(&GMemMgrCS);
5098 Объявляет — void* Data = FMemory::Malloc(Size, Alignment);
5099 Объявляет — FType& Type = GetType(UserData, AllocScope);
5100 Записывает в Type.MaxAllocSize значение FMath::Max(Type.MaxAllocSize, Size)
5101 Обновляет Type.UsedMemory операцией += с Size
5102 Вызывает Type.Allocs.Add(Data, Size)
5103 Возвращает Data
```

<a id="sym-1598958"></a>

## FVulkanCustomMemManager::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5106 · function

```
void FVulkanCustomMemManager::Free(void * UserData,void * Mem)
```

AST · строки 5106–5123

```
5108 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanDriverMemoryCPU)
5109 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
5111 Объявляет — FScopeLock Lock(&GMemMgrCS);
5112 Вызывает FMemory::Free(Mem)
5113 Цикл — for (int32 Index = 0; Index < GVulkanInstrumentedMemMgr.Types.Num(); ++Index)
5115   Объявляет — FType& Type = GVulkanInstrumentedMemMgr.Types[Index];
5116   Объявляет — size_t* Found = Type.Allocs.Find(Mem);
5117   Если (Found)
5119     Обновляет Type.UsedMemory операцией -= с *Found
5120     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1598959"></a>

## FVulkanCustomMemManager::Realloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5125 · function

```
void * FVulkanCustomMemManager::Realloc(void * UserData,void * Original,size_t Size,size_t Alignment,VkSystemAllocationScope AllocScope)
```

AST · строки 5125–5140

```
5127 Вызывает check(AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE)
5128 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanDriverMemoryCPU)
5129 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
5131 Объявляет — FScopeLock Lock(&GMemMgrCS);
5132 Объявляет — void* Data = FMemory::Realloc(Original, Size, Alignment);
5133 Объявляет — FType& Type = GetType(UserData, AllocScope);
5134 Объявляет — size_t OldSize = Original ? Type.Allocs.FindAndRemoveChecked(Original) : 0;
5135 Обновляет Type.UsedMemory операцией -= с OldSize
5136 Вызывает Type.Allocs.Add(Data, Size)
5137 Обновляет Type.UsedMemory операцией += с Size
5138 Записывает в Type.MaxAllocSize значение FMath::Max(Type.MaxAllocSize, Size)
5139 Возвращает Data
```

<a id="sym-1598960"></a>

## FVulkanCustomMemManager::InternalAllocationNotification

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5142 · function

```
void FVulkanCustomMemManager::InternalAllocationNotification(void * UserData,size_t Size,VkInternalAllocationType AllocationType,VkSystemAllocationScope AllocScope)
```

Передаёт управление check с аргументами AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE. Сам вызов записан как отдельная инструкция.

AST · строки 5142–5145

```
5144 Вызывает check(AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE)
```

<a id="sym-1598961"></a>

## FVulkanCustomMemManager::InternalFreeNotification

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5147 · function

```
void FVulkanCustomMemManager::InternalFreeNotification(void * UserData,size_t Size,VkInternalAllocationType AllocationType,VkSystemAllocationScope AllocScope)
```

Передаёт управление check с аргументами AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE. Сам вызов записан как отдельная инструкция.

AST · строки 5147–5150

```
5149 Вызывает check(AllocScope < VK_SYSTEM_ALLOCATION_SCOPE_RANGE_SIZE)
```

<a id="sym-1598962"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5154 · function

```
VkResult VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromProperties(uint32 TypeBits,VkMemoryPropertyFlags Properties,uint32 * OutTypeIndex)
```

Границы Ctags · строки 5154–5174

```
5158 Цикл — for (uint32 i = 0; i < MemoryProperties.memoryTypeCount && TypeBits; i++)
5160   Если ((TypeBits & 1) == 1)
5163     Если ((MemoryProperties.memoryTypes[i].propertyFlags & Properties) == Properties)
5165       Записывает в *OutTypeIndex значение i
5166       Возвращает VK_SUCCESS
5169   Обновляет TypeBits операцией >>= с 1
5173 Возвращает VK_ERROR_FEATURE_NOT_PRESENT
```

<a id="sym-1598963"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromPropertiesExcluding

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5176 · function

```
VkResult VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromPropertiesExcluding(uint32 TypeBits,VkMemoryPropertyFlags Properties,uint32 ExcludeTypeIndex,uint32 * OutTypeIndex)
```

Границы Ctags · строки 5176–5195

```
5179 Цикл — for (uint32 i = 0; i < MemoryProperties.memoryTypeCount && TypeBits; i++)
5181   Если ((TypeBits & 1) == 1)
5184     Если ((MemoryProperties.memoryTypes[i].propertyFlags & Properties) == Properties && ExcludeTypeIndex != i)
5186       Записывает в *OutTypeIndex значение i
5187       Возвращает VK_SUCCESS
5190   Обновляет TypeBits операцией >>= с 1
5194 Возвращает VK_ERROR_FEATURE_NOT_PRESENT
```

<a id="sym-1598964"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5197 · function

```
const VkPhysicalDeviceMemoryProperties & VulkanRHI::FDeviceMemoryManager::GetMemoryProperties() const
```

Границы Ctags · строки 5197–5200

```
5199 Возвращает MemoryProperties
```

<a id="sym-1598965"></a>

## FVulkanMemoryAllocator::FVulkanMemoryAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5206 · function

```
FVulkanMemoryAllocator::FVulkanMemoryAllocator(FVulkanDevice & InDevice)
```

AST · строки 5206–5206

```
5206 Инициализирует — : Device(InDevice), MemoryManager(InDevice.GetMemoryManager())
5206 Пустое тело функции.
```

<a id="sym-1598966"></a>

## FVulkanMemoryAllocator::~FVulkanMemoryAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5207 · function

```
FVulkanMemoryAllocator::~FVulkanMemoryAllocator()
```

AST · строки 5207–5207

```
5207 Пустое тело функции.
```

<a id="sym-1598967"></a>

## FVulkanMemoryAllocator::AllocateImageMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5209 · function

```
VkResult FVulkanMemoryAllocator::AllocateImageMemory(VkImage Image,VkMemoryPropertyFlags Flags,bool bForceDedicatedAllocation,AllocHandle * OutAllocHandle)
```

AST · строки 5209–5228

```
5211 Объявляет — const VulkanRHI::EVulkanAllocationMetaType MetaType = VulkanRHI::EVulkanAllocationMetaImageOther;
5214 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = new VulkanRHI::FVulkanAllocation();
5215 Если (Device.GetMemoryManager().AllocateDedicatedImageMemory(*Allocation, nullptr, Image, Flags, MetaType, false, bForceDedicatedAllocation, __FILE__, __LINE__))
5217   Записывает в (*OutAllocHandle) значение Allocation
5218   Возвращает VK_SUCCESS
5220 Иначе
5222   Операция — delete Allocation
5223   Записывает в (*OutAllocHandle) значение nullptr
5225   Объявляет — const bool bIsHostMemory = VKHasAnyFlags(Flags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT);
5226   Возвращает bIsHostMemory ? VK_ERROR_OUT_OF_HOST_MEMORY : VK_ERROR_OUT_OF_DEVICE_MEMORY
```

<a id="sym-1598968"></a>

## FVulkanMemoryAllocator::AllocateBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5230 · function

```
VkResult FVulkanMemoryAllocator::AllocateBufferMemory(VkBuffer Buffer,VkMemoryPropertyFlags Flags,bool bForceDedicatedAllocation,AllocHandle * OutAllocHandle)
```

AST · строки 5230–5268

```
5232 Объявляет — VulkanRHI::EVulkanAllocationFlags UEAllocFlags = VulkanRHI::EVulkanAllocationFlags::None;
5234 Объявляет — const bool bIsHostMemory = VKHasAnyFlags(Flags, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT);
5235 Если (bIsHostMemory)
5237   Обновляет UEAllocFlags операцией |= с VulkanRHI::EVulkanAllocationFlags::HostVisible
5239 Если (VKHasAnyFlags(Flags, VK_MEMORY_PROPERTY_HOST_CACHED_BIT))
5241   Обновляет UEAllocFlags операцией |= с VulkanRHI::EVulkanAllocationFlags::HostCached
5243 Если (VKHasAnyFlags(Flags, VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT))
5245   Обновляет UEAllocFlags операцией |= с VulkanRHI::EVulkanAllocationFlags::Memoryless
5247 Если (VKHasAnyFlags(Flags, VK_MEMORY_PROPERTY_PROTECTED_BIT))
5249   Обновляет UEAllocFlags операцией |= с VulkanRHI::EVulkanAllocationFlags::Protected
5251 Если (bForceDedicatedAllocation)
5253   Обновляет UEAllocFlags операцией |= с VulkanRHI::EVulkanAllocationFlags::Dedicated
5256 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = new VulkanRHI::FVulkanAllocation();
5257 Если (MemoryManager.AllocateBufferMemory(*Allocation, Buffer, UEAllocFlags, TEXT("External")))
5259   Записывает в (*OutAllocHandle) значение Allocation
5260   Возвращает VK_SUCCESS
5262 Иначе
5264   Операция — delete Allocation
5265   Записывает в (*OutAllocHandle) значение nullptr
5266   Возвращает bIsHostMemory ? VK_ERROR_OUT_OF_HOST_MEMORY : VK_ERROR_OUT_OF_DEVICE_MEMORY
```

<a id="sym-1598969"></a>

## FVulkanMemoryAllocator::FreeMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5270 · function

```
void FVulkanMemoryAllocator::FreeMemory(const AllocHandle & AllocHandle)
```

AST · строки 5270–5275

```
5272 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = reinterpret_cast<VulkanRHI::FVulkanAllocation*>(AllocHandle);
5273 Вызывает Allocation->Free(Device)
5274 Операция — delete Allocation
```

<a id="sym-1598970"></a>

## FVulkanMemoryAllocator::GetAllocInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5277 · function

```
FVulkanRHIAllocationInfo FVulkanMemoryAllocator::GetAllocInfo(const AllocHandle & AllocHandle)
```

AST · строки 5277–5286

```
5279 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = reinterpret_cast<VulkanRHI::FVulkanAllocation*>(AllocHandle);
5280 Объявляет — FVulkanRHIAllocationInfo Info;
5281 Записывает в Info.Handle значение Allocation->GetDeviceMemoryHandle(&Device)
5282 Записывает в Info.Offset значение Allocation->Offset
5283 Записывает в Info.Size значение Allocation->Size
5284 Записывает в Info.Flags значение Allocation->GetMemoryPropertyFlags(&Device)
5285 Возвращает Info
```

<a id="sym-1598971"></a>

## FVulkanMemoryAllocator::MapMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5288 · function

```
void * FVulkanMemoryAllocator::MapMemory(const AllocHandle & AllocHandle)
```

AST · строки 5288–5292

```
5290 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = reinterpret_cast<VulkanRHI::FVulkanAllocation*>(AllocHandle);
5291 Возвращает Allocation->GetMappedPointer(&Device)
```

<a id="sym-1598972"></a>

## FVulkanMemoryAllocator::UnmapMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5294 · function

```
void FVulkanMemoryAllocator::UnmapMemory(const AllocHandle & AllocHandle)
```

AST · строки 5294–5298

```
5295 Пустое тело функции.
```

<a id="sym-1598973"></a>

## FVulkanMemoryAllocator::FlushMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5300 · function

```
void FVulkanMemoryAllocator::FlushMemory(const AllocHandle & AllocHandle,VkDeviceSize Offset,VkDeviceSize Size)
```

AST · строки 5300–5315

```
5302 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = reinterpret_cast<VulkanRHI::FVulkanAllocation*>(AllocHandle);
5303 Если (Size == VK_WHOLE_SIZE)
5305   Вызывает check(Offset < Allocation->Size)
5306   Записывает в Size значение Allocation->Size - Offset
5308 Иначе
5310   Вызывает checkf(Offset + Size <= Allocation->Size, TEXT("Flushing memory beyond the allocation size."))
5312 Объявляет — VulkanRHI::FVulkanSubresourceAllocator* Allocator = Allocation->GetSubresourceAllocator(&Device);
5313 Обновляет Offset операцией += с Allocation->Offset
5314 Вызывает Allocator->Flush(Offset, Size)
```

<a id="sym-1598974"></a>

## FVulkanMemoryAllocator::InvalidateMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5317 · function

```
void FVulkanMemoryAllocator::InvalidateMemory(const AllocHandle & AllocHandle,VkDeviceSize Offset,VkDeviceSize Size)
```

AST · строки 5317–5332

```
5319 Объявляет — VulkanRHI::FVulkanAllocation* Allocation = reinterpret_cast<VulkanRHI::FVulkanAllocation*>(AllocHandle);
5320 Если (Size == VK_WHOLE_SIZE)
5322   Вызывает check(Offset < Allocation->Size)
5323   Записывает в Size значение Allocation->Size - Offset
5325 Иначе
5327   Вызывает checkf(Offset + Size <= Allocation->Size, TEXT("Invalidating memory beyond the allocation size."))
5329 Объявляет — VulkanRHI::FVulkanSubresourceAllocator* Allocator = Allocation->GetSubresourceAllocator(&Device);
5330 Обновляет Offset операцией += с Allocation->Offset
5331 Вызывает Allocator->Invalidate(Offset, Size)
```

<a id="sym-1598975"></a>

## FVulkanMemoryAllocator::GetMemoryStats

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5334 · function

```
FRHIMemoryStats FVulkanMemoryAllocator::GetMemoryStats()
```

AST · строки 5334–5337

```
5336 Возвращает Device.GetDeviceMemoryManager().GetRHIMemoryStats()
```

<a id="sym-1598976"></a>

## FVulkanDynamicRHI::RHIGetVulkanMemoryAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.cpp, строка 5345 · function

```
IVulkanMemoryAllocator * FVulkanDynamicRHI::RHIGetVulkanMemoryAllocator()
```

AST · строки 5345–5348

```
5347 Возвращает new FVulkanMemoryAllocator(*Device)
```

<a id="sym-1598977"></a>

## TVulkanTrackBase::CollectAll

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 57 · function

```
uint32 TVulkanTrackBase::CollectAll(Callback CB)
```

AST · строки 57–68

```
59 Объявляет — uint32 Count = 0;
60 Объявляет — FScopeLock L(&Lock);
61 Объявляет — TArray<Type*> Temp;
62 Перебор — for(Type* Object : Objects)
64   Вызывает Object->DumpMemory(CB)
65   Операция — Count++
67 Возвращает Count
```

<a id="sym-1598978"></a>

## TVulkanTrackBase::Add

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 69 · function

```
void TVulkanTrackBase::Add(Type * Object)
```

AST · строки 69–74

```
71 Объявляет — FScopeLock L(&Lock);
72 Вызывает Objects.Add(Object)
```

<a id="sym-1598979"></a>

## TVulkanTrackBase::Remove

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 75 · function

```
void TVulkanTrackBase::Remove(Type * Object)
```

AST · строки 75–79

```
77 Объявляет — FScopeLock L(&Lock);
78 Вызывает Objects.Remove(Object)
```

<a id="sym-1598980"></a>

## FVulkanEvictable::CanMove

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 106 · function

```
bool FVulkanEvictable::CanMove() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1598981"></a>

## FVulkanEvictable::CanEvict

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 107 · function

```
bool FVulkanEvictable::CanEvict() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-1598982"></a>

## FVulkanEvictable::Evict

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 108 · function

```
void FVulkanEvictable::Evict(FVulkanDevice & Device,const FVulkanContextArray & Contexts)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает checkNoEntry()
```

<a id="sym-1598983"></a>

## FVulkanEvictable::Move

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 109 · function

```
void FVulkanEvictable::Move(FVulkanDevice & Device,const FVulkanContextArray & Contexts,VulkanRHI::FVulkanAllocation & Allocation)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает checkNoEntry()
```

<a id="sym-1598984"></a>

## FVulkanEvictable::GetEvictableTexture

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 110 · function

```
FVulkanTexture * FVulkanEvictable::GetEvictableTexture()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–110

```
110 Возвращает nullptr
```

<a id="sym-1598985"></a>

## FVulkanTrackInfo::FVulkanTrackInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 116 · prototype

```
FVulkanTrackInfo::FVulkanTrackInfo()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598775)

<a id="sym-1598986"></a>

## VulkanRHI::FDeviceMemoryAllocation::FDeviceMemoryAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 173 · function

```
VulkanRHI::FDeviceMemoryAllocation::FDeviceMemoryAllocation()
```

AST · строки 173–185

```
174 Инициализирует — : Size(0) , DeviceHandle(VK_NULL_HANDLE) , Handle(VK_NULL_HANDLE) , MappedPointer(nullptr) , MemoryTypeIndex(0) , bCanBeMapped(0) , bIsCoherent(0) , bIsCached(0) , bFreedBySystem(false) , bDedicatedMemory(0)
184 Пустое тело функции.
```

<a id="sym-1598987"></a>

## VulkanRHI::FDeviceMemoryAllocation::Map

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 187 · prototype

```
void * VulkanRHI::FDeviceMemoryAllocation::Map(VkDeviceSize Size,VkDeviceSize Offset)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598808)

<a id="sym-1598988"></a>

## VulkanRHI::FDeviceMemoryAllocation::Unmap

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 188 · prototype

```
void VulkanRHI::FDeviceMemoryAllocation::Unmap()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598809)

<a id="sym-1598989"></a>

## VulkanRHI::FDeviceMemoryAllocation::CanBeMapped

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 190 · function

```
bool VulkanRHI::FDeviceMemoryAllocation::CanBeMapped() const
```

Результат определяет оператор != для левого операнда bCanBeMapped и правого операнда 0.

AST · строки 190–193

```
192 Возвращает bCanBeMapped != 0
```

<a id="sym-1598990"></a>

## VulkanRHI::FDeviceMemoryAllocation::IsMapped

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 195 · function

```
bool VulkanRHI::FDeviceMemoryAllocation::IsMapped() const
```

AST · строки 195–198

```
197 Возвращает !!MappedPointer
```

<a id="sym-1598991"></a>

## VulkanRHI::FDeviceMemoryAllocation::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 200 · function

```
void * VulkanRHI::FDeviceMemoryAllocation::GetMappedPointer()
```

AST · строки 200–204

```
202 Вызывает check(IsMapped())
203 Возвращает MappedPointer
```

<a id="sym-1598992"></a>

## VulkanRHI::FDeviceMemoryAllocation::IsCoherent

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 206 · function

```
bool VulkanRHI::FDeviceMemoryAllocation::IsCoherent() const
```

Результат определяет оператор != для левого операнда bIsCoherent и правого операнда 0.

AST · строки 206–209

```
208 Возвращает bIsCoherent != 0
```

<a id="sym-1598993"></a>

## VulkanRHI::FDeviceMemoryAllocation::FlushMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 211 · prototype

```
void VulkanRHI::FDeviceMemoryAllocation::FlushMappedMemory(VkDeviceSize InOffset,VkDeviceSize InSize)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598810)

<a id="sym-1598994"></a>

## VulkanRHI::FDeviceMemoryAllocation::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 212 · prototype

```
void VulkanRHI::FDeviceMemoryAllocation::InvalidateMappedMemory(VkDeviceSize InOffset,VkDeviceSize InSize)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598811)

<a id="sym-1598995"></a>

## VulkanRHI::FDeviceMemoryAllocation::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 214 · function

```
VkDeviceMemory VulkanRHI::FDeviceMemoryAllocation::GetHandle() const
```

AST · строки 214–217

```
216 Возвращает Handle
```

<a id="sym-1598996"></a>

## VulkanRHI::FDeviceMemoryAllocation::GetSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 219 · function

```
VkDeviceSize VulkanRHI::FDeviceMemoryAllocation::GetSize() const
```

AST · строки 219–222

```
221 Возвращает Size
```

<a id="sym-1598997"></a>

## VulkanRHI::FDeviceMemoryAllocation::GetMemoryTypeIndex

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 224 · function

```
uint32 VulkanRHI::FDeviceMemoryAllocation::GetMemoryTypeIndex() const
```

AST · строки 224–227

```
226 Возвращает MemoryTypeIndex
```

<a id="sym-1598998"></a>

## VulkanRHI::FDeviceMemoryAllocation::~FDeviceMemoryAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 246 · prototype

```
VulkanRHI::FDeviceMemoryAllocation::~FDeviceMemoryAllocation()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598807)

<a id="sym-1598999"></a>

## VulkanRHI::FDeviceMemoryBlockKey::operator ==

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 256 · function

```
bool VulkanRHI::FDeviceMemoryBlockKey::operator ==(const FDeviceMemoryBlockKey & Other) const
```

AST · строки 256–259

```
258 Возвращает MemoryTypeIndex == Other.MemoryTypeIndex && BlockSize == Other.BlockSize
```

<a id="sym-1599000"></a>

## VulkanRHI::GetTypeHash

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 262 · function

```
uint32 VulkanRHI::GetTypeHash(const FDeviceMemoryBlockKey & BlockKey)
```

AST · строки 262–265

```
264 Возвращает HashCombine(FCrc::TypeCrc32(BlockKey.MemoryTypeIndex), FCrc::TypeCrc32(BlockKey.BlockSize))
```

