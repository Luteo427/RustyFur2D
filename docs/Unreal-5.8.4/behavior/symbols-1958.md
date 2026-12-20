# Записи 1957001–1958000

[По модулям](README.md) · [Предыдущий том](symbols-1957.md) · [Следующий том](symbols-1959.md)

<a id="sym-1957001"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::setDstOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17712 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy & VULKAN_HPP_NAMESPACE::BufferCopy::setDstOffset(DeviceSize dstOffset_)
```

Границы Ctags · строки 17712–17716

```
17714 Записывает в dstOffset значение dstOffset_
17715 Возвращает *this
```

<a id="sym-1957002"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::setDstOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17718 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy && VULKAN_HPP_NAMESPACE::BufferCopy::setDstOffset(DeviceSize dstOffset_)
```

Границы Ctags · строки 17718–17722

```
17720 Записывает в dstOffset значение dstOffset_
17721 Возвращает std::move( *this )
```

<a id="sym-1957003"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17724 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy & VULKAN_HPP_NAMESPACE::BufferCopy::setSize(DeviceSize size_)
```

Границы Ctags · строки 17724–17728

```
17726 Записывает в size значение size_
17727 Возвращает *this
```

<a id="sym-1957004"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17730 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy && VULKAN_HPP_NAMESPACE::BufferCopy::setSize(DeviceSize size_)
```

Границы Ctags · строки 17730–17734

```
17732 Записывает в size значение size_
17733 Возвращает std::move( *this )
```

<a id="sym-1957005"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17737 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy const&() const
```

Границы Ctags · строки 17737–17740

```
17739 Возвращает *reinterpret_cast<const VkBufferCopy *>( this )
```

<a id="sym-1957006"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17742 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy&()
```

Границы Ctags · строки 17742–17745

```
17744 Возвращает *reinterpret_cast<VkBufferCopy *>( this )
```

<a id="sym-1957007"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17747 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy const*() const
```

Границы Ctags · строки 17747–17750

```
17749 Возвращает reinterpret_cast<const VkBufferCopy *>( this )
```

<a id="sym-1957008"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17752 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy::operator VkBufferCopy*()
```

Границы Ctags · строки 17752–17755

```
17754 Возвращает reinterpret_cast<VkBufferCopy *>( this )
```

<a id="sym-1957009"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17758 · function

```
std::tuple<DeviceSize const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BufferCopy::reflect() const
```

Возвращает результат std::tie с аргументами  srcOffset, dstOffset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17758–17761

```
17760 Возвращает std::tie( srcOffset, dstOffset, size )
```

<a id="sym-1957010"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17765 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCopy::operator <=>(BufferCopy const &) const
```

Явное объявление · строки 17765–17765

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957011"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17767 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCopy::operator ==(BufferCopy const & rhs) const
```

AST · строки 17767–17774

```
17769 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
17770   Возвращает this->reflect() == rhs.reflect()
17771   Ветка препроцессора — # else
17772     Возвращает ( srcOffset == rhs.srcOffset ) && ( dstOffset == rhs.dstOffset ) && ( size == rhs.size )
```

<a id="sym-1957012"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17776 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCopy::operator !=(BufferCopy const & rhs) const
```

AST · строки 17776–17779

```
17778 Возвращает !operator==( rhs )
```

<a id="sym-1957013"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::BufferCopy2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17806 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCopy2::BufferCopy2(DeviceSize srcOffset_={},DeviceSize dstOffset_={},DeviceSize size_={},const void * pNext_=nullptr)
```

AST · строки 17806–17812

```
17807 Инициализирует — : pNext{ pNext_ } , srcOffset{ srcOffset_ } , dstOffset{ dstOffset_ } , size{ size_ }
17811 Пустое тело функции.
```

<a id="sym-1957014"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::BufferCopy2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17814 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCopy2::BufferCopy2(BufferCopy2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957015"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::BufferCopy2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17816 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy2::BufferCopy2(VkBufferCopy2 const & rhs)
```

AST · строки 17816–17816

```
17816 Инициализирует — : BufferCopy2( *reinterpret_cast<BufferCopy2 const *>( &rhs ) )
17816 Пустое тело функции.
```

<a id="sym-1957016"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17818 · prototype

```
BufferCopy2 & VULKAN_HPP_NAMESPACE::BufferCopy2::operator =(BufferCopy2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957017"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17821 · function

```
BufferCopy2 & VULKAN_HPP_NAMESPACE::BufferCopy2::operator =(VkBufferCopy2 const & rhs)
```

Границы Ctags · строки 17821–17825

```
17823 Записывает в *this значение *reinterpret_cast<BufferCopy2 const *>( &rhs )
17824 Возвращает *this
```

<a id="sym-1957018"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17828 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 & VULKAN_HPP_NAMESPACE::BufferCopy2::setPNext(const void * pNext_)
```

Границы Ctags · строки 17828–17832

```
17830 Записывает в pNext значение pNext_
17831 Возвращает *this
```

<a id="sym-1957019"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17834 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 && VULKAN_HPP_NAMESPACE::BufferCopy2::setPNext(const void * pNext_)
```

Границы Ctags · строки 17834–17838

```
17836 Записывает в pNext значение pNext_
17837 Возвращает std::move( *this )
```

<a id="sym-1957020"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setSrcOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17840 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 & VULKAN_HPP_NAMESPACE::BufferCopy2::setSrcOffset(DeviceSize srcOffset_)
```

Границы Ctags · строки 17840–17844

```
17842 Записывает в srcOffset значение srcOffset_
17843 Возвращает *this
```

<a id="sym-1957021"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setSrcOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17846 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 && VULKAN_HPP_NAMESPACE::BufferCopy2::setSrcOffset(DeviceSize srcOffset_)
```

Границы Ctags · строки 17846–17850

```
17848 Записывает в srcOffset значение srcOffset_
17849 Возвращает std::move( *this )
```

<a id="sym-1957022"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setDstOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17852 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 & VULKAN_HPP_NAMESPACE::BufferCopy2::setDstOffset(DeviceSize dstOffset_)
```

Границы Ctags · строки 17852–17856

```
17854 Записывает в dstOffset значение dstOffset_
17855 Возвращает *this
```

<a id="sym-1957023"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setDstOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17858 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 && VULKAN_HPP_NAMESPACE::BufferCopy2::setDstOffset(DeviceSize dstOffset_)
```

Границы Ctags · строки 17858–17862

```
17860 Записывает в dstOffset значение dstOffset_
17861 Возвращает std::move( *this )
```

<a id="sym-1957024"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17864 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 & VULKAN_HPP_NAMESPACE::BufferCopy2::setSize(DeviceSize size_)
```

Границы Ctags · строки 17864–17868

```
17866 Записывает в size значение size_
17867 Возвращает *this
```

<a id="sym-1957025"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17870 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy2 && VULKAN_HPP_NAMESPACE::BufferCopy2::setSize(DeviceSize size_)
```

Границы Ctags · строки 17870–17874

```
17872 Записывает в size значение size_
17873 Возвращает std::move( *this )
```

<a id="sym-1957026"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17877 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2 const&() const
```

Границы Ctags · строки 17877–17880

```
17879 Возвращает *reinterpret_cast<const VkBufferCopy2 *>( this )
```

<a id="sym-1957027"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17882 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2&()
```

Границы Ctags · строки 17882–17885

```
17884 Возвращает *reinterpret_cast<VkBufferCopy2 *>( this )
```

<a id="sym-1957028"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17887 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2 const*() const
```

Границы Ctags · строки 17887–17890

```
17889 Возвращает reinterpret_cast<const VkBufferCopy2 *>( this )
```

<a id="sym-1957029"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17892 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy2::operator VkBufferCopy2*()
```

Границы Ctags · строки 17892–17895

```
17894 Возвращает reinterpret_cast<VkBufferCopy2 *>( this )
```

<a id="sym-1957030"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17898 · function

```
std::tuple<StructureType const &,const void * const &,DeviceSize const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BufferCopy2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcOffset, dstOffset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17898–17901

```
17900 Возвращает std::tie( sType, pNext, srcOffset, dstOffset, size )
```

<a id="sym-1957031"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17905 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCopy2::operator <=>(BufferCopy2 const &) const
```

Явное объявление · строки 17905–17905

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957032"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17907 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCopy2::operator ==(BufferCopy2 const & rhs) const
```

AST · строки 17907–17914

```
17909 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
17910   Возвращает this->reflect() == rhs.reflect()
17911   Ветка препроцессора — # else
17912     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcOffset == rhs.srcOffset ) && ( dstOffset == rhs.dstOffset ) && ( size == rhs.size )
```

<a id="sym-1957033"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17916 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCopy2::operator !=(BufferCopy2 const & rhs) const
```

AST · строки 17916–17919

```
17918 Возвращает !operator==( rhs )
```

<a id="sym-1957034"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::BufferDeviceAddressCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17956 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::BufferDeviceAddressCreateInfoEXT(DeviceAddress deviceAddress_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 17956–17960

```
17959 Пустое тело функции.
```

<a id="sym-1957035"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::BufferDeviceAddressCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17962 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::BufferDeviceAddressCreateInfoEXT(BufferDeviceAddressCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957036"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::BufferDeviceAddressCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17964 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::BufferDeviceAddressCreateInfoEXT(VkBufferDeviceAddressCreateInfoEXT const & rhs)
```

AST · строки 17964–17967

```
17965 Инициализирует — : BufferDeviceAddressCreateInfoEXT( *reinterpret_cast<BufferDeviceAddressCreateInfoEXT const *>( &rhs ) )
17966 Пустое тело функции.
```

<a id="sym-1957037"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17969 · prototype

```
BufferDeviceAddressCreateInfoEXT & VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator =(BufferDeviceAddressCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957038"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17972 · function

```
BufferDeviceAddressCreateInfoEXT & VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator =(VkBufferDeviceAddressCreateInfoEXT const & rhs)
```

Границы Ctags · строки 17972–17976

```
17974 Записывает в *this значение *reinterpret_cast<BufferDeviceAddressCreateInfoEXT const *>( &rhs )
17975 Возвращает *this
```

<a id="sym-1957039"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17979 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressCreateInfoEXT & VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 17979–17983

```
17981 Записывает в pNext значение pNext_
17982 Возвращает *this
```

<a id="sym-1957040"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17985 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressCreateInfoEXT && VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 17985–17989

```
17987 Записывает в pNext значение pNext_
17988 Возвращает std::move( *this )
```

<a id="sym-1957041"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17991 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressCreateInfoEXT & VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 17991–17995

```
17993 Записывает в deviceAddress значение deviceAddress_
17994 Возвращает *this
```

<a id="sym-1957042"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17997 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressCreateInfoEXT && VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 17997–18001

```
17999 Записывает в deviceAddress значение deviceAddress_
18000 Возвращает std::move( *this )
```

<a id="sym-1957043"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18004 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT const&() const
```

Границы Ctags · строки 18004–18007

```
18006 Возвращает *reinterpret_cast<const VkBufferDeviceAddressCreateInfoEXT *>( this )
```

<a id="sym-1957044"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18009 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT&()
```

Границы Ctags · строки 18009–18012

```
18011 Возвращает *reinterpret_cast<VkBufferDeviceAddressCreateInfoEXT *>( this )
```

<a id="sym-1957045"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18014 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT const*() const
```

Границы Ctags · строки 18014–18017

```
18016 Возвращает reinterpret_cast<const VkBufferDeviceAddressCreateInfoEXT *>( this )
```

<a id="sym-1957046"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18019 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator VkBufferDeviceAddressCreateInfoEXT*()
```

Границы Ctags · строки 18019–18022

```
18021 Возвращает reinterpret_cast<VkBufferDeviceAddressCreateInfoEXT *>( this )
```

<a id="sym-1957047"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18025 · function

```
std::tuple<StructureType const &,const void * const &,DeviceAddress const &> VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, deviceAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18025–18028

```
18027 Возвращает std::tie( sType, pNext, deviceAddress )
```

<a id="sym-1957048"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18032 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator <=>(BufferDeviceAddressCreateInfoEXT const &) const
```

Явное объявление · строки 18032–18032

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957049"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18034 · function

```
bool VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator ==(BufferDeviceAddressCreateInfoEXT const & rhs) const
```

AST · строки 18034–18041

```
18036 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
18037   Возвращает this->reflect() == rhs.reflect()
18038   Ветка препроцессора — # else
18039     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( deviceAddress == rhs.deviceAddress )
```

<a id="sym-1957050"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18043 · function

```
bool VULKAN_HPP_NAMESPACE::BufferDeviceAddressCreateInfoEXT::operator !=(BufferDeviceAddressCreateInfoEXT const & rhs) const
```

AST · строки 18043–18046

```
18045 Возвращает !operator==( rhs )
```

<a id="sym-1957051"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::BufferDeviceAddressInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18078 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::BufferDeviceAddressInfo(Buffer buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 18078–18082

```
18081 Пустое тело функции.
```

<a id="sym-1957052"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::BufferDeviceAddressInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18084 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::BufferDeviceAddressInfo(BufferDeviceAddressInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957053"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::BufferDeviceAddressInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18086 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::BufferDeviceAddressInfo(VkBufferDeviceAddressInfo const & rhs)
```

AST · строки 18086–18089

```
18087 Инициализирует — : BufferDeviceAddressInfo( *reinterpret_cast<BufferDeviceAddressInfo const *>( &rhs ) )
18088 Пустое тело функции.
```

<a id="sym-1957054"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18091 · prototype

```
BufferDeviceAddressInfo & VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator =(BufferDeviceAddressInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957055"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18094 · function

```
BufferDeviceAddressInfo & VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator =(VkBufferDeviceAddressInfo const & rhs)
```

Границы Ctags · строки 18094–18098

```
18096 Записывает в *this значение *reinterpret_cast<BufferDeviceAddressInfo const *>( &rhs )
18097 Возвращает *this
```

<a id="sym-1957056"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18101 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressInfo & VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 18101–18105

```
18103 Записывает в pNext значение pNext_
18104 Возвращает *this
```

<a id="sym-1957057"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18107 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressInfo && VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 18107–18111

```
18109 Записывает в pNext значение pNext_
18110 Возвращает std::move( *this )
```

<a id="sym-1957058"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18113 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressInfo & VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 18113–18117

```
18115 Записывает в buffer значение buffer_
18116 Возвращает *this
```

<a id="sym-1957059"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18119 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferDeviceAddressInfo && VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 18119–18123

```
18121 Записывает в buffer значение buffer_
18122 Возвращает std::move( *this )
```

<a id="sym-1957060"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18126 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo const&() const
```

Границы Ctags · строки 18126–18129

```
18128 Возвращает *reinterpret_cast<const VkBufferDeviceAddressInfo *>( this )
```

<a id="sym-1957061"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18131 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo&()
```

Границы Ctags · строки 18131–18134

```
18133 Возвращает *reinterpret_cast<VkBufferDeviceAddressInfo *>( this )
```

<a id="sym-1957062"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18136 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo const*() const
```

Границы Ctags · строки 18136–18139

```
18138 Возвращает reinterpret_cast<const VkBufferDeviceAddressInfo *>( this )
```

<a id="sym-1957063"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18141 · function

```
VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator VkBufferDeviceAddressInfo*()
```

Границы Ctags · строки 18141–18144

```
18143 Возвращает reinterpret_cast<VkBufferDeviceAddressInfo *>( this )
```

<a id="sym-1957064"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18147 · function

```
std::tuple<StructureType const &,const void * const &,Buffer const &> VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18147–18150

```
18149 Возвращает std::tie( sType, pNext, buffer )
```

<a id="sym-1957065"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18154 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator <=>(BufferDeviceAddressInfo const &) const
```

Явное объявление · строки 18154–18154

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957066"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18156 · function

```
bool VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator ==(BufferDeviceAddressInfo const & rhs) const
```

AST · строки 18156–18163

```
18158 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
18159   Возвращает this->reflect() == rhs.reflect()
18160   Ветка препроцессора — # else
18161     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( buffer == rhs.buffer )
```

<a id="sym-1957067"></a>

## VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18165 · function

```
bool VULKAN_HPP_NAMESPACE::BufferDeviceAddressInfo::operator !=(BufferDeviceAddressInfo const & rhs) const
```

AST · строки 18165–18168

```
18167 Возвращает !operator==( rhs )
```

<a id="sym-1957068"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::BufferImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18200 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferImageCopy::BufferImageCopy(DeviceSize bufferOffset_={},uint32_t bufferRowLength_={},uint32_t bufferImageHeight_={},ImageSubresourceLayers imageSubresource_={},Offset3D imageOffset_={},Extent3D imageExtent_={} )
```

Границы Ctags · строки 18200–18213

```
18212 Пустое тело функции.
```

<a id="sym-1957069"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::BufferImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18215 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferImageCopy::BufferImageCopy(BufferImageCopy const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957070"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::BufferImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18217 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy::BufferImageCopy(VkBufferImageCopy const & rhs)
```

AST · строки 18217–18217

```
18217 Инициализирует — : BufferImageCopy( *reinterpret_cast<BufferImageCopy const *>( &rhs ) )
18217 Пустое тело функции.
```

<a id="sym-1957071"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18219 · prototype

```
BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::operator =(BufferImageCopy const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957072"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18222 · function

```
BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::operator =(VkBufferImageCopy const & rhs)
```

Границы Ctags · строки 18222–18226

```
18224 Записывает в *this значение *reinterpret_cast<BufferImageCopy const *>( &rhs )
18225 Возвращает *this
```

<a id="sym-1957073"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18229 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferOffset(DeviceSize bufferOffset_)
```

Границы Ctags · строки 18229–18233

```
18231 Записывает в bufferOffset значение bufferOffset_
18232 Возвращает *this
```

<a id="sym-1957074"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18235 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy && VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferOffset(DeviceSize bufferOffset_)
```

Границы Ctags · строки 18235–18239

```
18237 Записывает в bufferOffset значение bufferOffset_
18238 Возвращает std::move( *this )
```

<a id="sym-1957075"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferRowLength

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18241 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferRowLength(uint32_t bufferRowLength_)
```

Границы Ctags · строки 18241–18245

```
18243 Записывает в bufferRowLength значение bufferRowLength_
18244 Возвращает *this
```

<a id="sym-1957076"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferRowLength

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18247 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy && VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferRowLength(uint32_t bufferRowLength_)
```

Границы Ctags · строки 18247–18251

```
18249 Записывает в bufferRowLength значение bufferRowLength_
18250 Возвращает std::move( *this )
```

<a id="sym-1957077"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferImageHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18253 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferImageHeight(uint32_t bufferImageHeight_)
```

Границы Ctags · строки 18253–18257

```
18255 Записывает в bufferImageHeight значение bufferImageHeight_
18256 Возвращает *this
```

<a id="sym-1957078"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferImageHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18259 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy && VULKAN_HPP_NAMESPACE::BufferImageCopy::setBufferImageHeight(uint32_t bufferImageHeight_)
```

Границы Ctags · строки 18259–18263

```
18261 Записывает в bufferImageHeight значение bufferImageHeight_
18262 Возвращает std::move( *this )
```

<a id="sym-1957079"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18265 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageSubresource(ImageSubresourceLayers const & imageSubresource_)
```

Границы Ctags · строки 18265–18269

```
18267 Записывает в imageSubresource значение imageSubresource_
18268 Возвращает *this
```

<a id="sym-1957080"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18271 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy && VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageSubresource(ImageSubresourceLayers const & imageSubresource_)
```

Границы Ctags · строки 18271–18275

```
18273 Записывает в imageSubresource значение imageSubresource_
18274 Возвращает std::move( *this )
```

<a id="sym-1957081"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18277 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageOffset(Offset3D const & imageOffset_)
```

Границы Ctags · строки 18277–18281

```
18279 Записывает в imageOffset значение imageOffset_
18280 Возвращает *this
```

<a id="sym-1957082"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18283 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy && VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageOffset(Offset3D const & imageOffset_)
```

Границы Ctags · строки 18283–18287

```
18285 Записывает в imageOffset значение imageOffset_
18286 Возвращает std::move( *this )
```

<a id="sym-1957083"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18289 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy & VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageExtent(Extent3D const & imageExtent_)
```

Границы Ctags · строки 18289–18293

```
18291 Записывает в imageExtent значение imageExtent_
18292 Возвращает *this
```

<a id="sym-1957084"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18295 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy && VULKAN_HPP_NAMESPACE::BufferImageCopy::setImageExtent(Extent3D const & imageExtent_)
```

Границы Ctags · строки 18295–18299

```
18297 Записывает в imageExtent значение imageExtent_
18298 Возвращает std::move( *this )
```

<a id="sym-1957085"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18302 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy const&() const
```

Границы Ctags · строки 18302–18305

```
18304 Возвращает *reinterpret_cast<const VkBufferImageCopy *>( this )
```

<a id="sym-1957086"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18307 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy&()
```

Границы Ctags · строки 18307–18310

```
18309 Возвращает *reinterpret_cast<VkBufferImageCopy *>( this )
```

<a id="sym-1957087"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18312 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy const*() const
```

Границы Ctags · строки 18312–18315

```
18314 Возвращает reinterpret_cast<const VkBufferImageCopy *>( this )
```

<a id="sym-1957088"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18317 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy::operator VkBufferImageCopy*()
```

Границы Ctags · строки 18317–18320

```
18319 Возвращает reinterpret_cast<VkBufferImageCopy *>( this )
```

<a id="sym-1957089"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18324 · function

```
std::tuple<DeviceSize const &,uint32_t const &,uint32_t const &,ImageSubresourceLayers const &,Offset3D const &,Extent3D const &> VULKAN_HPP_NAMESPACE::BufferImageCopy::reflect() const
```

Возвращает результат std::tie с аргументами  bufferOffset, bufferRowLength, bufferImageHeight, imageSubresource, imageOffset, imageExtent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18324–18327

```
18326 Возвращает std::tie( bufferOffset, bufferRowLength, bufferImageHeight, imageSubresource, imageOffset, imageExtent )
```

<a id="sym-1957090"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18331 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferImageCopy::operator <=>(BufferImageCopy const &) const
```

Явное объявление · строки 18331–18331

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957091"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18333 · function

```
bool VULKAN_HPP_NAMESPACE::BufferImageCopy::operator ==(BufferImageCopy const & rhs) const
```

AST · строки 18333–18341

```
18335 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
18336   Возвращает this->reflect() == rhs.reflect()
18337   Ветка препроцессора — # else
18338     Возвращает ( bufferOffset == rhs.bufferOffset ) && ( bufferRowLength == rhs.bufferRowLength ) && ( bufferImageHeight == rhs.bufferImageHeight ) && ( imageSubresource == rhs.imageSubresource ) && ( imageOffset == rhs.imageOffset ) && ( imageExtent == rhs.imageExtent )
```

<a id="sym-1957092"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18343 · function

```
bool VULKAN_HPP_NAMESPACE::BufferImageCopy::operator !=(BufferImageCopy const & rhs) const
```

AST · строки 18343–18346

```
18345 Возвращает !operator==( rhs )
```

<a id="sym-1957093"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::BufferImageCopy2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18375 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferImageCopy2::BufferImageCopy2(DeviceSize bufferOffset_={},uint32_t bufferRowLength_={},uint32_t bufferImageHeight_={},ImageSubresourceLayers imageSubresource_={},Offset3D imageOffset_={},Extent3D imageExtent_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 18375–18390

```
18389 Пустое тело функции.
```

<a id="sym-1957094"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::BufferImageCopy2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18392 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferImageCopy2::BufferImageCopy2(BufferImageCopy2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957095"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::BufferImageCopy2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18394 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy2::BufferImageCopy2(VkBufferImageCopy2 const & rhs)
```

AST · строки 18394–18394

```
18394 Инициализирует — : BufferImageCopy2( *reinterpret_cast<BufferImageCopy2 const *>( &rhs ) )
18394 Пустое тело функции.
```

<a id="sym-1957096"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18396 · prototype

```
BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator =(BufferImageCopy2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957097"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18399 · function

```
BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator =(VkBufferImageCopy2 const & rhs)
```

Границы Ctags · строки 18399–18403

```
18401 Записывает в *this значение *reinterpret_cast<BufferImageCopy2 const *>( &rhs )
18402 Возвращает *this
```

<a id="sym-1957098"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18406 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setPNext(const void * pNext_)
```

Границы Ctags · строки 18406–18410

```
18408 Записывает в pNext значение pNext_
18409 Возвращает *this
```

<a id="sym-1957099"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18412 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setPNext(const void * pNext_)
```

Границы Ctags · строки 18412–18416

```
18414 Записывает в pNext значение pNext_
18415 Возвращает std::move( *this )
```

<a id="sym-1957100"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18418 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferOffset(DeviceSize bufferOffset_)
```

Границы Ctags · строки 18418–18422

```
18420 Записывает в bufferOffset значение bufferOffset_
18421 Возвращает *this
```

<a id="sym-1957101"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18424 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferOffset(DeviceSize bufferOffset_)
```

Границы Ctags · строки 18424–18428

```
18426 Записывает в bufferOffset значение bufferOffset_
18427 Возвращает std::move( *this )
```

<a id="sym-1957102"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferRowLength

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18430 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferRowLength(uint32_t bufferRowLength_)
```

Границы Ctags · строки 18430–18434

```
18432 Записывает в bufferRowLength значение bufferRowLength_
18433 Возвращает *this
```

<a id="sym-1957103"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferRowLength

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18436 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferRowLength(uint32_t bufferRowLength_)
```

Границы Ctags · строки 18436–18440

```
18438 Записывает в bufferRowLength значение bufferRowLength_
18439 Возвращает std::move( *this )
```

<a id="sym-1957104"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferImageHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18442 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferImageHeight(uint32_t bufferImageHeight_)
```

Границы Ctags · строки 18442–18446

```
18444 Записывает в bufferImageHeight значение bufferImageHeight_
18445 Возвращает *this
```

<a id="sym-1957105"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferImageHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18448 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setBufferImageHeight(uint32_t bufferImageHeight_)
```

Границы Ctags · строки 18448–18452

```
18450 Записывает в bufferImageHeight значение bufferImageHeight_
18451 Возвращает std::move( *this )
```

<a id="sym-1957106"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18454 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageSubresource(ImageSubresourceLayers const & imageSubresource_)
```

Границы Ctags · строки 18454–18458

```
18456 Записывает в imageSubresource значение imageSubresource_
18457 Возвращает *this
```

<a id="sym-1957107"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18460 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageSubresource(ImageSubresourceLayers const & imageSubresource_)
```

Границы Ctags · строки 18460–18464

```
18462 Записывает в imageSubresource значение imageSubresource_
18463 Возвращает std::move( *this )
```

<a id="sym-1957108"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18466 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageOffset(Offset3D const & imageOffset_)
```

Границы Ctags · строки 18466–18470

```
18468 Записывает в imageOffset значение imageOffset_
18469 Возвращает *this
```

<a id="sym-1957109"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18472 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageOffset(Offset3D const & imageOffset_)
```

Границы Ctags · строки 18472–18476

```
18474 Записывает в imageOffset значение imageOffset_
18475 Возвращает std::move( *this )
```

<a id="sym-1957110"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18478 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 & VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageExtent(Extent3D const & imageExtent_)
```

Границы Ctags · строки 18478–18482

```
18480 Записывает в imageExtent значение imageExtent_
18481 Возвращает *this
```

<a id="sym-1957111"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18484 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferImageCopy2 && VULKAN_HPP_NAMESPACE::BufferImageCopy2::setImageExtent(Extent3D const & imageExtent_)
```

Границы Ctags · строки 18484–18488

```
18486 Записывает в imageExtent значение imageExtent_
18487 Возвращает std::move( *this )
```

<a id="sym-1957112"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18491 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2 const&() const
```

Границы Ctags · строки 18491–18494

```
18493 Возвращает *reinterpret_cast<const VkBufferImageCopy2 *>( this )
```

<a id="sym-1957113"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18496 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2&()
```

Границы Ctags · строки 18496–18499

```
18498 Возвращает *reinterpret_cast<VkBufferImageCopy2 *>( this )
```

<a id="sym-1957114"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18501 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2 const*() const
```

Границы Ctags · строки 18501–18504

```
18503 Возвращает reinterpret_cast<const VkBufferImageCopy2 *>( this )
```

<a id="sym-1957115"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18506 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator VkBufferImageCopy2*()
```

Границы Ctags · строки 18506–18509

```
18508 Возвращает reinterpret_cast<VkBufferImageCopy2 *>( this )
```

<a id="sym-1957116"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18520 · function

```
VULKAN_HPP_NAMESPACE::BufferImageCopy2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, bufferOffset, bufferRowLength, bufferImageHeight, imageSubresource, imageOffset, imageExtent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18520–18523

```
18522 Возвращает std::tie( sType, pNext, bufferOffset, bufferRowLength, bufferImageHeight, imageSubresource, imageOffset, imageExtent )
```

<a id="sym-1957117"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18527 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator <=>(BufferImageCopy2 const &) const
```

Явное объявление · строки 18527–18527

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957118"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18529 · function

```
bool VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator ==(BufferImageCopy2 const & rhs) const
```

AST · строки 18529–18538

```
18531 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
18532   Возвращает this->reflect() == rhs.reflect()
18533   Ветка препроцессора — # else
18534     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( bufferOffset == rhs.bufferOffset ) && ( bufferRowLength == rhs.bufferRowLength ) && ( bufferImageHeight == rhs.bufferImageHeight ) && ( imageSubresource == rhs.imageSubresource ) && ( imageOffset == rhs.imageOffset ) && ( imageExtent == rhs.imageExtent )
```

<a id="sym-1957119"></a>

## VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18540 · function

```
bool VULKAN_HPP_NAMESPACE::BufferImageCopy2::operator !=(BufferImageCopy2 const & rhs) const
```

AST · строки 18540–18543

```
18542 Возвращает !operator==( rhs )
```

<a id="sym-1957120"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::BufferMemoryBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18582 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::BufferMemoryBarrier(AccessFlags srcAccessMask_={},AccessFlags dstAccessMask_={},uint32_t srcQueueFamilyIndex_={},uint32_t dstQueueFamilyIndex_={},Buffer buffer_={},DeviceSize offset_={},DeviceSize size_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 18582–18599

```
18598 Пустое тело функции.
```

<a id="sym-1957121"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::BufferMemoryBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18601 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::BufferMemoryBarrier(BufferMemoryBarrier const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957122"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::BufferMemoryBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18603 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::BufferMemoryBarrier(VkBufferMemoryBarrier const & rhs)
```

AST · строки 18603–18605

```
18603 Инициализирует — : BufferMemoryBarrier( *reinterpret_cast<BufferMemoryBarrier const *>( &rhs ) )
18604 Пустое тело функции.
```

<a id="sym-1957123"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18607 · prototype

```
BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator =(BufferMemoryBarrier const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957124"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18610 · function

```
BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator =(VkBufferMemoryBarrier const & rhs)
```

Границы Ctags · строки 18610–18614

```
18612 Записывает в *this значение *reinterpret_cast<BufferMemoryBarrier const *>( &rhs )
18613 Возвращает *this
```

<a id="sym-1957125"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18617 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setPNext(const void * pNext_)
```

Границы Ctags · строки 18617–18621

```
18619 Записывает в pNext значение pNext_
18620 Возвращает *this
```

<a id="sym-1957126"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18623 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setPNext(const void * pNext_)
```

Границы Ctags · строки 18623–18627

```
18625 Записывает в pNext значение pNext_
18626 Возвращает std::move( *this )
```

<a id="sym-1957127"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18629 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 18629–18633

```
18631 Записывает в srcAccessMask значение srcAccessMask_
18632 Возвращает *this
```

<a id="sym-1957128"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18635 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcAccessMask(AccessFlags srcAccessMask_)
```

Границы Ctags · строки 18635–18639

```
18637 Записывает в srcAccessMask значение srcAccessMask_
18638 Возвращает std::move( *this )
```

<a id="sym-1957129"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18641 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 18641–18645

```
18643 Записывает в dstAccessMask значение dstAccessMask_
18644 Возвращает *this
```

<a id="sym-1957130"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18647 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstAccessMask(AccessFlags dstAccessMask_)
```

Границы Ctags · строки 18647–18651

```
18649 Записывает в dstAccessMask значение dstAccessMask_
18650 Возвращает std::move( *this )
```

<a id="sym-1957131"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18653 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcQueueFamilyIndex(uint32_t srcQueueFamilyIndex_)
```

Границы Ctags · строки 18653–18657

```
18655 Записывает в srcQueueFamilyIndex значение srcQueueFamilyIndex_
18656 Возвращает *this
```

<a id="sym-1957132"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18659 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSrcQueueFamilyIndex(uint32_t srcQueueFamilyIndex_)
```

Границы Ctags · строки 18659–18663

```
18661 Записывает в srcQueueFamilyIndex значение srcQueueFamilyIndex_
18662 Возвращает std::move( *this )
```

<a id="sym-1957133"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18665 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstQueueFamilyIndex(uint32_t dstQueueFamilyIndex_)
```

Границы Ctags · строки 18665–18669

```
18667 Записывает в dstQueueFamilyIndex значение dstQueueFamilyIndex_
18668 Возвращает *this
```

<a id="sym-1957134"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18671 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setDstQueueFamilyIndex(uint32_t dstQueueFamilyIndex_)
```

Границы Ctags · строки 18671–18675

```
18673 Записывает в dstQueueFamilyIndex значение dstQueueFamilyIndex_
18674 Возвращает std::move( *this )
```

<a id="sym-1957135"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18677 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 18677–18681

```
18679 Записывает в buffer значение buffer_
18680 Возвращает *this
```

<a id="sym-1957136"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18683 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 18683–18687

```
18685 Записывает в buffer значение buffer_
18686 Возвращает std::move( *this )
```

<a id="sym-1957137"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18689 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 18689–18693

```
18691 Записывает в offset значение offset_
18692 Возвращает *this
```

<a id="sym-1957138"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18695 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 18695–18699

```
18697 Записывает в offset значение offset_
18698 Возвращает std::move( *this )
```

<a id="sym-1957139"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18701 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSize(DeviceSize size_)
```

Границы Ctags · строки 18701–18705

```
18703 Записывает в size значение size_
18704 Возвращает *this
```

<a id="sym-1957140"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18707 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::setSize(DeviceSize size_)
```

Границы Ctags · строки 18707–18711

```
18709 Записывает в size значение size_
18710 Возвращает std::move( *this )
```

<a id="sym-1957141"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18714 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier const&() const
```

Границы Ctags · строки 18714–18717

```
18716 Возвращает *reinterpret_cast<const VkBufferMemoryBarrier *>( this )
```

<a id="sym-1957142"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18719 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier&()
```

Границы Ctags · строки 18719–18722

```
18721 Возвращает *reinterpret_cast<VkBufferMemoryBarrier *>( this )
```

<a id="sym-1957143"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18724 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier const*() const
```

Границы Ctags · строки 18724–18727

```
18726 Возвращает reinterpret_cast<const VkBufferMemoryBarrier *>( this )
```

<a id="sym-1957144"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18729 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator VkBufferMemoryBarrier*()
```

Границы Ctags · строки 18729–18732

```
18731 Возвращает reinterpret_cast<VkBufferMemoryBarrier *>( this )
```

<a id="sym-1957145"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18744 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcAccessMask, dstAccessMask, srcQueueFamilyIndex, dstQueueFamilyIndex, buffer, offset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18744–18747

```
18746 Возвращает std::tie( sType, pNext, srcAccessMask, dstAccessMask, srcQueueFamilyIndex, dstQueueFamilyIndex, buffer, offset, size )
```

<a id="sym-1957146"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18751 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator <=>(BufferMemoryBarrier const &) const
```

Явное объявление · строки 18751–18751

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957147"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18753 · function

```
bool VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator ==(BufferMemoryBarrier const & rhs) const
```

AST · строки 18753–18762

```
18755 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
18756   Возвращает this->reflect() == rhs.reflect()
18757   Ветка препроцессора — # else
18758     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstAccessMask == rhs.dstAccessMask ) && ( srcQueueFamilyIndex == rhs.srcQueueFamilyIndex ) && ( dstQueueFamilyIndex == rhs.dstQueueFamilyIndex ) && ( buffer == rhs.buffer ) && ( offset == rhs.offset ) && ( size == rhs.size )
```

<a id="sym-1957148"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18764 · function

```
bool VULKAN_HPP_NAMESPACE::BufferMemoryBarrier::operator !=(BufferMemoryBarrier const & rhs) const
```

AST · строки 18764–18767

```
18766 Возвращает !operator==( rhs )
```

<a id="sym-1957149"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::BufferMemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18805 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::BufferMemoryBarrier2(PipelineStageFlags2 srcStageMask_={},AccessFlags2 srcAccessMask_={},PipelineStageFlags2 dstStageMask_={},AccessFlags2 dstAccessMask_={},uint32_t srcQueueFamilyIndex_={},uint32_t dstQueueFamilyIndex_={},Buffer buffer_={},DeviceSize offset_={},DeviceSize size_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 18805–18826

```
18825 Пустое тело функции.
```

<a id="sym-1957150"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::BufferMemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18828 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::BufferMemoryBarrier2(BufferMemoryBarrier2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957151"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::BufferMemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18830 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::BufferMemoryBarrier2(VkBufferMemoryBarrier2 const & rhs)
```

AST · строки 18830–18833

```
18831 Инициализирует — : BufferMemoryBarrier2( *reinterpret_cast<BufferMemoryBarrier2 const *>( &rhs ) )
18832 Пустое тело функции.
```

<a id="sym-1957152"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18835 · prototype

```
BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator =(BufferMemoryBarrier2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957153"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18838 · function

```
BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator =(VkBufferMemoryBarrier2 const & rhs)
```

Границы Ctags · строки 18838–18842

```
18840 Записывает в *this значение *reinterpret_cast<BufferMemoryBarrier2 const *>( &rhs )
18841 Возвращает *this
```

<a id="sym-1957154"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18845 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setPNext(const void * pNext_)
```

Границы Ctags · строки 18845–18849

```
18847 Записывает в pNext значение pNext_
18848 Возвращает *this
```

<a id="sym-1957155"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18851 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setPNext(const void * pNext_)
```

Границы Ctags · строки 18851–18855

```
18853 Записывает в pNext значение pNext_
18854 Возвращает std::move( *this )
```

<a id="sym-1957156"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18857 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 18857–18861

```
18859 Записывает в srcStageMask значение srcStageMask_
18860 Возвращает *this
```

<a id="sym-1957157"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18863 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 18863–18867

```
18865 Записывает в srcStageMask значение srcStageMask_
18866 Возвращает std::move( *this )
```

<a id="sym-1957158"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18869 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 18869–18873

```
18871 Записывает в srcAccessMask значение srcAccessMask_
18872 Возвращает *this
```

<a id="sym-1957159"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18875 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 18875–18879

```
18877 Записывает в srcAccessMask значение srcAccessMask_
18878 Возвращает std::move( *this )
```

<a id="sym-1957160"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18881 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 18881–18885

```
18883 Записывает в dstStageMask значение dstStageMask_
18884 Возвращает *this
```

<a id="sym-1957161"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18887 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 18887–18891

```
18889 Записывает в dstStageMask значение dstStageMask_
18890 Возвращает std::move( *this )
```

<a id="sym-1957162"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18893 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 18893–18897

```
18895 Записывает в dstAccessMask значение dstAccessMask_
18896 Возвращает *this
```

<a id="sym-1957163"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18899 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 18899–18903

```
18901 Записывает в dstAccessMask значение dstAccessMask_
18902 Возвращает std::move( *this )
```

<a id="sym-1957164"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18905 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcQueueFamilyIndex(uint32_t srcQueueFamilyIndex_)
```

Границы Ctags · строки 18905–18909

```
18907 Записывает в srcQueueFamilyIndex значение srcQueueFamilyIndex_
18908 Возвращает *this
```

<a id="sym-1957165"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18911 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSrcQueueFamilyIndex(uint32_t srcQueueFamilyIndex_)
```

Границы Ctags · строки 18911–18915

```
18913 Записывает в srcQueueFamilyIndex значение srcQueueFamilyIndex_
18914 Возвращает std::move( *this )
```

<a id="sym-1957166"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18917 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstQueueFamilyIndex(uint32_t dstQueueFamilyIndex_)
```

Границы Ctags · строки 18917–18921

```
18919 Записывает в dstQueueFamilyIndex значение dstQueueFamilyIndex_
18920 Возвращает *this
```

<a id="sym-1957167"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18923 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setDstQueueFamilyIndex(uint32_t dstQueueFamilyIndex_)
```

Границы Ctags · строки 18923–18927

```
18925 Записывает в dstQueueFamilyIndex значение dstQueueFamilyIndex_
18926 Возвращает std::move( *this )
```

<a id="sym-1957168"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18929 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 18929–18933

```
18931 Записывает в buffer значение buffer_
18932 Возвращает *this
```

<a id="sym-1957169"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18935 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 18935–18939

```
18937 Записывает в buffer значение buffer_
18938 Возвращает std::move( *this )
```

<a id="sym-1957170"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18941 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 18941–18945

```
18943 Записывает в offset значение offset_
18944 Возвращает *this
```

<a id="sym-1957171"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18947 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 18947–18951

```
18949 Записывает в offset значение offset_
18950 Возвращает std::move( *this )
```

<a id="sym-1957172"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18953 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 & VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSize(DeviceSize size_)
```

Границы Ctags · строки 18953–18957

```
18955 Записывает в size значение size_
18956 Возвращает *this
```

<a id="sym-1957173"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18959 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryBarrier2 && VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::setSize(DeviceSize size_)
```

Границы Ctags · строки 18959–18963

```
18961 Записывает в size значение size_
18962 Возвращает std::move( *this )
```

<a id="sym-1957174"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18966 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2 const&() const
```

Границы Ctags · строки 18966–18969

```
18968 Возвращает *reinterpret_cast<const VkBufferMemoryBarrier2 *>( this )
```

<a id="sym-1957175"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18971 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2&()
```

Границы Ctags · строки 18971–18974

```
18973 Возвращает *reinterpret_cast<VkBufferMemoryBarrier2 *>( this )
```

<a id="sym-1957176"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18976 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2 const*() const
```

Границы Ctags · строки 18976–18979

```
18978 Возвращает reinterpret_cast<const VkBufferMemoryBarrier2 *>( this )
```

<a id="sym-1957177"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18981 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator VkBufferMemoryBarrier2*()
```

Границы Ctags · строки 18981–18984

```
18983 Возвращает reinterpret_cast<VkBufferMemoryBarrier2 *>( this )
```

<a id="sym-1957178"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 18998 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcStageMask, srcAccessMask, dstStageMask, dstAccessMask, srcQueueFamilyIndex, dstQueueFamilyIndex, buffer, offset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18998–19001

```
19000 Возвращает std::tie( sType, pNext, srcStageMask, srcAccessMask, dstStageMask, dstAccessMask, srcQueueFamilyIndex, dstQueueFamilyIndex, buffer, offset, size )
```

<a id="sym-1957179"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19005 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator <=>(BufferMemoryBarrier2 const &) const
```

Явное объявление · строки 19005–19005

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957180"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19007 · function

```
bool VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator ==(BufferMemoryBarrier2 const & rhs) const
```

AST · строки 19007–19016

```
19009 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19010   Возвращает this->reflect() == rhs.reflect()
19011   Ветка препроцессора — # else
19012     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcStageMask == rhs.srcStageMask ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstStageMask == rhs.dstStageMask ) && ( dstAccessMask == rhs.dstAccessMask ) && ( srcQueueFamilyIndex == rhs.srcQueueFamilyIndex ) && ( dstQueueFamilyIndex == rhs.dstQueueFamilyIndex ) && ( buffer == rhs.buffer ) && ( offset == rhs.offset ) && ( size == rhs.size )
```

<a id="sym-1957181"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19018 · function

```
bool VULKAN_HPP_NAMESPACE::BufferMemoryBarrier2::operator !=(BufferMemoryBarrier2 const & rhs) const
```

AST · строки 19018–19021

```
19020 Возвращает !operator==( rhs )
```

<a id="sym-1957182"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::BufferMemoryRequirementsInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19064 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::BufferMemoryRequirementsInfo2(Buffer buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 19064–19068

```
19067 Пустое тело функции.
```

<a id="sym-1957183"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::BufferMemoryRequirementsInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19070 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::BufferMemoryRequirementsInfo2(BufferMemoryRequirementsInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957184"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::BufferMemoryRequirementsInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19072 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::BufferMemoryRequirementsInfo2(VkBufferMemoryRequirementsInfo2 const & rhs)
```

AST · строки 19072–19075

```
19073 Инициализирует — : BufferMemoryRequirementsInfo2( *reinterpret_cast<BufferMemoryRequirementsInfo2 const *>( &rhs ) )
19074 Пустое тело функции.
```

<a id="sym-1957185"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19077 · prototype

```
BufferMemoryRequirementsInfo2 & VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator =(BufferMemoryRequirementsInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957186"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19080 · function

```
BufferMemoryRequirementsInfo2 & VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator =(VkBufferMemoryRequirementsInfo2 const & rhs)
```

Границы Ctags · строки 19080–19084

```
19082 Записывает в *this значение *reinterpret_cast<BufferMemoryRequirementsInfo2 const *>( &rhs )
19083 Возвращает *this
```

<a id="sym-1957187"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19087 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryRequirementsInfo2 & VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 19087–19091

```
19089 Записывает в pNext значение pNext_
19090 Возвращает *this
```

<a id="sym-1957188"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19093 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryRequirementsInfo2 && VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 19093–19097

```
19095 Записывает в pNext значение pNext_
19096 Возвращает std::move( *this )
```

<a id="sym-1957189"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19099 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryRequirementsInfo2 & VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 19099–19103

```
19101 Записывает в buffer значение buffer_
19102 Возвращает *this
```

<a id="sym-1957190"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19105 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferMemoryRequirementsInfo2 && VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 19105–19109

```
19107 Записывает в buffer значение buffer_
19108 Возвращает std::move( *this )
```

<a id="sym-1957191"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19112 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2 const&() const
```

Границы Ctags · строки 19112–19115

```
19114 Возвращает *reinterpret_cast<const VkBufferMemoryRequirementsInfo2 *>( this )
```

<a id="sym-1957192"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19117 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2&()
```

Границы Ctags · строки 19117–19120

```
19119 Возвращает *reinterpret_cast<VkBufferMemoryRequirementsInfo2 *>( this )
```

<a id="sym-1957193"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19122 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2 const*() const
```

Границы Ctags · строки 19122–19125

```
19124 Возвращает reinterpret_cast<const VkBufferMemoryRequirementsInfo2 *>( this )
```

<a id="sym-1957194"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19127 · function

```
VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator VkBufferMemoryRequirementsInfo2*()
```

Границы Ctags · строки 19127–19130

```
19129 Возвращает reinterpret_cast<VkBufferMemoryRequirementsInfo2 *>( this )
```

<a id="sym-1957195"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19133 · function

```
std::tuple<StructureType const &,const void * const &,Buffer const &> VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19133–19136

```
19135 Возвращает std::tie( sType, pNext, buffer )
```

<a id="sym-1957196"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19140 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator <=>(BufferMemoryRequirementsInfo2 const &) const
```

Явное объявление · строки 19140–19140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957197"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19142 · function

```
bool VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator ==(BufferMemoryRequirementsInfo2 const & rhs) const
```

AST · строки 19142–19149

```
19144 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19145   Возвращает this->reflect() == rhs.reflect()
19146   Ветка препроцессора — # else
19147     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( buffer == rhs.buffer )
```

<a id="sym-1957198"></a>

## VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19151 · function

```
bool VULKAN_HPP_NAMESPACE::BufferMemoryRequirementsInfo2::operator !=(BufferMemoryRequirementsInfo2 const & rhs) const
```

AST · строки 19151–19154

```
19153 Возвращает !operator==( rhs )
```

<a id="sym-1957199"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::BufferOpaqueCaptureAddressCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19189 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::BufferOpaqueCaptureAddressCreateInfo(uint64_t opaqueCaptureAddress_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 19189–19193

```
19192 Пустое тело функции.
```

<a id="sym-1957200"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::BufferOpaqueCaptureAddressCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19195 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::BufferOpaqueCaptureAddressCreateInfo(BufferOpaqueCaptureAddressCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957201"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::BufferOpaqueCaptureAddressCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19197 · function

```
VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::BufferOpaqueCaptureAddressCreateInfo(VkBufferOpaqueCaptureAddressCreateInfo const & rhs)
```

AST · строки 19197–19200

```
19198 Инициализирует — : BufferOpaqueCaptureAddressCreateInfo( *reinterpret_cast<BufferOpaqueCaptureAddressCreateInfo const *>( &rhs ) )
19199 Пустое тело функции.
```

<a id="sym-1957202"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19202 · prototype

```
BufferOpaqueCaptureAddressCreateInfo & VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator =(BufferOpaqueCaptureAddressCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957203"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19205 · function

```
BufferOpaqueCaptureAddressCreateInfo & VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator =(VkBufferOpaqueCaptureAddressCreateInfo const & rhs)
```

Границы Ctags · строки 19205–19209

```
19207 Записывает в *this значение *reinterpret_cast<BufferOpaqueCaptureAddressCreateInfo const *>( &rhs )
19208 Возвращает *this
```

<a id="sym-1957204"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19212 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferOpaqueCaptureAddressCreateInfo & VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 19212–19216

```
19214 Записывает в pNext значение pNext_
19215 Возвращает *this
```

<a id="sym-1957205"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19218 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferOpaqueCaptureAddressCreateInfo && VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 19218–19222

```
19220 Записывает в pNext значение pNext_
19221 Возвращает std::move( *this )
```

<a id="sym-1957206"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19224 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferOpaqueCaptureAddressCreateInfo & VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setOpaqueCaptureAddress(uint64_t opaqueCaptureAddress_)
```

Границы Ctags · строки 19224–19228

```
19226 Записывает в opaqueCaptureAddress значение opaqueCaptureAddress_
19227 Возвращает *this
```

<a id="sym-1957207"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19230 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferOpaqueCaptureAddressCreateInfo && VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::setOpaqueCaptureAddress(uint64_t opaqueCaptureAddress_)
```

Границы Ctags · строки 19230–19234

```
19232 Записывает в opaqueCaptureAddress значение opaqueCaptureAddress_
19233 Возвращает std::move( *this )
```

<a id="sym-1957208"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19237 · function

```
VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo const&() const
```

Границы Ctags · строки 19237–19240

```
19239 Возвращает *reinterpret_cast<const VkBufferOpaqueCaptureAddressCreateInfo *>( this )
```

<a id="sym-1957209"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19242 · function

```
VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo&()
```

Границы Ctags · строки 19242–19245

```
19244 Возвращает *reinterpret_cast<VkBufferOpaqueCaptureAddressCreateInfo *>( this )
```

<a id="sym-1957210"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19247 · function

```
VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo const*() const
```

Границы Ctags · строки 19247–19250

```
19249 Возвращает reinterpret_cast<const VkBufferOpaqueCaptureAddressCreateInfo *>( this )
```

<a id="sym-1957211"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19252 · function

```
VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator VkBufferOpaqueCaptureAddressCreateInfo*()
```

Границы Ctags · строки 19252–19255

```
19254 Возвращает reinterpret_cast<VkBufferOpaqueCaptureAddressCreateInfo *>( this )
```

<a id="sym-1957212"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19258 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, opaqueCaptureAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19258–19261

```
19260 Возвращает std::tie( sType, pNext, opaqueCaptureAddress )
```

<a id="sym-1957213"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19265 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator <=>(BufferOpaqueCaptureAddressCreateInfo const &) const
```

Явное объявление · строки 19265–19265

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957214"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19267 · function

```
bool VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator ==(BufferOpaqueCaptureAddressCreateInfo const & rhs) const
```

AST · строки 19267–19274

```
19269 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19270   Возвращает this->reflect() == rhs.reflect()
19271   Ветка препроцессора — # else
19272     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( opaqueCaptureAddress == rhs.opaqueCaptureAddress )
```

<a id="sym-1957215"></a>

## VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19276 · function

```
bool VULKAN_HPP_NAMESPACE::BufferOpaqueCaptureAddressCreateInfo::operator !=(BufferOpaqueCaptureAddressCreateInfo const & rhs) const
```

AST · строки 19276–19279

```
19278 Возвращает !operator==( rhs )
```

<a id="sym-1957216"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::BufferUsageFlags2CreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19313 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::BufferUsageFlags2CreateInfo(BufferUsageFlags2 usage_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 19313–19317

```
19316 Пустое тело функции.
```

<a id="sym-1957217"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::BufferUsageFlags2CreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19319 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::BufferUsageFlags2CreateInfo(BufferUsageFlags2CreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957218"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::BufferUsageFlags2CreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19321 · function

```
VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::BufferUsageFlags2CreateInfo(VkBufferUsageFlags2CreateInfo const & rhs)
```

AST · строки 19321–19324

```
19322 Инициализирует — : BufferUsageFlags2CreateInfo( *reinterpret_cast<BufferUsageFlags2CreateInfo const *>( &rhs ) )
19323 Пустое тело функции.
```

<a id="sym-1957219"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19326 · prototype

```
BufferUsageFlags2CreateInfo & VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator =(BufferUsageFlags2CreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957220"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19329 · function

```
BufferUsageFlags2CreateInfo & VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator =(VkBufferUsageFlags2CreateInfo const & rhs)
```

Границы Ctags · строки 19329–19333

```
19331 Записывает в *this значение *reinterpret_cast<BufferUsageFlags2CreateInfo const *>( &rhs )
19332 Возвращает *this
```

<a id="sym-1957221"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19336 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferUsageFlags2CreateInfo & VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 19336–19340

```
19338 Записывает в pNext значение pNext_
19339 Возвращает *this
```

<a id="sym-1957222"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19342 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferUsageFlags2CreateInfo && VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 19342–19346

```
19344 Записывает в pNext значение pNext_
19345 Возвращает std::move( *this )
```

<a id="sym-1957223"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19348 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferUsageFlags2CreateInfo & VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setUsage(BufferUsageFlags2 usage_)
```

Границы Ctags · строки 19348–19352

```
19350 Записывает в usage значение usage_
19351 Возвращает *this
```

<a id="sym-1957224"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19354 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferUsageFlags2CreateInfo && VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::setUsage(BufferUsageFlags2 usage_)
```

Границы Ctags · строки 19354–19358

```
19356 Записывает в usage значение usage_
19357 Возвращает std::move( *this )
```

<a id="sym-1957225"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19361 · function

```
VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo const&() const
```

Границы Ctags · строки 19361–19364

```
19363 Возвращает *reinterpret_cast<const VkBufferUsageFlags2CreateInfo *>( this )
```

<a id="sym-1957226"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19366 · function

```
VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo&()
```

Границы Ctags · строки 19366–19369

```
19368 Возвращает *reinterpret_cast<VkBufferUsageFlags2CreateInfo *>( this )
```

<a id="sym-1957227"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19371 · function

```
VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo const*() const
```

Границы Ctags · строки 19371–19374

```
19373 Возвращает reinterpret_cast<const VkBufferUsageFlags2CreateInfo *>( this )
```

<a id="sym-1957228"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19376 · function

```
VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator VkBufferUsageFlags2CreateInfo*()
```

Границы Ctags · строки 19376–19379

```
19378 Возвращает reinterpret_cast<VkBufferUsageFlags2CreateInfo *>( this )
```

<a id="sym-1957229"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19382 · function

```
std::tuple<StructureType const &,const void * const &,BufferUsageFlags2 const &> VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, usage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19382–19385

```
19384 Возвращает std::tie( sType, pNext, usage )
```

<a id="sym-1957230"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19389 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator <=>(BufferUsageFlags2CreateInfo const &) const
```

Явное объявление · строки 19389–19389

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957231"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19391 · function

```
bool VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator ==(BufferUsageFlags2CreateInfo const & rhs) const
```

AST · строки 19391–19398

```
19393 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19394   Возвращает this->reflect() == rhs.reflect()
19395   Ветка препроцессора — # else
19396     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( usage == rhs.usage )
```

<a id="sym-1957232"></a>

## VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19400 · function

```
bool VULKAN_HPP_NAMESPACE::BufferUsageFlags2CreateInfo::operator !=(BufferUsageFlags2CreateInfo const & rhs) const
```

AST · строки 19400–19403

```
19402 Возвращает !operator==( rhs )
```

<a id="sym-1957233"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::BufferViewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19437 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::BufferViewCreateInfo(BufferViewCreateFlags flags_={},Buffer buffer_={},Format format_=Format::eUndefined,DeviceSize offset_={},DeviceSize range_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 19437–19450

```
19449 Пустое тело функции.
```

<a id="sym-1957234"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::BufferViewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19452 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::BufferViewCreateInfo(BufferViewCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957235"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::BufferViewCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19454 · function

```
VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::BufferViewCreateInfo(VkBufferViewCreateInfo const & rhs)
```

AST · строки 19454–19457

```
19455 Инициализирует — : BufferViewCreateInfo( *reinterpret_cast<BufferViewCreateInfo const *>( &rhs ) )
19456 Пустое тело функции.
```

<a id="sym-1957236"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19459 · prototype

```
BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator =(BufferViewCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957237"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19462 · function

```
BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator =(VkBufferViewCreateInfo const & rhs)
```

Границы Ctags · строки 19462–19466

```
19464 Записывает в *this значение *reinterpret_cast<BufferViewCreateInfo const *>( &rhs )
19465 Возвращает *this
```

<a id="sym-1957238"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19469 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 19469–19473

```
19471 Записывает в pNext значение pNext_
19472 Возвращает *this
```

<a id="sym-1957239"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19475 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo && VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 19475–19479

```
19477 Записывает в pNext значение pNext_
19478 Возвращает std::move( *this )
```

<a id="sym-1957240"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19481 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFlags(BufferViewCreateFlags flags_)
```

Границы Ctags · строки 19481–19485

```
19483 Записывает в flags значение flags_
19484 Возвращает *this
```

<a id="sym-1957241"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19487 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo && VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFlags(BufferViewCreateFlags flags_)
```

Границы Ctags · строки 19487–19491

```
19489 Записывает в flags значение flags_
19490 Возвращает std::move( *this )
```

<a id="sym-1957242"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19493 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 19493–19497

```
19495 Записывает в buffer значение buffer_
19496 Возвращает *this
```

<a id="sym-1957243"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19499 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo && VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 19499–19503

```
19501 Записывает в buffer значение buffer_
19502 Возвращает std::move( *this )
```

<a id="sym-1957244"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19505 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFormat(Format format_)
```

Границы Ctags · строки 19505–19509

```
19507 Записывает в format значение format_
19508 Возвращает *this
```

<a id="sym-1957245"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19511 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo && VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setFormat(Format format_)
```

Границы Ctags · строки 19511–19515

```
19513 Записывает в format значение format_
19514 Возвращает std::move( *this )
```

<a id="sym-1957246"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19517 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 19517–19521

```
19519 Записывает в offset значение offset_
19520 Возвращает *this
```

<a id="sym-1957247"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19523 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo && VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 19523–19527

```
19525 Записывает в offset значение offset_
19526 Возвращает std::move( *this )
```

<a id="sym-1957248"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19529 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo & VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setRange(DeviceSize range_)
```

Границы Ctags · строки 19529–19533

```
19531 Записывает в range значение range_
19532 Возвращает *this
```

<a id="sym-1957249"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19535 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferViewCreateInfo && VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::setRange(DeviceSize range_)
```

Границы Ctags · строки 19535–19539

```
19537 Записывает в range значение range_
19538 Возвращает std::move( *this )
```

<a id="sym-1957250"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19542 · function

```
VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo const&() const
```

Границы Ctags · строки 19542–19545

```
19544 Возвращает *reinterpret_cast<const VkBufferViewCreateInfo *>( this )
```

<a id="sym-1957251"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19547 · function

```
VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo&()
```

Границы Ctags · строки 19547–19550

```
19549 Возвращает *reinterpret_cast<VkBufferViewCreateInfo *>( this )
```

<a id="sym-1957252"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19552 · function

```
VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo const*() const
```

Границы Ctags · строки 19552–19555

```
19554 Возвращает reinterpret_cast<const VkBufferViewCreateInfo *>( this )
```

<a id="sym-1957253"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19557 · function

```
VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator VkBufferViewCreateInfo*()
```

Границы Ctags · строки 19557–19560

```
19559 Возвращает reinterpret_cast<VkBufferViewCreateInfo *>( this )
```

<a id="sym-1957254"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19565 · function

```
VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, buffer, format, offset, range . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19565–19568

```
19567 Возвращает std::tie( sType, pNext, flags, buffer, format, offset, range )
```

<a id="sym-1957255"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19572 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator <=>(BufferViewCreateInfo const &) const
```

Явное объявление · строки 19572–19572

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957256"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19574 · function

```
bool VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator ==(BufferViewCreateInfo const & rhs) const
```

AST · строки 19574–19582

```
19576 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19577   Возвращает this->reflect() == rhs.reflect()
19578   Ветка препроцессора — # else
19579     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( buffer == rhs.buffer ) && ( format == rhs.format ) && ( offset == rhs.offset ) && ( range == rhs.range )
```

<a id="sym-1957257"></a>

## VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19584 · function

```
bool VULKAN_HPP_NAMESPACE::BufferViewCreateInfo::operator !=(BufferViewCreateInfo const & rhs) const
```

AST · строки 19584–19587

```
19586 Возвращает !operator==( rhs )
```

<a id="sym-1957258"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::StridedDeviceAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19620 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::StridedDeviceAddressNV(DeviceAddress startAddress_={},DeviceSize strideInBytes_={} )
```

Границы Ctags · строки 19620–19624

```
19623 Пустое тело функции.
```

<a id="sym-1957259"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::StridedDeviceAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19626 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::StridedDeviceAddressNV(StridedDeviceAddressNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957260"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::StridedDeviceAddressNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19628 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::StridedDeviceAddressNV(VkStridedDeviceAddressNV const & rhs)
```

AST · строки 19628–19631

```
19629 Инициализирует — : StridedDeviceAddressNV( *reinterpret_cast<StridedDeviceAddressNV const *>( &rhs ) )
19630 Пустое тело функции.
```

<a id="sym-1957261"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19633 · prototype

```
StridedDeviceAddressNV & VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator =(StridedDeviceAddressNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957262"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19636 · function

```
StridedDeviceAddressNV & VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator =(VkStridedDeviceAddressNV const & rhs)
```

Границы Ctags · строки 19636–19640

```
19638 Записывает в *this значение *reinterpret_cast<StridedDeviceAddressNV const *>( &rhs )
19639 Возвращает *this
```

<a id="sym-1957263"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStartAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19643 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressNV & VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStartAddress(DeviceAddress startAddress_)
```

Границы Ctags · строки 19643–19647

```
19645 Записывает в startAddress значение startAddress_
19646 Возвращает *this
```

<a id="sym-1957264"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStartAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19649 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressNV && VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStartAddress(DeviceAddress startAddress_)
```

Границы Ctags · строки 19649–19653

```
19651 Записывает в startAddress значение startAddress_
19652 Возвращает std::move( *this )
```

<a id="sym-1957265"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStrideInBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19655 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressNV & VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStrideInBytes(DeviceSize strideInBytes_)
```

Границы Ctags · строки 19655–19659

```
19657 Записывает в strideInBytes значение strideInBytes_
19658 Возвращает *this
```

<a id="sym-1957266"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStrideInBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19661 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressNV && VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::setStrideInBytes(DeviceSize strideInBytes_)
```

Границы Ctags · строки 19661–19665

```
19663 Записывает в strideInBytes значение strideInBytes_
19664 Возвращает std::move( *this )
```

<a id="sym-1957267"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19668 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV const&() const
```

Границы Ctags · строки 19668–19671

```
19670 Возвращает *reinterpret_cast<const VkStridedDeviceAddressNV *>( this )
```

<a id="sym-1957268"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19673 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV&()
```

Границы Ctags · строки 19673–19676

```
19675 Возвращает *reinterpret_cast<VkStridedDeviceAddressNV *>( this )
```

<a id="sym-1957269"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19678 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV const*() const
```

Границы Ctags · строки 19678–19681

```
19680 Возвращает reinterpret_cast<const VkStridedDeviceAddressNV *>( this )
```

<a id="sym-1957270"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19683 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator VkStridedDeviceAddressNV*()
```

Границы Ctags · строки 19683–19686

```
19685 Возвращает reinterpret_cast<VkStridedDeviceAddressNV *>( this )
```

<a id="sym-1957271"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19689 · function

```
std::tuple<DeviceAddress const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::reflect() const
```

Возвращает результат std::tie с аргументами  startAddress, strideInBytes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19689–19692

```
19691 Возвращает std::tie( startAddress, strideInBytes )
```

<a id="sym-1957272"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19696 · prototype

```
auto VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator <=>(StridedDeviceAddressNV const &) const
```

Явное объявление · строки 19696–19696

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957273"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19698 · function

```
bool VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator ==(StridedDeviceAddressNV const & rhs) const
```

AST · строки 19698–19705

```
19700 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19701   Возвращает this->reflect() == rhs.reflect()
19702   Ветка препроцессора — # else
19703     Возвращает ( startAddress == rhs.startAddress ) && ( strideInBytes == rhs.strideInBytes )
```

<a id="sym-1957274"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19707 · function

```
bool VULKAN_HPP_NAMESPACE::StridedDeviceAddressNV::operator !=(StridedDeviceAddressNV const & rhs) const
```

AST · строки 19707–19710

```
19709 Возвращает !operator==( rhs )
```

<a id="sym-1957275"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::BuildPartitionedAccelerationStructureIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19733 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::BuildPartitionedAccelerationStructureIndirectCommandNV(PartitionedAccelerationStructureOpTypeNV opType_=PartitionedAccelerationStructureOpTypeNV::eWriteInstance,uint32_t argCount_={},StridedDeviceAddressNV argData_={} )
```

Границы Ctags · строки 19733–19741

```
19740 Пустое тело функции.
```

<a id="sym-1957276"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::BuildPartitionedAccelerationStructureIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19743 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::BuildPartitionedAccelerationStructureIndirectCommandNV(BuildPartitionedAccelerationStructureIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957277"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::BuildPartitionedAccelerationStructureIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19746 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::BuildPartitionedAccelerationStructureIndirectCommandNV(VkBuildPartitionedAccelerationStructureIndirectCommandNV const & rhs)
```

AST · строки 19746–19749

```
19747 Инициализирует — : BuildPartitionedAccelerationStructureIndirectCommandNV( *reinterpret_cast<BuildPartitionedAccelerationStructureIndirectCommandNV const *>( &rhs ) )
19748 Пустое тело функции.
```

<a id="sym-1957278"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19752 · prototype

```
BuildPartitionedAccelerationStructureIndirectCommandNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator =(BuildPartitionedAccelerationStructureIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957279"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19756 · function

```
BuildPartitionedAccelerationStructureIndirectCommandNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator =(VkBuildPartitionedAccelerationStructureIndirectCommandNV const & rhs)
```

AST · строки 19756–19760

```
19758 Записывает в *this значение *reinterpret_cast<BuildPartitionedAccelerationStructureIndirectCommandNV const *>( &rhs )
19759 Возвращает *this
```

<a id="sym-1957280"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setOpType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19763 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureIndirectCommandNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setOpType(PartitionedAccelerationStructureOpTypeNV opType_)
```

Границы Ctags · строки 19763–19768

```
19766 Записывает в opType значение opType_
19767 Возвращает *this
```

<a id="sym-1957281"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setOpType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19770 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureIndirectCommandNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setOpType(PartitionedAccelerationStructureOpTypeNV opType_)
```

Границы Ctags · строки 19770–19775

```
19773 Записывает в opType значение opType_
19774 Возвращает std::move( *this )
```

<a id="sym-1957282"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19777 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureIndirectCommandNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgCount(uint32_t argCount_)
```

Границы Ctags · строки 19777–19781

```
19779 Записывает в argCount значение argCount_
19780 Возвращает *this
```

<a id="sym-1957283"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19783 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureIndirectCommandNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgCount(uint32_t argCount_)
```

Границы Ctags · строки 19783–19787

```
19785 Записывает в argCount значение argCount_
19786 Возвращает std::move( *this )
```

<a id="sym-1957284"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19789 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureIndirectCommandNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgData(StridedDeviceAddressNV const & argData_)
```

Границы Ctags · строки 19789–19793

```
19791 Записывает в argData значение argData_
19792 Возвращает *this
```

<a id="sym-1957285"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19795 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureIndirectCommandNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::setArgData(StridedDeviceAddressNV const & argData_)
```

Границы Ctags · строки 19795–19800

```
19798 Записывает в argData значение argData_
19799 Возвращает std::move( *this )
```

<a id="sym-1957286"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19803 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV const&() const
```

Границы Ctags · строки 19803–19806

```
19805 Возвращает *reinterpret_cast<const VkBuildPartitionedAccelerationStructureIndirectCommandNV *>( this )
```

<a id="sym-1957287"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19808 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV&()
```

Границы Ctags · строки 19808–19811

```
19810 Возвращает *reinterpret_cast<VkBuildPartitionedAccelerationStructureIndirectCommandNV *>( this )
```

<a id="sym-1957288"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19813 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV const*() const
```

Границы Ctags · строки 19813–19816

```
19815 Возвращает reinterpret_cast<const VkBuildPartitionedAccelerationStructureIndirectCommandNV *>( this )
```

<a id="sym-1957289"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19818 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator VkBuildPartitionedAccelerationStructureIndirectCommandNV*()
```

Границы Ctags · строки 19818–19821

```
19820 Возвращает reinterpret_cast<VkBuildPartitionedAccelerationStructureIndirectCommandNV *>( this )
```

<a id="sym-1957290"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19824 · function

```
std::tuple<PartitionedAccelerationStructureOpTypeNV const &,uint32_t const &,StridedDeviceAddressNV const &> VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  opType, argCount, argData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19824–19827

```
19826 Возвращает std::tie( opType, argCount, argData )
```

<a id="sym-1957291"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19831 · prototype

```
auto VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator <=>(BuildPartitionedAccelerationStructureIndirectCommandNV const &) const
```

Явное объявление · строки 19831–19831

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957292"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19833 · function

```
bool VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator ==(BuildPartitionedAccelerationStructureIndirectCommandNV const & rhs) const
```

AST · строки 19833–19840

```
19835 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
19836   Возвращает this->reflect() == rhs.reflect()
19837   Ветка препроцессора — # else
19838     Возвращает ( opType == rhs.opType ) && ( argCount == rhs.argCount ) && ( argData == rhs.argData )
```

<a id="sym-1957293"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19842 · function

```
bool VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureIndirectCommandNV::operator !=(BuildPartitionedAccelerationStructureIndirectCommandNV const & rhs) const
```

AST · строки 19842–19845

```
19844 Возвращает !operator==( rhs )
```

<a id="sym-1957294"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::PartitionedAccelerationStructureInstancesInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19872 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::PartitionedAccelerationStructureInstancesInputNV(BuildAccelerationStructureFlagsKHR flags_={},uint32_t instanceCount_={},uint32_t maxInstancePerPartitionCount_={},uint32_t partitionCount_={},uint32_t maxInstanceInGlobalPartitionCount_={},void * pNext_=nullptr)
```

Границы Ctags · строки 19872–19885

```
19884 Пустое тело функции.
```

<a id="sym-1957295"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::PartitionedAccelerationStructureInstancesInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19888 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::PartitionedAccelerationStructureInstancesInputNV(PartitionedAccelerationStructureInstancesInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957296"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::PartitionedAccelerationStructureInstancesInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19890 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::PartitionedAccelerationStructureInstancesInputNV(VkPartitionedAccelerationStructureInstancesInputNV const & rhs)
```

AST · строки 19890–19893

```
19891 Инициализирует — : PartitionedAccelerationStructureInstancesInputNV( *reinterpret_cast<PartitionedAccelerationStructureInstancesInputNV const *>( &rhs ) )
19892 Пустое тело функции.
```

<a id="sym-1957297"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19895 · prototype

```
PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator =(PartitionedAccelerationStructureInstancesInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957298"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19898 · function

```
PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator =(VkPartitionedAccelerationStructureInstancesInputNV const & rhs)
```

Границы Ctags · строки 19898–19902

```
19900 Записывает в *this значение *reinterpret_cast<PartitionedAccelerationStructureInstancesInputNV const *>( &rhs )
19901 Возвращает *this
```

<a id="sym-1957299"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19905 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 19905–19909

```
19907 Записывает в pNext значение pNext_
19908 Возвращает *this
```

<a id="sym-1957300"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19911 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 19911–19915

```
19913 Записывает в pNext значение pNext_
19914 Возвращает std::move( *this )
```

<a id="sym-1957301"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19917 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setFlags(BuildAccelerationStructureFlagsKHR flags_)
```

Границы Ctags · строки 19917–19921

```
19919 Записывает в flags значение flags_
19920 Возвращает *this
```

<a id="sym-1957302"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19923 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setFlags(BuildAccelerationStructureFlagsKHR flags_)
```

Границы Ctags · строки 19923–19927

```
19925 Записывает в flags значение flags_
19926 Возвращает std::move( *this )
```

<a id="sym-1957303"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19929 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 19929–19933

```
19931 Записывает в instanceCount значение instanceCount_
19932 Возвращает *this
```

<a id="sym-1957304"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19935 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 19935–19939

```
19937 Записывает в instanceCount значение instanceCount_
19938 Возвращает std::move( *this )
```

<a id="sym-1957305"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstancePerPartitionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19941 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstancePerPartitionCount(uint32_t maxInstancePerPartitionCount_)
```

Границы Ctags · строки 19941–19946

```
19944 Записывает в maxInstancePerPartitionCount значение maxInstancePerPartitionCount_
19945 Возвращает *this
```

<a id="sym-1957306"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstancePerPartitionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19948 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstancePerPartitionCount(uint32_t maxInstancePerPartitionCount_)
```

Границы Ctags · строки 19948–19953

```
19951 Записывает в maxInstancePerPartitionCount значение maxInstancePerPartitionCount_
19952 Возвращает std::move( *this )
```

<a id="sym-1957307"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPartitionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19955 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPartitionCount(uint32_t partitionCount_)
```

Границы Ctags · строки 19955–19959

```
19957 Записывает в partitionCount значение partitionCount_
19958 Возвращает *this
```

<a id="sym-1957308"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPartitionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19961 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setPartitionCount(uint32_t partitionCount_)
```

Границы Ctags · строки 19961–19965

```
19963 Записывает в partitionCount значение partitionCount_
19964 Возвращает std::move( *this )
```

<a id="sym-1957309"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstanceInGlobalPartitionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19968 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstanceInGlobalPartitionCount(uint32_t maxInstanceInGlobalPartitionCount_)
```

AST · строки 19968–19973

```
19971 Записывает в maxInstanceInGlobalPartitionCount значение maxInstanceInGlobalPartitionCount_
19972 Возвращает *this
```

<a id="sym-1957310"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstanceInGlobalPartitionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19976 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureInstancesInputNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::setMaxInstanceInGlobalPartitionCount(uint32_t maxInstanceInGlobalPartitionCount_)
```

AST · строки 19976–19981

```
19979 Записывает в maxInstanceInGlobalPartitionCount значение maxInstanceInGlobalPartitionCount_
19980 Возвращает std::move( *this )
```

<a id="sym-1957311"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19984 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV const&() const
```

Границы Ctags · строки 19984–19987

```
19986 Возвращает *reinterpret_cast<const VkPartitionedAccelerationStructureInstancesInputNV *>( this )
```

<a id="sym-1957312"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19989 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV&()
```

Границы Ctags · строки 19989–19992

```
19991 Возвращает *reinterpret_cast<VkPartitionedAccelerationStructureInstancesInputNV *>( this )
```

<a id="sym-1957313"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19994 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV const*() const
```

Границы Ctags · строки 19994–19997

```
19996 Возвращает reinterpret_cast<const VkPartitionedAccelerationStructureInstancesInputNV *>( this )
```

<a id="sym-1957314"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 19999 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator VkPartitionedAccelerationStructureInstancesInputNV*()
```

Границы Ctags · строки 19999–20002

```
20001 Возвращает reinterpret_cast<VkPartitionedAccelerationStructureInstancesInputNV *>( this )
```

<a id="sym-1957315"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20012 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, instanceCount, maxInstancePerPartitionCount, partitionCount, maxInstanceInGlobalPartitionCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20012–20015

```
20014 Возвращает std::tie( sType, pNext, flags, instanceCount, maxInstancePerPartitionCount, partitionCount, maxInstanceInGlobalPartitionCount )
```

<a id="sym-1957316"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20019 · prototype

```
auto VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator <=>(PartitionedAccelerationStructureInstancesInputNV const &) const
```

Явное объявление · строки 20019–20019

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957317"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20021 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator ==(PartitionedAccelerationStructureInstancesInputNV const & rhs) const
```

AST · строки 20021–20030

```
20023 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
20024   Возвращает this->reflect() == rhs.reflect()
20025   Ветка препроцессора — # else
20026     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( instanceCount == rhs.instanceCount ) && ( maxInstancePerPartitionCount == rhs.maxInstancePerPartitionCount ) && ( partitionCount == rhs.partitionCount ) && ( maxInstanceInGlobalPartitionCount == rhs.maxInstanceInGlobalPartitionCount )
```

<a id="sym-1957318"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20032 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureInstancesInputNV::operator !=(PartitionedAccelerationStructureInstancesInputNV const & rhs) const
```

AST · строки 20032–20035

```
20034 Возвращает !operator==( rhs )
```

<a id="sym-1957319"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::BuildPartitionedAccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20072 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::BuildPartitionedAccelerationStructureInfoNV(PartitionedAccelerationStructureInstancesInputNV input_={},DeviceAddress srcAccelerationStructureData_={},DeviceAddress dstAccelerationStructureData_={},DeviceAddress scratchData_={},DeviceAddress srcInfos_={},DeviceAddress srcInfosCount_={},void * pNext_=nullptr)
```

Границы Ctags · строки 20072–20087

```
20086 Пустое тело функции.
```

<a id="sym-1957320"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::BuildPartitionedAccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20089 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::BuildPartitionedAccelerationStructureInfoNV(BuildPartitionedAccelerationStructureInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957321"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::BuildPartitionedAccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20091 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::BuildPartitionedAccelerationStructureInfoNV(VkBuildPartitionedAccelerationStructureInfoNV const & rhs)
```

AST · строки 20091–20094

```
20092 Инициализирует — : BuildPartitionedAccelerationStructureInfoNV( *reinterpret_cast<BuildPartitionedAccelerationStructureInfoNV const *>( &rhs ) )
20093 Пустое тело функции.
```

<a id="sym-1957322"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20096 · prototype

```
BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator =(BuildPartitionedAccelerationStructureInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957323"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20099 · function

```
BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator =(VkBuildPartitionedAccelerationStructureInfoNV const & rhs)
```

Границы Ctags · строки 20099–20103

```
20101 Записывает в *this значение *reinterpret_cast<BuildPartitionedAccelerationStructureInfoNV const *>( &rhs )
20102 Возвращает *this
```

<a id="sym-1957324"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20106 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 20106–20110

```
20108 Записывает в pNext значение pNext_
20109 Возвращает *this
```

<a id="sym-1957325"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20112 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 20112–20116

```
20114 Записывает в pNext значение pNext_
20115 Возвращает std::move( *this )
```

<a id="sym-1957326"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setInput

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20118 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setInput(PartitionedAccelerationStructureInstancesInputNV const & input_)
```

Границы Ctags · строки 20118–20123

```
20121 Записывает в input значение input_
20122 Возвращает *this
```

<a id="sym-1957327"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setInput

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20125 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setInput(PartitionedAccelerationStructureInstancesInputNV const & input_)
```

Границы Ctags · строки 20125–20130

```
20128 Записывает в input значение input_
20129 Возвращает std::move( *this )
```

<a id="sym-1957328"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcAccelerationStructureData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20132 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcAccelerationStructureData(DeviceAddress srcAccelerationStructureData_)
```

Границы Ctags · строки 20132–20137

```
20135 Записывает в srcAccelerationStructureData значение srcAccelerationStructureData_
20136 Возвращает *this
```

<a id="sym-1957329"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcAccelerationStructureData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20139 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcAccelerationStructureData(DeviceAddress srcAccelerationStructureData_)
```

Границы Ctags · строки 20139–20144

```
20142 Записывает в srcAccelerationStructureData значение srcAccelerationStructureData_
20143 Возвращает std::move( *this )
```

<a id="sym-1957330"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setDstAccelerationStructureData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20146 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setDstAccelerationStructureData(DeviceAddress dstAccelerationStructureData_)
```

Границы Ctags · строки 20146–20151

```
20149 Записывает в dstAccelerationStructureData значение dstAccelerationStructureData_
20150 Возвращает *this
```

<a id="sym-1957331"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setDstAccelerationStructureData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20153 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setDstAccelerationStructureData(DeviceAddress dstAccelerationStructureData_)
```

Границы Ctags · строки 20153–20158

```
20156 Записывает в dstAccelerationStructureData значение dstAccelerationStructureData_
20157 Возвращает std::move( *this )
```

<a id="sym-1957332"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20160 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setScratchData(DeviceAddress scratchData_)
```

Границы Ctags · строки 20160–20164

```
20162 Записывает в scratchData значение scratchData_
20163 Возвращает *this
```

<a id="sym-1957333"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20166 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setScratchData(DeviceAddress scratchData_)
```

Границы Ctags · строки 20166–20170

```
20168 Записывает в scratchData значение scratchData_
20169 Возвращает std::move( *this )
```

<a id="sym-1957334"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20172 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfos(DeviceAddress srcInfos_)
```

Границы Ctags · строки 20172–20176

```
20174 Записывает в srcInfos значение srcInfos_
20175 Возвращает *this
```

<a id="sym-1957335"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20178 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfos(DeviceAddress srcInfos_)
```

Границы Ctags · строки 20178–20182

```
20180 Записывает в srcInfos значение srcInfos_
20181 Возвращает std::move( *this )
```

<a id="sym-1957336"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfosCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20184 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfosCount(DeviceAddress srcInfosCount_)
```

Границы Ctags · строки 20184–20188

```
20186 Записывает в srcInfosCount значение srcInfosCount_
20187 Возвращает *this
```

<a id="sym-1957337"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfosCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20190 · function

```
VULKAN_HPP_CONSTEXPR_14 BuildPartitionedAccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::setSrcInfosCount(DeviceAddress srcInfosCount_)
```

Границы Ctags · строки 20190–20194

```
20192 Записывает в srcInfosCount значение srcInfosCount_
20193 Возвращает std::move( *this )
```

<a id="sym-1957338"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20197 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV const&() const
```

Границы Ctags · строки 20197–20200

```
20199 Возвращает *reinterpret_cast<const VkBuildPartitionedAccelerationStructureInfoNV *>( this )
```

<a id="sym-1957339"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20202 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV&()
```

Границы Ctags · строки 20202–20205

```
20204 Возвращает *reinterpret_cast<VkBuildPartitionedAccelerationStructureInfoNV *>( this )
```

<a id="sym-1957340"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20207 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV const*() const
```

Границы Ctags · строки 20207–20210

```
20209 Возвращает reinterpret_cast<const VkBuildPartitionedAccelerationStructureInfoNV *>( this )
```

<a id="sym-1957341"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20212 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator VkBuildPartitionedAccelerationStructureInfoNV*()
```

Границы Ctags · строки 20212–20215

```
20214 Возвращает reinterpret_cast<VkBuildPartitionedAccelerationStructureInfoNV *>( this )
```

<a id="sym-1957342"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20226 · function

```
VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, input, srcAccelerationStructureData, dstAccelerationStructureData, scratchData, srcInfos, srcInfosCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20226–20229

```
20228 Возвращает std::tie( sType, pNext, input, srcAccelerationStructureData, dstAccelerationStructureData, scratchData, srcInfos, srcInfosCount )
```

<a id="sym-1957343"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20233 · prototype

```
auto VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator <=>(BuildPartitionedAccelerationStructureInfoNV const &) const
```

Явное объявление · строки 20233–20233

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957344"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20235 · function

```
bool VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator ==(BuildPartitionedAccelerationStructureInfoNV const & rhs) const
```

AST · строки 20235–20244

```
20237 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
20238   Возвращает this->reflect() == rhs.reflect()
20239   Ветка препроцессора — # else
20240     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( input == rhs.input ) && ( srcAccelerationStructureData == rhs.srcAccelerationStructureData ) && ( dstAccelerationStructureData == rhs.dstAccelerationStructureData ) && ( scratchData == rhs.scratchData ) && ( srcInfos == rhs.srcInfos ) && ( srcInfosCount == rhs.srcInfosCount )
```

<a id="sym-1957345"></a>

## VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20246 · function

```
bool VULKAN_HPP_NAMESPACE::BuildPartitionedAccelerationStructureInfoNV::operator !=(BuildPartitionedAccelerationStructureInfoNV const & rhs) const
```

AST · строки 20246–20249

```
20248 Возвращает !operator==( rhs )
```

<a id="sym-1957346"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::CalibratedTimestampInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20286 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::CalibratedTimestampInfoKHR(TimeDomainKHR timeDomain_=TimeDomainKHR::eDevice,const void * pNext_=nullptr)
```

Границы Ctags · строки 20286–20290

```
20289 Пустое тело функции.
```

<a id="sym-1957347"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::CalibratedTimestampInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20292 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::CalibratedTimestampInfoKHR(CalibratedTimestampInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957348"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::CalibratedTimestampInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20294 · function

```
VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::CalibratedTimestampInfoKHR(VkCalibratedTimestampInfoKHR const & rhs)
```

AST · строки 20294–20297

```
20295 Инициализирует — : CalibratedTimestampInfoKHR( *reinterpret_cast<CalibratedTimestampInfoKHR const *>( &rhs ) )
20296 Пустое тело функции.
```

<a id="sym-1957349"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20299 · prototype

```
CalibratedTimestampInfoKHR & VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator =(CalibratedTimestampInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957350"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20302 · function

```
CalibratedTimestampInfoKHR & VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator =(VkCalibratedTimestampInfoKHR const & rhs)
```

Границы Ctags · строки 20302–20306

```
20304 Записывает в *this значение *reinterpret_cast<CalibratedTimestampInfoKHR const *>( &rhs )
20305 Возвращает *this
```

<a id="sym-1957351"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20309 · function

```
VULKAN_HPP_CONSTEXPR_14 CalibratedTimestampInfoKHR & VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 20309–20313

```
20311 Записывает в pNext значение pNext_
20312 Возвращает *this
```

<a id="sym-1957352"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20315 · function

```
VULKAN_HPP_CONSTEXPR_14 CalibratedTimestampInfoKHR && VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 20315–20319

```
20317 Записывает в pNext значение pNext_
20318 Возвращает std::move( *this )
```

<a id="sym-1957353"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setTimeDomain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20321 · function

```
VULKAN_HPP_CONSTEXPR_14 CalibratedTimestampInfoKHR & VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setTimeDomain(TimeDomainKHR timeDomain_)
```

Границы Ctags · строки 20321–20325

```
20323 Записывает в timeDomain значение timeDomain_
20324 Возвращает *this
```

<a id="sym-1957354"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setTimeDomain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20327 · function

```
VULKAN_HPP_CONSTEXPR_14 CalibratedTimestampInfoKHR && VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::setTimeDomain(TimeDomainKHR timeDomain_)
```

Границы Ctags · строки 20327–20331

```
20329 Записывает в timeDomain значение timeDomain_
20330 Возвращает std::move( *this )
```

<a id="sym-1957355"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20334 · function

```
VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR const&() const
```

Границы Ctags · строки 20334–20337

```
20336 Возвращает *reinterpret_cast<const VkCalibratedTimestampInfoKHR *>( this )
```

<a id="sym-1957356"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20339 · function

```
VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR&()
```

Границы Ctags · строки 20339–20342

```
20341 Возвращает *reinterpret_cast<VkCalibratedTimestampInfoKHR *>( this )
```

<a id="sym-1957357"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20344 · function

```
VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR const*() const
```

Границы Ctags · строки 20344–20347

```
20346 Возвращает reinterpret_cast<const VkCalibratedTimestampInfoKHR *>( this )
```

<a id="sym-1957358"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20349 · function

```
VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator VkCalibratedTimestampInfoKHR*()
```

Границы Ctags · строки 20349–20352

```
20351 Возвращает reinterpret_cast<VkCalibratedTimestampInfoKHR *>( this )
```

<a id="sym-1957359"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20355 · function

```
std::tuple<StructureType const &,const void * const &,TimeDomainKHR const &> VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, timeDomain . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20355–20358

```
20357 Возвращает std::tie( sType, pNext, timeDomain )
```

<a id="sym-1957360"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20362 · prototype

```
auto VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator <=>(CalibratedTimestampInfoKHR const &) const
```

Явное объявление · строки 20362–20362

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957361"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20364 · function

```
bool VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator ==(CalibratedTimestampInfoKHR const & rhs) const
```

AST · строки 20364–20371

```
20366 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
20367   Возвращает this->reflect() == rhs.reflect()
20368   Ветка препроцессора — # else
20369     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( timeDomain == rhs.timeDomain )
```

<a id="sym-1957362"></a>

## VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20373 · function

```
bool VULKAN_HPP_NAMESPACE::CalibratedTimestampInfoKHR::operator !=(CalibratedTimestampInfoKHR const & rhs) const
```

AST · строки 20373–20376

```
20375 Возвращает !operator==( rhs )
```

<a id="sym-1957363"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::CheckpointData2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20410 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CheckpointData2NV::CheckpointData2NV(PipelineStageFlags2 stage_={},void * pCheckpointMarker_={},void * pNext_=nullptr)
```

Границы Ctags · строки 20410–20415

```
20414 Пустое тело функции.
```

<a id="sym-1957364"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::CheckpointData2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20417 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CheckpointData2NV::CheckpointData2NV(CheckpointData2NV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957365"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::CheckpointData2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20419 · function

```
VULKAN_HPP_NAMESPACE::CheckpointData2NV::CheckpointData2NV(VkCheckpointData2NV const & rhs)
```

AST · строки 20419–20419

```
20419 Инициализирует — : CheckpointData2NV( *reinterpret_cast<CheckpointData2NV const *>( &rhs ) )
20419 Пустое тело функции.
```

<a id="sym-1957366"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20421 · prototype

```
CheckpointData2NV & VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator =(CheckpointData2NV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957367"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20424 · function

```
CheckpointData2NV & VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator =(VkCheckpointData2NV const & rhs)
```

Границы Ctags · строки 20424–20428

```
20426 Записывает в *this значение *reinterpret_cast<CheckpointData2NV const *>( &rhs )
20427 Возвращает *this
```

<a id="sym-1957368"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20430 · function

```
VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV const&() const
```

Границы Ctags · строки 20430–20433

```
20432 Возвращает *reinterpret_cast<const VkCheckpointData2NV *>( this )
```

<a id="sym-1957369"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20435 · function

```
VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV&()
```

Границы Ctags · строки 20435–20438

```
20437 Возвращает *reinterpret_cast<VkCheckpointData2NV *>( this )
```

<a id="sym-1957370"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20440 · function

```
VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV const*() const
```

Границы Ctags · строки 20440–20443

```
20442 Возвращает reinterpret_cast<const VkCheckpointData2NV *>( this )
```

<a id="sym-1957371"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20445 · function

```
VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator VkCheckpointData2NV*()
```

Границы Ctags · строки 20445–20448

```
20447 Возвращает reinterpret_cast<VkCheckpointData2NV *>( this )
```

<a id="sym-1957372"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20451 · function

```
std::tuple<StructureType const &,void * const &,PipelineStageFlags2 const &,void * const &> VULKAN_HPP_NAMESPACE::CheckpointData2NV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stage, pCheckpointMarker . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20451–20454

```
20453 Возвращает std::tie( sType, pNext, stage, pCheckpointMarker )
```

<a id="sym-1957373"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20458 · prototype

```
auto VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator <=>(CheckpointData2NV const &) const
```

Явное объявление · строки 20458–20458

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957374"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20460 · function

```
bool VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator ==(CheckpointData2NV const & rhs) const
```

AST · строки 20460–20467

```
20462 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
20463   Возвращает this->reflect() == rhs.reflect()
20464   Ветка препроцессора — # else
20465     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stage == rhs.stage ) && ( pCheckpointMarker == rhs.pCheckpointMarker )
```

<a id="sym-1957375"></a>

## VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20469 · function

```
bool VULKAN_HPP_NAMESPACE::CheckpointData2NV::operator !=(CheckpointData2NV const & rhs) const
```

AST · строки 20469–20472

```
20471 Возвращает !operator==( rhs )
```

<a id="sym-1957376"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::CheckpointDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20505 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CheckpointDataNV::CheckpointDataNV(PipelineStageFlagBits stage_=PipelineStageFlagBits::eTopOfPipe,void * pCheckpointMarker_={},void * pNext_=nullptr)
```

Границы Ctags · строки 20505–20512

```
20511 Пустое тело функции.
```

<a id="sym-1957377"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::CheckpointDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20514 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CheckpointDataNV::CheckpointDataNV(CheckpointDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957378"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::CheckpointDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20516 · function

```
VULKAN_HPP_NAMESPACE::CheckpointDataNV::CheckpointDataNV(VkCheckpointDataNV const & rhs)
```

AST · строки 20516–20516

```
20516 Инициализирует — : CheckpointDataNV( *reinterpret_cast<CheckpointDataNV const *>( &rhs ) )
20516 Пустое тело функции.
```

<a id="sym-1957379"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20518 · prototype

```
CheckpointDataNV & VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator =(CheckpointDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957380"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20521 · function

```
CheckpointDataNV & VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator =(VkCheckpointDataNV const & rhs)
```

Границы Ctags · строки 20521–20525

```
20523 Записывает в *this значение *reinterpret_cast<CheckpointDataNV const *>( &rhs )
20524 Возвращает *this
```

<a id="sym-1957381"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20527 · function

```
VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV const&() const
```

Границы Ctags · строки 20527–20530

```
20529 Возвращает *reinterpret_cast<const VkCheckpointDataNV *>( this )
```

<a id="sym-1957382"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20532 · function

```
VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV&()
```

Границы Ctags · строки 20532–20535

```
20534 Возвращает *reinterpret_cast<VkCheckpointDataNV *>( this )
```

<a id="sym-1957383"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20537 · function

```
VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV const*() const
```

Границы Ctags · строки 20537–20540

```
20539 Возвращает reinterpret_cast<const VkCheckpointDataNV *>( this )
```

<a id="sym-1957384"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20542 · function

```
VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator VkCheckpointDataNV*()
```

Границы Ctags · строки 20542–20545

```
20544 Возвращает reinterpret_cast<VkCheckpointDataNV *>( this )
```

<a id="sym-1957385"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20548 · function

```
std::tuple<StructureType const &,void * const &,PipelineStageFlagBits const &,void * const &> VULKAN_HPP_NAMESPACE::CheckpointDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stage, pCheckpointMarker . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20548–20551

```
20550 Возвращает std::tie( sType, pNext, stage, pCheckpointMarker )
```

<a id="sym-1957386"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20555 · prototype

```
auto VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator <=>(CheckpointDataNV const &) const
```

Явное объявление · строки 20555–20555

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957387"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20557 · function

```
bool VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator ==(CheckpointDataNV const & rhs) const
```

AST · строки 20557–20564

```
20559 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
20560   Возвращает this->reflect() == rhs.reflect()
20561   Ветка препроцессора — # else
20562     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stage == rhs.stage ) && ( pCheckpointMarker == rhs.pCheckpointMarker )
```

<a id="sym-1957388"></a>

## VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20566 · function

```
bool VULKAN_HPP_NAMESPACE::CheckpointDataNV::operator !=(CheckpointDataNV const & rhs) const
```

AST · строки 20566–20569

```
20568 Возвращает !operator==( rhs )
```

<a id="sym-1957389"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20598 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue(const std::array<float,4> & float32_={} )
```

Границы Ctags · строки 20598–20598

```
20598 Пустое тело функции.
```

<a id="sym-1957390"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20600 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue(float float32_0,float float32_1,float float32_2,float float32_3)
```

Границы Ctags · строки 20600–20603

```
20602 Пустое тело функции.
```

<a id="sym-1957391"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20605 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue(const std::array<int32_t,4> & int32_)
```

Границы Ctags · строки 20605–20605

```
20605 Пустое тело функции.
```

<a id="sym-1957392"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20607 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue(int32_t int32_0,int32_t int32_1,int32_t int32_2,int32_t int32_3)
```

Границы Ctags · строки 20607–20610

```
20609 Пустое тело функции.
```

<a id="sym-1957393"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20612 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue(const std::array<uint32_t,4> & uint32_)
```

Границы Ctags · строки 20612–20612

```
20612 Пустое тело функции.
```

<a id="sym-1957394"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20614 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearColorValue::ClearColorValue(uint32_t uint32_0,uint32_t uint32_1,uint32_t uint32_2,uint32_t uint32_3)
```

Границы Ctags · строки 20614–20617

```
20616 Пустое тело функции.
```

<a id="sym-1957395"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::setFloat32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20621 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearColorValue & VULKAN_HPP_NAMESPACE::ClearColorValue::setFloat32(std::array<float,4> float32_)
```

Границы Ctags · строки 20621–20625

```
20623 Записывает в float32 значение float32_
20624 Возвращает *this
```

<a id="sym-1957396"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::setFloat32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20627 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearColorValue && VULKAN_HPP_NAMESPACE::ClearColorValue::setFloat32(std::array<float,4> float32_)
```

Границы Ctags · строки 20627–20631

```
20629 Записывает в float32 значение float32_
20630 Возвращает std::move( *this )
```

<a id="sym-1957397"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::setInt32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20633 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearColorValue & VULKAN_HPP_NAMESPACE::ClearColorValue::setInt32(std::array<int32_t,4> int32_)
```

Границы Ctags · строки 20633–20637

```
20635 Записывает в int32 значение int32_
20636 Возвращает *this
```

<a id="sym-1957398"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::setInt32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20639 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearColorValue && VULKAN_HPP_NAMESPACE::ClearColorValue::setInt32(std::array<int32_t,4> int32_)
```

Границы Ctags · строки 20639–20643

```
20641 Записывает в int32 значение int32_
20642 Возвращает std::move( *this )
```

<a id="sym-1957399"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::setUint32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20645 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearColorValue & VULKAN_HPP_NAMESPACE::ClearColorValue::setUint32(std::array<uint32_t,4> uint32_)
```

Границы Ctags · строки 20645–20649

```
20647 Записывает в uint32 значение uint32_
20648 Возвращает *this
```

<a id="sym-1957400"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::setUint32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20651 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearColorValue && VULKAN_HPP_NAMESPACE::ClearColorValue::setUint32(std::array<uint32_t,4> uint32_)
```

Границы Ctags · строки 20651–20655

```
20653 Записывает в uint32 значение uint32_
20654 Возвращает std::move( *this )
```

<a id="sym-1957401"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::operator VkClearColorValue const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20658 · function

```
VULKAN_HPP_NAMESPACE::ClearColorValue::operator VkClearColorValue const&() const
```

Границы Ctags · строки 20658–20661

```
20660 Возвращает *reinterpret_cast<const VkClearColorValue *>( this )
```

<a id="sym-1957402"></a>

## VULKAN_HPP_NAMESPACE::ClearColorValue::operator VkClearColorValue&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20663 · function

```
VULKAN_HPP_NAMESPACE::ClearColorValue::operator VkClearColorValue&()
```

Границы Ctags · строки 20663–20666

```
20665 Возвращает *reinterpret_cast<VkClearColorValue *>( this )
```

<a id="sym-1957403"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::ClearDepthStencilValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20687 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::ClearDepthStencilValue(float depth_={},uint32_t stencil_={} )
```

Границы Ctags · строки 20687–20691

```
20690 Пустое тело функции.
```

<a id="sym-1957404"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::ClearDepthStencilValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20693 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::ClearDepthStencilValue(ClearDepthStencilValue const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957405"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::ClearDepthStencilValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20695 · function

```
VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::ClearDepthStencilValue(VkClearDepthStencilValue const & rhs)
```

AST · строки 20695–20698

```
20696 Инициализирует — : ClearDepthStencilValue( *reinterpret_cast<ClearDepthStencilValue const *>( &rhs ) )
20697 Пустое тело функции.
```

<a id="sym-1957406"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20700 · prototype

```
ClearDepthStencilValue & VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator =(ClearDepthStencilValue const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957407"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20703 · function

```
ClearDepthStencilValue & VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator =(VkClearDepthStencilValue const & rhs)
```

Границы Ctags · строки 20703–20707

```
20705 Записывает в *this значение *reinterpret_cast<ClearDepthStencilValue const *>( &rhs )
20706 Возвращает *this
```

<a id="sym-1957408"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20710 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearDepthStencilValue & VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setDepth(float depth_)
```

Границы Ctags · строки 20710–20714

```
20712 Записывает в depth значение depth_
20713 Возвращает *this
```

<a id="sym-1957409"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20716 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearDepthStencilValue && VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setDepth(float depth_)
```

Границы Ctags · строки 20716–20720

```
20718 Записывает в depth значение depth_
20719 Возвращает std::move( *this )
```

<a id="sym-1957410"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setStencil

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20722 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearDepthStencilValue & VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setStencil(uint32_t stencil_)
```

Границы Ctags · строки 20722–20726

```
20724 Записывает в stencil значение stencil_
20725 Возвращает *this
```

<a id="sym-1957411"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setStencil

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20728 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearDepthStencilValue && VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::setStencil(uint32_t stencil_)
```

Границы Ctags · строки 20728–20732

```
20730 Записывает в stencil значение stencil_
20731 Возвращает std::move( *this )
```

<a id="sym-1957412"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20735 · function

```
VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue const&() const
```

Границы Ctags · строки 20735–20738

```
20737 Возвращает *reinterpret_cast<const VkClearDepthStencilValue *>( this )
```

<a id="sym-1957413"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20740 · function

```
VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue&()
```

Границы Ctags · строки 20740–20743

```
20742 Возвращает *reinterpret_cast<VkClearDepthStencilValue *>( this )
```

<a id="sym-1957414"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20745 · function

```
VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue const*() const
```

Границы Ctags · строки 20745–20748

```
20747 Возвращает reinterpret_cast<const VkClearDepthStencilValue *>( this )
```

<a id="sym-1957415"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20750 · function

```
VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator VkClearDepthStencilValue*()
```

Границы Ctags · строки 20750–20753

```
20752 Возвращает reinterpret_cast<VkClearDepthStencilValue *>( this )
```

<a id="sym-1957416"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20756 · function

```
std::tuple<float const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::reflect() const
```

Возвращает результат std::tie с аргументами  depth, stencil . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20756–20759

```
20758 Возвращает std::tie( depth, stencil )
```

<a id="sym-1957417"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20763 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator <=>(ClearDepthStencilValue const &) const
```

Явное объявление · строки 20763–20763

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957418"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20765 · function

```
bool VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator ==(ClearDepthStencilValue const & rhs) const
```

AST · строки 20765–20772

```
20767 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
20768   Возвращает this->reflect() == rhs.reflect()
20769   Ветка препроцессора — # else
20770     Возвращает ( depth == rhs.depth ) && ( stencil == rhs.stencil )
```

<a id="sym-1957419"></a>

## VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20774 · function

```
bool VULKAN_HPP_NAMESPACE::ClearDepthStencilValue::operator !=(ClearDepthStencilValue const & rhs) const
```

AST · строки 20774–20777

```
20776 Возвращает !operator==( rhs )
```

<a id="sym-1957420"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::ClearValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20798 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearValue::ClearValue(ClearColorValue color_={} )
```

Границы Ctags · строки 20798–20798

```
20798 Пустое тело функции.
```

<a id="sym-1957421"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::ClearValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20800 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearValue::ClearValue(ClearDepthStencilValue depthStencil_)
```

Границы Ctags · строки 20800–20800

```
20800 Пустое тело функции.
```

<a id="sym-1957422"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::setColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20804 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearValue & VULKAN_HPP_NAMESPACE::ClearValue::setColor(ClearColorValue const & color_)
```

Границы Ctags · строки 20804–20808

```
20806 Записывает в color значение color_
20807 Возвращает *this
```

<a id="sym-1957423"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::setColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20810 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearValue && VULKAN_HPP_NAMESPACE::ClearValue::setColor(ClearColorValue const & color_)
```

Границы Ctags · строки 20810–20814

```
20812 Записывает в color значение color_
20813 Возвращает std::move( *this )
```

<a id="sym-1957424"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::setDepthStencil

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20816 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearValue & VULKAN_HPP_NAMESPACE::ClearValue::setDepthStencil(ClearDepthStencilValue const & depthStencil_)
```

Границы Ctags · строки 20816–20820

```
20818 Записывает в depthStencil значение depthStencil_
20819 Возвращает *this
```

<a id="sym-1957425"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::setDepthStencil

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20822 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearValue && VULKAN_HPP_NAMESPACE::ClearValue::setDepthStencil(ClearDepthStencilValue const & depthStencil_)
```

Границы Ctags · строки 20822–20826

```
20824 Записывает в depthStencil значение depthStencil_
20825 Возвращает std::move( *this )
```

<a id="sym-1957426"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::operator VkClearValue const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20829 · function

```
VULKAN_HPP_NAMESPACE::ClearValue::operator VkClearValue const&() const
```

Границы Ctags · строки 20829–20832

```
20831 Возвращает *reinterpret_cast<const VkClearValue *>( this )
```

<a id="sym-1957427"></a>

## VULKAN_HPP_NAMESPACE::ClearValue::operator VkClearValue&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20834 · function

```
VULKAN_HPP_NAMESPACE::ClearValue::operator VkClearValue&()
```

Границы Ctags · строки 20834–20837

```
20836 Возвращает *reinterpret_cast<VkClearValue *>( this )
```

<a id="sym-1957428"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::ClearAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20863 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearAttachment::ClearAttachment(ImageAspectFlags aspectMask_={},uint32_t colorAttachment_={},ClearValue clearValue_={} )
```

AST · строки 20863–20868

```
20864 Инициализирует — : aspectMask{ aspectMask_ } , colorAttachment{ colorAttachment_ } , clearValue{ clearValue_ }
20867 Пустое тело функции.
```

<a id="sym-1957429"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::ClearAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20870 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClearAttachment::ClearAttachment(ClearAttachment const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957430"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::ClearAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20872 · function

```
VULKAN_HPP_NAMESPACE::ClearAttachment::ClearAttachment(VkClearAttachment const & rhs)
```

AST · строки 20872–20872

```
20872 Инициализирует — : ClearAttachment( *reinterpret_cast<ClearAttachment const *>( &rhs ) )
20872 Пустое тело функции.
```

<a id="sym-1957431"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20874 · prototype

```
ClearAttachment & VULKAN_HPP_NAMESPACE::ClearAttachment::operator =(ClearAttachment const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957432"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20877 · function

```
ClearAttachment & VULKAN_HPP_NAMESPACE::ClearAttachment::operator =(VkClearAttachment const & rhs)
```

Границы Ctags · строки 20877–20881

```
20879 Записывает в *this значение *reinterpret_cast<ClearAttachment const *>( &rhs )
20880 Возвращает *this
```

<a id="sym-1957433"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20884 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearAttachment & VULKAN_HPP_NAMESPACE::ClearAttachment::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 20884–20888

```
20886 Записывает в aspectMask значение aspectMask_
20887 Возвращает *this
```

<a id="sym-1957434"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20890 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearAttachment && VULKAN_HPP_NAMESPACE::ClearAttachment::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 20890–20894

```
20892 Записывает в aspectMask значение aspectMask_
20893 Возвращает std::move( *this )
```

<a id="sym-1957435"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::setColorAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20896 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearAttachment & VULKAN_HPP_NAMESPACE::ClearAttachment::setColorAttachment(uint32_t colorAttachment_)
```

Границы Ctags · строки 20896–20900

```
20898 Записывает в colorAttachment значение colorAttachment_
20899 Возвращает *this
```

<a id="sym-1957436"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::setColorAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20902 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearAttachment && VULKAN_HPP_NAMESPACE::ClearAttachment::setColorAttachment(uint32_t colorAttachment_)
```

Границы Ctags · строки 20902–20906

```
20904 Записывает в colorAttachment значение colorAttachment_
20905 Возвращает std::move( *this )
```

<a id="sym-1957437"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::setClearValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20908 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearAttachment & VULKAN_HPP_NAMESPACE::ClearAttachment::setClearValue(ClearValue const & clearValue_)
```

Границы Ctags · строки 20908–20912

```
20910 Записывает в clearValue значение clearValue_
20911 Возвращает *this
```

<a id="sym-1957438"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::setClearValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20914 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearAttachment && VULKAN_HPP_NAMESPACE::ClearAttachment::setClearValue(ClearValue const & clearValue_)
```

Границы Ctags · строки 20914–20918

```
20916 Записывает в clearValue значение clearValue_
20917 Возвращает std::move( *this )
```

<a id="sym-1957439"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20921 · function

```
VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment const&() const
```

Границы Ctags · строки 20921–20924

```
20923 Возвращает *reinterpret_cast<const VkClearAttachment *>( this )
```

<a id="sym-1957440"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20926 · function

```
VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment&()
```

Границы Ctags · строки 20926–20929

```
20928 Возвращает *reinterpret_cast<VkClearAttachment *>( this )
```

<a id="sym-1957441"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20931 · function

```
VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment const*() const
```

Границы Ctags · строки 20931–20934

```
20933 Возвращает reinterpret_cast<const VkClearAttachment *>( this )
```

<a id="sym-1957442"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20936 · function

```
VULKAN_HPP_NAMESPACE::ClearAttachment::operator VkClearAttachment*()
```

Границы Ctags · строки 20936–20939

```
20938 Возвращает reinterpret_cast<VkClearAttachment *>( this )
```

<a id="sym-1957443"></a>

## VULKAN_HPP_NAMESPACE::ClearAttachment::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20942 · function

```
std::tuple<ImageAspectFlags const &,uint32_t const &,ClearValue const &> VULKAN_HPP_NAMESPACE::ClearAttachment::reflect() const
```

Возвращает результат std::tie с аргументами  aspectMask, colorAttachment, clearValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20942–20945

```
20944 Возвращает std::tie( aspectMask, colorAttachment, clearValue )
```

<a id="sym-1957444"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::ClearRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20968 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearRect::ClearRect(Rect2D rect_={},uint32_t baseArrayLayer_={},uint32_t layerCount_={} )
```

Границы Ctags · строки 20968–20973

```
20972 Пустое тело функции.
```

<a id="sym-1957445"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::ClearRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20975 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClearRect::ClearRect(ClearRect const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957446"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::ClearRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20977 · function

```
VULKAN_HPP_NAMESPACE::ClearRect::ClearRect(VkClearRect const & rhs)
```

AST · строки 20977–20977

```
20977 Инициализирует — : ClearRect( *reinterpret_cast<ClearRect const *>( &rhs ) )
20977 Пустое тело функции.
```

<a id="sym-1957447"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20979 · prototype

```
ClearRect & VULKAN_HPP_NAMESPACE::ClearRect::operator =(ClearRect const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957448"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20982 · function

```
ClearRect & VULKAN_HPP_NAMESPACE::ClearRect::operator =(VkClearRect const & rhs)
```

Границы Ctags · строки 20982–20986

```
20984 Записывает в *this значение *reinterpret_cast<ClearRect const *>( &rhs )
20985 Возвращает *this
```

<a id="sym-1957449"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::setRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20989 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearRect & VULKAN_HPP_NAMESPACE::ClearRect::setRect(Rect2D const & rect_)
```

Границы Ctags · строки 20989–20993

```
20991 Записывает в rect значение rect_
20992 Возвращает *this
```

<a id="sym-1957450"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::setRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 20995 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearRect && VULKAN_HPP_NAMESPACE::ClearRect::setRect(Rect2D const & rect_)
```

Границы Ctags · строки 20995–20999

```
20997 Записывает в rect значение rect_
20998 Возвращает std::move( *this )
```

<a id="sym-1957451"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21001 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearRect & VULKAN_HPP_NAMESPACE::ClearRect::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 21001–21005

```
21003 Записывает в baseArrayLayer значение baseArrayLayer_
21004 Возвращает *this
```

<a id="sym-1957452"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21007 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearRect && VULKAN_HPP_NAMESPACE::ClearRect::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 21007–21011

```
21009 Записывает в baseArrayLayer значение baseArrayLayer_
21010 Возвращает std::move( *this )
```

<a id="sym-1957453"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21013 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearRect & VULKAN_HPP_NAMESPACE::ClearRect::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 21013–21017

```
21015 Записывает в layerCount значение layerCount_
21016 Возвращает *this
```

<a id="sym-1957454"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21019 · function

```
VULKAN_HPP_CONSTEXPR_14 ClearRect && VULKAN_HPP_NAMESPACE::ClearRect::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 21019–21023

```
21021 Записывает в layerCount значение layerCount_
21022 Возвращает std::move( *this )
```

<a id="sym-1957455"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21026 · function

```
VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect const&() const
```

Границы Ctags · строки 21026–21029

```
21028 Возвращает *reinterpret_cast<const VkClearRect *>( this )
```

<a id="sym-1957456"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21031 · function

```
VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect&()
```

Границы Ctags · строки 21031–21034

```
21033 Возвращает *reinterpret_cast<VkClearRect *>( this )
```

<a id="sym-1957457"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21036 · function

```
VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect const*() const
```

Границы Ctags · строки 21036–21039

```
21038 Возвращает reinterpret_cast<const VkClearRect *>( this )
```

<a id="sym-1957458"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21041 · function

```
VULKAN_HPP_NAMESPACE::ClearRect::operator VkClearRect*()
```

Границы Ctags · строки 21041–21044

```
21043 Возвращает reinterpret_cast<VkClearRect *>( this )
```

<a id="sym-1957459"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21047 · function

```
std::tuple<Rect2D const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ClearRect::reflect() const
```

Возвращает результат std::tie с аргументами  rect, baseArrayLayer, layerCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21047–21050

```
21049 Возвращает std::tie( rect, baseArrayLayer, layerCount )
```

<a id="sym-1957460"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21054 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClearRect::operator <=>(ClearRect const &) const
```

Явное объявление · строки 21054–21054

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957461"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21056 · function

```
bool VULKAN_HPP_NAMESPACE::ClearRect::operator ==(ClearRect const & rhs) const
```

AST · строки 21056–21063

```
21058 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
21059   Возвращает this->reflect() == rhs.reflect()
21060   Ветка препроцессора — # else
21061     Возвращает ( rect == rhs.rect ) && ( baseArrayLayer == rhs.baseArrayLayer ) && ( layerCount == rhs.layerCount )
```

<a id="sym-1957462"></a>

## VULKAN_HPP_NAMESPACE::ClearRect::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21065 · function

```
bool VULKAN_HPP_NAMESPACE::ClearRect::operator !=(ClearRect const & rhs) const
```

AST · строки 21065–21068

```
21067 Возвращает !operator==( rhs )
```

<a id="sym-1957463"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21092 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV(uint32_t clusterReferencesCount_={},uint32_t clusterReferencesStride_={},DeviceAddress clusterReferences_={} )
```

Границы Ctags · строки 21092–21099

```
21098 Пустое тело функции.
```

<a id="sym-1957464"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21101 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV(ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957465"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21104 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV(VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV const & rhs)
```

AST · строки 21104–21108

```
21105 Инициализирует — : ClusterAccelerationStructureBuildClustersBottomLevelInfoNV( *reinterpret_cast<ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const *>( &rhs ) )
21107 Пустое тело функции.
```

<a id="sym-1957466"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21111 · prototype

```
ClusterAccelerationStructureBuildClustersBottomLevelInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator =(ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957467"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21115 · function

```
ClusterAccelerationStructureBuildClustersBottomLevelInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator =(VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV const & rhs)
```

AST · строки 21115–21119

```
21117 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const *>( &rhs )
21118 Возвращает *this
```

<a id="sym-1957468"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21122 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildClustersBottomLevelInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesCount(uint32_t clusterReferencesCount_)
```

Границы Ctags · строки 21122–21127

```
21125 Записывает в clusterReferencesCount значение clusterReferencesCount_
21126 Возвращает *this
```

<a id="sym-1957469"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21129 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildClustersBottomLevelInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesCount(uint32_t clusterReferencesCount_)
```

Границы Ctags · строки 21129–21134

```
21132 Записывает в clusterReferencesCount значение clusterReferencesCount_
21133 Возвращает std::move( *this )
```

<a id="sym-1957470"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21136 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildClustersBottomLevelInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesStride(uint32_t clusterReferencesStride_)
```

Границы Ctags · строки 21136–21141

```
21139 Записывает в clusterReferencesStride значение clusterReferencesStride_
21140 Возвращает *this
```

<a id="sym-1957471"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21143 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildClustersBottomLevelInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferencesStride(uint32_t clusterReferencesStride_)
```

Границы Ctags · строки 21143–21148

```
21146 Записывает в clusterReferencesStride значение clusterReferencesStride_
21147 Возвращает std::move( *this )
```

<a id="sym-1957472"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21150 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildClustersBottomLevelInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferences(DeviceAddress clusterReferences_)
```

Границы Ctags · строки 21150–21155

```
21153 Записывает в clusterReferences значение clusterReferences_
21154 Возвращает *this
```

<a id="sym-1957473"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21157 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildClustersBottomLevelInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::setClusterReferences(DeviceAddress clusterReferences_)
```

Границы Ctags · строки 21157–21162

```
21160 Записывает в clusterReferences значение clusterReferences_
21161 Возвращает std::move( *this )
```

<a id="sym-1957474"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21165 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV const&() const
```

Границы Ctags · строки 21165–21168

```
21167 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV *>( this )
```

<a id="sym-1957475"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21170 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV&()
```

Границы Ctags · строки 21170–21173

```
21172 Возвращает *reinterpret_cast<VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV *>( this )
```

<a id="sym-1957476"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21175 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV const*() const
```

Границы Ctags · строки 21175–21178

```
21177 Возвращает reinterpret_cast<const VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV *>( this )
```

<a id="sym-1957477"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21180 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV*()
```

Границы Ctags · строки 21180–21183

```
21182 Возвращает reinterpret_cast<VkClusterAccelerationStructureBuildClustersBottomLevelInfoNV *>( this )
```

<a id="sym-1957478"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21186 · function

```
std::tuple<uint32_t const &,uint32_t const &,DeviceAddress const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  clusterReferencesCount, clusterReferencesStride, clusterReferences . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21186–21189

```
21188 Возвращает std::tie( clusterReferencesCount, clusterReferencesStride, clusterReferences )
```

<a id="sym-1957479"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21193 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator <=>(ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const &) const
```

Явное объявление · строки 21193–21193

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957480"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21195 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator ==(ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const & rhs) const
```

AST · строки 21195–21203

```
21197 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
21198   Возвращает this->reflect() == rhs.reflect()
21199   Ветка препроцессора — # else
21200     Возвращает ( clusterReferencesCount == rhs.clusterReferencesCount ) && ( clusterReferencesStride == rhs.clusterReferencesStride ) && ( clusterReferences == rhs.clusterReferences )
```

<a id="sym-1957481"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21205 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildClustersBottomLevelInfoNV::operator !=(ClusterAccelerationStructureBuildClustersBottomLevelInfoNV const & rhs) const
```

AST · строки 21205–21208

```
21207 Возвращает !operator==( rhs )
```

<a id="sym-1957482"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21232 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV(uint32_t geometryIndex_={},uint32_t reserved_={},uint32_t geometryFlags_={} )
```

Границы Ctags · строки 21232–21239

```
21238 Пустое тело функции.
```

<a id="sym-1957483"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21241 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957484"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21244 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV(VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & rhs)
```

AST · строки 21244–21248

```
21245 Инициализирует — : ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV( *reinterpret_cast<ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const *>( &rhs ) )
21247 Пустое тело функции.
```

<a id="sym-1957485"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21251 · prototype

```
ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator =(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957486"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21255 · function

```
ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator =(VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & rhs)
```

AST · строки 21255–21259

```
21257 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const *>( &rhs )
21258 Возвращает *this
```

<a id="sym-1957487"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21262 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryIndex(uint32_t geometryIndex_)
```

Границы Ctags · строки 21262–21266

```
21264 Записывает в geometryIndex значение geometryIndex_
21265 Возвращает *this
```

<a id="sym-1957488"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21268 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryIndex(uint32_t geometryIndex_)
```

Границы Ctags · строки 21268–21272

```
21270 Записывает в geometryIndex значение geometryIndex_
21271 Возвращает std::move( *this )
```

<a id="sym-1957489"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setReserved

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21274 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setReserved(uint32_t reserved_)
```

Границы Ctags · строки 21274–21278

```
21276 Записывает в reserved значение reserved_
21277 Возвращает *this
```

<a id="sym-1957490"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setReserved

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21280 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setReserved(uint32_t reserved_)
```

Границы Ctags · строки 21280–21284

```
21282 Записывает в reserved значение reserved_
21283 Возвращает std::move( *this )
```

<a id="sym-1957491"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21286 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryFlags(uint32_t geometryFlags_)
```

Границы Ctags · строки 21286–21290

```
21288 Записывает в geometryFlags значение geometryFlags_
21289 Возвращает *this
```

<a id="sym-1957492"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21292 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::setGeometryFlags(uint32_t geometryFlags_)
```

Границы Ctags · строки 21292–21296

```
21294 Записывает в geometryFlags значение geometryFlags_
21295 Возвращает std::move( *this )
```

<a id="sym-1957493"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21299 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const&() const
```

Границы Ctags · строки 21299–21302

```
21301 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV *>( this )
```

<a id="sym-1957494"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21304 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV&()
```

Границы Ctags · строки 21304–21307

```
21306 Возвращает *reinterpret_cast<VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV *>( this )
```

<a id="sym-1957495"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21309 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const*() const
```

Границы Ctags · строки 21309–21312

```
21311 Возвращает reinterpret_cast<const VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV *>( this )
```

<a id="sym-1957496"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21314 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV*()
```

Границы Ctags · строки 21314–21317

```
21316 Возвращает reinterpret_cast<VkClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV *>( this )
```

<a id="sym-1957497"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21320 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::reflect() const
```

Возвращает результат std::tie с аргументами  geometryIndex, reserved, geometryFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21320–21323

```
21322 Возвращает std::tie( geometryIndex, reserved, geometryFlags )
```

<a id="sym-1957498"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21327 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator <=>(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const &) const
```

Явное объявление · строки 21327–21327

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957499"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21329 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator ==(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & rhs) const
```

AST · строки 21329–21336

```
21331 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
21332   Возвращает this->reflect() == rhs.reflect()
21333   Ветка препроцессора — # else
21334     Возвращает ( geometryIndex == rhs.geometryIndex ) && ( reserved == rhs.reserved ) && ( geometryFlags == rhs.geometryFlags )
```

<a id="sym-1957500"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21338 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV::operator !=(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & rhs) const
```

AST · строки 21338–21341

```
21340 Возвращает !operator==( rhs )
```

<a id="sym-1957501"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::ClusterAccelerationStructureBuildTriangleClusterInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21365 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::ClusterAccelerationStructureBuildTriangleClusterInfoNV(uint32_t clusterID_={},ClusterAccelerationStructureClusterFlagsNV clusterFlags_={},uint32_t triangleCount_={},uint32_t vertexCount_={},uint32_t positionTruncateBitCount_={},uint32_t indexType_={},uint32_t opacityMicromapIndexType_={},ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV baseGeometryIndexAndGeometryFlags_={},uint16_t indexBufferStride_={},uint16_t vertexBufferStride_={},uint16_t geometryIndexAndFlagsBufferStride_={},uint16_t opacityMicromapIndexBufferStride_={},DeviceAddress indexBuffer_={},DeviceAddress vertexBuffer_={},DeviceAddress geometryIndexAndFlagsBuffer_={},DeviceAddress opacityMicromapArray_={},DeviceAddress opacityMicromapIndexBuffer_={} )
```

Границы Ctags · строки 21365–21401

```
21400 Пустое тело функции.
```

<a id="sym-1957502"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::ClusterAccelerationStructureBuildTriangleClusterInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21403 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::ClusterAccelerationStructureBuildTriangleClusterInfoNV(ClusterAccelerationStructureBuildTriangleClusterInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957503"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::ClusterAccelerationStructureBuildTriangleClusterInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21406 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::ClusterAccelerationStructureBuildTriangleClusterInfoNV(VkClusterAccelerationStructureBuildTriangleClusterInfoNV const & rhs)
```

AST · строки 21406–21409

```
21407 Инициализирует — : ClusterAccelerationStructureBuildTriangleClusterInfoNV( *reinterpret_cast<ClusterAccelerationStructureBuildTriangleClusterInfoNV const *>( &rhs ) )
21408 Пустое тело функции.
```

<a id="sym-1957504"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21412 · prototype

```
ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator =(ClusterAccelerationStructureBuildTriangleClusterInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957505"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21416 · function

```
ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator =(VkClusterAccelerationStructureBuildTriangleClusterInfoNV const & rhs)
```

AST · строки 21416–21420

```
21418 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureBuildTriangleClusterInfoNV const *>( &rhs )
21419 Возвращает *this
```

<a id="sym-1957506"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21423 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterID(uint32_t clusterID_)
```

Границы Ctags · строки 21423–21427

```
21425 Записывает в clusterID значение clusterID_
21426 Возвращает *this
```

<a id="sym-1957507"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21429 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterID(uint32_t clusterID_)
```

Границы Ctags · строки 21429–21433

```
21431 Записывает в clusterID значение clusterID_
21432 Возвращает std::move( *this )
```

<a id="sym-1957508"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21436 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterFlags(ClusterAccelerationStructureClusterFlagsNV clusterFlags_)
```

AST · строки 21436–21441

```
21439 Записывает в clusterFlags значение clusterFlags_
21440 Возвращает *this
```

<a id="sym-1957509"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21444 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setClusterFlags(ClusterAccelerationStructureClusterFlagsNV clusterFlags_)
```

AST · строки 21444–21449

```
21447 Записывает в clusterFlags значение clusterFlags_
21448 Возвращает std::move( *this )
```

<a id="sym-1957510"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21451 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setTriangleCount(uint32_t triangleCount_)
```

Границы Ctags · строки 21451–21455

```
21453 Записывает в triangleCount значение triangleCount_
21454 Возвращает *this
```

<a id="sym-1957511"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21457 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setTriangleCount(uint32_t triangleCount_)
```

Границы Ctags · строки 21457–21461

```
21459 Записывает в triangleCount значение triangleCount_
21460 Возвращает std::move( *this )
```

<a id="sym-1957512"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21463 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 21463–21467

```
21465 Записывает в vertexCount значение vertexCount_
21466 Возвращает *this
```

<a id="sym-1957513"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21469 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 21469–21473

```
21471 Записывает в vertexCount значение vertexCount_
21472 Возвращает std::move( *this )
```

<a id="sym-1957514"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setPositionTruncateBitCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21475 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setPositionTruncateBitCount(uint32_t positionTruncateBitCount_)
```

Границы Ctags · строки 21475–21480

```
21478 Записывает в positionTruncateBitCount значение positionTruncateBitCount_
21479 Возвращает *this
```

<a id="sym-1957515"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setPositionTruncateBitCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21482 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setPositionTruncateBitCount(uint32_t positionTruncateBitCount_)
```

Границы Ctags · строки 21482–21487

```
21485 Записывает в positionTruncateBitCount значение positionTruncateBitCount_
21486 Возвращает std::move( *this )
```

<a id="sym-1957516"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21489 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexType(uint32_t indexType_)
```

Границы Ctags · строки 21489–21493

```
21491 Записывает в indexType значение indexType_
21492 Возвращает *this
```

<a id="sym-1957517"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21495 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexType(uint32_t indexType_)
```

Границы Ctags · строки 21495–21499

```
21497 Записывает в indexType значение indexType_
21498 Возвращает std::move( *this )
```

<a id="sym-1957518"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21501 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexType(uint32_t opacityMicromapIndexType_)
```

Границы Ctags · строки 21501–21506

```
21504 Записывает в opacityMicromapIndexType значение opacityMicromapIndexType_
21505 Возвращает *this
```

<a id="sym-1957519"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21508 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexType(uint32_t opacityMicromapIndexType_)
```

Границы Ctags · строки 21508–21513

```
21511 Записывает в opacityMicromapIndexType значение opacityMicromapIndexType_
21512 Возвращает std::move( *this )
```

<a id="sym-1957520"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setBaseGeometryIndexAndGeometryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21516 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setBaseGeometryIndexAndGeometryFlags(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & baseGeometryIndexAndGeometryFlags_)
```

AST · строки 21516–21521

```
21519 Записывает в baseGeometryIndexAndGeometryFlags значение baseGeometryIndexAndGeometryFlags_
21520 Возвращает *this
```

<a id="sym-1957521"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setBaseGeometryIndexAndGeometryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21524 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setBaseGeometryIndexAndGeometryFlags(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & baseGeometryIndexAndGeometryFlags_)
```

AST · строки 21524–21529

```
21527 Записывает в baseGeometryIndexAndGeometryFlags значение baseGeometryIndexAndGeometryFlags_
21528 Возвращает std::move( *this )
```

<a id="sym-1957522"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21531 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBufferStride(uint16_t indexBufferStride_)
```

Границы Ctags · строки 21531–21535

```
21533 Записывает в indexBufferStride значение indexBufferStride_
21534 Возвращает *this
```

<a id="sym-1957523"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21537 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBufferStride(uint16_t indexBufferStride_)
```

Границы Ctags · строки 21537–21541

```
21539 Записывает в indexBufferStride значение indexBufferStride_
21540 Возвращает std::move( *this )
```

<a id="sym-1957524"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21543 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBufferStride(uint16_t vertexBufferStride_)
```

Границы Ctags · строки 21543–21547

```
21545 Записывает в vertexBufferStride значение vertexBufferStride_
21546 Возвращает *this
```

<a id="sym-1957525"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21549 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBufferStride(uint16_t vertexBufferStride_)
```

Границы Ctags · строки 21549–21554

```
21552 Записывает в vertexBufferStride значение vertexBufferStride_
21553 Возвращает std::move( *this )
```

<a id="sym-1957526"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21557 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBufferStride(uint16_t geometryIndexAndFlagsBufferStride_)
```

AST · строки 21557–21562

```
21560 Записывает в geometryIndexAndFlagsBufferStride значение geometryIndexAndFlagsBufferStride_
21561 Возвращает *this
```

<a id="sym-1957527"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21565 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBufferStride(uint16_t geometryIndexAndFlagsBufferStride_)
```

AST · строки 21565–21570

```
21568 Записывает в geometryIndexAndFlagsBufferStride значение geometryIndexAndFlagsBufferStride_
21569 Возвращает std::move( *this )
```

<a id="sym-1957528"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21573 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBufferStride(uint16_t opacityMicromapIndexBufferStride_)
```

AST · строки 21573–21578

```
21576 Записывает в opacityMicromapIndexBufferStride значение opacityMicromapIndexBufferStride_
21577 Возвращает *this
```

<a id="sym-1957529"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21581 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBufferStride(uint16_t opacityMicromapIndexBufferStride_)
```

AST · строки 21581–21586

```
21584 Записывает в opacityMicromapIndexBufferStride значение opacityMicromapIndexBufferStride_
21585 Возвращает std::move( *this )
```

<a id="sym-1957530"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21588 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBuffer(DeviceAddress indexBuffer_)
```

Границы Ctags · строки 21588–21592

```
21590 Записывает в indexBuffer значение indexBuffer_
21591 Возвращает *this
```

<a id="sym-1957531"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21594 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setIndexBuffer(DeviceAddress indexBuffer_)
```

Границы Ctags · строки 21594–21598

```
21596 Записывает в indexBuffer значение indexBuffer_
21597 Возвращает std::move( *this )
```

<a id="sym-1957532"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21600 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBuffer(DeviceAddress vertexBuffer_)
```

Границы Ctags · строки 21600–21604

```
21602 Записывает в vertexBuffer значение vertexBuffer_
21603 Возвращает *this
```

<a id="sym-1957533"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21606 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setVertexBuffer(DeviceAddress vertexBuffer_)
```

Границы Ctags · строки 21606–21610

```
21608 Записывает в vertexBuffer значение vertexBuffer_
21609 Возвращает std::move( *this )
```

<a id="sym-1957534"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21613 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBuffer(DeviceAddress geometryIndexAndFlagsBuffer_)
```

AST · строки 21613–21618

```
21616 Записывает в geometryIndexAndFlagsBuffer значение geometryIndexAndFlagsBuffer_
21617 Возвращает *this
```

<a id="sym-1957535"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21621 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setGeometryIndexAndFlagsBuffer(DeviceAddress geometryIndexAndFlagsBuffer_)
```

AST · строки 21621–21626

```
21624 Записывает в geometryIndexAndFlagsBuffer значение geometryIndexAndFlagsBuffer_
21625 Возвращает std::move( *this )
```

<a id="sym-1957536"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21628 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapArray(DeviceAddress opacityMicromapArray_)
```

Границы Ctags · строки 21628–21633

```
21631 Записывает в opacityMicromapArray значение opacityMicromapArray_
21632 Возвращает *this
```

<a id="sym-1957537"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21635 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapArray(DeviceAddress opacityMicromapArray_)
```

Границы Ctags · строки 21635–21640

```
21638 Записывает в opacityMicromapArray значение opacityMicromapArray_
21639 Возвращает std::move( *this )
```

<a id="sym-1957538"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21643 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBuffer(DeviceAddress opacityMicromapIndexBuffer_)
```

AST · строки 21643–21648

```
21646 Записывает в opacityMicromapIndexBuffer значение opacityMicromapIndexBuffer_
21647 Возвращает *this
```

<a id="sym-1957539"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21651 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::setOpacityMicromapIndexBuffer(DeviceAddress opacityMicromapIndexBuffer_)
```

AST · строки 21651–21656

```
21654 Записывает в opacityMicromapIndexBuffer значение opacityMicromapIndexBuffer_
21655 Возвращает std::move( *this )
```

<a id="sym-1957540"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21659 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV const&() const
```

Границы Ctags · строки 21659–21662

```
21661 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureBuildTriangleClusterInfoNV *>( this )
```

<a id="sym-1957541"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21664 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV&()
```

Границы Ctags · строки 21664–21667

```
21666 Возвращает *reinterpret_cast<VkClusterAccelerationStructureBuildTriangleClusterInfoNV *>( this )
```

<a id="sym-1957542"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21669 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV const*() const
```

Границы Ctags · строки 21669–21672

```
21671 Возвращает reinterpret_cast<const VkClusterAccelerationStructureBuildTriangleClusterInfoNV *>( this )
```

<a id="sym-1957543"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21674 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterInfoNV*()
```

Границы Ctags · строки 21674–21677

```
21676 Возвращает reinterpret_cast<VkClusterAccelerationStructureBuildTriangleClusterInfoNV *>( this )
```

<a id="sym-1957544"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21697 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  clusterID, clusterFlags, triangleCount, vertexCount, positionTruncateBitCount, indexType, opacityMicromapIndexType, baseGeometryIndexAndGeometryFlags, indexBufferStride, vertexBufferStride, geometryIndexAndFlagsBufferStride, opacityMicromapIndexBufferStride, indexBuffer, vertexBuffer, geometryIndexAndFlagsBuffer, opacityMicromapArray, opacityMicromapIndexBuffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21697–21716

```
21699 Возвращает std::tie( clusterID, clusterFlags, triangleCount, vertexCount, positionTruncateBitCount, indexType, opacityMicromapIndexType, baseGeometryIndexAndGeometryFlags, indexBufferStride, vertexBufferStride, geometryIndexAndFlagsBufferStride, opacityMicromapIndexBufferStride, indexBuffer, vertexBuffer, geometryIndexAndFlagsBuffer, opacityMicromapArray, opacityMicromapIndexBuffer )
```

<a id="sym-1957545"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21720 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator <=>(ClusterAccelerationStructureBuildTriangleClusterInfoNV const &) const
```

Явное объявление · строки 21720–21720

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957546"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21722 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator ==(ClusterAccelerationStructureBuildTriangleClusterInfoNV const & rhs) const
```

AST · строки 21722–21736

```
21724 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
21725   Возвращает this->reflect() == rhs.reflect()
21726   Ветка препроцессора — # else
21727     Возвращает ( clusterID == rhs.clusterID ) && ( clusterFlags == rhs.clusterFlags ) && ( triangleCount == rhs.triangleCount ) && ( vertexCount == rhs.vertexCount ) && ( positionTruncateBitCount == rhs.positionTruncateBitCount ) && ( indexType == rhs.indexType ) && ( opacityMicromapIndexType == rhs.opacityMicromapIndexType ) && ( baseGeometryIndexAndGeometryFlags == rhs.baseGeometryIndexAndGeometryFlags ) && ( indexBufferStride == rhs.indexBufferStride ) && ( vertexBufferStride == rhs.vertexBufferStride ) && ( geometryIndexAndFlagsBufferStride == rhs.geometryIndexAndFlagsBufferStride ) && ( opacityMicromapIndexBufferStride == rhs.opacityMicromapIndexBufferStride ) && ( indexBuffer == rhs.indexBuffer ) && ( vertexBuffer == rhs.vertexBuffer ) && ( geometryIndexAndFlagsBuffer == rhs.geometryIndexAndFlagsBuffer ) && ( opacityMicromapArray == rhs.opacityMicromapArray ) && ( opacityMicromapIndexBuffer == rhs.opacityMicromapIndexBuffer )
```

<a id="sym-1957547"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21738 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterInfoNV::operator !=(ClusterAccelerationStructureBuildTriangleClusterInfoNV const & rhs) const
```

AST · строки 21738–21741

```
21740 Возвращает !operator==( rhs )
```

<a id="sym-1957548"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21779 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV(uint32_t clusterID_={},ClusterAccelerationStructureClusterFlagsNV clusterFlags_={},uint32_t triangleCount_={},uint32_t vertexCount_={},uint32_t positionTruncateBitCount_={},uint32_t indexType_={},uint32_t opacityMicromapIndexType_={},ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV baseGeometryIndexAndGeometryFlags_={},uint16_t indexBufferStride_={},uint16_t vertexBufferStride_={},uint16_t geometryIndexAndFlagsBufferStride_={},uint16_t opacityMicromapIndexBufferStride_={},DeviceAddress indexBuffer_={},DeviceAddress vertexBuffer_={},DeviceAddress geometryIndexAndFlagsBuffer_={},DeviceAddress opacityMicromapArray_={},DeviceAddress opacityMicromapIndexBuffer_={},DeviceAddress instantiationBoundingBoxLimit_={} )
```

Границы Ctags · строки 21779–21817

```
21816 Пустое тело функции.
```

<a id="sym-1957549"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21819 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV(ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957550"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21822 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV(VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const & rhs)
```

AST · строки 21822–21827

```
21824 Инициализирует — : ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV( *reinterpret_cast<ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const *>( &rhs ) )
21826 Пустое тело функции.
```

<a id="sym-1957551"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21829 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV(ClusterAccelerationStructureBuildTriangleClusterInfoNV const & clusterAccelerationStructureBuildTriangleClusterInfoNV,DeviceAddress instantiationBoundingBoxLimit_={} )
```

AST · строки 21829–21851

```
21832 Инициализирует — : clusterID( clusterAccelerationStructureBuildTriangleClusterInfoNV.clusterID ) , clusterFlags( clusterAccelerationStructureBuildTriangleClusterInfoNV.clusterFlags ) , triangleCount( clusterAccelerationStructureBuildTriangleClusterInfoNV.triangleCount ) , vertexCount( clusterAccelerationStructureBuildTriangleClusterInfoNV.vertexCount ) , positionTruncateBitCount( clusterAccelerationStructureBuildTriangleClusterInfoNV.positionTruncateBitCount ) , indexType( clusterAccelerationStructureBuildTriangleClusterInfoNV.indexType ) , opacityMicromapIndexType( clusterAccelerationStructureBuildTriangleClusterInfoNV.opacityMicromapIndexType ) , baseGeometryIndexAndGeometryFlags( clusterAccelerationStructureBuildTriangleClusterInfoNV.baseGeometryIndexAndGeometryFlags ) , indexBufferStride( clusterAccelerationStructureBuildTriangleClusterInfoNV.indexBufferStride ) , vertexBufferStride( clusterAccelerationStructureBuildTriangleClusterInfoNV.vertexBufferStride ) , geometryIndexAndFlagsBufferStride( clusterAccelerationStructureBuildTriangleClusterInfoNV.geometryIndexAndFlagsBufferStride ) , opacityMicromapIndexBufferStride( clusterAccelerationStructureBuildTriangleClusterInfoNV.opacityMicromapIndexBufferStride ) , indexBuffer( clusterAccelerationStructureBuildTriangleClusterInfoNV.indexBuffer ) , vertexBuffer( clusterAccelerationStructureBuildTriangleClusterInfoNV.vertexBuffer ) , geometryIndexAndFlagsBuffer( clusterAccelerationStructureBuildTriangleClusterInfoNV.geometryIndexAndFlagsBuffer ) , opacityMicromapArray( clusterAccelerationStructureBuildTriangleClusterInfoNV.opacityMicromapArray ) , opacityMicromapIndexBuffer( clusterAccelerationStructureBuildTriangleClusterInfoNV.opacityMicromapIndexBuffer ) , instantiationBoundingBoxLimit( instantiationBoundingBoxLimit_ )
21850 Пустое тело функции.
```

<a id="sym-1957552"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21854 · prototype

```
ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator =(ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957553"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21858 · function

```
ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator =(VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const & rhs)
```

AST · строки 21858–21862

```
21860 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const *>( &rhs )
21861 Возвращает *this
```

<a id="sym-1957554"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21865 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterID(uint32_t clusterID_)
```

Границы Ctags · строки 21865–21869

```
21867 Записывает в clusterID значение clusterID_
21868 Возвращает *this
```

<a id="sym-1957555"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21871 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterID(uint32_t clusterID_)
```

Границы Ctags · строки 21871–21875

```
21873 Записывает в clusterID значение clusterID_
21874 Возвращает std::move( *this )
```

<a id="sym-1957556"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21878 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterFlags(ClusterAccelerationStructureClusterFlagsNV clusterFlags_)
```

AST · строки 21878–21883

```
21881 Записывает в clusterFlags значение clusterFlags_
21882 Возвращает *this
```

<a id="sym-1957557"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21886 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setClusterFlags(ClusterAccelerationStructureClusterFlagsNV clusterFlags_)
```

AST · строки 21886–21891

```
21889 Записывает в clusterFlags значение clusterFlags_
21890 Возвращает std::move( *this )
```

<a id="sym-1957558"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21893 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setTriangleCount(uint32_t triangleCount_)
```

Границы Ctags · строки 21893–21897

```
21895 Записывает в triangleCount значение triangleCount_
21896 Возвращает *this
```

<a id="sym-1957559"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21899 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setTriangleCount(uint32_t triangleCount_)
```

Границы Ctags · строки 21899–21903

```
21901 Записывает в triangleCount значение triangleCount_
21902 Возвращает std::move( *this )
```

<a id="sym-1957560"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21905 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 21905–21909

```
21907 Записывает в vertexCount значение vertexCount_
21908 Возвращает *this
```

<a id="sym-1957561"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21911 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 21911–21915

```
21913 Записывает в vertexCount значение vertexCount_
21914 Возвращает std::move( *this )
```

<a id="sym-1957562"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setPositionTruncateBitCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21917 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setPositionTruncateBitCount(uint32_t positionTruncateBitCount_)
```

Границы Ctags · строки 21917–21922

```
21920 Записывает в positionTruncateBitCount значение positionTruncateBitCount_
21921 Возвращает *this
```

<a id="sym-1957563"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setPositionTruncateBitCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21925 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setPositionTruncateBitCount(uint32_t positionTruncateBitCount_)
```

AST · строки 21925–21930

```
21928 Записывает в positionTruncateBitCount значение positionTruncateBitCount_
21929 Возвращает std::move( *this )
```

<a id="sym-1957564"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21932 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexType(uint32_t indexType_)
```

Границы Ctags · строки 21932–21936

```
21934 Записывает в indexType значение indexType_
21935 Возвращает *this
```

<a id="sym-1957565"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21938 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexType(uint32_t indexType_)
```

Границы Ctags · строки 21938–21942

```
21940 Записывает в indexType значение indexType_
21941 Возвращает std::move( *this )
```

<a id="sym-1957566"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21944 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexType(uint32_t opacityMicromapIndexType_)
```

Границы Ctags · строки 21944–21949

```
21947 Записывает в opacityMicromapIndexType значение opacityMicromapIndexType_
21948 Возвращает *this
```

<a id="sym-1957567"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21952 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexType(uint32_t opacityMicromapIndexType_)
```

AST · строки 21952–21957

```
21955 Записывает в opacityMicromapIndexType значение opacityMicromapIndexType_
21956 Возвращает std::move( *this )
```

<a id="sym-1957568"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setBaseGeometryIndexAndGeometryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21960 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setBaseGeometryIndexAndGeometryFlags(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & baseGeometryIndexAndGeometryFlags_)
```

AST · строки 21960–21965

```
21963 Записывает в baseGeometryIndexAndGeometryFlags значение baseGeometryIndexAndGeometryFlags_
21964 Возвращает *this
```

<a id="sym-1957569"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setBaseGeometryIndexAndGeometryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21968 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setBaseGeometryIndexAndGeometryFlags(ClusterAccelerationStructureGeometryIndexAndGeometryFlagsNV const & baseGeometryIndexAndGeometryFlags_)
```

AST · строки 21968–21973

```
21971 Записывает в baseGeometryIndexAndGeometryFlags значение baseGeometryIndexAndGeometryFlags_
21972 Возвращает std::move( *this )
```

<a id="sym-1957570"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21975 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBufferStride(uint16_t indexBufferStride_)
```

Границы Ctags · строки 21975–21980

```
21978 Записывает в indexBufferStride значение indexBufferStride_
21979 Возвращает *this
```

<a id="sym-1957571"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21982 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBufferStride(uint16_t indexBufferStride_)
```

Границы Ctags · строки 21982–21987

```
21985 Записывает в indexBufferStride значение indexBufferStride_
21986 Возвращает std::move( *this )
```

<a id="sym-1957572"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21989 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBufferStride(uint16_t vertexBufferStride_)
```

Границы Ctags · строки 21989–21994

```
21992 Записывает в vertexBufferStride значение vertexBufferStride_
21993 Возвращает *this
```

<a id="sym-1957573"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 21996 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBufferStride(uint16_t vertexBufferStride_)
```

Границы Ctags · строки 21996–22001

```
21999 Записывает в vertexBufferStride значение vertexBufferStride_
22000 Возвращает std::move( *this )
```

<a id="sym-1957574"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22004 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBufferStride(uint16_t geometryIndexAndFlagsBufferStride_)
```

AST · строки 22004–22009

```
22007 Записывает в geometryIndexAndFlagsBufferStride значение geometryIndexAndFlagsBufferStride_
22008 Возвращает *this
```

<a id="sym-1957575"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22012 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBufferStride(uint16_t geometryIndexAndFlagsBufferStride_)
```

AST · строки 22012–22017

```
22015 Записывает в geometryIndexAndFlagsBufferStride значение geometryIndexAndFlagsBufferStride_
22016 Возвращает std::move( *this )
```

<a id="sym-1957576"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22020 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBufferStride(uint16_t opacityMicromapIndexBufferStride_)
```

AST · строки 22020–22025

```
22023 Записывает в opacityMicromapIndexBufferStride значение opacityMicromapIndexBufferStride_
22024 Возвращает *this
```

<a id="sym-1957577"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBufferStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22028 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBufferStride(uint16_t opacityMicromapIndexBufferStride_)
```

AST · строки 22028–22033

```
22031 Записывает в opacityMicromapIndexBufferStride значение opacityMicromapIndexBufferStride_
22032 Возвращает std::move( *this )
```

<a id="sym-1957578"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22035 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBuffer(DeviceAddress indexBuffer_)
```

Границы Ctags · строки 22035–22039

```
22037 Записывает в indexBuffer значение indexBuffer_
22038 Возвращает *this
```

<a id="sym-1957579"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22041 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setIndexBuffer(DeviceAddress indexBuffer_)
```

Границы Ctags · строки 22041–22046

```
22044 Записывает в indexBuffer значение indexBuffer_
22045 Возвращает std::move( *this )
```

<a id="sym-1957580"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22048 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBuffer(DeviceAddress vertexBuffer_)
```

Границы Ctags · строки 22048–22053

```
22051 Записывает в vertexBuffer значение vertexBuffer_
22052 Возвращает *this
```

<a id="sym-1957581"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22055 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setVertexBuffer(DeviceAddress vertexBuffer_)
```

Границы Ctags · строки 22055–22060

```
22058 Записывает в vertexBuffer значение vertexBuffer_
22059 Возвращает std::move( *this )
```

<a id="sym-1957582"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22063 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBuffer(DeviceAddress geometryIndexAndFlagsBuffer_)
```

AST · строки 22063–22068

```
22066 Записывает в geometryIndexAndFlagsBuffer значение geometryIndexAndFlagsBuffer_
22067 Возвращает *this
```

<a id="sym-1957583"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22071 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setGeometryIndexAndFlagsBuffer(DeviceAddress geometryIndexAndFlagsBuffer_)
```

AST · строки 22071–22076

```
22074 Записывает в geometryIndexAndFlagsBuffer значение geometryIndexAndFlagsBuffer_
22075 Возвращает std::move( *this )
```

<a id="sym-1957584"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22078 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapArray(DeviceAddress opacityMicromapArray_)
```

Границы Ctags · строки 22078–22083

```
22081 Записывает в opacityMicromapArray значение opacityMicromapArray_
22082 Возвращает *this
```

<a id="sym-1957585"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22085 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapArray(DeviceAddress opacityMicromapArray_)
```

Границы Ctags · строки 22085–22090

```
22088 Записывает в opacityMicromapArray значение opacityMicromapArray_
22089 Возвращает std::move( *this )
```

<a id="sym-1957586"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22093 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBuffer(DeviceAddress opacityMicromapIndexBuffer_)
```

AST · строки 22093–22098

```
22096 Записывает в opacityMicromapIndexBuffer значение opacityMicromapIndexBuffer_
22097 Возвращает *this
```

<a id="sym-1957587"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22101 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setOpacityMicromapIndexBuffer(DeviceAddress opacityMicromapIndexBuffer_)
```

AST · строки 22101–22106

```
22104 Записывает в opacityMicromapIndexBuffer значение opacityMicromapIndexBuffer_
22105 Возвращает std::move( *this )
```

<a id="sym-1957588"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setInstantiationBoundingBoxLimit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22109 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setInstantiationBoundingBoxLimit(DeviceAddress instantiationBoundingBoxLimit_)
```

AST · строки 22109–22114

```
22112 Записывает в instantiationBoundingBoxLimit значение instantiationBoundingBoxLimit_
22113 Возвращает *this
```

<a id="sym-1957589"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setInstantiationBoundingBoxLimit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22117 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::setInstantiationBoundingBoxLimit(DeviceAddress instantiationBoundingBoxLimit_)
```

AST · строки 22117–22122

```
22120 Записывает в instantiationBoundingBoxLimit значение instantiationBoundingBoxLimit_
22121 Возвращает std::move( *this )
```

<a id="sym-1957590"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22125 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const&() const
```

Границы Ctags · строки 22125–22128

```
22127 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV *>( this )
```

<a id="sym-1957591"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22130 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV&()
```

Границы Ctags · строки 22130–22133

```
22132 Возвращает *reinterpret_cast<VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV *>( this )
```

<a id="sym-1957592"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22135 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const*() const
```

Границы Ctags · строки 22135–22138

```
22137 Возвращает reinterpret_cast<const VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV *>( this )
```

<a id="sym-1957593"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22140 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV*()
```

Границы Ctags · строки 22140–22143

```
22142 Возвращает reinterpret_cast<VkClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV *>( this )
```

<a id="sym-1957594"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22164 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  clusterID, clusterFlags, triangleCount, vertexCount, positionTruncateBitCount, indexType, opacityMicromapIndexType, baseGeometryIndexAndGeometryFlags, indexBufferStride, vertexBufferStride, geometryIndexAndFlagsBufferStride, opacityMicromapIndexBufferStride, indexBuffer, vertexBuffer, geometryIndexAndFlagsBuffer, opacityMicromapArray, opacityMicromapIndexBuffer, instantiationBoundingBoxLimit . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22164–22184

```
22166 Возвращает std::tie( clusterID, clusterFlags, triangleCount, vertexCount, positionTruncateBitCount, indexType, opacityMicromapIndexType, baseGeometryIndexAndGeometryFlags, indexBufferStride, vertexBufferStride, geometryIndexAndFlagsBufferStride, opacityMicromapIndexBufferStride, indexBuffer, vertexBuffer, geometryIndexAndFlagsBuffer, opacityMicromapArray, opacityMicromapIndexBuffer, instantiationBoundingBoxLimit )
```

<a id="sym-1957595"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22188 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator <=>(ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const &) const
```

Явное объявление · строки 22188–22188

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957596"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22190 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator ==(ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const & rhs) const
```

AST · строки 22190–22205

```
22192 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
22193   Возвращает this->reflect() == rhs.reflect()
22194   Ветка препроцессора — # else
22195     Возвращает ( clusterID == rhs.clusterID ) && ( clusterFlags == rhs.clusterFlags ) && ( triangleCount == rhs.triangleCount ) && ( vertexCount == rhs.vertexCount ) && ( positionTruncateBitCount == rhs.positionTruncateBitCount ) && ( indexType == rhs.indexType ) && ( opacityMicromapIndexType == rhs.opacityMicromapIndexType ) && ( baseGeometryIndexAndGeometryFlags == rhs.baseGeometryIndexAndGeometryFlags ) && ( indexBufferStride == rhs.indexBufferStride ) && ( vertexBufferStride == rhs.vertexBufferStride ) && ( geometryIndexAndFlagsBufferStride == rhs.geometryIndexAndFlagsBufferStride ) && ( opacityMicromapIndexBufferStride == rhs.opacityMicromapIndexBufferStride ) && ( indexBuffer == rhs.indexBuffer ) && ( vertexBuffer == rhs.vertexBuffer ) && ( geometryIndexAndFlagsBuffer == rhs.geometryIndexAndFlagsBuffer ) && ( opacityMicromapArray == rhs.opacityMicromapArray ) && ( opacityMicromapIndexBuffer == rhs.opacityMicromapIndexBuffer ) && ( instantiationBoundingBoxLimit == rhs.instantiationBoundingBoxLimit )
```

<a id="sym-1957597"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22207 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV::operator !=(ClusterAccelerationStructureBuildTriangleClusterTemplateInfoNV const & rhs) const
```

AST · строки 22207–22210

```
22209 Возвращает !operator==( rhs )
```

<a id="sym-1957598"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::ClusterAccelerationStructureClustersBottomLevelInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22252 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::ClusterAccelerationStructureClustersBottomLevelInputNV(uint32_t maxTotalClusterCount_={},uint32_t maxClusterCountPerAccelerationStructure_={},void * pNext_=nullptr)
```

Границы Ctags · строки 22252–22259

```
22258 Пустое тело функции.
```

<a id="sym-1957599"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::ClusterAccelerationStructureClustersBottomLevelInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22261 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::ClusterAccelerationStructureClustersBottomLevelInputNV(ClusterAccelerationStructureClustersBottomLevelInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957600"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::ClusterAccelerationStructureClustersBottomLevelInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22264 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::ClusterAccelerationStructureClustersBottomLevelInputNV(VkClusterAccelerationStructureClustersBottomLevelInputNV const & rhs)
```

AST · строки 22264–22267

```
22265 Инициализирует — : ClusterAccelerationStructureClustersBottomLevelInputNV( *reinterpret_cast<ClusterAccelerationStructureClustersBottomLevelInputNV const *>( &rhs ) )
22266 Пустое тело функции.
```

<a id="sym-1957601"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22270 · prototype

```
ClusterAccelerationStructureClustersBottomLevelInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator =(ClusterAccelerationStructureClustersBottomLevelInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957602"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22274 · function

```
ClusterAccelerationStructureClustersBottomLevelInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator =(VkClusterAccelerationStructureClustersBottomLevelInputNV const & rhs)
```

AST · строки 22274–22278

```
22276 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureClustersBottomLevelInputNV const *>( &rhs )
22277 Возвращает *this
```

<a id="sym-1957603"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22281 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureClustersBottomLevelInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22281–22285

```
22283 Записывает в pNext значение pNext_
22284 Возвращает *this
```

<a id="sym-1957604"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22287 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureClustersBottomLevelInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22287–22291

```
22289 Записывает в pNext значение pNext_
22290 Возвращает std::move( *this )
```

<a id="sym-1957605"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxTotalClusterCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22293 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureClustersBottomLevelInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxTotalClusterCount(uint32_t maxTotalClusterCount_)
```

Границы Ctags · строки 22293–22298

```
22296 Записывает в maxTotalClusterCount значение maxTotalClusterCount_
22297 Возвращает *this
```

<a id="sym-1957606"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxTotalClusterCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22300 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureClustersBottomLevelInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxTotalClusterCount(uint32_t maxTotalClusterCount_)
```

Границы Ctags · строки 22300–22305

```
22303 Записывает в maxTotalClusterCount значение maxTotalClusterCount_
22304 Возвращает std::move( *this )
```

<a id="sym-1957607"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxClusterCountPerAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22308 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureClustersBottomLevelInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxClusterCountPerAccelerationStructure(uint32_t maxClusterCountPerAccelerationStructure_)
```

AST · строки 22308–22313

```
22311 Записывает в maxClusterCountPerAccelerationStructure значение maxClusterCountPerAccelerationStructure_
22312 Возвращает *this
```

<a id="sym-1957608"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxClusterCountPerAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22316 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureClustersBottomLevelInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::setMaxClusterCountPerAccelerationStructure(uint32_t maxClusterCountPerAccelerationStructure_)
```

AST · строки 22316–22321

```
22319 Записывает в maxClusterCountPerAccelerationStructure значение maxClusterCountPerAccelerationStructure_
22320 Возвращает std::move( *this )
```

<a id="sym-1957609"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22324 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV const&() const
```

Границы Ctags · строки 22324–22327

```
22326 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureClustersBottomLevelInputNV *>( this )
```

<a id="sym-1957610"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22329 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV&()
```

Границы Ctags · строки 22329–22332

```
22331 Возвращает *reinterpret_cast<VkClusterAccelerationStructureClustersBottomLevelInputNV *>( this )
```

<a id="sym-1957611"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22334 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV const*() const
```

Границы Ctags · строки 22334–22337

```
22336 Возвращает reinterpret_cast<const VkClusterAccelerationStructureClustersBottomLevelInputNV *>( this )
```

<a id="sym-1957612"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22339 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator VkClusterAccelerationStructureClustersBottomLevelInputNV*()
```

Границы Ctags · строки 22339–22342

```
22341 Возвращает reinterpret_cast<VkClusterAccelerationStructureClustersBottomLevelInputNV *>( this )
```

<a id="sym-1957613"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22345 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxTotalClusterCount, maxClusterCountPerAccelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22345–22348

```
22347 Возвращает std::tie( sType, pNext, maxTotalClusterCount, maxClusterCountPerAccelerationStructure )
```

<a id="sym-1957614"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22352 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator <=>(ClusterAccelerationStructureClustersBottomLevelInputNV const &) const
```

Явное объявление · строки 22352–22352

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957615"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22354 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator ==(ClusterAccelerationStructureClustersBottomLevelInputNV const & rhs) const
```

AST · строки 22354–22362

```
22356 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
22357   Возвращает this->reflect() == rhs.reflect()
22358   Ветка препроцессора — # else
22359     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxTotalClusterCount == rhs.maxTotalClusterCount ) && ( maxClusterCountPerAccelerationStructure == rhs.maxClusterCountPerAccelerationStructure )
```

<a id="sym-1957616"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22364 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureClustersBottomLevelInputNV::operator !=(ClusterAccelerationStructureClustersBottomLevelInputNV const & rhs) const
```

AST · строки 22364–22367

```
22366 Возвращает !operator==( rhs )
```

<a id="sym-1957617"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::ClusterAccelerationStructureTriangleClusterInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22401 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::ClusterAccelerationStructureTriangleClusterInputNV(Format vertexFormat_=Format::eUndefined,uint32_t maxGeometryIndexValue_={},uint32_t maxClusterUniqueGeometryCount_={},uint32_t maxClusterTriangleCount_={},uint32_t maxClusterVertexCount_={},uint32_t maxTotalTriangleCount_={},uint32_t maxTotalVertexCount_={},uint32_t minPositionTruncateBitCount_={},void * pNext_=nullptr)
```

Границы Ctags · строки 22401–22420

```
22419 Пустое тело функции.
```

<a id="sym-1957618"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::ClusterAccelerationStructureTriangleClusterInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22423 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::ClusterAccelerationStructureTriangleClusterInputNV(ClusterAccelerationStructureTriangleClusterInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957619"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::ClusterAccelerationStructureTriangleClusterInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22425 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::ClusterAccelerationStructureTriangleClusterInputNV(VkClusterAccelerationStructureTriangleClusterInputNV const & rhs)
```

AST · строки 22425–22428

```
22426 Инициализирует — : ClusterAccelerationStructureTriangleClusterInputNV( *reinterpret_cast<ClusterAccelerationStructureTriangleClusterInputNV const *>( &rhs ) )
22427 Пустое тело функции.
```

<a id="sym-1957620"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22431 · prototype

```
ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator =(ClusterAccelerationStructureTriangleClusterInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957621"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22434 · function

```
ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator =(VkClusterAccelerationStructureTriangleClusterInputNV const & rhs)
```

Границы Ctags · строки 22434–22438

```
22436 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureTriangleClusterInputNV const *>( &rhs )
22437 Возвращает *this
```

<a id="sym-1957622"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22441 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22441–22445

```
22443 Записывает в pNext значение pNext_
22444 Возвращает *this
```

<a id="sym-1957623"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22447 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22447–22451

```
22449 Записывает в pNext значение pNext_
22450 Возвращает std::move( *this )
```

<a id="sym-1957624"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22453 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 22453–22457

```
22455 Записывает в vertexFormat значение vertexFormat_
22456 Возвращает *this
```

<a id="sym-1957625"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22459 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 22459–22463

```
22461 Записывает в vertexFormat значение vertexFormat_
22462 Возвращает std::move( *this )
```

<a id="sym-1957626"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxGeometryIndexValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22465 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxGeometryIndexValue(uint32_t maxGeometryIndexValue_)
```

Границы Ctags · строки 22465–22470

```
22468 Записывает в maxGeometryIndexValue значение maxGeometryIndexValue_
22469 Возвращает *this
```

<a id="sym-1957627"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxGeometryIndexValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22472 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxGeometryIndexValue(uint32_t maxGeometryIndexValue_)
```

Границы Ctags · строки 22472–22477

```
22475 Записывает в maxGeometryIndexValue значение maxGeometryIndexValue_
22476 Возвращает std::move( *this )
```

<a id="sym-1957628"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterUniqueGeometryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22479 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterUniqueGeometryCount(uint32_t maxClusterUniqueGeometryCount_)
```

Границы Ctags · строки 22479–22484

```
22482 Записывает в maxClusterUniqueGeometryCount значение maxClusterUniqueGeometryCount_
22483 Возвращает *this
```

<a id="sym-1957629"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterUniqueGeometryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22486 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterUniqueGeometryCount(uint32_t maxClusterUniqueGeometryCount_)
```

Границы Ctags · строки 22486–22491

```
22489 Записывает в maxClusterUniqueGeometryCount значение maxClusterUniqueGeometryCount_
22490 Возвращает std::move( *this )
```

<a id="sym-1957630"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22493 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterTriangleCount(uint32_t maxClusterTriangleCount_)
```

Границы Ctags · строки 22493–22498

```
22496 Записывает в maxClusterTriangleCount значение maxClusterTriangleCount_
22497 Возвращает *this
```

<a id="sym-1957631"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22500 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterTriangleCount(uint32_t maxClusterTriangleCount_)
```

Границы Ctags · строки 22500–22505

```
22503 Записывает в maxClusterTriangleCount значение maxClusterTriangleCount_
22504 Возвращает std::move( *this )
```

<a id="sym-1957632"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22507 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterVertexCount(uint32_t maxClusterVertexCount_)
```

Границы Ctags · строки 22507–22512

```
22510 Записывает в maxClusterVertexCount значение maxClusterVertexCount_
22511 Возвращает *this
```

<a id="sym-1957633"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22514 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxClusterVertexCount(uint32_t maxClusterVertexCount_)
```

Границы Ctags · строки 22514–22519

```
22517 Записывает в maxClusterVertexCount значение maxClusterVertexCount_
22518 Возвращает std::move( *this )
```

<a id="sym-1957634"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22521 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalTriangleCount(uint32_t maxTotalTriangleCount_)
```

Границы Ctags · строки 22521–22526

```
22524 Записывает в maxTotalTriangleCount значение maxTotalTriangleCount_
22525 Возвращает *this
```

<a id="sym-1957635"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalTriangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22528 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalTriangleCount(uint32_t maxTotalTriangleCount_)
```

Границы Ctags · строки 22528–22533

```
22531 Записывает в maxTotalTriangleCount значение maxTotalTriangleCount_
22532 Возвращает std::move( *this )
```

<a id="sym-1957636"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22535 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalVertexCount(uint32_t maxTotalVertexCount_)
```

Границы Ctags · строки 22535–22539

```
22537 Записывает в maxTotalVertexCount значение maxTotalVertexCount_
22538 Возвращает *this
```

<a id="sym-1957637"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22541 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMaxTotalVertexCount(uint32_t maxTotalVertexCount_)
```

Границы Ctags · строки 22541–22545

```
22543 Записывает в maxTotalVertexCount значение maxTotalVertexCount_
22544 Возвращает std::move( *this )
```

<a id="sym-1957638"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMinPositionTruncateBitCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22547 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMinPositionTruncateBitCount(uint32_t minPositionTruncateBitCount_)
```

Границы Ctags · строки 22547–22552

```
22550 Записывает в minPositionTruncateBitCount значение minPositionTruncateBitCount_
22551 Возвращает *this
```

<a id="sym-1957639"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMinPositionTruncateBitCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22554 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureTriangleClusterInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::setMinPositionTruncateBitCount(uint32_t minPositionTruncateBitCount_)
```

Границы Ctags · строки 22554–22559

```
22557 Записывает в minPositionTruncateBitCount значение minPositionTruncateBitCount_
22558 Возвращает std::move( *this )
```

<a id="sym-1957640"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22562 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV const&() const
```

Границы Ctags · строки 22562–22565

```
22564 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureTriangleClusterInputNV *>( this )
```

<a id="sym-1957641"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22567 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV&()
```

Границы Ctags · строки 22567–22570

```
22569 Возвращает *reinterpret_cast<VkClusterAccelerationStructureTriangleClusterInputNV *>( this )
```

<a id="sym-1957642"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22572 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV const*() const
```

Границы Ctags · строки 22572–22575

```
22574 Возвращает reinterpret_cast<const VkClusterAccelerationStructureTriangleClusterInputNV *>( this )
```

<a id="sym-1957643"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22577 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator VkClusterAccelerationStructureTriangleClusterInputNV*()
```

Границы Ctags · строки 22577–22580

```
22579 Возвращает reinterpret_cast<VkClusterAccelerationStructureTriangleClusterInputNV *>( this )
```

<a id="sym-1957644"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22593 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexFormat, maxGeometryIndexValue, maxClusterUniqueGeometryCount, maxClusterTriangleCount, maxClusterVertexCount, maxTotalTriangleCount, maxTotalVertexCount, minPositionTruncateBitCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22593–22605

```
22595 Возвращает std::tie( sType, pNext, vertexFormat, maxGeometryIndexValue, maxClusterUniqueGeometryCount, maxClusterTriangleCount, maxClusterVertexCount, maxTotalTriangleCount, maxTotalVertexCount, minPositionTruncateBitCount )
```

<a id="sym-1957645"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22609 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator <=>(ClusterAccelerationStructureTriangleClusterInputNV const &) const
```

Явное объявление · строки 22609–22609

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957646"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22611 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator ==(ClusterAccelerationStructureTriangleClusterInputNV const & rhs) const
```

AST · строки 22611–22622

```
22613 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
22614   Возвращает this->reflect() == rhs.reflect()
22615   Ветка препроцессора — # else
22616     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( vertexFormat == rhs.vertexFormat ) && ( maxGeometryIndexValue == rhs.maxGeometryIndexValue ) && ( maxClusterUniqueGeometryCount == rhs.maxClusterUniqueGeometryCount ) && ( maxClusterTriangleCount == rhs.maxClusterTriangleCount ) && ( maxClusterVertexCount == rhs.maxClusterVertexCount ) && ( maxTotalTriangleCount == rhs.maxTotalTriangleCount ) && ( maxTotalVertexCount == rhs.maxTotalVertexCount ) && ( minPositionTruncateBitCount == rhs.minPositionTruncateBitCount )
```

<a id="sym-1957647"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22624 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureTriangleClusterInputNV::operator !=(ClusterAccelerationStructureTriangleClusterInputNV const & rhs) const
```

AST · строки 22624–22627

```
22626 Возвращает !operator==( rhs )
```

<a id="sym-1957648"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::ClusterAccelerationStructureMoveObjectsInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22668 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::ClusterAccelerationStructureMoveObjectsInputNV(ClusterAccelerationStructureTypeNV type_=ClusterAccelerationStructureTypeNV::eClustersBottomLevel,Bool32 noMoveOverlap_={},DeviceSize maxMovedBytes_={},void * pNext_=nullptr)
```

AST · строки 22668–22677

```
22672 Инициализирует — : pNext{ pNext_ } , type{ type_ } , noMoveOverlap{ noMoveOverlap_ } , maxMovedBytes{ maxMovedBytes_ }
22676 Пустое тело функции.
```

<a id="sym-1957649"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::ClusterAccelerationStructureMoveObjectsInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22680 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::ClusterAccelerationStructureMoveObjectsInputNV(ClusterAccelerationStructureMoveObjectsInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957650"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::ClusterAccelerationStructureMoveObjectsInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22682 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::ClusterAccelerationStructureMoveObjectsInputNV(VkClusterAccelerationStructureMoveObjectsInputNV const & rhs)
```

AST · строки 22682–22685

```
22683 Инициализирует — : ClusterAccelerationStructureMoveObjectsInputNV( *reinterpret_cast<ClusterAccelerationStructureMoveObjectsInputNV const *>( &rhs ) )
22684 Пустое тело функции.
```

<a id="sym-1957651"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22687 · prototype

```
ClusterAccelerationStructureMoveObjectsInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator =(ClusterAccelerationStructureMoveObjectsInputNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957652"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22690 · function

```
ClusterAccelerationStructureMoveObjectsInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator =(VkClusterAccelerationStructureMoveObjectsInputNV const & rhs)
```

Границы Ctags · строки 22690–22694

```
22692 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureMoveObjectsInputNV const *>( &rhs )
22693 Возвращает *this
```

<a id="sym-1957653"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22697 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22697–22701

```
22699 Записывает в pNext значение pNext_
22700 Возвращает *this
```

<a id="sym-1957654"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22703 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22703–22707

```
22705 Записывает в pNext значение pNext_
22706 Возвращает std::move( *this )
```

<a id="sym-1957655"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22709 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setType(ClusterAccelerationStructureTypeNV type_)
```

Границы Ctags · строки 22709–22713

```
22711 Записывает в type значение type_
22712 Возвращает *this
```

<a id="sym-1957656"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22715 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setType(ClusterAccelerationStructureTypeNV type_)
```

Границы Ctags · строки 22715–22719

```
22717 Записывает в type значение type_
22718 Возвращает std::move( *this )
```

<a id="sym-1957657"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setNoMoveOverlap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22721 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setNoMoveOverlap(Bool32 noMoveOverlap_)
```

Границы Ctags · строки 22721–22725

```
22723 Записывает в noMoveOverlap значение noMoveOverlap_
22724 Возвращает *this
```

<a id="sym-1957658"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setNoMoveOverlap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22727 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setNoMoveOverlap(Bool32 noMoveOverlap_)
```

Границы Ctags · строки 22727–22731

```
22729 Записывает в noMoveOverlap значение noMoveOverlap_
22730 Возвращает std::move( *this )
```

<a id="sym-1957659"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setMaxMovedBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22733 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setMaxMovedBytes(DeviceSize maxMovedBytes_)
```

Границы Ctags · строки 22733–22737

```
22735 Записывает в maxMovedBytes значение maxMovedBytes_
22736 Возвращает *this
```

<a id="sym-1957660"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setMaxMovedBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22739 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::setMaxMovedBytes(DeviceSize maxMovedBytes_)
```

Границы Ctags · строки 22739–22743

```
22741 Записывает в maxMovedBytes значение maxMovedBytes_
22742 Возвращает std::move( *this )
```

<a id="sym-1957661"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22746 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV const&() const
```

Границы Ctags · строки 22746–22749

```
22748 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureMoveObjectsInputNV *>( this )
```

<a id="sym-1957662"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22751 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV&()
```

Границы Ctags · строки 22751–22754

```
22753 Возвращает *reinterpret_cast<VkClusterAccelerationStructureMoveObjectsInputNV *>( this )
```

<a id="sym-1957663"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22756 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV const*() const
```

Границы Ctags · строки 22756–22759

```
22758 Возвращает reinterpret_cast<const VkClusterAccelerationStructureMoveObjectsInputNV *>( this )
```

<a id="sym-1957664"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22761 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator VkClusterAccelerationStructureMoveObjectsInputNV*()
```

Границы Ctags · строки 22761–22764

```
22763 Возвращает reinterpret_cast<VkClusterAccelerationStructureMoveObjectsInputNV *>( this )
```

<a id="sym-1957665"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22768 · function

```
std::tuple<StructureType const &,void * const &,ClusterAccelerationStructureTypeNV const &,Bool32 const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, noMoveOverlap, maxMovedBytes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22768–22771

```
22770 Возвращает std::tie( sType, pNext, type, noMoveOverlap, maxMovedBytes )
```

<a id="sym-1957666"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22775 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator <=>(ClusterAccelerationStructureMoveObjectsInputNV const &) const
```

Явное объявление · строки 22775–22775

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957667"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22777 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator ==(ClusterAccelerationStructureMoveObjectsInputNV const & rhs) const
```

AST · строки 22777–22785

```
22779 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
22780   Возвращает this->reflect() == rhs.reflect()
22781   Ветка препроцессора — # else
22782     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type ) && ( noMoveOverlap == rhs.noMoveOverlap ) && ( maxMovedBytes == rhs.maxMovedBytes )
```

<a id="sym-1957668"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22787 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInputNV::operator !=(ClusterAccelerationStructureMoveObjectsInputNV const & rhs) const
```

AST · строки 22787–22790

```
22789 Возвращает !operator==( rhs )
```

<a id="sym-1957669"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::ClusterAccelerationStructureOpInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22820 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::ClusterAccelerationStructureOpInputNV(ClusterAccelerationStructureClustersBottomLevelInputNV * pClustersBottomLevel_={} )
```

Границы Ctags · строки 22820–22823

```
22822 Пустое тело функции.
```

<a id="sym-1957670"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::ClusterAccelerationStructureOpInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22825 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::ClusterAccelerationStructureOpInputNV(ClusterAccelerationStructureTriangleClusterInputNV * pTriangleClusters_)
```

Границы Ctags · строки 22825–22828

```
22827 Пустое тело функции.
```

<a id="sym-1957671"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::ClusterAccelerationStructureOpInputNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22830 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::ClusterAccelerationStructureOpInputNV(ClusterAccelerationStructureMoveObjectsInputNV * pMoveObjects_)
```

Границы Ctags · строки 22830–22833

```
22832 Пустое тело функции.
```

<a id="sym-1957672"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPClustersBottomLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22838 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureOpInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPClustersBottomLevel(ClusterAccelerationStructureClustersBottomLevelInputNV * pClustersBottomLevel_)
```

Границы Ctags · строки 22838–22843

```
22841 Записывает в pClustersBottomLevel значение pClustersBottomLevel_
22842 Возвращает *this
```

<a id="sym-1957673"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPClustersBottomLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22846 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureOpInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPClustersBottomLevel(ClusterAccelerationStructureClustersBottomLevelInputNV * pClustersBottomLevel_)
```

Границы Ctags · строки 22846–22851

```
22849 Записывает в pClustersBottomLevel значение pClustersBottomLevel_
22850 Возвращает std::move( *this )
```

<a id="sym-1957674"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPTriangleClusters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22854 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureOpInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPTriangleClusters(ClusterAccelerationStructureTriangleClusterInputNV * pTriangleClusters_)
```

Границы Ctags · строки 22854–22859

```
22857 Записывает в pTriangleClusters значение pTriangleClusters_
22858 Возвращает *this
```

<a id="sym-1957675"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPTriangleClusters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22862 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureOpInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPTriangleClusters(ClusterAccelerationStructureTriangleClusterInputNV * pTriangleClusters_)
```

Границы Ctags · строки 22862–22867

```
22865 Записывает в pTriangleClusters значение pTriangleClusters_
22866 Возвращает std::move( *this )
```

<a id="sym-1957676"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPMoveObjects

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22869 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureOpInputNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPMoveObjects(ClusterAccelerationStructureMoveObjectsInputNV * pMoveObjects_)
```

Границы Ctags · строки 22869–22874

```
22872 Записывает в pMoveObjects значение pMoveObjects_
22873 Возвращает *this
```

<a id="sym-1957677"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPMoveObjects

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22876 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureOpInputNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::setPMoveObjects(ClusterAccelerationStructureMoveObjectsInputNV * pMoveObjects_)
```

Границы Ctags · строки 22876–22881

```
22879 Записывает в pMoveObjects значение pMoveObjects_
22880 Возвращает std::move( *this )
```

<a id="sym-1957678"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::operator VkClusterAccelerationStructureOpInputNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22884 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::operator VkClusterAccelerationStructureOpInputNV const&() const
```

Границы Ctags · строки 22884–22887

```
22886 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureOpInputNV *>( this )
```

<a id="sym-1957679"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::operator VkClusterAccelerationStructureOpInputNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22889 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureOpInputNV::operator VkClusterAccelerationStructureOpInputNV&()
```

Границы Ctags · строки 22889–22892

```
22891 Возвращает *reinterpret_cast<VkClusterAccelerationStructureOpInputNV *>( this )
```

<a id="sym-1957680"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::ClusterAccelerationStructureInputInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22924 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::ClusterAccelerationStructureInputInfoNV(uint32_t maxAccelerationStructureCount_={},BuildAccelerationStructureFlagsKHR flags_={},ClusterAccelerationStructureOpTypeNV opType_=ClusterAccelerationStructureOpTypeNV::eMoveObjects,ClusterAccelerationStructureOpModeNV opMode_=ClusterAccelerationStructureOpModeNV::eImplicitDestinations,ClusterAccelerationStructureOpInputNV opInput_={},void * pNext_=nullptr)
```

AST · строки 22924–22937

```
22930 Инициализирует — : pNext{ pNext_ } , maxAccelerationStructureCount{ maxAccelerationStructureCount_ } , flags{ flags_ } , opType{ opType_ } , opMode{ opMode_ } , opInput{ opInput_ }
22936 Пустое тело функции.
```

<a id="sym-1957681"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::ClusterAccelerationStructureInputInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22939 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::ClusterAccelerationStructureInputInfoNV(ClusterAccelerationStructureInputInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957682"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::ClusterAccelerationStructureInputInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22941 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::ClusterAccelerationStructureInputInfoNV(VkClusterAccelerationStructureInputInfoNV const & rhs)
```

AST · строки 22941–22944

```
22942 Инициализирует — : ClusterAccelerationStructureInputInfoNV( *reinterpret_cast<ClusterAccelerationStructureInputInfoNV const *>( &rhs ) )
22943 Пустое тело функции.
```

<a id="sym-1957683"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22946 · prototype

```
ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator =(ClusterAccelerationStructureInputInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957684"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22949 · function

```
ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator =(VkClusterAccelerationStructureInputInfoNV const & rhs)
```

Границы Ctags · строки 22949–22953

```
22951 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureInputInfoNV const *>( &rhs )
22952 Возвращает *this
```

<a id="sym-1957685"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22956 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22956–22960

```
22958 Записывает в pNext значение pNext_
22959 Возвращает *this
```

<a id="sym-1957686"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22962 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 22962–22966

```
22964 Записывает в pNext значение pNext_
22965 Возвращает std::move( *this )
```

<a id="sym-1957687"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setMaxAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22968 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setMaxAccelerationStructureCount(uint32_t maxAccelerationStructureCount_)
```

Границы Ctags · строки 22968–22973

```
22971 Записывает в maxAccelerationStructureCount значение maxAccelerationStructureCount_
22972 Возвращает *this
```

<a id="sym-1957688"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setMaxAccelerationStructureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22975 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setMaxAccelerationStructureCount(uint32_t maxAccelerationStructureCount_)
```

Границы Ctags · строки 22975–22980

```
22978 Записывает в maxAccelerationStructureCount значение maxAccelerationStructureCount_
22979 Возвращает std::move( *this )
```

<a id="sym-1957689"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22982 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setFlags(BuildAccelerationStructureFlagsKHR flags_)
```

Границы Ctags · строки 22982–22986

```
22984 Записывает в flags значение flags_
22985 Возвращает *this
```

<a id="sym-1957690"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22988 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setFlags(BuildAccelerationStructureFlagsKHR flags_)
```

Границы Ctags · строки 22988–22992

```
22990 Записывает в flags значение flags_
22991 Возвращает std::move( *this )
```

<a id="sym-1957691"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 22994 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpType(ClusterAccelerationStructureOpTypeNV opType_)
```

Границы Ctags · строки 22994–22998

```
22996 Записывает в opType значение opType_
22997 Возвращает *this
```

<a id="sym-1957692"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23000 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpType(ClusterAccelerationStructureOpTypeNV opType_)
```

Границы Ctags · строки 23000–23004

```
23002 Записывает в opType значение opType_
23003 Возвращает std::move( *this )
```

<a id="sym-1957693"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23006 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpMode(ClusterAccelerationStructureOpModeNV opMode_)
```

Границы Ctags · строки 23006–23010

```
23008 Записывает в opMode значение opMode_
23009 Возвращает *this
```

<a id="sym-1957694"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23012 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpMode(ClusterAccelerationStructureOpModeNV opMode_)
```

Границы Ctags · строки 23012–23016

```
23014 Записывает в opMode значение opMode_
23015 Возвращает std::move( *this )
```

<a id="sym-1957695"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpInput

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23018 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpInput(ClusterAccelerationStructureOpInputNV const & opInput_)
```

Границы Ctags · строки 23018–23022

```
23020 Записывает в opInput значение opInput_
23021 Возвращает *this
```

<a id="sym-1957696"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpInput

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23024 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInputInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::setOpInput(ClusterAccelerationStructureOpInputNV const & opInput_)
```

Границы Ctags · строки 23024–23029

```
23027 Записывает в opInput значение opInput_
23028 Возвращает std::move( *this )
```

<a id="sym-1957697"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23032 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV const&() const
```

Границы Ctags · строки 23032–23035

```
23034 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureInputInfoNV *>( this )
```

<a id="sym-1957698"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23037 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV&()
```

Границы Ctags · строки 23037–23040

```
23039 Возвращает *reinterpret_cast<VkClusterAccelerationStructureInputInfoNV *>( this )
```

<a id="sym-1957699"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23042 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV const*() const
```

Границы Ctags · строки 23042–23045

```
23044 Возвращает reinterpret_cast<const VkClusterAccelerationStructureInputInfoNV *>( this )
```

<a id="sym-1957700"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23047 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::operator VkClusterAccelerationStructureInputInfoNV*()
```

Границы Ctags · строки 23047–23050

```
23049 Возвращает reinterpret_cast<VkClusterAccelerationStructureInputInfoNV *>( this )
```

<a id="sym-1957701"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23060 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInputInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxAccelerationStructureCount, flags, opType, opMode, opInput . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23060–23063

```
23062 Возвращает std::tie( sType, pNext, maxAccelerationStructureCount, flags, opType, opMode, opInput )
```

<a id="sym-1957702"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::StridedDeviceAddressRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23097 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::StridedDeviceAddressRegionKHR(DeviceAddress deviceAddress_={},DeviceSize stride_={},DeviceSize size_={} )
```

Границы Ctags · строки 23097–23102

```
23101 Пустое тело функции.
```

<a id="sym-1957703"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::StridedDeviceAddressRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23104 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::StridedDeviceAddressRegionKHR(StridedDeviceAddressRegionKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957704"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::StridedDeviceAddressRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23106 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::StridedDeviceAddressRegionKHR(VkStridedDeviceAddressRegionKHR const & rhs)
```

AST · строки 23106–23109

```
23107 Инициализирует — : StridedDeviceAddressRegionKHR( *reinterpret_cast<StridedDeviceAddressRegionKHR const *>( &rhs ) )
23108 Пустое тело функции.
```

<a id="sym-1957705"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23111 · prototype

```
StridedDeviceAddressRegionKHR & VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator =(StridedDeviceAddressRegionKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957706"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23114 · function

```
StridedDeviceAddressRegionKHR & VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator =(VkStridedDeviceAddressRegionKHR const & rhs)
```

Границы Ctags · строки 23114–23118

```
23116 Записывает в *this значение *reinterpret_cast<StridedDeviceAddressRegionKHR const *>( &rhs )
23117 Возвращает *this
```

<a id="sym-1957707"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23121 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressRegionKHR & VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 23121–23125

```
23123 Записывает в deviceAddress значение deviceAddress_
23124 Возвращает *this
```

<a id="sym-1957708"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23127 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressRegionKHR && VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 23127–23131

```
23129 Записывает в deviceAddress значение deviceAddress_
23130 Возвращает std::move( *this )
```

<a id="sym-1957709"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23133 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressRegionKHR & VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setStride(DeviceSize stride_)
```

Границы Ctags · строки 23133–23137

```
23135 Записывает в stride значение stride_
23136 Возвращает *this
```

<a id="sym-1957710"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23139 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressRegionKHR && VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setStride(DeviceSize stride_)
```

Границы Ctags · строки 23139–23143

```
23141 Записывает в stride значение stride_
23142 Возвращает std::move( *this )
```

<a id="sym-1957711"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23145 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressRegionKHR & VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setSize(DeviceSize size_)
```

Границы Ctags · строки 23145–23149

```
23147 Записывает в size значение size_
23148 Возвращает *this
```

<a id="sym-1957712"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23151 · function

```
VULKAN_HPP_CONSTEXPR_14 StridedDeviceAddressRegionKHR && VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::setSize(DeviceSize size_)
```

Границы Ctags · строки 23151–23155

```
23153 Записывает в size значение size_
23154 Возвращает std::move( *this )
```

<a id="sym-1957713"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23158 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR const&() const
```

Границы Ctags · строки 23158–23161

```
23160 Возвращает *reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( this )
```

<a id="sym-1957714"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23163 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR&()
```

Границы Ctags · строки 23163–23166

```
23165 Возвращает *reinterpret_cast<VkStridedDeviceAddressRegionKHR *>( this )
```

<a id="sym-1957715"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23168 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR const*() const
```

Границы Ctags · строки 23168–23171

```
23170 Возвращает reinterpret_cast<const VkStridedDeviceAddressRegionKHR *>( this )
```

<a id="sym-1957716"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23173 · function

```
VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator VkStridedDeviceAddressRegionKHR*()
```

Границы Ctags · строки 23173–23176

```
23175 Возвращает reinterpret_cast<VkStridedDeviceAddressRegionKHR *>( this )
```

<a id="sym-1957717"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23179 · function

```
std::tuple<DeviceAddress const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::reflect() const
```

Возвращает результат std::tie с аргументами  deviceAddress, stride, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23179–23182

```
23181 Возвращает std::tie( deviceAddress, stride, size )
```

<a id="sym-1957718"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23186 · prototype

```
auto VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator <=>(StridedDeviceAddressRegionKHR const &) const
```

Явное объявление · строки 23186–23186

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957719"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23188 · function

```
bool VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator ==(StridedDeviceAddressRegionKHR const & rhs) const
```

AST · строки 23188–23195

```
23190 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
23191   Возвращает this->reflect() == rhs.reflect()
23192   Ветка препроцессора — # else
23193     Возвращает ( deviceAddress == rhs.deviceAddress ) && ( stride == rhs.stride ) && ( size == rhs.size )
```

<a id="sym-1957720"></a>

## VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23197 · function

```
bool VULKAN_HPP_NAMESPACE::StridedDeviceAddressRegionKHR::operator !=(StridedDeviceAddressRegionKHR const & rhs) const
```

AST · строки 23197–23200

```
23199 Возвращает !operator==( rhs )
```

<a id="sym-1957721"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::ClusterAccelerationStructureCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23227 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::ClusterAccelerationStructureCommandsInfoNV(ClusterAccelerationStructureInputInfoNV input_={},DeviceAddress dstImplicitData_={},DeviceAddress scratchData_={},StridedDeviceAddressRegionKHR dstAddressesArray_={},StridedDeviceAddressRegionKHR dstSizesArray_={},StridedDeviceAddressRegionKHR srcInfosArray_={},DeviceAddress srcInfosCount_={},ClusterAccelerationStructureAddressResolutionFlagsNV addressResolutionFlags_={},void * pNext_=nullptr)
```

Границы Ctags · строки 23227–23246

```
23245 Пустое тело функции.
```

<a id="sym-1957722"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::ClusterAccelerationStructureCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23248 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::ClusterAccelerationStructureCommandsInfoNV(ClusterAccelerationStructureCommandsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957723"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::ClusterAccelerationStructureCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23250 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::ClusterAccelerationStructureCommandsInfoNV(VkClusterAccelerationStructureCommandsInfoNV const & rhs)
```

AST · строки 23250–23253

```
23251 Инициализирует — : ClusterAccelerationStructureCommandsInfoNV( *reinterpret_cast<ClusterAccelerationStructureCommandsInfoNV const *>( &rhs ) )
23252 Пустое тело функции.
```

<a id="sym-1957724"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23255 · prototype

```
ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator =(ClusterAccelerationStructureCommandsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957725"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23258 · function

```
ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator =(VkClusterAccelerationStructureCommandsInfoNV const & rhs)
```

Границы Ctags · строки 23258–23262

```
23260 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureCommandsInfoNV const *>( &rhs )
23261 Возвращает *this
```

<a id="sym-1957726"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23265 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 23265–23269

```
23267 Записывает в pNext значение pNext_
23268 Возвращает *this
```

<a id="sym-1957727"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23271 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 23271–23275

```
23273 Записывает в pNext значение pNext_
23274 Возвращает std::move( *this )
```

<a id="sym-1957728"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setInput

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23277 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setInput(ClusterAccelerationStructureInputInfoNV const & input_)
```

Границы Ctags · строки 23277–23282

```
23280 Записывает в input значение input_
23281 Возвращает *this
```

<a id="sym-1957729"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setInput

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23284 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setInput(ClusterAccelerationStructureInputInfoNV const & input_)
```

Границы Ctags · строки 23284–23289

```
23287 Записывает в input значение input_
23288 Возвращает std::move( *this )
```

<a id="sym-1957730"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstImplicitData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23291 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstImplicitData(DeviceAddress dstImplicitData_)
```

Границы Ctags · строки 23291–23295

```
23293 Записывает в dstImplicitData значение dstImplicitData_
23294 Возвращает *this
```

<a id="sym-1957731"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstImplicitData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23297 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstImplicitData(DeviceAddress dstImplicitData_)
```

Границы Ctags · строки 23297–23301

```
23299 Записывает в dstImplicitData значение dstImplicitData_
23300 Возвращает std::move( *this )
```

<a id="sym-1957732"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23303 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setScratchData(DeviceAddress scratchData_)
```

Границы Ctags · строки 23303–23307

```
23305 Записывает в scratchData значение scratchData_
23306 Возвращает *this
```

<a id="sym-1957733"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23309 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setScratchData(DeviceAddress scratchData_)
```

Границы Ctags · строки 23309–23313

```
23311 Записывает в scratchData значение scratchData_
23312 Возвращает std::move( *this )
```

<a id="sym-1957734"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstAddressesArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23315 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstAddressesArray(StridedDeviceAddressRegionKHR const & dstAddressesArray_)
```

Границы Ctags · строки 23315–23320

```
23318 Записывает в dstAddressesArray значение dstAddressesArray_
23319 Возвращает *this
```

<a id="sym-1957735"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstAddressesArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23322 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstAddressesArray(StridedDeviceAddressRegionKHR const & dstAddressesArray_)
```

Границы Ctags · строки 23322–23327

```
23325 Записывает в dstAddressesArray значение dstAddressesArray_
23326 Возвращает std::move( *this )
```

<a id="sym-1957736"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstSizesArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23329 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstSizesArray(StridedDeviceAddressRegionKHR const & dstSizesArray_)
```

Границы Ctags · строки 23329–23334

```
23332 Записывает в dstSizesArray значение dstSizesArray_
23333 Возвращает *this
```

<a id="sym-1957737"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstSizesArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23336 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setDstSizesArray(StridedDeviceAddressRegionKHR const & dstSizesArray_)
```

Границы Ctags · строки 23336–23341

```
23339 Записывает в dstSizesArray значение dstSizesArray_
23340 Возвращает std::move( *this )
```

<a id="sym-1957738"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23343 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosArray(StridedDeviceAddressRegionKHR const & srcInfosArray_)
```

Границы Ctags · строки 23343–23348

```
23346 Записывает в srcInfosArray значение srcInfosArray_
23347 Возвращает *this
```

<a id="sym-1957739"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23350 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosArray(StridedDeviceAddressRegionKHR const & srcInfosArray_)
```

Границы Ctags · строки 23350–23355

```
23353 Записывает в srcInfosArray значение srcInfosArray_
23354 Возвращает std::move( *this )
```

<a id="sym-1957740"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23357 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosCount(DeviceAddress srcInfosCount_)
```

Границы Ctags · строки 23357–23361

```
23359 Записывает в srcInfosCount значение srcInfosCount_
23360 Возвращает *this
```

<a id="sym-1957741"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23363 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setSrcInfosCount(DeviceAddress srcInfosCount_)
```

Границы Ctags · строки 23363–23367

```
23365 Записывает в srcInfosCount значение srcInfosCount_
23366 Возвращает std::move( *this )
```

<a id="sym-1957742"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setAddressResolutionFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23370 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setAddressResolutionFlags(ClusterAccelerationStructureAddressResolutionFlagsNV addressResolutionFlags_)
```

AST · строки 23370–23375

```
23373 Записывает в addressResolutionFlags значение addressResolutionFlags_
23374 Возвращает *this
```

<a id="sym-1957743"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setAddressResolutionFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23378 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureCommandsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::setAddressResolutionFlags(ClusterAccelerationStructureAddressResolutionFlagsNV addressResolutionFlags_)
```

AST · строки 23378–23383

```
23381 Записывает в addressResolutionFlags значение addressResolutionFlags_
23382 Возвращает std::move( *this )
```

<a id="sym-1957744"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23386 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV const&() const
```

Границы Ctags · строки 23386–23389

```
23388 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureCommandsInfoNV *>( this )
```

<a id="sym-1957745"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23391 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV&()
```

Границы Ctags · строки 23391–23394

```
23393 Возвращает *reinterpret_cast<VkClusterAccelerationStructureCommandsInfoNV *>( this )
```

<a id="sym-1957746"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23396 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV const*() const
```

Границы Ctags · строки 23396–23399

```
23398 Возвращает reinterpret_cast<const VkClusterAccelerationStructureCommandsInfoNV *>( this )
```

<a id="sym-1957747"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23401 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::operator VkClusterAccelerationStructureCommandsInfoNV*()
```

Границы Ctags · строки 23401–23404

```
23403 Возвращает reinterpret_cast<VkClusterAccelerationStructureCommandsInfoNV *>( this )
```

<a id="sym-1957748"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23417 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureCommandsInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, input, dstImplicitData, scratchData, dstAddressesArray, dstSizesArray, srcInfosArray, srcInfosCount, addressResolutionFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23417–23421

```
23419 Возвращает std::tie( sType, pNext, input, dstImplicitData, scratchData, dstAddressesArray, dstSizesArray, srcInfosArray, srcInfosCount, addressResolutionFlags )
```

<a id="sym-1957749"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::ClusterAccelerationStructureGetTemplateIndicesInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23458 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::ClusterAccelerationStructureGetTemplateIndicesInfoNV(DeviceAddress clusterTemplateAddress_={} )
```

Границы Ctags · строки 23458–23461

```
23460 Пустое тело функции.
```

<a id="sym-1957750"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::ClusterAccelerationStructureGetTemplateIndicesInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23464 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::ClusterAccelerationStructureGetTemplateIndicesInfoNV(ClusterAccelerationStructureGetTemplateIndicesInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957751"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::ClusterAccelerationStructureGetTemplateIndicesInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23466 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::ClusterAccelerationStructureGetTemplateIndicesInfoNV(VkClusterAccelerationStructureGetTemplateIndicesInfoNV const & rhs)
```

AST · строки 23466–23469

```
23467 Инициализирует — : ClusterAccelerationStructureGetTemplateIndicesInfoNV( *reinterpret_cast<ClusterAccelerationStructureGetTemplateIndicesInfoNV const *>( &rhs ) )
23468 Пустое тело функции.
```

<a id="sym-1957752"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23472 · prototype

```
ClusterAccelerationStructureGetTemplateIndicesInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator =(ClusterAccelerationStructureGetTemplateIndicesInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957753"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23475 · function

```
ClusterAccelerationStructureGetTemplateIndicesInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator =(VkClusterAccelerationStructureGetTemplateIndicesInfoNV const & rhs)
```

Границы Ctags · строки 23475–23479

```
23477 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureGetTemplateIndicesInfoNV const *>( &rhs )
23478 Возвращает *this
```

<a id="sym-1957754"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::setClusterTemplateAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23482 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGetTemplateIndicesInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::setClusterTemplateAddress(DeviceAddress clusterTemplateAddress_)
```

Границы Ctags · строки 23482–23487

```
23485 Записывает в clusterTemplateAddress значение clusterTemplateAddress_
23486 Возвращает *this
```

<a id="sym-1957755"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::setClusterTemplateAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23489 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureGetTemplateIndicesInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::setClusterTemplateAddress(DeviceAddress clusterTemplateAddress_)
```

Границы Ctags · строки 23489–23494

```
23492 Записывает в clusterTemplateAddress значение clusterTemplateAddress_
23493 Возвращает std::move( *this )
```

<a id="sym-1957756"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23497 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV const&() const
```

Границы Ctags · строки 23497–23500

```
23499 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureGetTemplateIndicesInfoNV *>( this )
```

<a id="sym-1957757"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23502 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV&()
```

Границы Ctags · строки 23502–23505

```
23504 Возвращает *reinterpret_cast<VkClusterAccelerationStructureGetTemplateIndicesInfoNV *>( this )
```

<a id="sym-1957758"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23507 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV const*() const
```

Границы Ctags · строки 23507–23510

```
23509 Возвращает reinterpret_cast<const VkClusterAccelerationStructureGetTemplateIndicesInfoNV *>( this )
```

<a id="sym-1957759"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23512 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator VkClusterAccelerationStructureGetTemplateIndicesInfoNV*()
```

Границы Ctags · строки 23512–23515

```
23514 Возвращает reinterpret_cast<VkClusterAccelerationStructureGetTemplateIndicesInfoNV *>( this )
```

<a id="sym-1957760"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23518 · function

```
std::tuple<DeviceAddress const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  clusterTemplateAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23518–23521

```
23520 Возвращает std::tie( clusterTemplateAddress )
```

<a id="sym-1957761"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23525 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator <=>(ClusterAccelerationStructureGetTemplateIndicesInfoNV const &) const
```

Явное объявление · строки 23525–23525

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957762"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23527 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator ==(ClusterAccelerationStructureGetTemplateIndicesInfoNV const & rhs) const
```

AST · строки 23527–23534

```
23529 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
23530   Возвращает this->reflect() == rhs.reflect()
23531   Ветка препроцессора — # else
23532     Возвращает ( clusterTemplateAddress == rhs.clusterTemplateAddress )
```

<a id="sym-1957763"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23536 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureGetTemplateIndicesInfoNV::operator !=(ClusterAccelerationStructureGetTemplateIndicesInfoNV const & rhs) const
```

AST · строки 23536–23539

```
23538 Возвращает !operator==( rhs )
```

<a id="sym-1957764"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::ClusterAccelerationStructureInstantiateClusterInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23561 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::ClusterAccelerationStructureInstantiateClusterInfoNV(uint32_t clusterIdOffset_={},uint32_t geometryIndexOffset_={},uint32_t reserved_={},DeviceAddress clusterTemplateAddress_={},StridedDeviceAddressNV vertexBuffer_={} )
```

Границы Ctags · строки 23561–23572

```
23571 Пустое тело функции.
```

<a id="sym-1957765"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::ClusterAccelerationStructureInstantiateClusterInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23575 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::ClusterAccelerationStructureInstantiateClusterInfoNV(ClusterAccelerationStructureInstantiateClusterInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957766"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::ClusterAccelerationStructureInstantiateClusterInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23577 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::ClusterAccelerationStructureInstantiateClusterInfoNV(VkClusterAccelerationStructureInstantiateClusterInfoNV const & rhs)
```

AST · строки 23577–23580

```
23578 Инициализирует — : ClusterAccelerationStructureInstantiateClusterInfoNV( *reinterpret_cast<ClusterAccelerationStructureInstantiateClusterInfoNV const *>( &rhs ) )
23579 Пустое тело функции.
```

<a id="sym-1957767"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23583 · prototype

```
ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator =(ClusterAccelerationStructureInstantiateClusterInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957768"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23586 · function

```
ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator =(VkClusterAccelerationStructureInstantiateClusterInfoNV const & rhs)
```

Границы Ctags · строки 23586–23590

```
23588 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureInstantiateClusterInfoNV const *>( &rhs )
23589 Возвращает *this
```

<a id="sym-1957769"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterIdOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23593 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterIdOffset(uint32_t clusterIdOffset_)
```

Границы Ctags · строки 23593–23597

```
23595 Записывает в clusterIdOffset значение clusterIdOffset_
23596 Возвращает *this
```

<a id="sym-1957770"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterIdOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23599 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterIdOffset(uint32_t clusterIdOffset_)
```

Границы Ctags · строки 23599–23603

```
23601 Записывает в clusterIdOffset значение clusterIdOffset_
23602 Возвращает std::move( *this )
```

<a id="sym-1957771"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setGeometryIndexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23605 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setGeometryIndexOffset(uint32_t geometryIndexOffset_)
```

Границы Ctags · строки 23605–23609

```
23607 Записывает в geometryIndexOffset значение geometryIndexOffset_
23608 Возвращает *this
```

<a id="sym-1957772"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setGeometryIndexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23611 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setGeometryIndexOffset(uint32_t geometryIndexOffset_)
```

Границы Ctags · строки 23611–23616

```
23614 Записывает в geometryIndexOffset значение geometryIndexOffset_
23615 Возвращает std::move( *this )
```

<a id="sym-1957773"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setReserved

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23618 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setReserved(uint32_t reserved_)
```

Границы Ctags · строки 23618–23622

```
23620 Записывает в reserved значение reserved_
23621 Возвращает *this
```

<a id="sym-1957774"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setReserved

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23624 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setReserved(uint32_t reserved_)
```

Границы Ctags · строки 23624–23628

```
23626 Записывает в reserved значение reserved_
23627 Возвращает std::move( *this )
```

<a id="sym-1957775"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterTemplateAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23630 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterTemplateAddress(DeviceAddress clusterTemplateAddress_)
```

Границы Ctags · строки 23630–23635

```
23633 Записывает в clusterTemplateAddress значение clusterTemplateAddress_
23634 Возвращает *this
```

<a id="sym-1957776"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterTemplateAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23637 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setClusterTemplateAddress(DeviceAddress clusterTemplateAddress_)
```

Границы Ctags · строки 23637–23642

```
23640 Записывает в clusterTemplateAddress значение clusterTemplateAddress_
23641 Возвращает std::move( *this )
```

<a id="sym-1957777"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23644 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setVertexBuffer(StridedDeviceAddressNV const & vertexBuffer_)
```

Границы Ctags · строки 23644–23649

```
23647 Записывает в vertexBuffer значение vertexBuffer_
23648 Возвращает *this
```

<a id="sym-1957778"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setVertexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23651 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureInstantiateClusterInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::setVertexBuffer(StridedDeviceAddressNV const & vertexBuffer_)
```

Границы Ctags · строки 23651–23656

```
23654 Записывает в vertexBuffer значение vertexBuffer_
23655 Возвращает std::move( *this )
```

<a id="sym-1957779"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23659 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV const&() const
```

Границы Ctags · строки 23659–23662

```
23661 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureInstantiateClusterInfoNV *>( this )
```

<a id="sym-1957780"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23664 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV&()
```

Границы Ctags · строки 23664–23667

```
23666 Возвращает *reinterpret_cast<VkClusterAccelerationStructureInstantiateClusterInfoNV *>( this )
```

<a id="sym-1957781"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23669 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV const*() const
```

Границы Ctags · строки 23669–23672

```
23671 Возвращает reinterpret_cast<const VkClusterAccelerationStructureInstantiateClusterInfoNV *>( this )
```

<a id="sym-1957782"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23674 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator VkClusterAccelerationStructureInstantiateClusterInfoNV*()
```

Границы Ctags · строки 23674–23677

```
23676 Возвращает reinterpret_cast<VkClusterAccelerationStructureInstantiateClusterInfoNV *>( this )
```

<a id="sym-1957783"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23680 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &,DeviceAddress const &,StridedDeviceAddressNV const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  clusterIdOffset, geometryIndexOffset, reserved, clusterTemplateAddress, vertexBuffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23680–23683

```
23682 Возвращает std::tie( clusterIdOffset, geometryIndexOffset, reserved, clusterTemplateAddress, vertexBuffer )
```

<a id="sym-1957784"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23687 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator <=>(ClusterAccelerationStructureInstantiateClusterInfoNV const &) const
```

Явное объявление · строки 23687–23687

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957785"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23689 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator ==(ClusterAccelerationStructureInstantiateClusterInfoNV const & rhs) const
```

AST · строки 23689–23697

```
23691 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
23692   Возвращает this->reflect() == rhs.reflect()
23693   Ветка препроцессора — # else
23694     Возвращает ( clusterIdOffset == rhs.clusterIdOffset ) && ( geometryIndexOffset == rhs.geometryIndexOffset ) && ( reserved == rhs.reserved ) && ( clusterTemplateAddress == rhs.clusterTemplateAddress ) && ( vertexBuffer == rhs.vertexBuffer )
```

<a id="sym-1957786"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23699 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureInstantiateClusterInfoNV::operator !=(ClusterAccelerationStructureInstantiateClusterInfoNV const & rhs) const
```

AST · строки 23699–23702

```
23701 Возвращает !operator==( rhs )
```

<a id="sym-1957787"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::ClusterAccelerationStructureMoveObjectsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23728 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::ClusterAccelerationStructureMoveObjectsInfoNV(DeviceAddress srcAccelerationStructure_={} )
```

Границы Ctags · строки 23728–23731

```
23730 Пустое тело функции.
```

<a id="sym-1957788"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::ClusterAccelerationStructureMoveObjectsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23734 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::ClusterAccelerationStructureMoveObjectsInfoNV(ClusterAccelerationStructureMoveObjectsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957789"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::ClusterAccelerationStructureMoveObjectsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23736 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::ClusterAccelerationStructureMoveObjectsInfoNV(VkClusterAccelerationStructureMoveObjectsInfoNV const & rhs)
```

AST · строки 23736–23739

```
23737 Инициализирует — : ClusterAccelerationStructureMoveObjectsInfoNV( *reinterpret_cast<ClusterAccelerationStructureMoveObjectsInfoNV const *>( &rhs ) )
23738 Пустое тело функции.
```

<a id="sym-1957790"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23741 · prototype

```
ClusterAccelerationStructureMoveObjectsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator =(ClusterAccelerationStructureMoveObjectsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957791"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23744 · function

```
ClusterAccelerationStructureMoveObjectsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator =(VkClusterAccelerationStructureMoveObjectsInfoNV const & rhs)
```

Границы Ctags · строки 23744–23748

```
23746 Записывает в *this значение *reinterpret_cast<ClusterAccelerationStructureMoveObjectsInfoNV const *>( &rhs )
23747 Возвращает *this
```

<a id="sym-1957792"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::setSrcAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23751 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInfoNV & VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::setSrcAccelerationStructure(DeviceAddress srcAccelerationStructure_)
```

Границы Ctags · строки 23751–23756

```
23754 Записывает в srcAccelerationStructure значение srcAccelerationStructure_
23755 Возвращает *this
```

<a id="sym-1957793"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::setSrcAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23758 · function

```
VULKAN_HPP_CONSTEXPR_14 ClusterAccelerationStructureMoveObjectsInfoNV && VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::setSrcAccelerationStructure(DeviceAddress srcAccelerationStructure_)
```

Границы Ctags · строки 23758–23763

```
23761 Записывает в srcAccelerationStructure значение srcAccelerationStructure_
23762 Возвращает std::move( *this )
```

<a id="sym-1957794"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23766 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV const&() const
```

Границы Ctags · строки 23766–23769

```
23768 Возвращает *reinterpret_cast<const VkClusterAccelerationStructureMoveObjectsInfoNV *>( this )
```

<a id="sym-1957795"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23771 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV&()
```

Границы Ctags · строки 23771–23774

```
23773 Возвращает *reinterpret_cast<VkClusterAccelerationStructureMoveObjectsInfoNV *>( this )
```

<a id="sym-1957796"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23776 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV const*() const
```

Границы Ctags · строки 23776–23779

```
23778 Возвращает reinterpret_cast<const VkClusterAccelerationStructureMoveObjectsInfoNV *>( this )
```

<a id="sym-1957797"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23781 · function

```
VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator VkClusterAccelerationStructureMoveObjectsInfoNV*()
```

Границы Ctags · строки 23781–23784

```
23783 Возвращает reinterpret_cast<VkClusterAccelerationStructureMoveObjectsInfoNV *>( this )
```

<a id="sym-1957798"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23787 · function

```
std::tuple<DeviceAddress const &> VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  srcAccelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23787–23790

```
23789 Возвращает std::tie( srcAccelerationStructure )
```

<a id="sym-1957799"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23794 · prototype

```
auto VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator <=>(ClusterAccelerationStructureMoveObjectsInfoNV const &) const
```

Явное объявление · строки 23794–23794

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957800"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23796 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator ==(ClusterAccelerationStructureMoveObjectsInfoNV const & rhs) const
```

AST · строки 23796–23803

```
23798 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
23799   Возвращает this->reflect() == rhs.reflect()
23800   Ветка препроцессора — # else
23801     Возвращает ( srcAccelerationStructure == rhs.srcAccelerationStructure )
```

<a id="sym-1957801"></a>

## VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23805 · function

```
bool VULKAN_HPP_NAMESPACE::ClusterAccelerationStructureMoveObjectsInfoNV::operator !=(ClusterAccelerationStructureMoveObjectsInfoNV const & rhs) const
```

AST · строки 23805–23808

```
23807 Возвращает !operator==( rhs )
```

<a id="sym-1957802"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::CoarseSampleLocationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23829 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::CoarseSampleLocationNV(uint32_t pixelX_={},uint32_t pixelY_={},uint32_t sample_={} )
```

Границы Ctags · строки 23829–23834

```
23833 Пустое тело функции.
```

<a id="sym-1957803"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::CoarseSampleLocationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23836 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::CoarseSampleLocationNV(CoarseSampleLocationNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957804"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::CoarseSampleLocationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23838 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::CoarseSampleLocationNV(VkCoarseSampleLocationNV const & rhs)
```

AST · строки 23838–23841

```
23839 Инициализирует — : CoarseSampleLocationNV( *reinterpret_cast<CoarseSampleLocationNV const *>( &rhs ) )
23840 Пустое тело функции.
```

<a id="sym-1957805"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23843 · prototype

```
CoarseSampleLocationNV & VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator =(CoarseSampleLocationNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957806"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23846 · function

```
CoarseSampleLocationNV & VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator =(VkCoarseSampleLocationNV const & rhs)
```

Границы Ctags · строки 23846–23850

```
23848 Записывает в *this значение *reinterpret_cast<CoarseSampleLocationNV const *>( &rhs )
23849 Возвращает *this
```

<a id="sym-1957807"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23853 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleLocationNV & VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelX(uint32_t pixelX_)
```

Границы Ctags · строки 23853–23857

```
23855 Записывает в pixelX значение pixelX_
23856 Возвращает *this
```

<a id="sym-1957808"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23859 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleLocationNV && VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelX(uint32_t pixelX_)
```

Границы Ctags · строки 23859–23863

```
23861 Записывает в pixelX значение pixelX_
23862 Возвращает std::move( *this )
```

<a id="sym-1957809"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23865 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleLocationNV & VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelY(uint32_t pixelY_)
```

Границы Ctags · строки 23865–23869

```
23867 Записывает в pixelY значение pixelY_
23868 Возвращает *this
```

<a id="sym-1957810"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23871 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleLocationNV && VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setPixelY(uint32_t pixelY_)
```

Границы Ctags · строки 23871–23875

```
23873 Записывает в pixelY значение pixelY_
23874 Возвращает std::move( *this )
```

<a id="sym-1957811"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setSample

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23877 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleLocationNV & VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setSample(uint32_t sample_)
```

Границы Ctags · строки 23877–23881

```
23879 Записывает в sample значение sample_
23880 Возвращает *this
```

<a id="sym-1957812"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setSample

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23883 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleLocationNV && VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::setSample(uint32_t sample_)
```

Границы Ctags · строки 23883–23887

```
23885 Записывает в sample значение sample_
23886 Возвращает std::move( *this )
```

<a id="sym-1957813"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23890 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV const&() const
```

Границы Ctags · строки 23890–23893

```
23892 Возвращает *reinterpret_cast<const VkCoarseSampleLocationNV *>( this )
```

<a id="sym-1957814"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23895 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV&()
```

Границы Ctags · строки 23895–23898

```
23897 Возвращает *reinterpret_cast<VkCoarseSampleLocationNV *>( this )
```

<a id="sym-1957815"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23900 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV const*() const
```

Границы Ctags · строки 23900–23903

```
23902 Возвращает reinterpret_cast<const VkCoarseSampleLocationNV *>( this )
```

<a id="sym-1957816"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23905 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator VkCoarseSampleLocationNV*()
```

Границы Ctags · строки 23905–23908

```
23907 Возвращает reinterpret_cast<VkCoarseSampleLocationNV *>( this )
```

<a id="sym-1957817"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23911 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::reflect() const
```

Возвращает результат std::tie с аргументами  pixelX, pixelY, sample . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23911–23914

```
23913 Возвращает std::tie( pixelX, pixelY, sample )
```

<a id="sym-1957818"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23918 · prototype

```
auto VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator <=>(CoarseSampleLocationNV const &) const
```

Явное объявление · строки 23918–23918

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957819"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23920 · function

```
bool VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator ==(CoarseSampleLocationNV const & rhs) const
```

AST · строки 23920–23927

```
23922 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
23923   Возвращает this->reflect() == rhs.reflect()
23924   Ветка препроцессора — # else
23925     Возвращает ( pixelX == rhs.pixelX ) && ( pixelY == rhs.pixelY ) && ( sample == rhs.sample )
```

<a id="sym-1957820"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23929 · function

```
bool VULKAN_HPP_NAMESPACE::CoarseSampleLocationNV::operator !=(CoarseSampleLocationNV const & rhs) const
```

AST · строки 23929–23932

```
23931 Возвращает !operator==( rhs )
```

<a id="sym-1957821"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23955 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV(ShadingRatePaletteEntryNV shadingRate_=ShadingRatePaletteEntryNV::eNoInvocations,uint32_t sampleCount_={},uint32_t sampleLocationCount_={},const CoarseSampleLocationNV * pSampleLocations_={} )
```

Границы Ctags · строки 23955–23964

```
23963 Пустое тело функции.
```

<a id="sym-1957822"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23966 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV(CoarseSampleOrderCustomNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957823"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23968 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV(VkCoarseSampleOrderCustomNV const & rhs)
```

AST · строки 23968–23971

```
23969 Инициализирует — : CoarseSampleOrderCustomNV( *reinterpret_cast<CoarseSampleOrderCustomNV const *>( &rhs ) )
23970 Пустое тело функции.
```

<a id="sym-1957824"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23974 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::CoarseSampleOrderCustomNV(ShadingRatePaletteEntryNV shadingRate_,uint32_t sampleCount_,ArrayProxyNoTemporaries<const CoarseSampleLocationNV> const & sampleLocations_)
```

AST · строки 23974–23982

```
23977 Инициализирует — : shadingRate( shadingRate_ ) , sampleCount( sampleCount_ ) , sampleLocationCount( static_cast<uint32_t>( sampleLocations_.size() ) ) , pSampleLocations( sampleLocations_.data() )
23981 Пустое тело функции.
```

<a id="sym-1957825"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23985 · prototype

```
CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator =(CoarseSampleOrderCustomNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957826"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23988 · function

```
CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator =(VkCoarseSampleOrderCustomNV const & rhs)
```

Границы Ctags · строки 23988–23992

```
23990 Записывает в *this значение *reinterpret_cast<CoarseSampleOrderCustomNV const *>( &rhs )
23991 Возвращает *this
```

<a id="sym-1957827"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setShadingRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 23995 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setShadingRate(ShadingRatePaletteEntryNV shadingRate_)
```

Границы Ctags · строки 23995–23999

```
23997 Записывает в shadingRate значение shadingRate_
23998 Возвращает *this
```

<a id="sym-1957828"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setShadingRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24001 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV && VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setShadingRate(ShadingRatePaletteEntryNV shadingRate_)
```

Границы Ctags · строки 24001–24005

```
24003 Записывает в shadingRate значение shadingRate_
24004 Возвращает std::move( *this )
```

<a id="sym-1957829"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24007 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleCount(uint32_t sampleCount_)
```

Границы Ctags · строки 24007–24011

```
24009 Записывает в sampleCount значение sampleCount_
24010 Возвращает *this
```

<a id="sym-1957830"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24013 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV && VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleCount(uint32_t sampleCount_)
```

Границы Ctags · строки 24013–24017

```
24015 Записывает в sampleCount значение sampleCount_
24016 Возвращает std::move( *this )
```

<a id="sym-1957831"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleLocationCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24019 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleLocationCount(uint32_t sampleLocationCount_)
```

Границы Ctags · строки 24019–24023

```
24021 Записывает в sampleLocationCount значение sampleLocationCount_
24022 Возвращает *this
```

<a id="sym-1957832"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleLocationCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24025 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV && VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleLocationCount(uint32_t sampleLocationCount_)
```

Границы Ctags · строки 24025–24029

```
24027 Записывает в sampleLocationCount значение sampleLocationCount_
24028 Возвращает std::move( *this )
```

<a id="sym-1957833"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setPSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24031 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setPSampleLocations(const CoarseSampleLocationNV * pSampleLocations_)
```

Границы Ctags · строки 24031–24035

```
24033 Записывает в pSampleLocations значение pSampleLocations_
24034 Возвращает *this
```

<a id="sym-1957834"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setPSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24037 · function

```
VULKAN_HPP_CONSTEXPR_14 CoarseSampleOrderCustomNV && VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setPSampleLocations(const CoarseSampleLocationNV * pSampleLocations_)
```

Границы Ctags · строки 24037–24041

```
24039 Записывает в pSampleLocations значение pSampleLocations_
24040 Возвращает std::move( *this )
```

<a id="sym-1957835"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24044 · function

```
CoarseSampleOrderCustomNV & VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::setSampleLocations(ArrayProxyNoTemporaries<const CoarseSampleLocationNV> const & sampleLocations_)
```

Границы Ctags · строки 24044–24049

```
24046 Записывает в sampleLocationCount значение static_cast<uint32_t>( sampleLocations_.size() )
24047 Записывает в pSampleLocations значение sampleLocations_.data()
24048 Возвращает *this
```

<a id="sym-1957836"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24053 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV const&() const
```

Границы Ctags · строки 24053–24056

```
24055 Возвращает *reinterpret_cast<const VkCoarseSampleOrderCustomNV *>( this )
```

<a id="sym-1957837"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24058 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV&()
```

Границы Ctags · строки 24058–24061

```
24060 Возвращает *reinterpret_cast<VkCoarseSampleOrderCustomNV *>( this )
```

<a id="sym-1957838"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24063 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV const*() const
```

Границы Ctags · строки 24063–24066

```
24065 Возвращает reinterpret_cast<const VkCoarseSampleOrderCustomNV *>( this )
```

<a id="sym-1957839"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24068 · function

```
VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator VkCoarseSampleOrderCustomNV*()
```

Границы Ctags · строки 24068–24071

```
24070 Возвращает reinterpret_cast<VkCoarseSampleOrderCustomNV *>( this )
```

<a id="sym-1957840"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24075 · function

```
std::tuple<ShadingRatePaletteEntryNV const &,uint32_t const &,uint32_t const &,const CoarseSampleLocationNV * const &> VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::reflect() const
```

Возвращает результат std::tie с аргументами  shadingRate, sampleCount, sampleLocationCount, pSampleLocations . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24075–24078

```
24077 Возвращает std::tie( shadingRate, sampleCount, sampleLocationCount, pSampleLocations )
```

<a id="sym-1957841"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24082 · prototype

```
auto VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator <=>(CoarseSampleOrderCustomNV const &) const
```

Явное объявление · строки 24082–24082

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957842"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24084 · function

```
bool VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator ==(CoarseSampleOrderCustomNV const & rhs) const
```

AST · строки 24084–24092

```
24086 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
24087   Возвращает this->reflect() == rhs.reflect()
24088   Ветка препроцессора — # else
24089     Возвращает ( shadingRate == rhs.shadingRate ) && ( sampleCount == rhs.sampleCount ) && ( sampleLocationCount == rhs.sampleLocationCount ) && ( pSampleLocations == rhs.pSampleLocations )
```

<a id="sym-1957843"></a>

## VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24094 · function

```
bool VULKAN_HPP_NAMESPACE::CoarseSampleOrderCustomNV::operator !=(CoarseSampleOrderCustomNV const & rhs) const
```

AST · строки 24094–24097

```
24096 Возвращает !operator==( rhs )
```

<a id="sym-1957844"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::ColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24121 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::ColorBlendAdvancedEXT(BlendOp advancedBlendOp_=BlendOp::eAdd,Bool32 srcPremultiplied_={},Bool32 dstPremultiplied_={},BlendOverlapEXT blendOverlap_=BlendOverlapEXT::eUncorrelated,Bool32 clampResults_={} )
```

Границы Ctags · строки 24121–24132

```
24131 Пустое тело функции.
```

<a id="sym-1957845"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::ColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24134 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::ColorBlendAdvancedEXT(ColorBlendAdvancedEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957846"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::ColorBlendAdvancedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24136 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::ColorBlendAdvancedEXT(VkColorBlendAdvancedEXT const & rhs)
```

AST · строки 24136–24139

```
24137 Инициализирует — : ColorBlendAdvancedEXT( *reinterpret_cast<ColorBlendAdvancedEXT const *>( &rhs ) )
24138 Пустое тело функции.
```

<a id="sym-1957847"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24141 · prototype

```
ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator =(ColorBlendAdvancedEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957848"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24144 · function

```
ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator =(VkColorBlendAdvancedEXT const & rhs)
```

Границы Ctags · строки 24144–24148

```
24146 Записывает в *this значение *reinterpret_cast<ColorBlendAdvancedEXT const *>( &rhs )
24147 Возвращает *this
```

<a id="sym-1957849"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setAdvancedBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24151 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setAdvancedBlendOp(BlendOp advancedBlendOp_)
```

Границы Ctags · строки 24151–24155

```
24153 Записывает в advancedBlendOp значение advancedBlendOp_
24154 Возвращает *this
```

<a id="sym-1957850"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setAdvancedBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24157 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT && VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setAdvancedBlendOp(BlendOp advancedBlendOp_)
```

Границы Ctags · строки 24157–24161

```
24159 Записывает в advancedBlendOp значение advancedBlendOp_
24160 Возвращает std::move( *this )
```

<a id="sym-1957851"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setSrcPremultiplied

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24163 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setSrcPremultiplied(Bool32 srcPremultiplied_)
```

Границы Ctags · строки 24163–24167

```
24165 Записывает в srcPremultiplied значение srcPremultiplied_
24166 Возвращает *this
```

<a id="sym-1957852"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setSrcPremultiplied

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24169 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT && VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setSrcPremultiplied(Bool32 srcPremultiplied_)
```

Границы Ctags · строки 24169–24173

```
24171 Записывает в srcPremultiplied значение srcPremultiplied_
24172 Возвращает std::move( *this )
```

<a id="sym-1957853"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setDstPremultiplied

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24175 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setDstPremultiplied(Bool32 dstPremultiplied_)
```

Границы Ctags · строки 24175–24179

```
24177 Записывает в dstPremultiplied значение dstPremultiplied_
24178 Возвращает *this
```

<a id="sym-1957854"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setDstPremultiplied

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24181 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT && VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setDstPremultiplied(Bool32 dstPremultiplied_)
```

Границы Ctags · строки 24181–24185

```
24183 Записывает в dstPremultiplied значение dstPremultiplied_
24184 Возвращает std::move( *this )
```

<a id="sym-1957855"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setBlendOverlap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24187 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setBlendOverlap(BlendOverlapEXT blendOverlap_)
```

Границы Ctags · строки 24187–24191

```
24189 Записывает в blendOverlap значение blendOverlap_
24190 Возвращает *this
```

<a id="sym-1957856"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setBlendOverlap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24193 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT && VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setBlendOverlap(BlendOverlapEXT blendOverlap_)
```

Границы Ctags · строки 24193–24197

```
24195 Записывает в blendOverlap значение blendOverlap_
24196 Возвращает std::move( *this )
```

<a id="sym-1957857"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setClampResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24199 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT & VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setClampResults(Bool32 clampResults_)
```

Границы Ctags · строки 24199–24203

```
24201 Записывает в clampResults значение clampResults_
24202 Возвращает *this
```

<a id="sym-1957858"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setClampResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24205 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendAdvancedEXT && VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::setClampResults(Bool32 clampResults_)
```

Границы Ctags · строки 24205–24209

```
24207 Записывает в clampResults значение clampResults_
24208 Возвращает std::move( *this )
```

<a id="sym-1957859"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24212 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT const&() const
```

Границы Ctags · строки 24212–24215

```
24214 Возвращает *reinterpret_cast<const VkColorBlendAdvancedEXT *>( this )
```

<a id="sym-1957860"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24217 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT&()
```

Границы Ctags · строки 24217–24220

```
24219 Возвращает *reinterpret_cast<VkColorBlendAdvancedEXT *>( this )
```

<a id="sym-1957861"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24222 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT const*() const
```

Границы Ctags · строки 24222–24225

```
24224 Возвращает reinterpret_cast<const VkColorBlendAdvancedEXT *>( this )
```

<a id="sym-1957862"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24227 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator VkColorBlendAdvancedEXT*()
```

Границы Ctags · строки 24227–24230

```
24229 Возвращает reinterpret_cast<VkColorBlendAdvancedEXT *>( this )
```

<a id="sym-1957863"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24233 · function

```
std::tuple<BlendOp const &,Bool32 const &,Bool32 const &,BlendOverlapEXT const &,Bool32 const &> VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::reflect() const
```

Возвращает результат std::tie с аргументами  advancedBlendOp, srcPremultiplied, dstPremultiplied, blendOverlap, clampResults . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24233–24236

```
24235 Возвращает std::tie( advancedBlendOp, srcPremultiplied, dstPremultiplied, blendOverlap, clampResults )
```

<a id="sym-1957864"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24240 · prototype

```
auto VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator <=>(ColorBlendAdvancedEXT const &) const
```

Явное объявление · строки 24240–24240

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957865"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24242 · function

```
bool VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator ==(ColorBlendAdvancedEXT const & rhs) const
```

AST · строки 24242–24250

```
24244 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
24245   Возвращает this->reflect() == rhs.reflect()
24246   Ветка препроцессора — # else
24247     Возвращает ( advancedBlendOp == rhs.advancedBlendOp ) && ( srcPremultiplied == rhs.srcPremultiplied ) && ( dstPremultiplied == rhs.dstPremultiplied ) && ( blendOverlap == rhs.blendOverlap ) && ( clampResults == rhs.clampResults )
```

<a id="sym-1957866"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24252 · function

```
bool VULKAN_HPP_NAMESPACE::ColorBlendAdvancedEXT::operator !=(ColorBlendAdvancedEXT const & rhs) const
```

AST · строки 24252–24255

```
24254 Возвращает !operator==( rhs )
```

<a id="sym-1957867"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::ColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24280 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::ColorBlendEquationEXT(BlendFactor srcColorBlendFactor_=BlendFactor::eZero,BlendFactor dstColorBlendFactor_=BlendFactor::eZero,BlendOp colorBlendOp_=BlendOp::eAdd,BlendFactor srcAlphaBlendFactor_=BlendFactor::eZero,BlendFactor dstAlphaBlendFactor_=BlendFactor::eZero,BlendOp alphaBlendOp_=BlendOp::eAdd)
```

Границы Ctags · строки 24280–24293

```
24292 Пустое тело функции.
```

<a id="sym-1957868"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::ColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24295 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::ColorBlendEquationEXT(ColorBlendEquationEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957869"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::ColorBlendEquationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24297 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::ColorBlendEquationEXT(VkColorBlendEquationEXT const & rhs)
```

AST · строки 24297–24300

```
24298 Инициализирует — : ColorBlendEquationEXT( *reinterpret_cast<ColorBlendEquationEXT const *>( &rhs ) )
24299 Пустое тело функции.
```

<a id="sym-1957870"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24302 · prototype

```
ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator =(ColorBlendEquationEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957871"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24305 · function

```
ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator =(VkColorBlendEquationEXT const & rhs)
```

Границы Ctags · строки 24305–24309

```
24307 Записывает в *this значение *reinterpret_cast<ColorBlendEquationEXT const *>( &rhs )
24308 Возвращает *this
```

<a id="sym-1957872"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24312 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcColorBlendFactor(BlendFactor srcColorBlendFactor_)
```

Границы Ctags · строки 24312–24316

```
24314 Записывает в srcColorBlendFactor значение srcColorBlendFactor_
24315 Возвращает *this
```

<a id="sym-1957873"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24318 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT && VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcColorBlendFactor(BlendFactor srcColorBlendFactor_)
```

Границы Ctags · строки 24318–24322

```
24320 Записывает в srcColorBlendFactor значение srcColorBlendFactor_
24321 Возвращает std::move( *this )
```

<a id="sym-1957874"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24324 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstColorBlendFactor(BlendFactor dstColorBlendFactor_)
```

Границы Ctags · строки 24324–24328

```
24326 Записывает в dstColorBlendFactor значение dstColorBlendFactor_
24327 Возвращает *this
```

<a id="sym-1957875"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24330 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT && VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstColorBlendFactor(BlendFactor dstColorBlendFactor_)
```

Границы Ctags · строки 24330–24334

```
24332 Записывает в dstColorBlendFactor значение dstColorBlendFactor_
24333 Возвращает std::move( *this )
```

<a id="sym-1957876"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setColorBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24336 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setColorBlendOp(BlendOp colorBlendOp_)
```

Границы Ctags · строки 24336–24340

```
24338 Записывает в colorBlendOp значение colorBlendOp_
24339 Возвращает *this
```

<a id="sym-1957877"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setColorBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24342 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT && VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setColorBlendOp(BlendOp colorBlendOp_)
```

Границы Ctags · строки 24342–24346

```
24344 Записывает в colorBlendOp значение colorBlendOp_
24345 Возвращает std::move( *this )
```

<a id="sym-1957878"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24348 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcAlphaBlendFactor(BlendFactor srcAlphaBlendFactor_)
```

Границы Ctags · строки 24348–24352

```
24350 Записывает в srcAlphaBlendFactor значение srcAlphaBlendFactor_
24351 Возвращает *this
```

<a id="sym-1957879"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24354 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT && VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setSrcAlphaBlendFactor(BlendFactor srcAlphaBlendFactor_)
```

Границы Ctags · строки 24354–24358

```
24356 Записывает в srcAlphaBlendFactor значение srcAlphaBlendFactor_
24357 Возвращает std::move( *this )
```

<a id="sym-1957880"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24360 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstAlphaBlendFactor(BlendFactor dstAlphaBlendFactor_)
```

Границы Ctags · строки 24360–24364

```
24362 Записывает в dstAlphaBlendFactor значение dstAlphaBlendFactor_
24363 Возвращает *this
```

<a id="sym-1957881"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24366 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT && VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setDstAlphaBlendFactor(BlendFactor dstAlphaBlendFactor_)
```

Границы Ctags · строки 24366–24370

```
24368 Записывает в dstAlphaBlendFactor значение dstAlphaBlendFactor_
24369 Возвращает std::move( *this )
```

<a id="sym-1957882"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setAlphaBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24372 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT & VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setAlphaBlendOp(BlendOp alphaBlendOp_)
```

Границы Ctags · строки 24372–24376

```
24374 Записывает в alphaBlendOp значение alphaBlendOp_
24375 Возвращает *this
```

<a id="sym-1957883"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setAlphaBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24378 · function

```
VULKAN_HPP_CONSTEXPR_14 ColorBlendEquationEXT && VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::setAlphaBlendOp(BlendOp alphaBlendOp_)
```

Границы Ctags · строки 24378–24382

```
24380 Записывает в alphaBlendOp значение alphaBlendOp_
24381 Возвращает std::move( *this )
```

<a id="sym-1957884"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24385 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT const&() const
```

Границы Ctags · строки 24385–24388

```
24387 Возвращает *reinterpret_cast<const VkColorBlendEquationEXT *>( this )
```

<a id="sym-1957885"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24390 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT&()
```

Границы Ctags · строки 24390–24393

```
24392 Возвращает *reinterpret_cast<VkColorBlendEquationEXT *>( this )
```

<a id="sym-1957886"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24395 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT const*() const
```

Границы Ctags · строки 24395–24398

```
24397 Возвращает reinterpret_cast<const VkColorBlendEquationEXT *>( this )
```

<a id="sym-1957887"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24400 · function

```
VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator VkColorBlendEquationEXT*()
```

Границы Ctags · строки 24400–24403

```
24402 Возвращает reinterpret_cast<VkColorBlendEquationEXT *>( this )
```

<a id="sym-1957888"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24407 · function

```
std::tuple<BlendFactor const &,BlendFactor const &,BlendOp const &,BlendFactor const &,BlendFactor const &,BlendOp const &> VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::reflect() const
```

Возвращает результат std::tie с аргументами  srcColorBlendFactor, dstColorBlendFactor, colorBlendOp, srcAlphaBlendFactor, dstAlphaBlendFactor, alphaBlendOp . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24407–24410

```
24409 Возвращает std::tie( srcColorBlendFactor, dstColorBlendFactor, colorBlendOp, srcAlphaBlendFactor, dstAlphaBlendFactor, alphaBlendOp )
```

<a id="sym-1957889"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24414 · prototype

```
auto VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator <=>(ColorBlendEquationEXT const &) const
```

Явное объявление · строки 24414–24414

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957890"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24416 · function

```
bool VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator ==(ColorBlendEquationEXT const & rhs) const
```

AST · строки 24416–24424

```
24418 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
24419   Возвращает this->reflect() == rhs.reflect()
24420   Ветка препроцессора — # else
24421     Возвращает ( srcColorBlendFactor == rhs.srcColorBlendFactor ) && ( dstColorBlendFactor == rhs.dstColorBlendFactor ) && ( colorBlendOp == rhs.colorBlendOp ) && ( srcAlphaBlendFactor == rhs.srcAlphaBlendFactor ) && ( dstAlphaBlendFactor == rhs.dstAlphaBlendFactor ) && ( alphaBlendOp == rhs.alphaBlendOp )
```

<a id="sym-1957891"></a>

## VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24426 · function

```
bool VULKAN_HPP_NAMESPACE::ColorBlendEquationEXT::operator !=(ColorBlendEquationEXT const & rhs) const
```

AST · строки 24426–24429

```
24428 Возвращает !operator==( rhs )
```

<a id="sym-1957892"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::CommandBufferAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24458 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::CommandBufferAllocateInfo(CommandPool commandPool_={},CommandBufferLevel level_=CommandBufferLevel::ePrimary,uint32_t commandBufferCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 24458–24467

```
24466 Пустое тело функции.
```

<a id="sym-1957893"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::CommandBufferAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24469 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::CommandBufferAllocateInfo(CommandBufferAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957894"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::CommandBufferAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24471 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::CommandBufferAllocateInfo(VkCommandBufferAllocateInfo const & rhs)
```

AST · строки 24471–24474

```
24472 Инициализирует — : CommandBufferAllocateInfo( *reinterpret_cast<CommandBufferAllocateInfo const *>( &rhs ) )
24473 Пустое тело функции.
```

<a id="sym-1957895"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24476 · prototype

```
CommandBufferAllocateInfo & VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator =(CommandBufferAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957896"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24479 · function

```
CommandBufferAllocateInfo & VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator =(VkCommandBufferAllocateInfo const & rhs)
```

Границы Ctags · строки 24479–24483

```
24481 Записывает в *this значение *reinterpret_cast<CommandBufferAllocateInfo const *>( &rhs )
24482 Возвращает *this
```

<a id="sym-1957897"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24486 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo & VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 24486–24490

```
24488 Записывает в pNext значение pNext_
24489 Возвращает *this
```

<a id="sym-1957898"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24492 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo && VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 24492–24496

```
24494 Записывает в pNext значение pNext_
24495 Возвращает std::move( *this )
```

<a id="sym-1957899"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24498 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo & VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandPool(CommandPool commandPool_)
```

Границы Ctags · строки 24498–24502

```
24500 Записывает в commandPool значение commandPool_
24501 Возвращает *this
```

<a id="sym-1957900"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24504 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo && VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandPool(CommandPool commandPool_)
```

Границы Ctags · строки 24504–24508

```
24506 Записывает в commandPool значение commandPool_
24507 Возвращает std::move( *this )
```

<a id="sym-1957901"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24510 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo & VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setLevel(CommandBufferLevel level_)
```

Границы Ctags · строки 24510–24514

```
24512 Записывает в level значение level_
24513 Возвращает *this
```

<a id="sym-1957902"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24516 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo && VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setLevel(CommandBufferLevel level_)
```

Границы Ctags · строки 24516–24520

```
24518 Записывает в level значение level_
24519 Возвращает std::move( *this )
```

<a id="sym-1957903"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24522 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo & VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandBufferCount(uint32_t commandBufferCount_)
```

Границы Ctags · строки 24522–24526

```
24524 Записывает в commandBufferCount значение commandBufferCount_
24525 Возвращает *this
```

<a id="sym-1957904"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24528 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferAllocateInfo && VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::setCommandBufferCount(uint32_t commandBufferCount_)
```

Границы Ctags · строки 24528–24532

```
24530 Записывает в commandBufferCount значение commandBufferCount_
24531 Возвращает std::move( *this )
```

<a id="sym-1957905"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24535 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo const&() const
```

Границы Ctags · строки 24535–24538

```
24537 Возвращает *reinterpret_cast<const VkCommandBufferAllocateInfo *>( this )
```

<a id="sym-1957906"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24540 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo&()
```

Границы Ctags · строки 24540–24543

```
24542 Возвращает *reinterpret_cast<VkCommandBufferAllocateInfo *>( this )
```

<a id="sym-1957907"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24545 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo const*() const
```

Границы Ctags · строки 24545–24548

```
24547 Возвращает reinterpret_cast<const VkCommandBufferAllocateInfo *>( this )
```

<a id="sym-1957908"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24550 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator VkCommandBufferAllocateInfo*()
```

Границы Ctags · строки 24550–24553

```
24552 Возвращает reinterpret_cast<VkCommandBufferAllocateInfo *>( this )
```

<a id="sym-1957909"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24557 · function

```
std::tuple<StructureType const &,const void * const &,CommandPool const &,CommandBufferLevel const &,uint32_t const &> VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, commandPool, level, commandBufferCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24557–24560

```
24559 Возвращает std::tie( sType, pNext, commandPool, level, commandBufferCount )
```

<a id="sym-1957910"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24564 · prototype

```
auto VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator <=>(CommandBufferAllocateInfo const &) const
```

Явное объявление · строки 24564–24564

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957911"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24566 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator ==(CommandBufferAllocateInfo const & rhs) const
```

AST · строки 24566–24574

```
24568 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
24569   Возвращает this->reflect() == rhs.reflect()
24570   Ветка препроцессора — # else
24571     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( commandPool == rhs.commandPool ) && ( level == rhs.level ) && ( commandBufferCount == rhs.commandBufferCount )
```

<a id="sym-1957912"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24576 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferAllocateInfo::operator !=(CommandBufferAllocateInfo const & rhs) const
```

AST · строки 24576–24579

```
24578 Возвращает !operator==( rhs )
```

<a id="sym-1957913"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::CommandBufferInheritanceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24613 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::CommandBufferInheritanceInfo(RenderPass renderPass_={},uint32_t subpass_={},Framebuffer framebuffer_={},Bool32 occlusionQueryEnable_={},QueryControlFlags queryFlags_={},QueryPipelineStatisticFlags pipelineStatistics_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 24613–24628

```
24627 Пустое тело функции.
```

<a id="sym-1957914"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::CommandBufferInheritanceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24630 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::CommandBufferInheritanceInfo(CommandBufferInheritanceInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957915"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::CommandBufferInheritanceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24632 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::CommandBufferInheritanceInfo(VkCommandBufferInheritanceInfo const & rhs)
```

AST · строки 24632–24635

```
24633 Инициализирует — : CommandBufferInheritanceInfo( *reinterpret_cast<CommandBufferInheritanceInfo const *>( &rhs ) )
24634 Пустое тело функции.
```

<a id="sym-1957916"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24637 · prototype

```
CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator =(CommandBufferInheritanceInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957917"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24640 · function

```
CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator =(VkCommandBufferInheritanceInfo const & rhs)
```

Границы Ctags · строки 24640–24644

```
24642 Записывает в *this значение *reinterpret_cast<CommandBufferInheritanceInfo const *>( &rhs )
24643 Возвращает *this
```

<a id="sym-1957918"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24647 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 24647–24651

```
24649 Записывает в pNext значение pNext_
24650 Возвращает *this
```

<a id="sym-1957919"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24653 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 24653–24657

```
24655 Записывает в pNext значение pNext_
24656 Возвращает std::move( *this )
```

<a id="sym-1957920"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24659 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 24659–24663

```
24661 Записывает в renderPass значение renderPass_
24662 Возвращает *this
```

<a id="sym-1957921"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24665 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 24665–24669

```
24667 Записывает в renderPass значение renderPass_
24668 Возвращает std::move( *this )
```

<a id="sym-1957922"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24671 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 24671–24675

```
24673 Записывает в subpass значение subpass_
24674 Возвращает *this
```

<a id="sym-1957923"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24677 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 24677–24681

```
24679 Записывает в subpass значение subpass_
24680 Возвращает std::move( *this )
```

<a id="sym-1957924"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24683 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setFramebuffer(Framebuffer framebuffer_)
```

Границы Ctags · строки 24683–24687

```
24685 Записывает в framebuffer значение framebuffer_
24686 Возвращает *this
```

<a id="sym-1957925"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24689 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setFramebuffer(Framebuffer framebuffer_)
```

Границы Ctags · строки 24689–24693

```
24691 Записывает в framebuffer значение framebuffer_
24692 Возвращает std::move( *this )
```

<a id="sym-1957926"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setOcclusionQueryEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24695 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setOcclusionQueryEnable(Bool32 occlusionQueryEnable_)
```

Границы Ctags · строки 24695–24699

```
24697 Записывает в occlusionQueryEnable значение occlusionQueryEnable_
24698 Возвращает *this
```

<a id="sym-1957927"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setOcclusionQueryEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24701 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setOcclusionQueryEnable(Bool32 occlusionQueryEnable_)
```

Границы Ctags · строки 24701–24705

```
24703 Записывает в occlusionQueryEnable значение occlusionQueryEnable_
24704 Возвращает std::move( *this )
```

<a id="sym-1957928"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setQueryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24707 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setQueryFlags(QueryControlFlags queryFlags_)
```

Границы Ctags · строки 24707–24711

```
24709 Записывает в queryFlags значение queryFlags_
24710 Возвращает *this
```

<a id="sym-1957929"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setQueryFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24713 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setQueryFlags(QueryControlFlags queryFlags_)
```

Границы Ctags · строки 24713–24717

```
24715 Записывает в queryFlags значение queryFlags_
24716 Возвращает std::move( *this )
```

<a id="sym-1957930"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPipelineStatistics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24719 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPipelineStatistics(QueryPipelineStatisticFlags pipelineStatistics_)
```

Границы Ctags · строки 24719–24723

```
24721 Записывает в pipelineStatistics значение pipelineStatistics_
24722 Возвращает *this
```

<a id="sym-1957931"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPipelineStatistics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24725 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceInfo && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::setPipelineStatistics(QueryPipelineStatisticFlags pipelineStatistics_)
```

Границы Ctags · строки 24725–24729

```
24727 Записывает в pipelineStatistics значение pipelineStatistics_
24728 Возвращает std::move( *this )
```

<a id="sym-1957932"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24732 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo const&() const
```

Границы Ctags · строки 24732–24735

```
24734 Возвращает *reinterpret_cast<const VkCommandBufferInheritanceInfo *>( this )
```

<a id="sym-1957933"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24737 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo&()
```

Границы Ctags · строки 24737–24740

```
24739 Возвращает *reinterpret_cast<VkCommandBufferInheritanceInfo *>( this )
```

<a id="sym-1957934"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24742 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo const*() const
```

Границы Ctags · строки 24742–24745

```
24744 Возвращает reinterpret_cast<const VkCommandBufferInheritanceInfo *>( this )
```

<a id="sym-1957935"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24747 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator VkCommandBufferInheritanceInfo*()
```

Границы Ctags · строки 24747–24750

```
24749 Возвращает reinterpret_cast<VkCommandBufferInheritanceInfo *>( this )
```

<a id="sym-1957936"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24761 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, renderPass, subpass, framebuffer, occlusionQueryEnable, queryFlags, pipelineStatistics . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24761–24764

```
24763 Возвращает std::tie( sType, pNext, renderPass, subpass, framebuffer, occlusionQueryEnable, queryFlags, pipelineStatistics )
```

<a id="sym-1957937"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24768 · prototype

```
auto VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator <=>(CommandBufferInheritanceInfo const &) const
```

Явное объявление · строки 24768–24768

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957938"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24770 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator ==(CommandBufferInheritanceInfo const & rhs) const
```

AST · строки 24770–24779

```
24772 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
24773   Возвращает this->reflect() == rhs.reflect()
24774   Ветка препроцессора — # else
24775     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( renderPass == rhs.renderPass ) && ( subpass == rhs.subpass ) && ( framebuffer == rhs.framebuffer ) && ( occlusionQueryEnable == rhs.occlusionQueryEnable ) && ( queryFlags == rhs.queryFlags ) && ( pipelineStatistics == rhs.pipelineStatistics )
```

<a id="sym-1957939"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24781 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferInheritanceInfo::operator !=(CommandBufferInheritanceInfo const & rhs) const
```

AST · строки 24781–24784

```
24783 Возвращает !operator==( rhs )
```

<a id="sym-1957940"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::CommandBufferBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24821 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::CommandBufferBeginInfo(CommandBufferUsageFlags flags_={},const CommandBufferInheritanceInfo * pInheritanceInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 24821–24828

```
24827 Пустое тело функции.
```

<a id="sym-1957941"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::CommandBufferBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24830 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::CommandBufferBeginInfo(CommandBufferBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957942"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::CommandBufferBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24832 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::CommandBufferBeginInfo(VkCommandBufferBeginInfo const & rhs)
```

AST · строки 24832–24835

```
24833 Инициализирует — : CommandBufferBeginInfo( *reinterpret_cast<CommandBufferBeginInfo const *>( &rhs ) )
24834 Пустое тело функции.
```

<a id="sym-1957943"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24837 · prototype

```
CommandBufferBeginInfo & VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator =(CommandBufferBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957944"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24840 · function

```
CommandBufferBeginInfo & VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator =(VkCommandBufferBeginInfo const & rhs)
```

Границы Ctags · строки 24840–24844

```
24842 Записывает в *this значение *reinterpret_cast<CommandBufferBeginInfo const *>( &rhs )
24843 Возвращает *this
```

<a id="sym-1957945"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24847 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferBeginInfo & VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 24847–24851

```
24849 Записывает в pNext значение pNext_
24850 Возвращает *this
```

<a id="sym-1957946"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24853 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferBeginInfo && VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 24853–24857

```
24855 Записывает в pNext значение pNext_
24856 Возвращает std::move( *this )
```

<a id="sym-1957947"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24859 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferBeginInfo & VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setFlags(CommandBufferUsageFlags flags_)
```

Границы Ctags · строки 24859–24863

```
24861 Записывает в flags значение flags_
24862 Возвращает *this
```

<a id="sym-1957948"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24865 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferBeginInfo && VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setFlags(CommandBufferUsageFlags flags_)
```

Границы Ctags · строки 24865–24869

```
24867 Записывает в flags значение flags_
24868 Возвращает std::move( *this )
```

<a id="sym-1957949"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPInheritanceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24871 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferBeginInfo & VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPInheritanceInfo(const CommandBufferInheritanceInfo * pInheritanceInfo_)
```

Границы Ctags · строки 24871–24875

```
24873 Записывает в pInheritanceInfo значение pInheritanceInfo_
24874 Возвращает *this
```

<a id="sym-1957950"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPInheritanceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24877 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferBeginInfo && VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::setPInheritanceInfo(const CommandBufferInheritanceInfo * pInheritanceInfo_)
```

Границы Ctags · строки 24877–24881

```
24879 Записывает в pInheritanceInfo значение pInheritanceInfo_
24880 Возвращает std::move( *this )
```

<a id="sym-1957951"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24884 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo const&() const
```

Границы Ctags · строки 24884–24887

```
24886 Возвращает *reinterpret_cast<const VkCommandBufferBeginInfo *>( this )
```

<a id="sym-1957952"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24889 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo&()
```

Границы Ctags · строки 24889–24892

```
24891 Возвращает *reinterpret_cast<VkCommandBufferBeginInfo *>( this )
```

<a id="sym-1957953"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24894 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo const*() const
```

Границы Ctags · строки 24894–24897

```
24896 Возвращает reinterpret_cast<const VkCommandBufferBeginInfo *>( this )
```

<a id="sym-1957954"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24899 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator VkCommandBufferBeginInfo*()
```

Границы Ctags · строки 24899–24902

```
24901 Возвращает reinterpret_cast<VkCommandBufferBeginInfo *>( this )
```

<a id="sym-1957955"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24906 · function

```
std::tuple<StructureType const &,const void * const &,CommandBufferUsageFlags const &,const CommandBufferInheritanceInfo * const &> VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pInheritanceInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24906–24909

```
24908 Возвращает std::tie( sType, pNext, flags, pInheritanceInfo )
```

<a id="sym-1957956"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24913 · prototype

```
auto VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator <=>(CommandBufferBeginInfo const &) const
```

Явное объявление · строки 24913–24913

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957957"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24915 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator ==(CommandBufferBeginInfo const & rhs) const
```

AST · строки 24915–24922

```
24917 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
24918   Возвращает this->reflect() == rhs.reflect()
24919   Ветка препроцессора — # else
24920     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pInheritanceInfo == rhs.pInheritanceInfo )
```

<a id="sym-1957958"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24924 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferBeginInfo::operator !=(CommandBufferBeginInfo const & rhs) const
```

AST · строки 24924–24927

```
24926 Возвращает !operator==( rhs )
```

<a id="sym-1957959"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::CommandBufferInheritanceConditionalRenderingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24961 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::CommandBufferInheritanceConditionalRenderingInfoEXT(Bool32 conditionalRenderingEnable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 24961–24966

```
24965 Пустое тело функции.
```

<a id="sym-1957960"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::CommandBufferInheritanceConditionalRenderingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24969 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::CommandBufferInheritanceConditionalRenderingInfoEXT(CommandBufferInheritanceConditionalRenderingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957961"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::CommandBufferInheritanceConditionalRenderingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24971 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::CommandBufferInheritanceConditionalRenderingInfoEXT(VkCommandBufferInheritanceConditionalRenderingInfoEXT const & rhs)
```

AST · строки 24971–24974

```
24972 Инициализирует — : CommandBufferInheritanceConditionalRenderingInfoEXT( *reinterpret_cast<CommandBufferInheritanceConditionalRenderingInfoEXT const *>( &rhs ) )
24973 Пустое тело функции.
```

<a id="sym-1957962"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24977 · prototype

```
CommandBufferInheritanceConditionalRenderingInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator =(CommandBufferInheritanceConditionalRenderingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957963"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24980 · function

```
CommandBufferInheritanceConditionalRenderingInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator =(VkCommandBufferInheritanceConditionalRenderingInfoEXT const & rhs)
```

Границы Ctags · строки 24980–24984

```
24982 Записывает в *this значение *reinterpret_cast<CommandBufferInheritanceConditionalRenderingInfoEXT const *>( &rhs )
24983 Возвращает *this
```

<a id="sym-1957964"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24987 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceConditionalRenderingInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 24987–24991

```
24989 Записывает в pNext значение pNext_
24990 Возвращает *this
```

<a id="sym-1957965"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24993 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceConditionalRenderingInfoEXT && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 24993–24997

```
24995 Записывает в pNext значение pNext_
24996 Возвращает std::move( *this )
```

<a id="sym-1957966"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setConditionalRenderingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 24999 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceConditionalRenderingInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setConditionalRenderingEnable(Bool32 conditionalRenderingEnable_)
```

Границы Ctags · строки 24999–25004

```
25002 Записывает в conditionalRenderingEnable значение conditionalRenderingEnable_
25003 Возвращает *this
```

<a id="sym-1957967"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setConditionalRenderingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25006 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceConditionalRenderingInfoEXT && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::setConditionalRenderingEnable(Bool32 conditionalRenderingEnable_)
```

Границы Ctags · строки 25006–25011

```
25009 Записывает в conditionalRenderingEnable значение conditionalRenderingEnable_
25010 Возвращает std::move( *this )
```

<a id="sym-1957968"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25014 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT const&() const
```

Границы Ctags · строки 25014–25017

```
25016 Возвращает *reinterpret_cast<const VkCommandBufferInheritanceConditionalRenderingInfoEXT *>( this )
```

<a id="sym-1957969"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25019 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT&()
```

Границы Ctags · строки 25019–25022

```
25021 Возвращает *reinterpret_cast<VkCommandBufferInheritanceConditionalRenderingInfoEXT *>( this )
```

<a id="sym-1957970"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25024 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT const*() const
```

Границы Ctags · строки 25024–25027

```
25026 Возвращает reinterpret_cast<const VkCommandBufferInheritanceConditionalRenderingInfoEXT *>( this )
```

<a id="sym-1957971"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25029 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator VkCommandBufferInheritanceConditionalRenderingInfoEXT*()
```

Границы Ctags · строки 25029–25032

```
25031 Возвращает reinterpret_cast<VkCommandBufferInheritanceConditionalRenderingInfoEXT *>( this )
```

<a id="sym-1957972"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25035 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, conditionalRenderingEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25035–25038

```
25037 Возвращает std::tie( sType, pNext, conditionalRenderingEnable )
```

<a id="sym-1957973"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25042 · prototype

```
auto VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator <=>(CommandBufferInheritanceConditionalRenderingInfoEXT const &) const
```

Явное объявление · строки 25042–25042

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957974"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25044 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator ==(CommandBufferInheritanceConditionalRenderingInfoEXT const & rhs) const
```

AST · строки 25044–25051

```
25046 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
25047   Возвращает this->reflect() == rhs.reflect()
25048   Ветка препроцессора — # else
25049     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( conditionalRenderingEnable == rhs.conditionalRenderingEnable )
```

<a id="sym-1957975"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25053 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferInheritanceConditionalRenderingInfoEXT::operator !=(CommandBufferInheritanceConditionalRenderingInfoEXT const & rhs) const
```

AST · строки 25053–25056

```
25055 Возвращает !operator==( rhs )
```

<a id="sym-1957976"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::CommandBufferInheritanceDescriptorHeapInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25089 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::CommandBufferInheritanceDescriptorHeapInfoEXT(const BindHeapInfoEXT * pSamplerHeapBindInfo_={},const BindHeapInfoEXT * pResourceHeapBindInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 25089–25096

```
25095 Пустое тело функции.
```

<a id="sym-1957977"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::CommandBufferInheritanceDescriptorHeapInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25099 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::CommandBufferInheritanceDescriptorHeapInfoEXT(CommandBufferInheritanceDescriptorHeapInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957978"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::CommandBufferInheritanceDescriptorHeapInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25101 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::CommandBufferInheritanceDescriptorHeapInfoEXT(VkCommandBufferInheritanceDescriptorHeapInfoEXT const & rhs)
```

AST · строки 25101–25104

```
25102 Инициализирует — : CommandBufferInheritanceDescriptorHeapInfoEXT( *reinterpret_cast<CommandBufferInheritanceDescriptorHeapInfoEXT const *>( &rhs ) )
25103 Пустое тело функции.
```

<a id="sym-1957979"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25106 · prototype

```
CommandBufferInheritanceDescriptorHeapInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator =(CommandBufferInheritanceDescriptorHeapInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957980"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25109 · function

```
CommandBufferInheritanceDescriptorHeapInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator =(VkCommandBufferInheritanceDescriptorHeapInfoEXT const & rhs)
```

Границы Ctags · строки 25109–25113

```
25111 Записывает в *this значение *reinterpret_cast<CommandBufferInheritanceDescriptorHeapInfoEXT const *>( &rhs )
25112 Возвращает *this
```

<a id="sym-1957981"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25116 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceDescriptorHeapInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 25116–25120

```
25118 Записывает в pNext значение pNext_
25119 Возвращает *this
```

<a id="sym-1957982"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25122 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceDescriptorHeapInfoEXT && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 25122–25126

```
25124 Записывает в pNext значение pNext_
25125 Возвращает std::move( *this )
```

<a id="sym-1957983"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPSamplerHeapBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25128 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceDescriptorHeapInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPSamplerHeapBindInfo(const BindHeapInfoEXT * pSamplerHeapBindInfo_)
```

Границы Ctags · строки 25128–25133

```
25131 Записывает в pSamplerHeapBindInfo значение pSamplerHeapBindInfo_
25132 Возвращает *this
```

<a id="sym-1957984"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPSamplerHeapBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25135 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceDescriptorHeapInfoEXT && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPSamplerHeapBindInfo(const BindHeapInfoEXT * pSamplerHeapBindInfo_)
```

Границы Ctags · строки 25135–25140

```
25138 Записывает в pSamplerHeapBindInfo значение pSamplerHeapBindInfo_
25139 Возвращает std::move( *this )
```

<a id="sym-1957985"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPResourceHeapBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25142 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceDescriptorHeapInfoEXT & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPResourceHeapBindInfo(const BindHeapInfoEXT * pResourceHeapBindInfo_)
```

Границы Ctags · строки 25142–25147

```
25145 Записывает в pResourceHeapBindInfo значение pResourceHeapBindInfo_
25146 Возвращает *this
```

<a id="sym-1957986"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPResourceHeapBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25149 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceDescriptorHeapInfoEXT && VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::setPResourceHeapBindInfo(const BindHeapInfoEXT * pResourceHeapBindInfo_)
```

Границы Ctags · строки 25149–25154

```
25152 Записывает в pResourceHeapBindInfo значение pResourceHeapBindInfo_
25153 Возвращает std::move( *this )
```

<a id="sym-1957987"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25157 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT const&() const
```

Границы Ctags · строки 25157–25160

```
25159 Возвращает *reinterpret_cast<const VkCommandBufferInheritanceDescriptorHeapInfoEXT *>( this )
```

<a id="sym-1957988"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25162 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT&()
```

Границы Ctags · строки 25162–25165

```
25164 Возвращает *reinterpret_cast<VkCommandBufferInheritanceDescriptorHeapInfoEXT *>( this )
```

<a id="sym-1957989"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25167 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT const*() const
```

Границы Ctags · строки 25167–25170

```
25169 Возвращает reinterpret_cast<const VkCommandBufferInheritanceDescriptorHeapInfoEXT *>( this )
```

<a id="sym-1957990"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25172 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator VkCommandBufferInheritanceDescriptorHeapInfoEXT*()
```

Границы Ctags · строки 25172–25175

```
25174 Возвращает reinterpret_cast<VkCommandBufferInheritanceDescriptorHeapInfoEXT *>( this )
```

<a id="sym-1957991"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25179 · function

```
std::tuple<StructureType const &,const void * const &,const BindHeapInfoEXT * const &,const BindHeapInfoEXT * const &> VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pSamplerHeapBindInfo, pResourceHeapBindInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25179–25182

```
25181 Возвращает std::tie( sType, pNext, pSamplerHeapBindInfo, pResourceHeapBindInfo )
```

<a id="sym-1957992"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25186 · prototype

```
auto VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator <=>(CommandBufferInheritanceDescriptorHeapInfoEXT const &) const
```

Явное объявление · строки 25186–25186

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1957993"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25188 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator ==(CommandBufferInheritanceDescriptorHeapInfoEXT const & rhs) const
```

AST · строки 25188–25196

```
25190 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
25191   Возвращает this->reflect() == rhs.reflect()
25192   Ветка препроцессора — # else
25193     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pSamplerHeapBindInfo == rhs.pSamplerHeapBindInfo ) && ( pResourceHeapBindInfo == rhs.pResourceHeapBindInfo )
```

<a id="sym-1957994"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25198 · function

```
bool VULKAN_HPP_NAMESPACE::CommandBufferInheritanceDescriptorHeapInfoEXT::operator !=(CommandBufferInheritanceDescriptorHeapInfoEXT const & rhs) const
```

AST · строки 25198–25201

```
25200 Возвращает !operator==( rhs )
```

<a id="sym-1957995"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::CommandBufferInheritanceRenderPassTransformInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25235 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::CommandBufferInheritanceRenderPassTransformInfoQCOM(SurfaceTransformFlagBitsKHR transform_=SurfaceTransformFlagBitsKHR::eIdentity,Rect2D renderArea_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 25235–25242

```
25241 Пустое тело функции.
```

<a id="sym-1957996"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::CommandBufferInheritanceRenderPassTransformInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25245 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::CommandBufferInheritanceRenderPassTransformInfoQCOM(CommandBufferInheritanceRenderPassTransformInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957997"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::CommandBufferInheritanceRenderPassTransformInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25247 · function

```
VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::CommandBufferInheritanceRenderPassTransformInfoQCOM(VkCommandBufferInheritanceRenderPassTransformInfoQCOM const & rhs)
```

AST · строки 25247–25250

```
25248 Инициализирует — : CommandBufferInheritanceRenderPassTransformInfoQCOM( *reinterpret_cast<CommandBufferInheritanceRenderPassTransformInfoQCOM const *>( &rhs ) )
25249 Пустое тело функции.
```

<a id="sym-1957998"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25253 · prototype

```
CommandBufferInheritanceRenderPassTransformInfoQCOM & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::operator =(CommandBufferInheritanceRenderPassTransformInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1957999"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25256 · function

```
CommandBufferInheritanceRenderPassTransformInfoQCOM & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::operator =(VkCommandBufferInheritanceRenderPassTransformInfoQCOM const & rhs)
```

Границы Ctags · строки 25256–25260

```
25258 Записывает в *this значение *reinterpret_cast<CommandBufferInheritanceRenderPassTransformInfoQCOM const *>( &rhs )
25259 Возвращает *this
```

<a id="sym-1958000"></a>

## VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 25263 · function

```
VULKAN_HPP_CONSTEXPR_14 CommandBufferInheritanceRenderPassTransformInfoQCOM & VULKAN_HPP_NAMESPACE::CommandBufferInheritanceRenderPassTransformInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 25263–25267

```
25265 Записывает в pNext значение pNext_
25266 Возвращает *this
```

