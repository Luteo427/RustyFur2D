# Записи 1952001–1953000

[По модулям](README.md) · [Предыдущий том](symbols-1952.md) · [Следующий том](symbols-1954.md)

<a id="sym-1952001"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3584 · function

```
PhysicalDevice & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator =(PhysicalDevice && rhs)
```

Границы Ctags · строки 3584–3592

```
3586 Если ( this != &rhs )
3588   Вызывает std::swap( m_physicalDevice, rhs.m_physicalDevice )
3589   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
3591 Возвращает *this
```

<a id="sym-1952002"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3594 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator *() const
```

Границы Ctags · строки 3594–3597

```
3596 Возвращает m_physicalDevice
```

<a id="sym-1952003"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3599 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator *() const
```

Возвращает результат std::move с аргументами  m_physicalDevice . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3599–3602

```
3601 Возвращает std::move( m_physicalDevice )
```

<a id="sym-1952004"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator VULKAN_HPP_NAMESPACE::PhysicalDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3604 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::operator VULKAN_HPP_NAMESPACE::PhysicalDevice() const
```

Границы Ctags · строки 3604–3607

```
3606 Возвращает m_physicalDevice
```

<a id="sym-1952005"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3609 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::clear()
```

Границы Ctags · строки 3609–3613

```
3611 Записывает в m_physicalDevice значение nullptr
3612 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952006"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3615 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::release()
```

AST · строки 3615–3619

```
3617 Записывает в m_dispatcher значение nullptr
3618 Возвращает exchange( m_physicalDevice, nullptr )
```

<a id="sym-1952007"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3621 · function

```
detail::InstanceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDispatcher() const
```

AST · строки 3621–3625

```
3623 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
3624 Возвращает m_dispatcher
```

<a id="sym-1952008"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3627 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::swap(PhysicalDevice & rhs)
```

AST · строки 3627–3631

```
3629 Вызывает std::swap( m_physicalDevice, rhs.m_physicalDevice )
3630 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952009"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3637 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceFeatures VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFeatures, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFeatures.html
```

<a id="sym-1952010"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3641 · prototype

```
VULKAN_HPP_NODISCARD FormatProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties(Format format) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFormatProperties, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFormatProperties.html
```

<a id="sym-1952011"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3650 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceProperties, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceProperties.html
```

<a id="sym-1952012"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3654 · prototype

```
VULKAN_HPP_NODISCARD std::vector<QueueFamilyProperties> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceQueueFamilyProperties, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceQueueFamilyProperties.html
```

<a id="sym-1952013"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3658 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceMemoryProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceMemoryProperties, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceMemoryProperties.html
```

<a id="sym-1952014"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::createDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3662 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Device>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::createDevice(DeviceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952015"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3668 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<ExtensionProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceExtensionProperties(Optional<const std::string> layerName VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952016"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceLayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3672 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<LayerProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceLayerProperties() const
```

Комментарий исходника

```
wrapper function for command vkEnumerateDeviceLayerProperties, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkEnumerateDeviceLayerProperties.html
```

<a id="sym-1952017"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3677 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageFormatProperties> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties(Format format,ImageType type,SampleCountFlagBits samples,ImageUsageFlags usage,ImageTiling tiling) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952018"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3683 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceFeatures2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFeatures2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFeatures2.html
```

<a id="sym-1952019"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3688 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFeatures2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFeatures2.html
```

<a id="sym-1952020"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3692 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceProperties2.html
```

<a id="sym-1952021"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3697 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceProperties2.html
```

<a id="sym-1952022"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3701 · prototype

```
VULKAN_HPP_NODISCARD FormatProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2(Format format) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFormatProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFormatProperties2.html
```

<a id="sym-1952023"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3706 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2(Format format) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFormatProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFormatProperties2.html
```

<a id="sym-1952024"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3710 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2(const PhysicalDeviceImageFormatInfo2 * pImageFormatInfo,ImageFormatProperties2 * pImageFormatProperties) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceImageFormatProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceImageFormatProperties2.html
```

<a id="sym-1952025"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3716 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ImageFormatProperties2>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952026"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3722 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952027"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3726 · prototype

```
VULKAN_HPP_NODISCARD std::vector<QueueFamilyProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceQueueFamilyProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceQueueFamilyProperties2.html
```

<a id="sym-1952028"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3731 · prototype

```
VULKAN_HPP_NODISCARD std::vector<StructureChain> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceQueueFamilyProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceQueueFamilyProperties2.html
```

<a id="sym-1952029"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3735 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceMemoryProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceMemoryProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceMemoryProperties2.html
```

<a id="sym-1952030"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3740 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceMemoryProperties2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceMemoryProperties2.html
```

<a id="sym-1952031"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3745 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageFormatProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2(const PhysicalDeviceSparseImageFormatInfo2 & formatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952032"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3750 · prototype

```
VULKAN_HPP_NODISCARD ExternalBufferProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferProperties(const PhysicalDeviceExternalBufferInfo & externalBufferInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952033"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFenceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3755 · prototype

```
VULKAN_HPP_NODISCARD ExternalFenceProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFenceProperties(const PhysicalDeviceExternalFenceInfo & externalFenceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952034"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3760 · prototype

```
VULKAN_HPP_NODISCARD ExternalSemaphoreProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphoreProperties(const PhysicalDeviceExternalSemaphoreInfo & externalSemaphoreInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952035"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3766 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PhysicalDeviceToolProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolProperties() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceToolProperties, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceToolProperties.html
```

<a id="sym-1952036"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3772 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Bool32>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceSupportKHR(uint32_t queueFamilyIndex,VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceSurfaceSupportKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceSurfaceSupportKHR.html
```

<a id="sym-1952037"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3777 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SurfaceCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilitiesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceSurfaceCapabilitiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceSurfaceCapabilitiesKHR.html
```

<a id="sym-1952038"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getPresentRectanglesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3793 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Rect2D>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getPresentRectanglesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDevicePresentRectanglesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDevicePresentRectanglesKHR.html
```

<a id="sym-1952039"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3799 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayPropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPropertiesKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceDisplayPropertiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceDisplayPropertiesKHR.html
```

<a id="sym-1952040"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlanePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3803 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayPlanePropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlanePropertiesKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceDisplayPlanePropertiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceDisplayPlanePropertiesKHR.html
```

<a id="sym-1952041"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneSupportedDisplaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3807 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneSupportedDisplaysKHR(uint32_t planeIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetDisplayPlaneSupportedDisplaysKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDisplayPlaneSupportedDisplaysKHR.html
```

<a id="sym-1952042"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXlibPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3814 · prototype

```
VULKAN_HPP_NODISCARD Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXlibPresentationSupportKHR(uint32_t queueFamilyIndex,Display & dpy,VisualID visualID) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceXlibPresentationSupportKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceXlibPresentationSupportKHR.html
```

<a id="sym-1952043"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXcbPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3822 · prototype

```
VULKAN_HPP_NODISCARD Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getXcbPresentationSupportKHR(uint32_t queueFamilyIndex,xcb_connection_t & connection,xcb_visualid_t visual_id) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceXcbPresentationSupportKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceXcbPresentationSupportKHR.html
```

<a id="sym-1952044"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWaylandPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3832 · prototype

```
VULKAN_HPP_NODISCARD Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWaylandPresentationSupportKHR(uint32_t queueFamilyIndex,struct wl_display & display) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceWaylandPresentationSupportKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceWaylandPresentationSupportKHR.html
```

<a id="sym-1952045"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWin32PresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3840 · prototype

```
VULKAN_HPP_NODISCARD Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWin32PresentationSupportKHR(uint32_t queueFamilyIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceWin32PresentationSupportKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceWin32PresentationSupportKHR.html
```

<a id="sym-1952046"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3847 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR(const VideoProfileInfoKHR * pVideoProfile,VideoCapabilitiesKHR * pCapabilities) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceVideoCapabilitiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceVideoCapabilitiesKHR.html
```

<a id="sym-1952047"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3852 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<VideoCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR(const VideoProfileInfoKHR & videoProfile) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceVideoCapabilitiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceVideoCapabilitiesKHR.html
```

<a id="sym-1952048"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3857 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoCapabilitiesKHR(const VideoProfileInfoKHR & videoProfile) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceVideoCapabilitiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceVideoCapabilitiesKHR.html
```

<a id="sym-1952049"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3862 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<VideoFormatPropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR(const PhysicalDeviceVideoFormatInfoKHR & videoFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952050"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3868 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<StructureChain>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoFormatPropertiesKHR(const PhysicalDeviceVideoFormatInfoKHR & videoFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952051"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3886 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceFeatures2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFeatures2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFeatures2KHR.html
```

<a id="sym-1952052"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3891 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFeatures2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFeatures2KHR.html
```

<a id="sym-1952053"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3895 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceProperties2KHR.html
```

<a id="sym-1952054"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3900 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceProperties2KHR.html
```

<a id="sym-1952055"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3904 · prototype

```
VULKAN_HPP_NODISCARD FormatProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR(Format format) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFormatProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFormatProperties2KHR.html
```

<a id="sym-1952056"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3909 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2KHR(Format format) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFormatProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFormatProperties2KHR.html
```

<a id="sym-1952057"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3913 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR(const PhysicalDeviceImageFormatInfo2 * pImageFormatInfo,ImageFormatProperties2 * pImageFormatProperties) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceImageFormatProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceImageFormatProperties2KHR.html
```

<a id="sym-1952058"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3919 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ImageFormatProperties2>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952059"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3925 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2KHR(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952060"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3929 · prototype

```
VULKAN_HPP_NODISCARD std::vector<QueueFamilyProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceQueueFamilyProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceQueueFamilyProperties2KHR.html
```

<a id="sym-1952061"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3934 · prototype

```
VULKAN_HPP_NODISCARD std::vector<StructureChain> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceQueueFamilyProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceQueueFamilyProperties2KHR.html
```

<a id="sym-1952062"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3938 · prototype

```
VULKAN_HPP_NODISCARD PhysicalDeviceMemoryProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceMemoryProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceMemoryProperties2KHR.html
```

<a id="sym-1952063"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3943 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceMemoryProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceMemoryProperties2KHR.html
```

<a id="sym-1952064"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3948 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageFormatProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2KHR(const PhysicalDeviceSparseImageFormatInfo2 & formatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952065"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3955 · prototype

```
VULKAN_HPP_NODISCARD ExternalBufferProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferPropertiesKHR(const PhysicalDeviceExternalBufferInfo & externalBufferInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952066"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphorePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3962 · prototype

```
VULKAN_HPP_NODISCARD ExternalSemaphoreProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphorePropertiesKHR(const PhysicalDeviceExternalSemaphoreInfo & externalSemaphoreInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952067"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireXlibDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3968 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireXlibDisplayEXT(Display & dpy,VULKAN_HPP_NAMESPACE::DisplayKHR display) const
```

Комментарий исходника

```
wrapper function for command vkAcquireXlibDisplayEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkAcquireXlibDisplayEXT.html
```

<a id="sym-1952068"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getRandROutputDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3972 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DisplayKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getRandROutputDisplayEXT(Display & dpy,RROutput rrOutput) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952069"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3979 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SurfaceCapabilities2EXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2EXT(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceSurfaceCapabilities2EXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceSurfaceCapabilities2EXT.html
```

<a id="sym-1952070"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFencePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3986 · prototype

```
VULKAN_HPP_NODISCARD ExternalFenceProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFencePropertiesKHR(const PhysicalDeviceExternalFenceInfo & externalFenceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952071"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceQueryCountersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3993 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<std::vector<PerformanceCounterKHR>,std::vector<PerformanceCounterDescriptionKHR>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceQueryCountersKHR(uint32_t queueFamilyIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952072"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyPerformanceQueryPassesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 3998 · prototype

```
VULKAN_HPP_NODISCARD uint32_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyPerformanceQueryPassesKHR(const QueryPoolPerformanceCreateInfoKHR & performanceQueryCreateInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952073"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4004 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR(const PhysicalDeviceSurfaceInfo2KHR * pSurfaceInfo,SurfaceCapabilities2KHR * pSurfaceCapabilities) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceSurfaceCapabilities2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceSurfaceCapabilities2KHR.html
```

<a id="sym-1952074"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4010 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SurfaceCapabilities2KHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952075"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4016 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceCapabilities2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952076"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4021 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<SurfaceFormat2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952077"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4027 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<StructureChain>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfaceFormats2KHR(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952078"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4033 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayProperties2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceDisplayProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceDisplayProperties2KHR.html
```

<a id="sym-1952079"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4037 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayPlaneProperties2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneProperties2KHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceDisplayPlaneProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceDisplayPlaneProperties2KHR.html
```

<a id="sym-1952080"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4042 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DisplayPlaneCapabilities2KHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDisplayPlaneCapabilities2KHR(const DisplayPlaneInfo2KHR & displayPlaneInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952081"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDescriptorSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4048 · prototype

```
VULKAN_HPP_NODISCARD DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDescriptorSizeEXT(DescriptorType descriptorType) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceDescriptorSizeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceDescriptorSizeEXT.html
```

<a id="sym-1952082"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMultisamplePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4054 · prototype

```
VULKAN_HPP_NODISCARD MultisamplePropertiesEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMultisamplePropertiesEXT(SampleCountFlagBits samples) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceMultisamplePropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceMultisamplePropertiesEXT.html
```

<a id="sym-1952083"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4060 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<TimeDomainKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsEXT() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceCalibrateableTimeDomainsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCalibrateableTimeDomainsEXT.html
```

<a id="sym-1952084"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFragmentShadingRatesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4066 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PhysicalDeviceFragmentShadingRateKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFragmentShadingRatesKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceFragmentShadingRatesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceFragmentShadingRatesKHR.html
```

<a id="sym-1952085"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4072 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PhysicalDeviceToolProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolPropertiesEXT() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceToolPropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceToolPropertiesEXT.html
```

<a id="sym-1952086"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4078 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<CooperativeMatrixPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesNV() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceCooperativeMatrixPropertiesNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCooperativeMatrixPropertiesNV.html
```

<a id="sym-1952087"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSupportedFramebufferMixedSamplesCombinationsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4085 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<FramebufferMixedSamplesCombinationNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSupportedFramebufferMixedSamplesCombinationsNV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952088"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfacePresentModes2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4093 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PresentModeKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSurfacePresentModes2EXT(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952089"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireDrmDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4099 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::acquireDrmDisplayEXT(int32_t drmFd,VULKAN_HPP_NAMESPACE::DisplayKHR display) const
```

Комментарий исходника

```
wrapper function for command vkAcquireDrmDisplayEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkAcquireDrmDisplayEXT.html
```

<a id="sym-1952090"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDrmDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4102 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DisplayKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDrmDisplayEXT(int32_t drmFd,uint32_t connectorId) const
```

Комментарий исходника

```
wrapper function for command vkGetDrmDisplayEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDrmDisplayEXT.html
```

<a id="sym-1952091"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4110 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR(const PhysicalDeviceVideoEncodeQualityLevelInfoKHR * pQualityLevelInfo,VideoEncodeQualityLevelPropertiesKHR * pQualityLevelProperties) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952092"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4116 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<VideoEncodeQualityLevelPropertiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR(const PhysicalDeviceVideoEncodeQualityLevelInfoKHR & qualityLevelInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952093"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4122 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getVideoEncodeQualityLevelPropertiesKHR(const PhysicalDeviceVideoEncodeQualityLevelInfoKHR & qualityLevelInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952094"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWinrtDisplayNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4129 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DisplayKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getWinrtDisplayNV(uint32_t deviceRelativeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952095"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDirectFBPresentationSupportEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4137 · prototype

```
VULKAN_HPP_NODISCARD Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getDirectFBPresentationSupportEXT(uint32_t queueFamilyIndex,IDirectFB & dfb) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceDirectFBPresentationSupportEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceDirectFBPresentationSupportEXT.html
```

<a id="sym-1952096"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getScreenPresentationSupportQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4145 · prototype

```
VULKAN_HPP_NODISCARD Bool32 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getScreenPresentationSupportQNX(uint32_t queueFamilyIndex,struct _screen_window & window) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceScreenPresentationSupportQNX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceScreenPresentationSupportQNX.html
```

<a id="sym-1952097"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalTensorPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4153 · prototype

```
VULKAN_HPP_NODISCARD ExternalTensorPropertiesARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalTensorPropertiesARM(const PhysicalDeviceExternalTensorInfoARM & externalTensorInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952098"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getOpticalFlowImageFormatsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4160 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<OpticalFlowImageFormatPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getOpticalFlowImageFormatsNV(const OpticalFlowImageFormatInfoNV & opticalFlowImageFormatInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952099"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeVectorPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4166 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<CooperativeVectorPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeVectorPropertiesNV() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceCooperativeVectorPropertiesNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCooperativeVectorPropertiesNV.html
```

<a id="sym-1952100"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4172 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<CooperativeMatrixPropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixPropertiesKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR.html
```

<a id="sym-1952101"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4179 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<QueueFamilyDataGraphPropertiesARM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphPropertiesARM(uint32_t queueFamilyIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952102"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphProcessingEnginePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4183 · prototype

```
VULKAN_HPP_NODISCARD QueueFamilyDataGraphProcessingEnginePropertiesARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyDataGraphProcessingEnginePropertiesARM(const PhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM & queueFamilyDataGraphProcessingEngineInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM.html
```

<a id="sym-1952103"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4190 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<TimeDomainKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCalibrateableTimeDomainsKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetPhysicalDeviceCalibrateableTimeDomainsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCalibrateableTimeDomainsKHR.html
```

<a id="sym-1952104"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4197 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<CooperativeMatrixFlexibleDimensionsPropertiesNV>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getCooperativeMatrixFlexibleDimensionsPropertiesNV() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952105"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4204 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<std::vector<PerformanceCounterARM>,std::vector<PerformanceCounterDescriptionARM>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateQueueFamilyPerformanceCountersByRegionARM(uint32_t queueFamilyIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952106"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4221 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices(Instance const & instance)
```

AST · строки 4221–4224

```
4223 Записывает в *this значение instance.enumeratePhysicalDevices()
```

<a id="sym-1952107"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4227 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices(std::nullptr_t)
```

AST · строки 4227–4227

```
4227 Пустое тело функции.
```

<a id="sym-1952108"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4229 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices()
```

Явное объявление · строки 4229–4229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952109"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4230 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices(PhysicalDevices const &)
```

Явное объявление · строки 4230–4230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952110"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4231 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices(PhysicalDevices && rhs)
```

Явное объявление · строки 4231–4231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1952111"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4232 · prototype

```
PhysicalDevices & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::operator =(PhysicalDevices const &)
```

Явное объявление · строки 4232–4232

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952112"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4233 · prototype

```
PhysicalDevices & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::operator =(PhysicalDevices && rhs)
```

Явное объявление · строки 4233–4233

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1952113"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4235 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevices::PhysicalDevices(std::vector<PhysicalDevice> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 4235–4238

```
4237 Вызывает std::swap( *this, rhs )
```

<a id="sym-1952114"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4253 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device(PhysicalDevice const & physicalDevice,DeviceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 4253–4256

```
4255 Записывает в *this значение physicalDevice.createDevice( createInfo, allocator )
```

<a id="sym-1952115"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4259 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device(PhysicalDevice const & physicalDevice,VkDevice device,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 4259–4263

```
4260 Инициализирует — : m_device( device ), m_allocator( static_cast<const AllocationCallbacks *>( allocator ) )
4262 Вызывает m_dispatcher.reset( new detail::DeviceDispatcher( physicalDevice.getDispatcher()->vkGetDeviceProcAddr, static_cast<VkDevice>( m_device ) ) )
```

<a id="sym-1952116"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4265 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device(std::nullptr_t)
```

AST · строки 4265–4265

```
4265 Пустое тело функции.
```

<a id="sym-1952117"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::~Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4267 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::~Device()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4267–4270

```
4269 Вызывает clear()
```

<a id="sym-1952118"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4272 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device()
```

Явное объявление · строки 4272–4272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952119"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4273 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device(Device const &)
```

Явное объявление · строки 4273–4273

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952120"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4275 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::Device(Device && rhs)
```

AST · строки 4275–4280

```
4276 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( rhs.m_dispatcher.release() )
4279 Пустое тело функции.
```

<a id="sym-1952121"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4282 · prototype

```
Device & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator =(Device const &)
```

Явное объявление · строки 4282–4282

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952122"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4284 · function

```
Device & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator =(Device && rhs)
```

Границы Ctags · строки 4284–4293

```
4286 Если ( this != &rhs )
4288   Вызывает std::swap( m_device, rhs.m_device )
4289   Вызывает std::swap( m_allocator, rhs.m_allocator )
4290   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
4292 Возвращает *this
```

<a id="sym-1952123"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4295 · function

```
VULKAN_HPP_NAMESPACE::Device const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator *() const
```

Границы Ctags · строки 4295–4298

```
4297 Возвращает m_device
```

<a id="sym-1952124"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4300 · function

```
VULKAN_HPP_NAMESPACE::Device const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator *() const
```

Возвращает результат std::move с аргументами  m_device . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4300–4303

```
4302 Возвращает std::move( m_device )
```

<a id="sym-1952125"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator VULKAN_HPP_NAMESPACE::Device

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4305 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::operator VULKAN_HPP_NAMESPACE::Device() const
```

Границы Ctags · строки 4305–4308

```
4307 Возвращает m_device
```

<a id="sym-1952126"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4310 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::clear()
```

Границы Ctags · строки 4310–4319

```
4312 Если ( m_device )
4314   Вызывает getDispatcher()->vkDestroyDevice( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
4316 Записывает в m_device значение nullptr
4317 Записывает в m_allocator значение nullptr
4318 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952127"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4321 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::release()
```

AST · строки 4321–4326

```
4323 Записывает в m_allocator значение nullptr
4324 Записывает в m_dispatcher значение nullptr
4325 Возвращает exchange( m_device, nullptr )
```

<a id="sym-1952128"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4328 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDispatcher() const
```

AST · строки 4328–4332

```
4330 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
4331 Возвращает &*m_dispatcher
```

<a id="sym-1952129"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4334 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::swap(Device & rhs)
```

AST · строки 4334–4339

```
4336 Вызывает std::swap( m_device, rhs.m_device )
4337 Вызывает std::swap( m_allocator, rhs.m_allocator )
4338 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952130"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4344 · prototype

```
VULKAN_HPP_NODISCARD PFN_VoidFunction VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getProcAddr(const std::string & name) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceProcAddr, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceProcAddr.html
```

<a id="sym-1952131"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4347 · prototype

```
VULKAN_HPP_NODISCARD Queue VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue(uint32_t queueFamilyIndex,uint32_t queueIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceQueue, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceQueue.html
```

<a id="sym-1952132"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitIdle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4350 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitIdle() const
```

Комментарий исходника

```
wrapper function for command vkDeviceWaitIdle, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkDeviceWaitIdle.html
```

<a id="sym-1952133"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4354 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DeviceMemory>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateMemory(MemoryAllocateInfo const & allocateInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952134"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::flushMappedMemoryRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4358 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::flushMappedMemoryRanges(ArrayProxy<const MappedMemoryRange> const & memoryRanges) const
```

Комментарий исходника

```
wrapper function for command vkFlushMappedMemoryRanges, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkFlushMappedMemoryRanges.html
```

<a id="sym-1952135"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::invalidateMappedMemoryRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4362 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::invalidateMappedMemoryRanges(ArrayProxy<const MappedMemoryRange> const & memoryRanges) const
```

Комментарий исходника

```
wrapper function for command vkInvalidateMappedMemoryRanges, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkInvalidateMappedMemoryRanges.html
```

<a id="sym-1952136"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4366 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Fence>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFence(FenceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952137"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::resetFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4369 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::resetFences(ArrayProxy<const VULKAN_HPP_NAMESPACE::Fence> const & fences) const
```

Комментарий исходника

```
wrapper function for command vkResetFences, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkResetFences.html
```

<a id="sym-1952138"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitForFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4372 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitForFences(ArrayProxy<const VULKAN_HPP_NAMESPACE::Fence> const & fences,Bool32 waitAll,uint64_t timeout) const
```

Комментарий исходника

```
wrapper function for command vkWaitForFences, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkWaitForFences.html
```

<a id="sym-1952139"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4376 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Semaphore>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSemaphore(SemaphoreCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952140"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4381 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<QueryPool>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createQueryPool(QueryPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952141"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4386 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Buffer>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBuffer(BufferCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952142"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4391 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Image>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImage(ImageCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952143"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4395 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ImageView>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImageView(ImageViewCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952144"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4400 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<CommandPool>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCommandPool(CommandPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952145"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4405 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<CommandBuffer>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateCommandBuffers(CommandBufferAllocateInfo const & allocateInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952146"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4409 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Event>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createEvent(EventCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952147"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4413 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<BufferView>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferView(BufferViewCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952148"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4418 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ShaderModule>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderModule(ShaderModuleCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952149"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4423 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PipelineCache>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineCache(PipelineCacheCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952150"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4428 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipelines(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<ComputePipelineCreateInfo> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952151"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4434 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipeline(Optional<const PipelineCache> const & pipelineCache,ComputePipelineCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952152"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4440 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PipelineLayout>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineLayout(PipelineLayoutCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952153"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4445 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Sampler>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSampler(SamplerCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952154"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4451 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DescriptorSetLayout>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorSetLayout(DescriptorSetLayoutCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952155"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4456 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DescriptorPool>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorPool(DescriptorPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952156"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4461 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DescriptorSet>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateDescriptorSets(DescriptorSetAllocateInfo const & allocateInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952157"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::updateDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4464 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::updateDescriptorSets(ArrayProxy<const WriteDescriptorSet> const & descriptorWrites,ArrayProxy<const CopyDescriptorSet> const & descriptorCopies) const
```

Комментарий исходника

```
wrapper function for command vkUpdateDescriptorSets, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkUpdateDescriptorSets.html
```

<a id="sym-1952158"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4469 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipelines(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<GraphicsPipelineCreateInfo> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952159"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4475 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipeline(Optional<const PipelineCache> const & pipelineCache,GraphicsPipelineCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952160"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4481 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Framebuffer>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFramebuffer(FramebufferCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952161"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4486 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<RenderPass>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass(RenderPassCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952162"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4492 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2(ArrayProxy<const BindBufferMemoryInfo> const & bindInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindBufferMemory2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindBufferMemory2.html
```

<a id="sym-1952163"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4495 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2(ArrayProxy<const BindImageMemoryInfo> const & bindInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindImageMemory2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindImageMemory2.html
```

<a id="sym-1952164"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4499 · prototype

```
VULKAN_HPP_NODISCARD PeerMemoryFeatureFlags VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeatures(uint32_t heapIndex,uint32_t localDeviceIndex,uint32_t remoteDeviceIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceGroupPeerMemoryFeatures, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceGroupPeerMemoryFeatures.html
```

<a id="sym-1952165"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4505 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2(const ImageMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetImageMemoryRequirements2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageMemoryRequirements2.html
```

<a id="sym-1952166"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4510 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2(const ImageMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetImageMemoryRequirements2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageMemoryRequirements2.html
```

<a id="sym-1952167"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4514 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2(const BufferMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferMemoryRequirements2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferMemoryRequirements2.html
```

<a id="sym-1952168"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4519 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2(const BufferMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferMemoryRequirements2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferMemoryRequirements2.html
```

<a id="sym-1952169"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4524 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2(const ImageSparseMemoryRequirementsInfo2 & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952170"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4527 · prototype

```
VULKAN_HPP_NODISCARD Queue VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue2(DeviceQueueInfo2 const & queueInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceQueue2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceQueue2.html
```

<a id="sym-1952171"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4532 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DescriptorUpdateTemplate>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplate(DescriptorUpdateTemplateCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952172"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4538 · prototype

```
VULKAN_HPP_NODISCARD DescriptorSetLayoutSupport VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport(const DescriptorSetLayoutCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952173"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4544 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport(const DescriptorSetLayoutCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952174"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4549 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SamplerYcbcrConversion>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversion(SamplerYcbcrConversionCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952175"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4555 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphores(const SemaphoreWaitInfo & waitInfo,uint64_t timeout) const
```

Комментарий исходника

```
wrapper function for command vkWaitSemaphores, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkWaitSemaphores.html
```

<a id="sym-1952176"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4558 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphore(const SemaphoreSignalInfo & signalInfo) const
```

Комментарий исходника

```
wrapper function for command vkSignalSemaphore, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSignalSemaphore.html
```

<a id="sym-1952177"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4561 · prototype

```
VULKAN_HPP_NODISCARD DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddress(const BufferDeviceAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferDeviceAddress, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferDeviceAddress.html
```

<a id="sym-1952178"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4565 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddress(const BufferDeviceAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferOpaqueCaptureAddress, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferOpaqueCaptureAddress.html
```

<a id="sym-1952179"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4569 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddress(const DeviceMemoryOpaqueCaptureAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceMemoryOpaqueCaptureAddress, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceMemoryOpaqueCaptureAddress.html
```

<a id="sym-1952180"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4573 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<RenderPass>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2(RenderPassCreateInfo2 const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952181"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4580 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PrivateDataSlot>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlot(PrivateDataSlotCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952182"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4585 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateData(ObjectType objectType,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot,uint64_t data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952183"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4588 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateData(ObjectType objectType,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot) const
```

Комментарий исходника

```
wrapper function for command vkGetPrivateData, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPrivateData.html
```

<a id="sym-1952184"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4594 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements(const DeviceBufferMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceBufferMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceBufferMemoryRequirements.html
```

<a id="sym-1952185"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4599 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements(const DeviceBufferMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceBufferMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceBufferMemoryRequirements.html
```

<a id="sym-1952186"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4603 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements(const DeviceImageMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageMemoryRequirements.html
```

<a id="sym-1952187"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4608 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements(const DeviceImageMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageMemoryRequirements.html
```

<a id="sym-1952188"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4612 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements(const DeviceImageMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageSparseMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageSparseMemoryRequirements.html
```

<a id="sym-1952189"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4617 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2(const MemoryMapInfo & memoryMapInfo) const
```

Комментарий исходника

```
wrapper function for command vkMapMemory2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkMapMemory2.html
```

<a id="sym-1952190"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4620 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2(const MemoryUnmapInfo & memoryUnmapInfo) const
```

Комментарий исходника

```
wrapper function for command vkUnmapMemory2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkUnmapMemory2.html
```

<a id="sym-1952191"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4624 · prototype

```
VULKAN_HPP_NODISCARD SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout(const DeviceImageSubresourceInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageSubresourceLayout, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageSubresourceLayout.html
```

<a id="sym-1952192"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4629 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout(const DeviceImageSubresourceInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageSubresourceLayout, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageSubresourceLayout.html
```

<a id="sym-1952193"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4632 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImage(const CopyMemoryToImageInfo & copyMemoryToImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCopyMemoryToImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyMemoryToImage.html
```

<a id="sym-1952194"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4635 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemory(const CopyImageToMemoryInfo & copyImageToMemoryInfo) const
```

Комментарий исходника

```
wrapper function for command vkCopyImageToMemory, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyImageToMemory.html
```

<a id="sym-1952195"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4638 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImage(const CopyImageToImageInfo & copyImageToImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCopyImageToImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyImageToImage.html
```

<a id="sym-1952196"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4641 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayout(ArrayProxy<const HostImageLayoutTransitionInfo> const & transitions) const
```

Комментарий исходника

```
wrapper function for command vkTransitionImageLayout, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkTransitionImageLayout.html
```

<a id="sym-1952197"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4645 · prototype

```
VULKAN_HPP_NODISCARD Extent2D VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularity(const RenderingAreaInfo & renderingAreaInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetRenderingAreaGranularity, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRenderingAreaGranularity.html
```

<a id="sym-1952198"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4651 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SwapchainKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSwapchainKHR(SwapchainCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952199"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPresentCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4656 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DeviceGroupPresentCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPresentCapabilitiesKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceGroupPresentCapabilitiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceGroupPresentCapabilitiesKHR.html
```

<a id="sym-1952200"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4661 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DeviceGroupPresentModeFlagsKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModesKHR(VULKAN_HPP_NAMESPACE::SurfaceKHR surface) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952201"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireNextImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4664 · prototype

```
VULKAN_HPP_NODISCARD ResultValue<uint32_t> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireNextImage2KHR(const AcquireNextImageInfoKHR & acquireInfo) const
```

Комментарий исходника

```
wrapper function for command vkAcquireNextImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkAcquireNextImage2KHR.html
```

<a id="sym-1952202"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4671 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<SwapchainKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainsKHR(ArrayProxy<SwapchainCreateInfoKHR> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952203"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4676 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SwapchainKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSharedSwapchainKHR(SwapchainCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952204"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4683 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectTagEXT(const DebugMarkerObjectTagInfoEXT & tagInfo) const
```

Комментарий исходника

```
wrapper function for command vkDebugMarkerSetObjectTagEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkDebugMarkerSetObjectTagEXT.html
```

<a id="sym-1952205"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4687 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::debugMarkerSetObjectNameEXT(const DebugMarkerObjectNameInfoEXT & nameInfo) const
```

Комментарий исходника

```
wrapper function for command vkDebugMarkerSetObjectNameEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkDebugMarkerSetObjectNameEXT.html
```

<a id="sym-1952206"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4693 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<VideoSessionKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionKHR(VideoSessionCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952207"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4699 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<VideoSessionParametersKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createVideoSessionParametersKHR(VideoSessionParametersCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952208"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4706 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<CuModuleNVX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuModuleNVX(CuModuleCreateInfoNVX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952209"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4711 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<CuFunctionNVX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCuFunctionNVX(CuFunctionCreateInfoNVX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952210"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4717 · prototype

```
VULKAN_HPP_NODISCARD uint32_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandleNVX(const ImageViewHandleInfoNVX & info) const
```

Комментарий исходника

```
wrapper function for command vkGetImageViewHandleNVX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageViewHandleNVX.html
```

<a id="sym-1952211"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandle64NVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4720 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewHandle64NVX(const ImageViewHandleInfoNVX & info) const
```

Комментарий исходника

```
wrapper function for command vkGetImageViewHandle64NVX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageViewHandle64NVX.html
```

<a id="sym-1952212"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCombinedImageSamplerIndexNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4724 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCombinedImageSamplerIndexNVX(uint64_t imageViewIndex,uint64_t samplerIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceCombinedImageSamplerIndexNVX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceCombinedImageSamplerIndexNVX.html
```

<a id="sym-1952213"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4730 · prototype

```
VULKAN_HPP_NODISCARD PeerMemoryFeatureFlags VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeaturesKHR(uint32_t heapIndex,uint32_t localDeviceIndex,uint32_t remoteDeviceIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceGroupPeerMemoryFeaturesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceGroupPeerMemoryFeaturesKHR.html
```

<a id="sym-1952214"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4738 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandleKHR(const MemoryGetWin32HandleInfoKHR & getWin32HandleInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetMemoryWin32HandleKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetMemoryWin32HandleKHR.html
```

<a id="sym-1952215"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandlePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4743 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<MemoryWin32HandlePropertiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryWin32HandlePropertiesKHR(ExternalMemoryHandleTypeFlagBits handleType,HANDLE handle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952216"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4749 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<int>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdKHR(const MemoryGetFdInfoKHR & getFdInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetMemoryFdKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetMemoryFdKHR.html
```

<a id="sym-1952217"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4752 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<MemoryFdPropertiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryFdPropertiesKHR(ExternalMemoryHandleTypeFlagBits handleType,int fd) const
```

Комментарий исходника

```
wrapper function for command vkGetMemoryFdPropertiesKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetMemoryFdPropertiesKHR.html
```

<a id="sym-1952218"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4760 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreWin32HandleKHR(const ImportSemaphoreWin32HandleInfoKHR & importSemaphoreWin32HandleInfo) const
```

Комментарий исходника

```
wrapper function for command vkImportSemaphoreWin32HandleKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkImportSemaphoreWin32HandleKHR.html
```

<a id="sym-1952219"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4764 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreWin32HandleKHR(const SemaphoreGetWin32HandleInfoKHR & getWin32HandleInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetSemaphoreWin32HandleKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSemaphoreWin32HandleKHR.html
```

<a id="sym-1952220"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4770 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreFdKHR(const ImportSemaphoreFdInfoKHR & importSemaphoreFdInfo) const
```

Комментарий исходника

```
wrapper function for command vkImportSemaphoreFdKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkImportSemaphoreFdKHR.html
```

<a id="sym-1952221"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4773 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<int>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreFdKHR(const SemaphoreGetFdInfoKHR & getFdInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetSemaphoreFdKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSemaphoreFdKHR.html
```

<a id="sym-1952222"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4780 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DescriptorUpdateTemplate>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplateKHR(DescriptorUpdateTemplateCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952223"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::displayPowerControlEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4792 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::displayPowerControlEXT(VULKAN_HPP_NAMESPACE::DisplayKHR display,const DisplayPowerInfoEXT & displayPowerInfo) const
```

Комментарий исходника

```
wrapper function for command vkDisplayPowerControlEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkDisplayPowerControlEXT.html
```

<a id="sym-1952224"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerEventEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4797 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Fence>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerEventEXT(DeviceEventInfoEXT const & deviceEventInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952225"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerDisplayEventEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4802 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Fence>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerDisplayEventEXT(DisplayKHR const & display,DisplayEventInfoEXT const & displayEventInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952226"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setHdrMetadataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4809 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setHdrMetadataEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::SwapchainKHR> const & swapchains,ArrayProxy<const HdrMetadataEXT> const & metadata) const
```

Комментарий исходника

```
wrapper function for command vkSetHdrMetadataEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetHdrMetadataEXT.html
```

<a id="sym-1952227"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4816 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<RenderPass>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2KHR(RenderPassCreateInfo2 const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952228"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4824 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceWin32HandleKHR(const ImportFenceWin32HandleInfoKHR & importFenceWin32HandleInfo) const
```

Комментарий исходника

```
wrapper function for command vkImportFenceWin32HandleKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkImportFenceWin32HandleKHR.html
```

<a id="sym-1952229"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4827 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceWin32HandleKHR(const FenceGetWin32HandleInfoKHR & getWin32HandleInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetFenceWin32HandleKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetFenceWin32HandleKHR.html
```

<a id="sym-1952230"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4833 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importFenceFdKHR(const ImportFenceFdInfoKHR & importFenceFdInfo) const
```

Комментарий исходника

```
wrapper function for command vkImportFenceFdKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkImportFenceFdKHR.html
```

<a id="sym-1952231"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4836 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<int>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFenceFdKHR(const FenceGetFdInfoKHR & getFdInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetFenceFdKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetFenceFdKHR.html
```

<a id="sym-1952232"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireProfilingLockKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4841 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquireProfilingLockKHR(const AcquireProfilingLockInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkAcquireProfilingLockKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkAcquireProfilingLockKHR.html
```

<a id="sym-1952233"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseProfilingLockKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4844 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseProfilingLockKHR() const
```

Комментарий исходника

```
wrapper function for command vkReleaseProfilingLockKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkReleaseProfilingLockKHR.html
```

<a id="sym-1952234"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4850 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT(const DebugUtilsObjectNameInfoEXT & nameInfo) const
```

Комментарий исходника

```
wrapper function for command vkSetDebugUtilsObjectNameEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetDebugUtilsObjectNameEXT.html
```

<a id="sym-1952235"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4855 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectNameEXT(HandleType const & handle,std::string const & name) const
```

Комментарий исходника

```
wrapper function for command vkSetDebugUtilsObjectNameEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetDebugUtilsObjectNameEXT.html
```

<a id="sym-1952236"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4859 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT(const DebugUtilsObjectTagInfoEXT & tagInfo) const
```

Комментарий исходника

```
wrapper function for command vkSetDebugUtilsObjectTagEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetDebugUtilsObjectTagEXT.html
```

<a id="sym-1952237"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4864 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setDebugUtilsObjectTagEXT(HandleType const & handle,uint64_t name,TagType const & tag) const
```

Комментарий исходника

```
wrapper function for command vkSetDebugUtilsObjectTagEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetDebugUtilsObjectTagEXT.html
```

<a id="sym-1952238"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4871 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID(const struct AHardwareBuffer * buffer,AndroidHardwareBufferPropertiesANDROID * pProperties) const
```

Комментарий исходника

```
wrapper function for command vkGetAndroidHardwareBufferPropertiesANDROID, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetAndroidHardwareBufferPropertiesANDROID.html
```

<a id="sym-1952239"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4877 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<AndroidHardwareBufferPropertiesANDROID>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID(const struct AHardwareBuffer & buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952240"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4883 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAndroidHardwareBufferPropertiesANDROID(const struct AHardwareBuffer & buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952241"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryAndroidHardwareBufferANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4888 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<struct AHardwareBuffer * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryAndroidHardwareBufferANDROID(const MemoryGetAndroidHardwareBufferInfoANDROID & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952242"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelinesAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4897 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelinesAMDX(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<ExecutionGraphPipelineCreateInfoAMDX> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952243"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelineAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4904 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExecutionGraphPipelineAMDX(Optional<const PipelineCache> const & pipelineCache,ExecutionGraphPipelineCreateInfoAMDX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952244"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeSamplerDescriptorsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4913 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeSamplerDescriptorsEXT(ArrayProxy<const SamplerCreateInfo> const & samplers,ArrayProxy<const HostAddressRangeEXT> const & descriptors) const
```

Комментарий исходника

```
wrapper function for command vkWriteSamplerDescriptorsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkWriteSamplerDescriptorsEXT.html
```

<a id="sym-1952245"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeResourceDescriptorsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4918 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeResourceDescriptorsEXT(ArrayProxy<const ResourceDescriptorInfoEXT> const & resources,ArrayProxy<const HostAddressRangeEXT> const & descriptors) const
```

Комментарий исходника

```
wrapper function for command vkWriteResourceDescriptorsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkWriteResourceDescriptorsEXT.html
```

<a id="sym-1952246"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4924 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<HostAddressRangeEXT>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::Image> const & images) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952247"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4928 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<HostAddressRangeEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDataEXT(const VULKAN_HPP_NAMESPACE::Image & image) const
```

Комментарий исходника

```
wrapper function for command vkGetImageOpaqueCaptureDataEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageOpaqueCaptureDataEXT.html
```

<a id="sym-1952248"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerCustomBorderColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4932 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<uint32_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::registerCustomBorderColorEXT(const SamplerCustomBorderColorCreateInfoEXT & borderColor,Bool32 requestIndex) const
```

Комментарий исходника

```
wrapper function for command vkRegisterCustomBorderColorEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkRegisterCustomBorderColorEXT.html
```

<a id="sym-1952249"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unregisterCustomBorderColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4937 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unregisterCustomBorderColorEXT(uint32_t index) const
```

Комментарий исходника

```
wrapper function for command vkUnregisterCustomBorderColorEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUnregisterCustomBorderColorEXT.html
```

<a id="sym-1952250"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4942 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<HostAddressRangeEXT>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM(ArrayProxy<const VULKAN_HPP_NAMESPACE::TensorARM> const & tensors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952251"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4947 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<HostAddressRangeEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDataARM(const VULKAN_HPP_NAMESPACE::TensorARM & tensor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952252"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4953 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR(const ImageMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetImageMemoryRequirements2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageMemoryRequirements2KHR.html
```

<a id="sym-1952253"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4958 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2KHR(const ImageMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetImageMemoryRequirements2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageMemoryRequirements2KHR.html
```

<a id="sym-1952254"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4962 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR(const BufferMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferMemoryRequirements2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferMemoryRequirements2KHR.html
```

<a id="sym-1952255"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4967 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2KHR(const BufferMemoryRequirementsInfo2 & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferMemoryRequirements2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferMemoryRequirements2KHR.html
```

<a id="sym-1952256"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4972 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2KHR(const ImageSparseMemoryRequirementsInfo2 & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952257"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4979 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<AccelerationStructureKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureKHR(AccelerationStructureCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952258"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4985 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildAccelerationStructuresKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const AccelerationStructureBuildRangeInfoKHR * const> const & pBuildRangeInfos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952259"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4991 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyAccelerationStructureInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkCopyAccelerationStructureKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyAccelerationStructureKHR.html
```

<a id="sym-1952260"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 4996 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyAccelerationStructureToMemoryKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyAccelerationStructureToMemoryInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkCopyAccelerationStructureToMemoryKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyAccelerationStructureToMemoryKHR.html
```

<a id="sym-1952261"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5001 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToAccelerationStructureKHR(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMemoryToAccelerationStructureInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkCopyMemoryToAccelerationStructureKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyMemoryToAccelerationStructureKHR.html
```

<a id="sym-1952262"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5008 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertiesKHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,size_t dataSize,size_t stride) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952263"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5016 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeAccelerationStructuresPropertyKHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,size_t stride) const
```

Комментарий исходника

```
wrapper function for command vkWriteAccelerationStructuresPropertiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkWriteAccelerationStructuresPropertiesKHR.html
```

<a id="sym-1952264"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5021 · prototype

```
VULKAN_HPP_NODISCARD DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureAddressKHR(const AccelerationStructureDeviceAddressInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkGetAccelerationStructureDeviceAddressKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetAccelerationStructureDeviceAddressKHR.html
```

<a id="sym-1952265"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5026 · prototype

```
VULKAN_HPP_NODISCARD AccelerationStructureCompatibilityKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureCompatibilityKHR(const AccelerationStructureVersionInfoKHR & versionInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952266"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureBuildSizesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5031 · prototype

```
VULKAN_HPP_NODISCARD AccelerationStructureBuildSizesInfoKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureBuildSizesKHR(AccelerationStructureBuildTypeKHR buildType,const AccelerationStructureBuildGeometryInfoKHR & buildInfo,ArrayProxy<const uint32_t> const & maxPrimitiveCounts VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952267"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5040 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesKHR(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<RayTracingPipelineCreateInfoKHR> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952268"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5048 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineKHR(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,RayTracingPipelineCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952269"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5058 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<SamplerYcbcrConversion>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversionKHR(SamplerYcbcrConversionCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952270"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5069 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2KHR(ArrayProxy<const BindBufferMemoryInfo> const & bindInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindBufferMemory2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindBufferMemory2KHR.html
```

<a id="sym-1952271"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5072 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2KHR(ArrayProxy<const BindImageMemoryInfo> const & bindInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindImageMemory2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindImageMemory2KHR.html
```

<a id="sym-1952272"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5078 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ValidationCacheEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createValidationCacheEXT(ValidationCacheCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952273"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5086 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<AccelerationStructureNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createAccelerationStructureNV(AccelerationStructureCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952274"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5092 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2KHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV(const AccelerationStructureMemoryRequirementsInfoNV & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952275"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5098 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureMemoryRequirementsNV(const AccelerationStructureMemoryRequirementsInfoNV & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952276"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindAccelerationStructureMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5102 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindAccelerationStructureMemoryNV(ArrayProxy<const BindAccelerationStructureMemoryInfoNV> const & bindInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindAccelerationStructureMemoryNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindAccelerationStructureMemoryNV.html
```

<a id="sym-1952277"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5107 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelinesNV(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<RayTracingPipelineCreateInfoNV> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952278"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5114 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRayTracingPipelineNV(Optional<const PipelineCache> const & pipelineCache,RayTracingPipelineCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952279"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5123 · prototype

```
VULKAN_HPP_NODISCARD DescriptorSetLayoutSupport VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR(const DescriptorSetLayoutCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952280"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5129 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupportKHR(const DescriptorSetLayoutCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952281"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryHostPointerPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5136 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<MemoryHostPointerPropertiesEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryHostPointerPropertiesEXT(ExternalMemoryHandleTypeFlagBits handleType,const void * pHostPointer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952282"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5143 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<std::vector<uint64_t>,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsEXT(ArrayProxy<const CalibratedTimestampInfoKHR> const & timestampInfos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952283"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5148 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<uint64_t,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampEXT(const CalibratedTimestampInfoKHR & timestampInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952284"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphoresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5153 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphoresKHR(const SemaphoreWaitInfo & waitInfo,uint64_t timeout) const
```

Комментарий исходника

```
wrapper function for command vkWaitSemaphoresKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkWaitSemaphoresKHR.html
```

<a id="sym-1952285"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphoreKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5156 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphoreKHR(const SemaphoreSignalInfo & signalInfo) const
```

Комментарий исходника

```
wrapper function for command vkSignalSemaphoreKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSignalSemaphoreKHR.html
```

<a id="sym-1952286"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPastPresentationTimingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5163 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPastPresentationTimingEXT(const PastPresentationTimingInfoEXT * pPastPresentationTimingInfo,PastPresentationTimingPropertiesEXT * pPastPresentationTimingProperties) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952287"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::initializePerformanceApiINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5170 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::initializePerformanceApiINTEL(const InitializePerformanceApiInfoINTEL & initializeInfo) const
```

Комментарий исходника

```
wrapper function for command vkInitializePerformanceApiINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkInitializePerformanceApiINTEL.html
```

<a id="sym-1952288"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::uninitializePerformanceApiINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5174 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::uninitializePerformanceApiINTEL() const
```

Комментарий исходника

```
wrapper function for command vkUninitializePerformanceApiINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUninitializePerformanceApiINTEL.html
```

<a id="sym-1952289"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquirePerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5179 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PerformanceConfigurationINTEL>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::acquirePerformanceConfigurationINTEL(PerformanceConfigurationAcquireInfoINTEL const & acquireInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952290"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPerformanceParameterINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5183 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PerformanceValueINTEL>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPerformanceParameterINTEL(PerformanceParameterTypeINTEL parameter) const
```

Комментарий исходника

```
wrapper function for command vkGetPerformanceParameterINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPerformanceParameterINTEL.html
```

<a id="sym-1952291"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5189 · prototype

```
VULKAN_HPP_NODISCARD DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressEXT(const BufferDeviceAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferDeviceAddressEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferDeviceAddressEXT.html
```

<a id="sym-1952292"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModes2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5197 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DeviceGroupPresentModeFlagsKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupSurfacePresentModes2EXT(const PhysicalDeviceSurfaceInfo2KHR & surfaceInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952293"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5204 · prototype

```
VULKAN_HPP_NODISCARD DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddressKHR(const BufferDeviceAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferDeviceAddressKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferDeviceAddressKHR.html
```

<a id="sym-1952294"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5208 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddressKHR(const BufferDeviceAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetBufferOpaqueCaptureAddressKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferOpaqueCaptureAddressKHR.html
```

<a id="sym-1952295"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5212 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddressKHR(const DeviceMemoryOpaqueCaptureAddressInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceMemoryOpaqueCaptureAddressKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceMemoryOpaqueCaptureAddressKHR.html
```

<a id="sym-1952296"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5219 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DeferredOperationKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDeferredOperationKHR(Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952297"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutablePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5226 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PipelineExecutablePropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutablePropertiesKHR(const PipelineInfoKHR & pipelineInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952298"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableStatisticsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5231 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PipelineExecutableStatisticKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableStatisticsKHR(const PipelineExecutableInfoKHR & executableInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952299"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableInternalRepresentationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5236 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PipelineExecutableInternalRepresentationKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineExecutableInternalRepresentationsKHR(const PipelineExecutableInfoKHR & executableInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952300"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5241 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToImageEXT(const CopyMemoryToImageInfo & copyMemoryToImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCopyMemoryToImageEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyMemoryToImageEXT.html
```

<a id="sym-1952301"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5244 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToMemoryEXT(const CopyImageToMemoryInfo & copyImageToMemoryInfo) const
```

Комментарий исходника

```
wrapper function for command vkCopyImageToMemoryEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyImageToMemoryEXT.html
```

<a id="sym-1952302"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5247 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyImageToImageEXT(const CopyImageToImageInfo & copyImageToImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCopyImageToImageEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyImageToImageEXT.html
```

<a id="sym-1952303"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5250 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::transitionImageLayoutEXT(ArrayProxy<const HostImageLayoutTransitionInfo> const & transitions) const
```

Комментарий исходника

```
wrapper function for command vkTransitionImageLayoutEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkTransitionImageLayoutEXT.html
```

<a id="sym-1952304"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5255 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2KHR(const MemoryMapInfo & memoryMapInfo) const
```

Комментарий исходника

```
wrapper function for command vkMapMemory2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkMapMemory2KHR.html
```

<a id="sym-1952305"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5258 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2KHR(const MemoryUnmapInfo & memoryUnmapInfo) const
```

Комментарий исходника

```
wrapper function for command vkUnmapMemory2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkUnmapMemory2KHR.html
```

<a id="sym-1952306"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5264 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesEXT(const ReleaseSwapchainImagesInfoKHR & releaseInfo) const
```

Комментарий исходника

```
wrapper function for command vkReleaseSwapchainImagesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkReleaseSwapchainImagesEXT.html
```

<a id="sym-1952307"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5271 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV(const GeneratedCommandsMemoryRequirementsInfoNV & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952308"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5277 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsNV(const GeneratedCommandsMemoryRequirementsInfoNV & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952309"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5282 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<IndirectCommandsLayoutNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutNV(IndirectCommandsLayoutCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952310"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlotEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5289 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PrivateDataSlot>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlotEXT(PrivateDataSlotCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952311"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5299 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateDataEXT(ObjectType objectType,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot,uint64_t data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952312"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5302 · prototype

```
VULKAN_HPP_NODISCARD uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateDataEXT(ObjectType objectType,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot) const
```

Комментарий исходника

```
wrapper function for command vkGetPrivateDataEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPrivateDataEXT.html
```

<a id="sym-1952313"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5311 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<VideoEncodeSessionParametersFeedbackInfoKHR,std::vector<uint8_t>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR(const VideoEncodeSessionParametersGetInfoKHR & videoSessionParametersInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952314"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5317 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<StructureChain<X,Y,Z...>,std::vector<uint8_t>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getEncodedVideoSessionParametersKHR(const VideoEncodeSessionParametersGetInfoKHR & videoSessionParametersInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952315"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5324 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<CudaModuleNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaModuleNV(CudaModuleCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952316"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5329 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<CudaFunctionNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCudaFunctionNV(CudaFunctionCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952317"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::exportMetalObjectsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5337 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::exportMetalObjectsEXT(ExportMetalObjectsInfoEXT & metalObjectsInfo) const
```

Комментарий исходника

```
wrapper function for command vkExportMetalObjectsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkExportMetalObjectsEXT.html
```

<a id="sym-1952318"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5343 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT(const DescriptorGetInfoEXT & descriptorInfo,size_t dataSize,void * pDescriptor) const
```

Комментарий исходника

```
wrapper function for command vkGetDescriptorEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDescriptorEXT.html
```

<a id="sym-1952319"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5347 · prototype

```
VULKAN_HPP_NODISCARD DescriptorType VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorEXT(const DescriptorGetInfoEXT & descriptorInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetDescriptorEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDescriptorEXT.html
```

<a id="sym-1952320"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5353 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureDescriptorDataEXT(const BufferCaptureDescriptorDataInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952321"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5359 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageOpaqueCaptureDescriptorDataEXT(const ImageCaptureDescriptorDataInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952322"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5365 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageViewOpaqueCaptureDescriptorDataEXT(const ImageViewCaptureDescriptorDataInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952323"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSamplerOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5371 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSamplerOpaqueCaptureDescriptorDataEXT(const SamplerCaptureDescriptorDataInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952324"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureOpaqueCaptureDescriptorDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5377 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getAccelerationStructureOpaqueCaptureDescriptorDataEXT(const AccelerationStructureCaptureDescriptorDataInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952325"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFaultInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5382 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getFaultInfoEXT(DeviceFaultCountsEXT * pFaultCounts,DeviceFaultInfoEXT * pFaultInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceFaultInfoEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceFaultInfoEXT.html
```

<a id="sym-1952326"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandleFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5390 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<zx_handle_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandleFUCHSIA(const MemoryGetZirconHandleInfoFUCHSIA & getZirconHandleInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952327"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandlePropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5395 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<MemoryZirconHandlePropertiesFUCHSIA>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryZirconHandlePropertiesFUCHSIA(ExternalMemoryHandleTypeFlagBits handleType,zx_handle_t zirconHandle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952328"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreZirconHandleFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5404 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::importSemaphoreZirconHandleFUCHSIA(const ImportSemaphoreZirconHandleInfoFUCHSIA & importSemaphoreZirconHandleInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952329"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreZirconHandleFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5409 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<zx_handle_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getSemaphoreZirconHandleFUCHSIA(const SemaphoreGetZirconHandleInfoFUCHSIA & getZirconHandleInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952330"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5418 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<BufferCollectionFUCHSIA>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferCollectionFUCHSIA(BufferCollectionCreateInfoFUCHSIA const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952331"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryRemoteAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5426 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<RemoteAddressNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryRemoteAddressNV(const MemoryGetRemoteAddressInfoNV & memoryGetRemoteAddressInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952332"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelinePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5431 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<BaseOutStructure>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelinePropertiesEXT(const PipelineInfoEXT & pipelineInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetPipelinePropertiesEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPipelinePropertiesEXT.html
```

<a id="sym-1952333"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5437 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<MicromapEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createMicromapEXT(MicromapCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952334"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildMicromapsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5441 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::buildMicromapsEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,ArrayProxy<const MicromapBuildInfoEXT> const & infos) const
```

Комментарий исходника

```
wrapper function for command vkBuildMicromapsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBuildMicromapsEXT.html
```

<a id="sym-1952335"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5445 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMicromapInfoEXT & info) const
```

Комментарий исходника

```
wrapper function for command vkCopyMicromapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyMicromapEXT.html
```

<a id="sym-1952336"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5448 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMicromapToMemoryEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMicromapToMemoryInfoEXT & info) const
```

Комментарий исходника

```
wrapper function for command vkCopyMicromapToMemoryEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyMicromapToMemoryEXT.html
```

<a id="sym-1952337"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5452 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::copyMemoryToMicromapEXT(VULKAN_HPP_NAMESPACE::DeferredOperationKHR deferredOperation,const CopyMemoryToMicromapInfoEXT & info) const
```

Комментарий исходника

```
wrapper function for command vkCopyMemoryToMicromapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCopyMemoryToMicromapEXT.html
```

<a id="sym-1952338"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5458 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertiesEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::MicromapEXT> const & micromaps,QueryType queryType,size_t dataSize,size_t stride) const
```

Комментарий исходника

```
wrapper function for command vkWriteMicromapsPropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkWriteMicromapsPropertiesEXT.html
```

<a id="sym-1952339"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertyEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5465 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::writeMicromapsPropertyEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::MicromapEXT> const & micromaps,QueryType queryType,size_t stride) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952340"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapCompatibilityEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5470 · prototype

```
VULKAN_HPP_NODISCARD AccelerationStructureCompatibilityKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapCompatibilityEXT(const MicromapVersionInfoEXT & versionInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952341"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapBuildSizesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5473 · prototype

```
VULKAN_HPP_NODISCARD MicromapBuildSizesInfoEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMicromapBuildSizesEXT(AccelerationStructureBuildTypeKHR buildType,const MicromapBuildInfoEXT & buildInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetMicromapBuildSizesEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetMicromapBuildSizesEXT.html
```

<a id="sym-1952342"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5480 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR(const DeviceBufferMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceBufferMemoryRequirementsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceBufferMemoryRequirementsKHR.html
```

<a id="sym-1952343"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5485 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirementsKHR(const DeviceBufferMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceBufferMemoryRequirementsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceBufferMemoryRequirementsKHR.html
```

<a id="sym-1952344"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5489 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR(const DeviceImageMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageMemoryRequirementsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageMemoryRequirementsKHR.html
```

<a id="sym-1952345"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5494 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirementsKHR(const DeviceImageMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageMemoryRequirementsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageMemoryRequirementsKHR.html
```

<a id="sym-1952346"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5498 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirementsKHR(const DeviceImageMemoryRequirements & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageSparseMemoryRequirementsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageSparseMemoryRequirementsKHR.html
```

<a id="sym-1952347"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutHostMappingInfoVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5505 · prototype

```
VULKAN_HPP_NODISCARD DescriptorSetLayoutHostMappingInfoVALVE VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutHostMappingInfoVALVE(const DescriptorSetBindingReferenceVALVE & bindingReference) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952348"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5512 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV(const ComputePipelineCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952349"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5518 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectMemoryRequirementsNV(const ComputePipelineCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952350"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5522 · prototype

```
VULKAN_HPP_NODISCARD DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineIndirectAddressNV(const PipelineIndirectDeviceAddressInfoNV & info) const
```

Комментарий исходника

```
wrapper function for command vkGetPipelineIndirectDeviceAddressNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPipelineIndirectDeviceAddressNV.html
```

<a id="sym-1952351"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5529 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS(const struct OH_NativeBuffer * buffer,NativeBufferPropertiesOHOS * pProperties) const
```

Комментарий исходника

```
wrapper function for command vkGetNativeBufferPropertiesOHOS, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetNativeBufferPropertiesOHOS.html
```

<a id="sym-1952352"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5535 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<NativeBufferPropertiesOHOS>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS(const struct OH_NativeBuffer & buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952353"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5541 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getNativeBufferPropertiesOHOS(const struct OH_NativeBuffer & buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952354"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryNativeBufferOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5546 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<struct OH_NativeBuffer * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryNativeBufferOHOS(const MemoryGetNativeBufferInfoOHOS & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952355"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5553 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<TensorARM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorARM(TensorCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952356"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5558 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<TensorViewARM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createTensorViewARM(TensorViewCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952357"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5563 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const TensorMemoryRequirementsInfoARM & info) const
```

Комментарий исходника

```
wrapper function for command vkGetTensorMemoryRequirementsARM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetTensorMemoryRequirementsARM.html
```

<a id="sym-1952358"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5568 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const TensorMemoryRequirementsInfoARM & info) const
```

Комментарий исходника

```
wrapper function for command vkGetTensorMemoryRequirementsARM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetTensorMemoryRequirementsARM.html
```

<a id="sym-1952359"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindTensorMemoryARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5571 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindTensorMemoryARM(ArrayProxy<const BindTensorMemoryInfoARM> const & bindInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindTensorMemoryARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindTensorMemoryARM.html
```

<a id="sym-1952360"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5575 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const DeviceTensorMemoryRequirementsARM & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceTensorMemoryRequirementsARM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceTensorMemoryRequirementsARM.html
```

<a id="sym-1952361"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5581 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorMemoryRequirementsARM(const DeviceTensorMemoryRequirementsARM & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952362"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDescriptorDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5587 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorOpaqueCaptureDescriptorDataARM(const TensorCaptureDescriptorDataInfoARM & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952363"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorViewOpaqueCaptureDescriptorDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5593 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getTensorViewOpaqueCaptureDescriptorDataARM(const TensorViewCaptureDescriptorDataInfoARM & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952364"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getShaderModuleCreateInfoIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5600 · prototype

```
VULKAN_HPP_NODISCARD ShaderModuleIdentifierEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getShaderModuleCreateInfoIdentifierEXT(const ShaderModuleCreateInfo & createInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952365"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createOpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5607 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<OpticalFlowSessionNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createOpticalFlowSessionNV(OpticalFlowSessionCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952366"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5614 · prototype

```
VULKAN_HPP_NODISCARD Extent2D VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getRenderingAreaGranularityKHR(const RenderingAreaInfo & renderingAreaInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetRenderingAreaGranularityKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRenderingAreaGranularityKHR.html
```

<a id="sym-1952367"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5618 · prototype

```
VULKAN_HPP_NODISCARD SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR(const DeviceImageSubresourceInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageSubresourceLayoutKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageSubresourceLayoutKHR.html
```

<a id="sym-1952368"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5623 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayoutKHR(const DeviceImageSubresourceInfo & info) const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceImageSubresourceLayoutKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceImageSubresourceLayoutKHR.html
```

<a id="sym-1952369"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::antiLagUpdateAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5628 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::antiLagUpdateAMD(const AntiLagDataAMD & data) const
```

Комментарий исходника

```
wrapper function for command vkAntiLagUpdateAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkAntiLagUpdateAMD.html
```

<a id="sym-1952370"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShadersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5634 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<ShaderEXT>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShadersEXT(ArrayProxy<ShaderCreateInfoEXT> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952371"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5638 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ShaderEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderEXT(ShaderCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952372"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineBinariesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5646 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<PipelineBinaryKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineBinariesKHR(PipelineBinaryCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952373"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineKeyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5650 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<PipelineBinaryKeyKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineKeyKHR(Optional<const PipelineCreateInfoKHR> pipelineCreateInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952374"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineBinaryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5654 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<PipelineBinaryKeyKHR,std::vector<uint8_t>>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPipelineBinaryDataKHR(const PipelineBinaryDataInfoKHR & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952375"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseCapturedPipelineDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5659 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseCapturedPipelineDataKHR(const ReleaseCapturedPipelineDataInfoKHR & info,Optional<const AllocationCallbacks> allocator VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952376"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDynamicRenderingTilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5667 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<TilePropertiesQCOM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDynamicRenderingTilePropertiesQCOM(const RenderingInfo & renderingInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952377"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5673 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::releaseSwapchainImagesKHR(const ReleaseSwapchainImagesInfoKHR & releaseInfo) const
```

Комментарий исходника

```
wrapper function for command vkReleaseSwapchainImagesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkReleaseSwapchainImagesKHR.html
```

<a id="sym-1952378"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::convertCooperativeVectorMatrixNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5679 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::convertCooperativeVectorMatrixNV(const ConvertCooperativeVectorMatrixInfoNV & info) const
```

Комментарий исходника

```
wrapper function for command vkConvertCooperativeVectorMatrixNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkConvertCooperativeVectorMatrixNV.html
```

<a id="sym-1952379"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelinesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5686 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelinesARM(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<DataGraphPipelineCreateInfoARM> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952380"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5694 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineARM(Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,DataGraphPipelineCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952381"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5702 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataGraphPipelineSessionARM>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDataGraphPipelineSessionARM(DataGraphPipelineSessionCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952382"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionBindPointRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5708 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataGraphPipelineSessionBindPointRequirementARM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionBindPointRequirementsARM(const DataGraphPipelineSessionBindPointRequirementsInfoARM & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952383"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5713 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM(const DataGraphPipelineSessionMemoryRequirementsInfoARM & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952384"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5719 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineSessionMemoryRequirementsARM(const DataGraphPipelineSessionMemoryRequirementsInfoARM & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952385"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindDataGraphPipelineSessionMemoryARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5724 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindDataGraphPipelineSessionMemoryARM(ArrayProxy<const BindDataGraphPipelineSessionMemoryInfoARM> const & bindInfos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952386"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineAvailablePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5729 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataGraphPipelinePropertyARM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelineAvailablePropertiesARM(const DataGraphPipelineInfoARM & pipelineInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952387"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelinePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5733 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDataGraphPipelinePropertiesARM(const DataGraphPipelineInfoARM * pPipelineInfo,uint32_t propertiesCount,DataGraphPipelinePropertyQueryResultARM * pProperties) const
```

Комментарий исходника

```
wrapper function for command vkGetDataGraphPipelinePropertiesARM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDataGraphPipelinePropertiesARM.html
```

<a id="sym-1952388"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5742 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX(const struct _screen_buffer * buffer,ScreenBufferPropertiesQNX * pProperties) const
```

Комментарий исходника

```
wrapper function for command vkGetScreenBufferPropertiesQNX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetScreenBufferPropertiesQNX.html
```

<a id="sym-1952389"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5747 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ScreenBufferPropertiesQNX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX(const struct _screen_buffer & buffer) const
```

Комментарий исходника

```
wrapper function for command vkGetScreenBufferPropertiesQNX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetScreenBufferPropertiesQNX.html
```

<a id="sym-1952390"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5753 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getScreenBufferPropertiesQNX(const struct _screen_buffer & buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952391"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5761 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<std::vector<uint64_t>,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampsKHR(ArrayProxy<const CalibratedTimestampInfoKHR> const & timestampInfos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952392"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5766 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::pair<uint64_t,uint64_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getCalibratedTimestampKHR(const CalibratedTimestampInfoKHR & timestampInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952393"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5773 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ExternalComputeQueueNV>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createExternalComputeQueueNV(ExternalComputeQueueCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952394"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getClusterAccelerationStructureBuildSizesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5781 · prototype

```
VULKAN_HPP_NODISCARD AccelerationStructureBuildSizesInfoKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getClusterAccelerationStructureBuildSizesNV(const ClusterAccelerationStructureInputInfoNV & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952395"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPartitionedAccelerationStructuresBuildSizesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5788 · prototype

```
VULKAN_HPP_NODISCARD AccelerationStructureBuildSizesInfoKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPartitionedAccelerationStructuresBuildSizesNV(const PartitionedAccelerationStructureInstancesInputNV & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952396"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5795 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT(const GeneratedCommandsMemoryRequirementsInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952397"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5801 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGeneratedCommandsMemoryRequirementsEXT(const GeneratedCommandsMemoryRequirementsInfoEXT & info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952398"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5806 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<IndirectCommandsLayoutEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectCommandsLayoutEXT(IndirectCommandsLayoutCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952399"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5812 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<IndirectExecutionSetEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createIndirectExecutionSetEXT(IndirectExecutionSetCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952400"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5819 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandleEXT(const MemoryGetMetalHandleInfoEXT & getMetalHandleInfo) const
```

Комментарий исходника

```
wrapper function for command vkGetMemoryMetalHandleEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetMemoryMetalHandleEXT.html
```

<a id="sym-1952401"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5825 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<MemoryMetalHandlePropertiesEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryMetalHandlePropertiesEXT(ExternalMemoryHandleTypeFlagBits handleType,HandleType const & handle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952402"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5852 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(Device const & device,AccelerationStructureCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 5852–5857

```
5856 Записывает в *this значение device.createAccelerationStructureKHR( createInfo, allocator )
```

<a id="sym-1952403"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5860 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(Device const & device,VkAccelerationStructureKHR accelerationStructure,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 5860–5868

```
5863 Инициализирует — : m_device( device ) , m_accelerationStructureKHR( accelerationStructure ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
5867 Пустое тело функции.
```

<a id="sym-1952404"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5870 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(std::nullptr_t)
```

AST · строки 5870–5870

```
5870 Пустое тело функции.
```

<a id="sym-1952405"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::~AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5872 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::~AccelerationStructureKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5872–5875

```
5874 Вызывает clear()
```

<a id="sym-1952406"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5877 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR()
```

Явное объявление · строки 5877–5877

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952407"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5878 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(AccelerationStructureKHR const &)
```

Явное объявление · строки 5878–5878

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952408"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5880 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::AccelerationStructureKHR(AccelerationStructureKHR && rhs)
```

AST · строки 5880–5886

```
5881 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_accelerationStructureKHR( exchange( rhs.m_accelerationStructureKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
5885 Пустое тело функции.
```

<a id="sym-1952409"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5888 · prototype

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator =(AccelerationStructureKHR const &)
```

Явное объявление · строки 5888–5888

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952410"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5890 · function

```
AccelerationStructureKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator =(AccelerationStructureKHR && rhs)
```

Границы Ctags · строки 5890–5900

```
5892 Если ( this != &rhs )
5894   Вызывает std::swap( m_device, rhs.m_device )
5895   Вызывает std::swap( m_accelerationStructureKHR, rhs.m_accelerationStructureKHR )
5896   Вызывает std::swap( m_allocator, rhs.m_allocator )
5897   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
5899 Возвращает *this
```

<a id="sym-1952411"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5902 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator *() const
```

Границы Ctags · строки 5902–5905

```
5904 Возвращает m_accelerationStructureKHR
```

<a id="sym-1952412"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5907 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_accelerationStructureKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5907–5910

```
5909 Возвращает std::move( m_accelerationStructureKHR )
```

<a id="sym-1952413"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator VULKAN_HPP_NAMESPACE::AccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5912 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::operator VULKAN_HPP_NAMESPACE::AccelerationStructureKHR() const
```

Границы Ctags · строки 5912–5915

```
5914 Возвращает m_accelerationStructureKHR
```

<a id="sym-1952414"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5917 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::clear()
```

Границы Ctags · строки 5917–5929

```
5919 Если ( m_accelerationStructureKHR )
5921   Вызывает getDispatcher()->vkDestroyAccelerationStructureKHR( static_cast<VkDevice>( m_device ), static_cast<VkAccelerationStructureKHR>( m_accelerationStructureKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
5925 Записывает в m_device значение nullptr
5926 Записывает в m_accelerationStructureKHR значение nullptr
5927 Записывает в m_allocator значение nullptr
5928 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952415"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5931 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::release()
```

AST · строки 5931–5937

```
5933 Записывает в m_device значение nullptr
5934 Записывает в m_allocator значение nullptr
5935 Записывает в m_dispatcher значение nullptr
5936 Возвращает exchange( m_accelerationStructureKHR, nullptr )
```

<a id="sym-1952416"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5939 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::getDevice() const
```

AST · строки 5939–5942

```
5941 Возвращает m_device
```

<a id="sym-1952417"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5944 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::getDispatcher() const
```

AST · строки 5944–5948

```
5946 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
5947 Возвращает m_dispatcher
```

<a id="sym-1952418"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5950 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureKHR::swap(AccelerationStructureKHR & rhs)
```

AST · строки 5950–5956

```
5952 Вызывает std::swap( m_device, rhs.m_device )
5953 Вызывает std::swap( m_accelerationStructureKHR, rhs.m_accelerationStructureKHR )
5954 Вызывает std::swap( m_allocator, rhs.m_allocator )
5955 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952419"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5983 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(Device const & device,AccelerationStructureCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 5983–5988

```
5987 Записывает в *this значение device.createAccelerationStructureNV( createInfo, allocator )
```

<a id="sym-1952420"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5991 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(Device const & device,VkAccelerationStructureNV accelerationStructure,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 5991–5997

```
5992 Инициализирует — : m_device( device ) , m_accelerationStructureNV( accelerationStructure ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
5996 Пустое тело функции.
```

<a id="sym-1952421"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 5999 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(std::nullptr_t)
```

AST · строки 5999–5999

```
5999 Пустое тело функции.
```

<a id="sym-1952422"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::~AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6001 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::~AccelerationStructureNV()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6001–6004

```
6003 Вызывает clear()
```

<a id="sym-1952423"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6006 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV()
```

Явное объявление · строки 6006–6006

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952424"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6007 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(AccelerationStructureNV const &)
```

Явное объявление · строки 6007–6007

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952425"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6009 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::AccelerationStructureNV(AccelerationStructureNV && rhs)
```

AST · строки 6009–6015

```
6010 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_accelerationStructureNV( exchange( rhs.m_accelerationStructureNV, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
6014 Пустое тело функции.
```

<a id="sym-1952426"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6017 · prototype

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator =(AccelerationStructureNV const &)
```

Явное объявление · строки 6017–6017

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952427"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6019 · function

```
AccelerationStructureNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator =(AccelerationStructureNV && rhs)
```

Границы Ctags · строки 6019–6029

```
6021 Если ( this != &rhs )
6023   Вызывает std::swap( m_device, rhs.m_device )
6024   Вызывает std::swap( m_accelerationStructureNV, rhs.m_accelerationStructureNV )
6025   Вызывает std::swap( m_allocator, rhs.m_allocator )
6026   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
6028 Возвращает *this
```

<a id="sym-1952428"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6031 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator *() const
```

Границы Ctags · строки 6031–6034

```
6033 Возвращает m_accelerationStructureNV
```

<a id="sym-1952429"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6036 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator *() const
```

Возвращает результат std::move с аргументами  m_accelerationStructureNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6036–6039

```
6038 Возвращает std::move( m_accelerationStructureNV )
```

<a id="sym-1952430"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator VULKAN_HPP_NAMESPACE::AccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6041 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::operator VULKAN_HPP_NAMESPACE::AccelerationStructureNV() const
```

Границы Ctags · строки 6041–6044

```
6043 Возвращает m_accelerationStructureNV
```

<a id="sym-1952431"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6046 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::clear()
```

Границы Ctags · строки 6046–6058

```
6048 Если ( m_accelerationStructureNV )
6050   Вызывает getDispatcher()->vkDestroyAccelerationStructureNV( static_cast<VkDevice>( m_device ), static_cast<VkAccelerationStructureNV>( m_accelerationStructureNV ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
6054 Записывает в m_device значение nullptr
6055 Записывает в m_accelerationStructureNV значение nullptr
6056 Записывает в m_allocator значение nullptr
6057 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952432"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6060 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureNV VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::release()
```

AST · строки 6060–6066

```
6062 Записывает в m_device значение nullptr
6063 Записывает в m_allocator значение nullptr
6064 Записывает в m_dispatcher значение nullptr
6065 Возвращает exchange( m_accelerationStructureNV, nullptr )
```

<a id="sym-1952433"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6068 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getDevice() const
```

AST · строки 6068–6071

```
6070 Возвращает m_device
```

<a id="sym-1952434"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6073 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getDispatcher() const
```

AST · строки 6073–6077

```
6075 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
6076 Возвращает m_dispatcher
```

<a id="sym-1952435"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6079 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::swap(AccelerationStructureNV & rhs)
```

AST · строки 6079–6085

```
6081 Вызывает std::swap( m_device, rhs.m_device )
6082 Вызывает std::swap( m_accelerationStructureNV, rhs.m_accelerationStructureNV )
6083 Вызывает std::swap( m_allocator, rhs.m_allocator )
6084 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952436"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6092 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle(size_t dataSize) const
```

Комментарий исходника

```
wrapper function for command vkGetAccelerationStructureHandleNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetAccelerationStructureHandleNV.html
```

<a id="sym-1952437"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6097 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::AccelerationStructureNV::getHandle() const
```

Комментарий исходника

```
wrapper function for command vkGetAccelerationStructureHandleNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetAccelerationStructureHandleNV.html
```

<a id="sym-1952438"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6124 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer(Device const & device,BufferCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6124–6127

```
6126 Записывает в *this значение device.createBuffer( createInfo, allocator )
```

<a id="sym-1952439"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6130 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer(Device const & device,VkBuffer buffer,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6130–6133

```
6131 Инициализирует — : m_device( device ), m_buffer( buffer ), m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ), m_dispatcher( device.getDispatcher() )
6132 Пустое тело функции.
```

<a id="sym-1952440"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6135 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer(std::nullptr_t)
```

AST · строки 6135–6135

```
6135 Пустое тело функции.
```

<a id="sym-1952441"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::~Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6137 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::~Buffer()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6137–6140

```
6139 Вызывает clear()
```

<a id="sym-1952442"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6142 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer()
```

Явное объявление · строки 6142–6142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952443"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6143 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer(Buffer const &)
```

Явное объявление · строки 6143–6143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952444"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6145 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer(Buffer && rhs)
```

AST · строки 6145–6151

```
6146 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_buffer( exchange( rhs.m_buffer, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
6150 Пустое тело функции.
```

<a id="sym-1952445"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6153 · prototype

```
Buffer & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator =(Buffer const &)
```

Явное объявление · строки 6153–6153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952446"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6155 · function

```
Buffer & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator =(Buffer && rhs)
```

Границы Ctags · строки 6155–6165

```
6157 Если ( this != &rhs )
6159   Вызывает std::swap( m_device, rhs.m_device )
6160   Вызывает std::swap( m_buffer, rhs.m_buffer )
6161   Вызывает std::swap( m_allocator, rhs.m_allocator )
6162   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
6164 Возвращает *this
```

<a id="sym-1952447"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6167 · function

```
VULKAN_HPP_NAMESPACE::Buffer const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator *() const
```

Границы Ctags · строки 6167–6170

```
6169 Возвращает m_buffer
```

<a id="sym-1952448"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6172 · function

```
VULKAN_HPP_NAMESPACE::Buffer const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator *() const
```

Возвращает результат std::move с аргументами  m_buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6172–6175

```
6174 Возвращает std::move( m_buffer )
```

<a id="sym-1952449"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator VULKAN_HPP_NAMESPACE::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6177 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::operator VULKAN_HPP_NAMESPACE::Buffer() const
```

Границы Ctags · строки 6177–6180

```
6179 Возвращает m_buffer
```

<a id="sym-1952450"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6182 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::clear()
```

Границы Ctags · строки 6182–6193

```
6184 Если ( m_buffer )
6186   Вызывает getDispatcher()->vkDestroyBuffer( static_cast<VkDevice>( m_device ), static_cast<VkBuffer>( m_buffer ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
6189 Записывает в m_device значение nullptr
6190 Записывает в m_buffer значение nullptr
6191 Записывает в m_allocator значение nullptr
6192 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952451"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6195 · function

```
VULKAN_HPP_NAMESPACE::Buffer VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::release()
```

AST · строки 6195–6201

```
6197 Записывает в m_device значение nullptr
6198 Записывает в m_allocator значение nullptr
6199 Записывает в m_dispatcher значение nullptr
6200 Возвращает exchange( m_buffer, nullptr )
```

<a id="sym-1952452"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6203 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getDevice() const
```

AST · строки 6203–6206

```
6205 Возвращает m_device
```

<a id="sym-1952453"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6208 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getDispatcher() const
```

AST · строки 6208–6212

```
6210 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
6211 Возвращает m_dispatcher
```

<a id="sym-1952454"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6214 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::swap(Buffer & rhs)
```

AST · строки 6214–6220

```
6216 Вызывает std::swap( m_device, rhs.m_device )
6217 Вызывает std::swap( m_buffer, rhs.m_buffer )
6218 Вызывает std::swap( m_allocator, rhs.m_allocator )
6219 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952455"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::bindMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6225 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::bindMemory(VULKAN_HPP_NAMESPACE::DeviceMemory memory,DeviceSize memoryOffset) const
```

Комментарий исходника

```
wrapper function for command vkBindBufferMemory, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindBufferMemory.html
```

<a id="sym-1952456"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6229 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getMemoryRequirements() const
```

Комментарий исходника

```
wrapper function for command vkGetBufferMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferMemoryRequirements.html
```

<a id="sym-1952457"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6232 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::Buffer(VULKAN_HPP_NAMESPACE::Device device,VULKAN_HPP_NAMESPACE::Buffer buffer,const AllocationCallbacks * allocator,detail::DeviceDispatcher const * dispatcher)
```

AST · строки 6232–6241

```
6236 Инициализирует — : m_device( exchange( device, {} ) ) , m_buffer( exchange( buffer, {} ) ) , m_allocator( exchange( allocator, {} ) ) , m_dispatcher( exchange( dispatcher, nullptr ) )
6240 Пустое тело функции.
```

<a id="sym-1952458"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6269 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(Device const & device,BufferCollectionCreateInfoFUCHSIA const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6269–6274

```
6273 Записывает в *this значение device.createBufferCollectionFUCHSIA( createInfo, allocator )
```

<a id="sym-1952459"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6277 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(Device const & device,VkBufferCollectionFUCHSIA collection,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6277–6283

```
6278 Инициализирует — : m_device( device ) , m_bufferCollectionFUCHSIA( collection ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
6282 Пустое тело функции.
```

<a id="sym-1952460"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6285 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(std::nullptr_t)
```

AST · строки 6285–6285

```
6285 Пустое тело функции.
```

<a id="sym-1952461"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::~BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6287 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::~BufferCollectionFUCHSIA()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6287–6290

```
6289 Вызывает clear()
```

<a id="sym-1952462"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6292 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA()
```

Явное объявление · строки 6292–6292

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952463"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6293 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(BufferCollectionFUCHSIA const &)
```

Явное объявление · строки 6293–6293

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952464"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6295 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::BufferCollectionFUCHSIA(BufferCollectionFUCHSIA && rhs)
```

AST · строки 6295–6301

```
6296 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_bufferCollectionFUCHSIA( exchange( rhs.m_bufferCollectionFUCHSIA, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
6300 Пустое тело функции.
```

<a id="sym-1952465"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6303 · prototype

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator =(BufferCollectionFUCHSIA const &)
```

Явное объявление · строки 6303–6303

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952466"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6305 · function

```
BufferCollectionFUCHSIA & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator =(BufferCollectionFUCHSIA && rhs)
```

Границы Ctags · строки 6305–6315

```
6307 Если ( this != &rhs )
6309   Вызывает std::swap( m_device, rhs.m_device )
6310   Вызывает std::swap( m_bufferCollectionFUCHSIA, rhs.m_bufferCollectionFUCHSIA )
6311   Вызывает std::swap( m_allocator, rhs.m_allocator )
6312   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
6314 Возвращает *this
```

<a id="sym-1952467"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6317 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator *() const
```

Границы Ctags · строки 6317–6320

```
6319 Возвращает m_bufferCollectionFUCHSIA
```

<a id="sym-1952468"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6322 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator *() const
```

Возвращает результат std::move с аргументами  m_bufferCollectionFUCHSIA . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6322–6325

```
6324 Возвращает std::move( m_bufferCollectionFUCHSIA )
```

<a id="sym-1952469"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6327 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::operator VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA() const
```

Границы Ctags · строки 6327–6330

```
6329 Возвращает m_bufferCollectionFUCHSIA
```

<a id="sym-1952470"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6332 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::clear()
```

Границы Ctags · строки 6332–6344

```
6334 Если ( m_bufferCollectionFUCHSIA )
6336   Вызывает getDispatcher()->vkDestroyBufferCollectionFUCHSIA( static_cast<VkDevice>( m_device ), static_cast<VkBufferCollectionFUCHSIA>( m_bufferCollectionFUCHSIA ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
6340 Записывает в m_device значение nullptr
6341 Записывает в m_bufferCollectionFUCHSIA значение nullptr
6342 Записывает в m_allocator значение nullptr
6343 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952471"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6346 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionFUCHSIA VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::release()
```

AST · строки 6346–6352

```
6348 Записывает в m_device значение nullptr
6349 Записывает в m_allocator значение nullptr
6350 Записывает в m_dispatcher значение nullptr
6351 Возвращает exchange( m_bufferCollectionFUCHSIA, nullptr )
```

<a id="sym-1952472"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6354 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getDevice() const
```

AST · строки 6354–6357

```
6356 Возвращает m_device
```

<a id="sym-1952473"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6359 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getDispatcher() const
```

AST · строки 6359–6363

```
6361 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
6362 Возвращает m_dispatcher
```

<a id="sym-1952474"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6365 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::swap(BufferCollectionFUCHSIA & rhs)
```

AST · строки 6365–6371

```
6367 Вызывает std::swap( m_device, rhs.m_device )
6368 Вызывает std::swap( m_bufferCollectionFUCHSIA, rhs.m_bufferCollectionFUCHSIA )
6369 Вызывает std::swap( m_allocator, rhs.m_allocator )
6370 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952475"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setImageConstraints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6377 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setImageConstraints(const ImageConstraintsInfoFUCHSIA & imageConstraintsInfo) const
```

Комментарий исходника

```
wrapper function for command vkSetBufferCollectionImageConstraintsFUCHSIA, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetBufferCollectionImageConstraintsFUCHSIA.html
```

<a id="sym-1952476"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setBufferConstraints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6381 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::setBufferConstraints(const BufferConstraintsInfoFUCHSIA & bufferConstraintsInfo) const
```

Комментарий исходника

```
wrapper function for command vkSetBufferCollectionBufferConstraintsFUCHSIA, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetBufferCollectionBufferConstraintsFUCHSIA.html
```

<a id="sym-1952477"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6385 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<BufferCollectionPropertiesFUCHSIA>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferCollectionFUCHSIA::getProperties() const
```

Комментарий исходника

```
wrapper function for command vkGetBufferCollectionPropertiesFUCHSIA, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetBufferCollectionPropertiesFUCHSIA.html
```

<a id="sym-1952478"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6414 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView(Device const & device,BufferViewCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6414–6417

```
6416 Записывает в *this значение device.createBufferView( createInfo, allocator )
```

<a id="sym-1952479"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6420 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView(Device const & device,VkBufferView bufferView,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6420–6426

```
6421 Инициализирует — : m_device( device ) , m_bufferView( bufferView ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
6425 Пустое тело функции.
```

<a id="sym-1952480"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6428 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView(std::nullptr_t)
```

AST · строки 6428–6428

```
6428 Пустое тело функции.
```

<a id="sym-1952481"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::~BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6430 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::~BufferView()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6430–6433

```
6432 Вызывает clear()
```

<a id="sym-1952482"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6435 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView()
```

Явное объявление · строки 6435–6435

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952483"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6436 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView(BufferView const &)
```

Явное объявление · строки 6436–6436

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952484"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6438 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::BufferView(BufferView && rhs)
```

AST · строки 6438–6444

```
6439 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_bufferView( exchange( rhs.m_bufferView, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
6443 Пустое тело функции.
```

<a id="sym-1952485"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6446 · prototype

```
BufferView & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator =(BufferView const &)
```

Явное объявление · строки 6446–6446

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952486"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6448 · function

```
BufferView & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator =(BufferView && rhs)
```

Границы Ctags · строки 6448–6458

```
6450 Если ( this != &rhs )
6452   Вызывает std::swap( m_device, rhs.m_device )
6453   Вызывает std::swap( m_bufferView, rhs.m_bufferView )
6454   Вызывает std::swap( m_allocator, rhs.m_allocator )
6455   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
6457 Возвращает *this
```

<a id="sym-1952487"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6460 · function

```
VULKAN_HPP_NAMESPACE::BufferView const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator *() const
```

Границы Ctags · строки 6460–6463

```
6462 Возвращает m_bufferView
```

<a id="sym-1952488"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6465 · function

```
VULKAN_HPP_NAMESPACE::BufferView const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator *() const
```

Возвращает результат std::move с аргументами  m_bufferView . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6465–6468

```
6467 Возвращает std::move( m_bufferView )
```

<a id="sym-1952489"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator VULKAN_HPP_NAMESPACE::BufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6470 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::operator VULKAN_HPP_NAMESPACE::BufferView() const
```

Границы Ctags · строки 6470–6473

```
6472 Возвращает m_bufferView
```

<a id="sym-1952490"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6475 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::clear()
```

Границы Ctags · строки 6475–6486

```
6477 Если ( m_bufferView )
6479   Вызывает getDispatcher()->vkDestroyBufferView( static_cast<VkDevice>( m_device ), static_cast<VkBufferView>( m_bufferView ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
6482 Записывает в m_device значение nullptr
6483 Записывает в m_bufferView значение nullptr
6484 Записывает в m_allocator значение nullptr
6485 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952491"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6488 · function

```
VULKAN_HPP_NAMESPACE::BufferView VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::release()
```

AST · строки 6488–6494

```
6490 Записывает в m_device значение nullptr
6491 Записывает в m_allocator значение nullptr
6492 Записывает в m_dispatcher значение nullptr
6493 Возвращает exchange( m_bufferView, nullptr )
```

<a id="sym-1952492"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6496 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::getDevice() const
```

AST · строки 6496–6499

```
6498 Возвращает m_device
```

<a id="sym-1952493"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6501 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::getDispatcher() const
```

AST · строки 6501–6505

```
6503 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
6504 Возвращает m_dispatcher
```

<a id="sym-1952494"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6507 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::BufferView::swap(BufferView & rhs)
```

AST · строки 6507–6513

```
6509 Вызывает std::swap( m_device, rhs.m_device )
6510 Вызывает std::swap( m_bufferView, rhs.m_bufferView )
6511 Вызывает std::swap( m_allocator, rhs.m_allocator )
6512 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952495"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6540 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool(Device const & device,CommandPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6540–6543

```
6542 Записывает в *this значение device.createCommandPool( createInfo, allocator )
```

<a id="sym-1952496"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6546 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool(Device const & device,VkCommandPool commandPool,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 6546–6552

```
6547 Инициализирует — : m_device( device ) , m_commandPool( commandPool ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
6551 Пустое тело функции.
```

<a id="sym-1952497"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6554 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool(std::nullptr_t)
```

AST · строки 6554–6554

```
6554 Пустое тело функции.
```

<a id="sym-1952498"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::~CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6556 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::~CommandPool()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6556–6559

```
6558 Вызывает clear()
```

<a id="sym-1952499"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6561 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool()
```

Явное объявление · строки 6561–6561

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952500"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6562 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool(CommandPool const &)
```

Явное объявление · строки 6562–6562

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952501"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6564 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::CommandPool(CommandPool && rhs)
```

AST · строки 6564–6570

```
6565 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_commandPool( exchange( rhs.m_commandPool, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
6569 Пустое тело функции.
```

<a id="sym-1952502"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6572 · prototype

```
CommandPool & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator =(CommandPool const &)
```

Явное объявление · строки 6572–6572

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952503"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6574 · function

```
CommandPool & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator =(CommandPool && rhs)
```

Границы Ctags · строки 6574–6584

```
6576 Если ( this != &rhs )
6578   Вызывает std::swap( m_device, rhs.m_device )
6579   Вызывает std::swap( m_commandPool, rhs.m_commandPool )
6580   Вызывает std::swap( m_allocator, rhs.m_allocator )
6581   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
6583 Возвращает *this
```

<a id="sym-1952504"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6586 · function

```
VULKAN_HPP_NAMESPACE::CommandPool const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator *() const
```

Границы Ctags · строки 6586–6589

```
6588 Возвращает m_commandPool
```

<a id="sym-1952505"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6591 · function

```
VULKAN_HPP_NAMESPACE::CommandPool const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator *() const
```

Возвращает результат std::move с аргументами  m_commandPool . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6591–6594

```
6593 Возвращает std::move( m_commandPool )
```

<a id="sym-1952506"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator VULKAN_HPP_NAMESPACE::CommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6596 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::operator VULKAN_HPP_NAMESPACE::CommandPool() const
```

Границы Ctags · строки 6596–6599

```
6598 Возвращает m_commandPool
```

<a id="sym-1952507"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6601 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::clear()
```

Границы Ctags · строки 6601–6612

```
6603 Если ( m_commandPool )
6605   Вызывает getDispatcher()->vkDestroyCommandPool( static_cast<VkDevice>( m_device ), static_cast<VkCommandPool>( m_commandPool ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
6608 Записывает в m_device значение nullptr
6609 Записывает в m_commandPool значение nullptr
6610 Записывает в m_allocator значение nullptr
6611 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952508"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6614 · function

```
VULKAN_HPP_NAMESPACE::CommandPool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::release()
```

AST · строки 6614–6620

```
6616 Записывает в m_device значение nullptr
6617 Записывает в m_allocator значение nullptr
6618 Записывает в m_dispatcher значение nullptr
6619 Возвращает exchange( m_commandPool, nullptr )
```

<a id="sym-1952509"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6622 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::getDevice() const
```

AST · строки 6622–6625

```
6624 Возвращает m_device
```

<a id="sym-1952510"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6627 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::getDispatcher() const
```

AST · строки 6627–6631

```
6629 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
6630 Возвращает m_dispatcher
```

<a id="sym-1952511"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6633 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::swap(CommandPool & rhs)
```

AST · строки 6633–6639

```
6635 Вызывает std::swap( m_device, rhs.m_device )
6636 Вызывает std::swap( m_commandPool, rhs.m_commandPool )
6637 Вызывает std::swap( m_allocator, rhs.m_allocator )
6638 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952512"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6680 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer(Device const & device,VkCommandBuffer commandBuffer,VkCommandPool commandPool)
```

AST · строки 6680–6683

```
6681 Инициализирует — : m_device( device ), m_commandPool( commandPool ), m_commandBuffer( commandBuffer ), m_dispatcher( device.getDispatcher() )
6682 Пустое тело функции.
```

<a id="sym-1952513"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6685 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer(std::nullptr_t)
```

AST · строки 6685–6685

```
6685 Пустое тело функции.
```

<a id="sym-1952514"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::~CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6687 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::~CommandBuffer()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6687–6690

```
6689 Вызывает clear()
```

<a id="sym-1952515"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6692 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer()
```

Явное объявление · строки 6692–6692

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952516"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6693 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer(CommandBuffer const &)
```

Явное объявление · строки 6693–6693

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952517"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6695 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::CommandBuffer(CommandBuffer && rhs)
```

AST · строки 6695–6701

```
6696 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_commandPool( exchange( rhs.m_commandPool, {} ) ) , m_commandBuffer( exchange( rhs.m_commandBuffer, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
6700 Пустое тело функции.
```

<a id="sym-1952518"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6703 · prototype

```
CommandBuffer & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator =(CommandBuffer const &)
```

Явное объявление · строки 6703–6703

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952519"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6705 · function

```
CommandBuffer & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator =(CommandBuffer && rhs)
```

Границы Ctags · строки 6705–6715

```
6707 Если ( this != &rhs )
6709   Вызывает std::swap( m_device, rhs.m_device )
6710   Вызывает std::swap( m_commandPool, rhs.m_commandPool )
6711   Вызывает std::swap( m_commandBuffer, rhs.m_commandBuffer )
6712   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
6714 Возвращает *this
```

<a id="sym-1952520"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6717 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator *() const
```

Границы Ctags · строки 6717–6720

```
6719 Возвращает m_commandBuffer
```

<a id="sym-1952521"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6722 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator *() const
```

Возвращает результат std::move с аргументами  m_commandBuffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6722–6725

```
6724 Возвращает std::move( m_commandBuffer )
```

<a id="sym-1952522"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator VULKAN_HPP_NAMESPACE::CommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6727 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::operator VULKAN_HPP_NAMESPACE::CommandBuffer() const
```

Границы Ctags · строки 6727–6730

```
6729 Возвращает m_commandBuffer
```

<a id="sym-1952523"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6732 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clear()
```

Границы Ctags · строки 6732–6743

```
6734 Если ( m_commandBuffer )
6736   Вызывает getDispatcher()->vkFreeCommandBuffers( static_cast<VkDevice>( m_device ), static_cast<VkCommandPool>( m_commandPool ), 1, reinterpret_cast<VkCommandBuffer const *>( &m_commandBuffer ) )
6739 Записывает в m_device значение nullptr
6740 Записывает в m_commandPool значение nullptr
6741 Записывает в m_commandBuffer значение nullptr
6742 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952524"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6745 · function

```
VULKAN_HPP_NAMESPACE::CommandBuffer VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::release()
```

AST · строки 6745–6751

```
6747 Записывает в m_device значение nullptr
6748 Записывает в m_commandPool значение nullptr
6749 Записывает в m_dispatcher значение nullptr
6750 Возвращает exchange( m_commandBuffer, nullptr )
```

<a id="sym-1952525"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6753 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::getDevice() const
```

AST · строки 6753–6756

```
6755 Возвращает m_device
```

<a id="sym-1952526"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6758 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::getDispatcher() const
```

AST · строки 6758–6762

```
6760 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
6761 Возвращает m_dispatcher
```

<a id="sym-1952527"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6764 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::swap(CommandBuffer & rhs)
```

AST · строки 6764–6770

```
6766 Вызывает std::swap( m_device, rhs.m_device )
6767 Вызывает std::swap( m_commandPool, rhs.m_commandPool )
6768 Вызывает std::swap( m_commandBuffer, rhs.m_commandBuffer )
6769 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952528"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::begin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6775 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::begin(const CommandBufferBeginInfo & beginInfo) const
```

Комментарий исходника

```
wrapper function for command vkBeginCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBeginCommandBuffer.html
```

<a id="sym-1952529"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6778 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::end() const
```

Комментарий исходника

```
wrapper function for command vkEndCommandBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkEndCommandBuffer.html
```

<a id="sym-1952530"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6784 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer(VULKAN_HPP_NAMESPACE::Buffer srcBuffer,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,ArrayProxy<const BufferCopy> const & regions) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer.html
```

<a id="sym-1952531"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6789 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageCopy> const & regions) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage.html
```

<a id="sym-1952532"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6796 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage(VULKAN_HPP_NAMESPACE::Buffer srcBuffer,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const BufferImageCopy> const & regions) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage.html
```

<a id="sym-1952533"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6802 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,ArrayProxy<const BufferImageCopy> const & regions) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer.html
```

<a id="sym-1952534"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updateBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6809 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updateBuffer(VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,ArrayProxy<const DataType> const & data) const
```

Комментарий исходника

```
wrapper function for command vkCmdUpdateBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdUpdateBuffer.html
```

<a id="sym-1952535"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::fillBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6812 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::fillBuffer(VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,DeviceSize size,uint32_t data) const
```

Комментарий исходника

```
wrapper function for command vkCmdFillBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdFillBuffer.html
```

<a id="sym-1952536"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6815 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier(PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,DependencyFlags dependencyFlags,ArrayProxy<const MemoryBarrier> const & memoryBarriers,ArrayProxy<const BufferMemoryBarrier> const & bufferMemoryBarriers,ArrayProxy<const ImageMemoryBarrier> const & imageMemoryBarriers) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier.html
```

<a id="sym-1952537"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6828 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQuery(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndQuery, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndQuery.html
```

<a id="sym-1952538"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6831 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetQueryPool(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery,uint32_t queryCount) const
```

Комментарий исходника

```
wrapper function for command vkCmdResetQueryPool, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResetQueryPool.html
```

<a id="sym-1952539"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6834 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp(PipelineStageFlagBits pipelineStage,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteTimestamp, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteTimestamp.html
```

<a id="sym-1952540"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6846 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeCommands(ArrayProxy<const VULKAN_HPP_NAMESPACE::CommandBuffer> const & commandBuffers) const
```

Комментарий исходника

```
wrapper function for command vkCmdExecuteCommands, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdExecuteCommands.html
```

<a id="sym-1952541"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6849 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipeline(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::Pipeline pipeline) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindPipeline, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindPipeline.html
```

<a id="sym-1952542"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6852 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t firstSet,ArrayProxy<const VULKAN_HPP_NAMESPACE::DescriptorSet> const & descriptorSets,ArrayProxy<const uint32_t> const & dynamicOffsets) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets.html
```

<a id="sym-1952543"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearColorImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6859 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearColorImage(VULKAN_HPP_NAMESPACE::Image image,ImageLayout imageLayout,const ClearColorValue & color,ArrayProxy<const ImageSubresourceRange> const & ranges) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearColorImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearColorImage.html
```

<a id="sym-1952544"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6865 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatch(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatch, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatch.html
```

<a id="sym-1952545"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6868 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchIndirect(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchIndirect, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchIndirect.html
```

<a id="sym-1952546"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6877 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents(ArrayProxy<const VULKAN_HPP_NAMESPACE::Event> const & events,PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,ArrayProxy<const MemoryBarrier> const & memoryBarriers,ArrayProxy<const BufferMemoryBarrier> const & bufferMemoryBarriers,ArrayProxy<const ImageMemoryBarrier> const & imageMemoryBarriers) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents.html
```

<a id="sym-1952547"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6886 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants(VULKAN_HPP_NAMESPACE::PipelineLayout layout,ShaderStageFlags stageFlags,uint32_t offset,ArrayProxy<const ValuesType> const & values) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants.html
```

<a id="sym-1952548"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6892 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewport(uint32_t firstViewport,ArrayProxy<const Viewport> const & viewports) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewport, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewport.html
```

<a id="sym-1952549"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6895 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissor(uint32_t firstScissor,ArrayProxy<const Rect2D> const & scissors) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissor, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissor.html
```

<a id="sym-1952550"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6898 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineWidth(float lineWidth) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineWidth, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineWidth.html
```

<a id="sym-1952551"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6901 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias(float depthBiasConstantFactor,float depthBiasClamp,float depthBiasSlopeFactor) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBias, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBias.html
```

<a id="sym-1952552"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setBlendConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6904 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setBlendConstants(const float blendConstants[4]) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetBlendConstants, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetBlendConstants.html
```

<a id="sym-1952553"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6907 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBounds(float minDepthBounds,float maxDepthBounds) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBounds, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBounds.html
```

<a id="sym-1952554"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilCompareMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6910 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilCompareMask(StencilFaceFlags faceMask,uint32_t compareMask) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilCompareMask, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilCompareMask.html
```

<a id="sym-1952555"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6913 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilWriteMask(StencilFaceFlags faceMask,uint32_t writeMask) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilWriteMask, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilWriteMask.html
```

<a id="sym-1952556"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6916 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilReference(StencilFaceFlags faceMask,uint32_t reference) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilReference, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilReference.html
```

<a id="sym-1952557"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6919 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,IndexType indexType) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindIndexBuffer, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindIndexBuffer.html
```

<a id="sym-1952558"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6922 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers.html
```

<a id="sym-1952559"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::draw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6927 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::draw(uint32_t vertexCount,uint32_t instanceCount,uint32_t firstVertex,uint32_t firstInstance) const
```

Комментарий исходника

```
wrapper function for command vkCmdDraw, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDraw.html
```

<a id="sym-1952560"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexed

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6931 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexed(uint32_t indexCount,uint32_t instanceCount,uint32_t firstIndex,int32_t vertexOffset,uint32_t firstInstance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952561"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6934 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirect(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirect, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirect.html
```

<a id="sym-1952562"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6937 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirect(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndexedIndirect, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndexedIndirect.html
```

<a id="sym-1952563"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6940 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageBlit> const & regions,Filter filter) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage.html
```

<a id="sym-1952564"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearDepthStencilImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6949 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearDepthStencilImage(VULKAN_HPP_NAMESPACE::Image image,ImageLayout imageLayout,const ClearDepthStencilValue & depthStencil,ArrayProxy<const ImageSubresourceRange> const & ranges) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearDepthStencilImage, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearDepthStencilImage.html
```

<a id="sym-1952565"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6955 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearAttachments(ArrayProxy<const ClearAttachment> const & attachments,ArrayProxy<const ClearRect> const & rects) const
```

Комментарий исходника

```
wrapper function for command vkCmdClearAttachments, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdClearAttachments.html
```

<a id="sym-1952566"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6958 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageResolve> const & regions) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage.html
```

<a id="sym-1952567"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6965 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass(const RenderPassBeginInfo & renderPassBegin,SubpassContents contents) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass.html
```

<a id="sym-1952568"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6968 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass(SubpassContents contents) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass.html
```

<a id="sym-1952569"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6971 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass() const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass.html
```

<a id="sym-1952570"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6976 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMask(uint32_t deviceMask) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDeviceMask, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDeviceMask.html
```

<a id="sym-1952571"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6979 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBase(uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchBase, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchBase.html
```

<a id="sym-1952572"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6985 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCount(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectCount.html
```

<a id="sym-1952573"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 6994 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCount(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndexedIndirectCount, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndexedIndirectCount.html
```

<a id="sym-1952574"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7002 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2(const RenderPassBeginInfo & renderPassBegin,const SubpassBeginInfo & subpassBeginInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass2.html
```

<a id="sym-1952575"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7005 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2(const SubpassBeginInfo & subpassBeginInfo,const SubpassEndInfo & subpassEndInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass2.html
```

<a id="sym-1952576"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7008 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2(const SubpassEndInfo & subpassEndInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass2.html
```

<a id="sym-1952577"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7013 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2(const DependencyInfo & dependencyInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier2.html
```

<a id="sym-1952578"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7016 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2(PipelineStageFlags2 stage,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteTimestamp2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteTimestamp2.html
```

<a id="sym-1952579"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7019 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2(const CopyBufferInfo2 & copyBufferInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer2.html
```

<a id="sym-1952580"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7022 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2(const CopyImageInfo2 & copyImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage2.html
```

<a id="sym-1952581"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7025 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2(const CopyBufferToImageInfo2 & copyBufferToImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage2.html
```

<a id="sym-1952582"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7028 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2(const CopyImageToBufferInfo2 & copyImageToBufferInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer2.html
```

<a id="sym-1952583"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7031 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2(VULKAN_HPP_NAMESPACE::Event event,const DependencyInfo & dependencyInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetEvent2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetEvent2.html
```

<a id="sym-1952584"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7037 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2(ArrayProxy<const VULKAN_HPP_NAMESPACE::Event> const & events,ArrayProxy<const DependencyInfo> const & dependencyInfos) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents2.html
```

<a id="sym-1952585"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7040 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2(const BlitImageInfo2 & blitImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage2.html
```

<a id="sym-1952586"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7043 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2(const ResolveImageInfo2 & resolveImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage2.html
```

<a id="sym-1952587"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7046 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRendering(const RenderingInfo & renderingInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRendering, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRendering.html
```

<a id="sym-1952588"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7049 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering() const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering.html
```

<a id="sym-1952589"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7055 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFace(FrontFace frontFace) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetFrontFace, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetFrontFace.html
```

<a id="sym-1952590"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopology

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7058 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopology(PrimitiveTopology primitiveTopology) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPrimitiveTopology, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPrimitiveTopology.html
```

<a id="sym-1952591"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7061 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCount(ArrayProxy<const Viewport> const & viewports) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWithCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWithCount.html
```

<a id="sym-1952592"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7064 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCount(ArrayProxy<const Rect2D> const & scissors) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissorWithCount, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissorWithCount.html
```

<a id="sym-1952593"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7067 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),ArrayProxy<const DeviceSize> const & strides VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers2.html
```

<a id="sym-1952594"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7074 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnable(Bool32 depthTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthTestEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthTestEnable.html
```

<a id="sym-1952595"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7077 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnable(Bool32 depthWriteEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthWriteEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthWriteEnable.html
```

<a id="sym-1952596"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7080 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOp(CompareOp depthCompareOp) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthCompareOp, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthCompareOp.html
```

<a id="sym-1952597"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7084 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnable(Bool32 depthBoundsTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBoundsTestEnable, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBoundsTestEnable.html
```

<a id="sym-1952598"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7087 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnable(Bool32 stencilTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilTestEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilTestEnable.html
```

<a id="sym-1952599"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7090 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOp(StencilFaceFlags faceMask,StencilOp failOp,StencilOp passOp,StencilOp depthFailOp,CompareOp compareOp) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilOp, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilOp.html
```

<a id="sym-1952600"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7094 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnable(Bool32 rasterizerDiscardEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRasterizerDiscardEnable, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRasterizerDiscardEnable.html
```

<a id="sym-1952601"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7097 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnable(Bool32 depthBiasEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBiasEnable, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBiasEnable.html
```

<a id="sym-1952602"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7101 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnable(Bool32 primitiveRestartEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPrimitiveRestartEnable, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPrimitiveRestartEnable.html
```

<a id="sym-1952603"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7106 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,ArrayProxy<const WriteDescriptorSet> const & descriptorWrites) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet.html
```

<a id="sym-1952604"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7114 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,DataType const & data) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetWithTemplate, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetWithTemplate.html
```

<a id="sym-1952605"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7120 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2(const BindDescriptorSetsInfo & bindDescriptorSetsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets2.html
```

<a id="sym-1952606"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7123 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2(const PushConstantsInfo & pushConstantsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants2.html
```

<a id="sym-1952607"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7126 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2(const PushDescriptorSetInfo & pushDescriptorSetInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet2.html
```

<a id="sym-1952608"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7130 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2(const PushDescriptorSetWithTemplateInfo & pushDescriptorSetWithTemplateInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetWithTemplate2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetWithTemplate2.html
```

<a id="sym-1952609"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStipple

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7133 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStipple(uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStipple, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStipple.html
```

<a id="sym-1952610"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7136 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,DeviceSize size,IndexType indexType) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindIndexBuffer2, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindIndexBuffer2.html
```

<a id="sym-1952611"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7140 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocations(const RenderingAttachmentLocationInfo & locationInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRenderingAttachmentLocations, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRenderingAttachmentLocations.html
```

<a id="sym-1952612"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7144 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndices(const RenderingInputAttachmentIndexInfo & inputAttachmentIndexInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRenderingInputAttachmentIndices, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRenderingInputAttachmentIndices.html
```

<a id="sym-1952613"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerBeginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7149 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerBeginEXT(const DebugMarkerMarkerInfoEXT & markerInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerBeginEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerBeginEXT.html
```

<a id="sym-1952614"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerEndEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7152 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerEndEXT() const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerEndEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerEndEXT.html
```

<a id="sym-1952615"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerInsertEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7155 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::debugMarkerInsertEXT(const DebugMarkerMarkerInfoEXT & markerInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDebugMarkerInsertEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDebugMarkerInsertEXT.html
```

<a id="sym-1952616"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7160 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginVideoCodingKHR(const VideoBeginCodingInfoKHR & beginInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginVideoCodingKHR.html
```

<a id="sym-1952617"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7163 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endVideoCodingKHR(const VideoEndCodingInfoKHR & endCodingInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndVideoCodingKHR.html
```

<a id="sym-1952618"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::controlVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7166 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::controlVideoCodingKHR(const VideoCodingControlInfoKHR & codingControlInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdControlVideoCodingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdControlVideoCodingKHR.html
```

<a id="sym-1952619"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7171 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decodeVideoKHR(const VideoDecodeInfoKHR & decodeInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecodeVideoKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecodeVideoKHR.html
```

<a id="sym-1952620"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7177 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTransformFeedbackBuffersEXT(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindTransformFeedbackBuffersEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindTransformFeedbackBuffersEXT.html
```

<a id="sym-1952621"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7184 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginTransformFeedbackEXT(uint32_t firstCounterBuffer,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & counterBuffers,ArrayProxy<const DeviceSize> const & counterBufferOffsets VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginTransformFeedbackEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginTransformFeedbackEXT.html
```

<a id="sym-1952622"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7190 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endTransformFeedbackEXT(uint32_t firstCounterBuffer,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & counterBuffers,ArrayProxy<const DeviceSize> const & counterBufferOffsets VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndTransformFeedbackEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndTransformFeedbackEXT.html
```

<a id="sym-1952623"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7195 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginQueryIndexedEXT(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query,QueryControlFlags flags,uint32_t index) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginQueryIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginQueryIndexedEXT.html
```

<a id="sym-1952624"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7198 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQueryIndexedEXT(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query,uint32_t index) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndQueryIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndQueryIndexedEXT.html
```

<a id="sym-1952625"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectByteCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7202 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectByteCountEXT(uint32_t instanceCount,uint32_t firstInstance,VULKAN_HPP_NAMESPACE::Buffer counterBuffer,DeviceSize counterBufferOffset,uint32_t counterOffset,uint32_t vertexStride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectByteCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectByteCountEXT.html
```

<a id="sym-1952626"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cuLaunchKernelNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7212 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cuLaunchKernelNVX(const CuLaunchInfoNVX & launchInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCuLaunchKernelNVX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCuLaunchKernelNVX.html
```

<a id="sym-1952627"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7217 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountAMD(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectCountAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectCountAMD.html
```

<a id="sym-1952628"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7226 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountAMD(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndexedIndirectCountAMD, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndexedIndirectCountAMD.html
```

<a id="sym-1952629"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7236 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderingKHR(const RenderingInfo & renderingInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderingKHR.html
```

<a id="sym-1952630"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7239 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderingKHR() const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderingKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderingKHR.html
```

<a id="sym-1952631"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMaskKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7244 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMaskKHR(uint32_t deviceMask) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDeviceMaskKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDeviceMaskKHR.html
```

<a id="sym-1952632"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBaseKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7247 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBaseKHR(uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchBaseKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchBaseKHR.html
```

<a id="sym-1952633"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7253 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetKHR(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,ArrayProxy<const WriteDescriptorSet> const & descriptorWrites) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetKHR.html
```

<a id="sym-1952634"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7261 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplateKHR(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set,DataType const & data) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetWithTemplateKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetWithTemplateKHR.html
```

<a id="sym-1952635"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7270 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginConditionalRenderingEXT(const ConditionalRenderingBeginInfoEXT & conditionalRenderingBegin) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginConditionalRenderingEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginConditionalRenderingEXT.html
```

<a id="sym-1952636"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7274 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endConditionalRenderingEXT() const
```

Комментарий исходника

```
wrapper function for command vkCmdEndConditionalRenderingEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndConditionalRenderingEXT.html
```

<a id="sym-1952637"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7279 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingNV(uint32_t firstViewport,ArrayProxy<const ViewportWScalingNV> const & viewportWScalings) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWScalingNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWScalingNV.html
```

<a id="sym-1952638"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7285 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEXT(uint32_t firstDiscardRectangle,ArrayProxy<const Rect2D> const & discardRectangles) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDiscardRectangleEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDiscardRectangleEXT.html
```

<a id="sym-1952639"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7289 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleEnableEXT(Bool32 discardRectangleEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDiscardRectangleEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDiscardRectangleEnableEXT.html
```

<a id="sym-1952640"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7293 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDiscardRectangleModeEXT(DiscardRectangleModeEXT discardRectangleMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDiscardRectangleModeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDiscardRectangleModeEXT.html
```

<a id="sym-1952641"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7298 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2KHR(const RenderPassBeginInfo & renderPassBegin,const SubpassBeginInfo & subpassBeginInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginRenderPass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginRenderPass2KHR.html
```

<a id="sym-1952642"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7301 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2KHR(const SubpassBeginInfo & subpassBeginInfo,const SubpassEndInfo & subpassEndInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdNextSubpass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdNextSubpass2KHR.html
```

<a id="sym-1952643"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7304 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2KHR(const SubpassEndInfo & subpassEndInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRenderPass2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRenderPass2KHR.html
```

<a id="sym-1952644"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7310 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginDebugUtilsLabelEXT.html
```

<a id="sym-1952645"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7313 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endDebugUtilsLabelEXT() const
```

Комментарий исходника

```
wrapper function for command vkCmdEndDebugUtilsLabelEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndDebugUtilsLabelEXT.html
```

<a id="sym-1952646"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7317 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::insertDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdInsertDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdInsertDebugUtilsLabelEXT.html
```

<a id="sym-1952647"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::initializeGraphScratchMemoryAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7324 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::initializeGraphScratchMemoryAMDX(VULKAN_HPP_NAMESPACE::Pipeline executionGraph,DeviceAddress scratch,DeviceSize scratchSize) const
```

Комментарий исходника

```
wrapper function for command vkCmdInitializeGraphScratchMemoryAMDX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdInitializeGraphScratchMemoryAMDX.html
```

<a id="sym-1952648"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7329 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX & countInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchGraphAMDX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchGraphAMDX.html
```

<a id="sym-1952649"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7333 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectAMDX(DeviceAddress scratch,DeviceSize scratchSize,const DispatchGraphCountInfoAMDX & countInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchGraphIndirectAMDX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchGraphIndirectAMDX.html
```

<a id="sym-1952650"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectCountAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7337 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchGraphIndirectCountAMDX(DeviceAddress scratch,DeviceSize scratchSize,DeviceAddress countInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchGraphIndirectCountAMDX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchGraphIndirectCountAMDX.html
```

<a id="sym-1952651"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindSamplerHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7343 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindSamplerHeapEXT(const BindHeapInfoEXT & bindInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindSamplerHeapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindSamplerHeapEXT.html
```

<a id="sym-1952652"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindResourceHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7346 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindResourceHeapEXT(const BindHeapInfoEXT & bindInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindResourceHeapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindResourceHeapEXT.html
```

<a id="sym-1952653"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7349 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDataEXT(const PushDataInfoEXT & pushDataInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDataEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDataEXT.html
```

<a id="sym-1952654"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7354 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEXT(const SampleLocationsInfoEXT & sampleLocationsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleLocationsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleLocationsEXT.html
```

<a id="sym-1952655"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7360 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresKHR(ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const AccelerationStructureBuildRangeInfoKHR * const> const & pBuildRangeInfos) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildAccelerationStructuresKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildAccelerationStructuresKHR.html
```

<a id="sym-1952656"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7365 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructuresIndirectKHR(ArrayProxy<const AccelerationStructureBuildGeometryInfoKHR> const & infos,ArrayProxy<const DeviceAddress> const & indirectDeviceAddresses,ArrayProxy<const uint32_t> const & indirectStrides,ArrayProxy<const uint32_t * const> const & pMaxPrimitiveCounts) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildAccelerationStructuresIndirectKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildAccelerationStructuresIndirectKHR.html
```

<a id="sym-1952657"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7372 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureKHR(const CopyAccelerationStructureInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyAccelerationStructureKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyAccelerationStructureKHR.html
```

<a id="sym-1952658"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7376 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureToMemoryKHR(const CopyAccelerationStructureToMemoryInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyAccelerationStructureToMemoryKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyAccelerationStructureToMemoryKHR.html
```

<a id="sym-1952659"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7380 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToAccelerationStructureKHR(const CopyMemoryToAccelerationStructureInfoKHR & info) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryToAccelerationStructureKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryToAccelerationStructureKHR.html
```

<a id="sym-1952660"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7384 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesKHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureKHR> const & accelerationStructures,QueryType queryType,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteAccelerationStructuresPropertiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteAccelerationStructuresPropertiesKHR.html
```

<a id="sym-1952661"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7392 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysKHR(const StridedDeviceAddressRegionKHR & raygenShaderBindingTable,const StridedDeviceAddressRegionKHR & missShaderBindingTable,const StridedDeviceAddressRegionKHR & hitShaderBindingTable,const StridedDeviceAddressRegionKHR & callableShaderBindingTable,uint32_t width,uint32_t height,uint32_t depth) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysKHR.html
```

<a id="sym-1952662"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7401 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirectKHR(const StridedDeviceAddressRegionKHR & raygenShaderBindingTable,const StridedDeviceAddressRegionKHR & missShaderBindingTable,const StridedDeviceAddressRegionKHR & hitShaderBindingTable,const StridedDeviceAddressRegionKHR & callableShaderBindingTable,DeviceAddress indirectDeviceAddress) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysIndirectKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysIndirectKHR.html
```

<a id="sym-1952663"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRayTracingPipelineStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7409 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRayTracingPipelineStackSizeKHR(uint32_t pipelineStackSize) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRayTracingPipelineStackSizeKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRayTracingPipelineStackSizeKHR.html
```

<a id="sym-1952664"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadingRateImageNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7415 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadingRateImageNV(VULKAN_HPP_NAMESPACE::ImageView imageView,ImageLayout imageLayout) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindShadingRateImageNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindShadingRateImageNV.html
```

<a id="sym-1952665"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7419 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportShadingRatePaletteNV(uint32_t firstViewport,ArrayProxy<const ShadingRatePaletteNV> const & shadingRatePalettes) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportShadingRatePaletteNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportShadingRatePaletteNV.html
```

<a id="sym-1952666"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7424 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoarseSampleOrderNV(CoarseSampleOrderTypeNV sampleOrderType,ArrayProxy<const CoarseSampleOrderCustomNV> const & customSampleOrders) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoarseSampleOrderNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoarseSampleOrderNV.html
```

<a id="sym-1952667"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7431 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildAccelerationStructureNV(const AccelerationStructureInfoNV & info,VULKAN_HPP_NAMESPACE::Buffer instanceData,DeviceSize instanceOffset,Bool32 update,VULKAN_HPP_NAMESPACE::AccelerationStructureNV dst,VULKAN_HPP_NAMESPACE::AccelerationStructureNV src,VULKAN_HPP_NAMESPACE::Buffer scratch,DeviceSize scratchOffset) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildAccelerationStructureNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildAccelerationStructureNV.html
```

<a id="sym-1952668"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7442 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyAccelerationStructureNV(VULKAN_HPP_NAMESPACE::AccelerationStructureNV dst,VULKAN_HPP_NAMESPACE::AccelerationStructureNV src,CopyAccelerationStructureModeKHR mode) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyAccelerationStructureNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyAccelerationStructureNV.html
```

<a id="sym-1952669"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7447 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysNV(VULKAN_HPP_NAMESPACE::Buffer raygenShaderBindingTableBuffer,DeviceSize raygenShaderBindingOffset,VULKAN_HPP_NAMESPACE::Buffer missShaderBindingTableBuffer,DeviceSize missShaderBindingOffset,DeviceSize missShaderBindingStride,VULKAN_HPP_NAMESPACE::Buffer hitShaderBindingTableBuffer,DeviceSize hitShaderBindingOffset,DeviceSize hitShaderBindingStride,VULKAN_HPP_NAMESPACE::Buffer callableShaderBindingTableBuffer,DeviceSize callableShaderBindingOffset,DeviceSize callableShaderBindingStride,uint32_t width,uint32_t height,uint32_t depth) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysNV.html
```

<a id="sym-1952670"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7464 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeAccelerationStructuresPropertiesNV(ArrayProxy<const VULKAN_HPP_NAMESPACE::AccelerationStructureNV> const & accelerationStructures,QueryType queryType,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteAccelerationStructuresPropertiesNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteAccelerationStructuresPropertiesNV.html
```

<a id="sym-1952671"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7472 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCountKHR(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndirectCountKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndirectCountKHR.html
```

<a id="sym-1952672"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7481 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCountKHR(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawIndexedIndirectCountKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawIndexedIndirectCountKHR.html
```

<a id="sym-1952673"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarkerAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7491 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarkerAMD(PipelineStageFlagBits pipelineStage,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,uint32_t marker) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteBufferMarkerAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteBufferMarkerAMD.html
```

<a id="sym-1952674"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarker2AMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7497 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeBufferMarker2AMD(PipelineStageFlags2 stage,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,uint32_t marker) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteBufferMarker2AMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteBufferMarker2AMD.html
```

<a id="sym-1952675"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7505 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksNV(uint32_t taskCount,uint32_t firstTask) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksNV.html
```

<a id="sym-1952676"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7509 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectNV(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksIndirectNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksIndirectNV.html
```

<a id="sym-1952677"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7513 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountNV(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksIndirectCountNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksIndirectCountNV.html
```

<a id="sym-1952678"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7524 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorEnableNV(uint32_t firstExclusiveScissor,ArrayProxy<const Bool32> const & exclusiveScissorEnables) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetExclusiveScissorEnableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetExclusiveScissorEnableNV.html
```

<a id="sym-1952679"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7527 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExclusiveScissorNV(uint32_t firstExclusiveScissor,ArrayProxy<const Rect2D> const & exclusiveScissors) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetExclusiveScissorNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetExclusiveScissorNV.html
```

<a id="sym-1952680"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCheckpointNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7533 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCheckpointNV(CheckpointMarkerType const & checkpointMarker) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCheckpointNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCheckpointNV.html
```

<a id="sym-1952681"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7539 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceMarkerINTEL(const PerformanceMarkerInfoINTEL & markerInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPerformanceMarkerINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPerformanceMarkerINTEL.html
```

<a id="sym-1952682"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7543 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceStreamMarkerINTEL(const PerformanceStreamMarkerInfoINTEL & markerInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPerformanceStreamMarkerINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPerformanceStreamMarkerINTEL.html
```

<a id="sym-1952683"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7547 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPerformanceOverrideINTEL(const PerformanceOverrideInfoINTEL & overrideInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPerformanceOverrideINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPerformanceOverrideINTEL.html
```

<a id="sym-1952684"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7553 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateKHR(const Extent2D & fragmentSize,const FragmentShadingRateCombinerOpKHR combinerOps[2]) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetFragmentShadingRateKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetFragmentShadingRateKHR.html
```

<a id="sym-1952685"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7559 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingAttachmentLocationsKHR(const RenderingAttachmentLocationInfo & locationInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRenderingAttachmentLocationsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRenderingAttachmentLocationsKHR.html
```

<a id="sym-1952686"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7563 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRenderingInputAttachmentIndicesKHR(const RenderingInputAttachmentIndexInfo & inputAttachmentIndexInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRenderingInputAttachmentIndicesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRenderingInputAttachmentIndicesKHR.html
```

<a id="sym-1952687"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7568 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEXT(uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStippleEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStippleEXT.html
```

<a id="sym-1952688"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7576 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFaceEXT(FrontFace frontFace) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetFrontFaceEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetFrontFaceEXT.html
```

<a id="sym-1952689"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopologyEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7580 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopologyEXT(PrimitiveTopology primitiveTopology) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPrimitiveTopologyEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPrimitiveTopologyEXT.html
```

<a id="sym-1952690"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7584 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCountEXT(ArrayProxy<const Viewport> const & viewports) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWithCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWithCountEXT.html
```

<a id="sym-1952691"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7588 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCountEXT(ArrayProxy<const Rect2D> const & scissors) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetScissorWithCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetScissorWithCountEXT.html
```

<a id="sym-1952692"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7591 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2EXT(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr),ArrayProxy<const DeviceSize> const & strides VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindVertexBuffers2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindVertexBuffers2EXT.html
```

<a id="sym-1952693"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7598 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnableEXT(Bool32 depthTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthTestEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthTestEnableEXT.html
```

<a id="sym-1952694"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7602 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnableEXT(Bool32 depthWriteEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthWriteEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthWriteEnableEXT.html
```

<a id="sym-1952695"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7605 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOpEXT(CompareOp depthCompareOp) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthCompareOpEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthCompareOpEXT.html
```

<a id="sym-1952696"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7609 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnableEXT(Bool32 depthBoundsTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBoundsTestEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBoundsTestEnableEXT.html
```

<a id="sym-1952697"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7613 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnableEXT(Bool32 stencilTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetStencilTestEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetStencilTestEnableEXT.html
```

<a id="sym-1952698"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7617 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOpEXT(StencilFaceFlags faceMask,StencilOp failOp,StencilOp passOp,StencilOp depthFailOp,CompareOp compareOp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952699"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7623 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsNV(const GeneratedCommandsInfoNV & generatedCommandsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPreprocessGeneratedCommandsNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPreprocessGeneratedCommandsNV.html
```

<a id="sym-1952700"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7627 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsNV(Bool32 isPreprocessed,const GeneratedCommandsInfoNV & generatedCommandsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdExecuteGeneratedCommandsNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdExecuteGeneratedCommandsNV.html
```

<a id="sym-1952701"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipelineShaderGroupNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7631 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipelineShaderGroupNV(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::Pipeline pipeline,uint32_t groupIndex) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindPipelineShaderGroupNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindPipelineShaderGroupNV.html
```

<a id="sym-1952702"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7638 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias2EXT(const DepthBiasInfoEXT & depthBiasInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBias2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBias2EXT.html
```

<a id="sym-1952703"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::encodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7643 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::encodeVideoKHR(const VideoEncodeInfoKHR & encodeInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdEncodeVideoKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEncodeVideoKHR.html
```

<a id="sym-1952704"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cudaLaunchKernelNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7649 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::cudaLaunchKernelNV(const CudaLaunchInfoNV & launchInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCudaLaunchKernelNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCudaLaunchKernelNV.html
```

<a id="sym-1952705"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchTileQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7655 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchTileQCOM(const DispatchTileInfoQCOM & dispatchTileInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchTileQCOM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchTileQCOM.html
```

<a id="sym-1952706"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7659 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginPerTileExecutionQCOM(const PerTileBeginInfoQCOM & perTileBeginInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginPerTileExecutionQCOM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginPerTileExecutionQCOM.html
```

<a id="sym-1952707"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7663 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endPerTileExecutionQCOM(const PerTileEndInfoQCOM & perTileEndInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndPerTileExecutionQCOM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndPerTileExecutionQCOM.html
```

<a id="sym-1952708"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7668 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2KHR(VULKAN_HPP_NAMESPACE::Event event,const DependencyInfo & dependencyInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetEvent2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetEvent2KHR.html
```

<a id="sym-1952709"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7674 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2KHR(ArrayProxy<const VULKAN_HPP_NAMESPACE::Event> const & events,ArrayProxy<const DependencyInfo> const & dependencyInfos) const
```

Комментарий исходника

```
wrapper function for command vkCmdWaitEvents2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWaitEvents2KHR.html
```

<a id="sym-1952710"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7677 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2KHR(const DependencyInfo & dependencyInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPipelineBarrier2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPipelineBarrier2KHR.html
```

<a id="sym-1952711"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7680 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2KHR(PipelineStageFlags2 stage,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteTimestamp2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteTimestamp2KHR.html
```

<a id="sym-1952712"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7686 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBuffersEXT(ArrayProxy<const DescriptorBufferBindingInfoEXT> const & bindingInfos) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorBuffersEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorBuffersEXT.html
```

<a id="sym-1952713"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7690 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsetsEXT(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t firstSet,ArrayProxy<const uint32_t> const & bufferIndices,ArrayProxy<const DeviceSize> const & offsets) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDescriptorBufferOffsetsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDescriptorBufferOffsetsEXT.html
```

<a id="sym-1952714"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7698 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplersEXT(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t set) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorBufferEmbeddedSamplersEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorBufferEmbeddedSamplersEXT.html
```

<a id="sym-1952715"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateEnumNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7706 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFragmentShadingRateEnumNV(FragmentShadingRateNV shadingRate,const FragmentShadingRateCombinerOpKHR combinerOps[2]) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetFragmentShadingRateEnumNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetFragmentShadingRateEnumNV.html
```

<a id="sym-1952716"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7711 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksEXT(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksEXT.html
```

<a id="sym-1952717"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7715 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectEXT(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksIndirectEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksIndirectEXT.html
```

<a id="sym-1952718"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7719 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMeshTasksIndirectCountEXT(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMeshTasksIndirectCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMeshTasksIndirectCountEXT.html
```

<a id="sym-1952719"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7729 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2KHR(const CopyBufferInfo2 & copyBufferInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBuffer2KHR.html
```

<a id="sym-1952720"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7732 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2KHR(const CopyImageInfo2 & copyImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImage2KHR.html
```

<a id="sym-1952721"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7735 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2KHR(const CopyBufferToImageInfo2 & copyBufferToImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyBufferToImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyBufferToImage2KHR.html
```

<a id="sym-1952722"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7738 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2KHR(const CopyImageToBufferInfo2 & copyImageToBufferInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyImageToBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyImageToBuffer2KHR.html
```

<a id="sym-1952723"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7741 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2KHR(const BlitImageInfo2 & blitImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBlitImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBlitImage2KHR.html
```

<a id="sym-1952724"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7744 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2KHR(const ResolveImageInfo2 & resolveImageInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdResolveImage2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdResolveImage2KHR.html
```

<a id="sym-1952725"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setVertexInputEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7749 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setVertexInputEXT(ArrayProxy<const VertexInputBindingDescription2EXT> const & vertexBindingDescriptions,ArrayProxy<const VertexInputAttributeDescription2EXT> const & vertexAttributeDescriptions) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetVertexInputEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetVertexInputEXT.html
```

<a id="sym-1952726"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::subpassShadingHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7755 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::subpassShadingHUAWEI() const
```

Комментарий исходника

```
wrapper function for command vkCmdSubpassShadingHUAWEI, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSubpassShadingHUAWEI.html
```

<a id="sym-1952727"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindInvocationMaskHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7761 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindInvocationMaskHUAWEI(VULKAN_HPP_NAMESPACE::ImageView imageView,ImageLayout imageLayout) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindInvocationMaskHUAWEI, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindInvocationMaskHUAWEI.html
```

<a id="sym-1952728"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPatchControlPointsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7767 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPatchControlPointsEXT(uint32_t patchControlPoints) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPatchControlPointsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPatchControlPointsEXT.html
```

<a id="sym-1952729"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7771 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnableEXT(Bool32 rasterizerDiscardEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRasterizerDiscardEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRasterizerDiscardEnableEXT.html
```

<a id="sym-1952730"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7774 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnableEXT(Bool32 depthBiasEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthBiasEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthBiasEnableEXT.html
```

<a id="sym-1952731"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7777 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEXT(LogicOp logicOp) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLogicOpEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLogicOpEXT.html
```

<a id="sym-1952732"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7781 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnableEXT(Bool32 primitiveRestartEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPrimitiveRestartEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPrimitiveRestartEnableEXT.html
```

<a id="sym-1952733"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7787 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteEnableEXT(ArrayProxy<const Bool32> const & colorWriteEnables) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorWriteEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorWriteEnableEXT.html
```

<a id="sym-1952734"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirect2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7792 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::traceRaysIndirect2KHR(DeviceAddress indirectDeviceAddress) const
```

Комментарий исходника

```
wrapper function for command vkCmdTraceRaysIndirect2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdTraceRaysIndirect2KHR.html
```

<a id="sym-1952735"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7798 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiEXT(StridedArrayProxy<const MultiDrawInfoEXT> const & vertexInfo,uint32_t instanceCount,uint32_t firstInstance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1952736"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7801 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawMultiIndexedEXT(StridedArrayProxy<const MultiDrawIndexedInfoEXT> const & indexInfo,uint32_t instanceCount,uint32_t firstInstance,Optional<const int32_t> vertexOffset VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawMultiIndexedEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawMultiIndexedEXT.html
```

<a id="sym-1952737"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildMicromapsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7809 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildMicromapsEXT(ArrayProxy<const MicromapBuildInfoEXT> const & infos) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildMicromapsEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildMicromapsEXT.html
```

<a id="sym-1952738"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7812 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapEXT(const CopyMicromapInfoEXT & info) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMicromapEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMicromapEXT.html
```

<a id="sym-1952739"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7816 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMicromapToMemoryEXT(const CopyMicromapToMemoryInfoEXT & info) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMicromapToMemoryEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMicromapToMemoryEXT.html
```

<a id="sym-1952740"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7820 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToMicromapEXT(const CopyMemoryToMicromapInfoEXT & info) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryToMicromapEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryToMicromapEXT.html
```

<a id="sym-1952741"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7824 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeMicromapsPropertiesEXT(ArrayProxy<const VULKAN_HPP_NAMESPACE::MicromapEXT> const & micromaps,QueryType queryType,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery) const
```

Комментарий исходника

```
wrapper function for command vkCmdWriteMicromapsPropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdWriteMicromapsPropertiesEXT.html
```

<a id="sym-1952742"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7832 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterHUAWEI(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawClusterHUAWEI, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawClusterHUAWEI.html
```

<a id="sym-1952743"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterIndirectHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7836 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawClusterIndirectHUAWEI(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset) const
```

Комментарий исходника

```
wrapper function for command vkCmdDrawClusterIndirectHUAWEI, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDrawClusterIndirectHUAWEI.html
```

<a id="sym-1952744"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7841 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectNV(DeviceAddress copyBufferAddress,uint32_t copyCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryIndirectNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryIndirectNV.html
```

<a id="sym-1952745"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7845 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectNV(DeviceAddress copyBufferAddress,uint32_t stride,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageSubresourceLayers> const & imageSubresources) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryToImageIndirectNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryToImageIndirectNV.html
```

<a id="sym-1952746"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7854 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryNV(ArrayProxy<const DecompressMemoryRegionNV> const & decompressMemoryRegions) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryNV.html
```

<a id="sym-1952747"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7858 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountNV(DeviceAddress indirectCommandsAddress,DeviceAddress indirectCommandsCountAddress,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryIndirectCountNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryIndirectCountNV.html
```

<a id="sym-1952748"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updatePipelineIndirectBufferNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7866 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updatePipelineIndirectBufferNV(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::Pipeline pipeline) const
```

Комментарий исходника

```
wrapper function for command vkCmdUpdatePipelineIndirectBufferNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdUpdatePipelineIndirectBufferNV.html
```

<a id="sym-1952749"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7872 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampEnableEXT(Bool32 depthClampEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClampEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClampEnableEXT.html
```

<a id="sym-1952750"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPolygonModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7875 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPolygonModeEXT(PolygonMode polygonMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetPolygonModeEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetPolygonModeEXT.html
```

<a id="sym-1952751"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationSamplesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7879 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationSamplesEXT(SampleCountFlagBits rasterizationSamples) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRasterizationSamplesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRasterizationSamplesEXT.html
```

<a id="sym-1952752"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7882 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleMaskEXT(SampleCountFlagBits samples,ArrayProxy<const SampleMask> const & sampleMask VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleMaskEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleMaskEXT.html
```

<a id="sym-1952753"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToCoverageEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7886 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToCoverageEnableEXT(Bool32 alphaToCoverageEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetAlphaToCoverageEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetAlphaToCoverageEnableEXT.html
```

<a id="sym-1952754"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToOneEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7890 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setAlphaToOneEnableEXT(Bool32 alphaToOneEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetAlphaToOneEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetAlphaToOneEnableEXT.html
```

<a id="sym-1952755"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7893 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLogicOpEnableEXT(Bool32 logicOpEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLogicOpEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLogicOpEnableEXT.html
```

<a id="sym-1952756"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7897 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEnableEXT(uint32_t firstAttachment,ArrayProxy<const Bool32> const & colorBlendEnables) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorBlendEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorBlendEnableEXT.html
```

<a id="sym-1952757"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7901 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendEquationEXT(uint32_t firstAttachment,ArrayProxy<const ColorBlendEquationEXT> const & colorBlendEquations) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorBlendEquationEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorBlendEquationEXT.html
```

<a id="sym-1952758"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteMaskEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7904 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorWriteMaskEXT(uint32_t firstAttachment,ArrayProxy<const ColorComponentFlags> const & colorWriteMasks) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorWriteMaskEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorWriteMaskEXT.html
```

<a id="sym-1952759"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setTessellationDomainOriginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7908 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setTessellationDomainOriginEXT(TessellationDomainOrigin domainOrigin) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetTessellationDomainOriginEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetTessellationDomainOriginEXT.html
```

<a id="sym-1952760"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationStreamEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7912 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizationStreamEXT(uint32_t rasterizationStream) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRasterizationStreamEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRasterizationStreamEXT.html
```

<a id="sym-1952761"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setConservativeRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7916 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setConservativeRasterizationModeEXT(ConservativeRasterizationModeEXT conservativeRasterizationMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetConservativeRasterizationModeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetConservativeRasterizationModeEXT.html
```

<a id="sym-1952762"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExtraPrimitiveOverestimationSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7920 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setExtraPrimitiveOverestimationSizeEXT(float extraPrimitiveOverestimationSize) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetExtraPrimitiveOverestimationSizeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetExtraPrimitiveOverestimationSizeEXT.html
```

<a id="sym-1952763"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7923 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipEnableEXT(Bool32 depthClipEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClipEnableEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClipEnableEXT.html
```

<a id="sym-1952764"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7927 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setSampleLocationsEnableEXT(Bool32 sampleLocationsEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetSampleLocationsEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetSampleLocationsEnableEXT.html
```

<a id="sym-1952765"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7931 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setColorBlendAdvancedEXT(uint32_t firstAttachment,ArrayProxy<const ColorBlendAdvancedEXT> const & colorBlendAdvanced) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetColorBlendAdvancedEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetColorBlendAdvancedEXT.html
```

<a id="sym-1952766"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setProvokingVertexModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7935 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setProvokingVertexModeEXT(ProvokingVertexModeEXT provokingVertexMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetProvokingVertexModeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetProvokingVertexModeEXT.html
```

<a id="sym-1952767"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7939 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineRasterizationModeEXT(LineRasterizationModeEXT lineRasterizationMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineRasterizationModeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineRasterizationModeEXT.html
```

<a id="sym-1952768"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7943 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleEnableEXT(Bool32 stippledLineEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStippleEnableEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStippleEnableEXT.html
```

<a id="sym-1952769"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipNegativeOneToOneEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7947 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClipNegativeOneToOneEXT(Bool32 negativeOneToOne) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClipNegativeOneToOneEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClipNegativeOneToOneEXT.html
```

<a id="sym-1952770"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7951 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWScalingEnableNV(Bool32 viewportWScalingEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportWScalingEnableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportWScalingEnableNV.html
```

<a id="sym-1952771"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportSwizzleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7954 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportSwizzleNV(uint32_t firstViewport,ArrayProxy<const ViewportSwizzleNV> const & viewportSwizzles) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetViewportSwizzleNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetViewportSwizzleNV.html
```

<a id="sym-1952772"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7958 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorEnableNV(Bool32 coverageToColorEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoverageToColorEnableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoverageToColorEnableNV.html
```

<a id="sym-1952773"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorLocationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7962 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageToColorLocationNV(uint32_t coverageToColorLocation) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoverageToColorLocationNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoverageToColorLocationNV.html
```

<a id="sym-1952774"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7966 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationModeNV(CoverageModulationModeNV coverageModulationMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoverageModulationModeNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoverageModulationModeNV.html
```

<a id="sym-1952775"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7970 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableEnableNV(Bool32 coverageModulationTableEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoverageModulationTableEnableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoverageModulationTableEnableNV.html
```

<a id="sym-1952776"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7974 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageModulationTableNV(ArrayProxy<const float> const & coverageModulationTable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoverageModulationTableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoverageModulationTableNV.html
```

<a id="sym-1952777"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setShadingRateImageEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7978 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setShadingRateImageEnableNV(Bool32 shadingRateImageEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetShadingRateImageEnableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetShadingRateImageEnableNV.html
```

<a id="sym-1952778"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRepresentativeFragmentTestEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7982 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRepresentativeFragmentTestEnableNV(Bool32 representativeFragmentTestEnable) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetRepresentativeFragmentTestEnableNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetRepresentativeFragmentTestEnableNV.html
```

<a id="sym-1952779"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageReductionModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7986 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCoverageReductionModeNV(CoverageReductionModeNV coverageReductionMode) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetCoverageReductionModeNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetCoverageReductionModeNV.html
```

<a id="sym-1952780"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyTensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7991 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyTensorARM(const CopyTensorInfoARM & copyTensorInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyTensorARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyTensorARM.html
```

<a id="sym-1952781"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::opticalFlowExecuteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 7996 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::opticalFlowExecuteNV(VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV session,const OpticalFlowExecuteInfoNV & executeInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdOpticalFlowExecuteNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdOpticalFlowExecuteNV.html
```

<a id="sym-1952782"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8001 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer2KHR(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,DeviceSize size,IndexType indexType) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindIndexBuffer2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindIndexBuffer2KHR.html
```

<a id="sym-1952783"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8006 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindShadersEXT(ArrayProxy<const ShaderStageFlagBits> const & stages,ArrayProxy<const VULKAN_HPP_NAMESPACE::ShaderEXT> const & shaders) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindShadersEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindShadersEXT.html
```

<a id="sym-1952784"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8009 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthClampRangeEXT(DepthClampModeEXT depthClampMode,Optional<const DepthClampRangeEXT> depthClampRange VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDepthClampRangeEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDepthClampRangeEXT.html
```

<a id="sym-1952785"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8016 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::convertCooperativeVectorMatrixNV(ArrayProxy<const ConvertCooperativeVectorMatrixInfoNV> const & infos) const
```

Комментарий исходника

```
wrapper function for command vkCmdConvertCooperativeVectorMatrixNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdConvertCooperativeVectorMatrixNV.html
```

<a id="sym-1952786"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchDataGraphARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8021 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchDataGraphARM(VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM session,Optional<const DataGraphPipelineDispatchInfoARM> info VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdDispatchDataGraphARM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDispatchDataGraphARM.html
```

<a id="sym-1952787"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8033 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineStippleKHR(uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetLineStippleKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetLineStippleKHR.html
```

<a id="sym-1952788"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8039 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets2KHR(const BindDescriptorSetsInfo & bindDescriptorSetsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorSets2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorSets2KHR.html
```

<a id="sym-1952789"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8042 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants2KHR(const PushConstantsInfo & pushConstantsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushConstants2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushConstants2KHR.html
```

<a id="sym-1952790"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8045 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSet2KHR(const PushDescriptorSetInfo & pushDescriptorSetInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSet2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSet2KHR.html
```

<a id="sym-1952791"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8049 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushDescriptorSetWithTemplate2KHR(const PushDescriptorSetWithTemplateInfo & pushDescriptorSetWithTemplateInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdPushDescriptorSetWithTemplate2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPushDescriptorSetWithTemplate2KHR.html
```

<a id="sym-1952792"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8053 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDescriptorBufferOffsets2EXT(const SetDescriptorBufferOffsetsInfoEXT & setDescriptorBufferOffsetsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetDescriptorBufferOffsets2EXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetDescriptorBufferOffsets2EXT.html
```

<a id="sym-1952793"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8057 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorBufferEmbeddedSamplers2EXT(const BindDescriptorBufferEmbeddedSamplersInfoEXT & bindDescriptorBufferEmbeddedSamplersInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindDescriptorBufferEmbeddedSamplers2EXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindDescriptorBufferEmbeddedSamplers2EXT.html
```

<a id="sym-1952794"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTileMemoryQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8063 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindTileMemoryQCOM(Optional<const TileMemoryBindInfoQCOM> tileMemoryBindInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdBindTileMemoryQCOM, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBindTileMemoryQCOM.html
```

<a id="sym-1952795"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8068 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryIndirectKHR(const CopyMemoryIndirectInfoKHR & copyMemoryIndirectInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryIndirectKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryIndirectKHR.html
```

<a id="sym-1952796"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8072 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyMemoryToImageIndirectKHR(const CopyMemoryToImageIndirectInfoKHR & copyMemoryToImageIndirectInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdCopyMemoryToImageIndirectKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdCopyMemoryToImageIndirectKHR.html
```

<a id="sym-1952797"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8077 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryEXT(const DecompressMemoryInfoEXT & decompressMemoryInfoEXT) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryEXT.html
```

<a id="sym-1952798"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8081 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::decompressMemoryIndirectCountEXT(MemoryDecompressionMethodFlagsEXT decompressionMethod,DeviceAddress indirectCommandsAddress,DeviceAddress indirectCommandsCountAddress,uint32_t maxDecompressionCount,uint32_t stride) const
```

Комментарий исходника

```
wrapper function for command vkCmdDecompressMemoryIndirectCountEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdDecompressMemoryIndirectCountEXT.html
```

<a id="sym-1952799"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8091 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildClusterAccelerationStructureIndirectNV(const ClusterAccelerationStructureCommandsInfoNV & commandInfos) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildClusterAccelerationStructureIndirectNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildClusterAccelerationStructureIndirectNV.html
```

<a id="sym-1952800"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8097 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::buildPartitionedAccelerationStructuresNV(const BuildPartitionedAccelerationStructureInfoNV & buildInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdBuildPartitionedAccelerationStructuresNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBuildPartitionedAccelerationStructuresNV.html
```

<a id="sym-1952801"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8103 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::preprocessGeneratedCommandsEXT(const GeneratedCommandsInfoEXT & generatedCommandsInfo,VULKAN_HPP_NAMESPACE::CommandBuffer stateCommandBuffer) const
```

Комментарий исходника

```
wrapper function for command vkCmdPreprocessGeneratedCommandsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdPreprocessGeneratedCommandsEXT.html
```

<a id="sym-1952802"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8108 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeGeneratedCommandsEXT(Bool32 isPreprocessed,const GeneratedCommandsInfoEXT & generatedCommandsInfo) const
```

Комментарий исходника

```
wrapper function for command vkCmdExecuteGeneratedCommandsEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdExecuteGeneratedCommandsEXT.html
```

<a id="sym-1952803"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8113 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2EXT(Optional<const RenderingEndInfoKHR> renderingEndInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering2EXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering2EXT.html
```

<a id="sym-1952804"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginCustomResolveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8118 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginCustomResolveEXT(Optional<const BeginCustomResolveInfoEXT> beginCustomResolveInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdBeginCustomResolveEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdBeginCustomResolveEXT.html
```

<a id="sym-1952805"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8124 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering2KHR(Optional<const RenderingEndInfoKHR> renderingEndInfo VULKAN_HPP_DEFAULT_ASSIGNMENT (nullptr)) const
```

Комментарий исходника

```
wrapper function for command vkCmdEndRendering2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdEndRendering2KHR.html
```

<a id="sym-1952806"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8130 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setComputeOccupancyPriorityNV(const ComputeOccupancyPriorityParametersNV & parameters) const
```

Комментарий исходника

```
wrapper function for command vkCmdSetComputeOccupancyPriorityNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdSetComputeOccupancyPriorityNV.html
```

<a id="sym-1952807"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8149 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers(Device const & device,CommandBufferAllocateInfo const & allocateInfo)
```

AST · строки 8149–8152

```
8151 Записывает в *this значение device.allocateCommandBuffers( allocateInfo )
```

<a id="sym-1952808"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8155 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers(std::nullptr_t)
```

AST · строки 8155–8155

```
8155 Пустое тело функции.
```

<a id="sym-1952809"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8157 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers()
```

Явное объявление · строки 8157–8157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952810"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8158 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers(CommandBuffers const &)
```

Явное объявление · строки 8158–8158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952811"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8159 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers(CommandBuffers && rhs)
```

Явное объявление · строки 8159–8159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1952812"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8160 · prototype

```
CommandBuffers & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::operator =(CommandBuffers const &)
```

Явное объявление · строки 8160–8160

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952813"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8161 · prototype

```
CommandBuffers & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::operator =(CommandBuffers && rhs)
```

Явное объявление · строки 8161–8161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1952814"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8163 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffers::CommandBuffers(std::vector<CommandBuffer> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 8163–8166

```
8165 Вызывает std::swap( *this, rhs )
```

<a id="sym-1952815"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8181 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX(Device const & device,CuFunctionCreateInfoNVX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8181–8184

```
8183 Записывает в *this значение device.createCuFunctionNVX( createInfo, allocator )
```

<a id="sym-1952816"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8187 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX(Device const & device,VkCuFunctionNVX function,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8187–8193

```
8188 Инициализирует — : m_device( device ) , m_cuFunctionNVX( function ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
8192 Пустое тело функции.
```

<a id="sym-1952817"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8195 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX(std::nullptr_t)
```

AST · строки 8195–8195

```
8195 Пустое тело функции.
```

<a id="sym-1952818"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::~CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8197 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::~CuFunctionNVX()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8197–8200

```
8199 Вызывает clear()
```

<a id="sym-1952819"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8202 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX()
```

Явное объявление · строки 8202–8202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952820"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8203 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX(CuFunctionNVX const &)
```

Явное объявление · строки 8203–8203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952821"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8205 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::CuFunctionNVX(CuFunctionNVX && rhs)
```

AST · строки 8205–8211

```
8206 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_cuFunctionNVX( exchange( rhs.m_cuFunctionNVX, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8210 Пустое тело функции.
```

<a id="sym-1952822"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8213 · prototype

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator =(CuFunctionNVX const &)
```

Явное объявление · строки 8213–8213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952823"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8215 · function

```
CuFunctionNVX & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator =(CuFunctionNVX && rhs)
```

Границы Ctags · строки 8215–8225

```
8217 Если ( this != &rhs )
8219   Вызывает std::swap( m_device, rhs.m_device )
8220   Вызывает std::swap( m_cuFunctionNVX, rhs.m_cuFunctionNVX )
8221   Вызывает std::swap( m_allocator, rhs.m_allocator )
8222   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
8224 Возвращает *this
```

<a id="sym-1952824"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8227 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator *() const
```

Границы Ctags · строки 8227–8230

```
8229 Возвращает m_cuFunctionNVX
```

<a id="sym-1952825"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8232 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator *() const
```

Возвращает результат std::move с аргументами  m_cuFunctionNVX . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8232–8235

```
8234 Возвращает std::move( m_cuFunctionNVX )
```

<a id="sym-1952826"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator VULKAN_HPP_NAMESPACE::CuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8237 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::operator VULKAN_HPP_NAMESPACE::CuFunctionNVX() const
```

Границы Ctags · строки 8237–8240

```
8239 Возвращает m_cuFunctionNVX
```

<a id="sym-1952827"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8242 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::clear()
```

Границы Ctags · строки 8242–8254

```
8244 Если ( m_cuFunctionNVX )
8246   Вызывает getDispatcher()->vkDestroyCuFunctionNVX( static_cast<VkDevice>( m_device ), static_cast<VkCuFunctionNVX>( m_cuFunctionNVX ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
8250 Записывает в m_device значение nullptr
8251 Записывает в m_cuFunctionNVX значение nullptr
8252 Записывает в m_allocator значение nullptr
8253 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952828"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8256 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionNVX VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::release()
```

AST · строки 8256–8262

```
8258 Записывает в m_device значение nullptr
8259 Записывает в m_allocator значение nullptr
8260 Записывает в m_dispatcher значение nullptr
8261 Возвращает exchange( m_cuFunctionNVX, nullptr )
```

<a id="sym-1952829"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8264 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::getDevice() const
```

AST · строки 8264–8267

```
8266 Возвращает m_device
```

<a id="sym-1952830"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8269 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::getDispatcher() const
```

AST · строки 8269–8273

```
8271 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
8272 Возвращает m_dispatcher
```

<a id="sym-1952831"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8275 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuFunctionNVX::swap(CuFunctionNVX & rhs)
```

AST · строки 8275–8281

```
8277 Вызывает std::swap( m_device, rhs.m_device )
8278 Вызывает std::swap( m_cuFunctionNVX, rhs.m_cuFunctionNVX )
8279 Вызывает std::swap( m_allocator, rhs.m_allocator )
8280 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952832"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8308 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX(Device const & device,CuModuleCreateInfoNVX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8308–8311

```
8310 Записывает в *this значение device.createCuModuleNVX( createInfo, allocator )
```

<a id="sym-1952833"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8314 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX(Device const & device,VkCuModuleNVX module,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8314–8320

```
8315 Инициализирует — : m_device( device ) , m_cuModuleNVX( module ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
8319 Пустое тело функции.
```

<a id="sym-1952834"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8322 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX(std::nullptr_t)
```

AST · строки 8322–8322

```
8322 Пустое тело функции.
```

<a id="sym-1952835"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::~CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8324 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::~CuModuleNVX()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8324–8327

```
8326 Вызывает clear()
```

<a id="sym-1952836"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8329 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX()
```

Явное объявление · строки 8329–8329

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952837"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8330 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX(CuModuleNVX const &)
```

Явное объявление · строки 8330–8330

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952838"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8332 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::CuModuleNVX(CuModuleNVX && rhs)
```

AST · строки 8332–8338

```
8333 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_cuModuleNVX( exchange( rhs.m_cuModuleNVX, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8337 Пустое тело функции.
```

<a id="sym-1952839"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8340 · prototype

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator =(CuModuleNVX const &)
```

Явное объявление · строки 8340–8340

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952840"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8342 · function

```
CuModuleNVX & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator =(CuModuleNVX && rhs)
```

Границы Ctags · строки 8342–8352

```
8344 Если ( this != &rhs )
8346   Вызывает std::swap( m_device, rhs.m_device )
8347   Вызывает std::swap( m_cuModuleNVX, rhs.m_cuModuleNVX )
8348   Вызывает std::swap( m_allocator, rhs.m_allocator )
8349   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
8351 Возвращает *this
```

<a id="sym-1952841"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8354 · function

```
VULKAN_HPP_NAMESPACE::CuModuleNVX const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator *() const
```

Границы Ctags · строки 8354–8357

```
8356 Возвращает m_cuModuleNVX
```

<a id="sym-1952842"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8359 · function

```
VULKAN_HPP_NAMESPACE::CuModuleNVX const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator *() const
```

Возвращает результат std::move с аргументами  m_cuModuleNVX . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8359–8362

```
8361 Возвращает std::move( m_cuModuleNVX )
```

<a id="sym-1952843"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator VULKAN_HPP_NAMESPACE::CuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8364 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::operator VULKAN_HPP_NAMESPACE::CuModuleNVX() const
```

Границы Ctags · строки 8364–8367

```
8366 Возвращает m_cuModuleNVX
```

<a id="sym-1952844"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8369 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::clear()
```

Границы Ctags · строки 8369–8380

```
8371 Если ( m_cuModuleNVX )
8373   Вызывает getDispatcher()->vkDestroyCuModuleNVX( static_cast<VkDevice>( m_device ), static_cast<VkCuModuleNVX>( m_cuModuleNVX ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
8376 Записывает в m_device значение nullptr
8377 Записывает в m_cuModuleNVX значение nullptr
8378 Записывает в m_allocator значение nullptr
8379 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952845"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8382 · function

```
VULKAN_HPP_NAMESPACE::CuModuleNVX VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::release()
```

AST · строки 8382–8388

```
8384 Записывает в m_device значение nullptr
8385 Записывает в m_allocator значение nullptr
8386 Записывает в m_dispatcher значение nullptr
8387 Возвращает exchange( m_cuModuleNVX, nullptr )
```

<a id="sym-1952846"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8390 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::getDevice() const
```

AST · строки 8390–8393

```
8392 Возвращает m_device
```

<a id="sym-1952847"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8395 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::getDispatcher() const
```

AST · строки 8395–8399

```
8397 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
8398 Возвращает m_dispatcher
```

<a id="sym-1952848"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8401 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CuModuleNVX::swap(CuModuleNVX & rhs)
```

AST · строки 8401–8407

```
8403 Вызывает std::swap( m_device, rhs.m_device )
8404 Вызывает std::swap( m_cuModuleNVX, rhs.m_cuModuleNVX )
8405 Вызывает std::swap( m_allocator, rhs.m_allocator )
8406 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952849"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8435 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV(Device const & device,CudaFunctionCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8435–8438

```
8437 Записывает в *this значение device.createCudaFunctionNV( createInfo, allocator )
```

<a id="sym-1952850"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8441 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV(Device const & device,VkCudaFunctionNV function,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8441–8447

```
8442 Инициализирует — : m_device( device ) , m_cudaFunctionNV( function ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
8446 Пустое тело функции.
```

<a id="sym-1952851"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8449 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV(std::nullptr_t)
```

AST · строки 8449–8449

```
8449 Пустое тело функции.
```

<a id="sym-1952852"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::~CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8451 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::~CudaFunctionNV()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8451–8454

```
8453 Вызывает clear()
```

<a id="sym-1952853"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8456 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV()
```

Явное объявление · строки 8456–8456

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952854"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8457 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV(CudaFunctionNV const &)
```

Явное объявление · строки 8457–8457

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952855"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8459 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::CudaFunctionNV(CudaFunctionNV && rhs)
```

AST · строки 8459–8465

```
8460 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_cudaFunctionNV( exchange( rhs.m_cudaFunctionNV, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8464 Пустое тело функции.
```

<a id="sym-1952856"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8467 · prototype

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator =(CudaFunctionNV const &)
```

Явное объявление · строки 8467–8467

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952857"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8469 · function

```
CudaFunctionNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator =(CudaFunctionNV && rhs)
```

Границы Ctags · строки 8469–8479

```
8471 Если ( this != &rhs )
8473   Вызывает std::swap( m_device, rhs.m_device )
8474   Вызывает std::swap( m_cudaFunctionNV, rhs.m_cudaFunctionNV )
8475   Вызывает std::swap( m_allocator, rhs.m_allocator )
8476   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
8478 Возвращает *this
```

<a id="sym-1952858"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8481 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator *() const
```

Границы Ctags · строки 8481–8484

```
8483 Возвращает m_cudaFunctionNV
```

<a id="sym-1952859"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8486 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator *() const
```

Возвращает результат std::move с аргументами  m_cudaFunctionNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8486–8489

```
8488 Возвращает std::move( m_cudaFunctionNV )
```

<a id="sym-1952860"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator VULKAN_HPP_NAMESPACE::CudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8491 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::operator VULKAN_HPP_NAMESPACE::CudaFunctionNV() const
```

Границы Ctags · строки 8491–8494

```
8493 Возвращает m_cudaFunctionNV
```

<a id="sym-1952861"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8496 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::clear()
```

Границы Ctags · строки 8496–8508

```
8498 Если ( m_cudaFunctionNV )
8500   Вызывает getDispatcher()->vkDestroyCudaFunctionNV( static_cast<VkDevice>( m_device ), static_cast<VkCudaFunctionNV>( m_cudaFunctionNV ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
8504 Записывает в m_device значение nullptr
8505 Записывает в m_cudaFunctionNV значение nullptr
8506 Записывает в m_allocator значение nullptr
8507 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952862"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8510 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionNV VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::release()
```

AST · строки 8510–8516

```
8512 Записывает в m_device значение nullptr
8513 Записывает в m_allocator значение nullptr
8514 Записывает в m_dispatcher значение nullptr
8515 Возвращает exchange( m_cudaFunctionNV, nullptr )
```

<a id="sym-1952863"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8518 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::getDevice() const
```

AST · строки 8518–8521

```
8520 Возвращает m_device
```

<a id="sym-1952864"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8523 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::getDispatcher() const
```

AST · строки 8523–8527

```
8525 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
8526 Возвращает m_dispatcher
```

<a id="sym-1952865"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8529 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaFunctionNV::swap(CudaFunctionNV & rhs)
```

AST · строки 8529–8535

```
8531 Вызывает std::swap( m_device, rhs.m_device )
8532 Вызывает std::swap( m_cudaFunctionNV, rhs.m_cudaFunctionNV )
8533 Вызывает std::swap( m_allocator, rhs.m_allocator )
8534 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952866"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8565 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV(Device const & device,CudaModuleCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8565–8568

```
8567 Записывает в *this значение device.createCudaModuleNV( createInfo, allocator )
```

<a id="sym-1952867"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8571 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV(Device const & device,VkCudaModuleNV module,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8571–8577

```
8572 Инициализирует — : m_device( device ) , m_cudaModuleNV( module ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
8576 Пустое тело функции.
```

<a id="sym-1952868"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8579 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV(std::nullptr_t)
```

AST · строки 8579–8579

```
8579 Пустое тело функции.
```

<a id="sym-1952869"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::~CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8581 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::~CudaModuleNV()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8581–8584

```
8583 Вызывает clear()
```

<a id="sym-1952870"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8586 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV()
```

Явное объявление · строки 8586–8586

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952871"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8587 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV(CudaModuleNV const &)
```

Явное объявление · строки 8587–8587

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952872"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8589 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::CudaModuleNV(CudaModuleNV && rhs)
```

AST · строки 8589–8595

```
8590 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_cudaModuleNV( exchange( rhs.m_cudaModuleNV, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8594 Пустое тело функции.
```

<a id="sym-1952873"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8597 · prototype

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator =(CudaModuleNV const &)
```

Явное объявление · строки 8597–8597

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952874"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8599 · function

```
CudaModuleNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator =(CudaModuleNV && rhs)
```

Границы Ctags · строки 8599–8609

```
8601 Если ( this != &rhs )
8603   Вызывает std::swap( m_device, rhs.m_device )
8604   Вызывает std::swap( m_cudaModuleNV, rhs.m_cudaModuleNV )
8605   Вызывает std::swap( m_allocator, rhs.m_allocator )
8606   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
8608 Возвращает *this
```

<a id="sym-1952875"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8611 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleNV const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator *() const
```

Границы Ctags · строки 8611–8614

```
8613 Возвращает m_cudaModuleNV
```

<a id="sym-1952876"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8616 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleNV const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator *() const
```

Возвращает результат std::move с аргументами  m_cudaModuleNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8616–8619

```
8618 Возвращает std::move( m_cudaModuleNV )
```

<a id="sym-1952877"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator VULKAN_HPP_NAMESPACE::CudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8621 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::operator VULKAN_HPP_NAMESPACE::CudaModuleNV() const
```

Границы Ctags · строки 8621–8624

```
8623 Возвращает m_cudaModuleNV
```

<a id="sym-1952878"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8626 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::clear()
```

Границы Ctags · строки 8626–8637

```
8628 Если ( m_cudaModuleNV )
8630   Вызывает getDispatcher()->vkDestroyCudaModuleNV( static_cast<VkDevice>( m_device ), static_cast<VkCudaModuleNV>( m_cudaModuleNV ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
8633 Записывает в m_device значение nullptr
8634 Записывает в m_cudaModuleNV значение nullptr
8635 Записывает в m_allocator значение nullptr
8636 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952879"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8639 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleNV VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::release()
```

AST · строки 8639–8645

```
8641 Записывает в m_device значение nullptr
8642 Записывает в m_allocator значение nullptr
8643 Записывает в m_dispatcher значение nullptr
8644 Возвращает exchange( m_cudaModuleNV, nullptr )
```

<a id="sym-1952880"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8647 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getDevice() const
```

AST · строки 8647–8650

```
8649 Возвращает m_device
```

<a id="sym-1952881"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8652 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getDispatcher() const
```

AST · строки 8652–8656

```
8654 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
8655 Возвращает m_dispatcher
```

<a id="sym-1952882"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8658 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::swap(CudaModuleNV & rhs)
```

AST · строки 8658–8664

```
8660 Вызывает std::swap( m_device, rhs.m_device )
8661 Вызывает std::swap( m_cudaModuleNV, rhs.m_cudaModuleNV )
8662 Вызывает std::swap( m_allocator, rhs.m_allocator )
8663 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952883"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8669 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CudaModuleNV::getCache() const
```

Комментарий исходника

```
wrapper function for command vkGetCudaModuleCacheNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetCudaModuleCacheNV.html
```

<a id="sym-1952884"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8698 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(Device const & device,DataGraphPipelineSessionCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8698–8703

```
8702 Записывает в *this значение device.createDataGraphPipelineSessionARM( createInfo, allocator )
```

<a id="sym-1952885"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8706 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(Device const & device,VkDataGraphPipelineSessionARM session,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8706–8712

```
8707 Инициализирует — : m_device( device ) , m_dataGraphPipelineSessionARM( session ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
8711 Пустое тело функции.
```

<a id="sym-1952886"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8714 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(std::nullptr_t)
```

AST · строки 8714–8714

```
8714 Пустое тело функции.
```

<a id="sym-1952887"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::~DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8716 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::~DataGraphPipelineSessionARM()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8716–8719

```
8718 Вызывает clear()
```

<a id="sym-1952888"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8721 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM()
```

Явное объявление · строки 8721–8721

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952889"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8722 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(DataGraphPipelineSessionARM const &)
```

Явное объявление · строки 8722–8722

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952890"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8724 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::DataGraphPipelineSessionARM(DataGraphPipelineSessionARM && rhs)
```

AST · строки 8724–8730

```
8725 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_dataGraphPipelineSessionARM( exchange( rhs.m_dataGraphPipelineSessionARM, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8729 Пустое тело функции.
```

<a id="sym-1952891"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8732 · prototype

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator =(DataGraphPipelineSessionARM const &)
```

Явное объявление · строки 8732–8732

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952892"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8734 · function

```
DataGraphPipelineSessionARM & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator =(DataGraphPipelineSessionARM && rhs)
```

Границы Ctags · строки 8734–8744

```
8736 Если ( this != &rhs )
8738   Вызывает std::swap( m_device, rhs.m_device )
8739   Вызывает std::swap( m_dataGraphPipelineSessionARM, rhs.m_dataGraphPipelineSessionARM )
8740   Вызывает std::swap( m_allocator, rhs.m_allocator )
8741   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
8743 Возвращает *this
```

<a id="sym-1952893"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8746 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator *() const
```

Границы Ctags · строки 8746–8749

```
8748 Возвращает m_dataGraphPipelineSessionARM
```

<a id="sym-1952894"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8751 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator *() const
```

Возвращает результат std::move с аргументами  m_dataGraphPipelineSessionARM . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8751–8754

```
8753 Возвращает std::move( m_dataGraphPipelineSessionARM )
```

<a id="sym-1952895"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8756 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::operator VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM() const
```

Границы Ctags · строки 8756–8759

```
8758 Возвращает m_dataGraphPipelineSessionARM
```

<a id="sym-1952896"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8761 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::clear()
```

Границы Ctags · строки 8761–8773

```
8763 Если ( m_dataGraphPipelineSessionARM )
8765   Вызывает getDispatcher()->vkDestroyDataGraphPipelineSessionARM( static_cast<VkDevice>( m_device ), static_cast<VkDataGraphPipelineSessionARM>( m_dataGraphPipelineSessionARM ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
8769 Записывает в m_device значение nullptr
8770 Записывает в m_dataGraphPipelineSessionARM значение nullptr
8771 Записывает в m_allocator значение nullptr
8772 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952897"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8775 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::release()
```

AST · строки 8775–8781

```
8777 Записывает в m_device значение nullptr
8778 Записывает в m_allocator значение nullptr
8779 Записывает в m_dispatcher значение nullptr
8780 Возвращает exchange( m_dataGraphPipelineSessionARM, nullptr )
```

<a id="sym-1952898"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8783 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::getDevice() const
```

AST · строки 8783–8786

```
8785 Возвращает m_device
```

<a id="sym-1952899"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8788 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::getDispatcher() const
```

AST · строки 8788–8792

```
8790 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
8791 Возвращает m_dispatcher
```

<a id="sym-1952900"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8794 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DataGraphPipelineSessionARM::swap(DataGraphPipelineSessionARM & rhs)
```

AST · строки 8794–8800

```
8796 Вызывает std::swap( m_device, rhs.m_device )
8797 Вызывает std::swap( m_dataGraphPipelineSessionARM, rhs.m_dataGraphPipelineSessionARM )
8798 Вызывает std::swap( m_allocator, rhs.m_allocator )
8799 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952901"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8827 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(Instance const & instance,DebugReportCallbackCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8827–8832

```
8831 Записывает в *this значение instance.createDebugReportCallbackEXT( createInfo, allocator )
```

<a id="sym-1952902"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8835 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(Instance const & instance,VkDebugReportCallbackEXT callback,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8835–8841

```
8836 Инициализирует — : m_instance( instance ) , m_debugReportCallbackEXT( callback ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( instance.getDispatcher() )
8840 Пустое тело функции.
```

<a id="sym-1952903"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8843 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(std::nullptr_t)
```

AST · строки 8843–8843

```
8843 Пустое тело функции.
```

<a id="sym-1952904"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::~DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8845 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::~DebugReportCallbackEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8845–8848

```
8847 Вызывает clear()
```

<a id="sym-1952905"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8850 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT()
```

Явное объявление · строки 8850–8850

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952906"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8851 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(DebugReportCallbackEXT const &)
```

Явное объявление · строки 8851–8851

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952907"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8853 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::DebugReportCallbackEXT(DebugReportCallbackEXT && rhs)
```

AST · строки 8853–8859

```
8854 Инициализирует — : m_instance( exchange( rhs.m_instance, {} ) ) , m_debugReportCallbackEXT( exchange( rhs.m_debugReportCallbackEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8858 Пустое тело функции.
```

<a id="sym-1952908"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8861 · prototype

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator =(DebugReportCallbackEXT const &)
```

Явное объявление · строки 8861–8861

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952909"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8863 · function

```
DebugReportCallbackEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator =(DebugReportCallbackEXT && rhs)
```

Границы Ctags · строки 8863–8873

```
8865 Если ( this != &rhs )
8867   Вызывает std::swap( m_instance, rhs.m_instance )
8868   Вызывает std::swap( m_debugReportCallbackEXT, rhs.m_debugReportCallbackEXT )
8869   Вызывает std::swap( m_allocator, rhs.m_allocator )
8870   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
8872 Возвращает *this
```

<a id="sym-1952910"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8875 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator *() const
```

Границы Ctags · строки 8875–8878

```
8877 Возвращает m_debugReportCallbackEXT
```

<a id="sym-1952911"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8880 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_debugReportCallbackEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8880–8883

```
8882 Возвращает std::move( m_debugReportCallbackEXT )
```

<a id="sym-1952912"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8885 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::operator VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT() const
```

Границы Ctags · строки 8885–8888

```
8887 Возвращает m_debugReportCallbackEXT
```

<a id="sym-1952913"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8890 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::clear()
```

Границы Ctags · строки 8890–8902

```
8892 Если ( m_debugReportCallbackEXT )
8894   Вызывает getDispatcher()->vkDestroyDebugReportCallbackEXT( static_cast<VkInstance>( m_instance ), static_cast<VkDebugReportCallbackEXT>( m_debugReportCallbackEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
8898 Записывает в m_instance значение nullptr
8899 Записывает в m_debugReportCallbackEXT значение nullptr
8900 Записывает в m_allocator значение nullptr
8901 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952914"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8904 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::release()
```

AST · строки 8904–8910

```
8906 Записывает в m_instance значение nullptr
8907 Записывает в m_allocator значение nullptr
8908 Записывает в m_dispatcher значение nullptr
8909 Возвращает exchange( m_debugReportCallbackEXT, nullptr )
```

<a id="sym-1952915"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::getInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8912 · function

```
VULKAN_HPP_NAMESPACE::Instance VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::getInstance() const
```

AST · строки 8912–8915

```
8914 Возвращает m_instance
```

<a id="sym-1952916"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8917 · function

```
detail::InstanceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::getDispatcher() const
```

AST · строки 8917–8921

```
8919 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
8920 Возвращает m_dispatcher
```

<a id="sym-1952917"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8923 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugReportCallbackEXT::swap(DebugReportCallbackEXT & rhs)
```

AST · строки 8923–8929

```
8925 Вызывает std::swap( m_instance, rhs.m_instance )
8926 Вызывает std::swap( m_debugReportCallbackEXT, rhs.m_debugReportCallbackEXT )
8927 Вызывает std::swap( m_allocator, rhs.m_allocator )
8928 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952918"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8956 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(Instance const & instance,DebugUtilsMessengerCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8956–8961

```
8960 Записывает в *this значение instance.createDebugUtilsMessengerEXT( createInfo, allocator )
```

<a id="sym-1952919"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8964 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(Instance const & instance,VkDebugUtilsMessengerEXT messenger,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 8964–8970

```
8965 Инициализирует — : m_instance( instance ) , m_debugUtilsMessengerEXT( messenger ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( instance.getDispatcher() )
8969 Пустое тело функции.
```

<a id="sym-1952920"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8972 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(std::nullptr_t)
```

AST · строки 8972–8972

```
8972 Пустое тело функции.
```

<a id="sym-1952921"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::~DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8974 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::~DebugUtilsMessengerEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8974–8977

```
8976 Вызывает clear()
```

<a id="sym-1952922"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8979 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT()
```

Явное объявление · строки 8979–8979

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952923"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8980 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(DebugUtilsMessengerEXT const &)
```

Явное объявление · строки 8980–8980

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952924"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8982 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::DebugUtilsMessengerEXT(DebugUtilsMessengerEXT && rhs)
```

AST · строки 8982–8988

```
8983 Инициализирует — : m_instance( exchange( rhs.m_instance, {} ) ) , m_debugUtilsMessengerEXT( exchange( rhs.m_debugUtilsMessengerEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
8987 Пустое тело функции.
```

<a id="sym-1952925"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8990 · prototype

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator =(DebugUtilsMessengerEXT const &)
```

Явное объявление · строки 8990–8990

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952926"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 8992 · function

```
DebugUtilsMessengerEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator =(DebugUtilsMessengerEXT && rhs)
```

Границы Ctags · строки 8992–9002

```
8994 Если ( this != &rhs )
8996   Вызывает std::swap( m_instance, rhs.m_instance )
8997   Вызывает std::swap( m_debugUtilsMessengerEXT, rhs.m_debugUtilsMessengerEXT )
8998   Вызывает std::swap( m_allocator, rhs.m_allocator )
8999   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9001 Возвращает *this
```

<a id="sym-1952927"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9004 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator *() const
```

Границы Ctags · строки 9004–9007

```
9006 Возвращает m_debugUtilsMessengerEXT
```

<a id="sym-1952928"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9009 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_debugUtilsMessengerEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9009–9012

```
9011 Возвращает std::move( m_debugUtilsMessengerEXT )
```

<a id="sym-1952929"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9014 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::operator VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT() const
```

Границы Ctags · строки 9014–9017

```
9016 Возвращает m_debugUtilsMessengerEXT
```

<a id="sym-1952930"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9019 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::clear()
```

Границы Ctags · строки 9019–9031

```
9021 Если ( m_debugUtilsMessengerEXT )
9023   Вызывает getDispatcher()->vkDestroyDebugUtilsMessengerEXT( static_cast<VkInstance>( m_instance ), static_cast<VkDebugUtilsMessengerEXT>( m_debugUtilsMessengerEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
9027 Записывает в m_instance значение nullptr
9028 Записывает в m_debugUtilsMessengerEXT значение nullptr
9029 Записывает в m_allocator значение nullptr
9030 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952931"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9033 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::release()
```

AST · строки 9033–9039

```
9035 Записывает в m_instance значение nullptr
9036 Записывает в m_allocator значение nullptr
9037 Записывает в m_dispatcher значение nullptr
9038 Возвращает exchange( m_debugUtilsMessengerEXT, nullptr )
```

<a id="sym-1952932"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::getInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9041 · function

```
VULKAN_HPP_NAMESPACE::Instance VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::getInstance() const
```

AST · строки 9041–9044

```
9043 Возвращает m_instance
```

<a id="sym-1952933"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9046 · function

```
detail::InstanceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::getDispatcher() const
```

AST · строки 9046–9050

```
9048 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9049 Возвращает m_dispatcher
```

<a id="sym-1952934"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9052 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DebugUtilsMessengerEXT::swap(DebugUtilsMessengerEXT & rhs)
```

AST · строки 9052–9058

```
9054 Вызывает std::swap( m_instance, rhs.m_instance )
9055 Вызывает std::swap( m_debugUtilsMessengerEXT, rhs.m_debugUtilsMessengerEXT )
9056 Вызывает std::swap( m_allocator, rhs.m_allocator )
9057 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952935"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9085 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(Device const & device,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9085–9088

```
9087 Записывает в *this значение device.createDeferredOperationKHR( allocator )
```

<a id="sym-1952936"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9091 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(Device const & device,VkDeferredOperationKHR operation,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9091–9097

```
9092 Инициализирует — : m_device( device ) , m_deferredOperationKHR( operation ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
9096 Пустое тело функции.
```

<a id="sym-1952937"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9099 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(std::nullptr_t)
```

AST · строки 9099–9099

```
9099 Пустое тело функции.
```

<a id="sym-1952938"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::~DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9101 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::~DeferredOperationKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9101–9104

```
9103 Вызывает clear()
```

<a id="sym-1952939"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9106 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR()
```

Явное объявление · строки 9106–9106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952940"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9107 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(DeferredOperationKHR const &)
```

Явное объявление · строки 9107–9107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952941"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9109 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::DeferredOperationKHR(DeferredOperationKHR && rhs)
```

AST · строки 9109–9115

```
9110 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_deferredOperationKHR( exchange( rhs.m_deferredOperationKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9114 Пустое тело функции.
```

<a id="sym-1952942"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9117 · prototype

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator =(DeferredOperationKHR const &)
```

Явное объявление · строки 9117–9117

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952943"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9119 · function

```
DeferredOperationKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator =(DeferredOperationKHR && rhs)
```

Границы Ctags · строки 9119–9129

```
9121 Если ( this != &rhs )
9123   Вызывает std::swap( m_device, rhs.m_device )
9124   Вызывает std::swap( m_deferredOperationKHR, rhs.m_deferredOperationKHR )
9125   Вызывает std::swap( m_allocator, rhs.m_allocator )
9126   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9128 Возвращает *this
```

<a id="sym-1952944"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9131 · function

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator *() const
```

Границы Ctags · строки 9131–9134

```
9133 Возвращает m_deferredOperationKHR
```

<a id="sym-1952945"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9136 · function

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_deferredOperationKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9136–9139

```
9138 Возвращает std::move( m_deferredOperationKHR )
```

<a id="sym-1952946"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator VULKAN_HPP_NAMESPACE::DeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9141 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::operator VULKAN_HPP_NAMESPACE::DeferredOperationKHR() const
```

Границы Ctags · строки 9141–9144

```
9143 Возвращает m_deferredOperationKHR
```

<a id="sym-1952947"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9146 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::clear()
```

Границы Ctags · строки 9146–9158

```
9148 Если ( m_deferredOperationKHR )
9150   Вызывает getDispatcher()->vkDestroyDeferredOperationKHR( static_cast<VkDevice>( m_device ), static_cast<VkDeferredOperationKHR>( m_deferredOperationKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
9154 Записывает в m_device значение nullptr
9155 Записывает в m_deferredOperationKHR значение nullptr
9156 Записывает в m_allocator значение nullptr
9157 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952948"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9160 · function

```
VULKAN_HPP_NAMESPACE::DeferredOperationKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::release()
```

AST · строки 9160–9166

```
9162 Записывает в m_device значение nullptr
9163 Записывает в m_allocator значение nullptr
9164 Записывает в m_dispatcher значение nullptr
9165 Возвращает exchange( m_deferredOperationKHR, nullptr )
```

<a id="sym-1952949"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9168 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getDevice() const
```

AST · строки 9168–9171

```
9170 Возвращает m_device
```

<a id="sym-1952950"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9173 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getDispatcher() const
```

AST · строки 9173–9177

```
9175 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9176 Возвращает m_dispatcher
```

<a id="sym-1952951"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9179 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::swap(DeferredOperationKHR & rhs)
```

AST · строки 9179–9185

```
9181 Вызывает std::swap( m_device, rhs.m_device )
9182 Вызывает std::swap( m_deferredOperationKHR, rhs.m_deferredOperationKHR )
9183 Вызывает std::swap( m_allocator, rhs.m_allocator )
9184 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952952"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getMaxConcurrency

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9191 · prototype

```
VULKAN_HPP_NODISCARD uint32_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getMaxConcurrency() const
```

Комментарий исходника

```
wrapper function for command vkGetDeferredOperationMaxConcurrencyKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeferredOperationMaxConcurrencyKHR.html
```

<a id="sym-1952953"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getResult

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9195 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::getResult() const
```

Комментарий исходника

```
wrapper function for command vkGetDeferredOperationResultKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeferredOperationResultKHR.html
```

<a id="sym-1952954"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::join

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9198 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeferredOperationKHR::join() const
```

Комментарий исходника

```
wrapper function for command vkDeferredOperationJoinKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkDeferredOperationJoinKHR.html
```

<a id="sym-1952955"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9225 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool(Device const & device,DescriptorPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9225–9228

```
9227 Записывает в *this значение device.createDescriptorPool( createInfo, allocator )
```

<a id="sym-1952956"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9231 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool(Device const & device,VkDescriptorPool descriptorPool,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9231–9237

```
9232 Инициализирует — : m_device( device ) , m_descriptorPool( descriptorPool ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
9236 Пустое тело функции.
```

<a id="sym-1952957"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9239 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool(std::nullptr_t)
```

AST · строки 9239–9239

```
9239 Пустое тело функции.
```

<a id="sym-1952958"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::~DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9241 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::~DescriptorPool()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9241–9244

```
9243 Вызывает clear()
```

<a id="sym-1952959"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9246 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool()
```

Явное объявление · строки 9246–9246

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952960"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9247 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool(DescriptorPool const &)
```

Явное объявление · строки 9247–9247

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952961"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9249 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::DescriptorPool(DescriptorPool && rhs)
```

AST · строки 9249–9255

```
9250 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_descriptorPool( exchange( rhs.m_descriptorPool, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9254 Пустое тело функции.
```

<a id="sym-1952962"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9257 · prototype

```
DescriptorPool & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator =(DescriptorPool const &)
```

Явное объявление · строки 9257–9257

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952963"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9259 · function

```
DescriptorPool & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator =(DescriptorPool && rhs)
```

Границы Ctags · строки 9259–9269

```
9261 Если ( this != &rhs )
9263   Вызывает std::swap( m_device, rhs.m_device )
9264   Вызывает std::swap( m_descriptorPool, rhs.m_descriptorPool )
9265   Вызывает std::swap( m_allocator, rhs.m_allocator )
9266   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9268 Возвращает *this
```

<a id="sym-1952964"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9271 · function

```
VULKAN_HPP_NAMESPACE::DescriptorPool const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator *() const
```

Границы Ctags · строки 9271–9274

```
9273 Возвращает m_descriptorPool
```

<a id="sym-1952965"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9276 · function

```
VULKAN_HPP_NAMESPACE::DescriptorPool const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator *() const
```

Возвращает результат std::move с аргументами  m_descriptorPool . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9276–9279

```
9278 Возвращает std::move( m_descriptorPool )
```

<a id="sym-1952966"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator VULKAN_HPP_NAMESPACE::DescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9281 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::operator VULKAN_HPP_NAMESPACE::DescriptorPool() const
```

Границы Ctags · строки 9281–9284

```
9283 Возвращает m_descriptorPool
```

<a id="sym-1952967"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9286 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::clear()
```

Границы Ctags · строки 9286–9298

```
9288 Если ( m_descriptorPool )
9290   Вызывает getDispatcher()->vkDestroyDescriptorPool( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorPool>( m_descriptorPool ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
9294 Записывает в m_device значение nullptr
9295 Записывает в m_descriptorPool значение nullptr
9296 Записывает в m_allocator значение nullptr
9297 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952968"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9300 · function

```
VULKAN_HPP_NAMESPACE::DescriptorPool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::release()
```

AST · строки 9300–9306

```
9302 Записывает в m_device значение nullptr
9303 Записывает в m_allocator значение nullptr
9304 Записывает в m_dispatcher значение nullptr
9305 Возвращает exchange( m_descriptorPool, nullptr )
```

<a id="sym-1952969"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9308 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::getDevice() const
```

AST · строки 9308–9311

```
9310 Возвращает m_device
```

<a id="sym-1952970"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9313 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::getDispatcher() const
```

AST · строки 9313–9317

```
9315 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9316 Возвращает m_dispatcher
```

<a id="sym-1952971"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9319 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::swap(DescriptorPool & rhs)
```

AST · строки 9319–9325

```
9321 Вызывает std::swap( m_device, rhs.m_device )
9322 Вызывает std::swap( m_descriptorPool, rhs.m_descriptorPool )
9323 Вызывает std::swap( m_allocator, rhs.m_allocator )
9324 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952972"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9356 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet(Device const & device,VkDescriptorSet descriptorSet,VkDescriptorPool descriptorPool)
```

AST · строки 9356–9359

```
9357 Инициализирует — : m_device( device ), m_descriptorPool( descriptorPool ), m_descriptorSet( descriptorSet ), m_dispatcher( device.getDispatcher() )
9358 Пустое тело функции.
```

<a id="sym-1952973"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9361 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet(std::nullptr_t)
```

AST · строки 9361–9361

```
9361 Пустое тело функции.
```

<a id="sym-1952974"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::~DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9363 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::~DescriptorSet()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9363–9366

```
9365 Вызывает clear()
```

<a id="sym-1952975"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9368 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet()
```

Явное объявление · строки 9368–9368

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952976"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9369 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet(DescriptorSet const &)
```

Явное объявление · строки 9369–9369

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952977"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9371 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::DescriptorSet(DescriptorSet && rhs)
```

AST · строки 9371–9377

```
9372 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_descriptorPool( exchange( rhs.m_descriptorPool, {} ) ) , m_descriptorSet( exchange( rhs.m_descriptorSet, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9376 Пустое тело функции.
```

<a id="sym-1952978"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9379 · prototype

```
DescriptorSet & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator =(DescriptorSet const &)
```

Явное объявление · строки 9379–9379

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952979"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9381 · function

```
DescriptorSet & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator =(DescriptorSet && rhs)
```

Границы Ctags · строки 9381–9391

```
9383 Если ( this != &rhs )
9385   Вызывает std::swap( m_device, rhs.m_device )
9386   Вызывает std::swap( m_descriptorPool, rhs.m_descriptorPool )
9387   Вызывает std::swap( m_descriptorSet, rhs.m_descriptorSet )
9388   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9390 Возвращает *this
```

<a id="sym-1952980"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9393 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSet const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator *() const
```

Границы Ctags · строки 9393–9396

```
9395 Возвращает m_descriptorSet
```

<a id="sym-1952981"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9398 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSet const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator *() const
```

Возвращает результат std::move с аргументами  m_descriptorSet . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9398–9401

```
9400 Возвращает std::move( m_descriptorSet )
```

<a id="sym-1952982"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator VULKAN_HPP_NAMESPACE::DescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9403 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::operator VULKAN_HPP_NAMESPACE::DescriptorSet() const
```

Границы Ctags · строки 9403–9406

```
9405 Возвращает m_descriptorSet
```

<a id="sym-1952983"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9408 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::clear()
```

Границы Ctags · строки 9408–9421

```
9410 Если ( m_descriptorSet )
9412   Вызывает getDispatcher()->vkFreeDescriptorSets( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorPool>( m_descriptorPool ), 1, reinterpret_cast<VkDescriptorSet const *>( &m_descriptorSet ) )
9417 Записывает в m_device значение nullptr
9418 Записывает в m_descriptorPool значение nullptr
9419 Записывает в m_descriptorSet значение nullptr
9420 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1952984"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9423 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSet VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::release()
```

AST · строки 9423–9429

```
9425 Записывает в m_device значение nullptr
9426 Записывает в m_descriptorPool значение nullptr
9427 Записывает в m_dispatcher значение nullptr
9428 Возвращает exchange( m_descriptorSet, nullptr )
```

<a id="sym-1952985"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9431 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getDevice() const
```

AST · строки 9431–9434

```
9433 Возвращает m_device
```

<a id="sym-1952986"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9436 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getDispatcher() const
```

AST · строки 9436–9440

```
9438 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9439 Возвращает m_dispatcher
```

<a id="sym-1952987"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9442 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::swap(DescriptorSet & rhs)
```

AST · строки 9442–9448

```
9444 Вызывает std::swap( m_device, rhs.m_device )
9445 Вызывает std::swap( m_descriptorPool, rhs.m_descriptorPool )
9446 Вызывает std::swap( m_descriptorSet, rhs.m_descriptorSet )
9447 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1952988"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9455 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplate(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,DataType const & data) const
```

Комментарий исходника

```
wrapper function for command vkUpdateDescriptorSetWithTemplate, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUpdateDescriptorSetWithTemplate.html
```

<a id="sym-1952989"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9462 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplateKHR(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,DataType const & data) const
```

Комментарий исходника

```
wrapper function for command vkUpdateDescriptorSetWithTemplateKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUpdateDescriptorSetWithTemplateKHR.html
```

<a id="sym-1952990"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getHostMappingVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9468 · prototype

```
VULKAN_HPP_NODISCARD void * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::getHostMappingVALVE() const
```

Комментарий исходника

```
wrapper function for command vkGetDescriptorSetHostMappingVALVE, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDescriptorSetHostMappingVALVE.html
```

<a id="sym-1952991"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9487 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets(Device const & device,DescriptorSetAllocateInfo const & allocateInfo)
```

AST · строки 9487–9490

```
9489 Записывает в *this значение device.allocateDescriptorSets( allocateInfo )
```

<a id="sym-1952992"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9493 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets(std::nullptr_t)
```

AST · строки 9493–9493

```
9493 Пустое тело функции.
```

<a id="sym-1952993"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9495 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets()
```

Явное объявление · строки 9495–9495

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952994"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9496 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets(DescriptorSets const &)
```

Явное объявление · строки 9496–9496

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1952995"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9497 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets(DescriptorSets && rhs)
```

Явное объявление · строки 9497–9497

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1952996"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9498 · prototype

```
DescriptorSets & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::operator =(DescriptorSets const &)
```

Явное объявление · строки 9498–9498

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1952997"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9499 · prototype

```
DescriptorSets & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::operator =(DescriptorSets && rhs)
```

Явное объявление · строки 9499–9499

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1952998"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9501 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSets::DescriptorSets(std::vector<DescriptorSet> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 9501–9504

```
9503 Вызывает std::swap( *this, rhs )
```

<a id="sym-1952999"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9519 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(Device const & device,DescriptorSetLayoutCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9519–9522

```
9521 Записывает в *this значение device.createDescriptorSetLayout( createInfo, allocator )
```

<a id="sym-1953000"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9525 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(Device const & device,VkDescriptorSetLayout descriptorSetLayout,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9525–9531

```
9526 Инициализирует — : m_device( device ) , m_descriptorSetLayout( descriptorSetLayout ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
9530 Пустое тело функции.
```

