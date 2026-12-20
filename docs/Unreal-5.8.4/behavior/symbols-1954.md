# Записи 1953001–1954000

[По модулям](README.md) · [Предыдущий том](symbols-1953.md) · [Следующий том](symbols-1955.md)

<a id="sym-1953001"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9533 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(std::nullptr_t)
```

AST · строки 9533–9533

```
9533 Пустое тело функции.
```

<a id="sym-1953002"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::~DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9535 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::~DescriptorSetLayout()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9535–9538

```
9537 Вызывает clear()
```

<a id="sym-1953003"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9540 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout()
```

Явное объявление · строки 9540–9540

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953004"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9541 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(DescriptorSetLayout const &)
```

Явное объявление · строки 9541–9541

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953005"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9543 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::DescriptorSetLayout(DescriptorSetLayout && rhs)
```

AST · строки 9543–9549

```
9544 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_descriptorSetLayout( exchange( rhs.m_descriptorSetLayout, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9548 Пустое тело функции.
```

<a id="sym-1953006"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9551 · prototype

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator =(DescriptorSetLayout const &)
```

Явное объявление · строки 9551–9551

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953007"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9553 · function

```
DescriptorSetLayout & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator =(DescriptorSetLayout && rhs)
```

Границы Ctags · строки 9553–9563

```
9555 Если ( this != &rhs )
9557   Вызывает std::swap( m_device, rhs.m_device )
9558   Вызывает std::swap( m_descriptorSetLayout, rhs.m_descriptorSetLayout )
9559   Вызывает std::swap( m_allocator, rhs.m_allocator )
9560   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9562 Возвращает *this
```

<a id="sym-1953008"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9565 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator *() const
```

Границы Ctags · строки 9565–9568

```
9567 Возвращает m_descriptorSetLayout
```

<a id="sym-1953009"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9570 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator *() const
```

Возвращает результат std::move с аргументами  m_descriptorSetLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9570–9573

```
9572 Возвращает std::move( m_descriptorSetLayout )
```

<a id="sym-1953010"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator VULKAN_HPP_NAMESPACE::DescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9575 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::operator VULKAN_HPP_NAMESPACE::DescriptorSetLayout() const
```

Границы Ctags · строки 9575–9578

```
9577 Возвращает m_descriptorSetLayout
```

<a id="sym-1953011"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9580 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::clear()
```

Границы Ctags · строки 9580–9592

```
9582 Если ( m_descriptorSetLayout )
9584   Вызывает getDispatcher()->vkDestroyDescriptorSetLayout( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorSetLayout>( m_descriptorSetLayout ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
9588 Записывает в m_device значение nullptr
9589 Записывает в m_descriptorSetLayout значение nullptr
9590 Записывает в m_allocator значение nullptr
9591 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953012"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9594 · function

```
VULKAN_HPP_NAMESPACE::DescriptorSetLayout VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::release()
```

AST · строки 9594–9600

```
9596 Записывает в m_device значение nullptr
9597 Записывает в m_allocator значение nullptr
9598 Записывает в m_dispatcher значение nullptr
9599 Возвращает exchange( m_descriptorSetLayout, nullptr )
```

<a id="sym-1953013"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9602 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getDevice() const
```

AST · строки 9602–9605

```
9604 Возвращает m_device
```

<a id="sym-1953014"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9607 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getDispatcher() const
```

AST · строки 9607–9611

```
9609 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9610 Возвращает m_dispatcher
```

<a id="sym-1953015"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9613 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::swap(DescriptorSetLayout & rhs)
```

AST · строки 9613–9619

```
9615 Вызывает std::swap( m_device, rhs.m_device )
9616 Вызывает std::swap( m_descriptorSetLayout, rhs.m_descriptorSetLayout )
9617 Вызывает std::swap( m_allocator, rhs.m_allocator )
9618 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953016"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9625 · prototype

```
VULKAN_HPP_NODISCARD DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getSizeEXT() const
```

Комментарий исходника

```
wrapper function for command vkGetDescriptorSetLayoutSizeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDescriptorSetLayoutSizeEXT.html
```

<a id="sym-1953017"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getBindingOffsetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9629 · prototype

```
VULKAN_HPP_NODISCARD DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSetLayout::getBindingOffsetEXT(uint32_t binding) const
```

Комментарий исходника

```
wrapper function for command vkGetDescriptorSetLayoutBindingOffsetEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDescriptorSetLayoutBindingOffsetEXT.html
```

<a id="sym-1953018"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9656 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(Device const & device,DescriptorUpdateTemplateCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9656–9661

```
9660 Записывает в *this значение device.createDescriptorUpdateTemplate( createInfo, allocator )
```

<a id="sym-1953019"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9664 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(Device const & device,VkDescriptorUpdateTemplate descriptorUpdateTemplate,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9664–9672

```
9667 Инициализирует — : m_device( device ) , m_descriptorUpdateTemplate( descriptorUpdateTemplate ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
9671 Пустое тело функции.
```

<a id="sym-1953020"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9674 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(std::nullptr_t)
```

AST · строки 9674–9674

```
9674 Пустое тело функции.
```

<a id="sym-1953021"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::~DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9676 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::~DescriptorUpdateTemplate()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9676–9679

```
9678 Вызывает clear()
```

<a id="sym-1953022"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9681 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate()
```

Явное объявление · строки 9681–9681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953023"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9682 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(DescriptorUpdateTemplate const &)
```

Явное объявление · строки 9682–9682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953024"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9684 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::DescriptorUpdateTemplate(DescriptorUpdateTemplate && rhs)
```

AST · строки 9684–9690

```
9685 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_descriptorUpdateTemplate( exchange( rhs.m_descriptorUpdateTemplate, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9689 Пустое тело функции.
```

<a id="sym-1953025"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9692 · prototype

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator =(DescriptorUpdateTemplate const &)
```

Явное объявление · строки 9692–9692

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953026"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9694 · function

```
DescriptorUpdateTemplate & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator =(DescriptorUpdateTemplate && rhs)
```

Границы Ctags · строки 9694–9704

```
9696 Если ( this != &rhs )
9698   Вызывает std::swap( m_device, rhs.m_device )
9699   Вызывает std::swap( m_descriptorUpdateTemplate, rhs.m_descriptorUpdateTemplate )
9700   Вызывает std::swap( m_allocator, rhs.m_allocator )
9701   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9703 Возвращает *this
```

<a id="sym-1953027"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9706 · function

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator *() const
```

Границы Ctags · строки 9706–9709

```
9708 Возвращает m_descriptorUpdateTemplate
```

<a id="sym-1953028"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9711 · function

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator *() const
```

Возвращает результат std::move с аргументами  m_descriptorUpdateTemplate . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9711–9714

```
9713 Возвращает std::move( m_descriptorUpdateTemplate )
```

<a id="sym-1953029"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9716 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::operator VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate() const
```

Границы Ctags · строки 9716–9719

```
9718 Возвращает m_descriptorUpdateTemplate
```

<a id="sym-1953030"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9721 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::clear()
```

Границы Ctags · строки 9721–9733

```
9723 Если ( m_descriptorUpdateTemplate )
9725   Вызывает getDispatcher()->vkDestroyDescriptorUpdateTemplate( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorUpdateTemplate>( m_descriptorUpdateTemplate ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
9729 Записывает в m_device значение nullptr
9730 Записывает в m_descriptorUpdateTemplate значение nullptr
9731 Записывает в m_allocator значение nullptr
9732 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953031"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9735 · function

```
VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::release()
```

AST · строки 9735–9741

```
9737 Записывает в m_device значение nullptr
9738 Записывает в m_allocator значение nullptr
9739 Записывает в m_dispatcher значение nullptr
9740 Возвращает exchange( m_descriptorUpdateTemplate, nullptr )
```

<a id="sym-1953032"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9743 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::getDevice() const
```

AST · строки 9743–9746

```
9745 Возвращает m_device
```

<a id="sym-1953033"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9748 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::getDispatcher() const
```

AST · строки 9748–9752

```
9750 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9751 Возвращает m_dispatcher
```

<a id="sym-1953034"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9754 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorUpdateTemplate::swap(DescriptorUpdateTemplate & rhs)
```

AST · строки 9754–9760

```
9756 Вызывает std::swap( m_device, rhs.m_device )
9757 Вызывает std::swap( m_descriptorUpdateTemplate, rhs.m_descriptorUpdateTemplate )
9758 Вызывает std::swap( m_allocator, rhs.m_allocator )
9759 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953035"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9787 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory(Device const & device,MemoryAllocateInfo const & allocateInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9787–9790

```
9789 Записывает в *this значение device.allocateMemory( allocateInfo, allocator )
```

<a id="sym-1953036"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9793 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory(Device const & device,VkDeviceMemory memory,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 9793–9799

```
9794 Инициализирует — : m_device( device ) , m_deviceMemory( memory ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
9798 Пустое тело функции.
```

<a id="sym-1953037"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9801 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory(std::nullptr_t)
```

AST · строки 9801–9801

```
9801 Пустое тело функции.
```

<a id="sym-1953038"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::~DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9803 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::~DeviceMemory()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9803–9806

```
9805 Вызывает clear()
```

<a id="sym-1953039"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9808 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory()
```

Явное объявление · строки 9808–9808

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953040"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9809 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory(DeviceMemory const &)
```

Явное объявление · строки 9809–9809

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953041"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9811 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::DeviceMemory(DeviceMemory && rhs)
```

AST · строки 9811–9817

```
9812 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_deviceMemory( exchange( rhs.m_deviceMemory, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9816 Пустое тело функции.
```

<a id="sym-1953042"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9819 · prototype

```
DeviceMemory & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator =(DeviceMemory const &)
```

Явное объявление · строки 9819–9819

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953043"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9821 · function

```
DeviceMemory & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator =(DeviceMemory && rhs)
```

Границы Ctags · строки 9821–9831

```
9823 Если ( this != &rhs )
9825   Вызывает std::swap( m_device, rhs.m_device )
9826   Вызывает std::swap( m_deviceMemory, rhs.m_deviceMemory )
9827   Вызывает std::swap( m_allocator, rhs.m_allocator )
9828   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9830 Возвращает *this
```

<a id="sym-1953044"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9833 · function

```
VULKAN_HPP_NAMESPACE::DeviceMemory const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator *() const
```

Границы Ctags · строки 9833–9836

```
9835 Возвращает m_deviceMemory
```

<a id="sym-1953045"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9838 · function

```
VULKAN_HPP_NAMESPACE::DeviceMemory const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator *() const
```

Возвращает результат std::move с аргументами  m_deviceMemory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9838–9841

```
9840 Возвращает std::move( m_deviceMemory )
```

<a id="sym-1953046"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator VULKAN_HPP_NAMESPACE::DeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9843 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::operator VULKAN_HPP_NAMESPACE::DeviceMemory() const
```

Границы Ctags · строки 9843–9846

```
9845 Возвращает m_deviceMemory
```

<a id="sym-1953047"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9848 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::clear()
```

Границы Ctags · строки 9848–9859

```
9850 Если ( m_deviceMemory )
9852   Вызывает getDispatcher()->vkFreeMemory( static_cast<VkDevice>( m_device ), static_cast<VkDeviceMemory>( m_deviceMemory ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
9855 Записывает в m_device значение nullptr
9856 Записывает в m_deviceMemory значение nullptr
9857 Записывает в m_allocator значение nullptr
9858 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953048"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9861 · function

```
VULKAN_HPP_NAMESPACE::DeviceMemory VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::release()
```

AST · строки 9861–9867

```
9863 Записывает в m_device значение nullptr
9864 Записывает в m_allocator значение nullptr
9865 Записывает в m_dispatcher значение nullptr
9866 Возвращает exchange( m_deviceMemory, nullptr )
```

<a id="sym-1953049"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9869 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getDevice() const
```

AST · строки 9869–9872

```
9871 Возвращает m_device
```

<a id="sym-1953050"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9874 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getDispatcher() const
```

AST · строки 9874–9878

```
9876 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
9877 Возвращает m_dispatcher
```

<a id="sym-1953051"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9880 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::swap(DeviceMemory & rhs)
```

AST · строки 9880–9886

```
9882 Вызывает std::swap( m_device, rhs.m_device )
9883 Вызывает std::swap( m_deviceMemory, rhs.m_deviceMemory )
9884 Вызывает std::swap( m_allocator, rhs.m_allocator )
9885 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953052"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::unmapMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9895 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::unmapMemory() const
```

Комментарий исходника

```
wrapper function for command vkUnmapMemory, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkUnmapMemory.html
```

<a id="sym-1953053"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getCommitment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9899 · prototype

```
VULKAN_HPP_NODISCARD DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getCommitment() const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceMemoryCommitment, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceMemoryCommitment.html
```

<a id="sym-1953054"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getMemoryWin32HandleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9905 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<HANDLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getMemoryWin32HandleNV(ExternalMemoryHandleTypeFlagsNV handleType) const
```

Комментарий исходника

```
wrapper function for command vkGetMemoryWin32HandleNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetMemoryWin32HandleNV.html
```

<a id="sym-1953055"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::setPriorityEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9912 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::setPriorityEXT(float priority) const
```

Комментарий исходника

```
wrapper function for command vkSetDeviceMemoryPriorityEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetDeviceMemoryPriorityEXT.html
```

<a id="sym-1953056"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9939 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(PhysicalDevice const & physicalDevice,int32_t drmFd,uint32_t connectorId)
```

AST · строки 9939–9942

```
9941 Записывает в *this значение physicalDevice.getDrmDisplayEXT( drmFd, connectorId )
```

<a id="sym-1953057"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9947 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(PhysicalDevice const & physicalDevice,Display & dpy,RROutput rrOutput)
```

AST · строки 9947–9950

```
9949 Записывает в *this значение physicalDevice.getRandROutputDisplayEXT( dpy, rrOutput )
```

<a id="sym-1953058"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9956 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(PhysicalDevice const & physicalDevice,uint32_t deviceRelativeId)
```

AST · строки 9956–9959

```
9958 Записывает в *this значение physicalDevice.getWinrtDisplayNV( deviceRelativeId )
```

<a id="sym-1953059"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9963 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(PhysicalDevice const & physicalDevice,VkDisplayKHR display)
```

AST · строки 9963–9966

```
9964 Инициализирует — : m_physicalDevice( physicalDevice ), m_displayKHR( display ), m_dispatcher( physicalDevice.getDispatcher() )
9965 Пустое тело функции.
```

<a id="sym-1953060"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9968 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(std::nullptr_t)
```

AST · строки 9968–9968

```
9968 Пустое тело функции.
```

<a id="sym-1953061"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::~DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9970 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::~DisplayKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9970–9973

```
9972 Вызывает clear()
```

<a id="sym-1953062"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9975 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR()
```

Явное объявление · строки 9975–9975

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953063"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9976 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(DisplayKHR const &)
```

Явное объявление · строки 9976–9976

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953064"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9978 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::DisplayKHR(DisplayKHR && rhs)
```

AST · строки 9978–9983

```
9979 Инициализирует — : m_physicalDevice( exchange( rhs.m_physicalDevice, {} ) ) , m_displayKHR( exchange( rhs.m_displayKHR, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
9982 Пустое тело функции.
```

<a id="sym-1953065"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9985 · prototype

```
DisplayKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator =(DisplayKHR const &)
```

Явное объявление · строки 9985–9985

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953066"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9987 · function

```
DisplayKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator =(DisplayKHR && rhs)
```

Границы Ctags · строки 9987–9996

```
9989 Если ( this != &rhs )
9991   Вызывает std::swap( m_physicalDevice, rhs.m_physicalDevice )
9992   Вызывает std::swap( m_displayKHR, rhs.m_displayKHR )
9993   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
9995 Возвращает *this
```

<a id="sym-1953067"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 9998 · function

```
VULKAN_HPP_NAMESPACE::DisplayKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator *() const
```

Границы Ctags · строки 9998–10001

```
10000 Возвращает m_displayKHR
```

<a id="sym-1953068"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10003 · function

```
VULKAN_HPP_NAMESPACE::DisplayKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_displayKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10003–10006

```
10005 Возвращает std::move( m_displayKHR )
```

<a id="sym-1953069"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator VULKAN_HPP_NAMESPACE::DisplayKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10008 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::operator VULKAN_HPP_NAMESPACE::DisplayKHR() const
```

Границы Ctags · строки 10008–10011

```
10010 Возвращает m_displayKHR
```

<a id="sym-1953070"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10013 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::clear()
```

Границы Ctags · строки 10013–10022

```
10015 Если ( m_displayKHR )
10017   Вызывает getDispatcher()->vkReleaseDisplayEXT( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkDisplayKHR>( m_displayKHR ) )
10019 Записывает в m_physicalDevice значение nullptr
10020 Записывает в m_displayKHR значение nullptr
10021 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953071"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10024 · function

```
VULKAN_HPP_NAMESPACE::DisplayKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::release()
```

AST · строки 10024–10029

```
10026 Записывает в m_physicalDevice значение nullptr
10027 Записывает в m_dispatcher значение nullptr
10028 Возвращает exchange( m_displayKHR, nullptr )
```

<a id="sym-1953072"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getPhysicalDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10031 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getPhysicalDevice() const
```

AST · строки 10031–10034

```
10033 Возвращает m_physicalDevice
```

<a id="sym-1953073"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10036 · function

```
detail::InstanceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getDispatcher() const
```

AST · строки 10036–10040

```
10038 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10039 Возвращает m_dispatcher
```

<a id="sym-1953074"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10042 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::swap(DisplayKHR & rhs)
```

AST · строки 10042–10047

```
10044 Вызывает std::swap( m_physicalDevice, rhs.m_physicalDevice )
10045 Вызывает std::swap( m_displayKHR, rhs.m_displayKHR )
10046 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953075"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10053 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayModePropertiesKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties() const
```

Комментарий исходника

```
wrapper function for command vkGetDisplayModePropertiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDisplayModePropertiesKHR.html
```

<a id="sym-1953076"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::createMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10057 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DisplayModeKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::createMode(DisplayModeCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953077"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10064 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DisplayModeProperties2KHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetDisplayModeProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDisplayModeProperties2KHR.html
```

<a id="sym-1953078"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10069 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<StructureChain>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::getModeProperties2() const
```

Комментарий исходника

```
wrapper function for command vkGetDisplayModeProperties2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDisplayModeProperties2KHR.html
```

<a id="sym-1953079"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::acquireWinrtNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10075 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHR::acquireWinrtNV() const
```

Комментарий исходника

```
wrapper function for command vkAcquireWinrtDisplayNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkAcquireWinrtDisplayNV.html
```

<a id="sym-1953080"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10094 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs(PhysicalDevice const & physicalDevice,uint32_t planeIndex)
```

AST · строки 10094–10097

```
10096 Записывает в *this значение physicalDevice.getDisplayPlaneSupportedDisplaysKHR( planeIndex )
```

<a id="sym-1953081"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10100 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs(std::nullptr_t)
```

AST · строки 10100–10100

```
10100 Пустое тело функции.
```

<a id="sym-1953082"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10102 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs()
```

Явное объявление · строки 10102–10102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953083"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10103 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs(DisplayKHRs const &)
```

Явное объявление · строки 10103–10103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953084"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10104 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs(DisplayKHRs && rhs)
```

Явное объявление · строки 10104–10104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1953085"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10105 · prototype

```
DisplayKHRs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::operator =(DisplayKHRs const &)
```

Явное объявление · строки 10105–10105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953086"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10106 · prototype

```
DisplayKHRs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::operator =(DisplayKHRs && rhs)
```

Явное объявление · строки 10106–10106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1953087"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10108 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayKHRs::DisplayKHRs(std::vector<DisplayKHR> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 10108–10111

```
10110 Вызывает std::swap( *this, rhs )
```

<a id="sym-1953088"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10126 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR(DisplayKHR const & display,DisplayModeCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10126–10129

```
10128 Записывает в *this значение display.createMode( createInfo, allocator )
```

<a id="sym-1953089"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10132 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR(DisplayKHR const & display,VkDisplayModeKHR displayModeKHR)
```

AST · строки 10132–10135

```
10133 Инициализирует — : m_physicalDevice( display.getPhysicalDevice() ), m_displayModeKHR( displayModeKHR ), m_dispatcher( display.getDispatcher() )
10134 Пустое тело функции.
```

<a id="sym-1953090"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10137 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR(std::nullptr_t)
```

AST · строки 10137–10137

```
10137 Пустое тело функции.
```

<a id="sym-1953091"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::~DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10139 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::~DisplayModeKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10139–10142

```
10141 Вызывает clear()
```

<a id="sym-1953092"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10144 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR()
```

Явное объявление · строки 10144–10144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953093"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10146 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR(DisplayModeKHR const & rhs)
```

AST · строки 10146–10146

```
10146 Инициализирует — : m_displayModeKHR( rhs.m_displayModeKHR ), m_dispatcher( rhs.m_dispatcher )
10146 Пустое тело функции.
```

<a id="sym-1953094"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10148 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::DisplayModeKHR(DisplayModeKHR && rhs)
```

AST · строки 10148–10153

```
10149 Инициализирует — : m_physicalDevice( exchange( rhs.m_physicalDevice, {} ) ) , m_displayModeKHR( exchange( rhs.m_displayModeKHR, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
10152 Пустое тело функции.
```

<a id="sym-1953095"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10155 · function

```
DisplayModeKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator =(DisplayModeKHR const & rhs)
```

Границы Ctags · строки 10155–10160

```
10157 Записывает в m_displayModeKHR значение rhs.m_displayModeKHR
10158 Записывает в m_dispatcher значение rhs.m_dispatcher
10159 Возвращает *this
```

<a id="sym-1953096"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10162 · function

```
DisplayModeKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator =(DisplayModeKHR && rhs)
```

Границы Ctags · строки 10162–10171

```
10164 Если ( this != &rhs )
10166   Вызывает std::swap( m_physicalDevice, rhs.m_physicalDevice )
10167   Вызывает std::swap( m_displayModeKHR, rhs.m_displayModeKHR )
10168   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
10170 Возвращает *this
```

<a id="sym-1953097"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10173 · function

```
VULKAN_HPP_NAMESPACE::DisplayModeKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator *() const
```

Границы Ctags · строки 10173–10176

```
10175 Возвращает m_displayModeKHR
```

<a id="sym-1953098"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10178 · function

```
VULKAN_HPP_NAMESPACE::DisplayModeKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_displayModeKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10178–10181

```
10180 Возвращает std::move( m_displayModeKHR )
```

<a id="sym-1953099"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator VULKAN_HPP_NAMESPACE::DisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10183 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::operator VULKAN_HPP_NAMESPACE::DisplayModeKHR() const
```

Границы Ctags · строки 10183–10186

```
10185 Возвращает m_displayModeKHR
```

<a id="sym-1953100"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10188 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::clear()
```

Границы Ctags · строки 10188–10193

```
10190 Записывает в m_physicalDevice значение nullptr
10191 Записывает в m_displayModeKHR значение nullptr
10192 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953101"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10195 · function

```
VULKAN_HPP_NAMESPACE::DisplayModeKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::release()
```

AST · строки 10195–10200

```
10197 Записывает в m_physicalDevice значение nullptr
10198 Записывает в m_dispatcher значение nullptr
10199 Возвращает exchange( m_displayModeKHR, nullptr )
```

<a id="sym-1953102"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10202 · function

```
detail::InstanceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::getDispatcher() const
```

AST · строки 10202–10206

```
10204 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10205 Возвращает m_dispatcher
```

<a id="sym-1953103"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10208 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::swap(DisplayModeKHR & rhs)
```

AST · строки 10208–10213

```
10210 Вызывает std::swap( m_physicalDevice, rhs.m_physicalDevice )
10211 Вызывает std::swap( m_displayModeKHR, rhs.m_displayModeKHR )
10212 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953104"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::getDisplayPlaneCapabilities

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10219 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DisplayPlaneCapabilitiesKHR>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DisplayModeKHR::getDisplayPlaneCapabilities(uint32_t planeIndex) const
```

Комментарий исходника

```
wrapper function for command vkGetDisplayPlaneCapabilitiesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDisplayPlaneCapabilitiesKHR.html
```

<a id="sym-1953105"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10245 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event(Device const & device,EventCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10245–10248

```
10247 Записывает в *this значение device.createEvent( createInfo, allocator )
```

<a id="sym-1953106"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10251 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event(Device const & device,VkEvent event,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10251–10254

```
10252 Инициализирует — : m_device( device ), m_event( event ), m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ), m_dispatcher( device.getDispatcher() )
10253 Пустое тело функции.
```

<a id="sym-1953107"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10256 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event(std::nullptr_t)
```

AST · строки 10256–10256

```
10256 Пустое тело функции.
```

<a id="sym-1953108"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::~Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10258 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::~Event()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10258–10261

```
10260 Вызывает clear()
```

<a id="sym-1953109"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10263 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event()
```

Явное объявление · строки 10263–10263

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953110"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10264 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event(Event const &)
```

Явное объявление · строки 10264–10264

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953111"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10266 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::Event(Event && rhs)
```

AST · строки 10266–10272

```
10267 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_event( exchange( rhs.m_event, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
10271 Пустое тело функции.
```

<a id="sym-1953112"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10274 · prototype

```
Event & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator =(Event const &)
```

Явное объявление · строки 10274–10274

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953113"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10276 · function

```
Event & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator =(Event && rhs)
```

Границы Ctags · строки 10276–10286

```
10278 Если ( this != &rhs )
10280   Вызывает std::swap( m_device, rhs.m_device )
10281   Вызывает std::swap( m_event, rhs.m_event )
10282   Вызывает std::swap( m_allocator, rhs.m_allocator )
10283   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
10285 Возвращает *this
```

<a id="sym-1953114"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10288 · function

```
VULKAN_HPP_NAMESPACE::Event const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator *() const
```

Границы Ctags · строки 10288–10291

```
10290 Возвращает m_event
```

<a id="sym-1953115"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10293 · function

```
VULKAN_HPP_NAMESPACE::Event const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator *() const
```

Возвращает результат std::move с аргументами  m_event . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10293–10296

```
10295 Возвращает std::move( m_event )
```

<a id="sym-1953116"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator VULKAN_HPP_NAMESPACE::Event

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10298 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::operator VULKAN_HPP_NAMESPACE::Event() const
```

Границы Ctags · строки 10298–10301

```
10300 Возвращает m_event
```

<a id="sym-1953117"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10303 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::clear()
```

Границы Ctags · строки 10303–10314

```
10305 Если ( m_event )
10307   Вызывает getDispatcher()->vkDestroyEvent( static_cast<VkDevice>( m_device ), static_cast<VkEvent>( m_event ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
10310 Записывает в m_device значение nullptr
10311 Записывает в m_event значение nullptr
10312 Записывает в m_allocator значение nullptr
10313 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953118"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10316 · function

```
VULKAN_HPP_NAMESPACE::Event VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::release()
```

AST · строки 10316–10322

```
10318 Записывает в m_device значение nullptr
10319 Записывает в m_allocator значение nullptr
10320 Записывает в m_dispatcher значение nullptr
10321 Возвращает exchange( m_event, nullptr )
```

<a id="sym-1953119"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10324 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getDevice() const
```

AST · строки 10324–10327

```
10326 Возвращает m_device
```

<a id="sym-1953120"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10329 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getDispatcher() const
```

AST · строки 10329–10333

```
10331 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10332 Возвращает m_dispatcher
```

<a id="sym-1953121"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10335 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::swap(Event & rhs)
```

AST · строки 10335–10341

```
10337 Вызывает std::swap( m_device, rhs.m_device )
10338 Вызывает std::swap( m_event, rhs.m_event )
10339 Вызывает std::swap( m_allocator, rhs.m_allocator )
10340 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953122"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10346 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getStatus() const
```

Комментарий исходника

```
wrapper function for command vkGetEventStatus, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetEventStatus.html
```

<a id="sym-1953123"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::set

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10349 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::set() const
```

Комментарий исходника

```
wrapper function for command vkSetEvent, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetEvent.html
```

<a id="sym-1953124"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10352 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::reset() const
```

Комментарий исходника

```
wrapper function for command vkResetEvent, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkResetEvent.html
```

<a id="sym-1953125"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10379 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV(Device const & device,ExternalComputeQueueCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10379–10384

```
10383 Записывает в *this значение device.createExternalComputeQueueNV( createInfo, allocator )
```

<a id="sym-1953126"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10387 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV(Device const & device,VkExternalComputeQueueNV externalQueue,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10387–10393

```
10388 Инициализирует — : m_device( device ) , m_externalComputeQueueNV( externalQueue ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
10392 Пустое тело функции.
```

<a id="sym-1953127"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10395 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV(std::nullptr_t)
```

AST · строки 10395–10395

```
10395 Пустое тело функции.
```

<a id="sym-1953128"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::~ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10397 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::~ExternalComputeQueueNV()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10397–10400

```
10399 Вызывает clear()
```

<a id="sym-1953129"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10402 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV()
```

Явное объявление · строки 10402–10402

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953130"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10403 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV(ExternalComputeQueueNV const &)
```

Явное объявление · строки 10403–10403

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953131"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10405 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::ExternalComputeQueueNV(ExternalComputeQueueNV && rhs)
```

AST · строки 10405–10411

```
10406 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_externalComputeQueueNV( exchange( rhs.m_externalComputeQueueNV, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
10410 Пустое тело функции.
```

<a id="sym-1953132"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10413 · prototype

```
ExternalComputeQueueNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator =(ExternalComputeQueueNV const &)
```

Явное объявление · строки 10413–10413

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953133"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10415 · function

```
ExternalComputeQueueNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator =(ExternalComputeQueueNV && rhs)
```

Границы Ctags · строки 10415–10425

```
10417 Если ( this != &rhs )
10419   Вызывает std::swap( m_device, rhs.m_device )
10420   Вызывает std::swap( m_externalComputeQueueNV, rhs.m_externalComputeQueueNV )
10421   Вызывает std::swap( m_allocator, rhs.m_allocator )
10422   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
10424 Возвращает *this
```

<a id="sym-1953134"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10427 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueNV const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator *() const
```

Границы Ctags · строки 10427–10430

```
10429 Возвращает m_externalComputeQueueNV
```

<a id="sym-1953135"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10432 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueNV const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator *() const
```

Возвращает результат std::move с аргументами  m_externalComputeQueueNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10432–10435

```
10434 Возвращает std::move( m_externalComputeQueueNV )
```

<a id="sym-1953136"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator VULKAN_HPP_NAMESPACE::ExternalComputeQueueNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10437 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::operator VULKAN_HPP_NAMESPACE::ExternalComputeQueueNV() const
```

Границы Ctags · строки 10437–10440

```
10439 Возвращает m_externalComputeQueueNV
```

<a id="sym-1953137"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10442 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::clear()
```

Границы Ctags · строки 10442–10454

```
10444 Если ( m_externalComputeQueueNV )
10446   Вызывает getDispatcher()->vkDestroyExternalComputeQueueNV( static_cast<VkDevice>( m_device ), static_cast<VkExternalComputeQueueNV>( m_externalComputeQueueNV ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
10450 Записывает в m_device значение nullptr
10451 Записывает в m_externalComputeQueueNV значение nullptr
10452 Записывает в m_allocator значение nullptr
10453 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953138"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10456 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueNV VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::release()
```

AST · строки 10456–10462

```
10458 Записывает в m_device значение nullptr
10459 Записывает в m_allocator значение nullptr
10460 Записывает в m_dispatcher значение nullptr
10461 Возвращает exchange( m_externalComputeQueueNV, nullptr )
```

<a id="sym-1953139"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10464 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getDevice() const
```

AST · строки 10464–10467

```
10466 Возвращает m_device
```

<a id="sym-1953140"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10469 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getDispatcher() const
```

AST · строки 10469–10473

```
10471 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10472 Возвращает m_dispatcher
```

<a id="sym-1953141"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10475 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::swap(ExternalComputeQueueNV & rhs)
```

AST · строки 10475–10481

```
10477 Вызывает std::swap( m_device, rhs.m_device )
10478 Вызывает std::swap( m_externalComputeQueueNV, rhs.m_externalComputeQueueNV )
10479 Вызывает std::swap( m_allocator, rhs.m_allocator )
10480 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953142"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10488 · prototype

```
VULKAN_HPP_NODISCARD std::pair<ExternalComputeQueueDataParamsNV,DataType> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ExternalComputeQueueNV::getData() const
```

Комментарий исходника

```
wrapper function for command vkGetExternalComputeQueueDataNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetExternalComputeQueueDataNV.html
```

<a id="sym-1953143"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10515 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(Device const & device,FenceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10515–10518

```
10517 Записывает в *this значение device.createFence( createInfo, allocator )
```

<a id="sym-1953144"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10522 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(Device const & device,DeviceEventInfoEXT const & deviceEventInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10522–10525

```
10524 Записывает в *this значение device.registerEventEXT( deviceEventInfo, allocator )
```

<a id="sym-1953145"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10529 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(Device const & device,DisplayKHR const & display,DisplayEventInfoEXT const & displayEventInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10529–10535

```
10534 Записывает в *this значение device.registerDisplayEventEXT( display, displayEventInfo, allocator )
```

<a id="sym-1953146"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10538 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(Device const & device,VkFence fence,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10538–10541

```
10539 Инициализирует — : m_device( device ), m_fence( fence ), m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ), m_dispatcher( device.getDispatcher() )
10540 Пустое тело функции.
```

<a id="sym-1953147"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10543 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(std::nullptr_t)
```

AST · строки 10543–10543

```
10543 Пустое тело функции.
```

<a id="sym-1953148"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::~Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10545 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::~Fence()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10545–10548

```
10547 Вызывает clear()
```

<a id="sym-1953149"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10550 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence()
```

Явное объявление · строки 10550–10550

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953150"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10551 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(Fence const &)
```

Явное объявление · строки 10551–10551

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953151"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10553 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::Fence(Fence && rhs)
```

AST · строки 10553–10559

```
10554 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_fence( exchange( rhs.m_fence, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
10558 Пустое тело функции.
```

<a id="sym-1953152"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10561 · prototype

```
Fence & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator =(Fence const &)
```

Явное объявление · строки 10561–10561

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953153"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10563 · function

```
Fence & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator =(Fence && rhs)
```

Границы Ctags · строки 10563–10573

```
10565 Если ( this != &rhs )
10567   Вызывает std::swap( m_device, rhs.m_device )
10568   Вызывает std::swap( m_fence, rhs.m_fence )
10569   Вызывает std::swap( m_allocator, rhs.m_allocator )
10570   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
10572 Возвращает *this
```

<a id="sym-1953154"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10575 · function

```
VULKAN_HPP_NAMESPACE::Fence const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator *() const
```

Границы Ctags · строки 10575–10578

```
10577 Возвращает m_fence
```

<a id="sym-1953155"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10580 · function

```
VULKAN_HPP_NAMESPACE::Fence const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator *() const
```

Возвращает результат std::move с аргументами  m_fence . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10580–10583

```
10582 Возвращает std::move( m_fence )
```

<a id="sym-1953156"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator VULKAN_HPP_NAMESPACE::Fence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10585 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::operator VULKAN_HPP_NAMESPACE::Fence() const
```

Границы Ctags · строки 10585–10588

```
10587 Возвращает m_fence
```

<a id="sym-1953157"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10590 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::clear()
```

Границы Ctags · строки 10590–10601

```
10592 Если ( m_fence )
10594   Вызывает getDispatcher()->vkDestroyFence( static_cast<VkDevice>( m_device ), static_cast<VkFence>( m_fence ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
10597 Записывает в m_device значение nullptr
10598 Записывает в m_fence значение nullptr
10599 Записывает в m_allocator значение nullptr
10600 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953158"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10603 · function

```
VULKAN_HPP_NAMESPACE::Fence VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::release()
```

AST · строки 10603–10609

```
10605 Записывает в m_device значение nullptr
10606 Записывает в m_allocator значение nullptr
10607 Записывает в m_dispatcher значение nullptr
10608 Возвращает exchange( m_fence, nullptr )
```

<a id="sym-1953159"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10611 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getDevice() const
```

AST · строки 10611–10614

```
10613 Возвращает m_device
```

<a id="sym-1953160"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10616 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getDispatcher() const
```

AST · строки 10616–10620

```
10618 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10619 Возвращает m_dispatcher
```

<a id="sym-1953161"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10622 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::swap(Fence & rhs)
```

AST · строки 10622–10628

```
10624 Вызывает std::swap( m_device, rhs.m_device )
10625 Вызывает std::swap( m_fence, rhs.m_fence )
10626 Вызывает std::swap( m_allocator, rhs.m_allocator )
10627 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953162"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10633 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getStatus() const
```

Комментарий исходника

```
wrapper function for command vkGetFenceStatus, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetFenceStatus.html
```

<a id="sym-1953163"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10660 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer(Device const & device,FramebufferCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10660–10663

```
10662 Записывает в *this значение device.createFramebuffer( createInfo, allocator )
```

<a id="sym-1953164"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10666 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer(Device const & device,VkFramebuffer framebuffer,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10666–10672

```
10667 Инициализирует — : m_device( device ) , m_framebuffer( framebuffer ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
10671 Пустое тело функции.
```

<a id="sym-1953165"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10674 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer(std::nullptr_t)
```

AST · строки 10674–10674

```
10674 Пустое тело функции.
```

<a id="sym-1953166"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::~Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10676 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::~Framebuffer()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10676–10679

```
10678 Вызывает clear()
```

<a id="sym-1953167"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10681 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer()
```

Явное объявление · строки 10681–10681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953168"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10682 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer(Framebuffer const &)
```

Явное объявление · строки 10682–10682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953169"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10684 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::Framebuffer(Framebuffer && rhs)
```

AST · строки 10684–10690

```
10685 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_framebuffer( exchange( rhs.m_framebuffer, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
10689 Пустое тело функции.
```

<a id="sym-1953170"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10692 · prototype

```
Framebuffer & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator =(Framebuffer const &)
```

Явное объявление · строки 10692–10692

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953171"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10694 · function

```
Framebuffer & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator =(Framebuffer && rhs)
```

Границы Ctags · строки 10694–10704

```
10696 Если ( this != &rhs )
10698   Вызывает std::swap( m_device, rhs.m_device )
10699   Вызывает std::swap( m_framebuffer, rhs.m_framebuffer )
10700   Вызывает std::swap( m_allocator, rhs.m_allocator )
10701   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
10703 Возвращает *this
```

<a id="sym-1953172"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10706 · function

```
VULKAN_HPP_NAMESPACE::Framebuffer const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator *() const
```

Границы Ctags · строки 10706–10709

```
10708 Возвращает m_framebuffer
```

<a id="sym-1953173"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10711 · function

```
VULKAN_HPP_NAMESPACE::Framebuffer const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator *() const
```

Возвращает результат std::move с аргументами  m_framebuffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10711–10714

```
10713 Возвращает std::move( m_framebuffer )
```

<a id="sym-1953174"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator VULKAN_HPP_NAMESPACE::Framebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10716 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::operator VULKAN_HPP_NAMESPACE::Framebuffer() const
```

Границы Ctags · строки 10716–10719

```
10718 Возвращает m_framebuffer
```

<a id="sym-1953175"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10721 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::clear()
```

Границы Ctags · строки 10721–10732

```
10723 Если ( m_framebuffer )
10725   Вызывает getDispatcher()->vkDestroyFramebuffer( static_cast<VkDevice>( m_device ), static_cast<VkFramebuffer>( m_framebuffer ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
10728 Записывает в m_device значение nullptr
10729 Записывает в m_framebuffer значение nullptr
10730 Записывает в m_allocator значение nullptr
10731 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953176"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10734 · function

```
VULKAN_HPP_NAMESPACE::Framebuffer VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::release()
```

AST · строки 10734–10740

```
10736 Записывает в m_device значение nullptr
10737 Записывает в m_allocator значение nullptr
10738 Записывает в m_dispatcher значение nullptr
10739 Возвращает exchange( m_framebuffer, nullptr )
```

<a id="sym-1953177"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10742 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getDevice() const
```

AST · строки 10742–10745

```
10744 Возвращает m_device
```

<a id="sym-1953178"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10747 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getDispatcher() const
```

AST · строки 10747–10751

```
10749 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10750 Возвращает m_dispatcher
```

<a id="sym-1953179"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10753 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::swap(Framebuffer & rhs)
```

AST · строки 10753–10759

```
10755 Вызывает std::swap( m_device, rhs.m_device )
10756 Вызывает std::swap( m_framebuffer, rhs.m_framebuffer )
10757 Вызывает std::swap( m_allocator, rhs.m_allocator )
10758 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953180"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getTilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10765 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<TilePropertiesQCOM>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Framebuffer::getTilePropertiesQCOM() const
```

Комментарий исходника

```
wrapper function for command vkGetFramebufferTilePropertiesQCOM, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetFramebufferTilePropertiesQCOM.html
```

<a id="sym-1953181"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10792 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image(Device const & device,ImageCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10792–10795

```
10794 Записывает в *this значение device.createImage( createInfo, allocator )
```

<a id="sym-1953182"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10798 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image(Device const & device,VkImage image,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10798–10801

```
10799 Инициализирует — : m_device( device ), m_image( image ), m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ), m_dispatcher( device.getDispatcher() )
10800 Пустое тело функции.
```

<a id="sym-1953183"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10803 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image(std::nullptr_t)
```

AST · строки 10803–10803

```
10803 Пустое тело функции.
```

<a id="sym-1953184"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::~Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10805 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::~Image()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10805–10808

```
10807 Вызывает clear()
```

<a id="sym-1953185"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10810 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image()
```

Явное объявление · строки 10810–10810

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953186"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10811 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image(Image const &)
```

Явное объявление · строки 10811–10811

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953187"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10813 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image(Image && rhs)
```

AST · строки 10813–10819

```
10814 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_image( exchange( rhs.m_image, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
10818 Пустое тело функции.
```

<a id="sym-1953188"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10821 · prototype

```
Image & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator =(Image const &)
```

Явное объявление · строки 10821–10821

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953189"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10823 · function

```
Image & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator =(Image && rhs)
```

Границы Ctags · строки 10823–10833

```
10825 Если ( this != &rhs )
10827   Вызывает std::swap( m_device, rhs.m_device )
10828   Вызывает std::swap( m_image, rhs.m_image )
10829   Вызывает std::swap( m_allocator, rhs.m_allocator )
10830   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
10832 Возвращает *this
```

<a id="sym-1953190"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10835 · function

```
VULKAN_HPP_NAMESPACE::Image const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator *() const
```

Границы Ctags · строки 10835–10838

```
10837 Возвращает m_image
```

<a id="sym-1953191"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10840 · function

```
VULKAN_HPP_NAMESPACE::Image const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator *() const
```

Возвращает результат std::move с аргументами  m_image . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10840–10843

```
10842 Возвращает std::move( m_image )
```

<a id="sym-1953192"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator VULKAN_HPP_NAMESPACE::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10845 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::operator VULKAN_HPP_NAMESPACE::Image() const
```

Границы Ctags · строки 10845–10848

```
10847 Возвращает m_image
```

<a id="sym-1953193"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10850 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::clear()
```

Границы Ctags · строки 10850–10861

```
10852 Если ( m_image )
10854   Вызывает getDispatcher()->vkDestroyImage( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
10857 Записывает в m_device значение nullptr
10858 Записывает в m_image значение nullptr
10859 Записывает в m_allocator значение nullptr
10860 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953194"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10863 · function

```
VULKAN_HPP_NAMESPACE::Image VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::release()
```

AST · строки 10863–10869

```
10865 Записывает в m_device значение nullptr
10866 Записывает в m_allocator значение nullptr
10867 Записывает в m_dispatcher значение nullptr
10868 Возвращает exchange( m_image, nullptr )
```

<a id="sym-1953195"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10871 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDevice() const
```

AST · строки 10871–10874

```
10873 Возвращает m_device
```

<a id="sym-1953196"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10876 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDispatcher() const
```

AST · строки 10876–10880

```
10878 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
10879 Возвращает m_dispatcher
```

<a id="sym-1953197"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10882 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::swap(Image & rhs)
```

AST · строки 10882–10888

```
10884 Вызывает std::swap( m_device, rhs.m_device )
10885 Вызывает std::swap( m_image, rhs.m_image )
10886 Вызывает std::swap( m_allocator, rhs.m_allocator )
10887 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953198"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::bindMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10893 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::bindMemory(VULKAN_HPP_NAMESPACE::DeviceMemory memory,DeviceSize memoryOffset) const
```

Комментарий исходника

```
wrapper function for command vkBindImageMemory, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindImageMemory.html
```

<a id="sym-1953199"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10897 · prototype

```
VULKAN_HPP_NODISCARD MemoryRequirements VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getMemoryRequirements() const
```

Комментарий исходника

```
wrapper function for command vkGetImageMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageMemoryRequirements.html
```

<a id="sym-1953200"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSparseMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10901 · prototype

```
VULKAN_HPP_NODISCARD std::vector<SparseImageMemoryRequirements> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSparseMemoryRequirements() const
```

Комментарий исходника

```
wrapper function for command vkGetImageSparseMemoryRequirements, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSparseMemoryRequirements.html
```

<a id="sym-1953201"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10905 · prototype

```
VULKAN_HPP_NODISCARD SubresourceLayout VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout(const ImageSubresource & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout.html
```

<a id="sym-1953202"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10911 · prototype

```
VULKAN_HPP_NODISCARD SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2(const ImageSubresource2 & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout2.html
```

<a id="sym-1953203"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10916 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2(const ImageSubresource2 & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout2, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout2.html
```

<a id="sym-1953204"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDrmFormatModifierPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10922 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ImageDrmFormatModifierPropertiesEXT>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getDrmFormatModifierPropertiesEXT() const
```

Комментарий исходника

```
wrapper function for command vkGetImageDrmFormatModifierPropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageDrmFormatModifierPropertiesEXT.html
```

<a id="sym-1953205"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10928 · prototype

```
VULKAN_HPP_NODISCARD SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT(const ImageSubresource2 & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout2EXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout2EXT.html
```

<a id="sym-1953206"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10933 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2EXT(const ImageSubresource2 & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout2EXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout2EXT.html
```

<a id="sym-1953207"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10939 · prototype

```
VULKAN_HPP_NODISCARD SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR(const ImageSubresource2 & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout2KHR.html
```

<a id="sym-1953208"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10944 · prototype

```
VULKAN_HPP_NODISCARD StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout2KHR(const ImageSubresource2 & subresource) const
```

Комментарий исходника

```
wrapper function for command vkGetImageSubresourceLayout2KHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageSubresourceLayout2KHR.html
```

<a id="sym-1953209"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10947 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::Image(VULKAN_HPP_NAMESPACE::Device device,VULKAN_HPP_NAMESPACE::Image image,const AllocationCallbacks * allocator,detail::DeviceDispatcher const * dispatcher)
```

AST · строки 10947–10956

```
10951 Инициализирует — : m_device( exchange( device, {} ) ) , m_image( exchange( image, {} ) ) , m_allocator( exchange( allocator, {} ) ) , m_dispatcher( exchange( dispatcher, nullptr ) )
10955 Пустое тело функции.
```

<a id="sym-1953210"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10983 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView(Device const & device,ImageViewCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10983–10986

```
10985 Записывает в *this значение device.createImageView( createInfo, allocator )
```

<a id="sym-1953211"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10989 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView(Device const & device,VkImageView imageView,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 10989–10995

```
10990 Инициализирует — : m_device( device ) , m_imageView( imageView ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
10994 Пустое тело функции.
```

<a id="sym-1953212"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10997 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView(std::nullptr_t)
```

AST · строки 10997–10997

```
10997 Пустое тело функции.
```

<a id="sym-1953213"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::~ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 10999 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::~ImageView()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10999–11002

```
11001 Вызывает clear()
```

<a id="sym-1953214"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11004 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView()
```

Явное объявление · строки 11004–11004

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953215"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11005 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView(ImageView const &)
```

Явное объявление · строки 11005–11005

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953216"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11007 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::ImageView(ImageView && rhs)
```

AST · строки 11007–11013

```
11008 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_imageView( exchange( rhs.m_imageView, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11012 Пустое тело функции.
```

<a id="sym-1953217"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11015 · prototype

```
ImageView & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator =(ImageView const &)
```

Явное объявление · строки 11015–11015

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953218"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11017 · function

```
ImageView & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator =(ImageView && rhs)
```

Границы Ctags · строки 11017–11027

```
11019 Если ( this != &rhs )
11021   Вызывает std::swap( m_device, rhs.m_device )
11022   Вызывает std::swap( m_imageView, rhs.m_imageView )
11023   Вызывает std::swap( m_allocator, rhs.m_allocator )
11024   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11026 Возвращает *this
```

<a id="sym-1953219"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11029 · function

```
VULKAN_HPP_NAMESPACE::ImageView const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator *() const
```

Границы Ctags · строки 11029–11032

```
11031 Возвращает m_imageView
```

<a id="sym-1953220"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11034 · function

```
VULKAN_HPP_NAMESPACE::ImageView const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator *() const
```

Возвращает результат std::move с аргументами  m_imageView . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11034–11037

```
11036 Возвращает std::move( m_imageView )
```

<a id="sym-1953221"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator VULKAN_HPP_NAMESPACE::ImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11039 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::operator VULKAN_HPP_NAMESPACE::ImageView() const
```

Границы Ctags · строки 11039–11042

```
11041 Возвращает m_imageView
```

<a id="sym-1953222"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11044 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::clear()
```

Границы Ctags · строки 11044–11055

```
11046 Если ( m_imageView )
11048   Вызывает getDispatcher()->vkDestroyImageView( static_cast<VkDevice>( m_device ), static_cast<VkImageView>( m_imageView ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11051 Записывает в m_device значение nullptr
11052 Записывает в m_imageView значение nullptr
11053 Записывает в m_allocator значение nullptr
11054 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953223"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11057 · function

```
VULKAN_HPP_NAMESPACE::ImageView VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::release()
```

AST · строки 11057–11063

```
11059 Записывает в m_device значение nullptr
11060 Записывает в m_allocator значение nullptr
11061 Записывает в m_dispatcher значение nullptr
11062 Возвращает exchange( m_imageView, nullptr )
```

<a id="sym-1953224"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11065 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getDevice() const
```

AST · строки 11065–11068

```
11067 Возвращает m_device
```

<a id="sym-1953225"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11070 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getDispatcher() const
```

AST · строки 11070–11074

```
11072 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11073 Возвращает m_dispatcher
```

<a id="sym-1953226"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11076 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::swap(ImageView & rhs)
```

AST · строки 11076–11082

```
11078 Вызывает std::swap( m_device, rhs.m_device )
11079 Вызывает std::swap( m_imageView, rhs.m_imageView )
11080 Вызывает std::swap( m_allocator, rhs.m_allocator )
11081 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953227"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getAddressNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11087 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ImageViewAddressPropertiesNVX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ImageView::getAddressNVX() const
```

Комментарий исходника

```
wrapper function for command vkGetImageViewAddressNVX, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetImageViewAddressNVX.html
```

<a id="sym-1953228"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11114 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT(Device const & device,IndirectCommandsLayoutCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11114–11119

```
11118 Записывает в *this значение device.createIndirectCommandsLayoutEXT( createInfo, allocator )
```

<a id="sym-1953229"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11122 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT(Device const & device,VkIndirectCommandsLayoutEXT indirectCommandsLayout,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11122–11130

```
11125 Инициализирует — : m_device( device ) , m_indirectCommandsLayoutEXT( indirectCommandsLayout ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
11129 Пустое тело функции.
```

<a id="sym-1953230"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11132 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT(std::nullptr_t)
```

AST · строки 11132–11132

```
11132 Пустое тело функции.
```

<a id="sym-1953231"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::~IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11134 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::~IndirectCommandsLayoutEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11134–11137

```
11136 Вызывает clear()
```

<a id="sym-1953232"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11139 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT()
```

Явное объявление · строки 11139–11139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953233"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11140 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT(IndirectCommandsLayoutEXT const &)
```

Явное объявление · строки 11140–11140

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953234"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11142 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::IndirectCommandsLayoutEXT(IndirectCommandsLayoutEXT && rhs)
```

AST · строки 11142–11148

```
11143 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_indirectCommandsLayoutEXT( exchange( rhs.m_indirectCommandsLayoutEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11147 Пустое тело функции.
```

<a id="sym-1953235"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11150 · prototype

```
IndirectCommandsLayoutEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator =(IndirectCommandsLayoutEXT const &)
```

Явное объявление · строки 11150–11150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953236"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11152 · function

```
IndirectCommandsLayoutEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator =(IndirectCommandsLayoutEXT && rhs)
```

Границы Ctags · строки 11152–11162

```
11154 Если ( this != &rhs )
11156   Вызывает std::swap( m_device, rhs.m_device )
11157   Вызывает std::swap( m_indirectCommandsLayoutEXT, rhs.m_indirectCommandsLayoutEXT )
11158   Вызывает std::swap( m_allocator, rhs.m_allocator )
11159   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11161 Возвращает *this
```

<a id="sym-1953237"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11164 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator *() const
```

Границы Ctags · строки 11164–11167

```
11166 Возвращает m_indirectCommandsLayoutEXT
```

<a id="sym-1953238"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11169 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_indirectCommandsLayoutEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11169–11172

```
11171 Возвращает std::move( m_indirectCommandsLayoutEXT )
```

<a id="sym-1953239"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11174 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::operator VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutEXT() const
```

Границы Ctags · строки 11174–11177

```
11176 Возвращает m_indirectCommandsLayoutEXT
```

<a id="sym-1953240"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11179 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::clear()
```

Границы Ctags · строки 11179–11191

```
11181 Если ( m_indirectCommandsLayoutEXT )
11183   Вызывает getDispatcher()->vkDestroyIndirectCommandsLayoutEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectCommandsLayoutEXT>( m_indirectCommandsLayoutEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11187 Записывает в m_device значение nullptr
11188 Записывает в m_indirectCommandsLayoutEXT значение nullptr
11189 Записывает в m_allocator значение nullptr
11190 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953241"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11193 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::release()
```

AST · строки 11193–11199

```
11195 Записывает в m_device значение nullptr
11196 Записывает в m_allocator значение nullptr
11197 Записывает в m_dispatcher значение nullptr
11198 Возвращает exchange( m_indirectCommandsLayoutEXT, nullptr )
```

<a id="sym-1953242"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11201 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::getDevice() const
```

AST · строки 11201–11204

```
11203 Возвращает m_device
```

<a id="sym-1953243"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11206 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::getDispatcher() const
```

AST · строки 11206–11210

```
11208 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11209 Возвращает m_dispatcher
```

<a id="sym-1953244"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11212 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutEXT::swap(IndirectCommandsLayoutEXT & rhs)
```

AST · строки 11212–11218

```
11214 Вызывает std::swap( m_device, rhs.m_device )
11215 Вызывает std::swap( m_indirectCommandsLayoutEXT, rhs.m_indirectCommandsLayoutEXT )
11216 Вызывает std::swap( m_allocator, rhs.m_allocator )
11217 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953245"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11245 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV(Device const & device,IndirectCommandsLayoutCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11245–11250

```
11249 Записывает в *this значение device.createIndirectCommandsLayoutNV( createInfo, allocator )
```

<a id="sym-1953246"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11253 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV(Device const & device,VkIndirectCommandsLayoutNV indirectCommandsLayout,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11253–11261

```
11256 Инициализирует — : m_device( device ) , m_indirectCommandsLayoutNV( indirectCommandsLayout ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
11260 Пустое тело функции.
```

<a id="sym-1953247"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11263 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV(std::nullptr_t)
```

AST · строки 11263–11263

```
11263 Пустое тело функции.
```

<a id="sym-1953248"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::~IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11265 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::~IndirectCommandsLayoutNV()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11265–11268

```
11267 Вызывает clear()
```

<a id="sym-1953249"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11270 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV()
```

Явное объявление · строки 11270–11270

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953250"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11271 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV(IndirectCommandsLayoutNV const &)
```

Явное объявление · строки 11271–11271

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953251"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11273 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::IndirectCommandsLayoutNV(IndirectCommandsLayoutNV && rhs)
```

AST · строки 11273–11279

```
11274 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_indirectCommandsLayoutNV( exchange( rhs.m_indirectCommandsLayoutNV, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11278 Пустое тело функции.
```

<a id="sym-1953252"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11281 · prototype

```
IndirectCommandsLayoutNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator =(IndirectCommandsLayoutNV const &)
```

Явное объявление · строки 11281–11281

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953253"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11283 · function

```
IndirectCommandsLayoutNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator =(IndirectCommandsLayoutNV && rhs)
```

Границы Ctags · строки 11283–11293

```
11285 Если ( this != &rhs )
11287   Вызывает std::swap( m_device, rhs.m_device )
11288   Вызывает std::swap( m_indirectCommandsLayoutNV, rhs.m_indirectCommandsLayoutNV )
11289   Вызывает std::swap( m_allocator, rhs.m_allocator )
11290   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11292 Возвращает *this
```

<a id="sym-1953254"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11295 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutNV const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator *() const
```

Границы Ctags · строки 11295–11298

```
11297 Возвращает m_indirectCommandsLayoutNV
```

<a id="sym-1953255"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11300 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutNV const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator *() const
```

Возвращает результат std::move с аргументами  m_indirectCommandsLayoutNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11300–11303

```
11302 Возвращает std::move( m_indirectCommandsLayoutNV )
```

<a id="sym-1953256"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11305 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::operator VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutNV() const
```

Границы Ctags · строки 11305–11308

```
11307 Возвращает m_indirectCommandsLayoutNV
```

<a id="sym-1953257"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11310 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::clear()
```

Границы Ctags · строки 11310–11322

```
11312 Если ( m_indirectCommandsLayoutNV )
11314   Вызывает getDispatcher()->vkDestroyIndirectCommandsLayoutNV( static_cast<VkDevice>( m_device ), static_cast<VkIndirectCommandsLayoutNV>( m_indirectCommandsLayoutNV ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11318 Записывает в m_device значение nullptr
11319 Записывает в m_indirectCommandsLayoutNV значение nullptr
11320 Записывает в m_allocator значение nullptr
11321 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953258"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11324 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutNV VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::release()
```

AST · строки 11324–11330

```
11326 Записывает в m_device значение nullptr
11327 Записывает в m_allocator значение nullptr
11328 Записывает в m_dispatcher значение nullptr
11329 Возвращает exchange( m_indirectCommandsLayoutNV, nullptr )
```

<a id="sym-1953259"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11332 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::getDevice() const
```

AST · строки 11332–11335

```
11334 Возвращает m_device
```

<a id="sym-1953260"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11337 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::getDispatcher() const
```

AST · строки 11337–11341

```
11339 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11340 Возвращает m_dispatcher
```

<a id="sym-1953261"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11343 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectCommandsLayoutNV::swap(IndirectCommandsLayoutNV & rhs)
```

AST · строки 11343–11349

```
11345 Вызывает std::swap( m_device, rhs.m_device )
11346 Вызывает std::swap( m_indirectCommandsLayoutNV, rhs.m_indirectCommandsLayoutNV )
11347 Вызывает std::swap( m_allocator, rhs.m_allocator )
11348 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953262"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11376 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT(Device const & device,IndirectExecutionSetCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11376–11381

```
11380 Записывает в *this значение device.createIndirectExecutionSetEXT( createInfo, allocator )
```

<a id="sym-1953263"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11384 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT(Device const & device,VkIndirectExecutionSetEXT indirectExecutionSet,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11384–11390

```
11385 Инициализирует — : m_device( device ) , m_indirectExecutionSetEXT( indirectExecutionSet ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
11389 Пустое тело функции.
```

<a id="sym-1953264"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11392 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT(std::nullptr_t)
```

AST · строки 11392–11392

```
11392 Пустое тело функции.
```

<a id="sym-1953265"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::~IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11394 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::~IndirectExecutionSetEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11394–11397

```
11396 Вызывает clear()
```

<a id="sym-1953266"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11399 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT()
```

Явное объявление · строки 11399–11399

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953267"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11400 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT(IndirectExecutionSetEXT const &)
```

Явное объявление · строки 11400–11400

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953268"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11402 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::IndirectExecutionSetEXT(IndirectExecutionSetEXT && rhs)
```

AST · строки 11402–11408

```
11403 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_indirectExecutionSetEXT( exchange( rhs.m_indirectExecutionSetEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11407 Пустое тело функции.
```

<a id="sym-1953269"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11410 · prototype

```
IndirectExecutionSetEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator =(IndirectExecutionSetEXT const &)
```

Явное объявление · строки 11410–11410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953270"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11412 · function

```
IndirectExecutionSetEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator =(IndirectExecutionSetEXT && rhs)
```

Границы Ctags · строки 11412–11422

```
11414 Если ( this != &rhs )
11416   Вызывает std::swap( m_device, rhs.m_device )
11417   Вызывает std::swap( m_indirectExecutionSetEXT, rhs.m_indirectExecutionSetEXT )
11418   Вызывает std::swap( m_allocator, rhs.m_allocator )
11419   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11421 Возвращает *this
```

<a id="sym-1953271"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11424 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator *() const
```

Границы Ctags · строки 11424–11427

```
11426 Возвращает m_indirectExecutionSetEXT
```

<a id="sym-1953272"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11429 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_indirectExecutionSetEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11429–11432

```
11431 Возвращает std::move( m_indirectExecutionSetEXT )
```

<a id="sym-1953273"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator VULKAN_HPP_NAMESPACE::IndirectExecutionSetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11434 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::operator VULKAN_HPP_NAMESPACE::IndirectExecutionSetEXT() const
```

Границы Ctags · строки 11434–11437

```
11436 Возвращает m_indirectExecutionSetEXT
```

<a id="sym-1953274"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11439 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::clear()
```

Границы Ctags · строки 11439–11451

```
11441 Если ( m_indirectExecutionSetEXT )
11443   Вызывает getDispatcher()->vkDestroyIndirectExecutionSetEXT( static_cast<VkDevice>( m_device ), static_cast<VkIndirectExecutionSetEXT>( m_indirectExecutionSetEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11447 Записывает в m_device значение nullptr
11448 Записывает в m_indirectExecutionSetEXT значение nullptr
11449 Записывает в m_allocator значение nullptr
11450 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953275"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11453 · function

```
VULKAN_HPP_NAMESPACE::IndirectExecutionSetEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::release()
```

AST · строки 11453–11459

```
11455 Записывает в m_device значение nullptr
11456 Записывает в m_allocator значение nullptr
11457 Записывает в m_dispatcher значение nullptr
11458 Возвращает exchange( m_indirectExecutionSetEXT, nullptr )
```

<a id="sym-1953276"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11461 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::getDevice() const
```

AST · строки 11461–11464

```
11463 Возвращает m_device
```

<a id="sym-1953277"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11466 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::getDispatcher() const
```

AST · строки 11466–11470

```
11468 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11469 Возвращает m_dispatcher
```

<a id="sym-1953278"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11472 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::swap(IndirectExecutionSetEXT & rhs)
```

AST · строки 11472–11478

```
11474 Вызывает std::swap( m_device, rhs.m_device )
11475 Вызывает std::swap( m_indirectExecutionSetEXT, rhs.m_indirectExecutionSetEXT )
11476 Вызывает std::swap( m_allocator, rhs.m_allocator )
11477 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953279"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updatePipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11484 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updatePipeline(ArrayProxy<const WriteIndirectExecutionSetPipelineEXT> const & executionSetWrites) const
```

Комментарий исходника

```
wrapper function for command vkUpdateIndirectExecutionSetPipelineEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUpdateIndirectExecutionSetPipelineEXT.html
```

<a id="sym-1953280"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updateShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11488 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::IndirectExecutionSetEXT::updateShader(ArrayProxy<const WriteIndirectExecutionSetShaderEXT> const & executionSetWrites) const
```

Комментарий исходника

```
wrapper function for command vkUpdateIndirectExecutionSetShaderEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUpdateIndirectExecutionSetShaderEXT.html
```

<a id="sym-1953281"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11515 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT(Device const & device,MicromapCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11515–11518

```
11517 Записывает в *this значение device.createMicromapEXT( createInfo, allocator )
```

<a id="sym-1953282"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11521 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT(Device const & device,VkMicromapEXT micromap,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11521–11527

```
11522 Инициализирует — : m_device( device ) , m_micromapEXT( micromap ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
11526 Пустое тело функции.
```

<a id="sym-1953283"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11529 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT(std::nullptr_t)
```

AST · строки 11529–11529

```
11529 Пустое тело функции.
```

<a id="sym-1953284"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::~MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11531 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::~MicromapEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11531–11534

```
11533 Вызывает clear()
```

<a id="sym-1953285"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11536 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT()
```

Явное объявление · строки 11536–11536

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953286"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11537 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT(MicromapEXT const &)
```

Явное объявление · строки 11537–11537

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953287"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11539 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::MicromapEXT(MicromapEXT && rhs)
```

AST · строки 11539–11545

```
11540 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_micromapEXT( exchange( rhs.m_micromapEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11544 Пустое тело функции.
```

<a id="sym-1953288"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11547 · prototype

```
MicromapEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator =(MicromapEXT const &)
```

Явное объявление · строки 11547–11547

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953289"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11549 · function

```
MicromapEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator =(MicromapEXT && rhs)
```

Границы Ctags · строки 11549–11559

```
11551 Если ( this != &rhs )
11553   Вызывает std::swap( m_device, rhs.m_device )
11554   Вызывает std::swap( m_micromapEXT, rhs.m_micromapEXT )
11555   Вызывает std::swap( m_allocator, rhs.m_allocator )
11556   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11558 Возвращает *this
```

<a id="sym-1953290"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11561 · function

```
VULKAN_HPP_NAMESPACE::MicromapEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator *() const
```

Границы Ctags · строки 11561–11564

```
11563 Возвращает m_micromapEXT
```

<a id="sym-1953291"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11566 · function

```
VULKAN_HPP_NAMESPACE::MicromapEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_micromapEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11566–11569

```
11568 Возвращает std::move( m_micromapEXT )
```

<a id="sym-1953292"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator VULKAN_HPP_NAMESPACE::MicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11571 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::operator VULKAN_HPP_NAMESPACE::MicromapEXT() const
```

Границы Ctags · строки 11571–11574

```
11573 Возвращает m_micromapEXT
```

<a id="sym-1953293"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11576 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::clear()
```

Границы Ctags · строки 11576–11587

```
11578 Если ( m_micromapEXT )
11580   Вызывает getDispatcher()->vkDestroyMicromapEXT( static_cast<VkDevice>( m_device ), static_cast<VkMicromapEXT>( m_micromapEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11583 Записывает в m_device значение nullptr
11584 Записывает в m_micromapEXT значение nullptr
11585 Записывает в m_allocator значение nullptr
11586 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953294"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11589 · function

```
VULKAN_HPP_NAMESPACE::MicromapEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::release()
```

AST · строки 11589–11595

```
11591 Записывает в m_device значение nullptr
11592 Записывает в m_allocator значение nullptr
11593 Записывает в m_dispatcher значение nullptr
11594 Возвращает exchange( m_micromapEXT, nullptr )
```

<a id="sym-1953295"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11597 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::getDevice() const
```

AST · строки 11597–11600

```
11599 Возвращает m_device
```

<a id="sym-1953296"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11602 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::getDispatcher() const
```

AST · строки 11602–11606

```
11604 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11605 Возвращает m_dispatcher
```

<a id="sym-1953297"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11608 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::MicromapEXT::swap(MicromapEXT & rhs)
```

AST · строки 11608–11614

```
11610 Вызывает std::swap( m_device, rhs.m_device )
11611 Вызывает std::swap( m_micromapEXT, rhs.m_micromapEXT )
11612 Вызывает std::swap( m_allocator, rhs.m_allocator )
11613 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953298"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11641 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(Device const & device,OpticalFlowSessionCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11641–11644

```
11643 Записывает в *this значение device.createOpticalFlowSessionNV( createInfo, allocator )
```

<a id="sym-1953299"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11647 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(Device const & device,VkOpticalFlowSessionNV session,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11647–11653

```
11648 Инициализирует — : m_device( device ) , m_opticalFlowSessionNV( session ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
11652 Пустое тело функции.
```

<a id="sym-1953300"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11655 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(std::nullptr_t)
```

AST · строки 11655–11655

```
11655 Пустое тело функции.
```

<a id="sym-1953301"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::~OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11657 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::~OpticalFlowSessionNV()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11657–11660

```
11659 Вызывает clear()
```

<a id="sym-1953302"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11662 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV()
```

Явное объявление · строки 11662–11662

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953303"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11663 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(OpticalFlowSessionNV const &)
```

Явное объявление · строки 11663–11663

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953304"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11665 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::OpticalFlowSessionNV(OpticalFlowSessionNV && rhs)
```

AST · строки 11665–11671

```
11666 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_opticalFlowSessionNV( exchange( rhs.m_opticalFlowSessionNV, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11670 Пустое тело функции.
```

<a id="sym-1953305"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11673 · prototype

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator =(OpticalFlowSessionNV const &)
```

Явное объявление · строки 11673–11673

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953306"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11675 · function

```
OpticalFlowSessionNV & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator =(OpticalFlowSessionNV && rhs)
```

Границы Ctags · строки 11675–11685

```
11677 Если ( this != &rhs )
11679   Вызывает std::swap( m_device, rhs.m_device )
11680   Вызывает std::swap( m_opticalFlowSessionNV, rhs.m_opticalFlowSessionNV )
11681   Вызывает std::swap( m_allocator, rhs.m_allocator )
11682   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11684 Возвращает *this
```

<a id="sym-1953307"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11687 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator *() const
```

Границы Ctags · строки 11687–11690

```
11689 Возвращает m_opticalFlowSessionNV
```

<a id="sym-1953308"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11692 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator *() const
```

Возвращает результат std::move с аргументами  m_opticalFlowSessionNV . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11692–11695

```
11694 Возвращает std::move( m_opticalFlowSessionNV )
```

<a id="sym-1953309"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11697 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::operator VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV() const
```

Границы Ctags · строки 11697–11700

```
11699 Возвращает m_opticalFlowSessionNV
```

<a id="sym-1953310"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11702 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::clear()
```

Границы Ctags · строки 11702–11714

```
11704 Если ( m_opticalFlowSessionNV )
11706   Вызывает getDispatcher()->vkDestroyOpticalFlowSessionNV( static_cast<VkDevice>( m_device ), static_cast<VkOpticalFlowSessionNV>( m_opticalFlowSessionNV ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11710 Записывает в m_device значение nullptr
11711 Записывает в m_opticalFlowSessionNV значение nullptr
11712 Записывает в m_allocator значение nullptr
11713 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953311"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11716 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionNV VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::release()
```

AST · строки 11716–11722

```
11718 Записывает в m_device значение nullptr
11719 Записывает в m_allocator значение nullptr
11720 Записывает в m_dispatcher значение nullptr
11721 Возвращает exchange( m_opticalFlowSessionNV, nullptr )
```

<a id="sym-1953312"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11724 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::getDevice() const
```

AST · строки 11724–11727

```
11726 Возвращает m_device
```

<a id="sym-1953313"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11729 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::getDispatcher() const
```

AST · строки 11729–11733

```
11731 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11732 Возвращает m_dispatcher
```

<a id="sym-1953314"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11735 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::swap(OpticalFlowSessionNV & rhs)
```

AST · строки 11735–11741

```
11737 Вызывает std::swap( m_device, rhs.m_device )
11738 Вызывает std::swap( m_opticalFlowSessionNV, rhs.m_opticalFlowSessionNV )
11739 Вызывает std::swap( m_allocator, rhs.m_allocator )
11740 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953315"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::bindImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11748 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::OpticalFlowSessionNV::bindImage(OpticalFlowSessionBindingPointNV bindingPoint,VULKAN_HPP_NAMESPACE::ImageView view,ImageLayout layout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953316"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11776 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(Device const & device,PerformanceConfigurationAcquireInfoINTEL const & acquireInfo)
```

AST · строки 11776–11779

```
11778 Записывает в *this значение device.acquirePerformanceConfigurationINTEL( acquireInfo )
```

<a id="sym-1953317"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11782 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(Device const & device,VkPerformanceConfigurationINTEL configuration)
```

AST · строки 11782–11785

```
11783 Инициализирует — : m_device( device ), m_performanceConfigurationINTEL( configuration ), m_dispatcher( device.getDispatcher() )
11784 Пустое тело функции.
```

<a id="sym-1953318"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11787 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(std::nullptr_t)
```

AST · строки 11787–11787

```
11787 Пустое тело функции.
```

<a id="sym-1953319"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::~PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11789 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::~PerformanceConfigurationINTEL()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11789–11792

```
11791 Вызывает clear()
```

<a id="sym-1953320"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11794 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL()
```

Явное объявление · строки 11794–11794

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953321"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11795 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(PerformanceConfigurationINTEL const &)
```

Явное объявление · строки 11795–11795

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953322"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11797 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::PerformanceConfigurationINTEL(PerformanceConfigurationINTEL && rhs)
```

AST · строки 11797–11802

```
11798 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_performanceConfigurationINTEL( exchange( rhs.m_performanceConfigurationINTEL, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11801 Пустое тело функции.
```

<a id="sym-1953323"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11804 · prototype

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator =(PerformanceConfigurationINTEL const &)
```

Явное объявление · строки 11804–11804

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953324"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11806 · function

```
PerformanceConfigurationINTEL & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator =(PerformanceConfigurationINTEL && rhs)
```

Границы Ctags · строки 11806–11815

```
11808 Если ( this != &rhs )
11810   Вызывает std::swap( m_device, rhs.m_device )
11811   Вызывает std::swap( m_performanceConfigurationINTEL, rhs.m_performanceConfigurationINTEL )
11812   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11814 Возвращает *this
```

<a id="sym-1953325"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11817 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator *() const
```

Границы Ctags · строки 11817–11820

```
11819 Возвращает m_performanceConfigurationINTEL
```

<a id="sym-1953326"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11822 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator *() const
```

Возвращает результат std::move с аргументами  m_performanceConfigurationINTEL . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11822–11825

```
11824 Возвращает std::move( m_performanceConfigurationINTEL )
```

<a id="sym-1953327"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11827 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::operator VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL() const
```

Границы Ctags · строки 11827–11830

```
11829 Возвращает m_performanceConfigurationINTEL
```

<a id="sym-1953328"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11832 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::clear()
```

Границы Ctags · строки 11832–11842

```
11834 Если ( m_performanceConfigurationINTEL )
11836   Вызывает getDispatcher()->vkReleasePerformanceConfigurationINTEL( static_cast<VkDevice>( m_device ), static_cast<VkPerformanceConfigurationINTEL>( m_performanceConfigurationINTEL ) )
11839 Записывает в m_device значение nullptr
11840 Записывает в m_performanceConfigurationINTEL значение nullptr
11841 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953329"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11844 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::release()
```

AST · строки 11844–11849

```
11846 Записывает в m_device значение nullptr
11847 Записывает в m_dispatcher значение nullptr
11848 Возвращает exchange( m_performanceConfigurationINTEL, nullptr )
```

<a id="sym-1953330"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11851 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::getDevice() const
```

AST · строки 11851–11854

```
11853 Возвращает m_device
```

<a id="sym-1953331"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11856 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::getDispatcher() const
```

AST · строки 11856–11860

```
11858 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11859 Возвращает m_dispatcher
```

<a id="sym-1953332"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11862 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PerformanceConfigurationINTEL::swap(PerformanceConfigurationINTEL & rhs)
```

AST · строки 11862–11867

```
11864 Вызывает std::swap( m_device, rhs.m_device )
11865 Вызывает std::swap( m_performanceConfigurationINTEL, rhs.m_performanceConfigurationINTEL )
11866 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953333"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11893 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache(Device const & device,PipelineCacheCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11893–11896

```
11895 Записывает в *this значение device.createPipelineCache( createInfo, allocator )
```

<a id="sym-1953334"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11899 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache(Device const & device,VkPipelineCache pipelineCache,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 11899–11905

```
11900 Инициализирует — : m_device( device ) , m_pipelineCache( pipelineCache ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
11904 Пустое тело функции.
```

<a id="sym-1953335"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11907 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache(std::nullptr_t)
```

AST · строки 11907–11907

```
11907 Пустое тело функции.
```

<a id="sym-1953336"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::~PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11909 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::~PipelineCache()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11909–11912

```
11911 Вызывает clear()
```

<a id="sym-1953337"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11914 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache()
```

Явное объявление · строки 11914–11914

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953338"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11915 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache(PipelineCache const &)
```

Явное объявление · строки 11915–11915

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953339"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11917 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::PipelineCache(PipelineCache && rhs)
```

AST · строки 11917–11923

```
11918 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_pipelineCache( exchange( rhs.m_pipelineCache, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
11922 Пустое тело функции.
```

<a id="sym-1953340"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11925 · prototype

```
PipelineCache & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator =(PipelineCache const &)
```

Явное объявление · строки 11925–11925

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953341"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11927 · function

```
PipelineCache & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator =(PipelineCache && rhs)
```

Границы Ctags · строки 11927–11937

```
11929 Если ( this != &rhs )
11931   Вызывает std::swap( m_device, rhs.m_device )
11932   Вызывает std::swap( m_pipelineCache, rhs.m_pipelineCache )
11933   Вызывает std::swap( m_allocator, rhs.m_allocator )
11934   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
11936 Возвращает *this
```

<a id="sym-1953342"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11939 · function

```
VULKAN_HPP_NAMESPACE::PipelineCache const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator *() const
```

Границы Ctags · строки 11939–11942

```
11941 Возвращает m_pipelineCache
```

<a id="sym-1953343"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11944 · function

```
VULKAN_HPP_NAMESPACE::PipelineCache const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator *() const
```

Возвращает результат std::move с аргументами  m_pipelineCache . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11944–11947

```
11946 Возвращает std::move( m_pipelineCache )
```

<a id="sym-1953344"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator VULKAN_HPP_NAMESPACE::PipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11949 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::operator VULKAN_HPP_NAMESPACE::PipelineCache() const
```

Границы Ctags · строки 11949–11952

```
11951 Возвращает m_pipelineCache
```

<a id="sym-1953345"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11954 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::clear()
```

Границы Ctags · строки 11954–11966

```
11956 Если ( m_pipelineCache )
11958   Вызывает getDispatcher()->vkDestroyPipelineCache( static_cast<VkDevice>( m_device ), static_cast<VkPipelineCache>( m_pipelineCache ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
11962 Записывает в m_device значение nullptr
11963 Записывает в m_pipelineCache значение nullptr
11964 Записывает в m_allocator значение nullptr
11965 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953346"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11968 · function

```
VULKAN_HPP_NAMESPACE::PipelineCache VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::release()
```

AST · строки 11968–11974

```
11970 Записывает в m_device значение nullptr
11971 Записывает в m_allocator значение nullptr
11972 Записывает в m_dispatcher значение nullptr
11973 Возвращает exchange( m_pipelineCache, nullptr )
```

<a id="sym-1953347"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11976 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getDevice() const
```

AST · строки 11976–11979

```
11978 Возвращает m_device
```

<a id="sym-1953348"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11981 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getDispatcher() const
```

AST · строки 11981–11985

```
11983 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
11984 Возвращает m_dispatcher
```

<a id="sym-1953349"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11987 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::swap(PipelineCache & rhs)
```

AST · строки 11987–11993

```
11989 Вызывает std::swap( m_device, rhs.m_device )
11990 Вызывает std::swap( m_pipelineCache, rhs.m_pipelineCache )
11991 Вызывает std::swap( m_allocator, rhs.m_allocator )
11992 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953350"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 11998 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getData() const
```

Комментарий исходника

```
wrapper function for command vkGetPipelineCacheData, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPipelineCacheData.html
```

<a id="sym-1953351"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::merge

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12001 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::merge(ArrayProxy<const VULKAN_HPP_NAMESPACE::PipelineCache> const & srcCaches) const
```

Комментарий исходника

```
wrapper function for command vkMergePipelineCaches, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkMergePipelineCaches.html
```

<a id="sym-1953352"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12028 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,Optional<const PipelineCache> const & pipelineCache,ComputePipelineCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12028–12034

```
12033 Записывает в *this значение device.createComputePipeline( pipelineCache, createInfo, allocator )
```

<a id="sym-1953353"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12038 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,DataGraphPipelineCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12038–12045

```
12044 Записывает в *this значение device.createDataGraphPipelineARM( deferredOperation, pipelineCache, createInfo, allocator )
```

<a id="sym-1953354"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12050 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,Optional<const PipelineCache> const & pipelineCache,ExecutionGraphPipelineCreateInfoAMDX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12050–12056

```
12055 Записывает в *this значение device.createExecutionGraphPipelineAMDX( pipelineCache, createInfo, allocator )
```

<a id="sym-1953355"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12061 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,Optional<const PipelineCache> const & pipelineCache,GraphicsPipelineCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12061–12067

```
12066 Записывает в *this значение device.createGraphicsPipeline( pipelineCache, createInfo, allocator )
```

<a id="sym-1953356"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12071 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,RayTracingPipelineCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12071–12078

```
12077 Записывает в *this значение device.createRayTracingPipelineKHR( deferredOperation, pipelineCache, createInfo, allocator )
```

<a id="sym-1953357"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12082 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,Optional<const PipelineCache> const & pipelineCache,RayTracingPipelineCreateInfoNV const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12082–12088

```
12087 Записывает в *this значение device.createRayTracingPipelineNV( pipelineCache, createInfo, allocator )
```

<a id="sym-1953358"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12091 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Device const & device,VkPipeline pipeline,Optional<const AllocationCallbacks> allocator=nullptr,Result successCode=Result::eSuccess)
```

AST · строки 12091–12098

```
12092 Инициализирует — : m_device( device ) , m_pipeline( pipeline ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_constructorSuccessCode( successCode ) , m_dispatcher( device.getDispatcher() )
12097 Пустое тело функции.
```

<a id="sym-1953359"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12100 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(std::nullptr_t)
```

AST · строки 12100–12100

```
12100 Пустое тело функции.
```

<a id="sym-1953360"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::~Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12102 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::~Pipeline()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12102–12105

```
12104 Вызывает clear()
```

<a id="sym-1953361"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12107 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline()
```

Явное объявление · строки 12107–12107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953362"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12108 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Pipeline const &)
```

Явное объявление · строки 12108–12108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953363"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12110 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::Pipeline(Pipeline && rhs)
```

AST · строки 12110–12117

```
12111 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_pipeline( exchange( rhs.m_pipeline, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_constructorSuccessCode( exchange( rhs.m_constructorSuccessCode, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
12116 Пустое тело функции.
```

<a id="sym-1953364"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12119 · prototype

```
Pipeline & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator =(Pipeline const &)
```

Явное объявление · строки 12119–12119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953365"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12121 · function

```
Pipeline & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator =(Pipeline && rhs)
```

Границы Ctags · строки 12121–12132

```
12123 Если ( this != &rhs )
12125   Вызывает std::swap( m_device, rhs.m_device )
12126   Вызывает std::swap( m_pipeline, rhs.m_pipeline )
12127   Вызывает std::swap( m_allocator, rhs.m_allocator )
12128   Вызывает std::swap( m_constructorSuccessCode, rhs.m_constructorSuccessCode )
12129   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
12131 Возвращает *this
```

<a id="sym-1953366"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12134 · function

```
VULKAN_HPP_NAMESPACE::Pipeline const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator *() const
```

Границы Ctags · строки 12134–12137

```
12136 Возвращает m_pipeline
```

<a id="sym-1953367"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12139 · function

```
VULKAN_HPP_NAMESPACE::Pipeline const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator *() const
```

Возвращает результат std::move с аргументами  m_pipeline . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12139–12142

```
12141 Возвращает std::move( m_pipeline )
```

<a id="sym-1953368"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator VULKAN_HPP_NAMESPACE::Pipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12144 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::operator VULKAN_HPP_NAMESPACE::Pipeline() const
```

Границы Ctags · строки 12144–12147

```
12146 Возвращает m_pipeline
```

<a id="sym-1953369"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12149 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::clear()
```

Границы Ctags · строки 12149–12161

```
12151 Если ( m_pipeline )
12153   Вызывает getDispatcher()->vkDestroyPipeline( static_cast<VkDevice>( m_device ), static_cast<VkPipeline>( m_pipeline ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
12156 Записывает в m_device значение nullptr
12157 Записывает в m_pipeline значение nullptr
12158 Записывает в m_allocator значение nullptr
12159 Записывает в m_constructorSuccessCode значение Result::eErrorUnknown
12160 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953370"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12163 · function

```
VULKAN_HPP_NAMESPACE::Pipeline VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::release()
```

AST · строки 12163–12170

```
12165 Записывает в m_device значение nullptr
12166 Записывает в m_allocator значение nullptr
12167 Записывает в m_constructorSuccessCode значение Result::eErrorUnknown
12168 Записывает в m_dispatcher значение nullptr
12169 Возвращает exchange( m_pipeline, nullptr )
```

<a id="sym-1953371"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getConstructorSuccessCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12172 · function

```
Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getConstructorSuccessCode() const
```

AST · строки 12172–12175

```
12174 Возвращает m_constructorSuccessCode
```

<a id="sym-1953372"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12177 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getDevice() const
```

AST · строки 12177–12180

```
12179 Возвращает m_device
```

<a id="sym-1953373"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12182 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getDispatcher() const
```

AST · строки 12182–12186

```
12184 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
12185 Возвращает m_dispatcher
```

<a id="sym-1953374"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12188 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::swap(Pipeline & rhs)
```

AST · строки 12188–12195

```
12190 Вызывает std::swap( m_device, rhs.m_device )
12191 Вызывает std::swap( m_pipeline, rhs.m_pipeline )
12192 Вызывает std::swap( m_allocator, rhs.m_allocator )
12193 Вызывает std::swap( m_constructorSuccessCode, rhs.m_constructorSuccessCode )
12194 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953375"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getShaderInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12200 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getShaderInfoAMD(ShaderStageFlagBits shaderStage,ShaderInfoTypeAMD infoType) const
```

Комментарий исходника

```
wrapper function for command vkGetShaderInfoAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetShaderInfoAMD.html
```

<a id="sym-1953376"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphScratchSizeAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12208 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<ExecutionGraphPipelineScratchSizeAMDX>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphScratchSizeAMDX() const
```

Комментарий исходника

```
wrapper function for command vkGetExecutionGraphPipelineScratchSizeAMDX, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetExecutionGraphPipelineScratchSizeAMDX.html
```

<a id="sym-1953377"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphNodeIndexAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12213 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<uint32_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getExecutionGraphNodeIndexAMDX(const PipelineShaderStageNodeCreateInfoAMDX & nodeInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953378"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12222 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesKHR(uint32_t firstGroup,uint32_t groupCount,size_t dataSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953379"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12227 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleKHR(uint32_t firstGroup,uint32_t groupCount) const
```

Комментарий исходника

```
wrapper function for command vkGetRayTracingShaderGroupHandlesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRayTracingShaderGroupHandlesKHR.html
```

<a id="sym-1953380"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandlesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12233 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandlesKHR(uint32_t firstGroup,uint32_t groupCount,size_t dataSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953381"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12238 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingCaptureReplayShaderGroupHandleKHR(uint32_t firstGroup,uint32_t groupCount) const
```

Комментарий исходника

```
wrapper function for command vkGetRayTracingCaptureReplayShaderGroupHandlesKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRayTracingCaptureReplayShaderGroupHandlesKHR.html
```

<a id="sym-1953382"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12243 · prototype

```
VULKAN_HPP_NODISCARD DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupStackSizeKHR(uint32_t group,ShaderGroupShaderKHR groupShader) const
```

Комментарий исходника

```
wrapper function for command vkGetRayTracingShaderGroupStackSizeKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRayTracingShaderGroupStackSizeKHR.html
```

<a id="sym-1953383"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12251 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<DataType>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandlesNV(uint32_t firstGroup,uint32_t groupCount,size_t dataSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953384"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12256 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<DataType>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::getRayTracingShaderGroupHandleNV(uint32_t firstGroup,uint32_t groupCount) const
```

Комментарий исходника

```
wrapper function for command vkGetRayTracingShaderGroupHandlesNV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRayTracingShaderGroupHandlesNV.html
```

<a id="sym-1953385"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::compileDeferredNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12259 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipeline::compileDeferredNV(uint32_t shader) const
```

Комментарий исходника

```
wrapper function for command vkCompileDeferredNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkCompileDeferredNV.html
```

<a id="sym-1953386"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12279 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Device const & device,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<ComputePipelineCreateInfo> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12279–12285

```
12284 Записывает в *this значение device.createComputePipelines( pipelineCache, createInfos, allocator )
```

<a id="sym-1953387"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12289 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Device const & device,Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<DataGraphPipelineCreateInfoARM> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12289–12296

```
12295 Записывает в *this значение device.createDataGraphPipelinesARM( deferredOperation, pipelineCache, createInfos, allocator )
```

<a id="sym-1953388"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12301 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Device const & device,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<ExecutionGraphPipelineCreateInfoAMDX> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12301–12307

```
12306 Записывает в *this значение device.createExecutionGraphPipelinesAMDX( pipelineCache, createInfos, allocator )
```

<a id="sym-1953389"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12312 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Device const & device,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<GraphicsPipelineCreateInfo> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12312–12318

```
12317 Записывает в *this значение device.createGraphicsPipelines( pipelineCache, createInfos, allocator )
```

<a id="sym-1953390"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12322 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Device const & device,Optional<const DeferredOperationKHR> const & deferredOperation,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<RayTracingPipelineCreateInfoKHR> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12322–12329

```
12328 Записывает в *this значение device.createRayTracingPipelinesKHR( deferredOperation, pipelineCache, createInfos, allocator )
```

<a id="sym-1953391"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12333 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Device const & device,Optional<const PipelineCache> const & pipelineCache,ArrayProxy<RayTracingPipelineCreateInfoNV> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12333–12339

```
12338 Записывает в *this значение device.createRayTracingPipelinesNV( pipelineCache, createInfos, allocator )
```

<a id="sym-1953392"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12342 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(std::nullptr_t)
```

AST · строки 12342–12342

```
12342 Пустое тело функции.
```

<a id="sym-1953393"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12344 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines()
```

Явное объявление · строки 12344–12344

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953394"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12345 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Pipelines const &)
```

Явное объявление · строки 12345–12345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953395"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12346 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(Pipelines && rhs)
```

Явное объявление · строки 12346–12346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1953396"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12347 · prototype

```
Pipelines & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::operator =(Pipelines const &)
```

Явное объявление · строки 12347–12347

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953397"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12348 · prototype

```
Pipelines & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::operator =(Pipelines && rhs)
```

Явное объявление · строки 12348–12348

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1953398"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12350 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Pipelines::Pipelines(std::vector<Pipeline> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 12350–12353

```
12352 Вызывает std::swap( *this, rhs )
```

<a id="sym-1953399"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12367 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR(Device const & device,VkPipelineBinaryKHR pipelineBinary,Optional<const AllocationCallbacks> allocator=nullptr,Result successCode=Result::eSuccess)
```

AST · строки 12367–12377

```
12371 Инициализирует — : m_device( device ) , m_pipelineBinaryKHR( pipelineBinary ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_constructorSuccessCode( successCode ) , m_dispatcher( device.getDispatcher() )
12376 Пустое тело функции.
```

<a id="sym-1953400"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12379 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR(std::nullptr_t)
```

AST · строки 12379–12379

```
12379 Пустое тело функции.
```

<a id="sym-1953401"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::~PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12381 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::~PipelineBinaryKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12381–12384

```
12383 Вызывает clear()
```

<a id="sym-1953402"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12386 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR()
```

Явное объявление · строки 12386–12386

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953403"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12387 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR(PipelineBinaryKHR const &)
```

Явное объявление · строки 12387–12387

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953404"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12389 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::PipelineBinaryKHR(PipelineBinaryKHR && rhs)
```

AST · строки 12389–12396

```
12390 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_pipelineBinaryKHR( exchange( rhs.m_pipelineBinaryKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_constructorSuccessCode( exchange( rhs.m_constructorSuccessCode, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
12395 Пустое тело функции.
```

<a id="sym-1953405"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12398 · prototype

```
PipelineBinaryKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator =(PipelineBinaryKHR const &)
```

Явное объявление · строки 12398–12398

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953406"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12400 · function

```
PipelineBinaryKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator =(PipelineBinaryKHR && rhs)
```

Границы Ctags · строки 12400–12411

```
12402 Если ( this != &rhs )
12404   Вызывает std::swap( m_device, rhs.m_device )
12405   Вызывает std::swap( m_pipelineBinaryKHR, rhs.m_pipelineBinaryKHR )
12406   Вызывает std::swap( m_allocator, rhs.m_allocator )
12407   Вызывает std::swap( m_constructorSuccessCode, rhs.m_constructorSuccessCode )
12408   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
12410 Возвращает *this
```

<a id="sym-1953407"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12413 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator *() const
```

Границы Ctags · строки 12413–12416

```
12415 Возвращает m_pipelineBinaryKHR
```

<a id="sym-1953408"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12418 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_pipelineBinaryKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12418–12421

```
12420 Возвращает std::move( m_pipelineBinaryKHR )
```

<a id="sym-1953409"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator VULKAN_HPP_NAMESPACE::PipelineBinaryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12423 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::operator VULKAN_HPP_NAMESPACE::PipelineBinaryKHR() const
```

Границы Ctags · строки 12423–12426

```
12425 Возвращает m_pipelineBinaryKHR
```

<a id="sym-1953410"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12428 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::clear()
```

Границы Ctags · строки 12428–12441

```
12430 Если ( m_pipelineBinaryKHR )
12432   Вызывает getDispatcher()->vkDestroyPipelineBinaryKHR( static_cast<VkDevice>( m_device ), static_cast<VkPipelineBinaryKHR>( m_pipelineBinaryKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
12436 Записывает в m_device значение nullptr
12437 Записывает в m_pipelineBinaryKHR значение nullptr
12438 Записывает в m_allocator значение nullptr
12439 Записывает в m_constructorSuccessCode значение Result::eErrorUnknown
12440 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953411"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12443 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::release()
```

AST · строки 12443–12450

```
12445 Записывает в m_device значение nullptr
12446 Записывает в m_allocator значение nullptr
12447 Записывает в m_constructorSuccessCode значение Result::eErrorUnknown
12448 Записывает в m_dispatcher значение nullptr
12449 Возвращает exchange( m_pipelineBinaryKHR, nullptr )
```

<a id="sym-1953412"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::getConstructorSuccessCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12452 · function

```
Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::getConstructorSuccessCode() const
```

AST · строки 12452–12455

```
12454 Возвращает m_constructorSuccessCode
```

<a id="sym-1953413"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12457 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::getDevice() const
```

AST · строки 12457–12460

```
12459 Возвращает m_device
```

<a id="sym-1953414"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12462 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::getDispatcher() const
```

AST · строки 12462–12466

```
12464 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
12465 Возвращает m_dispatcher
```

<a id="sym-1953415"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12468 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHR::swap(PipelineBinaryKHR & rhs)
```

AST · строки 12468–12475

```
12470 Вызывает std::swap( m_device, rhs.m_device )
12471 Вызывает std::swap( m_pipelineBinaryKHR, rhs.m_pipelineBinaryKHR )
12472 Вызывает std::swap( m_allocator, rhs.m_allocator )
12473 Вызывает std::swap( m_constructorSuccessCode, rhs.m_constructorSuccessCode )
12474 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953416"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12495 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs(Device const & device,PipelineBinaryCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12495–12498

```
12497 Записывает в *this значение device.createPipelineBinariesKHR( createInfo, allocator )
```

<a id="sym-1953417"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12501 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs(std::nullptr_t)
```

AST · строки 12501–12501

```
12501 Пустое тело функции.
```

<a id="sym-1953418"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12503 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs()
```

Явное объявление · строки 12503–12503

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953419"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12504 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs(PipelineBinaryKHRs const &)
```

Явное объявление · строки 12504–12504

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953420"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12505 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs(PipelineBinaryKHRs && rhs)
```

Явное объявление · строки 12505–12505

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1953421"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12506 · prototype

```
PipelineBinaryKHRs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::operator =(PipelineBinaryKHRs const &)
```

Явное объявление · строки 12506–12506

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953422"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12507 · prototype

```
PipelineBinaryKHRs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::operator =(PipelineBinaryKHRs && rhs)
```

Явное объявление · строки 12507–12507

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1953423"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12509 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineBinaryKHRs::PipelineBinaryKHRs(std::vector<PipelineBinaryKHR> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 12509–12512

```
12511 Вызывает std::swap( *this, rhs )
```

<a id="sym-1953424"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12527 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout(Device const & device,PipelineLayoutCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12527–12530

```
12529 Записывает в *this значение device.createPipelineLayout( createInfo, allocator )
```

<a id="sym-1953425"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12533 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout(Device const & device,VkPipelineLayout pipelineLayout,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12533–12539

```
12534 Инициализирует — : m_device( device ) , m_pipelineLayout( pipelineLayout ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
12538 Пустое тело функции.
```

<a id="sym-1953426"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12541 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout(std::nullptr_t)
```

AST · строки 12541–12541

```
12541 Пустое тело функции.
```

<a id="sym-1953427"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::~PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12543 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::~PipelineLayout()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12543–12546

```
12545 Вызывает clear()
```

<a id="sym-1953428"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12548 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout()
```

Явное объявление · строки 12548–12548

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953429"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12549 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout(PipelineLayout const &)
```

Явное объявление · строки 12549–12549

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953430"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12551 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::PipelineLayout(PipelineLayout && rhs)
```

AST · строки 12551–12557

```
12552 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_pipelineLayout( exchange( rhs.m_pipelineLayout, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
12556 Пустое тело функции.
```

<a id="sym-1953431"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12559 · prototype

```
PipelineLayout & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator =(PipelineLayout const &)
```

Явное объявление · строки 12559–12559

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953432"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12561 · function

```
PipelineLayout & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator =(PipelineLayout && rhs)
```

Границы Ctags · строки 12561–12571

```
12563 Если ( this != &rhs )
12565   Вызывает std::swap( m_device, rhs.m_device )
12566   Вызывает std::swap( m_pipelineLayout, rhs.m_pipelineLayout )
12567   Вызывает std::swap( m_allocator, rhs.m_allocator )
12568   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
12570 Возвращает *this
```

<a id="sym-1953433"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12573 · function

```
VULKAN_HPP_NAMESPACE::PipelineLayout const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator *() const
```

Границы Ctags · строки 12573–12576

```
12575 Возвращает m_pipelineLayout
```

<a id="sym-1953434"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12578 · function

```
VULKAN_HPP_NAMESPACE::PipelineLayout const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator *() const
```

Возвращает результат std::move с аргументами  m_pipelineLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12578–12581

```
12580 Возвращает std::move( m_pipelineLayout )
```

<a id="sym-1953435"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator VULKAN_HPP_NAMESPACE::PipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12583 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::operator VULKAN_HPP_NAMESPACE::PipelineLayout() const
```

Границы Ctags · строки 12583–12586

```
12585 Возвращает m_pipelineLayout
```

<a id="sym-1953436"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12588 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::clear()
```

Границы Ctags · строки 12588–12600

```
12590 Если ( m_pipelineLayout )
12592   Вызывает getDispatcher()->vkDestroyPipelineLayout( static_cast<VkDevice>( m_device ), static_cast<VkPipelineLayout>( m_pipelineLayout ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
12596 Записывает в m_device значение nullptr
12597 Записывает в m_pipelineLayout значение nullptr
12598 Записывает в m_allocator значение nullptr
12599 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953437"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12602 · function

```
VULKAN_HPP_NAMESPACE::PipelineLayout VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::release()
```

AST · строки 12602–12608

```
12604 Записывает в m_device значение nullptr
12605 Записывает в m_allocator значение nullptr
12606 Записывает в m_dispatcher значение nullptr
12607 Возвращает exchange( m_pipelineLayout, nullptr )
```

<a id="sym-1953438"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12610 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::getDevice() const
```

AST · строки 12610–12613

```
12612 Возвращает m_device
```

<a id="sym-1953439"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12615 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::getDispatcher() const
```

AST · строки 12615–12619

```
12617 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
12618 Возвращает m_dispatcher
```

<a id="sym-1953440"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12621 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineLayout::swap(PipelineLayout & rhs)
```

AST · строки 12621–12627

```
12623 Вызывает std::swap( m_device, rhs.m_device )
12624 Вызывает std::swap( m_pipelineLayout, rhs.m_pipelineLayout )
12625 Вызывает std::swap( m_allocator, rhs.m_allocator )
12626 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953441"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12654 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot(Device const & device,PrivateDataSlotCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12654–12657

```
12656 Записывает в *this значение device.createPrivateDataSlot( createInfo, allocator )
```

<a id="sym-1953442"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12660 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot(Device const & device,VkPrivateDataSlot privateDataSlot,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12660–12666

```
12661 Инициализирует — : m_device( device ) , m_privateDataSlot( privateDataSlot ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
12665 Пустое тело функции.
```

<a id="sym-1953443"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12668 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot(std::nullptr_t)
```

AST · строки 12668–12668

```
12668 Пустое тело функции.
```

<a id="sym-1953444"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::~PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12670 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::~PrivateDataSlot()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12670–12673

```
12672 Вызывает clear()
```

<a id="sym-1953445"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12675 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot()
```

Явное объявление · строки 12675–12675

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953446"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12676 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot(PrivateDataSlot const &)
```

Явное объявление · строки 12676–12676

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953447"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12678 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::PrivateDataSlot(PrivateDataSlot && rhs)
```

AST · строки 12678–12684

```
12679 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_privateDataSlot( exchange( rhs.m_privateDataSlot, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
12683 Пустое тело функции.
```

<a id="sym-1953448"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12686 · prototype

```
PrivateDataSlot & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator =(PrivateDataSlot const &)
```

Явное объявление · строки 12686–12686

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953449"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12688 · function

```
PrivateDataSlot & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator =(PrivateDataSlot && rhs)
```

Границы Ctags · строки 12688–12698

```
12690 Если ( this != &rhs )
12692   Вызывает std::swap( m_device, rhs.m_device )
12693   Вызывает std::swap( m_privateDataSlot, rhs.m_privateDataSlot )
12694   Вызывает std::swap( m_allocator, rhs.m_allocator )
12695   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
12697 Возвращает *this
```

<a id="sym-1953450"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12700 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlot const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator *() const
```

Границы Ctags · строки 12700–12703

```
12702 Возвращает m_privateDataSlot
```

<a id="sym-1953451"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12705 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlot const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator *() const
```

Возвращает результат std::move с аргументами  m_privateDataSlot . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12705–12708

```
12707 Возвращает std::move( m_privateDataSlot )
```

<a id="sym-1953452"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator VULKAN_HPP_NAMESPACE::PrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12710 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::operator VULKAN_HPP_NAMESPACE::PrivateDataSlot() const
```

Границы Ctags · строки 12710–12713

```
12712 Возвращает m_privateDataSlot
```

<a id="sym-1953453"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12715 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::clear()
```

Границы Ctags · строки 12715–12727

```
12717 Если ( m_privateDataSlot )
12719   Вызывает getDispatcher()->vkDestroyPrivateDataSlot( static_cast<VkDevice>( m_device ), static_cast<VkPrivateDataSlot>( m_privateDataSlot ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
12723 Записывает в m_device значение nullptr
12724 Записывает в m_privateDataSlot значение nullptr
12725 Записывает в m_allocator значение nullptr
12726 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953454"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12729 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlot VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::release()
```

AST · строки 12729–12735

```
12731 Записывает в m_device значение nullptr
12732 Записывает в m_allocator значение nullptr
12733 Записывает в m_dispatcher значение nullptr
12734 Возвращает exchange( m_privateDataSlot, nullptr )
```

<a id="sym-1953455"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12737 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::getDevice() const
```

AST · строки 12737–12740

```
12739 Возвращает m_device
```

<a id="sym-1953456"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12742 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::getDispatcher() const
```

AST · строки 12742–12746

```
12744 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
12745 Возвращает m_dispatcher
```

<a id="sym-1953457"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12748 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PrivateDataSlot::swap(PrivateDataSlot & rhs)
```

AST · строки 12748–12754

```
12750 Вызывает std::swap( m_device, rhs.m_device )
12751 Вызывает std::swap( m_privateDataSlot, rhs.m_privateDataSlot )
12752 Вызывает std::swap( m_allocator, rhs.m_allocator )
12753 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953458"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12781 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool(Device const & device,QueryPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12781–12784

```
12783 Записывает в *this значение device.createQueryPool( createInfo, allocator )
```

<a id="sym-1953459"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12787 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool(Device const & device,VkQueryPool queryPool,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 12787–12793

```
12788 Инициализирует — : m_device( device ) , m_queryPool( queryPool ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
12792 Пустое тело функции.
```

<a id="sym-1953460"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12795 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool(std::nullptr_t)
```

AST · строки 12795–12795

```
12795 Пустое тело функции.
```

<a id="sym-1953461"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::~QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12797 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::~QueryPool()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12797–12800

```
12799 Вызывает clear()
```

<a id="sym-1953462"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12802 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool()
```

Явное объявление · строки 12802–12802

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953463"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12803 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool(QueryPool const &)
```

Явное объявление · строки 12803–12803

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953464"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12805 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::QueryPool(QueryPool && rhs)
```

AST · строки 12805–12811

```
12806 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_queryPool( exchange( rhs.m_queryPool, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
12810 Пустое тело функции.
```

<a id="sym-1953465"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12813 · prototype

```
QueryPool & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator =(QueryPool const &)
```

Явное объявление · строки 12813–12813

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953466"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12815 · function

```
QueryPool & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator =(QueryPool && rhs)
```

Границы Ctags · строки 12815–12825

```
12817 Если ( this != &rhs )
12819   Вызывает std::swap( m_device, rhs.m_device )
12820   Вызывает std::swap( m_queryPool, rhs.m_queryPool )
12821   Вызывает std::swap( m_allocator, rhs.m_allocator )
12822   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
12824 Возвращает *this
```

<a id="sym-1953467"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12827 · function

```
VULKAN_HPP_NAMESPACE::QueryPool const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator *() const
```

Границы Ctags · строки 12827–12830

```
12829 Возвращает m_queryPool
```

<a id="sym-1953468"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12832 · function

```
VULKAN_HPP_NAMESPACE::QueryPool const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator *() const
```

Возвращает результат std::move с аргументами  m_queryPool . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12832–12835

```
12834 Возвращает std::move( m_queryPool )
```

<a id="sym-1953469"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator VULKAN_HPP_NAMESPACE::QueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12837 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::operator VULKAN_HPP_NAMESPACE::QueryPool() const
```

Границы Ctags · строки 12837–12840

```
12839 Возвращает m_queryPool
```

<a id="sym-1953470"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12842 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::clear()
```

Границы Ctags · строки 12842–12853

```
12844 Если ( m_queryPool )
12846   Вызывает getDispatcher()->vkDestroyQueryPool( static_cast<VkDevice>( m_device ), static_cast<VkQueryPool>( m_queryPool ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
12849 Записывает в m_device значение nullptr
12850 Записывает в m_queryPool значение nullptr
12851 Записывает в m_allocator значение nullptr
12852 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953471"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12855 · function

```
VULKAN_HPP_NAMESPACE::QueryPool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::release()
```

AST · строки 12855–12861

```
12857 Записывает в m_device значение nullptr
12858 Записывает в m_allocator значение nullptr
12859 Записывает в m_dispatcher значение nullptr
12860 Возвращает exchange( m_queryPool, nullptr )
```

<a id="sym-1953472"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12863 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getDevice() const
```

AST · строки 12863–12866

```
12865 Возвращает m_device
```

<a id="sym-1953473"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12868 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getDispatcher() const
```

AST · строки 12868–12872

```
12870 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
12871 Возвращает m_dispatcher
```

<a id="sym-1953474"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12874 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::swap(QueryPool & rhs)
```

AST · строки 12874–12880

```
12876 Вызывает std::swap( m_device, rhs.m_device )
12877 Вызывает std::swap( m_queryPool, rhs.m_queryPool )
12878 Вызывает std::swap( m_allocator, rhs.m_allocator )
12879 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953475"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12897 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::reset(uint32_t firstQuery,uint32_t queryCount) const
```

Комментарий исходника

```
wrapper function for command vkResetQueryPool, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkResetQueryPool.html
```

<a id="sym-1953476"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::resetEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12902 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::resetEXT(uint32_t firstQuery,uint32_t queryCount) const
```

Комментарий исходника

```
wrapper function for command vkResetQueryPoolEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkResetQueryPoolEXT.html
```

<a id="sym-1953477"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12929 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue(Device const & device,uint32_t queueFamilyIndex,uint32_t queueIndex)
```

AST · строки 12929–12932

```
12931 Записывает в *this значение device.getQueue( queueFamilyIndex, queueIndex )
```

<a id="sym-1953478"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12936 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue(Device const & device,DeviceQueueInfo2 const & queueInfo)
```

AST · строки 12936–12939

```
12938 Записывает в *this значение device.getQueue2( queueInfo )
```

<a id="sym-1953479"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12942 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue(Device const & device,VkQueue queue)
```

AST · строки 12942–12942

```
12942 Инициализирует — : m_queue( queue ), m_dispatcher( device.getDispatcher() )
12942 Пустое тело функции.
```

<a id="sym-1953480"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12944 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue(std::nullptr_t)
```

AST · строки 12944–12944

```
12944 Пустое тело функции.
```

<a id="sym-1953481"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::~Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12946 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::~Queue()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12946–12949

```
12948 Вызывает clear()
```

<a id="sym-1953482"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12951 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue()
```

Явное объявление · строки 12951–12951

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953483"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12953 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue(Queue const & rhs)
```

AST · строки 12953–12953

```
12953 Инициализирует — : m_queue( rhs.m_queue ), m_dispatcher( rhs.m_dispatcher )
12953 Пустое тело функции.
```

<a id="sym-1953484"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12955 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::Queue(Queue && rhs)
```

AST · строки 12955–12959

```
12956 Инициализирует — : m_queue( exchange( rhs.m_queue, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
12958 Пустое тело функции.
```

<a id="sym-1953485"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12961 · function

```
Queue & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator =(Queue const & rhs)
```

Границы Ctags · строки 12961–12966

```
12963 Записывает в m_queue значение rhs.m_queue
12964 Записывает в m_dispatcher значение rhs.m_dispatcher
12965 Возвращает *this
```

<a id="sym-1953486"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12968 · function

```
Queue & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator =(Queue && rhs)
```

Границы Ctags · строки 12968–12976

```
12970 Если ( this != &rhs )
12972   Вызывает std::swap( m_queue, rhs.m_queue )
12973   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
12975 Возвращает *this
```

<a id="sym-1953487"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12978 · function

```
VULKAN_HPP_NAMESPACE::Queue const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator *() const
```

Границы Ctags · строки 12978–12981

```
12980 Возвращает m_queue
```

<a id="sym-1953488"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12983 · function

```
VULKAN_HPP_NAMESPACE::Queue const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator *() const
```

Возвращает результат std::move с аргументами  m_queue . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12983–12986

```
12985 Возвращает std::move( m_queue )
```

<a id="sym-1953489"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator VULKAN_HPP_NAMESPACE::Queue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12988 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::operator VULKAN_HPP_NAMESPACE::Queue() const
```

Границы Ctags · строки 12988–12991

```
12990 Возвращает m_queue
```

<a id="sym-1953490"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12993 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::clear()
```

Границы Ctags · строки 12993–12997

```
12995 Записывает в m_queue значение nullptr
12996 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953491"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 12999 · function

```
VULKAN_HPP_NAMESPACE::Queue VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::release()
```

AST · строки 12999–13003

```
13001 Записывает в m_dispatcher значение nullptr
13002 Возвращает exchange( m_queue, nullptr )
```

<a id="sym-1953492"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13005 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getDispatcher() const
```

AST · строки 13005–13009

```
13007 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13008 Возвращает m_dispatcher
```

<a id="sym-1953493"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13011 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::swap(Queue & rhs)
```

AST · строки 13011–13015

```
13013 Вызывает std::swap( m_queue, rhs.m_queue )
13014 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953494"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::waitIdle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13024 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::waitIdle() const
```

Комментарий исходника

```
wrapper function for command vkQueueWaitIdle, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueueWaitIdle.html
```

<a id="sym-1953495"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::presentKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13039 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::presentKHR(const PresentInfoKHR & presentInfo) const
```

Комментарий исходника

```
wrapper function for command vkQueuePresentKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueuePresentKHR.html
```

<a id="sym-1953496"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::beginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13045 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::beginDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Комментарий исходника

```
wrapper function for command vkQueueBeginDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueueBeginDebugUtilsLabelEXT.html
```

<a id="sym-1953497"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::endDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13049 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::endDebugUtilsLabelEXT() const
```

Комментарий исходника

```
wrapper function for command vkQueueEndDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueueEndDebugUtilsLabelEXT.html
```

<a id="sym-1953498"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::insertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13053 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::insertDebugUtilsLabelEXT(const DebugUtilsLabelEXT & labelInfo) const
```

Комментарий исходника

```
wrapper function for command vkQueueInsertDebugUtilsLabelEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueueInsertDebugUtilsLabelEXT.html
```

<a id="sym-1953499"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13058 · prototype

```
VULKAN_HPP_NODISCARD std::vector<CheckpointDataNV> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointDataNV() const
```

Комментарий исходника

```
wrapper function for command vkGetQueueCheckpointDataNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetQueueCheckpointDataNV.html
```

<a id="sym-1953500"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointData2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13062 · prototype

```
VULKAN_HPP_NODISCARD std::vector<CheckpointData2NV> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::getCheckpointData2NV() const
```

Комментарий исходника

```
wrapper function for command vkGetQueueCheckpointData2NV, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetQueueCheckpointData2NV.html
```

<a id="sym-1953501"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::setPerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13068 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::setPerformanceConfigurationINTEL(VULKAN_HPP_NAMESPACE::PerformanceConfigurationINTEL configuration) const
```

Комментарий исходника

```
wrapper function for command vkQueueSetPerformanceConfigurationINTEL, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueueSetPerformanceConfigurationINTEL.html
```

<a id="sym-1953502"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::notifyOutOfBandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13079 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::notifyOutOfBandNV(const OutOfBandQueueTypeInfoNV & queueTypeInfo) const
```

Комментарий исходника

```
wrapper function for command vkQueueNotifyOutOfBandNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkQueueNotifyOutOfBandNV.html
```

<a id="sym-1953503"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13104 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass(Device const & device,RenderPassCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13104–13107

```
13106 Записывает в *this значение device.createRenderPass( createInfo, allocator )
```

<a id="sym-1953504"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13111 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass(Device const & device,RenderPassCreateInfo2 const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13111–13114

```
13113 Записывает в *this значение device.createRenderPass2( createInfo, allocator )
```

<a id="sym-1953505"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13117 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass(Device const & device,VkRenderPass renderPass,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13117–13123

```
13118 Инициализирует — : m_device( device ) , m_renderPass( renderPass ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
13122 Пустое тело функции.
```

<a id="sym-1953506"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13125 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass(std::nullptr_t)
```

AST · строки 13125–13125

```
13125 Пустое тело функции.
```

<a id="sym-1953507"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::~RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13127 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::~RenderPass()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13127–13130

```
13129 Вызывает clear()
```

<a id="sym-1953508"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13132 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass()
```

Явное объявление · строки 13132–13132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953509"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13133 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass(RenderPass const &)
```

Явное объявление · строки 13133–13133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953510"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13135 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::RenderPass(RenderPass && rhs)
```

AST · строки 13135–13141

```
13136 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_renderPass( exchange( rhs.m_renderPass, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
13140 Пустое тело функции.
```

<a id="sym-1953511"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13143 · prototype

```
RenderPass & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator =(RenderPass const &)
```

Явное объявление · строки 13143–13143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953512"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13145 · function

```
RenderPass & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator =(RenderPass && rhs)
```

Границы Ctags · строки 13145–13155

```
13147 Если ( this != &rhs )
13149   Вызывает std::swap( m_device, rhs.m_device )
13150   Вызывает std::swap( m_renderPass, rhs.m_renderPass )
13151   Вызывает std::swap( m_allocator, rhs.m_allocator )
13152   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
13154 Возвращает *this
```

<a id="sym-1953513"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13157 · function

```
VULKAN_HPP_NAMESPACE::RenderPass const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator *() const
```

Границы Ctags · строки 13157–13160

```
13159 Возвращает m_renderPass
```

<a id="sym-1953514"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13162 · function

```
VULKAN_HPP_NAMESPACE::RenderPass const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator *() const
```

Возвращает результат std::move с аргументами  m_renderPass . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13162–13165

```
13164 Возвращает std::move( m_renderPass )
```

<a id="sym-1953515"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator VULKAN_HPP_NAMESPACE::RenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13167 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::operator VULKAN_HPP_NAMESPACE::RenderPass() const
```

Границы Ctags · строки 13167–13170

```
13169 Возвращает m_renderPass
```

<a id="sym-1953516"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13172 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::clear()
```

Границы Ctags · строки 13172–13183

```
13174 Если ( m_renderPass )
13176   Вызывает getDispatcher()->vkDestroyRenderPass( static_cast<VkDevice>( m_device ), static_cast<VkRenderPass>( m_renderPass ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
13179 Записывает в m_device значение nullptr
13180 Записывает в m_renderPass значение nullptr
13181 Записывает в m_allocator значение nullptr
13182 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953517"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13185 · function

```
VULKAN_HPP_NAMESPACE::RenderPass VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::release()
```

AST · строки 13185–13191

```
13187 Записывает в m_device значение nullptr
13188 Записывает в m_allocator значение nullptr
13189 Записывает в m_dispatcher значение nullptr
13190 Возвращает exchange( m_renderPass, nullptr )
```

<a id="sym-1953518"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13193 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getDevice() const
```

AST · строки 13193–13196

```
13195 Возвращает m_device
```

<a id="sym-1953519"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13198 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getDispatcher() const
```

AST · строки 13198–13202

```
13200 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13201 Возвращает m_dispatcher
```

<a id="sym-1953520"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13204 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::swap(RenderPass & rhs)
```

AST · строки 13204–13210

```
13206 Вызывает std::swap( m_device, rhs.m_device )
13207 Вызывает std::swap( m_renderPass, rhs.m_renderPass )
13208 Вызывает std::swap( m_allocator, rhs.m_allocator )
13209 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953521"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getRenderAreaGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13215 · prototype

```
VULKAN_HPP_NODISCARD Extent2D VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getRenderAreaGranularity() const
```

Комментарий исходника

```
wrapper function for command vkGetRenderAreaGranularity, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRenderAreaGranularity.html
```

<a id="sym-1953522"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getSubpassShadingMaxWorkgroupSizeHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13221 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<Extent2D>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getSubpassShadingMaxWorkgroupSizeHUAWEI() const
```

Комментарий исходника

```
wrapper function for command vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI.html
```

<a id="sym-1953523"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13248 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler(Device const & device,SamplerCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13248–13251

```
13250 Записывает в *this значение device.createSampler( createInfo, allocator )
```

<a id="sym-1953524"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13254 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler(Device const & device,VkSampler sampler,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13254–13257

```
13255 Инициализирует — : m_device( device ), m_sampler( sampler ), m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ), m_dispatcher( device.getDispatcher() )
13256 Пустое тело функции.
```

<a id="sym-1953525"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13259 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler(std::nullptr_t)
```

AST · строки 13259–13259

```
13259 Пустое тело функции.
```

<a id="sym-1953526"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::~Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13261 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::~Sampler()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13261–13264

```
13263 Вызывает clear()
```

<a id="sym-1953527"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13266 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler()
```

Явное объявление · строки 13266–13266

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953528"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13267 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler(Sampler const &)
```

Явное объявление · строки 13267–13267

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953529"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13269 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::Sampler(Sampler && rhs)
```

AST · строки 13269–13275

```
13270 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_sampler( exchange( rhs.m_sampler, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
13274 Пустое тело функции.
```

<a id="sym-1953530"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13277 · prototype

```
Sampler & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator =(Sampler const &)
```

Явное объявление · строки 13277–13277

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953531"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13279 · function

```
Sampler & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator =(Sampler && rhs)
```

Границы Ctags · строки 13279–13289

```
13281 Если ( this != &rhs )
13283   Вызывает std::swap( m_device, rhs.m_device )
13284   Вызывает std::swap( m_sampler, rhs.m_sampler )
13285   Вызывает std::swap( m_allocator, rhs.m_allocator )
13286   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
13288 Возвращает *this
```

<a id="sym-1953532"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13291 · function

```
VULKAN_HPP_NAMESPACE::Sampler const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator *() const
```

Границы Ctags · строки 13291–13294

```
13293 Возвращает m_sampler
```

<a id="sym-1953533"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13296 · function

```
VULKAN_HPP_NAMESPACE::Sampler const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator *() const
```

Возвращает результат std::move с аргументами  m_sampler . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13296–13299

```
13298 Возвращает std::move( m_sampler )
```

<a id="sym-1953534"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator VULKAN_HPP_NAMESPACE::Sampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13301 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::operator VULKAN_HPP_NAMESPACE::Sampler() const
```

Границы Ctags · строки 13301–13304

```
13303 Возвращает m_sampler
```

<a id="sym-1953535"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13306 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::clear()
```

Границы Ctags · строки 13306–13317

```
13308 Если ( m_sampler )
13310   Вызывает getDispatcher()->vkDestroySampler( static_cast<VkDevice>( m_device ), static_cast<VkSampler>( m_sampler ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
13313 Записывает в m_device значение nullptr
13314 Записывает в m_sampler значение nullptr
13315 Записывает в m_allocator значение nullptr
13316 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953536"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13319 · function

```
VULKAN_HPP_NAMESPACE::Sampler VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::release()
```

AST · строки 13319–13325

```
13321 Записывает в m_device значение nullptr
13322 Записывает в m_allocator значение nullptr
13323 Записывает в m_dispatcher значение nullptr
13324 Возвращает exchange( m_sampler, nullptr )
```

<a id="sym-1953537"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13327 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::getDevice() const
```

AST · строки 13327–13330

```
13329 Возвращает m_device
```

<a id="sym-1953538"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13332 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::getDispatcher() const
```

AST · строки 13332–13336

```
13334 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13335 Возвращает m_dispatcher
```

<a id="sym-1953539"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13338 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Sampler::swap(Sampler & rhs)
```

AST · строки 13338–13344

```
13340 Вызывает std::swap( m_device, rhs.m_device )
13341 Вызывает std::swap( m_sampler, rhs.m_sampler )
13342 Вызывает std::swap( m_allocator, rhs.m_allocator )
13343 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953540"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13371 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion(Device const & device,SamplerYcbcrConversionCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13371–13376

```
13375 Записывает в *this значение device.createSamplerYcbcrConversion( createInfo, allocator )
```

<a id="sym-1953541"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13379 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion(Device const & device,VkSamplerYcbcrConversion ycbcrConversion,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13379–13385

```
13380 Инициализирует — : m_device( device ) , m_samplerYcbcrConversion( ycbcrConversion ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
13384 Пустое тело функции.
```

<a id="sym-1953542"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13387 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion(std::nullptr_t)
```

AST · строки 13387–13387

```
13387 Пустое тело функции.
```

<a id="sym-1953543"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::~SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13389 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::~SamplerYcbcrConversion()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13389–13392

```
13391 Вызывает clear()
```

<a id="sym-1953544"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13394 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion()
```

Явное объявление · строки 13394–13394

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953545"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13395 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion(SamplerYcbcrConversion const &)
```

Явное объявление · строки 13395–13395

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953546"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13397 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::SamplerYcbcrConversion(SamplerYcbcrConversion && rhs)
```

AST · строки 13397–13403

```
13398 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_samplerYcbcrConversion( exchange( rhs.m_samplerYcbcrConversion, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
13402 Пустое тело функции.
```

<a id="sym-1953547"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13405 · prototype

```
SamplerYcbcrConversion & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator =(SamplerYcbcrConversion const &)
```

Явное объявление · строки 13405–13405

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953548"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13407 · function

```
SamplerYcbcrConversion & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator =(SamplerYcbcrConversion && rhs)
```

Границы Ctags · строки 13407–13417

```
13409 Если ( this != &rhs )
13411   Вызывает std::swap( m_device, rhs.m_device )
13412   Вызывает std::swap( m_samplerYcbcrConversion, rhs.m_samplerYcbcrConversion )
13413   Вызывает std::swap( m_allocator, rhs.m_allocator )
13414   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
13416 Возвращает *this
```

<a id="sym-1953549"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13419 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator *() const
```

Границы Ctags · строки 13419–13422

```
13421 Возвращает m_samplerYcbcrConversion
```

<a id="sym-1953550"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13424 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator *() const
```

Возвращает результат std::move с аргументами  m_samplerYcbcrConversion . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13424–13427

```
13426 Возвращает std::move( m_samplerYcbcrConversion )
```

<a id="sym-1953551"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13429 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::operator VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion() const
```

Границы Ctags · строки 13429–13432

```
13431 Возвращает m_samplerYcbcrConversion
```

<a id="sym-1953552"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13434 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::clear()
```

Границы Ctags · строки 13434–13446

```
13436 Если ( m_samplerYcbcrConversion )
13438   Вызывает getDispatcher()->vkDestroySamplerYcbcrConversion( static_cast<VkDevice>( m_device ), static_cast<VkSamplerYcbcrConversion>( m_samplerYcbcrConversion ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
13442 Записывает в m_device значение nullptr
13443 Записывает в m_samplerYcbcrConversion значение nullptr
13444 Записывает в m_allocator значение nullptr
13445 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953553"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13448 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::release()
```

AST · строки 13448–13454

```
13450 Записывает в m_device значение nullptr
13451 Записывает в m_allocator значение nullptr
13452 Записывает в m_dispatcher значение nullptr
13453 Возвращает exchange( m_samplerYcbcrConversion, nullptr )
```

<a id="sym-1953554"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13456 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::getDevice() const
```

AST · строки 13456–13459

```
13458 Возвращает m_device
```

<a id="sym-1953555"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13461 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::getDispatcher() const
```

AST · строки 13461–13465

```
13463 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13464 Возвращает m_dispatcher
```

<a id="sym-1953556"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13467 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SamplerYcbcrConversion::swap(SamplerYcbcrConversion & rhs)
```

AST · строки 13467–13473

```
13469 Вызывает std::swap( m_device, rhs.m_device )
13470 Вызывает std::swap( m_samplerYcbcrConversion, rhs.m_samplerYcbcrConversion )
13471 Вызывает std::swap( m_allocator, rhs.m_allocator )
13472 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953557"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13500 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore(Device const & device,SemaphoreCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13500–13503

```
13502 Записывает в *this значение device.createSemaphore( createInfo, allocator )
```

<a id="sym-1953558"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13506 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore(Device const & device,VkSemaphore semaphore,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13506–13512

```
13507 Инициализирует — : m_device( device ) , m_semaphore( semaphore ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
13511 Пустое тело функции.
```

<a id="sym-1953559"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13514 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore(std::nullptr_t)
```

AST · строки 13514–13514

```
13514 Пустое тело функции.
```

<a id="sym-1953560"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::~Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13516 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::~Semaphore()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13516–13519

```
13518 Вызывает clear()
```

<a id="sym-1953561"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13521 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore()
```

Явное объявление · строки 13521–13521

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953562"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13522 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore(Semaphore const &)
```

Явное объявление · строки 13522–13522

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953563"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13524 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::Semaphore(Semaphore && rhs)
```

AST · строки 13524–13530

```
13525 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_semaphore( exchange( rhs.m_semaphore, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
13529 Пустое тело функции.
```

<a id="sym-1953564"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13532 · prototype

```
Semaphore & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator =(Semaphore const &)
```

Явное объявление · строки 13532–13532

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953565"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13534 · function

```
Semaphore & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator =(Semaphore && rhs)
```

Границы Ctags · строки 13534–13544

```
13536 Если ( this != &rhs )
13538   Вызывает std::swap( m_device, rhs.m_device )
13539   Вызывает std::swap( m_semaphore, rhs.m_semaphore )
13540   Вызывает std::swap( m_allocator, rhs.m_allocator )
13541   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
13543 Возвращает *this
```

<a id="sym-1953566"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13546 · function

```
VULKAN_HPP_NAMESPACE::Semaphore const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator *() const
```

Границы Ctags · строки 13546–13549

```
13548 Возвращает m_semaphore
```

<a id="sym-1953567"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13551 · function

```
VULKAN_HPP_NAMESPACE::Semaphore const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator *() const
```

Возвращает результат std::move с аргументами  m_semaphore . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13551–13554

```
13553 Возвращает std::move( m_semaphore )
```

<a id="sym-1953568"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator VULKAN_HPP_NAMESPACE::Semaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13556 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::operator VULKAN_HPP_NAMESPACE::Semaphore() const
```

Границы Ctags · строки 13556–13559

```
13558 Возвращает m_semaphore
```

<a id="sym-1953569"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13561 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::clear()
```

Границы Ctags · строки 13561–13572

```
13563 Если ( m_semaphore )
13565   Вызывает getDispatcher()->vkDestroySemaphore( static_cast<VkDevice>( m_device ), static_cast<VkSemaphore>( m_semaphore ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
13568 Записывает в m_device значение nullptr
13569 Записывает в m_semaphore значение nullptr
13570 Записывает в m_allocator значение nullptr
13571 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953570"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13574 · function

```
VULKAN_HPP_NAMESPACE::Semaphore VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::release()
```

AST · строки 13574–13580

```
13576 Записывает в m_device значение nullptr
13577 Записывает в m_allocator значение nullptr
13578 Записывает в m_dispatcher значение nullptr
13579 Возвращает exchange( m_semaphore, nullptr )
```

<a id="sym-1953571"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13582 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getDevice() const
```

AST · строки 13582–13585

```
13584 Возвращает m_device
```

<a id="sym-1953572"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13587 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getDispatcher() const
```

AST · строки 13587–13591

```
13589 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13590 Возвращает m_dispatcher
```

<a id="sym-1953573"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13593 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::swap(Semaphore & rhs)
```

AST · строки 13593–13599

```
13595 Вызывает std::swap( m_device, rhs.m_device )
13596 Вызывает std::swap( m_semaphore, rhs.m_semaphore )
13597 Вызывает std::swap( m_allocator, rhs.m_allocator )
13598 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953574"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13604 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<uint64_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValue() const
```

Комментарий исходника

```
wrapper function for command vkGetSemaphoreCounterValue, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSemaphoreCounterValue.html
```

<a id="sym-1953575"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValueKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13610 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<uint64_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValueKHR() const
```

Комментарий исходника

```
wrapper function for command vkGetSemaphoreCounterValueKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSemaphoreCounterValueKHR.html
```

<a id="sym-1953576"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13637 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT(Device const & device,ShaderCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13637–13640

```
13639 Записывает в *this значение device.createShaderEXT( createInfo, allocator )
```

<a id="sym-1953577"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13643 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT(Device const & device,VkShaderEXT shader,Optional<const AllocationCallbacks> allocator=nullptr,Result successCode=Result::eSuccess)
```

AST · строки 13643–13650

```
13644 Инициализирует — : m_device( device ) , m_shaderEXT( shader ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_constructorSuccessCode( successCode ) , m_dispatcher( device.getDispatcher() )
13649 Пустое тело функции.
```

<a id="sym-1953578"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13652 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT(std::nullptr_t)
```

AST · строки 13652–13652

```
13652 Пустое тело функции.
```

<a id="sym-1953579"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::~ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13654 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::~ShaderEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13654–13657

```
13656 Вызывает clear()
```

<a id="sym-1953580"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13659 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT()
```

Явное объявление · строки 13659–13659

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953581"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13660 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT(ShaderEXT const &)
```

Явное объявление · строки 13660–13660

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953582"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13662 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::ShaderEXT(ShaderEXT && rhs)
```

AST · строки 13662–13669

```
13663 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_shaderEXT( exchange( rhs.m_shaderEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_constructorSuccessCode( exchange( rhs.m_constructorSuccessCode, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
13668 Пустое тело функции.
```

<a id="sym-1953583"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13671 · prototype

```
ShaderEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator =(ShaderEXT const &)
```

Явное объявление · строки 13671–13671

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953584"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13673 · function

```
ShaderEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator =(ShaderEXT && rhs)
```

Границы Ctags · строки 13673–13684

```
13675 Если ( this != &rhs )
13677   Вызывает std::swap( m_device, rhs.m_device )
13678   Вызывает std::swap( m_shaderEXT, rhs.m_shaderEXT )
13679   Вызывает std::swap( m_allocator, rhs.m_allocator )
13680   Вызывает std::swap( m_constructorSuccessCode, rhs.m_constructorSuccessCode )
13681   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
13683 Возвращает *this
```

<a id="sym-1953585"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13686 · function

```
VULKAN_HPP_NAMESPACE::ShaderEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator *() const
```

Границы Ctags · строки 13686–13689

```
13688 Возвращает m_shaderEXT
```

<a id="sym-1953586"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13691 · function

```
VULKAN_HPP_NAMESPACE::ShaderEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_shaderEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13691–13694

```
13693 Возвращает std::move( m_shaderEXT )
```

<a id="sym-1953587"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator VULKAN_HPP_NAMESPACE::ShaderEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13696 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::operator VULKAN_HPP_NAMESPACE::ShaderEXT() const
```

Границы Ctags · строки 13696–13699

```
13698 Возвращает m_shaderEXT
```

<a id="sym-1953588"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13701 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::clear()
```

Границы Ctags · строки 13701–13713

```
13703 Если ( m_shaderEXT )
13705   Вызывает getDispatcher()->vkDestroyShaderEXT( static_cast<VkDevice>( m_device ), static_cast<VkShaderEXT>( m_shaderEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
13708 Записывает в m_device значение nullptr
13709 Записывает в m_shaderEXT значение nullptr
13710 Записывает в m_allocator значение nullptr
13711 Записывает в m_constructorSuccessCode значение Result::eErrorUnknown
13712 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953589"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13715 · function

```
VULKAN_HPP_NAMESPACE::ShaderEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::release()
```

AST · строки 13715–13722

```
13717 Записывает в m_device значение nullptr
13718 Записывает в m_allocator значение nullptr
13719 Записывает в m_constructorSuccessCode значение Result::eErrorUnknown
13720 Записывает в m_dispatcher значение nullptr
13721 Возвращает exchange( m_shaderEXT, nullptr )
```

<a id="sym-1953590"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getConstructorSuccessCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13724 · function

```
Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getConstructorSuccessCode() const
```

AST · строки 13724–13727

```
13726 Возвращает m_constructorSuccessCode
```

<a id="sym-1953591"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13729 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getDevice() const
```

AST · строки 13729–13732

```
13731 Возвращает m_device
```

<a id="sym-1953592"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13734 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getDispatcher() const
```

AST · строки 13734–13738

```
13736 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13737 Возвращает m_dispatcher
```

<a id="sym-1953593"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13740 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::swap(ShaderEXT & rhs)
```

AST · строки 13740–13747

```
13742 Вызывает std::swap( m_device, rhs.m_device )
13743 Вызывает std::swap( m_shaderEXT, rhs.m_shaderEXT )
13744 Вызывает std::swap( m_allocator, rhs.m_allocator )
13745 Вызывает std::swap( m_constructorSuccessCode, rhs.m_constructorSuccessCode )
13746 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953594"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getBinaryData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13752 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXT::getBinaryData() const
```

Комментарий исходника

```
wrapper function for command vkGetShaderBinaryDataEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetShaderBinaryDataEXT.html
```

<a id="sym-1953595"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13772 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs(Device const & device,ArrayProxy<ShaderCreateInfoEXT> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13772–13775

```
13774 Записывает в *this значение device.createShadersEXT( createInfos, allocator )
```

<a id="sym-1953596"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13778 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs(std::nullptr_t)
```

AST · строки 13778–13778

```
13778 Пустое тело функции.
```

<a id="sym-1953597"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13780 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs()
```

Явное объявление · строки 13780–13780

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953598"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13781 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs(ShaderEXTs const &)
```

Явное объявление · строки 13781–13781

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953599"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13782 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs(ShaderEXTs && rhs)
```

Явное объявление · строки 13782–13782

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1953600"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13783 · prototype

```
ShaderEXTs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::operator =(ShaderEXTs const &)
```

Явное объявление · строки 13783–13783

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953601"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13784 · prototype

```
ShaderEXTs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::operator =(ShaderEXTs && rhs)
```

Явное объявление · строки 13784–13784

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1953602"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13786 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderEXTs::ShaderEXTs(std::vector<ShaderEXT> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 13786–13789

```
13788 Вызывает std::swap( *this, rhs )
```

<a id="sym-1953603"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13804 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule(Device const & device,ShaderModuleCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13804–13807

```
13806 Записывает в *this значение device.createShaderModule( createInfo, allocator )
```

<a id="sym-1953604"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13810 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule(Device const & device,VkShaderModule shaderModule,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13810–13816

```
13811 Инициализирует — : m_device( device ) , m_shaderModule( shaderModule ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
13815 Пустое тело функции.
```

<a id="sym-1953605"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13818 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule(std::nullptr_t)
```

AST · строки 13818–13818

```
13818 Пустое тело функции.
```

<a id="sym-1953606"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::~ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13820 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::~ShaderModule()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13820–13823

```
13822 Вызывает clear()
```

<a id="sym-1953607"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13825 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule()
```

Явное объявление · строки 13825–13825

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953608"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13826 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule(ShaderModule const &)
```

Явное объявление · строки 13826–13826

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953609"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13828 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::ShaderModule(ShaderModule && rhs)
```

AST · строки 13828–13834

```
13829 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_shaderModule( exchange( rhs.m_shaderModule, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
13833 Пустое тело функции.
```

<a id="sym-1953610"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13836 · prototype

```
ShaderModule & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator =(ShaderModule const &)
```

Явное объявление · строки 13836–13836

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953611"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13838 · function

```
ShaderModule & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator =(ShaderModule && rhs)
```

Границы Ctags · строки 13838–13848

```
13840 Если ( this != &rhs )
13842   Вызывает std::swap( m_device, rhs.m_device )
13843   Вызывает std::swap( m_shaderModule, rhs.m_shaderModule )
13844   Вызывает std::swap( m_allocator, rhs.m_allocator )
13845   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
13847 Возвращает *this
```

<a id="sym-1953612"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13850 · function

```
VULKAN_HPP_NAMESPACE::ShaderModule const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator *() const
```

Границы Ctags · строки 13850–13853

```
13852 Возвращает m_shaderModule
```

<a id="sym-1953613"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13855 · function

```
VULKAN_HPP_NAMESPACE::ShaderModule const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator *() const
```

Возвращает результат std::move с аргументами  m_shaderModule . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13855–13858

```
13857 Возвращает std::move( m_shaderModule )
```

<a id="sym-1953614"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator VULKAN_HPP_NAMESPACE::ShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13860 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::operator VULKAN_HPP_NAMESPACE::ShaderModule() const
```

Границы Ctags · строки 13860–13863

```
13862 Возвращает m_shaderModule
```

<a id="sym-1953615"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13865 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::clear()
```

Границы Ctags · строки 13865–13876

```
13867 Если ( m_shaderModule )
13869   Вызывает getDispatcher()->vkDestroyShaderModule( static_cast<VkDevice>( m_device ), static_cast<VkShaderModule>( m_shaderModule ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
13872 Записывает в m_device значение nullptr
13873 Записывает в m_shaderModule значение nullptr
13874 Записывает в m_allocator значение nullptr
13875 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953616"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13878 · function

```
VULKAN_HPP_NAMESPACE::ShaderModule VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::release()
```

AST · строки 13878–13884

```
13880 Записывает в m_device значение nullptr
13881 Записывает в m_allocator значение nullptr
13882 Записывает в m_dispatcher значение nullptr
13883 Возвращает exchange( m_shaderModule, nullptr )
```

<a id="sym-1953617"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13886 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getDevice() const
```

AST · строки 13886–13889

```
13888 Возвращает m_device
```

<a id="sym-1953618"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13891 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getDispatcher() const
```

AST · строки 13891–13895

```
13893 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
13894 Возвращает m_dispatcher
```

<a id="sym-1953619"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13897 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::swap(ShaderModule & rhs)
```

AST · строки 13897–13903

```
13899 Вызывает std::swap( m_device, rhs.m_device )
13900 Вызывает std::swap( m_shaderModule, rhs.m_shaderModule )
13901 Вызывает std::swap( m_allocator, rhs.m_allocator )
13902 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953620"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13909 · prototype

```
VULKAN_HPP_NODISCARD ShaderModuleIdentifierEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ShaderModule::getIdentifierEXT() const
```

Комментарий исходника

```
wrapper function for command vkGetShaderModuleIdentifierEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetShaderModuleIdentifierEXT.html
```

<a id="sym-1953621"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13937 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,AndroidSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13937–13940

```
13939 Записывает в *this значение instance.createAndroidSurfaceKHR( createInfo, allocator )
```

<a id="sym-1953622"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13946 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,DirectFBSurfaceCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13946–13949

```
13948 Записывает в *this значение instance.createDirectFBSurfaceEXT( createInfo, allocator )
```

<a id="sym-1953623"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13954 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,DisplaySurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13954–13957

```
13956 Записывает в *this значение instance.createDisplayPlaneSurfaceKHR( createInfo, allocator )
```

<a id="sym-1953624"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13961 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,HeadlessSurfaceCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13961–13964

```
13963 Записывает в *this значение instance.createHeadlessSurfaceEXT( createInfo, allocator )
```

<a id="sym-1953625"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13969 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,IOSSurfaceCreateInfoMVK const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13969–13972

```
13971 Записывает в *this значение instance.createIOSSurfaceMVK( createInfo, allocator )
```

<a id="sym-1953626"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13978 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,ImagePipeSurfaceCreateInfoFUCHSIA const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13978–13981

```
13980 Записывает в *this значение instance.createImagePipeSurfaceFUCHSIA( createInfo, allocator )
```

<a id="sym-1953627"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13987 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,MacOSSurfaceCreateInfoMVK const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13987–13990

```
13989 Записывает в *this значение instance.createMacOSSurfaceMVK( createInfo, allocator )
```

<a id="sym-1953628"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 13996 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,MetalSurfaceCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 13996–13999

```
13998 Записывает в *this значение instance.createMetalSurfaceEXT( createInfo, allocator )
```

<a id="sym-1953629"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14005 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,ScreenSurfaceCreateInfoQNX const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14005–14008

```
14007 Записывает в *this значение instance.createScreenSurfaceQNX( createInfo, allocator )
```

<a id="sym-1953630"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14014 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,StreamDescriptorSurfaceCreateInfoGGP const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14014–14017

```
14016 Записывает в *this значение instance.createStreamDescriptorSurfaceGGP( createInfo, allocator )
```

<a id="sym-1953631"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14023 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,SurfaceCreateInfoOHOS const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14023–14026

```
14025 Записывает в *this значение instance.createSurfaceOHOS( createInfo, allocator )
```

<a id="sym-1953632"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14032 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,ViSurfaceCreateInfoNN const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14032–14035

```
14034 Записывает в *this значение instance.createViSurfaceNN( createInfo, allocator )
```

<a id="sym-1953633"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14041 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,WaylandSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14041–14044

```
14043 Записывает в *this значение instance.createWaylandSurfaceKHR( createInfo, allocator )
```

<a id="sym-1953634"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14050 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,Win32SurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14050–14053

```
14052 Записывает в *this значение instance.createWin32SurfaceKHR( createInfo, allocator )
```

<a id="sym-1953635"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14059 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,XcbSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14059–14062

```
14061 Записывает в *this значение instance.createXcbSurfaceKHR( createInfo, allocator )
```

<a id="sym-1953636"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14068 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,XlibSurfaceCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14068–14071

```
14070 Записывает в *this значение instance.createXlibSurfaceKHR( createInfo, allocator )
```

<a id="sym-1953637"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14075 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(Instance const & instance,VkSurfaceKHR surface,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14075–14081

```
14076 Инициализирует — : m_instance( instance ) , m_surfaceKHR( surface ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( instance.getDispatcher() )
14080 Пустое тело функции.
```

<a id="sym-1953638"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14083 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(std::nullptr_t)
```

AST · строки 14083–14083

```
14083 Пустое тело функции.
```

<a id="sym-1953639"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::~SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14085 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::~SurfaceKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14085–14088

```
14087 Вызывает clear()
```

<a id="sym-1953640"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14090 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR()
```

Явное объявление · строки 14090–14090

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953641"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14091 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(SurfaceKHR const &)
```

Явное объявление · строки 14091–14091

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953642"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14093 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::SurfaceKHR(SurfaceKHR && rhs)
```

AST · строки 14093–14099

```
14094 Инициализирует — : m_instance( exchange( rhs.m_instance, {} ) ) , m_surfaceKHR( exchange( rhs.m_surfaceKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
14098 Пустое тело функции.
```

<a id="sym-1953643"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14101 · prototype

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator =(SurfaceKHR const &)
```

Явное объявление · строки 14101–14101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953644"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14103 · function

```
SurfaceKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator =(SurfaceKHR && rhs)
```

Границы Ctags · строки 14103–14113

```
14105 Если ( this != &rhs )
14107   Вызывает std::swap( m_instance, rhs.m_instance )
14108   Вызывает std::swap( m_surfaceKHR, rhs.m_surfaceKHR )
14109   Вызывает std::swap( m_allocator, rhs.m_allocator )
14110   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
14112 Возвращает *this
```

<a id="sym-1953645"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14115 · function

```
VULKAN_HPP_NAMESPACE::SurfaceKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator *() const
```

Границы Ctags · строки 14115–14118

```
14117 Возвращает m_surfaceKHR
```

<a id="sym-1953646"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14120 · function

```
VULKAN_HPP_NAMESPACE::SurfaceKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_surfaceKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14120–14123

```
14122 Возвращает std::move( m_surfaceKHR )
```

<a id="sym-1953647"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator VULKAN_HPP_NAMESPACE::SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14125 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::operator VULKAN_HPP_NAMESPACE::SurfaceKHR() const
```

Границы Ctags · строки 14125–14128

```
14127 Возвращает m_surfaceKHR
```

<a id="sym-1953648"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14130 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::clear()
```

Границы Ctags · строки 14130–14141

```
14132 Если ( m_surfaceKHR )
14134   Вызывает getDispatcher()->vkDestroySurfaceKHR( static_cast<VkInstance>( m_instance ), static_cast<VkSurfaceKHR>( m_surfaceKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
14137 Записывает в m_instance значение nullptr
14138 Записывает в m_surfaceKHR значение nullptr
14139 Записывает в m_allocator значение nullptr
14140 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953649"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14143 · function

```
VULKAN_HPP_NAMESPACE::SurfaceKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::release()
```

AST · строки 14143–14149

```
14145 Записывает в m_instance значение nullptr
14146 Записывает в m_allocator значение nullptr
14147 Записывает в m_dispatcher значение nullptr
14148 Возвращает exchange( m_surfaceKHR, nullptr )
```

<a id="sym-1953650"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::getInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14151 · function

```
VULKAN_HPP_NAMESPACE::Instance VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::getInstance() const
```

AST · строки 14151–14154

```
14153 Возвращает m_instance
```

<a id="sym-1953651"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14156 · function

```
detail::InstanceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::getDispatcher() const
```

AST · строки 14156–14160

```
14158 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
14159 Возвращает m_dispatcher
```

<a id="sym-1953652"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14162 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SurfaceKHR::swap(SurfaceKHR & rhs)
```

AST · строки 14162–14168

```
14164 Вызывает std::swap( m_instance, rhs.m_instance )
14165 Вызывает std::swap( m_surfaceKHR, rhs.m_surfaceKHR )
14166 Вызывает std::swap( m_allocator, rhs.m_allocator )
14167 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953653"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14195 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR(Device const & device,SwapchainCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14195–14198

```
14197 Записывает в *this значение device.createSwapchainKHR( createInfo, allocator )
```

<a id="sym-1953654"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14201 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR(Device const & device,VkSwapchainKHR swapchain,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14201–14207

```
14202 Инициализирует — : m_device( device ) , m_swapchainKHR( swapchain ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
14206 Пустое тело функции.
```

<a id="sym-1953655"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14209 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR(std::nullptr_t)
```

AST · строки 14209–14209

```
14209 Пустое тело функции.
```

<a id="sym-1953656"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::~SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14211 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::~SwapchainKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14211–14214

```
14213 Вызывает clear()
```

<a id="sym-1953657"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14216 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR()
```

Явное объявление · строки 14216–14216

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953658"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14217 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR(SwapchainKHR const &)
```

Явное объявление · строки 14217–14217

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953659"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14219 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::SwapchainKHR(SwapchainKHR && rhs)
```

AST · строки 14219–14225

```
14220 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_swapchainKHR( exchange( rhs.m_swapchainKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
14224 Пустое тело функции.
```

<a id="sym-1953660"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14227 · prototype

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator =(SwapchainKHR const &)
```

Явное объявление · строки 14227–14227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953661"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14229 · function

```
SwapchainKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator =(SwapchainKHR && rhs)
```

Границы Ctags · строки 14229–14239

```
14231 Если ( this != &rhs )
14233   Вызывает std::swap( m_device, rhs.m_device )
14234   Вызывает std::swap( m_swapchainKHR, rhs.m_swapchainKHR )
14235   Вызывает std::swap( m_allocator, rhs.m_allocator )
14236   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
14238 Возвращает *this
```

<a id="sym-1953662"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14241 · function

```
VULKAN_HPP_NAMESPACE::SwapchainKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator *() const
```

Границы Ctags · строки 14241–14244

```
14243 Возвращает m_swapchainKHR
```

<a id="sym-1953663"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14246 · function

```
VULKAN_HPP_NAMESPACE::SwapchainKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_swapchainKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14246–14249

```
14248 Возвращает std::move( m_swapchainKHR )
```

<a id="sym-1953664"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator VULKAN_HPP_NAMESPACE::SwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14251 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::operator VULKAN_HPP_NAMESPACE::SwapchainKHR() const
```

Границы Ctags · строки 14251–14254

```
14253 Возвращает m_swapchainKHR
```

<a id="sym-1953665"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14256 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::clear()
```

Границы Ctags · строки 14256–14267

```
14258 Если ( m_swapchainKHR )
14260   Вызывает getDispatcher()->vkDestroySwapchainKHR( static_cast<VkDevice>( m_device ), static_cast<VkSwapchainKHR>( m_swapchainKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
14263 Записывает в m_device значение nullptr
14264 Записывает в m_swapchainKHR значение nullptr
14265 Записывает в m_allocator значение nullptr
14266 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953666"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14269 · function

```
VULKAN_HPP_NAMESPACE::SwapchainKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::release()
```

AST · строки 14269–14275

```
14271 Записывает в m_device значение nullptr
14272 Записывает в m_allocator значение nullptr
14273 Записывает в m_dispatcher значение nullptr
14274 Возвращает exchange( m_swapchainKHR, nullptr )
```

<a id="sym-1953667"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14277 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getDevice() const
```

AST · строки 14277–14280

```
14279 Возвращает m_device
```

<a id="sym-1953668"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14282 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getDispatcher() const
```

AST · строки 14282–14286

```
14284 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
14285 Возвращает m_dispatcher
```

<a id="sym-1953669"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14288 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::swap(SwapchainKHR & rhs)
```

AST · строки 14288–14294

```
14290 Вызывает std::swap( m_device, rhs.m_device )
14291 Вызывает std::swap( m_swapchainKHR, rhs.m_swapchainKHR )
14292 Вызывает std::swap( m_allocator, rhs.m_allocator )
14293 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953670"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getImages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14299 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<VULKAN_HPP_NAMESPACE::Image>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getImages() const
```

Комментарий исходника

```
wrapper function for command vkGetSwapchainImagesKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSwapchainImagesKHR.html
```

<a id="sym-1953671"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getCounterEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14315 · prototype

```
VULKAN_HPP_NODISCARD ResultValue<uint64_t> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getCounterEXT(SurfaceCounterFlagBitsEXT counter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953672"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getRefreshCycleDurationGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14321 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<RefreshCycleDurationGOOGLE>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getRefreshCycleDurationGOOGLE() const
```

Комментарий исходника

```
wrapper function for command vkGetRefreshCycleDurationGOOGLE, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetRefreshCycleDurationGOOGLE.html
```

<a id="sym-1953673"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getPastPresentationTimingGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14331 · prototype

```
VULKAN_HPP_NODISCARD ResultValue<std::vector<PastPresentationTimingGOOGLE>> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getPastPresentationTimingGOOGLE() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1953674"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14336 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getStatus() const
```

Комментарий исходника

```
wrapper function for command vkGetSwapchainStatusKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSwapchainStatusKHR.html
```

<a id="sym-1953675"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setPresentTimingQueueSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14342 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setPresentTimingQueueSizeEXT(uint32_t size) const
```

Комментарий исходника

```
wrapper function for command vkSetSwapchainPresentTimingQueueSizeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetSwapchainPresentTimingQueueSizeEXT.html
```

<a id="sym-1953676"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14346 · prototype

```
VULKAN_HPP_NODISCARD ResultValue<std::pair<SwapchainTimingPropertiesEXT,uint64_t>> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimingPropertiesEXT() const
```

Комментарий исходника

```
wrapper function for command vkGetSwapchainTimingPropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSwapchainTimingPropertiesEXT.html
```

<a id="sym-1953677"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimeDomainPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14350 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getTimeDomainPropertiesEXT(SwapchainTimeDomainPropertiesEXT * pSwapchainTimeDomainProperties,uint64_t * pTimeDomainsCounter) const
```

Комментарий исходника

```
wrapper function for command vkGetSwapchainTimeDomainPropertiesEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetSwapchainTimeDomainPropertiesEXT.html
```

<a id="sym-1953678"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLocalDimmingAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14356 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLocalDimmingAMD(Bool32 localDimmingEnable) const
```

Комментарий исходника

```
wrapper function for command vkSetLocalDimmingAMD, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetLocalDimmingAMD.html
```

<a id="sym-1953679"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14361 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent(uint64_t presentId,uint64_t timeout) const
```

Комментарий исходника

```
wrapper function for command vkWaitForPresentKHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkWaitForPresentKHR.html
```

<a id="sym-1953680"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::acquireFullScreenExclusiveModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14368 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::acquireFullScreenExclusiveModeEXT() const
```

Комментарий исходника

```
wrapper function for command vkAcquireFullScreenExclusiveModeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkAcquireFullScreenExclusiveModeEXT.html
```

<a id="sym-1953681"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::releaseFullScreenExclusiveModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14372 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::releaseFullScreenExclusiveModeEXT() const
```

Комментарий исходника

```
wrapper function for command vkReleaseFullScreenExclusiveModeEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkReleaseFullScreenExclusiveModeEXT.html
```

<a id="sym-1953682"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14378 · prototype

```
VULKAN_HPP_NODISCARD Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::waitForPresent2(const PresentWait2InfoKHR & presentWait2Info) const
```

Комментарий исходника

```
wrapper function for command vkWaitForPresent2KHR, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkWaitForPresent2KHR.html
```

<a id="sym-1953683"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencySleepModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14383 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencySleepModeNV(const LatencySleepModeInfoNV & sleepModeInfo) const
```

Комментарий исходника

```
wrapper function for command vkSetLatencySleepModeNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetLatencySleepModeNV.html
```

<a id="sym-1953684"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::latencySleepNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14386 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::latencySleepNV(const LatencySleepInfoNV & sleepInfo) const
```

Комментарий исходника

```
wrapper function for command vkLatencySleepNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkLatencySleepNV.html
```

<a id="sym-1953685"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencyMarkerNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14389 · prototype

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::setLatencyMarkerNV(const SetLatencyMarkerInfoNV & latencyMarkerInfo) const
```

Комментарий исходника

```
wrapper function for command vkSetLatencyMarkerNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkSetLatencyMarkerNV.html
```

<a id="sym-1953686"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getLatencyTimingsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14392 · prototype

```
VULKAN_HPP_NODISCARD std::vector<VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHR::getLatencyTimingsNV() const
```

Комментарий исходника

```
wrapper function for command vkGetLatencyTimingsNV, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetLatencyTimingsNV.html
```

<a id="sym-1953687"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14411 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs(Device const & device,ArrayProxy<SwapchainCreateInfoKHR> const & createInfos,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14411–14414

```
14413 Записывает в *this значение device.createSharedSwapchainsKHR( createInfos, allocator )
```

<a id="sym-1953688"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14417 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs(std::nullptr_t)
```

AST · строки 14417–14417

```
14417 Пустое тело функции.
```

<a id="sym-1953689"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14419 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs()
```

Явное объявление · строки 14419–14419

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953690"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14420 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs(SwapchainKHRs const &)
```

Явное объявление · строки 14420–14420

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953691"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14421 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs(SwapchainKHRs && rhs)
```

Явное объявление · строки 14421–14421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1953692"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14422 · prototype

```
SwapchainKHRs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::operator =(SwapchainKHRs const &)
```

Явное объявление · строки 14422–14422

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953693"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14423 · prototype

```
SwapchainKHRs & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::operator =(SwapchainKHRs && rhs)
```

Явное объявление · строки 14423–14423

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1953694"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14425 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::SwapchainKHRs::SwapchainKHRs(std::vector<SwapchainKHR> && rhs)
```

Передаёт управление std::swap с аргументами  *this, rhs . Сам вызов записан как отдельная инструкция.

AST · строки 14425–14428

```
14427 Вызывает std::swap( *this, rhs )
```

<a id="sym-1953695"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14443 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM(Device const & device,TensorCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14443–14446

```
14445 Записывает в *this значение device.createTensorARM( createInfo, allocator )
```

<a id="sym-1953696"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14449 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM(Device const & device,VkTensorARM tensor,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14449–14455

```
14450 Инициализирует — : m_device( device ) , m_tensorARM( tensor ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
14454 Пустое тело функции.
```

<a id="sym-1953697"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14457 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM(std::nullptr_t)
```

AST · строки 14457–14457

```
14457 Пустое тело функции.
```

<a id="sym-1953698"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::~TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14459 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::~TensorARM()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14459–14462

```
14461 Вызывает clear()
```

<a id="sym-1953699"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14464 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM()
```

Явное объявление · строки 14464–14464

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953700"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14465 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM(TensorARM const &)
```

Явное объявление · строки 14465–14465

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953701"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14467 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::TensorARM(TensorARM && rhs)
```

AST · строки 14467–14473

```
14468 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_tensorARM( exchange( rhs.m_tensorARM, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
14472 Пустое тело функции.
```

<a id="sym-1953702"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14475 · prototype

```
TensorARM & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator =(TensorARM const &)
```

Явное объявление · строки 14475–14475

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953703"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14477 · function

```
TensorARM & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator =(TensorARM && rhs)
```

Границы Ctags · строки 14477–14487

```
14479 Если ( this != &rhs )
14481   Вызывает std::swap( m_device, rhs.m_device )
14482   Вызывает std::swap( m_tensorARM, rhs.m_tensorARM )
14483   Вызывает std::swap( m_allocator, rhs.m_allocator )
14484   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
14486 Возвращает *this
```

<a id="sym-1953704"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14489 · function

```
VULKAN_HPP_NAMESPACE::TensorARM const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator *() const
```

Границы Ctags · строки 14489–14492

```
14491 Возвращает m_tensorARM
```

<a id="sym-1953705"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14494 · function

```
VULKAN_HPP_NAMESPACE::TensorARM const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator *() const
```

Возвращает результат std::move с аргументами  m_tensorARM . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14494–14497

```
14496 Возвращает std::move( m_tensorARM )
```

<a id="sym-1953706"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator VULKAN_HPP_NAMESPACE::TensorARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14499 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::operator VULKAN_HPP_NAMESPACE::TensorARM() const
```

Границы Ctags · строки 14499–14502

```
14501 Возвращает m_tensorARM
```

<a id="sym-1953707"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14504 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::clear()
```

Границы Ctags · строки 14504–14515

```
14506 Если ( m_tensorARM )
14508   Вызывает getDispatcher()->vkDestroyTensorARM( static_cast<VkDevice>( m_device ), static_cast<VkTensorARM>( m_tensorARM ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
14511 Записывает в m_device значение nullptr
14512 Записывает в m_tensorARM значение nullptr
14513 Записывает в m_allocator значение nullptr
14514 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953708"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14517 · function

```
VULKAN_HPP_NAMESPACE::TensorARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::release()
```

AST · строки 14517–14523

```
14519 Записывает в m_device значение nullptr
14520 Записывает в m_allocator значение nullptr
14521 Записывает в m_dispatcher значение nullptr
14522 Возвращает exchange( m_tensorARM, nullptr )
```

<a id="sym-1953709"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14525 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::getDevice() const
```

AST · строки 14525–14528

```
14527 Возвращает m_device
```

<a id="sym-1953710"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14530 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::getDispatcher() const
```

AST · строки 14530–14534

```
14532 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
14533 Возвращает m_dispatcher
```

<a id="sym-1953711"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14536 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorARM::swap(TensorARM & rhs)
```

AST · строки 14536–14542

```
14538 Вызывает std::swap( m_device, rhs.m_device )
14539 Вызывает std::swap( m_tensorARM, rhs.m_tensorARM )
14540 Вызывает std::swap( m_allocator, rhs.m_allocator )
14541 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953712"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14569 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM(Device const & device,TensorViewCreateInfoARM const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14569–14572

```
14571 Записывает в *this значение device.createTensorViewARM( createInfo, allocator )
```

<a id="sym-1953713"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14575 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM(Device const & device,VkTensorViewARM tensorView,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14575–14581

```
14576 Инициализирует — : m_device( device ) , m_tensorViewARM( tensorView ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
14580 Пустое тело функции.
```

<a id="sym-1953714"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14583 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM(std::nullptr_t)
```

AST · строки 14583–14583

```
14583 Пустое тело функции.
```

<a id="sym-1953715"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::~TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14585 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::~TensorViewARM()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14585–14588

```
14587 Вызывает clear()
```

<a id="sym-1953716"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14590 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM()
```

Явное объявление · строки 14590–14590

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953717"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14591 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM(TensorViewARM const &)
```

Явное объявление · строки 14591–14591

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953718"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14593 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::TensorViewARM(TensorViewARM && rhs)
```

AST · строки 14593–14599

```
14594 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_tensorViewARM( exchange( rhs.m_tensorViewARM, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
14598 Пустое тело функции.
```

<a id="sym-1953719"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14601 · prototype

```
TensorViewARM & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator =(TensorViewARM const &)
```

Явное объявление · строки 14601–14601

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953720"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14603 · function

```
TensorViewARM & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator =(TensorViewARM && rhs)
```

Границы Ctags · строки 14603–14613

```
14605 Если ( this != &rhs )
14607   Вызывает std::swap( m_device, rhs.m_device )
14608   Вызывает std::swap( m_tensorViewARM, rhs.m_tensorViewARM )
14609   Вызывает std::swap( m_allocator, rhs.m_allocator )
14610   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
14612 Возвращает *this
```

<a id="sym-1953721"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14615 · function

```
VULKAN_HPP_NAMESPACE::TensorViewARM const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator *() const
```

Границы Ctags · строки 14615–14618

```
14617 Возвращает m_tensorViewARM
```

<a id="sym-1953722"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14620 · function

```
VULKAN_HPP_NAMESPACE::TensorViewARM const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator *() const
```

Возвращает результат std::move с аргументами  m_tensorViewARM . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14620–14623

```
14622 Возвращает std::move( m_tensorViewARM )
```

<a id="sym-1953723"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator VULKAN_HPP_NAMESPACE::TensorViewARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14625 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::operator VULKAN_HPP_NAMESPACE::TensorViewARM() const
```

Границы Ctags · строки 14625–14628

```
14627 Возвращает m_tensorViewARM
```

<a id="sym-1953724"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14630 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::clear()
```

Границы Ctags · строки 14630–14642

```
14632 Если ( m_tensorViewARM )
14634   Вызывает getDispatcher()->vkDestroyTensorViewARM( static_cast<VkDevice>( m_device ), static_cast<VkTensorViewARM>( m_tensorViewARM ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
14638 Записывает в m_device значение nullptr
14639 Записывает в m_tensorViewARM значение nullptr
14640 Записывает в m_allocator значение nullptr
14641 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953725"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14644 · function

```
VULKAN_HPP_NAMESPACE::TensorViewARM VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::release()
```

AST · строки 14644–14650

```
14646 Записывает в m_device значение nullptr
14647 Записывает в m_allocator значение nullptr
14648 Записывает в m_dispatcher значение nullptr
14649 Возвращает exchange( m_tensorViewARM, nullptr )
```

<a id="sym-1953726"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14652 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::getDevice() const
```

AST · строки 14652–14655

```
14654 Возвращает m_device
```

<a id="sym-1953727"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14657 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::getDispatcher() const
```

AST · строки 14657–14661

```
14659 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
14660 Возвращает m_dispatcher
```

<a id="sym-1953728"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14663 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::TensorViewARM::swap(TensorViewARM & rhs)
```

AST · строки 14663–14669

```
14665 Вызывает std::swap( m_device, rhs.m_device )
14666 Вызывает std::swap( m_tensorViewARM, rhs.m_tensorViewARM )
14667 Вызывает std::swap( m_allocator, rhs.m_allocator )
14668 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953729"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14696 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT(Device const & device,ValidationCacheCreateInfoEXT const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14696–14699

```
14698 Записывает в *this значение device.createValidationCacheEXT( createInfo, allocator )
```

<a id="sym-1953730"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14702 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT(Device const & device,VkValidationCacheEXT validationCache,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14702–14708

```
14703 Инициализирует — : m_device( device ) , m_validationCacheEXT( validationCache ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
14707 Пустое тело функции.
```

<a id="sym-1953731"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14710 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT(std::nullptr_t)
```

AST · строки 14710–14710

```
14710 Пустое тело функции.
```

<a id="sym-1953732"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::~ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14712 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::~ValidationCacheEXT()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14712–14715

```
14714 Вызывает clear()
```

<a id="sym-1953733"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14717 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT()
```

Явное объявление · строки 14717–14717

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953734"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14718 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT(ValidationCacheEXT const &)
```

Явное объявление · строки 14718–14718

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953735"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14720 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::ValidationCacheEXT(ValidationCacheEXT && rhs)
```

AST · строки 14720–14726

```
14721 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_validationCacheEXT( exchange( rhs.m_validationCacheEXT, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
14725 Пустое тело функции.
```

<a id="sym-1953736"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14728 · prototype

```
ValidationCacheEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator =(ValidationCacheEXT const &)
```

Явное объявление · строки 14728–14728

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953737"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14730 · function

```
ValidationCacheEXT & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator =(ValidationCacheEXT && rhs)
```

Границы Ctags · строки 14730–14740

```
14732 Если ( this != &rhs )
14734   Вызывает std::swap( m_device, rhs.m_device )
14735   Вызывает std::swap( m_validationCacheEXT, rhs.m_validationCacheEXT )
14736   Вызывает std::swap( m_allocator, rhs.m_allocator )
14737   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
14739 Возвращает *this
```

<a id="sym-1953738"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14742 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheEXT const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator *() const
```

Границы Ctags · строки 14742–14745

```
14744 Возвращает m_validationCacheEXT
```

<a id="sym-1953739"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14747 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheEXT const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator *() const
```

Возвращает результат std::move с аргументами  m_validationCacheEXT . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14747–14750

```
14749 Возвращает std::move( m_validationCacheEXT )
```

<a id="sym-1953740"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator VULKAN_HPP_NAMESPACE::ValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14752 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::operator VULKAN_HPP_NAMESPACE::ValidationCacheEXT() const
```

Границы Ctags · строки 14752–14755

```
14754 Возвращает m_validationCacheEXT
```

<a id="sym-1953741"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14757 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::clear()
```

Границы Ctags · строки 14757–14769

```
14759 Если ( m_validationCacheEXT )
14761   Вызывает getDispatcher()->vkDestroyValidationCacheEXT( static_cast<VkDevice>( m_device ), static_cast<VkValidationCacheEXT>( m_validationCacheEXT ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
14765 Записывает в m_device значение nullptr
14766 Записывает в m_validationCacheEXT значение nullptr
14767 Записывает в m_allocator значение nullptr
14768 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953742"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14771 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheEXT VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::release()
```

AST · строки 14771–14777

```
14773 Записывает в m_device значение nullptr
14774 Записывает в m_allocator значение nullptr
14775 Записывает в m_dispatcher значение nullptr
14776 Возвращает exchange( m_validationCacheEXT, nullptr )
```

<a id="sym-1953743"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14779 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getDevice() const
```

AST · строки 14779–14782

```
14781 Возвращает m_device
```

<a id="sym-1953744"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14784 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getDispatcher() const
```

AST · строки 14784–14788

```
14786 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
14787 Возвращает m_dispatcher
```

<a id="sym-1953745"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14790 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::swap(ValidationCacheEXT & rhs)
```

AST · строки 14790–14796

```
14792 Вызывает std::swap( m_device, rhs.m_device )
14793 Вызывает std::swap( m_validationCacheEXT, rhs.m_validationCacheEXT )
14794 Вызывает std::swap( m_allocator, rhs.m_allocator )
14795 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953746"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::merge

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14801 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::merge(ArrayProxy<const VULKAN_HPP_NAMESPACE::ValidationCacheEXT> const & srcCaches) const
```

Комментарий исходника

```
wrapper function for command vkMergeValidationCachesEXT, see https://registry.khronos.org/vulkan/specs/latest/man/html/vkMergeValidationCachesEXT.html
```

<a id="sym-1953747"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14805 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::ValidationCacheEXT::getData() const
```

Комментарий исходника

```
wrapper function for command vkGetValidationCacheDataEXT, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetValidationCacheDataEXT.html
```

<a id="sym-1953748"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14832 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR(Device const & device,VideoSessionCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14832–14835

```
14834 Записывает в *this значение device.createVideoSessionKHR( createInfo, allocator )
```

<a id="sym-1953749"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14838 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR(Device const & device,VkVideoSessionKHR videoSession,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14838–14844

```
14839 Инициализирует — : m_device( device ) , m_videoSessionKHR( videoSession ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
14843 Пустое тело функции.
```

<a id="sym-1953750"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14846 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR(std::nullptr_t)
```

AST · строки 14846–14846

```
14846 Пустое тело функции.
```

<a id="sym-1953751"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::~VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14848 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::~VideoSessionKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14848–14851

```
14850 Вызывает clear()
```

<a id="sym-1953752"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14853 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR()
```

Явное объявление · строки 14853–14853

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953753"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14854 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR(VideoSessionKHR const &)
```

Явное объявление · строки 14854–14854

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953754"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14856 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::VideoSessionKHR(VideoSessionKHR && rhs)
```

AST · строки 14856–14862

```
14857 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_videoSessionKHR( exchange( rhs.m_videoSessionKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
14861 Пустое тело функции.
```

<a id="sym-1953755"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14864 · prototype

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator =(VideoSessionKHR const &)
```

Явное объявление · строки 14864–14864

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953756"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14866 · function

```
VideoSessionKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator =(VideoSessionKHR && rhs)
```

Границы Ctags · строки 14866–14876

```
14868 Если ( this != &rhs )
14870   Вызывает std::swap( m_device, rhs.m_device )
14871   Вызывает std::swap( m_videoSessionKHR, rhs.m_videoSessionKHR )
14872   Вызывает std::swap( m_allocator, rhs.m_allocator )
14873   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
14875 Возвращает *this
```

<a id="sym-1953757"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14878 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator *() const
```

Границы Ctags · строки 14878–14881

```
14880 Возвращает m_videoSessionKHR
```

<a id="sym-1953758"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14883 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_videoSessionKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14883–14886

```
14885 Возвращает std::move( m_videoSessionKHR )
```

<a id="sym-1953759"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator VULKAN_HPP_NAMESPACE::VideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14888 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::operator VULKAN_HPP_NAMESPACE::VideoSessionKHR() const
```

Границы Ctags · строки 14888–14891

```
14890 Возвращает m_videoSessionKHR
```

<a id="sym-1953760"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14893 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::clear()
```

Границы Ctags · строки 14893–14905

```
14895 Если ( m_videoSessionKHR )
14897   Вызывает getDispatcher()->vkDestroyVideoSessionKHR( static_cast<VkDevice>( m_device ), static_cast<VkVideoSessionKHR>( m_videoSessionKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
14901 Записывает в m_device значение nullptr
14902 Записывает в m_videoSessionKHR значение nullptr
14903 Записывает в m_allocator значение nullptr
14904 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953761"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14907 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::release()
```

AST · строки 14907–14913

```
14909 Записывает в m_device значение nullptr
14910 Записывает в m_allocator значение nullptr
14911 Записывает в m_dispatcher значение nullptr
14912 Возвращает exchange( m_videoSessionKHR, nullptr )
```

<a id="sym-1953762"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14915 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getDevice() const
```

AST · строки 14915–14918

```
14917 Возвращает m_device
```

<a id="sym-1953763"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14920 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getDispatcher() const
```

AST · строки 14920–14924

```
14922 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
14923 Возвращает m_dispatcher
```

<a id="sym-1953764"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14926 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::swap(VideoSessionKHR & rhs)
```

AST · строки 14926–14932

```
14928 Вызывает std::swap( m_device, rhs.m_device )
14929 Вызывает std::swap( m_videoSessionKHR, rhs.m_videoSessionKHR )
14930 Вызывает std::swap( m_allocator, rhs.m_allocator )
14931 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953765"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14938 · prototype

```
VULKAN_HPP_NODISCARD typename ResultValueType<std::vector<VideoSessionMemoryRequirementsKHR>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::getMemoryRequirements() const
```

Комментарий исходника

```
wrapper function for command vkGetVideoSessionMemoryRequirementsKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetVideoSessionMemoryRequirementsKHR.html
```

<a id="sym-1953766"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::bindMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14942 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionKHR::bindMemory(ArrayProxy<const BindVideoSessionMemoryInfoKHR> const & bindSessionMemoryInfos) const
```

Комментарий исходника

```
wrapper function for command vkBindVideoSessionMemoryKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkBindVideoSessionMemoryKHR.html
```

<a id="sym-1953767"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14969 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR(Device const & device,VideoSessionParametersCreateInfoKHR const & createInfo,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14969–14974

```
14973 Записывает в *this значение device.createVideoSessionParametersKHR( createInfo, allocator )
```

<a id="sym-1953768"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14977 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR(Device const & device,VkVideoSessionParametersKHR videoSessionParameters,Optional<const AllocationCallbacks> allocator=nullptr)
```

AST · строки 14977–14985

```
14980 Инициализирует — : m_device( device ) , m_videoSessionParametersKHR( videoSessionParameters ) , m_allocator( static_cast<const AllocationCallbacks *>( allocator ) ) , m_dispatcher( device.getDispatcher() )
14984 Пустое тело функции.
```

<a id="sym-1953769"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14987 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR(std::nullptr_t)
```

AST · строки 14987–14987

```
14987 Пустое тело функции.
```

<a id="sym-1953770"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::~VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14989 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::~VideoSessionParametersKHR()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14989–14992

```
14991 Вызывает clear()
```

<a id="sym-1953771"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14994 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR()
```

Явное объявление · строки 14994–14994

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953772"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14995 · prototype

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR(VideoSessionParametersKHR const &)
```

Явное объявление · строки 14995–14995

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1953773"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 14997 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::VideoSessionParametersKHR(VideoSessionParametersKHR && rhs)
```

AST · строки 14997–15003

```
14998 Инициализирует — : m_device( exchange( rhs.m_device, {} ) ) , m_videoSessionParametersKHR( exchange( rhs.m_videoSessionParametersKHR, {} ) ) , m_allocator( exchange( rhs.m_allocator, {} ) ) , m_dispatcher( exchange( rhs.m_dispatcher, nullptr ) )
15002 Пустое тело функции.
```

<a id="sym-1953774"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15005 · prototype

```
VideoSessionParametersKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator =(VideoSessionParametersKHR const &)
```

Явное объявление · строки 15005–15005

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1953775"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15007 · function

```
VideoSessionParametersKHR & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator =(VideoSessionParametersKHR && rhs)
```

Границы Ctags · строки 15007–15017

```
15009 Если ( this != &rhs )
15011   Вызывает std::swap( m_device, rhs.m_device )
15012   Вызывает std::swap( m_videoSessionParametersKHR, rhs.m_videoSessionParametersKHR )
15013   Вызывает std::swap( m_allocator, rhs.m_allocator )
15014   Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
15016 Возвращает *this
```

<a id="sym-1953776"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15019 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersKHR const & VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator *() const
```

Границы Ctags · строки 15019–15022

```
15021 Возвращает m_videoSessionParametersKHR
```

<a id="sym-1953777"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15024 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersKHR const && VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator *() const
```

Возвращает результат std::move с аргументами  m_videoSessionParametersKHR . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15024–15027

```
15026 Возвращает std::move( m_videoSessionParametersKHR )
```

<a id="sym-1953778"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator VULKAN_HPP_NAMESPACE::VideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15029 · function

```
VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::operator VULKAN_HPP_NAMESPACE::VideoSessionParametersKHR() const
```

Границы Ctags · строки 15029–15032

```
15031 Возвращает m_videoSessionParametersKHR
```

<a id="sym-1953779"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::clear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15034 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::clear()
```

Границы Ctags · строки 15034–15046

```
15036 Если ( m_videoSessionParametersKHR )
15038   Вызывает getDispatcher()->vkDestroyVideoSessionParametersKHR( static_cast<VkDevice>( m_device ), static_cast<VkVideoSessionParametersKHR>( m_videoSessionParametersKHR ), reinterpret_cast<const VkAllocationCallbacks *>( m_allocator ) )
15042 Записывает в m_device значение nullptr
15043 Записывает в m_videoSessionParametersKHR значение nullptr
15044 Записывает в m_allocator значение nullptr
15045 Записывает в m_dispatcher значение nullptr
```

<a id="sym-1953780"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15048 · function

```
VULKAN_HPP_NAMESPACE::VideoSessionParametersKHR VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::release()
```

AST · строки 15048–15054

```
15050 Записывает в m_device значение nullptr
15051 Записывает в m_allocator значение nullptr
15052 Записывает в m_dispatcher значение nullptr
15053 Возвращает exchange( m_videoSessionParametersKHR, nullptr )
```

<a id="sym-1953781"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::getDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15056 · function

```
VULKAN_HPP_NAMESPACE::Device VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::getDevice() const
```

AST · строки 15056–15059

```
15058 Возвращает m_device
```

<a id="sym-1953782"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::getDispatcher

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15061 · function

```
detail::DeviceDispatcher const * VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::getDispatcher() const
```

AST · строки 15061–15065

```
15063 Вызывает VULKAN_HPP_ASSERT( m_dispatcher->getVkHeaderVersion() == VK_HEADER_VERSION )
15064 Возвращает m_dispatcher
```

<a id="sym-1953783"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15067 · function

```
void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::swap(VideoSessionParametersKHR & rhs)
```

AST · строки 15067–15073

```
15069 Вызывает std::swap( m_device, rhs.m_device )
15070 Вызывает std::swap( m_videoSessionParametersKHR, rhs.m_videoSessionParametersKHR )
15071 Вызывает std::swap( m_allocator, rhs.m_allocator )
15072 Вызывает std::swap( m_dispatcher, rhs.m_dispatcher )
```

<a id="sym-1953784"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::update

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15079 · prototype

```
ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::VideoSessionParametersKHR::update(const VideoSessionParametersUpdateInfoKHR & updateInfo) const
```

Комментарий исходника

```
wrapper function for command vkUpdateVideoSessionParametersKHR, see
https://registry.khronos.org/vulkan/specs/latest/man/html/vkUpdateVideoSessionParametersKHR.html
```

<a id="sym-1953785"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15097 · function

```
auto VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator <=>(T const & a,T const & b)
```

AST · строки 15097–15100

```
15099 Возвращает *a <=> *b
```

<a id="sym-1953786"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator <

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15103 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator <(T const & a,T const & b)
```

AST · строки 15103–15106

```
15105 Возвращает *a < *b
```

<a id="sym-1953787"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15110 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator ==(T const & a,T const & b)
```

AST · строки 15110–15113

```
15112 Возвращает *a == *b
```

<a id="sym-1953788"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15116 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator !=(T const & a,T const & b)
```

AST · строки 15116–15119

```
15118 Возвращает *a != *b
```

<a id="sym-1953789"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15122 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator ==(const T & v,std::nullptr_t)
```

AST · строки 15122–15125

```
15124 Возвращает !*v
```

<a id="sym-1953790"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15128 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator ==(std::nullptr_t,const T & v)
```

AST · строки 15128–15131

```
15130 Возвращает !*v
```

<a id="sym-1953791"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15134 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator !=(const T & v,std::nullptr_t)
```

AST · строки 15134–15137

```
15136 Возвращает *v
```

<a id="sym-1953792"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15140 · function

```
bool VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::operator !=(std::nullptr_t,const T & v)
```

AST · строки 15140–15143

```
15142 Возвращает *v
```

<a id="sym-1953793"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::createInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15153 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Instance>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::createInstance(InstanceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15153–15164

```
15156 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateInstance && "Function <vkCreateInstance> requires <VK_VERSION_1_0>" )
15158 Объявляет — VULKAN_HPP_NAMESPACE::Instance instance;
15159 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateInstance( reinterpret_cast<const VkInstanceCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkInstance *>( &instance ) ) );
15162 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Context::createInstance" )
15163 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Instance( *this, *reinterpret_cast<VkInstance *>( &instance ), allocator ) )
```

<a id="sym-1953794"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::enumeratePhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15167 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PhysicalDevice>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::enumeratePhysicalDevices() const
```

Границы Ctags · строки 15167–15195

```
15169 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumeratePhysicalDevices && "Function <vkEnumeratePhysicalDevices> requires <VK_VERSION_1_0>" )
15171 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::PhysicalDevice> physicalDevices;
15172 Объявляет — uint32_t physicalDeviceCount;
15173 Объявляет — Result result;
15174 Тело цикла — do
15176   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDevices( static_cast<VkInstance>( m_instance ), &physicalDeviceCount, nullptr ) )
15177   Если ( ( result == Result::eSuccess ) && physicalDeviceCount )
15179     Вызывает physicalDevices.resize( physicalDeviceCount )
15180     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDevices( static_cast<VkInstance>( m_instance ), &physicalDeviceCount, reinterpret_cast<VkPhysicalDevice *>( physicalDevices.data() ) ) )
15174 Условие продолжения — ( result == Result::eIncomplete )
15184 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::enumeratePhysicalDevices" )
15185 Объявляет — std::vector<PhysicalDevice> physicalDevicesRAII;
15186 Если ( result == Result::eSuccess )
15188   Вызывает physicalDevicesRAII.reserve( physicalDevices.size() )
15189   Перебор — for ( auto & physicalDevice : physicalDevices )
15191     Вызывает physicalDevicesRAII.emplace_back( *this, *reinterpret_cast<VkPhysicalDevice *>( &physicalDevice ) )
15194 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( physicalDevicesRAII ) )
```

<a id="sym-1953795"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15198 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceFeatures VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures() const
```

AST · строки 15198–15207

```
15200 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFeatures && "Function <vkGetPhysicalDeviceFeatures> requires <VK_VERSION_1_0>" )
15202 Объявляет — PhysicalDeviceFeatures features;
15203 Вызывает getDispatcher()->vkGetPhysicalDeviceFeatures( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceFeatures *>( &features ) )
15206 Возвращает features
```

<a id="sym-1953796"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15211 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE FormatProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties(Format format) const
```

AST · строки 15211–15220

```
15213 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFormatProperties && "Function <vkGetPhysicalDeviceFormatProperties> requires <VK_VERSION_1_0>" )
15215 Объявляет — FormatProperties formatProperties;
15216 Вызывает getDispatcher()->vkGetPhysicalDeviceFormatProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), reinterpret_cast<VkFormatProperties *>( &formatProperties ) )
15219 Возвращает formatProperties
```

<a id="sym-1953797"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15225 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ImageFormatProperties>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties(Format format,ImageType type,ImageTiling tiling,ImageUsageFlags usage,ImageCreateFlags flags) const
```

AST · строки 15225–15242

```
15227 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties && "Function <vkGetPhysicalDeviceImageFormatProperties> requires <VK_VERSION_1_0>" )
15230 Объявляет — ImageFormatProperties imageFormatProperties;
15231 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), static_cast<VkImageType>( type ), static_cast<VkImageTiling>( tiling ), static_cast<VkImageUsageFlags>( usage ), static_cast<VkImageCreateFlags>( flags ), reinterpret_cast<VkImageFormatProperties *>( &imageFormatProperties ) ) );
15239 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getImageFormatProperties" )
15241 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( imageFormatProperties ) )
```

<a id="sym-1953798"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15246 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties() const
```

AST · строки 15246–15255

```
15248 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceProperties && "Function <vkGetPhysicalDeviceProperties> requires <VK_VERSION_1_0>" )
15250 Объявляет — PhysicalDeviceProperties properties;
15251 Вызывает getDispatcher()->vkGetPhysicalDeviceProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceProperties *>( &properties ) )
15254 Возвращает properties
```

<a id="sym-1953799"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15259 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<QueueFamilyProperties> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties() const
```

Границы Ctags · строки 15259–15278

```
15261 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties && "Function <vkGetPhysicalDeviceQueueFamilyProperties> requires <VK_VERSION_1_0>" )
15264 Объявляет — std::vector<QueueFamilyProperties> queueFamilyProperties;
15265 Объявляет — uint32_t queueFamilyPropertyCount;
15266 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, nullptr )
15267 Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
15268 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, reinterpret_cast<VkQueueFamilyProperties *>( queueFamilyProperties.data() ) )
15272 Вызывает VULKAN_HPP_ASSERT( queueFamilyPropertyCount <= queueFamilyProperties.size() )
15273 Если ( queueFamilyPropertyCount < queueFamilyProperties.size() )
15275   Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
15277 Возвращает queueFamilyProperties
```

<a id="sym-1953800"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15282 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceMemoryProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties() const
```

AST · строки 15282–15291

```
15284 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceMemoryProperties && "Function <vkGetPhysicalDeviceMemoryProperties> requires <VK_VERSION_1_0>" )
15286 Объявляет — PhysicalDeviceMemoryProperties memoryProperties;
15287 Вызывает getDispatcher()->vkGetPhysicalDeviceMemoryProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceMemoryProperties *>( &memoryProperties ) )
15290 Возвращает memoryProperties
```

<a id="sym-1953801"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::getProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15294 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PFN_VoidFunction VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::getProcAddr(const std::string & name) const
```

AST · строки 15294–15301

```
15296 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetInstanceProcAddr && "Function <vkGetInstanceProcAddr> requires <VK_VERSION_1_0>" )
15298 Объявляет — PFN_vkVoidFunction result = getDispatcher()->vkGetInstanceProcAddr( static_cast<VkInstance>( m_instance ), name.c_str() );
15300 Возвращает result
```

<a id="sym-1953802"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15304 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PFN_VoidFunction VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getProcAddr(const std::string & name) const
```

AST · строки 15304–15311

```
15306 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceProcAddr && "Function <vkGetDeviceProcAddr> requires <VK_VERSION_1_0>" )
15308 Объявляет — PFN_vkVoidFunction result = getDispatcher()->vkGetDeviceProcAddr( static_cast<VkDevice>( m_device ), name.c_str() );
15310 Возвращает result
```

<a id="sym-1953803"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::createDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15315 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Device>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::createDevice(DeviceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15315–15327

```
15318 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDevice && "Function <vkCreateDevice> requires <VK_VERSION_1_0>" )
15320 Объявляет — VULKAN_HPP_NAMESPACE::Device device;
15321 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDevice( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkDeviceCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDevice *>( &device ) ) );
15325 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::createDevice" )
15326 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Device( *this, *reinterpret_cast<VkDevice *>( &device ), allocator ) )
```

<a id="sym-1953804"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::enumerateInstanceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15332 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<ExtensionProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::enumerateInstanceExtensionProperties(Optional<const std::string> layerName) const
```

AST · строки 15332–15358

```
15334 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumerateInstanceExtensionProperties && "Function <vkEnumerateInstanceExtensionProperties> requires <VK_VERSION_1_0>" )
15337 Объявляет — std::vector<ExtensionProperties> properties;
15338 Объявляет — uint32_t propertyCount;
15339 Объявляет — Result result;
15340 Тело цикла — do
15342   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateInstanceExtensionProperties( layerName ? layerName->c_str() : nullptr, &propertyCount, nullptr ) )
15344   Если ( ( result == Result::eSuccess ) && propertyCount )
15346     Вызывает properties.resize( propertyCount )
15347     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateInstanceExtensionProperties( layerName ? layerName->c_str() : nullptr, &propertyCount, reinterpret_cast<VkExtensionProperties *>( properties.data() ) ) )
15340 Условие продолжения — ( result == Result::eIncomplete )
15351 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Context::enumerateInstanceExtensionProperties" )
15352 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
15353 Если ( propertyCount < properties.size() )
15355   Вызывает properties.resize( propertyCount )
15357 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1953805"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15363 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<ExtensionProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceExtensionProperties(Optional<const std::string> layerName) const
```

AST · строки 15363–15391

```
15365 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumerateDeviceExtensionProperties && "Function <vkEnumerateDeviceExtensionProperties> requires <VK_VERSION_1_0>" )
15367 Объявляет — std::vector<ExtensionProperties> properties;
15368 Объявляет — uint32_t propertyCount;
15369 Объявляет — Result result;
15370 Тело цикла — do
15372   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateDeviceExtensionProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), layerName ? layerName->c_str() : nullptr, &propertyCount, nullptr ) )
15374   Если ( ( result == Result::eSuccess ) && propertyCount )
15376     Вызывает properties.resize( propertyCount )
15377     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateDeviceExtensionProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), layerName ? layerName->c_str() : nullptr, &propertyCount, reinterpret_cast<VkExtensionProperties *>( properties.data() ) ) )
15370 Условие продолжения — ( result == Result::eIncomplete )
15384 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::enumerateDeviceExtensionProperties" )
15385 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
15386 Если ( propertyCount < properties.size() )
15388   Вызывает properties.resize( propertyCount )
15390 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1953806"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::enumerateInstanceLayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15395 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<LayerProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::enumerateInstanceLayerProperties() const
```

Границы Ctags · строки 15395–15419

```
15397 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumerateInstanceLayerProperties && "Function <vkEnumerateInstanceLayerProperties> requires <VK_VERSION_1_0>" )
15399 Объявляет — std::vector<LayerProperties> properties;
15400 Объявляет — uint32_t propertyCount;
15401 Объявляет — Result result;
15402 Тело цикла — do
15404   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateInstanceLayerProperties( &propertyCount, nullptr ) )
15405   Если ( ( result == Result::eSuccess ) && propertyCount )
15407     Вызывает properties.resize( propertyCount )
15408     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateInstanceLayerProperties( &propertyCount, reinterpret_cast<VkLayerProperties *>( properties.data() ) ) )
15402 Условие продолжения — ( result == Result::eIncomplete )
15412 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Context::enumerateInstanceLayerProperties" )
15413 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
15414 Если ( propertyCount < properties.size() )
15416   Вызывает properties.resize( propertyCount )
15418 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1953807"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceLayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15423 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<LayerProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::enumerateDeviceLayerProperties() const
```

Границы Ctags · строки 15423–15448

```
15425 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumerateDeviceLayerProperties && "Function <vkEnumerateDeviceLayerProperties> requires <VK_VERSION_1_0>" )
15427 Объявляет — std::vector<LayerProperties> properties;
15428 Объявляет — uint32_t propertyCount;
15429 Объявляет — Result result;
15430 Тело цикла — do
15432   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateDeviceLayerProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, nullptr ) )
15434   Если ( ( result == Result::eSuccess ) && propertyCount )
15436     Вызывает properties.resize( propertyCount )
15437     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumerateDeviceLayerProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), &propertyCount, reinterpret_cast<VkLayerProperties *>( properties.data() ) ) )
15430 Условие продолжения — ( result == Result::eIncomplete )
15441 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::enumerateDeviceLayerProperties" )
15442 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
15443 Если ( propertyCount < properties.size() )
15445   Вызывает properties.resize( propertyCount )
15447 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( properties ) )
```

<a id="sym-1953808"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15451 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Queue VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue(uint32_t queueFamilyIndex,uint32_t queueIndex) const
```

AST · строки 15451–15459

```
15453 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceQueue && "Function <vkGetDeviceQueue> requires <VK_VERSION_1_0>" )
15455 Объявляет — VULKAN_HPP_NAMESPACE::Queue queue;
15456 Вызывает getDispatcher()->vkGetDeviceQueue( static_cast<VkDevice>( m_device ), queueFamilyIndex, queueIndex, reinterpret_cast<VkQueue *>( &queue ) )
15458 Возвращает Queue( *this, *reinterpret_cast<VkQueue *>( &queue ) )
```

<a id="sym-1953809"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::submit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15462 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::submit(ArrayProxy<const SubmitInfo> const & submits,VULKAN_HPP_NAMESPACE::Fence fence) const
```

AST · строки 15462–15472

```
15465 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueSubmit && "Function <vkQueueSubmit> requires <VK_VERSION_1_0>" )
15467 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueueSubmit( static_cast<VkQueue>( m_queue ), submits.size(), reinterpret_cast<const VkSubmitInfo *>( submits.data() ), static_cast<VkFence>( fence ) ) );
15469 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::submit" )
15471 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953810"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::waitIdle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15475 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::waitIdle() const
```

AST · строки 15475–15483

```
15477 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueWaitIdle && "Function <vkQueueWaitIdle> requires <VK_VERSION_1_0>" )
15479 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueueWaitIdle( static_cast<VkQueue>( m_queue ) ) );
15480 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::waitIdle" )
15482 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953811"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitIdle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15486 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitIdle() const
```

AST · строки 15486–15494

```
15488 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkDeviceWaitIdle && "Function <vkDeviceWaitIdle> requires <VK_VERSION_1_0>" )
15490 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkDeviceWaitIdle( static_cast<VkDevice>( m_device ) ) );
15491 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::waitIdle" )
15493 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953812"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15498 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DeviceMemory>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateMemory(MemoryAllocateInfo const & allocateInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15498–15510

```
15501 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAllocateMemory && "Function <vkAllocateMemory> requires <VK_VERSION_1_0>" )
15503 Объявляет — VULKAN_HPP_NAMESPACE::DeviceMemory memory;
15504 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAllocateMemory( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryAllocateInfo *>( &allocateInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDeviceMemory *>( &memory ) ) );
15508 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::allocateMemory" )
15509 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DeviceMemory( *this, *reinterpret_cast<VkDeviceMemory *>( &memory ), allocator ) )
```

<a id="sym-1953813"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::mapMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15514 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::mapMemory(DeviceSize offset,DeviceSize size,MemoryMapFlags flags) const
```

AST · строки 15514–15528

```
15516 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkMapMemory && "Function <vkMapMemory> requires <VK_VERSION_1_0>" )
15518 Объявляет — void * pData;
15519 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkMapMemory( static_cast<VkDevice>( m_device ), static_cast<VkDeviceMemory>( m_deviceMemory ), static_cast<VkDeviceSize>( offset ), static_cast<VkDeviceSize>( size ), static_cast<VkMemoryMapFlags>( flags ), &pData ) );
15525 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DeviceMemory::mapMemory" )
15527 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pData ) )
```

<a id="sym-1953814"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::unmapMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15531 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::unmapMemory() const
```

Границы Ctags · строки 15531–15536

```
15533 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUnmapMemory && "Function <vkUnmapMemory> requires <VK_VERSION_1_0>" )
15535 Вызывает getDispatcher()->vkUnmapMemory( static_cast<VkDevice>( m_device ), static_cast<VkDeviceMemory>( m_deviceMemory ) )
```

<a id="sym-1953815"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::flushMappedMemoryRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15539 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::flushMappedMemoryRanges(ArrayProxy<const MappedMemoryRange> const & memoryRanges) const
```

AST · строки 15539–15548

```
15541 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkFlushMappedMemoryRanges && "Function <vkFlushMappedMemoryRanges> requires <VK_VERSION_1_0>" )
15543 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkFlushMappedMemoryRanges( static_cast<VkDevice>( m_device ), memoryRanges.size(), reinterpret_cast<const VkMappedMemoryRange *>( memoryRanges.data() ) ) );
15545 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::flushMappedMemoryRanges" )
15547 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953816"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::invalidateMappedMemoryRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15553 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::invalidateMappedMemoryRanges(ArrayProxy<const MappedMemoryRange> const & memoryRanges) const
```

AST · строки 15553–15562

```
15555 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkInvalidateMappedMemoryRanges && "Function <vkInvalidateMappedMemoryRanges> requires <VK_VERSION_1_0>" )
15557 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkInvalidateMappedMemoryRanges( static_cast<VkDevice>( m_device ), memoryRanges.size(), reinterpret_cast<const VkMappedMemoryRange *>( memoryRanges.data() ) ) );
15559 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::invalidateMappedMemoryRanges" )
15561 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953817"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getCommitment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15565 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceSize VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DeviceMemory::getCommitment() const
```

AST · строки 15565–15574

```
15567 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceMemoryCommitment && "Function <vkGetDeviceMemoryCommitment> requires <VK_VERSION_1_0>" )
15569 Объявляет — DeviceSize committedMemoryInBytes;
15570 Вызывает getDispatcher()->vkGetDeviceMemoryCommitment( static_cast<VkDevice>( m_device ), static_cast<VkDeviceMemory>( m_deviceMemory ), reinterpret_cast<VkDeviceSize *>( &committedMemoryInBytes ) )
15573 Возвращает committedMemoryInBytes
```

<a id="sym-1953818"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::bindMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15577 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::bindMemory(VULKAN_HPP_NAMESPACE::DeviceMemory memory,DeviceSize memoryOffset) const
```

AST · строки 15577–15588

```
15579 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindBufferMemory && "Function <vkBindBufferMemory> requires <VK_VERSION_1_0>" )
15581 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindBufferMemory( static_cast<VkDevice>( m_device ), static_cast<VkBuffer>( m_buffer ), static_cast<VkDeviceMemory>( memory ), static_cast<VkDeviceSize>( memoryOffset ) ) );
15585 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Buffer::bindMemory" )
15587 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953819"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::bindMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15591 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::bindMemory(VULKAN_HPP_NAMESPACE::DeviceMemory memory,DeviceSize memoryOffset) const
```

AST · строки 15591–15602

```
15593 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindImageMemory && "Function <vkBindImageMemory> requires <VK_VERSION_1_0>" )
15595 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindImageMemory( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), static_cast<VkDeviceMemory>( memory ), static_cast<VkDeviceSize>( memoryOffset ) ) );
15599 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Image::bindMemory" )
15601 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953820"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15606 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Buffer::getMemoryRequirements() const
```

AST · строки 15606–15615

```
15608 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferMemoryRequirements && "Function <vkGetBufferMemoryRequirements> requires <VK_VERSION_1_0>" )
15610 Объявляет — MemoryRequirements memoryRequirements;
15611 Вызывает getDispatcher()->vkGetBufferMemoryRequirements( static_cast<VkDevice>( m_device ), static_cast<VkBuffer>( m_buffer ), reinterpret_cast<VkMemoryRequirements *>( &memoryRequirements ) )
15614 Возвращает memoryRequirements
```

<a id="sym-1953821"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15619 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getMemoryRequirements() const
```

AST · строки 15619–15628

```
15621 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageMemoryRequirements && "Function <vkGetImageMemoryRequirements> requires <VK_VERSION_1_0>" )
15623 Объявляет — MemoryRequirements memoryRequirements;
15624 Вызывает getDispatcher()->vkGetImageMemoryRequirements( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<VkMemoryRequirements *>( &memoryRequirements ) )
15627 Возвращает memoryRequirements
```

<a id="sym-1953822"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSparseMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15632 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageMemoryRequirements> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSparseMemoryRequirements() const
```

Границы Ctags · строки 15632–15652

```
15634 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSparseMemoryRequirements && "Function <vkGetImageSparseMemoryRequirements> requires <VK_VERSION_1_0>" )
15636 Объявляет — std::vector<SparseImageMemoryRequirements> sparseMemoryRequirements;
15637 Объявляет — uint32_t sparseMemoryRequirementCount;
15638 Вызывает getDispatcher()->vkGetImageSparseMemoryRequirements( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), &sparseMemoryRequirementCount, nullptr )
15640 Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
15641 Вызывает getDispatcher()->vkGetImageSparseMemoryRequirements( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), &sparseMemoryRequirementCount, reinterpret_cast<VkSparseImageMemoryRequirements *>( sparseMemoryRequirements.data() ) )
15646 Вызывает VULKAN_HPP_ASSERT( sparseMemoryRequirementCount <= sparseMemoryRequirements.size() )
15647 Если ( sparseMemoryRequirementCount < sparseMemoryRequirements.size() )
15649   Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
15651 Возвращает sparseMemoryRequirements
```

<a id="sym-1953823"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15656 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageFormatProperties> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties(Format format,ImageType type,SampleCountFlagBits samples,ImageUsageFlags usage,ImageTiling tiling) const
```

Границы Ctags · строки 15656–15688

```
15659 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties && "Function <vkGetPhysicalDeviceSparseImageFormatProperties> requires <VK_VERSION_1_0>" )
15662 Объявляет — std::vector<SparseImageFormatProperties> properties;
15663 Объявляет — uint32_t propertyCount;
15664 Вызывает getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), static_cast<VkImageType>( type ), static_cast<VkSampleCountFlagBits>( samples ), static_cast<VkImageUsageFlags>( usage ), static_cast<VkImageTiling>( tiling ), &propertyCount, nullptr )
15672 Вызывает properties.resize( propertyCount )
15673 Вызывает getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), static_cast<VkImageType>( type ), static_cast<VkSampleCountFlagBits>( samples ), static_cast<VkImageUsageFlags>( usage ), static_cast<VkImageTiling>( tiling ), &propertyCount, reinterpret_cast<VkSparseImageFormatProperties *>( properties.data() ) )
15682 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
15683 Если ( propertyCount < properties.size() )
15685   Вызывает properties.resize( propertyCount )
15687 Возвращает properties
```

<a id="sym-1953824"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::bindSparse

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15691 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::bindSparse(ArrayProxy<const BindSparseInfo> const & bindInfo,VULKAN_HPP_NAMESPACE::Fence fence) const
```

AST · строки 15691–15701

```
15694 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueBindSparse && "Function <vkQueueBindSparse> requires <VK_VERSION_1_0>" )
15696 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueueBindSparse( static_cast<VkQueue>( m_queue ), bindInfo.size(), reinterpret_cast<const VkBindSparseInfo *>( bindInfo.data() ), static_cast<VkFence>( fence ) ) );
15698 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::bindSparse" )
15700 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953825"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15705 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Fence>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFence(FenceCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15705–15716

```
15707 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateFence && "Function <vkCreateFence> requires <VK_VERSION_1_0>" )
15709 Объявляет — VULKAN_HPP_NAMESPACE::Fence fence;
15710 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateFence( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkFenceCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkFence *>( &fence ) ) );
15714 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createFence" )
15715 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Fence( *this, *reinterpret_cast<VkFence *>( &fence ), allocator ) )
```

<a id="sym-1953826"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::resetFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15719 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::resetFences(ArrayProxy<const VULKAN_HPP_NAMESPACE::Fence> const & fences) const
```

AST · строки 15719–15728

```
15721 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetFences && "Function <vkResetFences> requires <VK_VERSION_1_0>" )
15723 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkResetFences( static_cast<VkDevice>( m_device ), fences.size(), reinterpret_cast<const VkFence *>( fences.data() ) ) );
15725 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::resetFences" )
15727 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953827"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15731 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Fence::getStatus() const
```

AST · строки 15731–15739

```
15733 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetFenceStatus && "Function <vkGetFenceStatus> requires <VK_VERSION_1_0>" )
15735 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetFenceStatus( static_cast<VkDevice>( m_device ), static_cast<VkFence>( m_fence ) ) );
15736 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Fence::getStatus", { Result::eSuccess, Result::eNotReady } )
15738 Возвращает static_cast<Result>( result )
```

<a id="sym-1953828"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitForFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15742 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitForFences(ArrayProxy<const VULKAN_HPP_NAMESPACE::Fence> const & fences,Bool32 waitAll,uint64_t timeout) const
```

AST · строки 15742–15753

```
15746 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWaitForFences && "Function <vkWaitForFences> requires <VK_VERSION_1_0>" )
15748 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWaitForFences( static_cast<VkDevice>( m_device ), fences.size(), reinterpret_cast<const VkFence *>( fences.data() ), static_cast<VkBool32>( waitAll ), timeout ) );
15750 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::waitForFences", { Result::eSuccess, Result::eTimeout } )
15752 Возвращает static_cast<Result>( result )
```

<a id="sym-1953829"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15757 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Semaphore>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSemaphore(SemaphoreCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15757–15769

```
15760 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSemaphore && "Function <vkCreateSemaphore> requires <VK_VERSION_1_0>" )
15762 Объявляет — VULKAN_HPP_NAMESPACE::Semaphore semaphore;
15763 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSemaphore( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSemaphore *>( &semaphore ) ) );
15767 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSemaphore" )
15768 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Semaphore( *this, *reinterpret_cast<VkSemaphore *>( &semaphore ), allocator ) )
```

<a id="sym-1953830"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15773 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<QueryPool>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createQueryPool(QueryPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15773–15785

```
15776 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateQueryPool && "Function <vkCreateQueryPool> requires <VK_VERSION_1_0>" )
15778 Объявляет — VULKAN_HPP_NAMESPACE::QueryPool queryPool;
15779 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateQueryPool( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkQueryPoolCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkQueryPool *>( &queryPool ) ) );
15783 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createQueryPool" )
15784 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, QueryPool( *this, *reinterpret_cast<VkQueryPool *>( &queryPool ), allocator ) )
```

<a id="sym-1953831"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15790 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<std::vector<DataType>> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getResults(uint32_t firstQuery,uint32_t queryCount,size_t dataSize,DeviceSize stride,QueryResultFlags flags) const
```

AST · строки 15790–15807

```
15792 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetQueryPoolResults && "Function <vkGetQueryPoolResults> requires <VK_VERSION_1_0>" )
15794 Вызывает VULKAN_HPP_ASSERT( dataSize % sizeof( DataType ) == 0 )
15795 Объявляет — std::vector<DataType> data( dataSize / sizeof( DataType ) );
15796 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetQueryPoolResults( static_cast<VkDevice>( m_device ), static_cast<VkQueryPool>( m_queryPool ), firstQuery, queryCount, data.size() * sizeof( DataType ), reinterpret_cast<void *>( data.data() ), static_cast<VkDeviceSize>( stride ), static_cast<VkQueryResultFlags>( flags ) ) );
15804 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::QueryPool::getResults", { Result::eSuccess, Result::eNotReady } )
15806 Возвращает ResultValue<std::vector<DataType>>( result, std::move( data ) )
```

<a id="sym-1953832"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getResult

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15812 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ResultValue<DataType> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::getResult(uint32_t firstQuery,uint32_t queryCount,DeviceSize stride,QueryResultFlags flags) const
```

AST · строки 15812–15828

```
15814 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetQueryPoolResults && "Function <vkGetQueryPoolResults> requires <VK_VERSION_1_0>" )
15816 Объявляет — DataType data;
15817 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetQueryPoolResults( static_cast<VkDevice>( m_device ), static_cast<VkQueryPool>( m_queryPool ), firstQuery, queryCount, sizeof( DataType ), reinterpret_cast<void *>( &data ), static_cast<VkDeviceSize>( stride ), static_cast<VkQueryResultFlags>( flags ) ) );
15825 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::QueryPool::getResult", { Result::eSuccess, Result::eNotReady } )
15827 Возвращает ResultValue<DataType>( result, std::move( data ) )
```

<a id="sym-1953833"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15832 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Buffer>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBuffer(BufferCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15832–15843

```
15834 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateBuffer && "Function <vkCreateBuffer> requires <VK_VERSION_1_0>" )
15836 Объявляет — VULKAN_HPP_NAMESPACE::Buffer buffer;
15837 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateBuffer( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkBuffer *>( &buffer ) ) );
15841 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createBuffer" )
15842 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Buffer( *this, *reinterpret_cast<VkBuffer *>( &buffer ), allocator ) )
```

<a id="sym-1953834"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15847 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Image>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImage(ImageCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15847–15858

```
15849 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateImage && "Function <vkCreateImage> requires <VK_VERSION_1_0>" )
15851 Объявляет — VULKAN_HPP_NAMESPACE::Image image;
15852 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateImage( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkImage *>( &image ) ) );
15856 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createImage" )
15857 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Image( *this, *reinterpret_cast<VkImage *>( &image ), allocator ) )
```

<a id="sym-1953835"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15861 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE SubresourceLayout VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Image::getSubresourceLayout(const ImageSubresource & subresource) const
```

AST · строки 15861–15872

```
15863 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSubresourceLayout && "Function <vkGetImageSubresourceLayout> requires <VK_VERSION_1_0>" )
15865 Объявляет — SubresourceLayout layout;
15866 Вызывает getDispatcher()->vkGetImageSubresourceLayout( static_cast<VkDevice>( m_device ), static_cast<VkImage>( m_image ), reinterpret_cast<const VkImageSubresource *>( &subresource ), reinterpret_cast<VkSubresourceLayout *>( &layout ) )
15871 Возвращает layout
```

<a id="sym-1953836"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15876 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ImageView>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createImageView(ImageViewCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15876–15888

```
15879 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateImageView && "Function <vkCreateImageView> requires <VK_VERSION_1_0>" )
15881 Объявляет — VULKAN_HPP_NAMESPACE::ImageView view;
15882 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateImageView( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageViewCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkImageView *>( &view ) ) );
15886 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createImageView" )
15887 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, ImageView( *this, *reinterpret_cast<VkImageView *>( &view ), allocator ) )
```

<a id="sym-1953837"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15892 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<CommandPool>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createCommandPool(CommandPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 15892–15904

```
15895 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateCommandPool && "Function <vkCreateCommandPool> requires <VK_VERSION_1_0>" )
15897 Объявляет — VULKAN_HPP_NAMESPACE::CommandPool commandPool;
15898 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateCommandPool( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCommandPoolCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkCommandPool *>( &commandPool ) ) );
15902 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createCommandPool" )
15903 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, CommandPool( *this, *reinterpret_cast<VkCommandPool *>( &commandPool ), allocator ) )
```

<a id="sym-1953838"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15907 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::reset(CommandPoolResetFlags flags) const
```

AST · строки 15907–15916

```
15909 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetCommandPool && "Function <vkResetCommandPool> requires <VK_VERSION_1_0>" )
15911 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkResetCommandPool( static_cast<VkDevice>( m_device ), static_cast<VkCommandPool>( m_commandPool ), static_cast<VkCommandPoolResetFlags>( flags ) ) );
15913 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandPool::reset" )
15915 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953839"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15920 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<CommandBuffer>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateCommandBuffers(CommandBufferAllocateInfo const & allocateInfo) const
```

AST · строки 15920–15940

```
15922 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAllocateCommandBuffers && "Function <vkAllocateCommandBuffers> requires <VK_VERSION_1_0>" )
15924 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::CommandBuffer> commandBuffers( allocateInfo.commandBufferCount );
15925 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAllocateCommandBuffers( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkCommandBufferAllocateInfo *>( &allocateInfo ), reinterpret_cast<VkCommandBuffer *>( commandBuffers.data() ) ) );
15928 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::allocateCommandBuffers" )
15929 Объявляет — std::vector<CommandBuffer> commandBuffersRAII;
15930 Если ( result == Result::eSuccess )
15932   Вызывает commandBuffersRAII.reserve( commandBuffers.size() )
15933   Перебор — for ( auto & commandBuffer : commandBuffers )
15935     Вызывает commandBuffersRAII.emplace_back( *this, *reinterpret_cast<VkCommandBuffer *>( &commandBuffer ), static_cast<VkCommandPool>( allocateInfo.commandPool ) )
15939 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( commandBuffersRAII ) )
```

<a id="sym-1953840"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::begin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15943 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::begin(const CommandBufferBeginInfo & beginInfo) const
```

AST · строки 15943–15952

```
15945 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBeginCommandBuffer && "Function <vkBeginCommandBuffer> requires <VK_VERSION_1_0>" )
15947 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBeginCommandBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCommandBufferBeginInfo *>( &beginInfo ) ) );
15949 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandBuffer::begin" )
15951 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953841"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15955 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::end() const
```

AST · строки 15955–15963

```
15957 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEndCommandBuffer && "Function <vkEndCommandBuffer> requires <VK_VERSION_1_0>" )
15959 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkEndCommandBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ) ) );
15960 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandBuffer::end" )
15962 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953842"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15966 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::reset(CommandBufferResetFlags flags) const
```

AST · строки 15966–15975

```
15968 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetCommandBuffer && "Function <vkResetCommandBuffer> requires <VK_VERSION_1_0>" )
15970 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkResetCommandBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCommandBufferResetFlags>( flags ) ) );
15972 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::CommandBuffer::reset" )
15974 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953843"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15978 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer(VULKAN_HPP_NAMESPACE::Buffer srcBuffer,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,ArrayProxy<const BufferCopy> const & regions) const
```

Границы Ctags · строки 15978–15989

```
15982 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyBuffer && "Function <vkCmdCopyBuffer> requires <VK_VERSION_1_0>" )
15984 Вызывает getDispatcher()->vkCmdCopyBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( srcBuffer ), static_cast<VkBuffer>( dstBuffer ), regions.size(), reinterpret_cast<const VkBufferCopy *>( regions.data() ) )
```

<a id="sym-1953844"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 15992 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageCopy> const & regions) const
```

AST · строки 15992–16007

```
15998 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyImage && "Function <vkCmdCopyImage> requires <VK_VERSION_1_0>" )
16000 Вызывает getDispatcher()->vkCmdCopyImage( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImage>( srcImage ), static_cast<VkImageLayout>( srcImageLayout ), static_cast<VkImage>( dstImage ), static_cast<VkImageLayout>( dstImageLayout ), regions.size(), reinterpret_cast<const VkImageCopy *>( regions.data() ) )
```

<a id="sym-1953845"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16010 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage(VULKAN_HPP_NAMESPACE::Buffer srcBuffer,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const BufferImageCopy> const & regions) const
```

AST · строки 16010–16023

```
16015 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyBufferToImage && "Function <vkCmdCopyBufferToImage> requires <VK_VERSION_1_0>" )
16017 Вызывает getDispatcher()->vkCmdCopyBufferToImage( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( srcBuffer ), static_cast<VkImage>( dstImage ), static_cast<VkImageLayout>( dstImageLayout ), regions.size(), reinterpret_cast<const VkBufferImageCopy *>( regions.data() ) )
```

<a id="sym-1953846"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16026 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,ArrayProxy<const BufferImageCopy> const & regions) const
```

AST · строки 16026–16039

```
16031 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyImageToBuffer && "Function <vkCmdCopyImageToBuffer> requires <VK_VERSION_1_0>" )
16033 Вызывает getDispatcher()->vkCmdCopyImageToBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImage>( srcImage ), static_cast<VkImageLayout>( srcImageLayout ), static_cast<VkBuffer>( dstBuffer ), regions.size(), reinterpret_cast<const VkBufferImageCopy *>( regions.data() ) )
```

<a id="sym-1953847"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updateBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16043 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::updateBuffer(VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,ArrayProxy<const DataType> const & data) const
```

Границы Ctags · строки 16043–16054

```
16047 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdUpdateBuffer && "Function <vkCmdUpdateBuffer> requires <VK_VERSION_1_0>" )
16049 Вызывает getDispatcher()->vkCmdUpdateBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( dstBuffer ), static_cast<VkDeviceSize>( dstOffset ), data.size() * sizeof( DataType ), reinterpret_cast<const void *>( data.data() ) )
```

<a id="sym-1953848"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::fillBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16058 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::fillBuffer(VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,DeviceSize size,uint32_t data) const
```

AST · строки 16058–16067

```
16060 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdFillBuffer && "Function <vkCmdFillBuffer> requires <VK_VERSION_1_0>" )
16062 Вызывает getDispatcher()->vkCmdFillBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( dstBuffer ), static_cast<VkDeviceSize>( dstOffset ), static_cast<VkDeviceSize>( size ), data )
```

<a id="sym-1953849"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16070 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier(PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,DependencyFlags dependencyFlags,ArrayProxy<const MemoryBarrier> const & memoryBarriers,ArrayProxy<const BufferMemoryBarrier> const & bufferMemoryBarriers,ArrayProxy<const ImageMemoryBarrier> const & imageMemoryBarriers) const
```

AST · строки 16070–16089

```
16077 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPipelineBarrier && "Function <vkCmdPipelineBarrier> requires <VK_VERSION_1_0>" )
16079 Вызывает getDispatcher()->vkCmdPipelineBarrier( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineStageFlags>( srcStageMask ), static_cast<VkPipelineStageFlags>( dstStageMask ), static_cast<VkDependencyFlags>( dependencyFlags ), memoryBarriers.size(), reinterpret_cast<const VkMemoryBarrier *>( memoryBarriers.data() ), bufferMemoryBarriers.size(), reinterpret_cast<const VkBufferMemoryBarrier *>( bufferMemoryBarriers.data() ), imageMemoryBarriers.size(), reinterpret_cast<const VkImageMemoryBarrier *>( imageMemoryBarriers.data() ) )
```

<a id="sym-1953850"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16093 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginQuery(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query,QueryControlFlags flags) const
```

AST · строки 16093–16099

```
16095 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginQuery && "Function <vkCmdBeginQuery> requires <VK_VERSION_1_0>" )
16097 Вызывает getDispatcher()->vkCmdBeginQuery( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkQueryPool>( queryPool ), query, static_cast<VkQueryControlFlags>( flags ) )
```

<a id="sym-1953851"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16102 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endQuery(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

Границы Ctags · строки 16102–16107

```
16104 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndQuery && "Function <vkCmdEndQuery> requires <VK_VERSION_1_0>" )
16106 Вызывает getDispatcher()->vkCmdEndQuery( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkQueryPool>( queryPool ), query )
```

<a id="sym-1953852"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16111 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetQueryPool(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery,uint32_t queryCount) const
```

AST · строки 16111–16116

```
16113 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResetQueryPool && "Function <vkCmdResetQueryPool> requires <VK_VERSION_1_0>" )
16115 Вызывает getDispatcher()->vkCmdResetQueryPool( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkQueryPool>( queryPool ), firstQuery, queryCount )
```

<a id="sym-1953853"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16120 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp(PipelineStageFlagBits pipelineStage,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

AST · строки 16120–16126

```
16122 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteTimestamp && "Function <vkCmdWriteTimestamp> requires <VK_VERSION_1_0>" )
16124 Вызывает getDispatcher()->vkCmdWriteTimestamp( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineStageFlagBits>( pipelineStage ), static_cast<VkQueryPool>( queryPool ), query )
```

<a id="sym-1953854"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyQueryPoolResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16129 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyQueryPoolResults(VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t firstQuery,uint32_t queryCount,VULKAN_HPP_NAMESPACE::Buffer dstBuffer,DeviceSize dstOffset,DeviceSize stride,QueryResultFlags flags) const
```

AST · строки 16129–16147

```
16137 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyQueryPoolResults && "Function <vkCmdCopyQueryPoolResults> requires <VK_VERSION_1_0>" )
16139 Вызывает getDispatcher()->vkCmdCopyQueryPoolResults( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkQueryPool>( queryPool ), firstQuery, queryCount, static_cast<VkBuffer>( dstBuffer ), static_cast<VkDeviceSize>( dstOffset ), static_cast<VkDeviceSize>( stride ), static_cast<VkQueryResultFlags>( flags ) )
```

<a id="sym-1953855"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16151 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::executeCommands(ArrayProxy<const VULKAN_HPP_NAMESPACE::CommandBuffer> const & commandBuffers) const
```

AST · строки 16151–16157

```
16153 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdExecuteCommands && "Function <vkCmdExecuteCommands> requires <VK_VERSION_1_0>" )
16155 Вызывает getDispatcher()->vkCmdExecuteCommands( static_cast<VkCommandBuffer>( m_commandBuffer ), commandBuffers.size(), reinterpret_cast<const VkCommandBuffer *>( commandBuffers.data() ) )
```

<a id="sym-1953856"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16161 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Event>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createEvent(EventCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16161–16172

```
16163 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateEvent && "Function <vkCreateEvent> requires <VK_VERSION_1_0>" )
16165 Объявляет — VULKAN_HPP_NAMESPACE::Event event;
16166 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateEvent( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkEventCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkEvent *>( &event ) ) );
16170 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createEvent" )
16171 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Event( *this, *reinterpret_cast<VkEvent *>( &event ), allocator ) )
```

<a id="sym-1953857"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16175 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::getStatus() const
```

AST · строки 16175–16183

```
16177 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetEventStatus && "Function <vkGetEventStatus> requires <VK_VERSION_1_0>" )
16179 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetEventStatus( static_cast<VkDevice>( m_device ), static_cast<VkEvent>( m_event ) ) );
16180 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Event::getStatus", { Result::eEventSet, Result::eEventReset } )
16182 Возвращает static_cast<Result>( result )
```

<a id="sym-1953858"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::set

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16186 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::set() const
```

AST · строки 16186–16194

```
16188 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetEvent && "Function <vkSetEvent> requires <VK_VERSION_1_0>" )
16190 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetEvent( static_cast<VkDevice>( m_device ), static_cast<VkEvent>( m_event ) ) );
16191 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Event::set" )
16193 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953859"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16197 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Event::reset() const
```

AST · строки 16197–16205

```
16199 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetEvent && "Function <vkResetEvent> requires <VK_VERSION_1_0>" )
16201 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkResetEvent( static_cast<VkDevice>( m_device ), static_cast<VkEvent>( m_event ) ) );
16202 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Event::reset" )
16204 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953860"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16209 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<BufferView>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createBufferView(BufferViewCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16209–16221

```
16212 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateBufferView && "Function <vkCreateBufferView> requires <VK_VERSION_1_0>" )
16214 Объявляет — VULKAN_HPP_NAMESPACE::BufferView view;
16215 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateBufferView( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferViewCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkBufferView *>( &view ) ) );
16219 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createBufferView" )
16220 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, BufferView( *this, *reinterpret_cast<VkBufferView *>( &view ), allocator ) )
```

<a id="sym-1953861"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16225 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ShaderModule>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createShaderModule(ShaderModuleCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16225–16238

```
16228 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateShaderModule && "Function <vkCreateShaderModule> requires <VK_VERSION_1_0>" )
16230 Объявляет — VULKAN_HPP_NAMESPACE::ShaderModule shaderModule;
16231 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateShaderModule( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkShaderModuleCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkShaderModule *>( &shaderModule ) ) );
16235 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createShaderModule" )
16236 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, ShaderModule( *this, *reinterpret_cast<VkShaderModule *>( &shaderModule ), allocator ) )
```

<a id="sym-1953862"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16242 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PipelineCache>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineCache(PipelineCacheCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16242–16255

```
16245 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreatePipelineCache && "Function <vkCreatePipelineCache> requires <VK_VERSION_1_0>" )
16247 Объявляет — VULKAN_HPP_NAMESPACE::PipelineCache pipelineCache;
16248 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreatePipelineCache( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineCacheCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipelineCache *>( &pipelineCache ) ) );
16252 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createPipelineCache" )
16253 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, PipelineCache( *this, *reinterpret_cast<VkPipelineCache *>( &pipelineCache ), allocator ) )
```

<a id="sym-1953863"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16258 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<uint8_t>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::getData() const
```

Границы Ctags · строки 16258–16283

```
16260 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPipelineCacheData && "Function <vkGetPipelineCacheData> requires <VK_VERSION_1_0>" )
16262 Объявляет — std::vector<uint8_t> data;
16263 Объявляет — size_t dataSize;
16264 Объявляет — Result result;
16265 Тело цикла — do
16267   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineCacheData( static_cast<VkDevice>( m_device ), static_cast<VkPipelineCache>( m_pipelineCache ), &dataSize, nullptr ) )
16269   Если ( ( result == Result::eSuccess ) && dataSize )
16271     Вызывает data.resize( dataSize )
16272     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPipelineCacheData( static_cast<VkDevice>( m_device ), static_cast<VkPipelineCache>( m_pipelineCache ), &dataSize, reinterpret_cast<void *>( data.data() ) ) )
16265 Условие продолжения — ( result == Result::eIncomplete )
16276 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PipelineCache::getData" )
16277 Вызывает VULKAN_HPP_ASSERT( dataSize <= data.size() )
16278 Если ( dataSize < data.size() )
16280   Вызывает data.resize( dataSize )
16282 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( data ) )
```

<a id="sym-1953864"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::merge

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16286 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PipelineCache::merge(ArrayProxy<const VULKAN_HPP_NAMESPACE::PipelineCache> const & srcCaches) const
```

AST · строки 16286–16297

```
16288 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkMergePipelineCaches && "Function <vkMergePipelineCaches> requires <VK_VERSION_1_0>" )
16290 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkMergePipelineCaches( static_cast<VkDevice>( m_device ), static_cast<VkPipelineCache>( m_pipelineCache ), srcCaches.size(), reinterpret_cast<const VkPipelineCache *>( srcCaches.data() ) ) );
16294 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PipelineCache::merge" )
16296 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953865"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16301 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipelines(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<ComputePipelineCreateInfo> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16301–16327

```
16305 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateComputePipelines && "Function <vkCreateComputePipelines> requires <VK_VERSION_1_0>" )
16307 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Pipeline> pipelines( createInfos.size() );
16308 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateComputePipelines( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, createInfos.size(), reinterpret_cast<const VkComputePipelineCreateInfo *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( pipelines.data() ) ) );
16315 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createComputePipelines", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
16317 Объявляет — std::vector<Pipeline> pipelinesRAII;
16318 Если ( result == Result::eSuccess )
16320   Вызывает pipelinesRAII.reserve( pipelines.size() )
16321   Перебор — for ( auto & pipeline : pipelines )
16323     Вызывает pipelinesRAII.emplace_back( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result )
16326 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelinesRAII ) )
```

<a id="sym-1953866"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16331 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createComputePipeline(Optional<const PipelineCache> const & pipelineCache,ComputePipelineCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16331–16347

```
16335 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateComputePipelines && "Function <vkCreateComputePipelines> requires <VK_VERSION_1_0>" )
16337 Объявляет — VULKAN_HPP_NAMESPACE::Pipeline pipeline;
16338 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateComputePipelines( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, 1, reinterpret_cast<const VkComputePipelineCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( &pipeline ) ) );
16344 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createComputePipeline", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
16346 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Pipeline( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result ) )
```

<a id="sym-1953867"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16351 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PipelineLayout>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPipelineLayout(PipelineLayoutCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16351–16364

```
16354 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreatePipelineLayout && "Function <vkCreatePipelineLayout> requires <VK_VERSION_1_0>" )
16356 Объявляет — VULKAN_HPP_NAMESPACE::PipelineLayout pipelineLayout;
16357 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreatePipelineLayout( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPipelineLayoutCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipelineLayout *>( &pipelineLayout ) ) );
16361 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createPipelineLayout" )
16362 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, PipelineLayout( *this, *reinterpret_cast<VkPipelineLayout *>( &pipelineLayout ), allocator ) )
```

<a id="sym-1953868"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16368 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Sampler>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSampler(SamplerCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16368–16379

```
16370 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSampler && "Function <vkCreateSampler> requires <VK_VERSION_1_0>" )
16372 Объявляет — VULKAN_HPP_NAMESPACE::Sampler sampler;
16373 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSampler( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSamplerCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSampler *>( &sampler ) ) );
16377 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSampler" )
16378 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Sampler( *this, *reinterpret_cast<VkSampler *>( &sampler ), allocator ) )
```

<a id="sym-1953869"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16383 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DescriptorSetLayout>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorSetLayout(DescriptorSetLayoutCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16383–16397

```
16386 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDescriptorSetLayout && "Function <vkCreateDescriptorSetLayout> requires <VK_VERSION_1_0>" )
16388 Объявляет — VULKAN_HPP_NAMESPACE::DescriptorSetLayout setLayout;
16389 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDescriptorSetLayout( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetLayoutCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDescriptorSetLayout *>( &setLayout ) ) );
16394 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDescriptorSetLayout" )
16395 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DescriptorSetLayout( *this, *reinterpret_cast<VkDescriptorSetLayout *>( &setLayout ), allocator ) )
```

<a id="sym-1953870"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16401 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DescriptorPool>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorPool(DescriptorPoolCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16401–16414

```
16404 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDescriptorPool && "Function <vkCreateDescriptorPool> requires <VK_VERSION_1_0>" )
16406 Объявляет — VULKAN_HPP_NAMESPACE::DescriptorPool descriptorPool;
16407 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDescriptorPool( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorPoolCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDescriptorPool *>( &descriptorPool ) ) );
16411 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDescriptorPool" )
16412 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DescriptorPool( *this, *reinterpret_cast<VkDescriptorPool *>( &descriptorPool ), allocator ) )
```

<a id="sym-1953871"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16417 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorPool::reset(DescriptorPoolResetFlags flags) const
```

AST · строки 16417–16426

```
16419 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetDescriptorPool && "Function <vkResetDescriptorPool> requires <VK_VERSION_1_0>" )
16421 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkResetDescriptorPool( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorPool>( m_descriptorPool ), static_cast<VkDescriptorPoolResetFlags>( flags ) ) );
16423 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::DescriptorPool::reset" )
16425 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953872"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16430 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<DescriptorSet>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::allocateDescriptorSets(DescriptorSetAllocateInfo const & allocateInfo) const
```

AST · строки 16430–16450

```
16432 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkAllocateDescriptorSets && "Function <vkAllocateDescriptorSets> requires <VK_VERSION_1_0>" )
16434 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::DescriptorSet> descriptorSets( allocateInfo.descriptorSetCount );
16435 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkAllocateDescriptorSets( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetAllocateInfo *>( &allocateInfo ), reinterpret_cast<VkDescriptorSet *>( descriptorSets.data() ) ) );
16438 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::allocateDescriptorSets" )
16439 Объявляет — std::vector<DescriptorSet> descriptorSetsRAII;
16440 Если ( result == Result::eSuccess )
16442   Вызывает descriptorSetsRAII.reserve( descriptorSets.size() )
16443   Перебор — for ( auto & descriptorSet : descriptorSets )
16445     Вызывает descriptorSetsRAII.emplace_back( *this, *reinterpret_cast<VkDescriptorSet *>( &descriptorSet ), static_cast<VkDescriptorPool>( allocateInfo.descriptorPool ) )
16449 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( descriptorSetsRAII ) )
```

<a id="sym-1953873"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::updateDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16453 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::updateDescriptorSets(ArrayProxy<const WriteDescriptorSet> const & descriptorWrites,ArrayProxy<const CopyDescriptorSet> const & descriptorCopies) const
```

Границы Ctags · строки 16453–16463

```
16456 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUpdateDescriptorSets && "Function <vkUpdateDescriptorSets> requires <VK_VERSION_1_0>" )
16458 Вызывает getDispatcher()->vkUpdateDescriptorSets( static_cast<VkDevice>( m_device ), descriptorWrites.size(), reinterpret_cast<const VkWriteDescriptorSet *>( descriptorWrites.data() ), descriptorCopies.size(), reinterpret_cast<const VkCopyDescriptorSet *>( descriptorCopies.data() ) )
```

<a id="sym-1953874"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16466 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindPipeline(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::Pipeline pipeline) const
```

Границы Ctags · строки 16466–16472

```
16468 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindPipeline && "Function <vkCmdBindPipeline> requires <VK_VERSION_1_0>" )
16470 Вызывает getDispatcher()->vkCmdBindPipeline( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipeline>( pipeline ) )
```

<a id="sym-1953875"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16475 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindDescriptorSets(PipelineBindPoint pipelineBindPoint,VULKAN_HPP_NAMESPACE::PipelineLayout layout,uint32_t firstSet,ArrayProxy<const VULKAN_HPP_NAMESPACE::DescriptorSet> const & descriptorSets,ArrayProxy<const uint32_t> const & dynamicOffsets) const
```

AST · строки 16475–16491

```
16481 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindDescriptorSets && "Function <vkCmdBindDescriptorSets> requires <VK_VERSION_1_0>" )
16483 Вызывает getDispatcher()->vkCmdBindDescriptorSets( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineBindPoint>( pipelineBindPoint ), static_cast<VkPipelineLayout>( layout ), firstSet, descriptorSets.size(), reinterpret_cast<const VkDescriptorSet *>( descriptorSets.data() ), dynamicOffsets.size(), dynamicOffsets.data() )
```

<a id="sym-1953876"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearColorImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16494 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearColorImage(VULKAN_HPP_NAMESPACE::Image image,ImageLayout imageLayout,const ClearColorValue & color,ArrayProxy<const ImageSubresourceRange> const & ranges) const
```

AST · строки 16494–16507

```
16499 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdClearColorImage && "Function <vkCmdClearColorImage> requires <VK_VERSION_1_0>" )
16501 Вызывает getDispatcher()->vkCmdClearColorImage( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImage>( image ), static_cast<VkImageLayout>( imageLayout ), reinterpret_cast<const VkClearColorValue *>( &color ), ranges.size(), reinterpret_cast<const VkImageSubresourceRange *>( ranges.data() ) )
```

<a id="sym-1953877"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16510 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatch(uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

Границы Ctags · строки 16510–16515

```
16512 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatch && "Function <vkCmdDispatch> requires <VK_VERSION_1_0>" )
16514 Вызывает getDispatcher()->vkCmdDispatch( static_cast<VkCommandBuffer>( m_commandBuffer ), groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1953878"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16518 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchIndirect(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset) const
```

Границы Ctags · строки 16518–16524

```
16520 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchIndirect && "Function <vkCmdDispatchIndirect> requires <VK_VERSION_1_0>" )
16522 Вызывает getDispatcher()->vkCmdDispatchIndirect( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ) )
```

<a id="sym-1953879"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16527 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent(VULKAN_HPP_NAMESPACE::Event event,PipelineStageFlags stageMask) const
```

Границы Ctags · строки 16527–16533

```
16529 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetEvent && "Function <vkCmdSetEvent> requires <VK_VERSION_1_0>" )
16531 Вызывает getDispatcher()->vkCmdSetEvent( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkEvent>( event ), static_cast<VkPipelineStageFlags>( stageMask ) )
```

<a id="sym-1953880"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16536 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetEvent(VULKAN_HPP_NAMESPACE::Event event,PipelineStageFlags stageMask) const
```

Границы Ctags · строки 16536–16542

```
16538 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResetEvent && "Function <vkCmdResetEvent> requires <VK_VERSION_1_0>" )
16540 Вызывает getDispatcher()->vkCmdResetEvent( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkEvent>( event ), static_cast<VkPipelineStageFlags>( stageMask ) )
```

<a id="sym-1953881"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16545 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents(ArrayProxy<const VULKAN_HPP_NAMESPACE::Event> const & events,PipelineStageFlags srcStageMask,PipelineStageFlags dstStageMask,ArrayProxy<const MemoryBarrier> const & memoryBarriers,ArrayProxy<const BufferMemoryBarrier> const & bufferMemoryBarriers,ArrayProxy<const ImageMemoryBarrier> const & imageMemoryBarriers) const
```

AST · строки 16545–16565

```
16552 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWaitEvents && "Function <vkCmdWaitEvents> requires <VK_VERSION_1_0>" )
16554 Вызывает getDispatcher()->vkCmdWaitEvents( static_cast<VkCommandBuffer>( m_commandBuffer ), events.size(), reinterpret_cast<const VkEvent *>( events.data() ), static_cast<VkPipelineStageFlags>( srcStageMask ), static_cast<VkPipelineStageFlags>( dstStageMask ), memoryBarriers.size(), reinterpret_cast<const VkMemoryBarrier *>( memoryBarriers.data() ), bufferMemoryBarriers.size(), reinterpret_cast<const VkBufferMemoryBarrier *>( bufferMemoryBarriers.data() ), imageMemoryBarriers.size(), reinterpret_cast<const VkImageMemoryBarrier *>( imageMemoryBarriers.data() ) )
```

<a id="sym-1953882"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16569 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pushConstants(VULKAN_HPP_NAMESPACE::PipelineLayout layout,ShaderStageFlags stageFlags,uint32_t offset,ArrayProxy<const ValuesType> const & values) const
```

AST · строки 16569–16582

```
16574 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPushConstants && "Function <vkCmdPushConstants> requires <VK_VERSION_1_0>" )
16576 Вызывает getDispatcher()->vkCmdPushConstants( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineLayout>( layout ), static_cast<VkShaderStageFlags>( stageFlags ), offset, values.size() * sizeof( ValuesType ), reinterpret_cast<const void *>( values.data() ) )
```

<a id="sym-1953883"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16586 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<Pipeline>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipelines(Optional<const PipelineCache> const & pipelineCache,ArrayProxy<GraphicsPipelineCreateInfo> const & createInfos,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16586–16612

```
16590 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateGraphicsPipelines && "Function <vkCreateGraphicsPipelines> requires <VK_VERSION_1_0>" )
16592 Объявляет — std::vector<VULKAN_HPP_NAMESPACE::Pipeline> pipelines( createInfos.size() );
16593 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateGraphicsPipelines( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, createInfos.size(), reinterpret_cast<const VkGraphicsPipelineCreateInfo *>( createInfos.data() ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( pipelines.data() ) ) );
16600 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createGraphicsPipelines", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
16602 Объявляет — std::vector<Pipeline> pipelinesRAII;
16603 Если ( result == Result::eSuccess )
16605   Вызывает pipelinesRAII.reserve( pipelines.size() )
16606   Перебор — for ( auto & pipeline : pipelines )
16608     Вызывает pipelinesRAII.emplace_back( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result )
16611 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pipelinesRAII ) )
```

<a id="sym-1953884"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16616 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Pipeline>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createGraphicsPipeline(Optional<const PipelineCache> const & pipelineCache,GraphicsPipelineCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16616–16632

```
16620 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateGraphicsPipelines && "Function <vkCreateGraphicsPipelines> requires <VK_VERSION_1_0>" )
16622 Объявляет — VULKAN_HPP_NAMESPACE::Pipeline pipeline;
16623 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateGraphicsPipelines( static_cast<VkDevice>( m_device ), pipelineCache ? static_cast<VkPipelineCache>( **pipelineCache ) : 0, 1, reinterpret_cast<const VkGraphicsPipelineCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPipeline *>( &pipeline ) ) );
16629 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createGraphicsPipeline", { Result::eSuccess, Result::ePipelineCompileRequiredEXT } )
16631 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Pipeline( *this, *reinterpret_cast<VkPipeline *>( &pipeline ), allocator, result ) )
```

<a id="sym-1953885"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16636 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<Framebuffer>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createFramebuffer(FramebufferCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16636–16648

```
16639 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateFramebuffer && "Function <vkCreateFramebuffer> requires <VK_VERSION_1_0>" )
16641 Объявляет — VULKAN_HPP_NAMESPACE::Framebuffer framebuffer;
16642 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateFramebuffer( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkFramebufferCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkFramebuffer *>( &framebuffer ) ) );
16646 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createFramebuffer" )
16647 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, Framebuffer( *this, *reinterpret_cast<VkFramebuffer *>( &framebuffer ), allocator ) )
```

<a id="sym-1953886"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16652 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<RenderPass>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass(RenderPassCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 16652–16664

```
16655 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRenderPass && "Function <vkCreateRenderPass> requires <VK_VERSION_1_0>" )
16657 Объявляет — VULKAN_HPP_NAMESPACE::RenderPass renderPass;
16658 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRenderPass( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkRenderPassCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkRenderPass *>( &renderPass ) ) );
16662 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRenderPass" )
16663 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, RenderPass( *this, *reinterpret_cast<VkRenderPass *>( &renderPass ), allocator ) )
```

<a id="sym-1953887"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getRenderAreaGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16667 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Extent2D VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::RenderPass::getRenderAreaGranularity() const
```

AST · строки 16667–16676

```
16669 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetRenderAreaGranularity && "Function <vkGetRenderAreaGranularity> requires <VK_VERSION_1_0>" )
16671 Объявляет — Extent2D granularity;
16672 Вызывает getDispatcher()->vkGetRenderAreaGranularity( static_cast<VkDevice>( m_device ), static_cast<VkRenderPass>( m_renderPass ), reinterpret_cast<VkExtent2D *>( &granularity ) )
16675 Возвращает granularity
```

<a id="sym-1953888"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16679 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewport(uint32_t firstViewport,ArrayProxy<const Viewport> const & viewports) const
```

Границы Ctags · строки 16679–16685

```
16681 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewport && "Function <vkCmdSetViewport> requires <VK_VERSION_1_0>" )
16683 Вызывает getDispatcher()->vkCmdSetViewport( static_cast<VkCommandBuffer>( m_commandBuffer ), firstViewport, viewports.size(), reinterpret_cast<const VkViewport *>( viewports.data() ) )
```

<a id="sym-1953889"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16688 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissor(uint32_t firstScissor,ArrayProxy<const Rect2D> const & scissors) const
```

Границы Ctags · строки 16688–16694

```
16690 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetScissor && "Function <vkCmdSetScissor> requires <VK_VERSION_1_0>" )
16692 Вызывает getDispatcher()->vkCmdSetScissor( static_cast<VkCommandBuffer>( m_commandBuffer ), firstScissor, scissors.size(), reinterpret_cast<const VkRect2D *>( scissors.data() ) )
```

<a id="sym-1953890"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16697 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setLineWidth(float lineWidth) const
```

Границы Ctags · строки 16697–16702

```
16699 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetLineWidth && "Function <vkCmdSetLineWidth> requires <VK_VERSION_1_0>" )
16701 Вызывает getDispatcher()->vkCmdSetLineWidth( static_cast<VkCommandBuffer>( m_commandBuffer ), lineWidth )
```

<a id="sym-1953891"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16706 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBias(float depthBiasConstantFactor,float depthBiasClamp,float depthBiasSlopeFactor) const
```

AST · строки 16706–16711

```
16708 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBias && "Function <vkCmdSetDepthBias> requires <VK_VERSION_1_0>" )
16710 Вызывает getDispatcher()->vkCmdSetDepthBias( static_cast<VkCommandBuffer>( m_commandBuffer ), depthBiasConstantFactor, depthBiasClamp, depthBiasSlopeFactor )
```

<a id="sym-1953892"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setBlendConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16714 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setBlendConstants(const float blendConstants[4]) const
```

Границы Ctags · строки 16714–16719

```
16716 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetBlendConstants && "Function <vkCmdSetBlendConstants> requires <VK_VERSION_1_0>" )
16718 Вызывает getDispatcher()->vkCmdSetBlendConstants( static_cast<VkCommandBuffer>( m_commandBuffer ), blendConstants )
```

<a id="sym-1953893"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16722 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBounds(float minDepthBounds,float maxDepthBounds) const
```

Границы Ctags · строки 16722–16727

```
16724 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBounds && "Function <vkCmdSetDepthBounds> requires <VK_VERSION_1_0>" )
16726 Вызывает getDispatcher()->vkCmdSetDepthBounds( static_cast<VkCommandBuffer>( m_commandBuffer ), minDepthBounds, maxDepthBounds )
```

<a id="sym-1953894"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilCompareMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16730 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilCompareMask(StencilFaceFlags faceMask,uint32_t compareMask) const
```

Границы Ctags · строки 16730–16735

```
16732 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilCompareMask && "Function <vkCmdSetStencilCompareMask> requires <VK_VERSION_1_0>" )
16734 Вызывает getDispatcher()->vkCmdSetStencilCompareMask( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkStencilFaceFlags>( faceMask ), compareMask )
```

<a id="sym-1953895"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16738 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilWriteMask(StencilFaceFlags faceMask,uint32_t writeMask) const
```

Границы Ctags · строки 16738–16743

```
16740 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilWriteMask && "Function <vkCmdSetStencilWriteMask> requires <VK_VERSION_1_0>" )
16742 Вызывает getDispatcher()->vkCmdSetStencilWriteMask( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkStencilFaceFlags>( faceMask ), writeMask )
```

<a id="sym-1953896"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16746 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilReference(StencilFaceFlags faceMask,uint32_t reference) const
```

Границы Ctags · строки 16746–16751

```
16748 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilReference && "Function <vkCmdSetStencilReference> requires <VK_VERSION_1_0>" )
16750 Вызывает getDispatcher()->vkCmdSetStencilReference( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkStencilFaceFlags>( faceMask ), reference )
```

<a id="sym-1953897"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16755 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindIndexBuffer(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,IndexType indexType) const
```

AST · строки 16755–16763

```
16757 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindIndexBuffer && "Function <vkCmdBindIndexBuffer> requires <VK_VERSION_1_0>" )
16759 Вызывает getDispatcher()->vkCmdBindIndexBuffer( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkIndexType>( indexType ) )
```

<a id="sym-1953898"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16766 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets) const
```

AST · строки 16766–16785

```
16770 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindVertexBuffers && "Function <vkCmdBindVertexBuffers> requires <VK_VERSION_1_0>" )
16771 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
16772   Вызывает VULKAN_HPP_ASSERT( buffers.size() == offsets.size() )
16773   Ветка препроцессора — # else
16774     Если ( buffers.size() != offsets.size() )
16776       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers: buffers.size() != offsets.size()" );
16780 Вызывает getDispatcher()->vkCmdBindVertexBuffers( static_cast<VkCommandBuffer>( m_commandBuffer ), firstBinding, buffers.size(), reinterpret_cast<const VkBuffer *>( buffers.data() ), reinterpret_cast<const VkDeviceSize *>( offsets.data() ) )
```

<a id="sym-1953899"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::draw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16789 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::draw(uint32_t vertexCount,uint32_t instanceCount,uint32_t firstVertex,uint32_t firstInstance) const
```

AST · строки 16789–16794

```
16791 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDraw && "Function <vkCmdDraw> requires <VK_VERSION_1_0>" )
16793 Вызывает getDispatcher()->vkCmdDraw( static_cast<VkCommandBuffer>( m_commandBuffer ), vertexCount, instanceCount, firstVertex, firstInstance )
```

<a id="sym-1953900"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexed

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16797 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexed(uint32_t indexCount,uint32_t instanceCount,uint32_t firstIndex,int32_t vertexOffset,uint32_t firstInstance) const
```

Границы Ctags · строки 16797–16803

```
16800 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndexed && "Function <vkCmdDrawIndexed> requires <VK_VERSION_1_0>" )
16802 Вызывает getDispatcher()->vkCmdDrawIndexed( static_cast<VkCommandBuffer>( m_commandBuffer ), indexCount, instanceCount, firstIndex, vertexOffset, firstInstance )
```

<a id="sym-1953901"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16807 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirect(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 16807–16813

```
16809 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndirect && "Function <vkCmdDrawIndirect> requires <VK_VERSION_1_0>" )
16811 Вызывает getDispatcher()->vkCmdDrawIndirect( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), drawCount, stride )
```

<a id="sym-1953902"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16816 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirect(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 16816–16825

```
16821 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndexedIndirect && "Function <vkCmdDrawIndexedIndirect> requires <VK_VERSION_1_0>" )
16823 Вызывает getDispatcher()->vkCmdDrawIndexedIndirect( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), drawCount, stride )
```

<a id="sym-1953903"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16828 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageBlit> const & regions,Filter filter) const
```

AST · строки 16828–16845

```
16835 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBlitImage && "Function <vkCmdBlitImage> requires <VK_VERSION_1_0>" )
16837 Вызывает getDispatcher()->vkCmdBlitImage( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImage>( srcImage ), static_cast<VkImageLayout>( srcImageLayout ), static_cast<VkImage>( dstImage ), static_cast<VkImageLayout>( dstImageLayout ), regions.size(), reinterpret_cast<const VkImageBlit *>( regions.data() ), static_cast<VkFilter>( filter ) )
```

<a id="sym-1953904"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearDepthStencilImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16848 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearDepthStencilImage(VULKAN_HPP_NAMESPACE::Image image,ImageLayout imageLayout,const ClearDepthStencilValue & depthStencil,ArrayProxy<const ImageSubresourceRange> const & ranges) const
```

AST · строки 16848–16861

```
16853 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdClearDepthStencilImage && "Function <vkCmdClearDepthStencilImage> requires <VK_VERSION_1_0>" )
16855 Вызывает getDispatcher()->vkCmdClearDepthStencilImage( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImage>( image ), static_cast<VkImageLayout>( imageLayout ), reinterpret_cast<const VkClearDepthStencilValue *>( &depthStencil ), ranges.size(), reinterpret_cast<const VkImageSubresourceRange *>( ranges.data() ) )
```

<a id="sym-1953905"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16864 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::clearAttachments(ArrayProxy<const ClearAttachment> const & attachments,ArrayProxy<const ClearRect> const & rects) const
```

Границы Ctags · строки 16864–16874

```
16867 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdClearAttachments && "Function <vkCmdClearAttachments> requires <VK_VERSION_1_0>" )
16869 Вызывает getDispatcher()->vkCmdClearAttachments( static_cast<VkCommandBuffer>( m_commandBuffer ), attachments.size(), reinterpret_cast<const VkClearAttachment *>( attachments.data() ), rects.size(), reinterpret_cast<const VkClearRect *>( rects.data() ) )
```

<a id="sym-1953906"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16877 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage(VULKAN_HPP_NAMESPACE::Image srcImage,ImageLayout srcImageLayout,VULKAN_HPP_NAMESPACE::Image dstImage,ImageLayout dstImageLayout,ArrayProxy<const ImageResolve> const & regions) const
```

AST · строки 16877–16892

```
16883 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResolveImage && "Function <vkCmdResolveImage> requires <VK_VERSION_1_0>" )
16885 Вызывает getDispatcher()->vkCmdResolveImage( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkImage>( srcImage ), static_cast<VkImageLayout>( srcImageLayout ), static_cast<VkImage>( dstImage ), static_cast<VkImageLayout>( dstImageLayout ), regions.size(), reinterpret_cast<const VkImageResolve *>( regions.data() ) )
```

<a id="sym-1953907"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16895 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass(const RenderPassBeginInfo & renderPassBegin,SubpassContents contents) const
```

Границы Ctags · строки 16895–16902

```
16897 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginRenderPass && "Function <vkCmdBeginRenderPass> requires <VK_VERSION_1_0>" )
16899 Вызывает getDispatcher()->vkCmdBeginRenderPass( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderPassBeginInfo *>( &renderPassBegin ), static_cast<VkSubpassContents>( contents ) )
```

<a id="sym-1953908"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16905 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass(SubpassContents contents) const
```

Границы Ctags · строки 16905–16910

```
16907 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdNextSubpass && "Function <vkCmdNextSubpass> requires <VK_VERSION_1_0>" )
16909 Вызывает getDispatcher()->vkCmdNextSubpass( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkSubpassContents>( contents ) )
```

<a id="sym-1953909"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16913 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass() const
```

Границы Ctags · строки 16913–16918

```
16915 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRenderPass && "Function <vkCmdEndRenderPass> requires <VK_VERSION_1_0>" )
16917 Вызывает getDispatcher()->vkCmdEndRenderPass( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1953910"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::enumerateInstanceVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16923 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<uint32_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Context::enumerateInstanceVersion() const
```

Границы Ctags · строки 16923–16932

```
16925 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumerateInstanceVersion && "Function <vkEnumerateInstanceVersion> requires <VK_VERSION_1_1>" )
16927 Объявляет — uint32_t apiVersion;
16928 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkEnumerateInstanceVersion( &apiVersion ) );
16929 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Context::enumerateInstanceVersion" )
16931 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( apiVersion ) )
```

<a id="sym-1953911"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16935 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindBufferMemory2(ArrayProxy<const BindBufferMemoryInfo> const & bindInfos) const
```

AST · строки 16935–16944

```
16937 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindBufferMemory2 && "Function <vkBindBufferMemory2> requires <VK_KHR_bind_memory2> or <VK_VERSION_1_1>" )
16939 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindBufferMemory2( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindBufferMemoryInfo *>( bindInfos.data() ) ) );
16941 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindBufferMemory2" )
16943 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953912"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16947 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::bindImageMemory2(ArrayProxy<const BindImageMemoryInfo> const & bindInfos) const
```

AST · строки 16947–16956

```
16949 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkBindImageMemory2 && "Function <vkBindImageMemory2> requires <VK_KHR_bind_memory2> or <VK_VERSION_1_1>" )
16951 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkBindImageMemory2( static_cast<VkDevice>( m_device ), bindInfos.size(), reinterpret_cast<const VkBindImageMemoryInfo *>( bindInfos.data() ) ) );
16953 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::bindImageMemory2" )
16955 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953913"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16960 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PeerMemoryFeatureFlags VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getGroupPeerMemoryFeatures(uint32_t heapIndex,uint32_t localDeviceIndex,uint32_t remoteDeviceIndex) const
```

AST · строки 16960–16975

```
16964 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceGroupPeerMemoryFeatures && "Function <vkGetDeviceGroupPeerMemoryFeatures> requires <VK_KHR_device_group> or <VK_VERSION_1_1>" )
16967 Объявляет — PeerMemoryFeatureFlags peerMemoryFeatures;
16968 Вызывает getDispatcher()->vkGetDeviceGroupPeerMemoryFeatures( static_cast<VkDevice>( m_device ), heapIndex, localDeviceIndex, remoteDeviceIndex, reinterpret_cast<VkPeerMemoryFeatureFlags *>( &peerMemoryFeatures ) )
16974 Возвращает peerMemoryFeatures
```

<a id="sym-1953914"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16978 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDeviceMask(uint32_t deviceMask) const
```

Границы Ctags · строки 16978–16983

```
16980 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDeviceMask && "Function <vkCmdSetDeviceMask> requires <VK_KHR_device_group> or <VK_VERSION_1_1>" )
16982 Вызывает getDispatcher()->vkCmdSetDeviceMask( static_cast<VkCommandBuffer>( m_commandBuffer ), deviceMask )
```

<a id="sym-1953915"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::enumeratePhysicalDeviceGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 16988 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PhysicalDeviceGroupProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Instance::enumeratePhysicalDeviceGroups() const
```

AST · строки 16988–17016

```
16990 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkEnumeratePhysicalDeviceGroups && "Function <vkEnumeratePhysicalDeviceGroups> requires <VK_KHR_device_group_creation> or <VK_VERSION_1_1>" )
16993 Объявляет — std::vector<PhysicalDeviceGroupProperties> physicalDeviceGroupProperties;
16994 Объявляет — uint32_t physicalDeviceGroupCount;
16995 Объявляет — Result result;
16996 Тело цикла — do
16998   Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceGroups( static_cast<VkInstance>( m_instance ), &physicalDeviceGroupCount, nullptr ) )
17000   Если ( ( result == Result::eSuccess ) && physicalDeviceGroupCount )
17002     Вызывает physicalDeviceGroupProperties.resize( physicalDeviceGroupCount )
17003     Записывает в result значение static_cast<Result>( getDispatcher()->vkEnumeratePhysicalDeviceGroups( static_cast<VkInstance>( m_instance ), &physicalDeviceGroupCount, reinterpret_cast<VkPhysicalDeviceGroupProperties *>( physicalDeviceGroupProperties.data() ) ) )
16996 Условие продолжения — ( result == Result::eIncomplete )
17009 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Instance::enumeratePhysicalDeviceGroups" )
17010 Вызывает VULKAN_HPP_ASSERT( physicalDeviceGroupCount <= physicalDeviceGroupProperties.size() )
17011 Если ( physicalDeviceGroupCount < physicalDeviceGroupProperties.size() )
17013   Вызывает physicalDeviceGroupProperties.resize( physicalDeviceGroupCount )
17015 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( physicalDeviceGroupProperties ) )
```

<a id="sym-1953916"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17021 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2(const ImageMemoryRequirementsInfo2 & info) const
```

AST · строки 17021–17032

```
17023 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageMemoryRequirements2 && "Function <vkGetImageMemoryRequirements2> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
17026 Объявляет — MemoryRequirements2 memoryRequirements;
17027 Вызывает getDispatcher()->vkGetImageMemoryRequirements2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17031 Возвращает memoryRequirements
```

<a id="sym-1953917"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17038 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements2(const ImageMemoryRequirementsInfo2 & info) const
```

AST · строки 17038–17050

```
17040 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageMemoryRequirements2 && "Function <vkGetImageMemoryRequirements2> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
17043 Объявляет — StructureChain<X, Y, Z...> structureChain;
17044 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
17045 Вызывает getDispatcher()->vkGetImageMemoryRequirements2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17049 Возвращает structureChain
```

<a id="sym-1953918"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17055 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2(const BufferMemoryRequirementsInfo2 & info) const
```

AST · строки 17055–17066

```
17057 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferMemoryRequirements2 && "Function <vkGetBufferMemoryRequirements2> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
17060 Объявляет — MemoryRequirements2 memoryRequirements;
17061 Вызывает getDispatcher()->vkGetBufferMemoryRequirements2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17065 Возвращает memoryRequirements
```

<a id="sym-1953919"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17072 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements2(const BufferMemoryRequirementsInfo2 & info) const
```

AST · строки 17072–17084

```
17074 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferMemoryRequirements2 && "Function <vkGetBufferMemoryRequirements2> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
17077 Объявляет — StructureChain<X, Y, Z...> structureChain;
17078 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
17079 Вызывает getDispatcher()->vkGetBufferMemoryRequirements2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferMemoryRequirementsInfo2 *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17083 Возвращает structureChain
```

<a id="sym-1953920"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17089 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements2(const ImageSparseMemoryRequirementsInfo2 & info) const
```

AST · строки 17089–17110

```
17091 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetImageSparseMemoryRequirements2 && "Function <vkGetImageSparseMemoryRequirements2> requires <VK_KHR_get_memory_requirements2> or <VK_VERSION_1_1>" )
17094 Объявляет — std::vector<SparseImageMemoryRequirements2> sparseMemoryRequirements;
17095 Объявляет — uint32_t sparseMemoryRequirementCount;
17096 Вызывает getDispatcher()->vkGetImageSparseMemoryRequirements2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageSparseMemoryRequirementsInfo2 *>( &info ), &sparseMemoryRequirementCount, nullptr )
17098 Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
17099 Вызывает getDispatcher()->vkGetImageSparseMemoryRequirements2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkImageSparseMemoryRequirementsInfo2 *>( &info ), &sparseMemoryRequirementCount, reinterpret_cast<VkSparseImageMemoryRequirements2 *>( sparseMemoryRequirements.data() ) )
17104 Вызывает VULKAN_HPP_ASSERT( sparseMemoryRequirementCount <= sparseMemoryRequirements.size() )
17105 Если ( sparseMemoryRequirementCount < sparseMemoryRequirements.size() )
17107   Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
17109 Возвращает sparseMemoryRequirements
```

<a id="sym-1953921"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17114 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceFeatures2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2() const
```

AST · строки 17114–17124

```
17116 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFeatures2 && "Function <vkGetPhysicalDeviceFeatures2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17119 Объявляет — PhysicalDeviceFeatures2 features;
17120 Вызывает getDispatcher()->vkGetPhysicalDeviceFeatures2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceFeatures2 *>( &features ) )
17123 Возвращает features
```

<a id="sym-1953922"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17129 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFeatures2() const
```

Границы Ctags · строки 17129–17140

```
17131 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFeatures2 && "Function <vkGetPhysicalDeviceFeatures2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17134 Объявляет — StructureChain<X, Y, Z...> structureChain;
17135 Объявляет — PhysicalDeviceFeatures2 & features = structureChain.template get<PhysicalDeviceFeatures2>();
17136 Вызывает getDispatcher()->vkGetPhysicalDeviceFeatures2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceFeatures2 *>( &features ) )
17139 Возвращает structureChain
```

<a id="sym-1953923"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17144 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2() const
```

AST · строки 17144–17154

```
17146 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceProperties2 && "Function <vkGetPhysicalDeviceProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17149 Объявляет — PhysicalDeviceProperties2 properties;
17150 Вызывает getDispatcher()->vkGetPhysicalDeviceProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceProperties2 *>( &properties ) )
17153 Возвращает properties
```

<a id="sym-1953924"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17159 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getProperties2() const
```

Границы Ctags · строки 17159–17170

```
17161 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceProperties2 && "Function <vkGetPhysicalDeviceProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17164 Объявляет — StructureChain<X, Y, Z...> structureChain;
17165 Объявляет — PhysicalDeviceProperties2 & properties = structureChain.template get<PhysicalDeviceProperties2>();
17166 Вызывает getDispatcher()->vkGetPhysicalDeviceProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceProperties2 *>( &properties ) )
17169 Возвращает structureChain
```

<a id="sym-1953925"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17174 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE FormatProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2(Format format) const
```

AST · строки 17174–17184

```
17176 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFormatProperties2 && "Function <vkGetPhysicalDeviceFormatProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17179 Объявляет — FormatProperties2 formatProperties;
17180 Вызывает getDispatcher()->vkGetPhysicalDeviceFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), reinterpret_cast<VkFormatProperties2 *>( &formatProperties ) )
17183 Возвращает formatProperties
```

<a id="sym-1953926"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17189 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getFormatProperties2(Format format) const
```

Границы Ctags · строки 17189–17200

```
17191 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceFormatProperties2 && "Function <vkGetPhysicalDeviceFormatProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17194 Объявляет — StructureChain<X, Y, Z...> structureChain;
17195 Объявляет — FormatProperties2 & formatProperties = structureChain.template get<FormatProperties2>();
17196 Вызывает getDispatcher()->vkGetPhysicalDeviceFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), static_cast<VkFormat>( format ), reinterpret_cast<VkFormatProperties2 *>( &formatProperties ) )
17199 Возвращает structureChain
```

<a id="sym-1953927"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17204 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2(const PhysicalDeviceImageFormatInfo2 * pImageFormatInfo,ImageFormatProperties2 * pImageFormatProperties) const
```

AST · строки 17204–17213

```
17207 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2 && "Function <vkGetPhysicalDeviceImageFormatProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17209 Возвращает static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceImageFormatInfo2 *>( pImageFormatInfo ), reinterpret_cast<VkImageFormatProperties2 *>( pImageFormatProperties ) ) )
```

<a id="sym-1953928"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17218 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<ImageFormatProperties2>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

AST · строки 17218–17231

```
17220 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2 && "Function <vkGetPhysicalDeviceImageFormatProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17223 Объявляет — ImageFormatProperties2 imageFormatProperties;
17224 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceImageFormatInfo2 *>( &imageFormatInfo ), reinterpret_cast<VkImageFormatProperties2 *>( &imageFormatProperties ) ) );
17228 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getImageFormatProperties2" )
17230 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( imageFormatProperties ) )
```

<a id="sym-1953929"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17237 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<StructureChain<X,Y,Z...>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getImageFormatProperties2(const PhysicalDeviceImageFormatInfo2 & imageFormatInfo) const
```

AST · строки 17237–17251

```
17239 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2 && "Function <vkGetPhysicalDeviceImageFormatProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17242 Объявляет — StructureChain<X, Y, Z...> structureChain;
17243 Объявляет — ImageFormatProperties2 & imageFormatProperties = structureChain.template get<ImageFormatProperties2>();
17244 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceImageFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceImageFormatInfo2 *>( &imageFormatInfo ), reinterpret_cast<VkImageFormatProperties2 *>( &imageFormatProperties ) ) );
17248 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getImageFormatProperties2" )
17250 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( structureChain ) )
```

<a id="sym-1953930"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17255 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<QueueFamilyProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2() const
```

Границы Ctags · строки 17255–17274

```
17257 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2 && "Function <vkGetPhysicalDeviceQueueFamilyProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17260 Объявляет — std::vector<QueueFamilyProperties2> queueFamilyProperties;
17261 Объявляет — uint32_t queueFamilyPropertyCount;
17262 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, nullptr )
17263 Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
17264 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, reinterpret_cast<VkQueueFamilyProperties2 *>( queueFamilyProperties.data() ) )
17268 Вызывает VULKAN_HPP_ASSERT( queueFamilyPropertyCount <= queueFamilyProperties.size() )
17269 Если ( queueFamilyPropertyCount < queueFamilyProperties.size() )
17271   Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
17273 Возвращает queueFamilyProperties
```

<a id="sym-1953931"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17279 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<StructureChain> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getQueueFamilyProperties2() const
```

Границы Ctags · строки 17279–17308

```
17281 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2 && "Function <vkGetPhysicalDeviceQueueFamilyProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17284 Объявляет — std::vector<StructureChain> structureChains;
17285 Объявляет — std::vector<QueueFamilyProperties2> queueFamilyProperties;
17286 Объявляет — uint32_t queueFamilyPropertyCount;
17287 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, nullptr )
17288 Вызывает structureChains.resize( queueFamilyPropertyCount )
17289 Вызывает queueFamilyProperties.resize( queueFamilyPropertyCount )
17290 Цикл — for ( uint32_t i = 0; i < queueFamilyPropertyCount; i++ )
17292   Записывает в queueFamilyProperties[i].pNext значение structureChains[i].template get<QueueFamilyProperties2>().pNext
17294 Вызывает getDispatcher()->vkGetPhysicalDeviceQueueFamilyProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), &queueFamilyPropertyCount, reinterpret_cast<VkQueueFamilyProperties2 *>( queueFamilyProperties.data() ) )
17298 Вызывает VULKAN_HPP_ASSERT( queueFamilyPropertyCount <= queueFamilyProperties.size() )
17299 Если ( queueFamilyPropertyCount < queueFamilyProperties.size() )
17301   Вызывает structureChains.resize( queueFamilyPropertyCount )
17303 Цикл — for ( uint32_t i = 0; i < queueFamilyPropertyCount; i++ )
17305   Записывает в structureChains[i].template get<QueueFamilyProperties2>() значение queueFamilyProperties[i]
17307 Возвращает structureChains
```

<a id="sym-1953932"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17312 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE PhysicalDeviceMemoryProperties2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2() const
```

AST · строки 17312–17322

```
17314 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceMemoryProperties2 && "Function <vkGetPhysicalDeviceMemoryProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17317 Объявляет — PhysicalDeviceMemoryProperties2 memoryProperties;
17318 Вызывает getDispatcher()->vkGetPhysicalDeviceMemoryProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceMemoryProperties2 *>( &memoryProperties ) )
17321 Возвращает memoryProperties
```

<a id="sym-1953933"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17327 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getMemoryProperties2() const
```

Границы Ctags · строки 17327–17338

```
17329 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceMemoryProperties2 && "Function <vkGetPhysicalDeviceMemoryProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17332 Объявляет — StructureChain<X, Y, Z...> structureChain;
17333 Объявляет — PhysicalDeviceMemoryProperties2 & memoryProperties = structureChain.template get<PhysicalDeviceMemoryProperties2>();
17334 Вызывает getDispatcher()->vkGetPhysicalDeviceMemoryProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<VkPhysicalDeviceMemoryProperties2 *>( &memoryProperties ) )
17337 Возвращает structureChain
```

<a id="sym-1953934"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17343 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageFormatProperties2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getSparseImageFormatProperties2(const PhysicalDeviceSparseImageFormatInfo2 & formatInfo) const
```

AST · строки 17343–17366

```
17345 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties2 && "Function <vkGetPhysicalDeviceSparseImageFormatProperties2> requires <VK_KHR_get_physical_device_properties2> or <VK_VERSION_1_1>" )
17348 Объявляет — std::vector<SparseImageFormatProperties2> properties;
17349 Объявляет — uint32_t propertyCount;
17350 Вызывает getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSparseImageFormatInfo2 *>( &formatInfo ), &propertyCount, nullptr )
17354 Вызывает properties.resize( propertyCount )
17355 Вызывает getDispatcher()->vkGetPhysicalDeviceSparseImageFormatProperties2( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceSparseImageFormatInfo2 *>( &formatInfo ), &propertyCount, reinterpret_cast<VkSparseImageFormatProperties2 *>( properties.data() ) )
17360 Вызывает VULKAN_HPP_ASSERT( propertyCount <= properties.size() )
17361 Если ( propertyCount < properties.size() )
17363   Вызывает properties.resize( propertyCount )
17365 Возвращает properties
```

<a id="sym-1953935"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::trim

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17369 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandPool::trim(CommandPoolTrimFlags flags) const
```

Границы Ctags · строки 17369–17375

```
17371 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkTrimCommandPool && "Function <vkTrimCommandPool> requires <VK_KHR_maintenance1> or <VK_VERSION_1_1>" )
17373 Вызывает getDispatcher()->vkTrimCommandPool( static_cast<VkDevice>( m_device ), static_cast<VkCommandPool>( m_commandPool ), static_cast<VkCommandPoolTrimFlags>( flags ) )
```

<a id="sym-1953936"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17378 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Queue VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getQueue2(DeviceQueueInfo2 const & queueInfo) const
```

AST · строки 17378–17387

```
17380 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceQueue2 && "Function <vkGetDeviceQueue2> requires <VK_VERSION_1_1>" )
17382 Объявляет — VULKAN_HPP_NAMESPACE::Queue queue;
17383 Вызывает getDispatcher()->vkGetDeviceQueue2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceQueueInfo2 *>( &queueInfo ), reinterpret_cast<VkQueue *>( &queue ) )
17386 Возвращает Queue( *this, *reinterpret_cast<VkQueue *>( &queue ) )
```

<a id="sym-1953937"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17392 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalBufferProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalBufferProperties(const PhysicalDeviceExternalBufferInfo & externalBufferInfo) const
```

AST · строки 17392–17403

```
17394 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalBufferProperties && "Function <vkGetPhysicalDeviceExternalBufferProperties> requires <VK_KHR_external_memory_capabilities> or <VK_VERSION_1_1>" )
17397 Объявляет — ExternalBufferProperties externalBufferProperties;
17398 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalBufferProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalBufferInfo *>( &externalBufferInfo ), reinterpret_cast<VkExternalBufferProperties *>( &externalBufferProperties ) )
17402 Возвращает externalBufferProperties
```

<a id="sym-1953938"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFenceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17408 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalFenceProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalFenceProperties(const PhysicalDeviceExternalFenceInfo & externalFenceInfo) const
```

AST · строки 17408–17419

```
17410 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalFenceProperties && "Function <vkGetPhysicalDeviceExternalFenceProperties> requires <VK_KHR_external_fence_capabilities> or <VK_VERSION_1_1>" )
17413 Объявляет — ExternalFenceProperties externalFenceProperties;
17414 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalFenceProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalFenceInfo *>( &externalFenceInfo ), reinterpret_cast<VkExternalFenceProperties *>( &externalFenceProperties ) )
17418 Возвращает externalFenceProperties
```

<a id="sym-1953939"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17424 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE ExternalSemaphoreProperties VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getExternalSemaphoreProperties(const PhysicalDeviceExternalSemaphoreInfo & externalSemaphoreInfo) const
```

AST · строки 17424–17436

```
17426 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceExternalSemaphoreProperties && "Function <vkGetPhysicalDeviceExternalSemaphoreProperties> requires <VK_KHR_external_semaphore_capabilities> or <VK_VERSION_1_1>" )
17429 Объявляет — ExternalSemaphoreProperties externalSemaphoreProperties;
17430 Вызывает getDispatcher()->vkGetPhysicalDeviceExternalSemaphoreProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), reinterpret_cast<const VkPhysicalDeviceExternalSemaphoreInfo *>( &externalSemaphoreInfo ), reinterpret_cast<VkExternalSemaphoreProperties *>( &externalSemaphoreProperties ) )
17435 Возвращает externalSemaphoreProperties
```

<a id="sym-1953940"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17439 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::dispatchBase(uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

AST · строки 17439–17450

```
17446 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDispatchBase && "Function <vkCmdDispatchBase> requires <VK_KHR_device_group> or <VK_VERSION_1_1>" )
17448 Вызывает getDispatcher()->vkCmdDispatchBase( static_cast<VkCommandBuffer>( m_commandBuffer ), baseGroupX, baseGroupY, baseGroupZ, groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1953941"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17455 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<DescriptorUpdateTemplate>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createDescriptorUpdateTemplate(DescriptorUpdateTemplateCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 17455–17470

```
17458 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateDescriptorUpdateTemplate && "Function <vkCreateDescriptorUpdateTemplate> requires <VK_KHR_descriptor_update_template> or <VK_VERSION_1_1>" )
17461 Объявляет — VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate;
17462 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateDescriptorUpdateTemplate( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorUpdateTemplateCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkDescriptorUpdateTemplate *>( &descriptorUpdateTemplate ) ) );
17467 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createDescriptorUpdateTemplate" )
17468 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, DescriptorUpdateTemplate( *this, *reinterpret_cast<VkDescriptorUpdateTemplate *>( &descriptorUpdateTemplate ), allocator ) )
```

<a id="sym-1953942"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17475 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::DescriptorSet::updateWithTemplate(VULKAN_HPP_NAMESPACE::DescriptorUpdateTemplate descriptorUpdateTemplate,DataType const & data) const
```

Границы Ctags · строки 17475–17485

```
17478 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUpdateDescriptorSetWithTemplate && "Function <vkUpdateDescriptorSetWithTemplate> requires <VK_KHR_descriptor_update_template> or <VK_VERSION_1_1>" )
17481 Вызывает getDispatcher()->vkUpdateDescriptorSetWithTemplate( static_cast<VkDevice>( m_device ), static_cast<VkDescriptorSet>( m_descriptorSet ), static_cast<VkDescriptorUpdateTemplate>( descriptorUpdateTemplate ), reinterpret_cast<const void *>( &data ) )
```

<a id="sym-1953943"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17490 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DescriptorSetLayoutSupport VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport(const DescriptorSetLayoutCreateInfo & createInfo) const
```

AST · строки 17490–17501

```
17492 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutSupport && "Function <vkGetDescriptorSetLayoutSupport> requires <VK_KHR_maintenance3> or <VK_VERSION_1_1>" )
17495 Объявляет — DescriptorSetLayoutSupport support;
17496 Вызывает getDispatcher()->vkGetDescriptorSetLayoutSupport( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetLayoutCreateInfo *>( &createInfo ), reinterpret_cast<VkDescriptorSetLayoutSupport *>( &support ) )
17500 Возвращает support
```

<a id="sym-1953944"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17507 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getDescriptorSetLayoutSupport(const DescriptorSetLayoutCreateInfo & createInfo) const
```

AST · строки 17507–17519

```
17509 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDescriptorSetLayoutSupport && "Function <vkGetDescriptorSetLayoutSupport> requires <VK_KHR_maintenance3> or <VK_VERSION_1_1>" )
17512 Объявляет — StructureChain<X, Y, Z...> structureChain;
17513 Объявляет — DescriptorSetLayoutSupport & support = structureChain.template get<DescriptorSetLayoutSupport>();
17514 Вызывает getDispatcher()->vkGetDescriptorSetLayoutSupport( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDescriptorSetLayoutCreateInfo *>( &createInfo ), reinterpret_cast<VkDescriptorSetLayoutSupport *>( &support ) )
17518 Возвращает structureChain
```

<a id="sym-1953945"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17524 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<SamplerYcbcrConversion>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createSamplerYcbcrConversion(SamplerYcbcrConversionCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 17524–17539

```
17527 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateSamplerYcbcrConversion && "Function <vkCreateSamplerYcbcrConversion> requires <VK_KHR_sampler_ycbcr_conversion> or <VK_VERSION_1_1>" )
17530 Объявляет — VULKAN_HPP_NAMESPACE::SamplerYcbcrConversion ycbcrConversion;
17531 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateSamplerYcbcrConversion( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSamplerYcbcrConversionCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkSamplerYcbcrConversion *>( &ycbcrConversion ) ) );
17536 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createSamplerYcbcrConversion" )
17537 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, SamplerYcbcrConversion( *this, *reinterpret_cast<VkSamplerYcbcrConversion *>( &ycbcrConversion ), allocator ) )
```

<a id="sym-1953946"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17544 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::QueryPool::reset(uint32_t firstQuery,uint32_t queryCount) const
```

Границы Ctags · строки 17544–17549

```
17546 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkResetQueryPool && "Function <vkResetQueryPool> requires <VK_EXT_host_query_reset> or <VK_VERSION_1_2>" )
17548 Вызывает getDispatcher()->vkResetQueryPool( static_cast<VkDevice>( m_device ), static_cast<VkQueryPool>( m_queryPool ), firstQuery, queryCount )
```

<a id="sym-1953947"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17552 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<uint64_t>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Semaphore::getCounterValue() const
```

Границы Ctags · строки 17552–17563

```
17554 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetSemaphoreCounterValue && "Function <vkGetSemaphoreCounterValue> requires <VK_KHR_timeline_semaphore> or <VK_VERSION_1_2>" )
17557 Объявляет — uint64_t value;
17558 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkGetSemaphoreCounterValue( static_cast<VkDevice>( m_device ), static_cast<VkSemaphore>( m_semaphore ), &value ) );
17560 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Semaphore::getCounterValue" )
17562 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( value ) )
```

<a id="sym-1953948"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17566 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE Result VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::waitSemaphores(const SemaphoreWaitInfo & waitInfo,uint64_t timeout) const
```

AST · строки 17566–17575

```
17568 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkWaitSemaphores && "Function <vkWaitSemaphores> requires <VK_KHR_timeline_semaphore> or <VK_VERSION_1_2>" )
17570 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkWaitSemaphores( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreWaitInfo *>( &waitInfo ), timeout ) );
17572 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::waitSemaphores", { Result::eSuccess, Result::eTimeout } )
17574 Возвращает static_cast<Result>( result )
```

<a id="sym-1953949"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17578 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::signalSemaphore(const SemaphoreSignalInfo & signalInfo) const
```

AST · строки 17578–17587

```
17580 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSignalSemaphore && "Function <vkSignalSemaphore> requires <VK_KHR_timeline_semaphore> or <VK_VERSION_1_2>" )
17582 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSignalSemaphore( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkSemaphoreSignalInfo *>( &signalInfo ) ) );
17584 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::signalSemaphore" )
17586 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953950"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17590 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE DeviceAddress VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferAddress(const BufferDeviceAddressInfo & info) const
```

AST · строки 17590–17599

```
17592 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferDeviceAddress && "Function <vkGetBufferDeviceAddress> requires <VK_EXT_buffer_device_address> or <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
17595 Объявляет — VkDeviceAddress result = getDispatcher()->vkGetBufferDeviceAddress( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferDeviceAddressInfo *>( &info ) );
17598 Возвращает static_cast<DeviceAddress>( result )
```

<a id="sym-1953951"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17603 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferOpaqueCaptureAddress(const BufferDeviceAddressInfo & info) const
```

AST · строки 17603–17612

```
17605 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetBufferOpaqueCaptureAddress && "Function <vkGetBufferOpaqueCaptureAddress> requires <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
17608 Объявляет — uint64_t result = getDispatcher()->vkGetBufferOpaqueCaptureAddress( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkBufferDeviceAddressInfo *>( &info ) );
17611 Возвращает result
```

<a id="sym-1953952"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17617 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getMemoryOpaqueCaptureAddress(const DeviceMemoryOpaqueCaptureAddressInfo & info) const
```

AST · строки 17617–17626

```
17619 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceMemoryOpaqueCaptureAddress && "Function <vkGetDeviceMemoryOpaqueCaptureAddress> requires <VK_KHR_buffer_device_address> or <VK_VERSION_1_2>" )
17622 Объявляет — uint64_t result = getDispatcher()->vkGetDeviceMemoryOpaqueCaptureAddress( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceMemoryOpaqueCaptureAddressInfo *>( &info ) );
17625 Возвращает result
```

<a id="sym-1953953"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17629 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndirectCount(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 17629–17646

```
17636 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndirectCount && "Function <vkCmdDrawIndirectCount> requires <VK_AMD_draw_indirect_count> or <VK_KHR_draw_indirect_count> or <VK_VERSION_1_2>" )
17639 Вызывает getDispatcher()->vkCmdDrawIndirectCount( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1953954"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17650 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::drawIndexedIndirectCount(VULKAN_HPP_NAMESPACE::Buffer buffer,DeviceSize offset,VULKAN_HPP_NAMESPACE::Buffer countBuffer,DeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 17650–17667

```
17657 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdDrawIndexedIndirectCount && "Function <vkCmdDrawIndexedIndirectCount> requires <VK_AMD_draw_indirect_count> or <VK_KHR_draw_indirect_count> or <VK_VERSION_1_2>" )
17660 Вызывает getDispatcher()->vkCmdDrawIndexedIndirectCount( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBuffer>( buffer ), static_cast<VkDeviceSize>( offset ), static_cast<VkBuffer>( countBuffer ), static_cast<VkDeviceSize>( countBufferOffset ), maxDrawCount, stride )
```

<a id="sym-1953955"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17671 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<RenderPass>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createRenderPass2(RenderPassCreateInfo2 const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 17671–17683

```
17674 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreateRenderPass2 && "Function <vkCreateRenderPass2> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
17676 Объявляет — VULKAN_HPP_NAMESPACE::RenderPass renderPass;
17677 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreateRenderPass2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkRenderPassCreateInfo2 *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkRenderPass *>( &renderPass ) ) );
17681 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createRenderPass2" )
17682 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, RenderPass( *this, *reinterpret_cast<VkRenderPass *>( &renderPass ), allocator ) )
```

<a id="sym-1953956"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17686 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRenderPass2(const RenderPassBeginInfo & renderPassBegin,const SubpassBeginInfo & subpassBeginInfo) const
```

Границы Ctags · строки 17686–17695

```
17689 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginRenderPass2 && "Function <vkCmdBeginRenderPass2> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
17692 Вызывает getDispatcher()->vkCmdBeginRenderPass2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderPassBeginInfo *>( &renderPassBegin ), reinterpret_cast<const VkSubpassBeginInfo *>( &subpassBeginInfo ) )
```

<a id="sym-1953957"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17698 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::nextSubpass2(const SubpassBeginInfo & subpassBeginInfo,const SubpassEndInfo & subpassEndInfo) const
```

Границы Ctags · строки 17698–17706

```
17701 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdNextSubpass2 && "Function <vkCmdNextSubpass2> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
17703 Вызывает getDispatcher()->vkCmdNextSubpass2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkSubpassBeginInfo *>( &subpassBeginInfo ), reinterpret_cast<const VkSubpassEndInfo *>( &subpassEndInfo ) )
```

<a id="sym-1953958"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17709 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRenderPass2(const SubpassEndInfo & subpassEndInfo) const
```

Границы Ctags · строки 17709–17714

```
17711 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRenderPass2 && "Function <vkCmdEndRenderPass2> requires <VK_KHR_create_renderpass2> or <VK_VERSION_1_2>" )
17713 Вызывает getDispatcher()->vkCmdEndRenderPass2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkSubpassEndInfo *>( &subpassEndInfo ) )
```

<a id="sym-1953959"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17720 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<std::vector<PhysicalDeviceToolProperties>>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::PhysicalDevice::getToolProperties() const
```

Границы Ctags · строки 17720–17746

```
17722 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPhysicalDeviceToolProperties && "Function <vkGetPhysicalDeviceToolProperties> requires <VK_EXT_tooling_info> or <VK_VERSION_1_3>" )
17725 Объявляет — std::vector<PhysicalDeviceToolProperties> toolProperties;
17726 Объявляет — uint32_t toolCount;
17727 Объявляет — Result result;
17728 Тело цикла — do
17730   Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceToolProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), &toolCount, nullptr ) )
17732   Если ( ( result == Result::eSuccess ) && toolCount )
17734     Вызывает toolProperties.resize( toolCount )
17735     Записывает в result значение static_cast<Result>( getDispatcher()->vkGetPhysicalDeviceToolProperties( static_cast<VkPhysicalDevice>( m_physicalDevice ), &toolCount, reinterpret_cast<VkPhysicalDeviceToolProperties *>( toolProperties.data() ) ) )
17728 Условие продолжения — ( result == Result::eIncomplete )
17739 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::PhysicalDevice::getToolProperties" )
17740 Вызывает VULKAN_HPP_ASSERT( toolCount <= toolProperties.size() )
17741 Если ( toolCount < toolProperties.size() )
17743   Вызывает toolProperties.resize( toolCount )
17745 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( toolProperties ) )
```

<a id="sym-1953960"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17750 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<PrivateDataSlot>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::createPrivateDataSlot(PrivateDataSlotCreateInfo const & createInfo,Optional<const AllocationCallbacks> allocator) const
```

AST · строки 17750–17763

```
17753 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCreatePrivateDataSlot && "Function <vkCreatePrivateDataSlot> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
17755 Объявляет — VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot;
17756 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkCreatePrivateDataSlot( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkPrivateDataSlotCreateInfo *>( &createInfo ), reinterpret_cast<const VkAllocationCallbacks *>( allocator.get() ), reinterpret_cast<VkPrivateDataSlot *>( &privateDataSlot ) ) );
17760 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::createPrivateDataSlot" )
17761 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, PrivateDataSlot( *this, *reinterpret_cast<VkPrivateDataSlot *>( &privateDataSlot ), allocator ) )
```

<a id="sym-1953961"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17767 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::setPrivateData(ObjectType objectType_,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot,uint64_t data) const
```

AST · строки 17767–17776

```
17769 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkSetPrivateData && "Function <vkSetPrivateData> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
17771 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkSetPrivateData( static_cast<VkDevice>( m_device ), static_cast<VkObjectType>( objectType_ ), objectHandle, static_cast<VkPrivateDataSlot>( privateDataSlot ), data ) );
17773 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::setPrivateData" )
17775 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953962"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17779 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE uint64_t VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getPrivateData(ObjectType objectType_,uint64_t objectHandle,VULKAN_HPP_NAMESPACE::PrivateDataSlot privateDataSlot) const
```

AST · строки 17779–17790

```
17783 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetPrivateData && "Function <vkGetPrivateData> requires <VK_EXT_private_data> or <VK_VERSION_1_3>" )
17785 Объявляет — uint64_t data;
17786 Вызывает getDispatcher()->vkGetPrivateData( static_cast<VkDevice>( m_device ), static_cast<VkObjectType>( objectType_ ), objectHandle, static_cast<VkPrivateDataSlot>( privateDataSlot ), &data )
17789 Возвращает data
```

<a id="sym-1953963"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17793 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::pipelineBarrier2(const DependencyInfo & dependencyInfo) const
```

Границы Ctags · строки 17793–17798

```
17795 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdPipelineBarrier2 && "Function <vkCmdPipelineBarrier2> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
17797 Вызывает getDispatcher()->vkCmdPipelineBarrier2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkDependencyInfo *>( &dependencyInfo ) )
```

<a id="sym-1953964"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17802 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::writeTimestamp2(PipelineStageFlags2 stage,VULKAN_HPP_NAMESPACE::QueryPool queryPool,uint32_t query) const
```

AST · строки 17802–17808

```
17804 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWriteTimestamp2 && "Function <vkCmdWriteTimestamp2> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
17806 Вызывает getDispatcher()->vkCmdWriteTimestamp2( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPipelineStageFlags2>( stage ), static_cast<VkQueryPool>( queryPool ), query )
```

<a id="sym-1953965"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::submit2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17811 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Queue::submit2(ArrayProxy<const SubmitInfo2> const & submits,VULKAN_HPP_NAMESPACE::Fence fence) const
```

AST · строки 17811–17821

```
17814 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkQueueSubmit2 && "Function <vkQueueSubmit2> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
17816 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkQueueSubmit2( static_cast<VkQueue>( m_queue ), submits.size(), reinterpret_cast<const VkSubmitInfo2 *>( submits.data() ), static_cast<VkFence>( fence ) ) );
17818 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Queue::submit2" )
17820 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953966"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17824 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBuffer2(const CopyBufferInfo2 & copyBufferInfo) const
```

Границы Ctags · строки 17824–17829

```
17826 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyBuffer2 && "Function <vkCmdCopyBuffer2> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
17828 Вызывает getDispatcher()->vkCmdCopyBuffer2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyBufferInfo2 *>( &copyBufferInfo ) )
```

<a id="sym-1953967"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17832 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImage2(const CopyImageInfo2 & copyImageInfo) const
```

Границы Ctags · строки 17832–17837

```
17834 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyImage2 && "Function <vkCmdCopyImage2> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
17836 Вызывает getDispatcher()->vkCmdCopyImage2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyImageInfo2 *>( &copyImageInfo ) )
```

<a id="sym-1953968"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17840 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyBufferToImage2(const CopyBufferToImageInfo2 & copyBufferToImageInfo) const
```

Границы Ctags · строки 17840–17847

```
17842 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyBufferToImage2 && "Function <vkCmdCopyBufferToImage2> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
17845 Вызывает getDispatcher()->vkCmdCopyBufferToImage2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyBufferToImageInfo2 *>( &copyBufferToImageInfo ) )
```

<a id="sym-1953969"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17850 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::copyImageToBuffer2(const CopyImageToBufferInfo2 & copyImageToBufferInfo) const
```

Границы Ctags · строки 17850–17857

```
17852 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdCopyImageToBuffer2 && "Function <vkCmdCopyImageToBuffer2> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
17855 Вызывает getDispatcher()->vkCmdCopyImageToBuffer2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkCopyImageToBufferInfo2 *>( &copyImageToBufferInfo ) )
```

<a id="sym-1953970"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17862 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements(const DeviceBufferMemoryRequirements & info) const
```

AST · строки 17862–17873

```
17864 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceBufferMemoryRequirements && "Function <vkGetDeviceBufferMemoryRequirements> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
17867 Объявляет — MemoryRequirements2 memoryRequirements;
17868 Вызывает getDispatcher()->vkGetDeviceBufferMemoryRequirements( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceBufferMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17872 Возвращает memoryRequirements
```

<a id="sym-1953971"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17879 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getBufferMemoryRequirements(const DeviceBufferMemoryRequirements & info) const
```

AST · строки 17879–17891

```
17881 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceBufferMemoryRequirements && "Function <vkGetDeviceBufferMemoryRequirements> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
17884 Объявляет — StructureChain<X, Y, Z...> structureChain;
17885 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
17886 Вызывает getDispatcher()->vkGetDeviceBufferMemoryRequirements( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceBufferMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17890 Возвращает structureChain
```

<a id="sym-1953972"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17896 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE MemoryRequirements2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements(const DeviceImageMemoryRequirements & info) const
```

AST · строки 17896–17907

```
17898 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageMemoryRequirements && "Function <vkGetDeviceImageMemoryRequirements> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
17901 Объявляет — MemoryRequirements2 memoryRequirements;
17902 Вызывает getDispatcher()->vkGetDeviceImageMemoryRequirements( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17906 Возвращает memoryRequirements
```

<a id="sym-1953973"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17913 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageMemoryRequirements(const DeviceImageMemoryRequirements & info) const
```

AST · строки 17913–17925

```
17915 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageMemoryRequirements && "Function <vkGetDeviceImageMemoryRequirements> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
17918 Объявляет — StructureChain<X, Y, Z...> structureChain;
17919 Объявляет — MemoryRequirements2 & memoryRequirements = structureChain.template get<MemoryRequirements2>();
17920 Вызывает getDispatcher()->vkGetDeviceImageMemoryRequirements( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), reinterpret_cast<VkMemoryRequirements2 *>( &memoryRequirements ) )
17924 Возвращает structureChain
```

<a id="sym-1953974"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17930 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE std::vector<SparseImageMemoryRequirements2> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSparseMemoryRequirements(const DeviceImageMemoryRequirements & info) const
```

AST · строки 17930–17951

```
17932 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageSparseMemoryRequirements && "Function <vkGetDeviceImageSparseMemoryRequirements> requires <VK_KHR_maintenance4> or <VK_VERSION_1_3>" )
17935 Объявляет — std::vector<SparseImageMemoryRequirements2> sparseMemoryRequirements;
17936 Объявляет — uint32_t sparseMemoryRequirementCount;
17937 Вызывает getDispatcher()->vkGetDeviceImageSparseMemoryRequirements( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), &sparseMemoryRequirementCount, nullptr )
17939 Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
17940 Вызывает getDispatcher()->vkGetDeviceImageSparseMemoryRequirements( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageMemoryRequirements *>( &info ), &sparseMemoryRequirementCount, reinterpret_cast<VkSparseImageMemoryRequirements2 *>( sparseMemoryRequirements.data() ) )
17945 Вызывает VULKAN_HPP_ASSERT( sparseMemoryRequirementCount <= sparseMemoryRequirements.size() )
17946 Если ( sparseMemoryRequirementCount < sparseMemoryRequirements.size() )
17948   Вызывает sparseMemoryRequirements.resize( sparseMemoryRequirementCount )
17950 Возвращает sparseMemoryRequirements
```

<a id="sym-1953975"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17954 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setEvent2(VULKAN_HPP_NAMESPACE::Event event,const DependencyInfo & dependencyInfo) const
```

Границы Ctags · строки 17954–17960

```
17956 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetEvent2 && "Function <vkCmdSetEvent2> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
17958 Вызывает getDispatcher()->vkCmdSetEvent2( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkEvent>( event ), reinterpret_cast<const VkDependencyInfo *>( &dependencyInfo ) )
```

<a id="sym-1953976"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17963 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resetEvent2(VULKAN_HPP_NAMESPACE::Event event,PipelineStageFlags2 stageMask) const
```

Границы Ctags · строки 17963–17969

```
17965 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResetEvent2 && "Function <vkCmdResetEvent2> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
17967 Вызывает getDispatcher()->vkCmdResetEvent2( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkEvent>( event ), static_cast<VkPipelineStageFlags2>( stageMask ) )
```

<a id="sym-1953977"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17972 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::waitEvents2(ArrayProxy<const VULKAN_HPP_NAMESPACE::Event> const & events,ArrayProxy<const DependencyInfo> const & dependencyInfos) const
```

AST · строки 17972–17989

```
17975 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdWaitEvents2 && "Function <vkCmdWaitEvents2> requires <VK_KHR_synchronization2> or <VK_VERSION_1_3>" )
17976 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
17977   Вызывает VULKAN_HPP_ASSERT( events.size() == dependencyInfos.size() )
17978   Ветка препроцессора — # else
17979     Если ( events.size() != dependencyInfos.size() )
17981       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::waitEvents2: events.size() != dependencyInfos.size()" );
17985 Вызывает getDispatcher()->vkCmdWaitEvents2( static_cast<VkCommandBuffer>( m_commandBuffer ), events.size(), reinterpret_cast<const VkEvent *>( events.data() ), reinterpret_cast<const VkDependencyInfo *>( dependencyInfos.data() ) )
```

<a id="sym-1953978"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 17992 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::blitImage2(const BlitImageInfo2 & blitImageInfo) const
```

Границы Ctags · строки 17992–17997

```
17994 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBlitImage2 && "Function <vkCmdBlitImage2> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
17996 Вызывает getDispatcher()->vkCmdBlitImage2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkBlitImageInfo2 *>( &blitImageInfo ) )
```

<a id="sym-1953979"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18000 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::resolveImage2(const ResolveImageInfo2 & resolveImageInfo) const
```

Границы Ctags · строки 18000–18006

```
18002 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdResolveImage2 && "Function <vkCmdResolveImage2> requires <VK_KHR_copy_commands2> or <VK_VERSION_1_3>" )
18004 Вызывает getDispatcher()->vkCmdResolveImage2( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkResolveImageInfo2 *>( &resolveImageInfo ) )
```

<a id="sym-1953980"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18009 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::beginRendering(const RenderingInfo & renderingInfo) const
```

Границы Ctags · строки 18009–18014

```
18011 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBeginRendering && "Function <vkCmdBeginRendering> requires <VK_KHR_dynamic_rendering> or <VK_VERSION_1_3>" )
18013 Вызывает getDispatcher()->vkCmdBeginRendering( static_cast<VkCommandBuffer>( m_commandBuffer ), reinterpret_cast<const VkRenderingInfo *>( &renderingInfo ) )
```

<a id="sym-1953981"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18017 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::endRendering() const
```

Границы Ctags · строки 18017–18022

```
18019 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdEndRendering && "Function <vkCmdEndRendering> requires <VK_KHR_dynamic_rendering> or <VK_VERSION_1_3>" )
18021 Вызывает getDispatcher()->vkCmdEndRendering( static_cast<VkCommandBuffer>( m_commandBuffer ) )
```

<a id="sym-1953982"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCullMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18025 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setCullMode(CullModeFlags cullMode) const
```

Границы Ctags · строки 18025–18031

```
18027 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetCullMode && "Function <vkCmdSetCullMode> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18030 Вызывает getDispatcher()->vkCmdSetCullMode( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCullModeFlags>( cullMode ) )
```

<a id="sym-1953983"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18034 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setFrontFace(FrontFace frontFace) const
```

Границы Ctags · строки 18034–18040

```
18036 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetFrontFace && "Function <vkCmdSetFrontFace> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18039 Вызывает getDispatcher()->vkCmdSetFrontFace( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkFrontFace>( frontFace ) )
```

<a id="sym-1953984"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopology

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18043 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveTopology(PrimitiveTopology primitiveTopology) const
```

Границы Ctags · строки 18043–18049

```
18045 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPrimitiveTopology && "Function <vkCmdSetPrimitiveTopology> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18048 Вызывает getDispatcher()->vkCmdSetPrimitiveTopology( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkPrimitiveTopology>( primitiveTopology ) )
```

<a id="sym-1953985"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18052 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setViewportWithCount(ArrayProxy<const Viewport> const & viewports) const
```

Границы Ctags · строки 18052–18059

```
18054 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetViewportWithCount && "Function <vkCmdSetViewportWithCount> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18057 Вызывает getDispatcher()->vkCmdSetViewportWithCount( static_cast<VkCommandBuffer>( m_commandBuffer ), viewports.size(), reinterpret_cast<const VkViewport *>( viewports.data() ) )
```

<a id="sym-1953986"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18062 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setScissorWithCount(ArrayProxy<const Rect2D> const & scissors) const
```

Границы Ctags · строки 18062–18069

```
18064 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetScissorWithCount && "Function <vkCmdSetScissorWithCount> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18067 Вызывает getDispatcher()->vkCmdSetScissorWithCount( static_cast<VkCommandBuffer>( m_commandBuffer ), scissors.size(), reinterpret_cast<const VkRect2D *>( scissors.data() ) )
```

<a id="sym-1953987"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18072 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::bindVertexBuffers2(uint32_t firstBinding,ArrayProxy<const VULKAN_HPP_NAMESPACE::Buffer> const & buffers,ArrayProxy<const DeviceSize> const & offsets,ArrayProxy<const DeviceSize> const & sizes,ArrayProxy<const DeviceSize> const & strides) const
```

AST · строки 18072–18106

```
18078 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdBindVertexBuffers2 && "Function <vkCmdBindVertexBuffers2> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18080 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
18081   Вызывает VULKAN_HPP_ASSERT( buffers.size() == offsets.size() )
18082   Вызывает VULKAN_HPP_ASSERT( sizes.empty() || buffers.size() == sizes.size() )
18083   Вызывает VULKAN_HPP_ASSERT( strides.empty() || buffers.size() == strides.size() )
18084   Ветка препроцессора — # else
18085     Если ( buffers.size() != offsets.size() )
18087       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers2: buffers.size() != offsets.size()" );
18089     Если ( !sizes.empty() && buffers.size() != sizes.size() )
18091       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers2: buffers.size() != sizes.size()" );
18093     Если ( !strides.empty() && buffers.size() != strides.size() )
18095       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::CommandBuffer::bindVertexBuffers2: buffers.size() != strides.size()" );
18099 Вызывает getDispatcher()->vkCmdBindVertexBuffers2( static_cast<VkCommandBuffer>( m_commandBuffer ), firstBinding, buffers.size(), reinterpret_cast<const VkBuffer *>( buffers.data() ), reinterpret_cast<const VkDeviceSize *>( offsets.data() ), reinterpret_cast<const VkDeviceSize *>( sizes.data() ), reinterpret_cast<const VkDeviceSize *>( strides.data() ) )
```

<a id="sym-1953988"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18109 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthTestEnable(Bool32 depthTestEnable) const
```

Границы Ctags · строки 18109–18115

```
18111 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthTestEnable && "Function <vkCmdSetDepthTestEnable> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18114 Вызывает getDispatcher()->vkCmdSetDepthTestEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthTestEnable ) )
```

<a id="sym-1953989"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18118 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthWriteEnable(Bool32 depthWriteEnable) const
```

Границы Ctags · строки 18118–18124

```
18120 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthWriteEnable && "Function <vkCmdSetDepthWriteEnable> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18123 Вызывает getDispatcher()->vkCmdSetDepthWriteEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthWriteEnable ) )
```

<a id="sym-1953990"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18127 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthCompareOp(CompareOp depthCompareOp) const
```

Границы Ctags · строки 18127–18133

```
18129 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthCompareOp && "Function <vkCmdSetDepthCompareOp> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18132 Вызывает getDispatcher()->vkCmdSetDepthCompareOp( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkCompareOp>( depthCompareOp ) )
```

<a id="sym-1953991"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18137 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBoundsTestEnable(Bool32 depthBoundsTestEnable) const
```

Границы Ctags · строки 18137–18143

```
18139 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBoundsTestEnable && "Function <vkCmdSetDepthBoundsTestEnable> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18142 Вызывает getDispatcher()->vkCmdSetDepthBoundsTestEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthBoundsTestEnable ) )
```

<a id="sym-1953992"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18146 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilTestEnable(Bool32 stencilTestEnable) const
```

Границы Ctags · строки 18146–18152

```
18148 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilTestEnable && "Function <vkCmdSetStencilTestEnable> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18151 Вызывает getDispatcher()->vkCmdSetStencilTestEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( stencilTestEnable ) )
```

<a id="sym-1953993"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18155 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setStencilOp(StencilFaceFlags faceMask,StencilOp failOp,StencilOp passOp,StencilOp depthFailOp,CompareOp compareOp) const
```

Границы Ctags · строки 18155–18167

```
18158 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetStencilOp && "Function <vkCmdSetStencilOp> requires <VK_EXT_extended_dynamic_state> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18161 Вызывает getDispatcher()->vkCmdSetStencilOp( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkStencilFaceFlags>( faceMask ), static_cast<VkStencilOp>( failOp ), static_cast<VkStencilOp>( passOp ), static_cast<VkStencilOp>( depthFailOp ), static_cast<VkCompareOp>( compareOp ) )
```

<a id="sym-1953994"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18171 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setRasterizerDiscardEnable(Bool32 rasterizerDiscardEnable) const
```

Границы Ctags · строки 18171–18177

```
18173 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetRasterizerDiscardEnable && "Function <vkCmdSetRasterizerDiscardEnable> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18176 Вызывает getDispatcher()->vkCmdSetRasterizerDiscardEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( rasterizerDiscardEnable ) )
```

<a id="sym-1953995"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18180 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setDepthBiasEnable(Bool32 depthBiasEnable) const
```

Границы Ctags · строки 18180–18186

```
18182 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetDepthBiasEnable && "Function <vkCmdSetDepthBiasEnable> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18185 Вызывает getDispatcher()->vkCmdSetDepthBiasEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( depthBiasEnable ) )
```

<a id="sym-1953996"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18190 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::CommandBuffer::setPrimitiveRestartEnable(Bool32 primitiveRestartEnable) const
```

Границы Ctags · строки 18190–18196

```
18192 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkCmdSetPrimitiveRestartEnable && "Function <vkCmdSetPrimitiveRestartEnable> requires <VK_EXT_extended_dynamic_state2> or <VK_EXT_shader_object> or <VK_VERSION_1_3>" )
18195 Вызывает getDispatcher()->vkCmdSetPrimitiveRestartEnable( static_cast<VkCommandBuffer>( m_commandBuffer ), static_cast<VkBool32>( primitiveRestartEnable ) )
```

<a id="sym-1953997"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18201 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE typename ResultValueType<void * >::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::mapMemory2(const MemoryMapInfo & memoryMapInfo) const
```

Границы Ctags · строки 18201–18211

```
18203 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkMapMemory2 && "Function <vkMapMemory2> requires <VK_KHR_map_memory2> or <VK_VERSION_1_4>" )
18205 Объявляет — void * pData;
18206 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkMapMemory2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryMapInfo *>( &memoryMapInfo ), &pData ) );
18208 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::mapMemory2" )
18210 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result, std::move( pData ) )
```

<a id="sym-1953998"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18214 · function

```
VULKAN_HPP_INLINE typename ResultValueType<void>::type VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::unmapMemory2(const MemoryUnmapInfo & memoryUnmapInfo) const
```

AST · строки 18214–18223

```
18216 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkUnmapMemory2 && "Function <vkUnmapMemory2> requires <VK_KHR_map_memory2> or <VK_VERSION_1_4>" )
18218 Объявляет — Result result = static_cast<Result>( getDispatcher()->vkUnmapMemory2( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkMemoryUnmapInfo *>( &memoryUnmapInfo ) ) );
18220 Вызывает VULKAN_HPP_NAMESPACE::detail::resultCheck( result, VULKAN_HPP_RAII_NAMESPACE_STRING "::Device::unmapMemory2" )
18222 Возвращает VULKAN_HPP_NAMESPACE::detail::createResultValueType( result )
```

<a id="sym-1953999"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18228 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE SubresourceLayout2 VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout(const DeviceImageSubresourceInfo & info) const
```

AST · строки 18228–18239

```
18230 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageSubresourceLayout && "Function <vkGetDeviceImageSubresourceLayout> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
18233 Объявляет — SubresourceLayout2 layout;
18234 Вызывает getDispatcher()->vkGetDeviceImageSubresourceLayout( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageSubresourceInfo *>( &info ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
18238 Возвращает layout
```

<a id="sym-1954000"></a>

## VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_raii.hpp, строка 18245 · function

```
VULKAN_HPP_NODISCARD VULKAN_HPP_INLINE StructureChain<X,Y,Z...> VULKAN_HPP_NAMESPACE::VULKAN_HPP_RAII_NAMESPACE::Device::getImageSubresourceLayout(const DeviceImageSubresourceInfo & info) const
```

AST · строки 18245–18257

```
18247 Вызывает VULKAN_HPP_ASSERT( getDispatcher()->vkGetDeviceImageSubresourceLayout && "Function <vkGetDeviceImageSubresourceLayout> requires <VK_KHR_maintenance5> or <VK_VERSION_1_4>" )
18250 Объявляет — StructureChain<X, Y, Z...> structureChain;
18251 Объявляет — SubresourceLayout2 & layout = structureChain.template get<SubresourceLayout2>();
18252 Вызывает getDispatcher()->vkGetDeviceImageSubresourceLayout( static_cast<VkDevice>( m_device ), reinterpret_cast<const VkDeviceImageSubresourceInfo *>( &info ), reinterpret_cast<VkSubresourceLayout2 *>( &layout ) )
18256 Возвращает structureChain
```

