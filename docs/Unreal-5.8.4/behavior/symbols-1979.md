# Записи 1978001–1979000

[По модулям](README.md) · [Предыдущий том](symbols-1978.md) · [Следующий том](symbols-1980.md)

<a id="sym-1978001"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPresentMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181809 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPresentMode(PresentModeKHR presentMode_)
```

Границы Ctags · строки 181809–181813

```
181811 Записывает в presentMode значение presentMode_
181812 Возвращает *this
```

<a id="sym-1978002"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPresentMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181815 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeKHR && VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPresentMode(PresentModeKHR presentMode_)
```

Границы Ctags · строки 181815–181819

```
181817 Записывает в presentMode значение presentMode_
181818 Возвращает std::move( *this )
```

<a id="sym-1978003"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181822 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR const&() const
```

Границы Ctags · строки 181822–181825

```
181824 Возвращает *reinterpret_cast<const VkSurfacePresentModeKHR *>( this )
```

<a id="sym-1978004"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181827 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR&()
```

Границы Ctags · строки 181827–181830

```
181829 Возвращает *reinterpret_cast<VkSurfacePresentModeKHR *>( this )
```

<a id="sym-1978005"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181832 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR const*() const
```

Границы Ctags · строки 181832–181835

```
181834 Возвращает reinterpret_cast<const VkSurfacePresentModeKHR *>( this )
```

<a id="sym-1978006"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181837 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator VkSurfacePresentModeKHR*()
```

Границы Ctags · строки 181837–181840

```
181839 Возвращает reinterpret_cast<VkSurfacePresentModeKHR *>( this )
```

<a id="sym-1978007"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181843 · function

```
std::tuple<StructureType const &,void * const &,PresentModeKHR const &> VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181843–181846

```
181845 Возвращает std::tie( sType, pNext, presentMode )
```

<a id="sym-1978008"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181850 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator <=>(SurfacePresentModeKHR const &) const
```

Явное объявление · строки 181850–181850

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978009"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181852 · function

```
bool VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator ==(SurfacePresentModeKHR const & rhs) const
```

AST · строки 181852–181859

```
181854 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181855   Возвращает this->reflect() == rhs.reflect()
181856   Ветка препроцессора — # else
181857     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentMode == rhs.presentMode )
```

<a id="sym-1978010"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181861 · function

```
bool VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator !=(SurfacePresentModeKHR const & rhs) const
```

AST · строки 181861–181864

```
181863 Возвращает !operator==( rhs )
```

<a id="sym-1978011"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::SurfacePresentScalingCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181899 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::SurfacePresentScalingCapabilitiesKHR(PresentScalingFlagsKHR supportedPresentScaling_={},PresentGravityFlagsKHR supportedPresentGravityX_={},PresentGravityFlagsKHR supportedPresentGravityY_={},Extent2D minScaledImageExtent_={},Extent2D maxScaledImageExtent_={},void * pNext_=nullptr)
```

Границы Ctags · строки 181899–181912

```
181911 Пустое тело функции.
```

<a id="sym-1978012"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::SurfacePresentScalingCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181914 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::SurfacePresentScalingCapabilitiesKHR(SurfacePresentScalingCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978013"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::SurfacePresentScalingCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181916 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::SurfacePresentScalingCapabilitiesKHR(VkSurfacePresentScalingCapabilitiesKHR const & rhs)
```

AST · строки 181916–181919

```
181917 Инициализирует — : SurfacePresentScalingCapabilitiesKHR( *reinterpret_cast<SurfacePresentScalingCapabilitiesKHR const *>( &rhs ) )
181918 Пустое тело функции.
```

<a id="sym-1978014"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181921 · prototype

```
SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator =(SurfacePresentScalingCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978015"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181924 · function

```
SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator =(VkSurfacePresentScalingCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 181924–181928

```
181926 Записывает в *this значение *reinterpret_cast<SurfacePresentScalingCapabilitiesKHR const *>( &rhs )
181927 Возвращает *this
```

<a id="sym-1978016"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181931 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 181931–181935

```
181933 Записывает в pNext значение pNext_
181934 Возвращает *this
```

<a id="sym-1978017"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181937 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR && VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 181937–181941

```
181939 Записывает в pNext значение pNext_
181940 Возвращает std::move( *this )
```

<a id="sym-1978018"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentScaling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181943 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentScaling(PresentScalingFlagsKHR supportedPresentScaling_)
```

Границы Ctags · строки 181943–181948

```
181946 Записывает в supportedPresentScaling значение supportedPresentScaling_
181947 Возвращает *this
```

<a id="sym-1978019"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentScaling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181950 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR && VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentScaling(PresentScalingFlagsKHR supportedPresentScaling_)
```

Границы Ctags · строки 181950–181955

```
181953 Записывает в supportedPresentScaling значение supportedPresentScaling_
181954 Возвращает std::move( *this )
```

<a id="sym-1978020"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181957 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityX(PresentGravityFlagsKHR supportedPresentGravityX_)
```

Границы Ctags · строки 181957–181962

```
181960 Записывает в supportedPresentGravityX значение supportedPresentGravityX_
181961 Возвращает *this
```

<a id="sym-1978021"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181964 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR && VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityX(PresentGravityFlagsKHR supportedPresentGravityX_)
```

Границы Ctags · строки 181964–181969

```
181967 Записывает в supportedPresentGravityX значение supportedPresentGravityX_
181968 Возвращает std::move( *this )
```

<a id="sym-1978022"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181971 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityY(PresentGravityFlagsKHR supportedPresentGravityY_)
```

Границы Ctags · строки 181971–181976

```
181974 Записывает в supportedPresentGravityY значение supportedPresentGravityY_
181975 Возвращает *this
```

<a id="sym-1978023"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181978 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR && VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setSupportedPresentGravityY(PresentGravityFlagsKHR supportedPresentGravityY_)
```

Границы Ctags · строки 181978–181983

```
181981 Записывает в supportedPresentGravityY значение supportedPresentGravityY_
181982 Возвращает std::move( *this )
```

<a id="sym-1978024"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMinScaledImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181985 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMinScaledImageExtent(Extent2D const & minScaledImageExtent_)
```

Границы Ctags · строки 181985–181989

```
181987 Записывает в minScaledImageExtent значение minScaledImageExtent_
181988 Возвращает *this
```

<a id="sym-1978025"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMinScaledImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181991 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR && VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMinScaledImageExtent(Extent2D const & minScaledImageExtent_)
```

Границы Ctags · строки 181991–181995

```
181993 Записывает в minScaledImageExtent значение minScaledImageExtent_
181994 Возвращает std::move( *this )
```

<a id="sym-1978026"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMaxScaledImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181997 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMaxScaledImageExtent(Extent2D const & maxScaledImageExtent_)
```

Границы Ctags · строки 181997–182001

```
181999 Записывает в maxScaledImageExtent значение maxScaledImageExtent_
182000 Возвращает *this
```

<a id="sym-1978027"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMaxScaledImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182003 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentScalingCapabilitiesKHR && VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::setMaxScaledImageExtent(Extent2D const & maxScaledImageExtent_)
```

Границы Ctags · строки 182003–182007

```
182005 Записывает в maxScaledImageExtent значение maxScaledImageExtent_
182006 Возвращает std::move( *this )
```

<a id="sym-1978028"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182010 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR const&() const
```

Границы Ctags · строки 182010–182013

```
182012 Возвращает *reinterpret_cast<const VkSurfacePresentScalingCapabilitiesKHR *>( this )
```

<a id="sym-1978029"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182015 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR&()
```

Границы Ctags · строки 182015–182018

```
182017 Возвращает *reinterpret_cast<VkSurfacePresentScalingCapabilitiesKHR *>( this )
```

<a id="sym-1978030"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182020 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR const*() const
```

Границы Ctags · строки 182020–182023

```
182022 Возвращает reinterpret_cast<const VkSurfacePresentScalingCapabilitiesKHR *>( this )
```

<a id="sym-1978031"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182025 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator VkSurfacePresentScalingCapabilitiesKHR*()
```

Границы Ctags · строки 182025–182028

```
182027 Возвращает reinterpret_cast<VkSurfacePresentScalingCapabilitiesKHR *>( this )
```

<a id="sym-1978032"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182038 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, supportedPresentScaling, supportedPresentGravityX, supportedPresentGravityY, minScaledImageExtent, maxScaledImageExtent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182038–182041

```
182040 Возвращает std::tie( sType, pNext, supportedPresentScaling, supportedPresentGravityX, supportedPresentGravityY, minScaledImageExtent, maxScaledImageExtent )
```

<a id="sym-1978033"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182045 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator <=>(SurfacePresentScalingCapabilitiesKHR const &) const
```

Явное объявление · строки 182045–182045

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978034"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182047 · function

```
bool VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator ==(SurfacePresentScalingCapabilitiesKHR const & rhs) const
```

AST · строки 182047–182056

```
182049 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
182050   Возвращает this->reflect() == rhs.reflect()
182051   Ветка препроцессора — # else
182052     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( supportedPresentScaling == rhs.supportedPresentScaling ) && ( supportedPresentGravityX == rhs.supportedPresentGravityX ) && ( supportedPresentGravityY == rhs.supportedPresentGravityY ) && ( minScaledImageExtent == rhs.minScaledImageExtent ) && ( maxScaledImageExtent == rhs.maxScaledImageExtent )
```

<a id="sym-1978035"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182058 · function

```
bool VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR::operator !=(SurfacePresentScalingCapabilitiesKHR const & rhs) const
```

AST · строки 182058–182061

```
182060 Возвращает !operator==( rhs )
```

<a id="sym-1978036"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::SurfaceProtectedCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182100 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::SurfaceProtectedCapabilitiesKHR(Bool32 supportsProtected_={},void * pNext_=nullptr)
```

Границы Ctags · строки 182100–182104

```
182103 Пустое тело функции.
```

<a id="sym-1978037"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::SurfaceProtectedCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182106 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::SurfaceProtectedCapabilitiesKHR(SurfaceProtectedCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978038"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::SurfaceProtectedCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182108 · function

```
VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::SurfaceProtectedCapabilitiesKHR(VkSurfaceProtectedCapabilitiesKHR const & rhs)
```

AST · строки 182108–182111

```
182109 Инициализирует — : SurfaceProtectedCapabilitiesKHR( *reinterpret_cast<SurfaceProtectedCapabilitiesKHR const *>( &rhs ) )
182110 Пустое тело функции.
```

<a id="sym-1978039"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182113 · prototype

```
SurfaceProtectedCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator =(SurfaceProtectedCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978040"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182116 · function

```
SurfaceProtectedCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator =(VkSurfaceProtectedCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 182116–182120

```
182118 Записывает в *this значение *reinterpret_cast<SurfaceProtectedCapabilitiesKHR const *>( &rhs )
182119 Возвращает *this
```

<a id="sym-1978041"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182122 · function

```
VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR const&() const
```

Границы Ctags · строки 182122–182125

```
182124 Возвращает *reinterpret_cast<const VkSurfaceProtectedCapabilitiesKHR *>( this )
```

<a id="sym-1978042"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182127 · function

```
VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR&()
```

Границы Ctags · строки 182127–182130

```
182129 Возвращает *reinterpret_cast<VkSurfaceProtectedCapabilitiesKHR *>( this )
```

<a id="sym-1978043"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182132 · function

```
VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR const*() const
```

Границы Ctags · строки 182132–182135

```
182134 Возвращает reinterpret_cast<const VkSurfaceProtectedCapabilitiesKHR *>( this )
```

<a id="sym-1978044"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182137 · function

```
VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator VkSurfaceProtectedCapabilitiesKHR*()
```

Границы Ctags · строки 182137–182140

```
182139 Возвращает reinterpret_cast<VkSurfaceProtectedCapabilitiesKHR *>( this )
```

<a id="sym-1978045"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182143 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, supportsProtected . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182143–182146

```
182145 Возвращает std::tie( sType, pNext, supportsProtected )
```

<a id="sym-1978046"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182150 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator <=>(SurfaceProtectedCapabilitiesKHR const &) const
```

Явное объявление · строки 182150–182150

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978047"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182152 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator ==(SurfaceProtectedCapabilitiesKHR const & rhs) const
```

AST · строки 182152–182159

```
182154 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
182155   Возвращает this->reflect() == rhs.reflect()
182156   Ветка препроцессора — # else
182157     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( supportsProtected == rhs.supportsProtected )
```

<a id="sym-1978048"></a>

## VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182161 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR::operator !=(SurfaceProtectedCapabilitiesKHR const & rhs) const
```

AST · строки 182161–182164

```
182163 Возвращает !operator==( rhs )
```

<a id="sym-1978049"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::SwapchainCalibratedTimestampInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182197 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::SwapchainCalibratedTimestampInfoEXT(SwapchainKHR swapchain_={},PresentStageFlagsEXT presentStage_={},uint64_t timeDomainId_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 182197–182206

```
182205 Пустое тело функции.
```

<a id="sym-1978050"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::SwapchainCalibratedTimestampInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182208 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::SwapchainCalibratedTimestampInfoEXT(SwapchainCalibratedTimestampInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978051"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::SwapchainCalibratedTimestampInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182210 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::SwapchainCalibratedTimestampInfoEXT(VkSwapchainCalibratedTimestampInfoEXT const & rhs)
```

AST · строки 182210–182213

```
182211 Инициализирует — : SwapchainCalibratedTimestampInfoEXT( *reinterpret_cast<SwapchainCalibratedTimestampInfoEXT const *>( &rhs ) )
182212 Пустое тело функции.
```

<a id="sym-1978052"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182215 · prototype

```
SwapchainCalibratedTimestampInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator =(SwapchainCalibratedTimestampInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978053"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182218 · function

```
SwapchainCalibratedTimestampInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator =(VkSwapchainCalibratedTimestampInfoEXT const & rhs)
```

Границы Ctags · строки 182218–182222

```
182220 Записывает в *this значение *reinterpret_cast<SwapchainCalibratedTimestampInfoEXT const *>( &rhs )
182221 Возвращает *this
```

<a id="sym-1978054"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182225 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 182225–182229

```
182227 Записывает в pNext значение pNext_
182228 Возвращает *this
```

<a id="sym-1978055"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182231 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT && VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 182231–182235

```
182233 Записывает в pNext значение pNext_
182234 Возвращает std::move( *this )
```

<a id="sym-1978056"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182237 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 182237–182241

```
182239 Записывает в swapchain значение swapchain_
182240 Возвращает *this
```

<a id="sym-1978057"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182243 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT && VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 182243–182247

```
182245 Записывает в swapchain значение swapchain_
182246 Возвращает std::move( *this )
```

<a id="sym-1978058"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPresentStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182249 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPresentStage(PresentStageFlagsEXT presentStage_)
```

Границы Ctags · строки 182249–182253

```
182251 Записывает в presentStage значение presentStage_
182252 Возвращает *this
```

<a id="sym-1978059"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPresentStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182255 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT && VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setPresentStage(PresentStageFlagsEXT presentStage_)
```

Границы Ctags · строки 182255–182259

```
182257 Записывает в presentStage значение presentStage_
182258 Возвращает std::move( *this )
```

<a id="sym-1978060"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setTimeDomainId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182261 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setTimeDomainId(uint64_t timeDomainId_)
```

Границы Ctags · строки 182261–182265

```
182263 Записывает в timeDomainId значение timeDomainId_
182264 Возвращает *this
```

<a id="sym-1978061"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setTimeDomainId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182267 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCalibratedTimestampInfoEXT && VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::setTimeDomainId(uint64_t timeDomainId_)
```

Границы Ctags · строки 182267–182271

```
182269 Записывает в timeDomainId значение timeDomainId_
182270 Возвращает std::move( *this )
```

<a id="sym-1978062"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182274 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT const&() const
```

Границы Ctags · строки 182274–182277

```
182276 Возвращает *reinterpret_cast<const VkSwapchainCalibratedTimestampInfoEXT *>( this )
```

<a id="sym-1978063"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182279 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT&()
```

Границы Ctags · строки 182279–182282

```
182281 Возвращает *reinterpret_cast<VkSwapchainCalibratedTimestampInfoEXT *>( this )
```

<a id="sym-1978064"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182284 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT const*() const
```

Границы Ctags · строки 182284–182287

```
182286 Возвращает reinterpret_cast<const VkSwapchainCalibratedTimestampInfoEXT *>( this )
```

<a id="sym-1978065"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182289 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator VkSwapchainCalibratedTimestampInfoEXT*()
```

Границы Ctags · строки 182289–182292

```
182291 Возвращает reinterpret_cast<VkSwapchainCalibratedTimestampInfoEXT *>( this )
```

<a id="sym-1978066"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182296 · function

```
std::tuple<StructureType const &,const void * const &,SwapchainKHR const &,PresentStageFlagsEXT const &,uint64_t const &> VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchain, presentStage, timeDomainId . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182296–182299

```
182298 Возвращает std::tie( sType, pNext, swapchain, presentStage, timeDomainId )
```

<a id="sym-1978067"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182303 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator <=>(SwapchainCalibratedTimestampInfoEXT const &) const
```

Явное объявление · строки 182303–182303

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978068"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182305 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator ==(SwapchainCalibratedTimestampInfoEXT const & rhs) const
```

AST · строки 182305–182313

```
182307 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
182308   Возвращает this->reflect() == rhs.reflect()
182309   Ветка препроцессора — # else
182310     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchain == rhs.swapchain ) && ( presentStage == rhs.presentStage ) && ( timeDomainId == rhs.timeDomainId )
```

<a id="sym-1978069"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182315 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT::operator !=(SwapchainCalibratedTimestampInfoEXT const & rhs) const
```

AST · строки 182315–182318

```
182317 Возвращает !operator==( rhs )
```

<a id="sym-1978070"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::SwapchainCounterCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182353 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::SwapchainCounterCreateInfoEXT(SurfaceCounterFlagsEXT surfaceCounters_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 182353–182357

```
182356 Пустое тело функции.
```

<a id="sym-1978071"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::SwapchainCounterCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182359 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::SwapchainCounterCreateInfoEXT(SwapchainCounterCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978072"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::SwapchainCounterCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182361 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::SwapchainCounterCreateInfoEXT(VkSwapchainCounterCreateInfoEXT const & rhs)
```

AST · строки 182361–182364

```
182362 Инициализирует — : SwapchainCounterCreateInfoEXT( *reinterpret_cast<SwapchainCounterCreateInfoEXT const *>( &rhs ) )
182363 Пустое тело функции.
```

<a id="sym-1978073"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182366 · prototype

```
SwapchainCounterCreateInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator =(SwapchainCounterCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978074"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182369 · function

```
SwapchainCounterCreateInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator =(VkSwapchainCounterCreateInfoEXT const & rhs)
```

Границы Ctags · строки 182369–182373

```
182371 Записывает в *this значение *reinterpret_cast<SwapchainCounterCreateInfoEXT const *>( &rhs )
182372 Возвращает *this
```

<a id="sym-1978075"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182376 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCounterCreateInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 182376–182380

```
182378 Записывает в pNext значение pNext_
182379 Возвращает *this
```

<a id="sym-1978076"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182382 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCounterCreateInfoEXT && VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 182382–182386

```
182384 Записывает в pNext значение pNext_
182385 Возвращает std::move( *this )
```

<a id="sym-1978077"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setSurfaceCounters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182388 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCounterCreateInfoEXT & VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setSurfaceCounters(SurfaceCounterFlagsEXT surfaceCounters_)
```

Границы Ctags · строки 182388–182392

```
182390 Записывает в surfaceCounters значение surfaceCounters_
182391 Возвращает *this
```

<a id="sym-1978078"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setSurfaceCounters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182394 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCounterCreateInfoEXT && VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::setSurfaceCounters(SurfaceCounterFlagsEXT surfaceCounters_)
```

Границы Ctags · строки 182394–182398

```
182396 Записывает в surfaceCounters значение surfaceCounters_
182397 Возвращает std::move( *this )
```

<a id="sym-1978079"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182401 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT const&() const
```

Границы Ctags · строки 182401–182404

```
182403 Возвращает *reinterpret_cast<const VkSwapchainCounterCreateInfoEXT *>( this )
```

<a id="sym-1978080"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182406 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT&()
```

Границы Ctags · строки 182406–182409

```
182408 Возвращает *reinterpret_cast<VkSwapchainCounterCreateInfoEXT *>( this )
```

<a id="sym-1978081"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182411 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT const*() const
```

Границы Ctags · строки 182411–182414

```
182413 Возвращает reinterpret_cast<const VkSwapchainCounterCreateInfoEXT *>( this )
```

<a id="sym-1978082"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182416 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator VkSwapchainCounterCreateInfoEXT*()
```

Границы Ctags · строки 182416–182419

```
182418 Возвращает reinterpret_cast<VkSwapchainCounterCreateInfoEXT *>( this )
```

<a id="sym-1978083"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182422 · function

```
std::tuple<StructureType const &,const void * const &,SurfaceCounterFlagsEXT const &> VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, surfaceCounters . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182422–182425

```
182424 Возвращает std::tie( sType, pNext, surfaceCounters )
```

<a id="sym-1978084"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182429 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator <=>(SwapchainCounterCreateInfoEXT const &) const
```

Явное объявление · строки 182429–182429

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978085"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182431 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator ==(SwapchainCounterCreateInfoEXT const & rhs) const
```

AST · строки 182431–182438

```
182433 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
182434   Возвращает this->reflect() == rhs.reflect()
182435   Ветка препроцессора — # else
182436     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( surfaceCounters == rhs.surfaceCounters )
```

<a id="sym-1978086"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182440 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT::operator !=(SwapchainCounterCreateInfoEXT const & rhs) const
```

AST · строки 182440–182443

```
182442 Возвращает !operator==( rhs )
```

<a id="sym-1978087"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182475 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR(SwapchainCreateFlagsKHR flags_={},SurfaceKHR surface_={},uint32_t minImageCount_={},Format imageFormat_=Format::eUndefined,ColorSpaceKHR imageColorSpace_=ColorSpaceKHR::eSrgbNonlinear,Extent2D imageExtent_={},uint32_t imageArrayLayers_={},ImageUsageFlags imageUsage_={},SharingMode imageSharingMode_=SharingMode::eExclusive,uint32_t queueFamilyIndexCount_={},const uint32_t * pQueueFamilyIndices_={},SurfaceTransformFlagBitsKHR preTransform_=SurfaceTransformFlagBitsKHR::eIdentity,CompositeAlphaFlagBitsKHR compositeAlpha_=CompositeAlphaFlagBitsKHR::eOpaque,PresentModeKHR presentMode_=PresentModeKHR::eImmediate,Bool32 clipped_={},SwapchainKHR oldSwapchain_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 182475–182510

```
182509 Пустое тело функции.
```

<a id="sym-1978088"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182512 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR(SwapchainCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978089"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182514 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR(VkSwapchainCreateInfoKHR const & rhs)
```

AST · строки 182514–182517

```
182515 Инициализирует — : SwapchainCreateInfoKHR( *reinterpret_cast<SwapchainCreateInfoKHR const *>( &rhs ) )
182516 Пустое тело функции.
```

<a id="sym-1978090"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182520 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::SwapchainCreateInfoKHR(SwapchainCreateFlagsKHR flags_,SurfaceKHR surface_,uint32_t minImageCount_,Format imageFormat_,ColorSpaceKHR imageColorSpace_,Extent2D imageExtent_,uint32_t imageArrayLayers_,ImageUsageFlags imageUsage_,SharingMode imageSharingMode_,ArrayProxyNoTemporaries<const uint32_t> const & queueFamilyIndices_,SurfaceTransformFlagBitsKHR preTransform_=SurfaceTransformFlagBitsKHR::eIdentity,CompositeAlphaFlagBitsKHR compositeAlpha_=CompositeAlphaFlagBitsKHR::eOpaque,PresentModeKHR presentMode_=PresentModeKHR::eImmediate,Bool32 clipped_={},SwapchainKHR oldSwapchain_={},const void * pNext_=nullptr)
```

AST · строки 182520–182554

```
182536 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , surface( surface_ ) , minImageCount( minImageCount_ ) , imageFormat( imageFormat_ ) , imageColorSpace( imageColorSpace_ ) , imageExtent( imageExtent_ ) , imageArrayLayers( imageArrayLayers_ ) , imageUsage( imageUsage_ ) , imageSharingMode( imageSharingMode_ ) , queueFamilyIndexCount( static_cast<uint32_t>( queueFamilyIndices_.size() ) ) , pQueueFamilyIndices( queueFamilyIndices_.data() ) , preTransform( preTransform_ ) , compositeAlpha( compositeAlpha_ ) , presentMode( presentMode_ ) , clipped( clipped_ ) , oldSwapchain( oldSwapchain_ )
182553 Пустое тело функции.
```

<a id="sym-1978091"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182557 · prototype

```
SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator =(SwapchainCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978092"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182560 · function

```
SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator =(VkSwapchainCreateInfoKHR const & rhs)
```

Границы Ctags · строки 182560–182564

```
182562 Записывает в *this значение *reinterpret_cast<SwapchainCreateInfoKHR const *>( &rhs )
182563 Возвращает *this
```

<a id="sym-1978093"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182567 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 182567–182571

```
182569 Записывает в pNext значение pNext_
182570 Возвращает *this
```

<a id="sym-1978094"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182573 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 182573–182577

```
182575 Записывает в pNext значение pNext_
182576 Возвращает std::move( *this )
```

<a id="sym-1978095"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182579 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setFlags(SwapchainCreateFlagsKHR flags_)
```

Границы Ctags · строки 182579–182583

```
182581 Записывает в flags значение flags_
182582 Возвращает *this
```

<a id="sym-1978096"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182585 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setFlags(SwapchainCreateFlagsKHR flags_)
```

Границы Ctags · строки 182585–182589

```
182587 Записывает в flags значение flags_
182588 Возвращает std::move( *this )
```

<a id="sym-1978097"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182591 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setSurface(SurfaceKHR surface_)
```

Границы Ctags · строки 182591–182595

```
182593 Записывает в surface значение surface_
182594 Возвращает *this
```

<a id="sym-1978098"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182597 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setSurface(SurfaceKHR surface_)
```

Границы Ctags · строки 182597–182601

```
182599 Записывает в surface значение surface_
182600 Возвращает std::move( *this )
```

<a id="sym-1978099"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setMinImageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182603 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setMinImageCount(uint32_t minImageCount_)
```

Границы Ctags · строки 182603–182607

```
182605 Записывает в minImageCount значение minImageCount_
182606 Возвращает *this
```

<a id="sym-1978100"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setMinImageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182609 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setMinImageCount(uint32_t minImageCount_)
```

Границы Ctags · строки 182609–182613

```
182611 Записывает в minImageCount значение minImageCount_
182612 Возвращает std::move( *this )
```

<a id="sym-1978101"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182615 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageFormat(Format imageFormat_)
```

Границы Ctags · строки 182615–182619

```
182617 Записывает в imageFormat значение imageFormat_
182618 Возвращает *this
```

<a id="sym-1978102"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182621 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageFormat(Format imageFormat_)
```

Границы Ctags · строки 182621–182625

```
182623 Записывает в imageFormat значение imageFormat_
182624 Возвращает std::move( *this )
```

<a id="sym-1978103"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageColorSpace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182627 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageColorSpace(ColorSpaceKHR imageColorSpace_)
```

Границы Ctags · строки 182627–182631

```
182629 Записывает в imageColorSpace значение imageColorSpace_
182630 Возвращает *this
```

<a id="sym-1978104"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageColorSpace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182633 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageColorSpace(ColorSpaceKHR imageColorSpace_)
```

Границы Ctags · строки 182633–182637

```
182635 Записывает в imageColorSpace значение imageColorSpace_
182636 Возвращает std::move( *this )
```

<a id="sym-1978105"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182639 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageExtent(Extent2D const & imageExtent_)
```

Границы Ctags · строки 182639–182643

```
182641 Записывает в imageExtent значение imageExtent_
182642 Возвращает *this
```

<a id="sym-1978106"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182645 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageExtent(Extent2D const & imageExtent_)
```

Границы Ctags · строки 182645–182649

```
182647 Записывает в imageExtent значение imageExtent_
182648 Возвращает std::move( *this )
```

<a id="sym-1978107"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageArrayLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182651 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageArrayLayers(uint32_t imageArrayLayers_)
```

Границы Ctags · строки 182651–182655

```
182653 Записывает в imageArrayLayers значение imageArrayLayers_
182654 Возвращает *this
```

<a id="sym-1978108"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageArrayLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182657 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageArrayLayers(uint32_t imageArrayLayers_)
```

Границы Ctags · строки 182657–182661

```
182659 Записывает в imageArrayLayers значение imageArrayLayers_
182660 Возвращает std::move( *this )
```

<a id="sym-1978109"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182663 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageUsage(ImageUsageFlags imageUsage_)
```

Границы Ctags · строки 182663–182667

```
182665 Записывает в imageUsage значение imageUsage_
182666 Возвращает *this
```

<a id="sym-1978110"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182669 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageUsage(ImageUsageFlags imageUsage_)
```

Границы Ctags · строки 182669–182673

```
182671 Записывает в imageUsage значение imageUsage_
182672 Возвращает std::move( *this )
```

<a id="sym-1978111"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageSharingMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182675 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageSharingMode(SharingMode imageSharingMode_)
```

Границы Ctags · строки 182675–182679

```
182677 Записывает в imageSharingMode значение imageSharingMode_
182678 Возвращает *this
```

<a id="sym-1978112"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageSharingMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182681 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setImageSharingMode(SharingMode imageSharingMode_)
```

Границы Ctags · строки 182681–182685

```
182683 Записывает в imageSharingMode значение imageSharingMode_
182684 Возвращает std::move( *this )
```

<a id="sym-1978113"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setQueueFamilyIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182687 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setQueueFamilyIndexCount(uint32_t queueFamilyIndexCount_)
```

Границы Ctags · строки 182687–182691

```
182689 Записывает в queueFamilyIndexCount значение queueFamilyIndexCount_
182690 Возвращает *this
```

<a id="sym-1978114"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setQueueFamilyIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182693 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setQueueFamilyIndexCount(uint32_t queueFamilyIndexCount_)
```

Границы Ctags · строки 182693–182697

```
182695 Записывает в queueFamilyIndexCount значение queueFamilyIndexCount_
182696 Возвращает std::move( *this )
```

<a id="sym-1978115"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPQueueFamilyIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182699 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPQueueFamilyIndices(const uint32_t * pQueueFamilyIndices_)
```

Границы Ctags · строки 182699–182703

```
182701 Записывает в pQueueFamilyIndices значение pQueueFamilyIndices_
182702 Возвращает *this
```

<a id="sym-1978116"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPQueueFamilyIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182705 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPQueueFamilyIndices(const uint32_t * pQueueFamilyIndices_)
```

Границы Ctags · строки 182705–182709

```
182707 Записывает в pQueueFamilyIndices значение pQueueFamilyIndices_
182708 Возвращает std::move( *this )
```

<a id="sym-1978117"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setQueueFamilyIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182712 · function

```
SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setQueueFamilyIndices(ArrayProxyNoTemporaries<const uint32_t> const & queueFamilyIndices_)
```

Границы Ctags · строки 182712–182717

```
182714 Записывает в queueFamilyIndexCount значение static_cast<uint32_t>( queueFamilyIndices_.size() )
182715 Записывает в pQueueFamilyIndices значение queueFamilyIndices_.data()
182716 Возвращает *this
```

<a id="sym-1978118"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPreTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182720 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPreTransform(SurfaceTransformFlagBitsKHR preTransform_)
```

Границы Ctags · строки 182720–182724

```
182722 Записывает в preTransform значение preTransform_
182723 Возвращает *this
```

<a id="sym-1978119"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPreTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182726 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPreTransform(SurfaceTransformFlagBitsKHR preTransform_)
```

Границы Ctags · строки 182726–182730

```
182728 Записывает в preTransform значение preTransform_
182729 Возвращает std::move( *this )
```

<a id="sym-1978120"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setCompositeAlpha

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182732 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setCompositeAlpha(CompositeAlphaFlagBitsKHR compositeAlpha_)
```

Границы Ctags · строки 182732–182736

```
182734 Записывает в compositeAlpha значение compositeAlpha_
182735 Возвращает *this
```

<a id="sym-1978121"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setCompositeAlpha

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182738 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setCompositeAlpha(CompositeAlphaFlagBitsKHR compositeAlpha_)
```

Границы Ctags · строки 182738–182742

```
182740 Записывает в compositeAlpha значение compositeAlpha_
182741 Возвращает std::move( *this )
```

<a id="sym-1978122"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPresentMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182744 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPresentMode(PresentModeKHR presentMode_)
```

Границы Ctags · строки 182744–182748

```
182746 Записывает в presentMode значение presentMode_
182747 Возвращает *this
```

<a id="sym-1978123"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPresentMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182750 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setPresentMode(PresentModeKHR presentMode_)
```

Границы Ctags · строки 182750–182754

```
182752 Записывает в presentMode значение presentMode_
182753 Возвращает std::move( *this )
```

<a id="sym-1978124"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setClipped

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182756 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setClipped(Bool32 clipped_)
```

Границы Ctags · строки 182756–182760

```
182758 Записывает в clipped значение clipped_
182759 Возвращает *this
```

<a id="sym-1978125"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setClipped

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182762 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setClipped(Bool32 clipped_)
```

Границы Ctags · строки 182762–182766

```
182764 Записывает в clipped значение clipped_
182765 Возвращает std::move( *this )
```

<a id="sym-1978126"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setOldSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182768 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setOldSwapchain(SwapchainKHR oldSwapchain_)
```

Границы Ctags · строки 182768–182772

```
182770 Записывает в oldSwapchain значение oldSwapchain_
182771 Возвращает *this
```

<a id="sym-1978127"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setOldSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182774 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::setOldSwapchain(SwapchainKHR oldSwapchain_)
```

Границы Ctags · строки 182774–182778

```
182776 Записывает в oldSwapchain значение oldSwapchain_
182777 Возвращает std::move( *this )
```

<a id="sym-1978128"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182781 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR const&() const
```

Границы Ctags · строки 182781–182784

```
182783 Возвращает *reinterpret_cast<const VkSwapchainCreateInfoKHR *>( this )
```

<a id="sym-1978129"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182786 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR&()
```

Границы Ctags · строки 182786–182789

```
182788 Возвращает *reinterpret_cast<VkSwapchainCreateInfoKHR *>( this )
```

<a id="sym-1978130"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182791 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR const*() const
```

Границы Ctags · строки 182791–182794

```
182793 Возвращает reinterpret_cast<const VkSwapchainCreateInfoKHR *>( this )
```

<a id="sym-1978131"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182796 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator VkSwapchainCreateInfoKHR*()
```

Границы Ctags · строки 182796–182799

```
182798 Возвращает reinterpret_cast<VkSwapchainCreateInfoKHR *>( this )
```

<a id="sym-1978132"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182820 · function

```
VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, surface, minImageCount, imageFormat, imageColorSpace, imageExtent, imageArrayLayers, imageUsage, imageSharingMode, queueFamilyIndexCount, pQueueFamilyIndices, preTransform, compositeAlpha, presentMode, clipped, oldSwapchain . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182820–182840

```
182822 Возвращает std::tie( sType, pNext, flags, surface, minImageCount, imageFormat, imageColorSpace, imageExtent, imageArrayLayers, imageUsage, imageSharingMode, queueFamilyIndexCount, pQueueFamilyIndices, preTransform, compositeAlpha, presentMode, clipped, oldSwapchain )
```

<a id="sym-1978133"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182844 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator <=>(SwapchainCreateInfoKHR const &) const
```

Явное объявление · строки 182844–182844

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978134"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182846 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator ==(SwapchainCreateInfoKHR const & rhs) const
```

AST · строки 182846–182858

```
182848 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
182849   Возвращает this->reflect() == rhs.reflect()
182850   Ветка препроцессора — # else
182851     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( surface == rhs.surface ) && ( minImageCount == rhs.minImageCount ) && ( imageFormat == rhs.imageFormat ) && ( imageColorSpace == rhs.imageColorSpace ) && ( imageExtent == rhs.imageExtent ) && ( imageArrayLayers == rhs.imageArrayLayers ) && ( imageUsage == rhs.imageUsage ) && ( imageSharingMode == rhs.imageSharingMode ) && ( queueFamilyIndexCount == rhs.queueFamilyIndexCount ) && ( pQueueFamilyIndices == rhs.pQueueFamilyIndices ) && ( preTransform == rhs.preTransform ) && ( compositeAlpha == rhs.compositeAlpha ) && ( presentMode == rhs.presentMode ) && ( clipped == rhs.clipped ) && ( oldSwapchain == rhs.oldSwapchain )
```

<a id="sym-1978135"></a>

## VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182860 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR::operator !=(SwapchainCreateInfoKHR const & rhs) const
```

AST · строки 182860–182863

```
182862 Возвращает !operator==( rhs )
```

<a id="sym-1978136"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::SwapchainDisplayNativeHdrCreateInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182911 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::SwapchainDisplayNativeHdrCreateInfoAMD(Bool32 localDimmingEnable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 182911–182915

```
182914 Пустое тело функции.
```

<a id="sym-1978137"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::SwapchainDisplayNativeHdrCreateInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182917 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::SwapchainDisplayNativeHdrCreateInfoAMD(SwapchainDisplayNativeHdrCreateInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978138"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::SwapchainDisplayNativeHdrCreateInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182919 · function

```
VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::SwapchainDisplayNativeHdrCreateInfoAMD(VkSwapchainDisplayNativeHdrCreateInfoAMD const & rhs)
```

AST · строки 182919–182922

```
182920 Инициализирует — : SwapchainDisplayNativeHdrCreateInfoAMD( *reinterpret_cast<SwapchainDisplayNativeHdrCreateInfoAMD const *>( &rhs ) )
182921 Пустое тело функции.
```

<a id="sym-1978139"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182924 · prototype

```
SwapchainDisplayNativeHdrCreateInfoAMD & VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator =(SwapchainDisplayNativeHdrCreateInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978140"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182927 · function

```
SwapchainDisplayNativeHdrCreateInfoAMD & VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator =(VkSwapchainDisplayNativeHdrCreateInfoAMD const & rhs)
```

Границы Ctags · строки 182927–182931

```
182929 Записывает в *this значение *reinterpret_cast<SwapchainDisplayNativeHdrCreateInfoAMD const *>( &rhs )
182930 Возвращает *this
```

<a id="sym-1978141"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182934 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainDisplayNativeHdrCreateInfoAMD & VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setPNext(const void * pNext_)
```

Границы Ctags · строки 182934–182938

```
182936 Записывает в pNext значение pNext_
182937 Возвращает *this
```

<a id="sym-1978142"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182940 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainDisplayNativeHdrCreateInfoAMD && VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setPNext(const void * pNext_)
```

Границы Ctags · строки 182940–182944

```
182942 Записывает в pNext значение pNext_
182943 Возвращает std::move( *this )
```

<a id="sym-1978143"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setLocalDimmingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182946 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainDisplayNativeHdrCreateInfoAMD & VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setLocalDimmingEnable(Bool32 localDimmingEnable_)
```

Границы Ctags · строки 182946–182950

```
182948 Записывает в localDimmingEnable значение localDimmingEnable_
182949 Возвращает *this
```

<a id="sym-1978144"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setLocalDimmingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182952 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainDisplayNativeHdrCreateInfoAMD && VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::setLocalDimmingEnable(Bool32 localDimmingEnable_)
```

Границы Ctags · строки 182952–182956

```
182954 Записывает в localDimmingEnable значение localDimmingEnable_
182955 Возвращает std::move( *this )
```

<a id="sym-1978145"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182959 · function

```
VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD const&() const
```

Границы Ctags · строки 182959–182962

```
182961 Возвращает *reinterpret_cast<const VkSwapchainDisplayNativeHdrCreateInfoAMD *>( this )
```

<a id="sym-1978146"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182964 · function

```
VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD&()
```

Границы Ctags · строки 182964–182967

```
182966 Возвращает *reinterpret_cast<VkSwapchainDisplayNativeHdrCreateInfoAMD *>( this )
```

<a id="sym-1978147"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182969 · function

```
VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD const*() const
```

Границы Ctags · строки 182969–182972

```
182971 Возвращает reinterpret_cast<const VkSwapchainDisplayNativeHdrCreateInfoAMD *>( this )
```

<a id="sym-1978148"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182974 · function

```
VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator VkSwapchainDisplayNativeHdrCreateInfoAMD*()
```

Границы Ctags · строки 182974–182977

```
182976 Возвращает reinterpret_cast<VkSwapchainDisplayNativeHdrCreateInfoAMD *>( this )
```

<a id="sym-1978149"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182980 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, localDimmingEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182980–182983

```
182982 Возвращает std::tie( sType, pNext, localDimmingEnable )
```

<a id="sym-1978150"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182987 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator <=>(SwapchainDisplayNativeHdrCreateInfoAMD const &) const
```

Явное объявление · строки 182987–182987

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978151"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182989 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator ==(SwapchainDisplayNativeHdrCreateInfoAMD const & rhs) const
```

AST · строки 182989–182996

```
182991 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
182992   Возвращает this->reflect() == rhs.reflect()
182993   Ветка препроцессора — # else
182994     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( localDimmingEnable == rhs.localDimmingEnable )
```

<a id="sym-1978152"></a>

## VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 182998 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD::operator !=(SwapchainDisplayNativeHdrCreateInfoAMD const & rhs) const
```

AST · строки 182998–183001

```
183000 Возвращает !operator==( rhs )
```

<a id="sym-1978153"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::SwapchainLatencyCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183033 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::SwapchainLatencyCreateInfoNV(Bool32 latencyModeEnable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 183033–183037

```
183036 Пустое тело функции.
```

<a id="sym-1978154"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::SwapchainLatencyCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183039 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::SwapchainLatencyCreateInfoNV(SwapchainLatencyCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978155"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::SwapchainLatencyCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183041 · function

```
VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::SwapchainLatencyCreateInfoNV(VkSwapchainLatencyCreateInfoNV const & rhs)
```

AST · строки 183041–183044

```
183042 Инициализирует — : SwapchainLatencyCreateInfoNV( *reinterpret_cast<SwapchainLatencyCreateInfoNV const *>( &rhs ) )
183043 Пустое тело функции.
```

<a id="sym-1978156"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183046 · prototype

```
SwapchainLatencyCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator =(SwapchainLatencyCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978157"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183049 · function

```
SwapchainLatencyCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator =(VkSwapchainLatencyCreateInfoNV const & rhs)
```

Границы Ctags · строки 183049–183053

```
183051 Записывает в *this значение *reinterpret_cast<SwapchainLatencyCreateInfoNV const *>( &rhs )
183052 Возвращает *this
```

<a id="sym-1978158"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183056 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainLatencyCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 183056–183060

```
183058 Записывает в pNext значение pNext_
183059 Возвращает *this
```

<a id="sym-1978159"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183062 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainLatencyCreateInfoNV && VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 183062–183066

```
183064 Записывает в pNext значение pNext_
183065 Возвращает std::move( *this )
```

<a id="sym-1978160"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setLatencyModeEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183068 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainLatencyCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setLatencyModeEnable(Bool32 latencyModeEnable_)
```

Границы Ctags · строки 183068–183072

```
183070 Записывает в latencyModeEnable значение latencyModeEnable_
183071 Возвращает *this
```

<a id="sym-1978161"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setLatencyModeEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183074 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainLatencyCreateInfoNV && VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::setLatencyModeEnable(Bool32 latencyModeEnable_)
```

Границы Ctags · строки 183074–183078

```
183076 Записывает в latencyModeEnable значение latencyModeEnable_
183077 Возвращает std::move( *this )
```

<a id="sym-1978162"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183081 · function

```
VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV const&() const
```

Границы Ctags · строки 183081–183084

```
183083 Возвращает *reinterpret_cast<const VkSwapchainLatencyCreateInfoNV *>( this )
```

<a id="sym-1978163"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183086 · function

```
VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV&()
```

Границы Ctags · строки 183086–183089

```
183088 Возвращает *reinterpret_cast<VkSwapchainLatencyCreateInfoNV *>( this )
```

<a id="sym-1978164"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183091 · function

```
VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV const*() const
```

Границы Ctags · строки 183091–183094

```
183093 Возвращает reinterpret_cast<const VkSwapchainLatencyCreateInfoNV *>( this )
```

<a id="sym-1978165"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183096 · function

```
VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator VkSwapchainLatencyCreateInfoNV*()
```

Границы Ctags · строки 183096–183099

```
183098 Возвращает reinterpret_cast<VkSwapchainLatencyCreateInfoNV *>( this )
```

<a id="sym-1978166"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183102 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, latencyModeEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183102–183105

```
183104 Возвращает std::tie( sType, pNext, latencyModeEnable )
```

<a id="sym-1978167"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183109 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator <=>(SwapchainLatencyCreateInfoNV const &) const
```

Явное объявление · строки 183109–183109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978168"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183111 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator ==(SwapchainLatencyCreateInfoNV const & rhs) const
```

AST · строки 183111–183118

```
183113 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183114   Возвращает this->reflect() == rhs.reflect()
183115   Ветка препроцессора — # else
183116     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( latencyModeEnable == rhs.latencyModeEnable )
```

<a id="sym-1978169"></a>

## VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183120 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV::operator !=(SwapchainLatencyCreateInfoNV const & rhs) const
```

AST · строки 183120–183123

```
183122 Возвращает !operator==( rhs )
```

<a id="sym-1978170"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::SwapchainPresentBarrierCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183156 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::SwapchainPresentBarrierCreateInfoNV(Bool32 presentBarrierEnable_={},void * pNext_=nullptr)
```

Границы Ctags · строки 183156–183160

```
183159 Пустое тело функции.
```

<a id="sym-1978171"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::SwapchainPresentBarrierCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183162 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::SwapchainPresentBarrierCreateInfoNV(SwapchainPresentBarrierCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978172"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::SwapchainPresentBarrierCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183164 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::SwapchainPresentBarrierCreateInfoNV(VkSwapchainPresentBarrierCreateInfoNV const & rhs)
```

AST · строки 183164–183167

```
183165 Инициализирует — : SwapchainPresentBarrierCreateInfoNV( *reinterpret_cast<SwapchainPresentBarrierCreateInfoNV const *>( &rhs ) )
183166 Пустое тело функции.
```

<a id="sym-1978173"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183169 · prototype

```
SwapchainPresentBarrierCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator =(SwapchainPresentBarrierCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978174"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183172 · function

```
SwapchainPresentBarrierCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator =(VkSwapchainPresentBarrierCreateInfoNV const & rhs)
```

Границы Ctags · строки 183172–183176

```
183174 Записывает в *this значение *reinterpret_cast<SwapchainPresentBarrierCreateInfoNV const *>( &rhs )
183175 Возвращает *this
```

<a id="sym-1978175"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183179 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentBarrierCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 183179–183183

```
183181 Записывает в pNext значение pNext_
183182 Возвращает *this
```

<a id="sym-1978176"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183185 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentBarrierCreateInfoNV && VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 183185–183189

```
183187 Записывает в pNext значение pNext_
183188 Возвращает std::move( *this )
```

<a id="sym-1978177"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPresentBarrierEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183191 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentBarrierCreateInfoNV & VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPresentBarrierEnable(Bool32 presentBarrierEnable_)
```

Границы Ctags · строки 183191–183195

```
183193 Записывает в presentBarrierEnable значение presentBarrierEnable_
183194 Возвращает *this
```

<a id="sym-1978178"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPresentBarrierEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183197 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentBarrierCreateInfoNV && VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::setPresentBarrierEnable(Bool32 presentBarrierEnable_)
```

Границы Ctags · строки 183197–183201

```
183199 Записывает в presentBarrierEnable значение presentBarrierEnable_
183200 Возвращает std::move( *this )
```

<a id="sym-1978179"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183204 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV const&() const
```

Границы Ctags · строки 183204–183207

```
183206 Возвращает *reinterpret_cast<const VkSwapchainPresentBarrierCreateInfoNV *>( this )
```

<a id="sym-1978180"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183209 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV&()
```

Границы Ctags · строки 183209–183212

```
183211 Возвращает *reinterpret_cast<VkSwapchainPresentBarrierCreateInfoNV *>( this )
```

<a id="sym-1978181"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183214 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV const*() const
```

Границы Ctags · строки 183214–183217

```
183216 Возвращает reinterpret_cast<const VkSwapchainPresentBarrierCreateInfoNV *>( this )
```

<a id="sym-1978182"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183219 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator VkSwapchainPresentBarrierCreateInfoNV*()
```

Границы Ctags · строки 183219–183222

```
183221 Возвращает reinterpret_cast<VkSwapchainPresentBarrierCreateInfoNV *>( this )
```

<a id="sym-1978183"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183225 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentBarrierEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183225–183228

```
183227 Возвращает std::tie( sType, pNext, presentBarrierEnable )
```

<a id="sym-1978184"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183232 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator <=>(SwapchainPresentBarrierCreateInfoNV const &) const
```

Явное объявление · строки 183232–183232

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978185"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183234 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator ==(SwapchainPresentBarrierCreateInfoNV const & rhs) const
```

AST · строки 183234–183241

```
183236 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183237   Возвращает this->reflect() == rhs.reflect()
183238   Ветка препроцессора — # else
183239     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentBarrierEnable == rhs.presentBarrierEnable )
```

<a id="sym-1978186"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183243 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV::operator !=(SwapchainPresentBarrierCreateInfoNV const & rhs) const
```

AST · строки 183243–183246

```
183245 Возвращает !operator==( rhs )
```

<a id="sym-1978187"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183279 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR(uint32_t swapchainCount_={},const Fence * pFences_={},const void * pNext_=nullptr)
```

AST · строки 183279–183284

```
183280 Инициализирует — : pNext{ pNext_ } , swapchainCount{ swapchainCount_ } , pFences{ pFences_ }
183283 Пустое тело функции.
```

<a id="sym-1978188"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183286 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR(SwapchainPresentFenceInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978189"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183288 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR(VkSwapchainPresentFenceInfoKHR const & rhs)
```

AST · строки 183288–183291

```
183289 Инициализирует — : SwapchainPresentFenceInfoKHR( *reinterpret_cast<SwapchainPresentFenceInfoKHR const *>( &rhs ) )
183290 Пустое тело функции.
```

<a id="sym-1978190"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183294 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::SwapchainPresentFenceInfoKHR(ArrayProxyNoTemporaries<const Fence> const & fences_,const void * pNext_=nullptr)
```

AST · строки 183294–183297

```
183295 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( fences_.size() ) ), pFences( fences_.data() )
183296 Пустое тело функции.
```

<a id="sym-1978191"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183300 · prototype

```
SwapchainPresentFenceInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator =(SwapchainPresentFenceInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978192"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183303 · function

```
SwapchainPresentFenceInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator =(VkSwapchainPresentFenceInfoKHR const & rhs)
```

Границы Ctags · строки 183303–183307

```
183305 Записывает в *this значение *reinterpret_cast<SwapchainPresentFenceInfoKHR const *>( &rhs )
183306 Возвращает *this
```

<a id="sym-1978193"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183310 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentFenceInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183310–183314

```
183312 Записывает в pNext значение pNext_
183313 Возвращает *this
```

<a id="sym-1978194"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183316 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentFenceInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183316–183320

```
183318 Записывает в pNext значение pNext_
183319 Возвращает std::move( *this )
```

<a id="sym-1978195"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183322 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentFenceInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 183322–183326

```
183324 Записывает в swapchainCount значение swapchainCount_
183325 Возвращает *this
```

<a id="sym-1978196"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183328 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentFenceInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 183328–183332

```
183330 Записывает в swapchainCount значение swapchainCount_
183331 Возвращает std::move( *this )
```

<a id="sym-1978197"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183334 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentFenceInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPFences(const Fence * pFences_)
```

Границы Ctags · строки 183334–183338

```
183336 Записывает в pFences значение pFences_
183337 Возвращает *this
```

<a id="sym-1978198"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183340 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentFenceInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setPFences(const Fence * pFences_)
```

Границы Ctags · строки 183340–183344

```
183342 Записывает в pFences значение pFences_
183343 Возвращает std::move( *this )
```

<a id="sym-1978199"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183347 · function

```
SwapchainPresentFenceInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::setFences(ArrayProxyNoTemporaries<const Fence> const & fences_)
```

Границы Ctags · строки 183347–183352

```
183349 Записывает в swapchainCount значение static_cast<uint32_t>( fences_.size() )
183350 Записывает в pFences значение fences_.data()
183351 Возвращает *this
```

<a id="sym-1978200"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183356 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR const&() const
```

Границы Ctags · строки 183356–183359

```
183358 Возвращает *reinterpret_cast<const VkSwapchainPresentFenceInfoKHR *>( this )
```

<a id="sym-1978201"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183361 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR&()
```

Границы Ctags · строки 183361–183364

```
183363 Возвращает *reinterpret_cast<VkSwapchainPresentFenceInfoKHR *>( this )
```

<a id="sym-1978202"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183366 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR const*() const
```

Границы Ctags · строки 183366–183369

```
183368 Возвращает reinterpret_cast<const VkSwapchainPresentFenceInfoKHR *>( this )
```

<a id="sym-1978203"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183371 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator VkSwapchainPresentFenceInfoKHR*()
```

Границы Ctags · строки 183371–183374

```
183373 Возвращает reinterpret_cast<VkSwapchainPresentFenceInfoKHR *>( this )
```

<a id="sym-1978204"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183377 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const Fence * const &> VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pFences . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183377–183380

```
183379 Возвращает std::tie( sType, pNext, swapchainCount, pFences )
```

<a id="sym-1978205"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183384 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator <=>(SwapchainPresentFenceInfoKHR const &) const
```

Явное объявление · строки 183384–183384

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978206"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183386 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator ==(SwapchainPresentFenceInfoKHR const & rhs) const
```

AST · строки 183386–183393

```
183388 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183389   Возвращает this->reflect() == rhs.reflect()
183390   Ветка препроцессора — # else
183391     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pFences == rhs.pFences )
```

<a id="sym-1978207"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183395 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR::operator !=(SwapchainPresentFenceInfoKHR const & rhs) const
```

AST · строки 183395–183398

```
183397 Возвращает !operator==( rhs )
```

<a id="sym-1978208"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183433 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR(uint32_t swapchainCount_={},const PresentModeKHR * pPresentModes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 183433–183440

```
183439 Пустое тело функции.
```

<a id="sym-1978209"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183442 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR(SwapchainPresentModeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978210"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183444 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR(VkSwapchainPresentModeInfoKHR const & rhs)
```

AST · строки 183444–183447

```
183445 Инициализирует — : SwapchainPresentModeInfoKHR( *reinterpret_cast<SwapchainPresentModeInfoKHR const *>( &rhs ) )
183446 Пустое тело функции.
```

<a id="sym-1978211"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183450 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::SwapchainPresentModeInfoKHR(ArrayProxyNoTemporaries<const PresentModeKHR> const & presentModes_,const void * pNext_=nullptr)
```

AST · строки 183450–183453

```
183451 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( presentModes_.size() ) ), pPresentModes( presentModes_.data() )
183452 Пустое тело функции.
```

<a id="sym-1978212"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183456 · prototype

```
SwapchainPresentModeInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator =(SwapchainPresentModeInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978213"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183459 · function

```
SwapchainPresentModeInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator =(VkSwapchainPresentModeInfoKHR const & rhs)
```

Границы Ctags · строки 183459–183463

```
183461 Записывает в *this значение *reinterpret_cast<SwapchainPresentModeInfoKHR const *>( &rhs )
183462 Возвращает *this
```

<a id="sym-1978214"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183466 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModeInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183466–183470

```
183468 Записывает в pNext значение pNext_
183469 Возвращает *this
```

<a id="sym-1978215"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183472 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModeInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183472–183476

```
183474 Записывает в pNext значение pNext_
183475 Возвращает std::move( *this )
```

<a id="sym-1978216"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183478 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModeInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 183478–183482

```
183480 Записывает в swapchainCount значение swapchainCount_
183481 Возвращает *this
```

<a id="sym-1978217"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183484 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModeInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 183484–183488

```
183486 Записывает в swapchainCount значение swapchainCount_
183487 Возвращает std::move( *this )
```

<a id="sym-1978218"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183490 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModeInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPPresentModes(const PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 183490–183494

```
183492 Записывает в pPresentModes значение pPresentModes_
183493 Возвращает *this
```

<a id="sym-1978219"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183496 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModeInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPPresentModes(const PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 183496–183500

```
183498 Записывает в pPresentModes значение pPresentModes_
183499 Возвращает std::move( *this )
```

<a id="sym-1978220"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183503 · function

```
SwapchainPresentModeInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::setPresentModes(ArrayProxyNoTemporaries<const PresentModeKHR> const & presentModes_)
```

Границы Ctags · строки 183503–183508

```
183505 Записывает в swapchainCount значение static_cast<uint32_t>( presentModes_.size() )
183506 Записывает в pPresentModes значение presentModes_.data()
183507 Возвращает *this
```

<a id="sym-1978221"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183512 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR const&() const
```

Границы Ctags · строки 183512–183515

```
183514 Возвращает *reinterpret_cast<const VkSwapchainPresentModeInfoKHR *>( this )
```

<a id="sym-1978222"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183517 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR&()
```

Границы Ctags · строки 183517–183520

```
183519 Возвращает *reinterpret_cast<VkSwapchainPresentModeInfoKHR *>( this )
```

<a id="sym-1978223"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183522 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR const*() const
```

Границы Ctags · строки 183522–183525

```
183524 Возвращает reinterpret_cast<const VkSwapchainPresentModeInfoKHR *>( this )
```

<a id="sym-1978224"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183527 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator VkSwapchainPresentModeInfoKHR*()
```

Границы Ctags · строки 183527–183530

```
183529 Возвращает reinterpret_cast<VkSwapchainPresentModeInfoKHR *>( this )
```

<a id="sym-1978225"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183533 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const PresentModeKHR * const &> VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pPresentModes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183533–183536

```
183535 Возвращает std::tie( sType, pNext, swapchainCount, pPresentModes )
```

<a id="sym-1978226"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183540 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator <=>(SwapchainPresentModeInfoKHR const &) const
```

Явное объявление · строки 183540–183540

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978227"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183542 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator ==(SwapchainPresentModeInfoKHR const & rhs) const
```

AST · строки 183542–183549

```
183544 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183545   Возвращает this->reflect() == rhs.reflect()
183546   Ветка препроцессора — # else
183547     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pPresentModes == rhs.pPresentModes )
```

<a id="sym-1978228"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183551 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR::operator !=(SwapchainPresentModeInfoKHR const & rhs) const
```

AST · строки 183551–183554

```
183553 Возвращает !operator==( rhs )
```

<a id="sym-1978229"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183590 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR(uint32_t presentModeCount_={},const PresentModeKHR * pPresentModes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 183590–183597

```
183596 Пустое тело функции.
```

<a id="sym-1978230"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183599 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR(SwapchainPresentModesCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978231"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183601 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR(VkSwapchainPresentModesCreateInfoKHR const & rhs)
```

AST · строки 183601–183604

```
183602 Инициализирует — : SwapchainPresentModesCreateInfoKHR( *reinterpret_cast<SwapchainPresentModesCreateInfoKHR const *>( &rhs ) )
183603 Пустое тело функции.
```

<a id="sym-1978232"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183607 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::SwapchainPresentModesCreateInfoKHR(ArrayProxyNoTemporaries<const PresentModeKHR> const & presentModes_,const void * pNext_=nullptr)
```

AST · строки 183607–183610

```
183608 Инициализирует — : pNext( pNext_ ), presentModeCount( static_cast<uint32_t>( presentModes_.size() ) ), pPresentModes( presentModes_.data() )
183609 Пустое тело функции.
```

<a id="sym-1978233"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183613 · prototype

```
SwapchainPresentModesCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator =(SwapchainPresentModesCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978234"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183616 · function

```
SwapchainPresentModesCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator =(VkSwapchainPresentModesCreateInfoKHR const & rhs)
```

Границы Ctags · строки 183616–183620

```
183618 Записывает в *this значение *reinterpret_cast<SwapchainPresentModesCreateInfoKHR const *>( &rhs )
183619 Возвращает *this
```

<a id="sym-1978235"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183623 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModesCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183623–183627

```
183625 Записывает в pNext значение pNext_
183626 Возвращает *this
```

<a id="sym-1978236"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183629 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModesCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183629–183633

```
183631 Записывает в pNext значение pNext_
183632 Возвращает std::move( *this )
```

<a id="sym-1978237"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPresentModeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183635 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModesCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPresentModeCount(uint32_t presentModeCount_)
```

Границы Ctags · строки 183635–183639

```
183637 Записывает в presentModeCount значение presentModeCount_
183638 Возвращает *this
```

<a id="sym-1978238"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPresentModeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183641 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModesCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPresentModeCount(uint32_t presentModeCount_)
```

Границы Ctags · строки 183641–183645

```
183643 Записывает в presentModeCount значение presentModeCount_
183644 Возвращает std::move( *this )
```

<a id="sym-1978239"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183647 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModesCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPPresentModes(const PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 183647–183651

```
183649 Записывает в pPresentModes значение pPresentModes_
183650 Возвращает *this
```

<a id="sym-1978240"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183653 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentModesCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPPresentModes(const PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 183653–183657

```
183655 Записывает в pPresentModes значение pPresentModes_
183656 Возвращает std::move( *this )
```

<a id="sym-1978241"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183660 · function

```
SwapchainPresentModesCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::setPresentModes(ArrayProxyNoTemporaries<const PresentModeKHR> const & presentModes_)
```

Границы Ctags · строки 183660–183665

```
183662 Записывает в presentModeCount значение static_cast<uint32_t>( presentModes_.size() )
183663 Записывает в pPresentModes значение presentModes_.data()
183664 Возвращает *this
```

<a id="sym-1978242"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183669 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR const&() const
```

Границы Ctags · строки 183669–183672

```
183671 Возвращает *reinterpret_cast<const VkSwapchainPresentModesCreateInfoKHR *>( this )
```

<a id="sym-1978243"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183674 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR&()
```

Границы Ctags · строки 183674–183677

```
183676 Возвращает *reinterpret_cast<VkSwapchainPresentModesCreateInfoKHR *>( this )
```

<a id="sym-1978244"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183679 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR const*() const
```

Границы Ctags · строки 183679–183682

```
183681 Возвращает reinterpret_cast<const VkSwapchainPresentModesCreateInfoKHR *>( this )
```

<a id="sym-1978245"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183684 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator VkSwapchainPresentModesCreateInfoKHR*()
```

Границы Ctags · строки 183684–183687

```
183686 Возвращает reinterpret_cast<VkSwapchainPresentModesCreateInfoKHR *>( this )
```

<a id="sym-1978246"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183690 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const PresentModeKHR * const &> VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentModeCount, pPresentModes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183690–183693

```
183692 Возвращает std::tie( sType, pNext, presentModeCount, pPresentModes )
```

<a id="sym-1978247"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183697 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator <=>(SwapchainPresentModesCreateInfoKHR const &) const
```

Явное объявление · строки 183697–183697

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978248"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183699 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator ==(SwapchainPresentModesCreateInfoKHR const & rhs) const
```

AST · строки 183699–183706

```
183701 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183702   Возвращает this->reflect() == rhs.reflect()
183703   Ветка препроцессора — # else
183704     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentModeCount == rhs.presentModeCount ) && ( pPresentModes == rhs.pPresentModes )
```

<a id="sym-1978249"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183708 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR::operator !=(SwapchainPresentModesCreateInfoKHR const & rhs) const
```

AST · строки 183708–183711

```
183710 Возвращает !operator==( rhs )
```

<a id="sym-1978250"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::SwapchainPresentScalingCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183747 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::SwapchainPresentScalingCreateInfoKHR(PresentScalingFlagsKHR scalingBehavior_={},PresentGravityFlagsKHR presentGravityX_={},PresentGravityFlagsKHR presentGravityY_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 183747–183756

```
183755 Пустое тело функции.
```

<a id="sym-1978251"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::SwapchainPresentScalingCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183758 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::SwapchainPresentScalingCreateInfoKHR(SwapchainPresentScalingCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978252"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::SwapchainPresentScalingCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183760 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::SwapchainPresentScalingCreateInfoKHR(VkSwapchainPresentScalingCreateInfoKHR const & rhs)
```

AST · строки 183760–183763

```
183761 Инициализирует — : SwapchainPresentScalingCreateInfoKHR( *reinterpret_cast<SwapchainPresentScalingCreateInfoKHR const *>( &rhs ) )
183762 Пустое тело функции.
```

<a id="sym-1978253"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183765 · prototype

```
SwapchainPresentScalingCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator =(SwapchainPresentScalingCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978254"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183768 · function

```
SwapchainPresentScalingCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator =(VkSwapchainPresentScalingCreateInfoKHR const & rhs)
```

Границы Ctags · строки 183768–183772

```
183770 Записывает в *this значение *reinterpret_cast<SwapchainPresentScalingCreateInfoKHR const *>( &rhs )
183771 Возвращает *this
```

<a id="sym-1978255"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183775 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183775–183779

```
183777 Записывает в pNext значение pNext_
183778 Возвращает *this
```

<a id="sym-1978256"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183781 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 183781–183785

```
183783 Записывает в pNext значение pNext_
183784 Возвращает std::move( *this )
```

<a id="sym-1978257"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setScalingBehavior

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183787 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setScalingBehavior(PresentScalingFlagsKHR scalingBehavior_)
```

Границы Ctags · строки 183787–183791

```
183789 Записывает в scalingBehavior значение scalingBehavior_
183790 Возвращает *this
```

<a id="sym-1978258"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setScalingBehavior

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183793 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setScalingBehavior(PresentScalingFlagsKHR scalingBehavior_)
```

Границы Ctags · строки 183793–183797

```
183795 Записывает в scalingBehavior значение scalingBehavior_
183796 Возвращает std::move( *this )
```

<a id="sym-1978259"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183799 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityX(PresentGravityFlagsKHR presentGravityX_)
```

Границы Ctags · строки 183799–183803

```
183801 Записывает в presentGravityX значение presentGravityX_
183802 Возвращает *this
```

<a id="sym-1978260"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183805 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityX(PresentGravityFlagsKHR presentGravityX_)
```

Границы Ctags · строки 183805–183809

```
183807 Записывает в presentGravityX значение presentGravityX_
183808 Возвращает std::move( *this )
```

<a id="sym-1978261"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183811 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR & VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityY(PresentGravityFlagsKHR presentGravityY_)
```

Границы Ctags · строки 183811–183815

```
183813 Записывает в presentGravityY значение presentGravityY_
183814 Возвращает *this
```

<a id="sym-1978262"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183817 · function

```
VULKAN_HPP_CONSTEXPR_14 SwapchainPresentScalingCreateInfoKHR && VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::setPresentGravityY(PresentGravityFlagsKHR presentGravityY_)
```

Границы Ctags · строки 183817–183821

```
183819 Записывает в presentGravityY значение presentGravityY_
183820 Возвращает std::move( *this )
```

<a id="sym-1978263"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183824 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR const&() const
```

Границы Ctags · строки 183824–183827

```
183826 Возвращает *reinterpret_cast<const VkSwapchainPresentScalingCreateInfoKHR *>( this )
```

<a id="sym-1978264"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183829 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR&()
```

Границы Ctags · строки 183829–183832

```
183831 Возвращает *reinterpret_cast<VkSwapchainPresentScalingCreateInfoKHR *>( this )
```

<a id="sym-1978265"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183834 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR const*() const
```

Границы Ctags · строки 183834–183837

```
183836 Возвращает reinterpret_cast<const VkSwapchainPresentScalingCreateInfoKHR *>( this )
```

<a id="sym-1978266"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183839 · function

```
VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator VkSwapchainPresentScalingCreateInfoKHR*()
```

Границы Ctags · строки 183839–183842

```
183841 Возвращает reinterpret_cast<VkSwapchainPresentScalingCreateInfoKHR *>( this )
```

<a id="sym-1978267"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183846 · function

```
std::tuple<StructureType const &,const void * const &,PresentScalingFlagsKHR const &,PresentGravityFlagsKHR const &,PresentGravityFlagsKHR const &> VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, scalingBehavior, presentGravityX, presentGravityY . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183846–183849

```
183848 Возвращает std::tie( sType, pNext, scalingBehavior, presentGravityX, presentGravityY )
```

<a id="sym-1978268"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183853 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator <=>(SwapchainPresentScalingCreateInfoKHR const &) const
```

Явное объявление · строки 183853–183853

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978269"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183855 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator ==(SwapchainPresentScalingCreateInfoKHR const & rhs) const
```

AST · строки 183855–183863

```
183857 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183858   Возвращает this->reflect() == rhs.reflect()
183859   Ветка препроцессора — # else
183860     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( scalingBehavior == rhs.scalingBehavior ) && ( presentGravityX == rhs.presentGravityX ) && ( presentGravityY == rhs.presentGravityY )
```

<a id="sym-1978270"></a>

## VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183865 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR::operator !=(SwapchainPresentScalingCreateInfoKHR const & rhs) const
```

AST · строки 183865–183868

```
183867 Возвращает !operator==( rhs )
```

<a id="sym-1978271"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::SwapchainTimeDomainPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183905 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::SwapchainTimeDomainPropertiesEXT(uint32_t timeDomainCount_={},TimeDomainKHR * pTimeDomains_={},uint64_t * pTimeDomainIds_={},void * pNext_=nullptr)
```

Границы Ctags · строки 183905–183914

```
183913 Пустое тело функции.
```

<a id="sym-1978272"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::SwapchainTimeDomainPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183916 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::SwapchainTimeDomainPropertiesEXT(SwapchainTimeDomainPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978273"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::SwapchainTimeDomainPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183918 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::SwapchainTimeDomainPropertiesEXT(VkSwapchainTimeDomainPropertiesEXT const & rhs)
```

AST · строки 183918–183921

```
183919 Инициализирует — : SwapchainTimeDomainPropertiesEXT( *reinterpret_cast<SwapchainTimeDomainPropertiesEXT const *>( &rhs ) )
183920 Пустое тело функции.
```

<a id="sym-1978274"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183923 · prototype

```
SwapchainTimeDomainPropertiesEXT & VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator =(SwapchainTimeDomainPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978275"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183926 · function

```
SwapchainTimeDomainPropertiesEXT & VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator =(VkSwapchainTimeDomainPropertiesEXT const & rhs)
```

Границы Ctags · строки 183926–183930

```
183928 Записывает в *this значение *reinterpret_cast<SwapchainTimeDomainPropertiesEXT const *>( &rhs )
183929 Возвращает *this
```

<a id="sym-1978276"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183932 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT const&() const
```

Границы Ctags · строки 183932–183935

```
183934 Возвращает *reinterpret_cast<const VkSwapchainTimeDomainPropertiesEXT *>( this )
```

<a id="sym-1978277"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183937 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT&()
```

Границы Ctags · строки 183937–183940

```
183939 Возвращает *reinterpret_cast<VkSwapchainTimeDomainPropertiesEXT *>( this )
```

<a id="sym-1978278"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183942 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT const*() const
```

Границы Ctags · строки 183942–183945

```
183944 Возвращает reinterpret_cast<const VkSwapchainTimeDomainPropertiesEXT *>( this )
```

<a id="sym-1978279"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183947 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator VkSwapchainTimeDomainPropertiesEXT*()
```

Границы Ctags · строки 183947–183950

```
183949 Возвращает reinterpret_cast<VkSwapchainTimeDomainPropertiesEXT *>( this )
```

<a id="sym-1978280"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183953 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,TimeDomainKHR * const &,uint64_t * const &> VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, timeDomainCount, pTimeDomains, pTimeDomainIds . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183953–183956

```
183955 Возвращает std::tie( sType, pNext, timeDomainCount, pTimeDomains, pTimeDomainIds )
```

<a id="sym-1978281"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183960 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator <=>(SwapchainTimeDomainPropertiesEXT const &) const
```

Явное объявление · строки 183960–183960

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978282"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183962 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator ==(SwapchainTimeDomainPropertiesEXT const & rhs) const
```

AST · строки 183962–183970

```
183964 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
183965   Возвращает this->reflect() == rhs.reflect()
183966   Ветка препроцессора — # else
183967     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( timeDomainCount == rhs.timeDomainCount ) && ( pTimeDomains == rhs.pTimeDomains ) && ( pTimeDomainIds == rhs.pTimeDomainIds )
```

<a id="sym-1978283"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 183972 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT::operator !=(SwapchainTimeDomainPropertiesEXT const & rhs) const
```

AST · строки 183972–183975

```
183974 Возвращает !operator==( rhs )
```

<a id="sym-1978284"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::SwapchainTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184010 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::SwapchainTimingPropertiesEXT(uint64_t refreshDuration_={},uint64_t refreshInterval_={},void * pNext_=nullptr)
```

AST · строки 184010–184015

```
184011 Инициализирует — : pNext{ pNext_ } , refreshDuration{ refreshDuration_ } , refreshInterval{ refreshInterval_ }
184014 Пустое тело функции.
```

<a id="sym-1978285"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::SwapchainTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184017 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::SwapchainTimingPropertiesEXT(SwapchainTimingPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978286"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::SwapchainTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184019 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::SwapchainTimingPropertiesEXT(VkSwapchainTimingPropertiesEXT const & rhs)
```

AST · строки 184019–184022

```
184020 Инициализирует — : SwapchainTimingPropertiesEXT( *reinterpret_cast<SwapchainTimingPropertiesEXT const *>( &rhs ) )
184021 Пустое тело функции.
```

<a id="sym-1978287"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184024 · prototype

```
SwapchainTimingPropertiesEXT & VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator =(SwapchainTimingPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978288"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184027 · function

```
SwapchainTimingPropertiesEXT & VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator =(VkSwapchainTimingPropertiesEXT const & rhs)
```

Границы Ctags · строки 184027–184031

```
184029 Записывает в *this значение *reinterpret_cast<SwapchainTimingPropertiesEXT const *>( &rhs )
184030 Возвращает *this
```

<a id="sym-1978289"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184033 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT const&() const
```

Границы Ctags · строки 184033–184036

```
184035 Возвращает *reinterpret_cast<const VkSwapchainTimingPropertiesEXT *>( this )
```

<a id="sym-1978290"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184038 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT&()
```

Границы Ctags · строки 184038–184041

```
184040 Возвращает *reinterpret_cast<VkSwapchainTimingPropertiesEXT *>( this )
```

<a id="sym-1978291"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184043 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT const*() const
```

Границы Ctags · строки 184043–184046

```
184045 Возвращает reinterpret_cast<const VkSwapchainTimingPropertiesEXT *>( this )
```

<a id="sym-1978292"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184048 · function

```
VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator VkSwapchainTimingPropertiesEXT*()
```

Границы Ctags · строки 184048–184051

```
184050 Возвращает reinterpret_cast<VkSwapchainTimingPropertiesEXT *>( this )
```

<a id="sym-1978293"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184054 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &,uint64_t const &> VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, refreshDuration, refreshInterval . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184054–184057

```
184056 Возвращает std::tie( sType, pNext, refreshDuration, refreshInterval )
```

<a id="sym-1978294"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184061 · prototype

```
auto VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator <=>(SwapchainTimingPropertiesEXT const &) const
```

Явное объявление · строки 184061–184061

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978295"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184063 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator ==(SwapchainTimingPropertiesEXT const & rhs) const
```

AST · строки 184063–184070

```
184065 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184066   Возвращает this->reflect() == rhs.reflect()
184067   Ветка препроцессора — # else
184068     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( refreshDuration == rhs.refreshDuration ) && ( refreshInterval == rhs.refreshInterval )
```

<a id="sym-1978296"></a>

## VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184072 · function

```
bool VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT::operator !=(SwapchainTimingPropertiesEXT const & rhs) const
```

AST · строки 184072–184075

```
184074 Возвращает !operator==( rhs )
```

<a id="sym-1978297"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::TensorCaptureDescriptorDataInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184109 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::TensorCaptureDescriptorDataInfoARM(TensorARM tensor_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 184109–184113

```
184112 Пустое тело функции.
```

<a id="sym-1978298"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::TensorCaptureDescriptorDataInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184115 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::TensorCaptureDescriptorDataInfoARM(TensorCaptureDescriptorDataInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978299"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::TensorCaptureDescriptorDataInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184117 · function

```
VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::TensorCaptureDescriptorDataInfoARM(VkTensorCaptureDescriptorDataInfoARM const & rhs)
```

AST · строки 184117–184120

```
184118 Инициализирует — : TensorCaptureDescriptorDataInfoARM( *reinterpret_cast<TensorCaptureDescriptorDataInfoARM const *>( &rhs ) )
184119 Пустое тело функции.
```

<a id="sym-1978300"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184122 · prototype

```
TensorCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator =(TensorCaptureDescriptorDataInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978301"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184125 · function

```
TensorCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator =(VkTensorCaptureDescriptorDataInfoARM const & rhs)
```

Границы Ctags · строки 184125–184129

```
184127 Записывает в *this значение *reinterpret_cast<TensorCaptureDescriptorDataInfoARM const *>( &rhs )
184128 Возвращает *this
```

<a id="sym-1978302"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184132 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184132–184136

```
184134 Записывает в pNext значение pNext_
184135 Возвращает *this
```

<a id="sym-1978303"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184138 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorCaptureDescriptorDataInfoARM && VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184138–184142

```
184140 Записывает в pNext значение pNext_
184141 Возвращает std::move( *this )
```

<a id="sym-1978304"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184144 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 184144–184148

```
184146 Записывает в tensor значение tensor_
184147 Возвращает *this
```

<a id="sym-1978305"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184150 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorCaptureDescriptorDataInfoARM && VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 184150–184154

```
184152 Записывает в tensor значение tensor_
184153 Возвращает std::move( *this )
```

<a id="sym-1978306"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184157 · function

```
VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM const&() const
```

Границы Ctags · строки 184157–184160

```
184159 Возвращает *reinterpret_cast<const VkTensorCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978307"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184162 · function

```
VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM&()
```

Границы Ctags · строки 184162–184165

```
184164 Возвращает *reinterpret_cast<VkTensorCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978308"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184167 · function

```
VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM const*() const
```

Границы Ctags · строки 184167–184170

```
184169 Возвращает reinterpret_cast<const VkTensorCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978309"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184172 · function

```
VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator VkTensorCaptureDescriptorDataInfoARM*()
```

Границы Ctags · строки 184172–184175

```
184174 Возвращает reinterpret_cast<VkTensorCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978310"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184178 · function

```
std::tuple<StructureType const &,const void * const &,TensorARM const &> VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184178–184181

```
184180 Возвращает std::tie( sType, pNext, tensor )
```

<a id="sym-1978311"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184185 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator <=>(TensorCaptureDescriptorDataInfoARM const &) const
```

Явное объявление · строки 184185–184185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978312"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184187 · function

```
bool VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator ==(TensorCaptureDescriptorDataInfoARM const & rhs) const
```

AST · строки 184187–184194

```
184189 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184190   Возвращает this->reflect() == rhs.reflect()
184191   Ветка препроцессора — # else
184192     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensor == rhs.tensor )
```

<a id="sym-1978313"></a>

## VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184196 · function

```
bool VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM::operator !=(TensorCaptureDescriptorDataInfoARM const & rhs) const
```

AST · строки 184196–184199

```
184198 Возвращает !operator==( rhs )
```

<a id="sym-1978314"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::TensorMemoryBarrierARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184231 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::TensorMemoryBarrierARM(PipelineStageFlags2 srcStageMask_={},AccessFlags2 srcAccessMask_={},PipelineStageFlags2 dstStageMask_={},AccessFlags2 dstAccessMask_={},uint32_t srcQueueFamilyIndex_={},uint32_t dstQueueFamilyIndex_={},TensorARM tensor_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 184231–184248

```
184247 Пустое тело функции.
```

<a id="sym-1978315"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::TensorMemoryBarrierARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184250 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::TensorMemoryBarrierARM(TensorMemoryBarrierARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978316"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::TensorMemoryBarrierARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184252 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::TensorMemoryBarrierARM(VkTensorMemoryBarrierARM const & rhs)
```

AST · строки 184252–184255

```
184253 Инициализирует — : TensorMemoryBarrierARM( *reinterpret_cast<TensorMemoryBarrierARM const *>( &rhs ) )
184254 Пустое тело функции.
```

<a id="sym-1978317"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184257 · prototype

```
TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator =(TensorMemoryBarrierARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978318"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184260 · function

```
TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator =(VkTensorMemoryBarrierARM const & rhs)
```

Границы Ctags · строки 184260–184264

```
184262 Записывает в *this значение *reinterpret_cast<TensorMemoryBarrierARM const *>( &rhs )
184263 Возвращает *this
```

<a id="sym-1978319"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184267 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184267–184271

```
184269 Записывает в pNext значение pNext_
184270 Возвращает *this
```

<a id="sym-1978320"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184273 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184273–184277

```
184275 Записывает в pNext значение pNext_
184276 Возвращает std::move( *this )
```

<a id="sym-1978321"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184279 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 184279–184283

```
184281 Записывает в srcStageMask значение srcStageMask_
184282 Возвращает *this
```

<a id="sym-1978322"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184285 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 184285–184289

```
184287 Записывает в srcStageMask значение srcStageMask_
184288 Возвращает std::move( *this )
```

<a id="sym-1978323"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184291 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 184291–184295

```
184293 Записывает в srcAccessMask значение srcAccessMask_
184294 Возвращает *this
```

<a id="sym-1978324"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184297 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 184297–184301

```
184299 Записывает в srcAccessMask значение srcAccessMask_
184300 Возвращает std::move( *this )
```

<a id="sym-1978325"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184303 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 184303–184307

```
184305 Записывает в dstStageMask значение dstStageMask_
184306 Возвращает *this
```

<a id="sym-1978326"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184309 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 184309–184313

```
184311 Записывает в dstStageMask значение dstStageMask_
184312 Возвращает std::move( *this )
```

<a id="sym-1978327"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184315 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 184315–184319

```
184317 Записывает в dstAccessMask значение dstAccessMask_
184318 Возвращает *this
```

<a id="sym-1978328"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184321 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 184321–184325

```
184323 Записывает в dstAccessMask значение dstAccessMask_
184324 Возвращает std::move( *this )
```

<a id="sym-1978329"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184327 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcQueueFamilyIndex(uint32_t srcQueueFamilyIndex_)
```

Границы Ctags · строки 184327–184331

```
184329 Записывает в srcQueueFamilyIndex значение srcQueueFamilyIndex_
184330 Возвращает *this
```

<a id="sym-1978330"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184333 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setSrcQueueFamilyIndex(uint32_t srcQueueFamilyIndex_)
```

Границы Ctags · строки 184333–184337

```
184335 Записывает в srcQueueFamilyIndex значение srcQueueFamilyIndex_
184336 Возвращает std::move( *this )
```

<a id="sym-1978331"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184339 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstQueueFamilyIndex(uint32_t dstQueueFamilyIndex_)
```

Границы Ctags · строки 184339–184343

```
184341 Записывает в dstQueueFamilyIndex значение dstQueueFamilyIndex_
184342 Возвращает *this
```

<a id="sym-1978332"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184345 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setDstQueueFamilyIndex(uint32_t dstQueueFamilyIndex_)
```

Границы Ctags · строки 184345–184349

```
184347 Записывает в dstQueueFamilyIndex значение dstQueueFamilyIndex_
184348 Возвращает std::move( *this )
```

<a id="sym-1978333"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184351 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM & VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 184351–184355

```
184353 Записывает в tensor значение tensor_
184354 Возвращает *this
```

<a id="sym-1978334"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184357 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryBarrierARM && VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 184357–184361

```
184359 Записывает в tensor значение tensor_
184360 Возвращает std::move( *this )
```

<a id="sym-1978335"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184364 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM const&() const
```

Границы Ctags · строки 184364–184367

```
184366 Возвращает *reinterpret_cast<const VkTensorMemoryBarrierARM *>( this )
```

<a id="sym-1978336"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184369 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM&()
```

Границы Ctags · строки 184369–184372

```
184371 Возвращает *reinterpret_cast<VkTensorMemoryBarrierARM *>( this )
```

<a id="sym-1978337"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184374 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM const*() const
```

Границы Ctags · строки 184374–184377

```
184376 Возвращает reinterpret_cast<const VkTensorMemoryBarrierARM *>( this )
```

<a id="sym-1978338"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184379 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator VkTensorMemoryBarrierARM*()
```

Границы Ctags · строки 184379–184382

```
184381 Возвращает reinterpret_cast<VkTensorMemoryBarrierARM *>( this )
```

<a id="sym-1978339"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184394 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcStageMask, srcAccessMask, dstStageMask, dstAccessMask, srcQueueFamilyIndex, dstQueueFamilyIndex, tensor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184394–184397

```
184396 Возвращает std::tie( sType, pNext, srcStageMask, srcAccessMask, dstStageMask, dstAccessMask, srcQueueFamilyIndex, dstQueueFamilyIndex, tensor )
```

<a id="sym-1978340"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184401 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator <=>(TensorMemoryBarrierARM const &) const
```

Явное объявление · строки 184401–184401

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978341"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184403 · function

```
bool VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator ==(TensorMemoryBarrierARM const & rhs) const
```

AST · строки 184403–184412

```
184405 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184406   Возвращает this->reflect() == rhs.reflect()
184407   Ветка препроцессора — # else
184408     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcStageMask == rhs.srcStageMask ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstStageMask == rhs.dstStageMask ) && ( dstAccessMask == rhs.dstAccessMask ) && ( srcQueueFamilyIndex == rhs.srcQueueFamilyIndex ) && ( dstQueueFamilyIndex == rhs.dstQueueFamilyIndex ) && ( tensor == rhs.tensor )
```

<a id="sym-1978342"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184414 · function

```
bool VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM::operator !=(TensorMemoryBarrierARM const & rhs) const
```

AST · строки 184414–184417

```
184416 Возвращает !operator==( rhs )
```

<a id="sym-1978343"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::TensorDependencyInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184455 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::TensorDependencyInfoARM(uint32_t tensorMemoryBarrierCount_={},const TensorMemoryBarrierARM * pTensorMemoryBarriers_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 184455–184462

```
184461 Пустое тело функции.
```

<a id="sym-1978344"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::TensorDependencyInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184464 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::TensorDependencyInfoARM(TensorDependencyInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978345"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::TensorDependencyInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184466 · function

```
VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::TensorDependencyInfoARM(VkTensorDependencyInfoARM const & rhs)
```

AST · строки 184466–184469

```
184467 Инициализирует — : TensorDependencyInfoARM( *reinterpret_cast<TensorDependencyInfoARM const *>( &rhs ) )
184468 Пустое тело функции.
```

<a id="sym-1978346"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184471 · prototype

```
TensorDependencyInfoARM & VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator =(TensorDependencyInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978347"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184474 · function

```
TensorDependencyInfoARM & VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator =(VkTensorDependencyInfoARM const & rhs)
```

Границы Ctags · строки 184474–184478

```
184476 Записывает в *this значение *reinterpret_cast<TensorDependencyInfoARM const *>( &rhs )
184477 Возвращает *this
```

<a id="sym-1978348"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184481 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorDependencyInfoARM & VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184481–184485

```
184483 Записывает в pNext значение pNext_
184484 Возвращает *this
```

<a id="sym-1978349"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184487 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorDependencyInfoARM && VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184487–184491

```
184489 Записывает в pNext значение pNext_
184490 Возвращает std::move( *this )
```

<a id="sym-1978350"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setTensorMemoryBarrierCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184493 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorDependencyInfoARM & VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setTensorMemoryBarrierCount(uint32_t tensorMemoryBarrierCount_)
```

Границы Ctags · строки 184493–184497

```
184495 Записывает в tensorMemoryBarrierCount значение tensorMemoryBarrierCount_
184496 Возвращает *this
```

<a id="sym-1978351"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setTensorMemoryBarrierCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184499 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorDependencyInfoARM && VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setTensorMemoryBarrierCount(uint32_t tensorMemoryBarrierCount_)
```

Границы Ctags · строки 184499–184503

```
184501 Записывает в tensorMemoryBarrierCount значение tensorMemoryBarrierCount_
184502 Возвращает std::move( *this )
```

<a id="sym-1978352"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPTensorMemoryBarriers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184505 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorDependencyInfoARM & VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPTensorMemoryBarriers(const TensorMemoryBarrierARM * pTensorMemoryBarriers_)
```

Границы Ctags · строки 184505–184509

```
184507 Записывает в pTensorMemoryBarriers значение pTensorMemoryBarriers_
184508 Возвращает *this
```

<a id="sym-1978353"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPTensorMemoryBarriers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184511 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorDependencyInfoARM && VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::setPTensorMemoryBarriers(const TensorMemoryBarrierARM * pTensorMemoryBarriers_)
```

Границы Ctags · строки 184511–184515

```
184513 Записывает в pTensorMemoryBarriers значение pTensorMemoryBarriers_
184514 Возвращает std::move( *this )
```

<a id="sym-1978354"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184518 · function

```
VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM const&() const
```

Границы Ctags · строки 184518–184521

```
184520 Возвращает *reinterpret_cast<const VkTensorDependencyInfoARM *>( this )
```

<a id="sym-1978355"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184523 · function

```
VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM&()
```

Границы Ctags · строки 184523–184526

```
184525 Возвращает *reinterpret_cast<VkTensorDependencyInfoARM *>( this )
```

<a id="sym-1978356"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184528 · function

```
VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM const*() const
```

Границы Ctags · строки 184528–184531

```
184530 Возвращает reinterpret_cast<const VkTensorDependencyInfoARM *>( this )
```

<a id="sym-1978357"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184533 · function

```
VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator VkTensorDependencyInfoARM*()
```

Границы Ctags · строки 184533–184536

```
184535 Возвращает reinterpret_cast<VkTensorDependencyInfoARM *>( this )
```

<a id="sym-1978358"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184539 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const TensorMemoryBarrierARM * const &> VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensorMemoryBarrierCount, pTensorMemoryBarriers . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184539–184542

```
184541 Возвращает std::tie( sType, pNext, tensorMemoryBarrierCount, pTensorMemoryBarriers )
```

<a id="sym-1978359"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184546 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator <=>(TensorDependencyInfoARM const &) const
```

Явное объявление · строки 184546–184546

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978360"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184548 · function

```
bool VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator ==(TensorDependencyInfoARM const & rhs) const
```

AST · строки 184548–184556

```
184550 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184551   Возвращает this->reflect() == rhs.reflect()
184552   Ветка препроцессора — # else
184553     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensorMemoryBarrierCount == rhs.tensorMemoryBarrierCount ) && ( pTensorMemoryBarriers == rhs.pTensorMemoryBarriers )
```

<a id="sym-1978361"></a>

## VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184558 · function

```
bool VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM::operator !=(TensorDependencyInfoARM const & rhs) const
```

AST · строки 184558–184561

```
184560 Возвращает !operator==( rhs )
```

<a id="sym-1978362"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::TensorFormatPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184594 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::TensorFormatPropertiesARM(FormatFeatureFlags2 optimalTilingTensorFeatures_={},FormatFeatureFlags2 linearTilingTensorFeatures_={},void * pNext_=nullptr)
```

Границы Ctags · строки 184594–184601

```
184600 Пустое тело функции.
```

<a id="sym-1978363"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::TensorFormatPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184603 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::TensorFormatPropertiesARM(TensorFormatPropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978364"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::TensorFormatPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184605 · function

```
VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::TensorFormatPropertiesARM(VkTensorFormatPropertiesARM const & rhs)
```

AST · строки 184605–184608

```
184606 Инициализирует — : TensorFormatPropertiesARM( *reinterpret_cast<TensorFormatPropertiesARM const *>( &rhs ) )
184607 Пустое тело функции.
```

<a id="sym-1978365"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184610 · prototype

```
TensorFormatPropertiesARM & VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator =(TensorFormatPropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978366"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184613 · function

```
TensorFormatPropertiesARM & VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator =(VkTensorFormatPropertiesARM const & rhs)
```

Границы Ctags · строки 184613–184617

```
184615 Записывает в *this значение *reinterpret_cast<TensorFormatPropertiesARM const *>( &rhs )
184616 Возвращает *this
```

<a id="sym-1978367"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184619 · function

```
VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM const&() const
```

Границы Ctags · строки 184619–184622

```
184621 Возвращает *reinterpret_cast<const VkTensorFormatPropertiesARM *>( this )
```

<a id="sym-1978368"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184624 · function

```
VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM&()
```

Границы Ctags · строки 184624–184627

```
184626 Возвращает *reinterpret_cast<VkTensorFormatPropertiesARM *>( this )
```

<a id="sym-1978369"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184629 · function

```
VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM const*() const
```

Границы Ctags · строки 184629–184632

```
184631 Возвращает reinterpret_cast<const VkTensorFormatPropertiesARM *>( this )
```

<a id="sym-1978370"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184634 · function

```
VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator VkTensorFormatPropertiesARM*()
```

Границы Ctags · строки 184634–184637

```
184636 Возвращает reinterpret_cast<VkTensorFormatPropertiesARM *>( this )
```

<a id="sym-1978371"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184640 · function

```
std::tuple<StructureType const &,void * const &,FormatFeatureFlags2 const &,FormatFeatureFlags2 const &> VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, optimalTilingTensorFeatures, linearTilingTensorFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184640–184643

```
184642 Возвращает std::tie( sType, pNext, optimalTilingTensorFeatures, linearTilingTensorFeatures )
```

<a id="sym-1978372"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184647 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator <=>(TensorFormatPropertiesARM const &) const
```

Явное объявление · строки 184647–184647

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978373"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184649 · function

```
bool VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator ==(TensorFormatPropertiesARM const & rhs) const
```

AST · строки 184649–184657

```
184651 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184652   Возвращает this->reflect() == rhs.reflect()
184653   Ветка препроцессора — # else
184654     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( optimalTilingTensorFeatures == rhs.optimalTilingTensorFeatures ) && ( linearTilingTensorFeatures == rhs.linearTilingTensorFeatures )
```

<a id="sym-1978374"></a>

## VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184659 · function

```
bool VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM::operator !=(TensorFormatPropertiesARM const & rhs) const
```

AST · строки 184659–184662

```
184661 Возвращает !operator==( rhs )
```

<a id="sym-1978375"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::TensorMemoryRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184696 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::TensorMemoryRequirementsInfoARM(TensorARM tensor_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 184696–184700

```
184699 Пустое тело функции.
```

<a id="sym-1978376"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::TensorMemoryRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184702 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::TensorMemoryRequirementsInfoARM(TensorMemoryRequirementsInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978377"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::TensorMemoryRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184704 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::TensorMemoryRequirementsInfoARM(VkTensorMemoryRequirementsInfoARM const & rhs)
```

AST · строки 184704–184707

```
184705 Инициализирует — : TensorMemoryRequirementsInfoARM( *reinterpret_cast<TensorMemoryRequirementsInfoARM const *>( &rhs ) )
184706 Пустое тело функции.
```

<a id="sym-1978378"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184709 · prototype

```
TensorMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator =(TensorMemoryRequirementsInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978379"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184712 · function

```
TensorMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator =(VkTensorMemoryRequirementsInfoARM const & rhs)
```

Границы Ctags · строки 184712–184716

```
184714 Записывает в *this значение *reinterpret_cast<TensorMemoryRequirementsInfoARM const *>( &rhs )
184715 Возвращает *this
```

<a id="sym-1978380"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184719 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184719–184723

```
184721 Записывает в pNext значение pNext_
184722 Возвращает *this
```

<a id="sym-1978381"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184725 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryRequirementsInfoARM && VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184725–184729

```
184727 Записывает в pNext значение pNext_
184728 Возвращает std::move( *this )
```

<a id="sym-1978382"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184731 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 184731–184735

```
184733 Записывает в tensor значение tensor_
184734 Возвращает *this
```

<a id="sym-1978383"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184737 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorMemoryRequirementsInfoARM && VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 184737–184741

```
184739 Записывает в tensor значение tensor_
184740 Возвращает std::move( *this )
```

<a id="sym-1978384"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184744 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM const&() const
```

Границы Ctags · строки 184744–184747

```
184746 Возвращает *reinterpret_cast<const VkTensorMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1978385"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184749 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM&()
```

Границы Ctags · строки 184749–184752

```
184751 Возвращает *reinterpret_cast<VkTensorMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1978386"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184754 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM const*() const
```

Границы Ctags · строки 184754–184757

```
184756 Возвращает reinterpret_cast<const VkTensorMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1978387"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184759 · function

```
VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator VkTensorMemoryRequirementsInfoARM*()
```

Границы Ctags · строки 184759–184762

```
184761 Возвращает reinterpret_cast<VkTensorMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1978388"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184765 · function

```
std::tuple<StructureType const &,const void * const &,TensorARM const &> VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184765–184768

```
184767 Возвращает std::tie( sType, pNext, tensor )
```

<a id="sym-1978389"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184772 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator <=>(TensorMemoryRequirementsInfoARM const &) const
```

Явное объявление · строки 184772–184772

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978390"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184774 · function

```
bool VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator ==(TensorMemoryRequirementsInfoARM const & rhs) const
```

AST · строки 184774–184781

```
184776 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184777   Возвращает this->reflect() == rhs.reflect()
184778   Ветка препроцессора — # else
184779     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensor == rhs.tensor )
```

<a id="sym-1978391"></a>

## VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184783 · function

```
bool VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM::operator !=(TensorMemoryRequirementsInfoARM const & rhs) const
```

AST · строки 184783–184786

```
184785 Возвращает !operator==( rhs )
```

<a id="sym-1978392"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::TensorViewCaptureDescriptorDataInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184819 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::TensorViewCaptureDescriptorDataInfoARM(TensorViewARM tensorView_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 184819–184823

```
184822 Пустое тело функции.
```

<a id="sym-1978393"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::TensorViewCaptureDescriptorDataInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184825 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::TensorViewCaptureDescriptorDataInfoARM(TensorViewCaptureDescriptorDataInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978394"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::TensorViewCaptureDescriptorDataInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184827 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::TensorViewCaptureDescriptorDataInfoARM(VkTensorViewCaptureDescriptorDataInfoARM const & rhs)
```

AST · строки 184827–184830

```
184828 Инициализирует — : TensorViewCaptureDescriptorDataInfoARM( *reinterpret_cast<TensorViewCaptureDescriptorDataInfoARM const *>( &rhs ) )
184829 Пустое тело функции.
```

<a id="sym-1978395"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184832 · prototype

```
TensorViewCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator =(TensorViewCaptureDescriptorDataInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978396"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184835 · function

```
TensorViewCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator =(VkTensorViewCaptureDescriptorDataInfoARM const & rhs)
```

Границы Ctags · строки 184835–184839

```
184837 Записывает в *this значение *reinterpret_cast<TensorViewCaptureDescriptorDataInfoARM const *>( &rhs )
184838 Возвращает *this
```

<a id="sym-1978397"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184842 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184842–184846

```
184844 Записывает в pNext значение pNext_
184845 Возвращает *this
```

<a id="sym-1978398"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184848 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCaptureDescriptorDataInfoARM && VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 184848–184852

```
184850 Записывает в pNext значение pNext_
184851 Возвращает std::move( *this )
```

<a id="sym-1978399"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setTensorView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184854 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCaptureDescriptorDataInfoARM & VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setTensorView(TensorViewARM tensorView_)
```

Границы Ctags · строки 184854–184858

```
184856 Записывает в tensorView значение tensorView_
184857 Возвращает *this
```

<a id="sym-1978400"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setTensorView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184860 · function

```
VULKAN_HPP_CONSTEXPR_14 TensorViewCaptureDescriptorDataInfoARM && VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::setTensorView(TensorViewARM tensorView_)
```

Границы Ctags · строки 184860–184864

```
184862 Записывает в tensorView значение tensorView_
184863 Возвращает std::move( *this )
```

<a id="sym-1978401"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184867 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM const&() const
```

Границы Ctags · строки 184867–184870

```
184869 Возвращает *reinterpret_cast<const VkTensorViewCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978402"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184872 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM&()
```

Границы Ctags · строки 184872–184875

```
184874 Возвращает *reinterpret_cast<VkTensorViewCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978403"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184877 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM const*() const
```

Границы Ctags · строки 184877–184880

```
184879 Возвращает reinterpret_cast<const VkTensorViewCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978404"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184882 · function

```
VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator VkTensorViewCaptureDescriptorDataInfoARM*()
```

Границы Ctags · строки 184882–184885

```
184884 Возвращает reinterpret_cast<VkTensorViewCaptureDescriptorDataInfoARM *>( this )
```

<a id="sym-1978405"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184888 · function

```
std::tuple<StructureType const &,const void * const &,TensorViewARM const &> VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensorView . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184888–184891

```
184890 Возвращает std::tie( sType, pNext, tensorView )
```

<a id="sym-1978406"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184895 · prototype

```
auto VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator <=>(TensorViewCaptureDescriptorDataInfoARM const &) const
```

Явное объявление · строки 184895–184895

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978407"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184897 · function

```
bool VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator ==(TensorViewCaptureDescriptorDataInfoARM const & rhs) const
```

AST · строки 184897–184904

```
184899 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184900   Возвращает this->reflect() == rhs.reflect()
184901   Ветка препроцессора — # else
184902     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensorView == rhs.tensorView )
```

<a id="sym-1978408"></a>

## VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184906 · function

```
bool VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM::operator !=(TensorViewCaptureDescriptorDataInfoARM const & rhs) const
```

AST · строки 184906–184909

```
184908 Возвращает !operator==( rhs )
```

<a id="sym-1978409"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::TextureLODGatherFormatPropertiesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184942 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::TextureLODGatherFormatPropertiesAMD(Bool32 supportsTextureGatherLODBiasAMD_={},void * pNext_=nullptr)
```

Границы Ctags · строки 184942–184946

```
184945 Пустое тело функции.
```

<a id="sym-1978410"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::TextureLODGatherFormatPropertiesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184948 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::TextureLODGatherFormatPropertiesAMD(TextureLODGatherFormatPropertiesAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978411"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::TextureLODGatherFormatPropertiesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184950 · function

```
VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::TextureLODGatherFormatPropertiesAMD(VkTextureLODGatherFormatPropertiesAMD const & rhs)
```

AST · строки 184950–184953

```
184951 Инициализирует — : TextureLODGatherFormatPropertiesAMD( *reinterpret_cast<TextureLODGatherFormatPropertiesAMD const *>( &rhs ) )
184952 Пустое тело функции.
```

<a id="sym-1978412"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184955 · prototype

```
TextureLODGatherFormatPropertiesAMD & VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator =(TextureLODGatherFormatPropertiesAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978413"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184958 · function

```
TextureLODGatherFormatPropertiesAMD & VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator =(VkTextureLODGatherFormatPropertiesAMD const & rhs)
```

Границы Ctags · строки 184958–184962

```
184960 Записывает в *this значение *reinterpret_cast<TextureLODGatherFormatPropertiesAMD const *>( &rhs )
184961 Возвращает *this
```

<a id="sym-1978414"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184964 · function

```
VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD const&() const
```

Границы Ctags · строки 184964–184967

```
184966 Возвращает *reinterpret_cast<const VkTextureLODGatherFormatPropertiesAMD *>( this )
```

<a id="sym-1978415"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184969 · function

```
VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD&()
```

Границы Ctags · строки 184969–184972

```
184971 Возвращает *reinterpret_cast<VkTextureLODGatherFormatPropertiesAMD *>( this )
```

<a id="sym-1978416"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184974 · function

```
VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD const*() const
```

Границы Ctags · строки 184974–184977

```
184976 Возвращает reinterpret_cast<const VkTextureLODGatherFormatPropertiesAMD *>( this )
```

<a id="sym-1978417"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184979 · function

```
VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator VkTextureLODGatherFormatPropertiesAMD*()
```

Границы Ctags · строки 184979–184982

```
184981 Возвращает reinterpret_cast<VkTextureLODGatherFormatPropertiesAMD *>( this )
```

<a id="sym-1978418"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184985 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, supportsTextureGatherLODBiasAMD . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184985–184988

```
184987 Возвращает std::tie( sType, pNext, supportsTextureGatherLODBiasAMD )
```

<a id="sym-1978419"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184992 · prototype

```
auto VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator <=>(TextureLODGatherFormatPropertiesAMD const &) const
```

Явное объявление · строки 184992–184992

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978420"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 184994 · function

```
bool VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator ==(TextureLODGatherFormatPropertiesAMD const & rhs) const
```

AST · строки 184994–185001

```
184996 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
184997   Возвращает this->reflect() == rhs.reflect()
184998   Ветка препроцессора — # else
184999     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( supportsTextureGatherLODBiasAMD == rhs.supportsTextureGatherLODBiasAMD )
```

<a id="sym-1978421"></a>

## VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185003 · function

```
bool VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD::operator !=(TextureLODGatherFormatPropertiesAMD const & rhs) const
```

AST · строки 185003–185006

```
185005 Возвращает !operator==( rhs )
```

<a id="sym-1978422"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::TileMemoryBindInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185038 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::TileMemoryBindInfoQCOM(DeviceMemory memory_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 185038–185042

```
185041 Пустое тело функции.
```

<a id="sym-1978423"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::TileMemoryBindInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185044 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::TileMemoryBindInfoQCOM(TileMemoryBindInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978424"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::TileMemoryBindInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185046 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::TileMemoryBindInfoQCOM(VkTileMemoryBindInfoQCOM const & rhs)
```

AST · строки 185046–185049

```
185047 Инициализирует — : TileMemoryBindInfoQCOM( *reinterpret_cast<TileMemoryBindInfoQCOM const *>( &rhs ) )
185048 Пустое тело функции.
```

<a id="sym-1978425"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185051 · prototype

```
TileMemoryBindInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator =(TileMemoryBindInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978426"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185054 · function

```
TileMemoryBindInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator =(VkTileMemoryBindInfoQCOM const & rhs)
```

Границы Ctags · строки 185054–185058

```
185056 Записывает в *this значение *reinterpret_cast<TileMemoryBindInfoQCOM const *>( &rhs )
185057 Возвращает *this
```

<a id="sym-1978427"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185061 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryBindInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 185061–185065

```
185063 Записывает в pNext значение pNext_
185064 Возвращает *this
```

<a id="sym-1978428"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185067 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryBindInfoQCOM && VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 185067–185071

```
185069 Записывает в pNext значение pNext_
185070 Возвращает std::move( *this )
```

<a id="sym-1978429"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185073 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryBindInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 185073–185077

```
185075 Записывает в memory значение memory_
185076 Возвращает *this
```

<a id="sym-1978430"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185079 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryBindInfoQCOM && VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 185079–185083

```
185081 Записывает в memory значение memory_
185082 Возвращает std::move( *this )
```

<a id="sym-1978431"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185086 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM const&() const
```

Границы Ctags · строки 185086–185089

```
185088 Возвращает *reinterpret_cast<const VkTileMemoryBindInfoQCOM *>( this )
```

<a id="sym-1978432"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185091 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM&()
```

Границы Ctags · строки 185091–185094

```
185093 Возвращает *reinterpret_cast<VkTileMemoryBindInfoQCOM *>( this )
```

<a id="sym-1978433"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185096 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM const*() const
```

Границы Ctags · строки 185096–185099

```
185098 Возвращает reinterpret_cast<const VkTileMemoryBindInfoQCOM *>( this )
```

<a id="sym-1978434"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185101 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator VkTileMemoryBindInfoQCOM*()
```

Границы Ctags · строки 185101–185104

```
185103 Возвращает reinterpret_cast<VkTileMemoryBindInfoQCOM *>( this )
```

<a id="sym-1978435"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185107 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &> VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185107–185110

```
185109 Возвращает std::tie( sType, pNext, memory )
```

<a id="sym-1978436"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185114 · prototype

```
auto VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator <=>(TileMemoryBindInfoQCOM const &) const
```

Явное объявление · строки 185114–185114

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978437"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185116 · function

```
bool VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator ==(TileMemoryBindInfoQCOM const & rhs) const
```

AST · строки 185116–185123

```
185118 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
185119   Возвращает this->reflect() == rhs.reflect()
185120   Ветка препроцессора — # else
185121     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory )
```

<a id="sym-1978438"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185125 · function

```
bool VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM::operator !=(TileMemoryBindInfoQCOM const & rhs) const
```

AST · строки 185125–185128

```
185127 Возвращает !operator==( rhs )
```

<a id="sym-1978439"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::TileMemoryRequirementsQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185160 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::TileMemoryRequirementsQCOM(DeviceSize size_={},DeviceSize alignment_={},void * pNext_=nullptr)
```

Границы Ctags · строки 185160–185165

```
185164 Пустое тело функции.
```

<a id="sym-1978440"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::TileMemoryRequirementsQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185167 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::TileMemoryRequirementsQCOM(TileMemoryRequirementsQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978441"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::TileMemoryRequirementsQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185169 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::TileMemoryRequirementsQCOM(VkTileMemoryRequirementsQCOM const & rhs)
```

AST · строки 185169–185172

```
185170 Инициализирует — : TileMemoryRequirementsQCOM( *reinterpret_cast<TileMemoryRequirementsQCOM const *>( &rhs ) )
185171 Пустое тело функции.
```

<a id="sym-1978442"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185174 · prototype

```
TileMemoryRequirementsQCOM & VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator =(TileMemoryRequirementsQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978443"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185177 · function

```
TileMemoryRequirementsQCOM & VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator =(VkTileMemoryRequirementsQCOM const & rhs)
```

Границы Ctags · строки 185177–185181

```
185179 Записывает в *this значение *reinterpret_cast<TileMemoryRequirementsQCOM const *>( &rhs )
185180 Возвращает *this
```

<a id="sym-1978444"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185184 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryRequirementsQCOM & VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 185184–185188

```
185186 Записывает в pNext значение pNext_
185187 Возвращает *this
```

<a id="sym-1978445"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185190 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryRequirementsQCOM && VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 185190–185194

```
185192 Записывает в pNext значение pNext_
185193 Возвращает std::move( *this )
```

<a id="sym-1978446"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185196 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryRequirementsQCOM & VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setSize(DeviceSize size_)
```

Границы Ctags · строки 185196–185200

```
185198 Записывает в size значение size_
185199 Возвращает *this
```

<a id="sym-1978447"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185202 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryRequirementsQCOM && VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setSize(DeviceSize size_)
```

Границы Ctags · строки 185202–185206

```
185204 Записывает в size значение size_
185205 Возвращает std::move( *this )
```

<a id="sym-1978448"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setAlignment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185208 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryRequirementsQCOM & VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setAlignment(DeviceSize alignment_)
```

Границы Ctags · строки 185208–185212

```
185210 Записывает в alignment значение alignment_
185211 Возвращает *this
```

<a id="sym-1978449"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setAlignment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185214 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemoryRequirementsQCOM && VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::setAlignment(DeviceSize alignment_)
```

Границы Ctags · строки 185214–185218

```
185216 Записывает в alignment значение alignment_
185217 Возвращает std::move( *this )
```

<a id="sym-1978450"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185221 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM const&() const
```

Границы Ctags · строки 185221–185224

```
185223 Возвращает *reinterpret_cast<const VkTileMemoryRequirementsQCOM *>( this )
```

<a id="sym-1978451"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185226 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM&()
```

Границы Ctags · строки 185226–185229

```
185228 Возвращает *reinterpret_cast<VkTileMemoryRequirementsQCOM *>( this )
```

<a id="sym-1978452"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185231 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM const*() const
```

Границы Ctags · строки 185231–185234

```
185233 Возвращает reinterpret_cast<const VkTileMemoryRequirementsQCOM *>( this )
```

<a id="sym-1978453"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185236 · function

```
VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator VkTileMemoryRequirementsQCOM*()
```

Границы Ctags · строки 185236–185239

```
185238 Возвращает reinterpret_cast<VkTileMemoryRequirementsQCOM *>( this )
```

<a id="sym-1978454"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185242 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, size, alignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185242–185245

```
185244 Возвращает std::tie( sType, pNext, size, alignment )
```

<a id="sym-1978455"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185249 · prototype

```
auto VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator <=>(TileMemoryRequirementsQCOM const &) const
```

Явное объявление · строки 185249–185249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978456"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185251 · function

```
bool VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator ==(TileMemoryRequirementsQCOM const & rhs) const
```

AST · строки 185251–185258

```
185253 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
185254   Возвращает this->reflect() == rhs.reflect()
185255   Ветка препроцессора — # else
185256     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( size == rhs.size ) && ( alignment == rhs.alignment )
```

<a id="sym-1978457"></a>

## VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185260 · function

```
bool VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM::operator !=(TileMemoryRequirementsQCOM const & rhs) const
```

AST · строки 185260–185263

```
185262 Возвращает !operator==( rhs )
```

<a id="sym-1978458"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::TileMemorySizeInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185296 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::TileMemorySizeInfoQCOM(DeviceSize size_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 185296–185300

```
185299 Пустое тело функции.
```

<a id="sym-1978459"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::TileMemorySizeInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185302 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::TileMemorySizeInfoQCOM(TileMemorySizeInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978460"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::TileMemorySizeInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185304 · function

```
VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::TileMemorySizeInfoQCOM(VkTileMemorySizeInfoQCOM const & rhs)
```

AST · строки 185304–185307

```
185305 Инициализирует — : TileMemorySizeInfoQCOM( *reinterpret_cast<TileMemorySizeInfoQCOM const *>( &rhs ) )
185306 Пустое тело функции.
```

<a id="sym-1978461"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185309 · prototype

```
TileMemorySizeInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator =(TileMemorySizeInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978462"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185312 · function

```
TileMemorySizeInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator =(VkTileMemorySizeInfoQCOM const & rhs)
```

Границы Ctags · строки 185312–185316

```
185314 Записывает в *this значение *reinterpret_cast<TileMemorySizeInfoQCOM const *>( &rhs )
185315 Возвращает *this
```

<a id="sym-1978463"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185319 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemorySizeInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 185319–185323

```
185321 Записывает в pNext значение pNext_
185322 Возвращает *this
```

<a id="sym-1978464"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185325 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemorySizeInfoQCOM && VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 185325–185329

```
185327 Записывает в pNext значение pNext_
185328 Возвращает std::move( *this )
```

<a id="sym-1978465"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185331 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemorySizeInfoQCOM & VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setSize(DeviceSize size_)
```

Границы Ctags · строки 185331–185335

```
185333 Записывает в size значение size_
185334 Возвращает *this
```

<a id="sym-1978466"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185337 · function

```
VULKAN_HPP_CONSTEXPR_14 TileMemorySizeInfoQCOM && VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::setSize(DeviceSize size_)
```

Границы Ctags · строки 185337–185341

```
185339 Записывает в size значение size_
185340 Возвращает std::move( *this )
```

<a id="sym-1978467"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185344 · function

```
VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM const&() const
```

Границы Ctags · строки 185344–185347

```
185346 Возвращает *reinterpret_cast<const VkTileMemorySizeInfoQCOM *>( this )
```

<a id="sym-1978468"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185349 · function

```
VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM&()
```

Границы Ctags · строки 185349–185352

```
185351 Возвращает *reinterpret_cast<VkTileMemorySizeInfoQCOM *>( this )
```

<a id="sym-1978469"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185354 · function

```
VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM const*() const
```

Границы Ctags · строки 185354–185357

```
185356 Возвращает reinterpret_cast<const VkTileMemorySizeInfoQCOM *>( this )
```

<a id="sym-1978470"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185359 · function

```
VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator VkTileMemorySizeInfoQCOM*()
```

Границы Ctags · строки 185359–185362

```
185361 Возвращает reinterpret_cast<VkTileMemorySizeInfoQCOM *>( this )
```

<a id="sym-1978471"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185365 · function

```
std::tuple<StructureType const &,const void * const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185365–185368

```
185367 Возвращает std::tie( sType, pNext, size )
```

<a id="sym-1978472"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185372 · prototype

```
auto VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator <=>(TileMemorySizeInfoQCOM const &) const
```

Явное объявление · строки 185372–185372

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978473"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185374 · function

```
bool VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator ==(TileMemorySizeInfoQCOM const & rhs) const
```

AST · строки 185374–185381

```
185376 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
185377   Возвращает this->reflect() == rhs.reflect()
185378   Ветка препроцессора — # else
185379     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( size == rhs.size )
```

<a id="sym-1978474"></a>

## VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185383 · function

```
bool VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM::operator !=(TileMemorySizeInfoQCOM const & rhs) const
```

AST · строки 185383–185386

```
185385 Возвращает !operator==( rhs )
```

<a id="sym-1978475"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::TilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185419 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::TilePropertiesQCOM(Extent3D tileSize_={},Extent2D apronSize_={},Offset2D origin_={},void * pNext_=nullptr)
```

AST · строки 185419–185425

```
185420 Инициализирует — : pNext{ pNext_ } , tileSize{ tileSize_ } , apronSize{ apronSize_ } , origin{ origin_ }
185424 Пустое тело функции.
```

<a id="sym-1978476"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::TilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185427 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::TilePropertiesQCOM(TilePropertiesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978477"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::TilePropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185429 · function

```
VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::TilePropertiesQCOM(VkTilePropertiesQCOM const & rhs)
```

AST · строки 185429–185429

```
185429 Инициализирует — : TilePropertiesQCOM( *reinterpret_cast<TilePropertiesQCOM const *>( &rhs ) )
185429 Пустое тело функции.
```

<a id="sym-1978478"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185431 · prototype

```
TilePropertiesQCOM & VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator =(TilePropertiesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978479"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185434 · function

```
TilePropertiesQCOM & VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator =(VkTilePropertiesQCOM const & rhs)
```

Границы Ctags · строки 185434–185438

```
185436 Записывает в *this значение *reinterpret_cast<TilePropertiesQCOM const *>( &rhs )
185437 Возвращает *this
```

<a id="sym-1978480"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185441 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM & VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 185441–185445

```
185443 Записывает в pNext значение pNext_
185444 Возвращает *this
```

<a id="sym-1978481"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185447 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM && VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 185447–185451

```
185449 Записывает в pNext значение pNext_
185450 Возвращает std::move( *this )
```

<a id="sym-1978482"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setTileSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185453 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM & VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setTileSize(Extent3D const & tileSize_)
```

Границы Ctags · строки 185453–185457

```
185455 Записывает в tileSize значение tileSize_
185456 Возвращает *this
```

<a id="sym-1978483"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setTileSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185459 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM && VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setTileSize(Extent3D const & tileSize_)
```

Границы Ctags · строки 185459–185463

```
185461 Записывает в tileSize значение tileSize_
185462 Возвращает std::move( *this )
```

<a id="sym-1978484"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setApronSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185465 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM & VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setApronSize(Extent2D const & apronSize_)
```

Границы Ctags · строки 185465–185469

```
185467 Записывает в apronSize значение apronSize_
185468 Возвращает *this
```

<a id="sym-1978485"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setApronSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185471 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM && VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setApronSize(Extent2D const & apronSize_)
```

Границы Ctags · строки 185471–185475

```
185473 Записывает в apronSize значение apronSize_
185474 Возвращает std::move( *this )
```

<a id="sym-1978486"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setOrigin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185477 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM & VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setOrigin(Offset2D const & origin_)
```

Границы Ctags · строки 185477–185481

```
185479 Записывает в origin значение origin_
185480 Возвращает *this
```

<a id="sym-1978487"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setOrigin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185483 · function

```
VULKAN_HPP_CONSTEXPR_14 TilePropertiesQCOM && VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::setOrigin(Offset2D const & origin_)
```

Границы Ctags · строки 185483–185487

```
185485 Записывает в origin значение origin_
185486 Возвращает std::move( *this )
```

<a id="sym-1978488"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185490 · function

```
VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM const&() const
```

Границы Ctags · строки 185490–185493

```
185492 Возвращает *reinterpret_cast<const VkTilePropertiesQCOM *>( this )
```

<a id="sym-1978489"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185495 · function

```
VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM&()
```

Границы Ctags · строки 185495–185498

```
185497 Возвращает *reinterpret_cast<VkTilePropertiesQCOM *>( this )
```

<a id="sym-1978490"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185500 · function

```
VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM const*() const
```

Границы Ctags · строки 185500–185503

```
185502 Возвращает reinterpret_cast<const VkTilePropertiesQCOM *>( this )
```

<a id="sym-1978491"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185505 · function

```
VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator VkTilePropertiesQCOM*()
```

Границы Ctags · строки 185505–185508

```
185507 Возвращает reinterpret_cast<VkTilePropertiesQCOM *>( this )
```

<a id="sym-1978492"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185511 · function

```
std::tuple<StructureType const &,void * const &,Extent3D const &,Extent2D const &,Offset2D const &> VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tileSize, apronSize, origin . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185511–185514

```
185513 Возвращает std::tie( sType, pNext, tileSize, apronSize, origin )
```

<a id="sym-1978493"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185518 · prototype

```
auto VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator <=>(TilePropertiesQCOM const &) const
```

Явное объявление · строки 185518–185518

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978494"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185520 · function

```
bool VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator ==(TilePropertiesQCOM const & rhs) const
```

AST · строки 185520–185527

```
185522 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
185523   Возвращает this->reflect() == rhs.reflect()
185524   Ветка препроцессора — # else
185525     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tileSize == rhs.tileSize ) && ( apronSize == rhs.apronSize ) && ( origin == rhs.origin )
```

<a id="sym-1978495"></a>

## VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185529 · function

```
bool VULKAN_HPP_NAMESPACE::TilePropertiesQCOM::operator !=(TilePropertiesQCOM const & rhs) const
```

AST · строки 185529–185532

```
185531 Возвращает !operator==( rhs )
```

<a id="sym-1978496"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185566 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo(uint32_t waitSemaphoreValueCount_={},const uint64_t * pWaitSemaphoreValues_={},uint32_t signalSemaphoreValueCount_={},const uint64_t * pSignalSemaphoreValues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 185566–185577

```
185576 Пустое тело функции.
```

<a id="sym-1978497"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185579 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo(TimelineSemaphoreSubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978498"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185581 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo(VkTimelineSemaphoreSubmitInfo const & rhs)
```

AST · строки 185581–185584

```
185582 Инициализирует — : TimelineSemaphoreSubmitInfo( *reinterpret_cast<TimelineSemaphoreSubmitInfo const *>( &rhs ) )
185583 Пустое тело функции.
```

<a id="sym-1978499"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185587 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::TimelineSemaphoreSubmitInfo(ArrayProxyNoTemporaries<const uint64_t> const & waitSemaphoreValues_,ArrayProxyNoTemporaries<const uint64_t> const & signalSemaphoreValues_={},const void * pNext_=nullptr)
```

AST · строки 185587–185596

```
185590 Инициализирует — : pNext( pNext_ ) , waitSemaphoreValueCount( static_cast<uint32_t>( waitSemaphoreValues_.size() ) ) , pWaitSemaphoreValues( waitSemaphoreValues_.data() ) , signalSemaphoreValueCount( static_cast<uint32_t>( signalSemaphoreValues_.size() ) ) , pSignalSemaphoreValues( signalSemaphoreValues_.data() )
185595 Пустое тело функции.
```

<a id="sym-1978500"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185599 · prototype

```
TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator =(TimelineSemaphoreSubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978501"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185602 · function

```
TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator =(VkTimelineSemaphoreSubmitInfo const & rhs)
```

Границы Ctags · строки 185602–185606

```
185604 Записывает в *this значение *reinterpret_cast<TimelineSemaphoreSubmitInfo const *>( &rhs )
185605 Возвращает *this
```

<a id="sym-1978502"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185609 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 185609–185613

```
185611 Записывает в pNext значение pNext_
185612 Возвращает *this
```

<a id="sym-1978503"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185615 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 185615–185619

```
185617 Записывает в pNext значение pNext_
185618 Возвращает std::move( *this )
```

<a id="sym-1978504"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setWaitSemaphoreValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185621 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setWaitSemaphoreValueCount(uint32_t waitSemaphoreValueCount_)
```

Границы Ctags · строки 185621–185625

```
185623 Записывает в waitSemaphoreValueCount значение waitSemaphoreValueCount_
185624 Возвращает *this
```

<a id="sym-1978505"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setWaitSemaphoreValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185627 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setWaitSemaphoreValueCount(uint32_t waitSemaphoreValueCount_)
```

Границы Ctags · строки 185627–185631

```
185629 Записывает в waitSemaphoreValueCount значение waitSemaphoreValueCount_
185630 Возвращает std::move( *this )
```

<a id="sym-1978506"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPWaitSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185633 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPWaitSemaphoreValues(const uint64_t * pWaitSemaphoreValues_)
```

Границы Ctags · строки 185633–185637

```
185635 Записывает в pWaitSemaphoreValues значение pWaitSemaphoreValues_
185636 Возвращает *this
```

<a id="sym-1978507"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPWaitSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185639 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPWaitSemaphoreValues(const uint64_t * pWaitSemaphoreValues_)
```

Границы Ctags · строки 185639–185643

```
185641 Записывает в pWaitSemaphoreValues значение pWaitSemaphoreValues_
185642 Возвращает std::move( *this )
```

<a id="sym-1978508"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setWaitSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185646 · function

```
TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setWaitSemaphoreValues(ArrayProxyNoTemporaries<const uint64_t> const & waitSemaphoreValues_)
```

Границы Ctags · строки 185646–185651

```
185648 Записывает в waitSemaphoreValueCount значение static_cast<uint32_t>( waitSemaphoreValues_.size() )
185649 Записывает в pWaitSemaphoreValues значение waitSemaphoreValues_.data()
185650 Возвращает *this
```

<a id="sym-1978509"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setSignalSemaphoreValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185654 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setSignalSemaphoreValueCount(uint32_t signalSemaphoreValueCount_)
```

Границы Ctags · строки 185654–185658

```
185656 Записывает в signalSemaphoreValueCount значение signalSemaphoreValueCount_
185657 Возвращает *this
```

<a id="sym-1978510"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setSignalSemaphoreValueCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185660 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setSignalSemaphoreValueCount(uint32_t signalSemaphoreValueCount_)
```

Границы Ctags · строки 185660–185664

```
185662 Записывает в signalSemaphoreValueCount значение signalSemaphoreValueCount_
185663 Возвращает std::move( *this )
```

<a id="sym-1978511"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPSignalSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185666 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPSignalSemaphoreValues(const uint64_t * pSignalSemaphoreValues_)
```

Границы Ctags · строки 185666–185670

```
185668 Записывает в pSignalSemaphoreValues значение pSignalSemaphoreValues_
185669 Возвращает *this
```

<a id="sym-1978512"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPSignalSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185672 · function

```
VULKAN_HPP_CONSTEXPR_14 TimelineSemaphoreSubmitInfo && VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setPSignalSemaphoreValues(const uint64_t * pSignalSemaphoreValues_)
```

Границы Ctags · строки 185672–185676

```
185674 Записывает в pSignalSemaphoreValues значение pSignalSemaphoreValues_
185675 Возвращает std::move( *this )
```

<a id="sym-1978513"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setSignalSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185679 · function

```
TimelineSemaphoreSubmitInfo & VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::setSignalSemaphoreValues(ArrayProxyNoTemporaries<const uint64_t> const & signalSemaphoreValues_)
```

Границы Ctags · строки 185679–185684

```
185681 Записывает в signalSemaphoreValueCount значение static_cast<uint32_t>( signalSemaphoreValues_.size() )
185682 Записывает в pSignalSemaphoreValues значение signalSemaphoreValues_.data()
185683 Возвращает *this
```

<a id="sym-1978514"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185688 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo const&() const
```

Границы Ctags · строки 185688–185691

```
185690 Возвращает *reinterpret_cast<const VkTimelineSemaphoreSubmitInfo *>( this )
```

<a id="sym-1978515"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185693 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo&()
```

Границы Ctags · строки 185693–185696

```
185695 Возвращает *reinterpret_cast<VkTimelineSemaphoreSubmitInfo *>( this )
```

<a id="sym-1978516"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185698 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo const*() const
```

Границы Ctags · строки 185698–185701

```
185700 Возвращает reinterpret_cast<const VkTimelineSemaphoreSubmitInfo *>( this )
```

<a id="sym-1978517"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185703 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator VkTimelineSemaphoreSubmitInfo*()
```

Границы Ctags · строки 185703–185706

```
185705 Возвращает reinterpret_cast<VkTimelineSemaphoreSubmitInfo *>( this )
```

<a id="sym-1978518"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185710 · function

```
VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, waitSemaphoreValueCount, pWaitSemaphoreValues, signalSemaphoreValueCount, pSignalSemaphoreValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185710–185713

```
185712 Возвращает std::tie( sType, pNext, waitSemaphoreValueCount, pWaitSemaphoreValues, signalSemaphoreValueCount, pSignalSemaphoreValues )
```

<a id="sym-1978519"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185717 · prototype

```
auto VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator <=>(TimelineSemaphoreSubmitInfo const &) const
```

Явное объявление · строки 185717–185717

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978520"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185719 · function

```
bool VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator ==(TimelineSemaphoreSubmitInfo const & rhs) const
```

AST · строки 185719–185728

```
185721 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
185722   Возвращает this->reflect() == rhs.reflect()
185723   Ветка препроцессора — # else
185724     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( waitSemaphoreValueCount == rhs.waitSemaphoreValueCount ) && ( pWaitSemaphoreValues == rhs.pWaitSemaphoreValues ) && ( signalSemaphoreValueCount == rhs.signalSemaphoreValueCount ) && ( pSignalSemaphoreValues == rhs.pSignalSemaphoreValues )
```

<a id="sym-1978521"></a>

## VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185730 · function

```
bool VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo::operator !=(TimelineSemaphoreSubmitInfo const & rhs) const
```

AST · строки 185730–185733

```
185732 Возвращает !operator==( rhs )
```

<a id="sym-1978522"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::TraceRaysIndirectCommand2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185767 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::TraceRaysIndirectCommand2KHR(DeviceAddress raygenShaderRecordAddress_={},DeviceSize raygenShaderRecordSize_={},DeviceAddress missShaderBindingTableAddress_={},DeviceSize missShaderBindingTableSize_={},DeviceSize missShaderBindingTableStride_={},DeviceAddress hitShaderBindingTableAddress_={},DeviceSize hitShaderBindingTableSize_={},DeviceSize hitShaderBindingTableStride_={},DeviceAddress callableShaderBindingTableAddress_={},DeviceSize callableShaderBindingTableSize_={},DeviceSize callableShaderBindingTableStride_={},uint32_t width_={},uint32_t height_={},uint32_t depth_={} )
```

Границы Ctags · строки 185767–185796

```
185795 Пустое тело функции.
```

<a id="sym-1978523"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::TraceRaysIndirectCommand2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185798 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::TraceRaysIndirectCommand2KHR(TraceRaysIndirectCommand2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978524"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::TraceRaysIndirectCommand2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185800 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::TraceRaysIndirectCommand2KHR(VkTraceRaysIndirectCommand2KHR const & rhs)
```

AST · строки 185800–185803

```
185801 Инициализирует — : TraceRaysIndirectCommand2KHR( *reinterpret_cast<TraceRaysIndirectCommand2KHR const *>( &rhs ) )
185802 Пустое тело функции.
```

<a id="sym-1978525"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185805 · prototype

```
TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator =(TraceRaysIndirectCommand2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978526"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185808 · function

```
TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator =(VkTraceRaysIndirectCommand2KHR const & rhs)
```

Границы Ctags · строки 185808–185812

```
185810 Записывает в *this значение *reinterpret_cast<TraceRaysIndirectCommand2KHR const *>( &rhs )
185811 Возвращает *this
```

<a id="sym-1978527"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185815 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordAddress(DeviceAddress raygenShaderRecordAddress_)
```

Границы Ctags · строки 185815–185819

```
185817 Записывает в raygenShaderRecordAddress значение raygenShaderRecordAddress_
185818 Возвращает *this
```

<a id="sym-1978528"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185821 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordAddress(DeviceAddress raygenShaderRecordAddress_)
```

Границы Ctags · строки 185821–185825

```
185823 Записывает в raygenShaderRecordAddress значение raygenShaderRecordAddress_
185824 Возвращает std::move( *this )
```

<a id="sym-1978529"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185827 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordSize(DeviceSize raygenShaderRecordSize_)
```

Границы Ctags · строки 185827–185831

```
185829 Записывает в raygenShaderRecordSize значение raygenShaderRecordSize_
185830 Возвращает *this
```

<a id="sym-1978530"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185833 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setRaygenShaderRecordSize(DeviceSize raygenShaderRecordSize_)
```

Границы Ctags · строки 185833–185837

```
185835 Записывает в raygenShaderRecordSize значение raygenShaderRecordSize_
185836 Возвращает std::move( *this )
```

<a id="sym-1978531"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185839 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableAddress(DeviceAddress missShaderBindingTableAddress_)
```

Границы Ctags · строки 185839–185844

```
185842 Записывает в missShaderBindingTableAddress значение missShaderBindingTableAddress_
185843 Возвращает *this
```

<a id="sym-1978532"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185846 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableAddress(DeviceAddress missShaderBindingTableAddress_)
```

Границы Ctags · строки 185846–185851

```
185849 Записывает в missShaderBindingTableAddress значение missShaderBindingTableAddress_
185850 Возвращает std::move( *this )
```

<a id="sym-1978533"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185853 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableSize(DeviceSize missShaderBindingTableSize_)
```

Границы Ctags · строки 185853–185857

```
185855 Записывает в missShaderBindingTableSize значение missShaderBindingTableSize_
185856 Возвращает *this
```

<a id="sym-1978534"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185859 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableSize(DeviceSize missShaderBindingTableSize_)
```

Границы Ctags · строки 185859–185863

```
185861 Записывает в missShaderBindingTableSize значение missShaderBindingTableSize_
185862 Возвращает std::move( *this )
```

<a id="sym-1978535"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185865 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableStride(DeviceSize missShaderBindingTableStride_)
```

Границы Ctags · строки 185865–185869

```
185867 Записывает в missShaderBindingTableStride значение missShaderBindingTableStride_
185868 Возвращает *this
```

<a id="sym-1978536"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185871 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setMissShaderBindingTableStride(DeviceSize missShaderBindingTableStride_)
```

Границы Ctags · строки 185871–185875

```
185873 Записывает в missShaderBindingTableStride значение missShaderBindingTableStride_
185874 Возвращает std::move( *this )
```

<a id="sym-1978537"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185877 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableAddress(DeviceAddress hitShaderBindingTableAddress_)
```

Границы Ctags · строки 185877–185881

```
185879 Записывает в hitShaderBindingTableAddress значение hitShaderBindingTableAddress_
185880 Возвращает *this
```

<a id="sym-1978538"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185883 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableAddress(DeviceAddress hitShaderBindingTableAddress_)
```

Границы Ctags · строки 185883–185888

```
185886 Записывает в hitShaderBindingTableAddress значение hitShaderBindingTableAddress_
185887 Возвращает std::move( *this )
```

<a id="sym-1978539"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185890 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableSize(DeviceSize hitShaderBindingTableSize_)
```

Границы Ctags · строки 185890–185894

```
185892 Записывает в hitShaderBindingTableSize значение hitShaderBindingTableSize_
185893 Возвращает *this
```

<a id="sym-1978540"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185896 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableSize(DeviceSize hitShaderBindingTableSize_)
```

Границы Ctags · строки 185896–185900

```
185898 Записывает в hitShaderBindingTableSize значение hitShaderBindingTableSize_
185899 Возвращает std::move( *this )
```

<a id="sym-1978541"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185902 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableStride(DeviceSize hitShaderBindingTableStride_)
```

Границы Ctags · строки 185902–185906

```
185904 Записывает в hitShaderBindingTableStride значение hitShaderBindingTableStride_
185905 Возвращает *this
```

<a id="sym-1978542"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185908 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHitShaderBindingTableStride(DeviceSize hitShaderBindingTableStride_)
```

Границы Ctags · строки 185908–185912

```
185910 Записывает в hitShaderBindingTableStride значение hitShaderBindingTableStride_
185911 Возвращает std::move( *this )
```

<a id="sym-1978543"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185914 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableAddress(DeviceAddress callableShaderBindingTableAddress_)
```

Границы Ctags · строки 185914–185919

```
185917 Записывает в callableShaderBindingTableAddress значение callableShaderBindingTableAddress_
185918 Возвращает *this
```

<a id="sym-1978544"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185921 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableAddress(DeviceAddress callableShaderBindingTableAddress_)
```

Границы Ctags · строки 185921–185926

```
185924 Записывает в callableShaderBindingTableAddress значение callableShaderBindingTableAddress_
185925 Возвращает std::move( *this )
```

<a id="sym-1978545"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185928 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableSize(DeviceSize callableShaderBindingTableSize_)
```

Границы Ctags · строки 185928–185932

```
185930 Записывает в callableShaderBindingTableSize значение callableShaderBindingTableSize_
185931 Возвращает *this
```

<a id="sym-1978546"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185934 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableSize(DeviceSize callableShaderBindingTableSize_)
```

Границы Ctags · строки 185934–185939

```
185937 Записывает в callableShaderBindingTableSize значение callableShaderBindingTableSize_
185938 Возвращает std::move( *this )
```

<a id="sym-1978547"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185941 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableStride(DeviceSize callableShaderBindingTableStride_)
```

Границы Ctags · строки 185941–185946

```
185944 Записывает в callableShaderBindingTableStride значение callableShaderBindingTableStride_
185945 Возвращает *this
```

<a id="sym-1978548"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185948 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setCallableShaderBindingTableStride(DeviceSize callableShaderBindingTableStride_)
```

Границы Ctags · строки 185948–185953

```
185951 Записывает в callableShaderBindingTableStride значение callableShaderBindingTableStride_
185952 Возвращает std::move( *this )
```

<a id="sym-1978549"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185955 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setWidth(uint32_t width_)
```

Границы Ctags · строки 185955–185959

```
185957 Записывает в width значение width_
185958 Возвращает *this
```

<a id="sym-1978550"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185961 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setWidth(uint32_t width_)
```

Границы Ctags · строки 185961–185965

```
185963 Записывает в width значение width_
185964 Возвращает std::move( *this )
```

<a id="sym-1978551"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185967 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHeight(uint32_t height_)
```

Границы Ctags · строки 185967–185971

```
185969 Записывает в height значение height_
185970 Возвращает *this
```

<a id="sym-1978552"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185973 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setHeight(uint32_t height_)
```

Границы Ctags · строки 185973–185977

```
185975 Записывает в height значение height_
185976 Возвращает std::move( *this )
```

<a id="sym-1978553"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185979 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setDepth(uint32_t depth_)
```

Границы Ctags · строки 185979–185983

```
185981 Записывает в depth значение depth_
185982 Возвращает *this
```

<a id="sym-1978554"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185985 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommand2KHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::setDepth(uint32_t depth_)
```

Границы Ctags · строки 185985–185989

```
185987 Записывает в depth значение depth_
185988 Возвращает std::move( *this )
```

<a id="sym-1978555"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185992 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR const&() const
```

Границы Ctags · строки 185992–185995

```
185994 Возвращает *reinterpret_cast<const VkTraceRaysIndirectCommand2KHR *>( this )
```

<a id="sym-1978556"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 185997 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR&()
```

Границы Ctags · строки 185997–186000

```
185999 Возвращает *reinterpret_cast<VkTraceRaysIndirectCommand2KHR *>( this )
```

<a id="sym-1978557"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186002 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR const*() const
```

Границы Ctags · строки 186002–186005

```
186004 Возвращает reinterpret_cast<const VkTraceRaysIndirectCommand2KHR *>( this )
```

<a id="sym-1978558"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186007 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator VkTraceRaysIndirectCommand2KHR*()
```

Границы Ctags · строки 186007–186010

```
186009 Возвращает reinterpret_cast<VkTraceRaysIndirectCommand2KHR *>( this )
```

<a id="sym-1978559"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186027 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  raygenShaderRecordAddress, raygenShaderRecordSize, missShaderBindingTableAddress, missShaderBindingTableSize, missShaderBindingTableStride, hitShaderBindingTableAddress, hitShaderBindingTableSize, hitShaderBindingTableStride, callableShaderBindingTableAddress, callableShaderBindingTableSize, callableShaderBindingTableStride, width, height, depth . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186027–186043

```
186029 Возвращает std::tie( raygenShaderRecordAddress, raygenShaderRecordSize, missShaderBindingTableAddress, missShaderBindingTableSize, missShaderBindingTableStride, hitShaderBindingTableAddress, hitShaderBindingTableSize, hitShaderBindingTableStride, callableShaderBindingTableAddress, callableShaderBindingTableSize, callableShaderBindingTableStride, width, height, depth )
```

<a id="sym-1978560"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186047 · prototype

```
auto VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator <=>(TraceRaysIndirectCommand2KHR const &) const
```

Явное объявление · строки 186047–186047

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978561"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186049 · function

```
bool VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator ==(TraceRaysIndirectCommand2KHR const & rhs) const
```

AST · строки 186049–186063

```
186051 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
186052   Возвращает this->reflect() == rhs.reflect()
186053   Ветка препроцессора — # else
186054     Возвращает ( raygenShaderRecordAddress == rhs.raygenShaderRecordAddress ) && ( raygenShaderRecordSize == rhs.raygenShaderRecordSize ) && ( missShaderBindingTableAddress == rhs.missShaderBindingTableAddress ) && ( missShaderBindingTableSize == rhs.missShaderBindingTableSize ) && ( missShaderBindingTableStride == rhs.missShaderBindingTableStride ) && ( hitShaderBindingTableAddress == rhs.hitShaderBindingTableAddress ) && ( hitShaderBindingTableSize == rhs.hitShaderBindingTableSize ) && ( hitShaderBindingTableStride == rhs.hitShaderBindingTableStride ) && ( callableShaderBindingTableAddress == rhs.callableShaderBindingTableAddress ) && ( callableShaderBindingTableSize == rhs.callableShaderBindingTableSize ) && ( callableShaderBindingTableStride == rhs.callableShaderBindingTableStride ) && ( width == rhs.width ) && ( height == rhs.height ) && ( depth == rhs.depth )
```

<a id="sym-1978562"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186065 · function

```
bool VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR::operator !=(TraceRaysIndirectCommand2KHR const & rhs) const
```

AST · строки 186065–186068

```
186067 Возвращает !operator==( rhs )
```

<a id="sym-1978563"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186102 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR(uint32_t width_={},uint32_t height_={},uint32_t depth_={} )
```

Границы Ctags · строки 186102–186107

```
186106 Пустое тело функции.
```

<a id="sym-1978564"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186109 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR(TraceRaysIndirectCommandKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978565"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186111 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR(VkTraceRaysIndirectCommandKHR const & rhs)
```

AST · строки 186111–186114

```
186112 Инициализирует — : TraceRaysIndirectCommandKHR( *reinterpret_cast<TraceRaysIndirectCommandKHR const *>( &rhs ) )
186113 Пустое тело функции.
```

<a id="sym-1978566"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186116 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::TraceRaysIndirectCommandKHR(Extent2D const & extent2D,uint32_t depth_={} )
```

AST · строки 186116–186119

```
186117 Инициализирует — : width( extent2D.width ), height( extent2D.height ), depth( depth_ )
186118 Пустое тело функции.
```

<a id="sym-1978567"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186121 · prototype

```
TraceRaysIndirectCommandKHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator =(TraceRaysIndirectCommandKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978568"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186124 · function

```
TraceRaysIndirectCommandKHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator =(VkTraceRaysIndirectCommandKHR const & rhs)
```

Границы Ctags · строки 186124–186128

```
186126 Записывает в *this значение *reinterpret_cast<TraceRaysIndirectCommandKHR const *>( &rhs )
186127 Возвращает *this
```

<a id="sym-1978569"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186131 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommandKHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setWidth(uint32_t width_)
```

Границы Ctags · строки 186131–186135

```
186133 Записывает в width значение width_
186134 Возвращает *this
```

<a id="sym-1978570"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186137 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommandKHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setWidth(uint32_t width_)
```

Границы Ctags · строки 186137–186141

```
186139 Записывает в width значение width_
186140 Возвращает std::move( *this )
```

<a id="sym-1978571"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186143 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommandKHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setHeight(uint32_t height_)
```

Границы Ctags · строки 186143–186147

```
186145 Записывает в height значение height_
186146 Возвращает *this
```

<a id="sym-1978572"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186149 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommandKHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setHeight(uint32_t height_)
```

Границы Ctags · строки 186149–186153

```
186151 Записывает в height значение height_
186152 Возвращает std::move( *this )
```

<a id="sym-1978573"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186155 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommandKHR & VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setDepth(uint32_t depth_)
```

Границы Ctags · строки 186155–186159

```
186157 Записывает в depth значение depth_
186158 Возвращает *this
```

<a id="sym-1978574"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186161 · function

```
VULKAN_HPP_CONSTEXPR_14 TraceRaysIndirectCommandKHR && VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::setDepth(uint32_t depth_)
```

Границы Ctags · строки 186161–186165

```
186163 Записывает в depth значение depth_
186164 Возвращает std::move( *this )
```

<a id="sym-1978575"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186168 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR const&() const
```

Границы Ctags · строки 186168–186171

```
186170 Возвращает *reinterpret_cast<const VkTraceRaysIndirectCommandKHR *>( this )
```

<a id="sym-1978576"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186173 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR&()
```

Границы Ctags · строки 186173–186176

```
186175 Возвращает *reinterpret_cast<VkTraceRaysIndirectCommandKHR *>( this )
```

<a id="sym-1978577"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186178 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR const*() const
```

Границы Ctags · строки 186178–186181

```
186180 Возвращает reinterpret_cast<const VkTraceRaysIndirectCommandKHR *>( this )
```

<a id="sym-1978578"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186183 · function

```
VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator VkTraceRaysIndirectCommandKHR*()
```

Границы Ctags · строки 186183–186186

```
186185 Возвращает reinterpret_cast<VkTraceRaysIndirectCommandKHR *>( this )
```

<a id="sym-1978579"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186189 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::reflect() const
```

Возвращает результат std::tie с аргументами  width, height, depth . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186189–186192

```
186191 Возвращает std::tie( width, height, depth )
```

<a id="sym-1978580"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186196 · prototype

```
auto VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator <=>(TraceRaysIndirectCommandKHR const &) const
```

Явное объявление · строки 186196–186196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978581"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186198 · function

```
bool VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator ==(TraceRaysIndirectCommandKHR const & rhs) const
```

AST · строки 186198–186205

```
186200 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
186201   Возвращает this->reflect() == rhs.reflect()
186202   Ветка препроцессора — # else
186203     Возвращает ( width == rhs.width ) && ( height == rhs.height ) && ( depth == rhs.depth )
```

<a id="sym-1978582"></a>

## VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186207 · function

```
bool VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR::operator !=(TraceRaysIndirectCommandKHR const & rhs) const
```

AST · строки 186207–186210

```
186209 Возвращает !operator==( rhs )
```

<a id="sym-1978583"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186236 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT(ValidationCacheCreateFlagsEXT flags_={},size_t initialDataSize_={},const void * pInitialData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 186236–186245

```
186244 Пустое тело функции.
```

<a id="sym-1978584"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186247 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT(ValidationCacheCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978585"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186249 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT(VkValidationCacheCreateInfoEXT const & rhs)
```

AST · строки 186249–186252

```
186250 Инициализирует — : ValidationCacheCreateInfoEXT( *reinterpret_cast<ValidationCacheCreateInfoEXT const *>( &rhs ) )
186251 Пустое тело функции.
```

<a id="sym-1978586"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186256 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::ValidationCacheCreateInfoEXT(ValidationCacheCreateFlagsEXT flags_,ArrayProxyNoTemporaries<const T> const & initialData_,const void * pNext_=nullptr)
```

AST · строки 186256–186259

```
186257 Инициализирует — : pNext( pNext_ ), flags( flags_ ), initialDataSize( initialData_.size() * sizeof( T ) ), pInitialData( initialData_.data() )
186258 Пустое тело функции.
```

<a id="sym-1978587"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186262 · prototype

```
ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator =(ValidationCacheCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978588"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186265 · function

```
ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator =(VkValidationCacheCreateInfoEXT const & rhs)
```

Границы Ctags · строки 186265–186269

```
186267 Записывает в *this значение *reinterpret_cast<ValidationCacheCreateInfoEXT const *>( &rhs )
186268 Возвращает *this
```

<a id="sym-1978589"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186272 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 186272–186276

```
186274 Записывает в pNext значение pNext_
186275 Возвращает *this
```

<a id="sym-1978590"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186278 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT && VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 186278–186282

```
186280 Записывает в pNext значение pNext_
186281 Возвращает std::move( *this )
```

<a id="sym-1978591"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186284 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setFlags(ValidationCacheCreateFlagsEXT flags_)
```

Границы Ctags · строки 186284–186288

```
186286 Записывает в flags значение flags_
186287 Возвращает *this
```

<a id="sym-1978592"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186290 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT && VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setFlags(ValidationCacheCreateFlagsEXT flags_)
```

Границы Ctags · строки 186290–186294

```
186292 Записывает в flags значение flags_
186293 Возвращает std::move( *this )
```

<a id="sym-1978593"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setInitialDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186296 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setInitialDataSize(size_t initialDataSize_)
```

Границы Ctags · строки 186296–186300

```
186298 Записывает в initialDataSize значение initialDataSize_
186299 Возвращает *this
```

<a id="sym-1978594"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setInitialDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186302 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT && VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setInitialDataSize(size_t initialDataSize_)
```

Границы Ctags · строки 186302–186306

```
186304 Записывает в initialDataSize значение initialDataSize_
186305 Возвращает std::move( *this )
```

<a id="sym-1978595"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPInitialData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186308 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPInitialData(const void * pInitialData_)
```

Границы Ctags · строки 186308–186312

```
186310 Записывает в pInitialData значение pInitialData_
186311 Возвращает *this
```

<a id="sym-1978596"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPInitialData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186314 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationCacheCreateInfoEXT && VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setPInitialData(const void * pInitialData_)
```

Границы Ctags · строки 186314–186318

```
186316 Записывает в pInitialData значение pInitialData_
186317 Возвращает std::move( *this )
```

<a id="sym-1978597"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setInitialData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186322 · function

```
ValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::setInitialData(ArrayProxyNoTemporaries<const T> const & initialData_)
```

Границы Ctags · строки 186322–186327

```
186324 Записывает в initialDataSize значение initialData_.size() * sizeof( T )
186325 Записывает в pInitialData значение initialData_.data()
186326 Возвращает *this
```

<a id="sym-1978598"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186331 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT const&() const
```

Границы Ctags · строки 186331–186334

```
186333 Возвращает *reinterpret_cast<const VkValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1978599"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186336 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT&()
```

Границы Ctags · строки 186336–186339

```
186338 Возвращает *reinterpret_cast<VkValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1978600"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186341 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT const*() const
```

Границы Ctags · строки 186341–186344

```
186343 Возвращает reinterpret_cast<const VkValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1978601"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186346 · function

```
VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator VkValidationCacheCreateInfoEXT*()
```

Границы Ctags · строки 186346–186349

```
186348 Возвращает reinterpret_cast<VkValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1978602"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186353 · function

```
std::tuple<StructureType const &,const void * const &,ValidationCacheCreateFlagsEXT const &,size_t const &,const void * const &> VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, initialDataSize, pInitialData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186353–186356

```
186355 Возвращает std::tie( sType, pNext, flags, initialDataSize, pInitialData )
```

<a id="sym-1978603"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186360 · prototype

```
auto VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator <=>(ValidationCacheCreateInfoEXT const &) const
```

Явное объявление · строки 186360–186360

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978604"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186362 · function

```
bool VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator ==(ValidationCacheCreateInfoEXT const & rhs) const
```

AST · строки 186362–186370

```
186364 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
186365   Возвращает this->reflect() == rhs.reflect()
186366   Ветка препроцессора — # else
186367     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( initialDataSize == rhs.initialDataSize ) && ( pInitialData == rhs.pInitialData )
```

<a id="sym-1978605"></a>

## VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186372 · function

```
bool VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT::operator !=(ValidationCacheCreateInfoEXT const & rhs) const
```

AST · строки 186372–186375

```
186374 Возвращает !operator==( rhs )
```

<a id="sym-1978606"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186409 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT(uint32_t enabledValidationFeatureCount_={},const ValidationFeatureEnableEXT * pEnabledValidationFeatures_={},uint32_t disabledValidationFeatureCount_={},const ValidationFeatureDisableEXT * pDisabledValidationFeatures_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 186409–186420

```
186419 Пустое тело функции.
```

<a id="sym-1978607"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186422 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT(ValidationFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978608"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186424 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT(VkValidationFeaturesEXT const & rhs)
```

AST · строки 186424–186427

```
186425 Инициализирует — : ValidationFeaturesEXT( *reinterpret_cast<ValidationFeaturesEXT const *>( &rhs ) )
186426 Пустое тело функции.
```

<a id="sym-1978609"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186430 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::ValidationFeaturesEXT(ArrayProxyNoTemporaries<const ValidationFeatureEnableEXT> const & enabledValidationFeatures_,ArrayProxyNoTemporaries<const ValidationFeatureDisableEXT> const & disabledValidationFeatures_={},const void * pNext_=nullptr)
```

AST · строки 186430–186439

```
186433 Инициализирует — : pNext( pNext_ ) , enabledValidationFeatureCount( static_cast<uint32_t>( enabledValidationFeatures_.size() ) ) , pEnabledValidationFeatures( enabledValidationFeatures_.data() ) , disabledValidationFeatureCount( static_cast<uint32_t>( disabledValidationFeatures_.size() ) ) , pDisabledValidationFeatures( disabledValidationFeatures_.data() )
186438 Пустое тело функции.
```

<a id="sym-1978610"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186442 · prototype

```
ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator =(ValidationFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978611"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186445 · function

```
ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator =(VkValidationFeaturesEXT const & rhs)
```

Границы Ctags · строки 186445–186449

```
186447 Записывает в *this значение *reinterpret_cast<ValidationFeaturesEXT const *>( &rhs )
186448 Возвращает *this
```

<a id="sym-1978612"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186452 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 186452–186456

```
186454 Записывает в pNext значение pNext_
186455 Возвращает *this
```

<a id="sym-1978613"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186458 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT && VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 186458–186462

```
186460 Записывает в pNext значение pNext_
186461 Возвращает std::move( *this )
```

<a id="sym-1978614"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setEnabledValidationFeatureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186464 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setEnabledValidationFeatureCount(uint32_t enabledValidationFeatureCount_)
```

Границы Ctags · строки 186464–186468

```
186466 Записывает в enabledValidationFeatureCount значение enabledValidationFeatureCount_
186467 Возвращает *this
```

<a id="sym-1978615"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setEnabledValidationFeatureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186470 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT && VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setEnabledValidationFeatureCount(uint32_t enabledValidationFeatureCount_)
```

Границы Ctags · строки 186470–186474

```
186472 Записывает в enabledValidationFeatureCount значение enabledValidationFeatureCount_
186473 Возвращает std::move( *this )
```

<a id="sym-1978616"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPEnabledValidationFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186476 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPEnabledValidationFeatures(const ValidationFeatureEnableEXT * pEnabledValidationFeatures_)
```

Границы Ctags · строки 186476–186481

```
186479 Записывает в pEnabledValidationFeatures значение pEnabledValidationFeatures_
186480 Возвращает *this
```

<a id="sym-1978617"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPEnabledValidationFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186483 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT && VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPEnabledValidationFeatures(const ValidationFeatureEnableEXT * pEnabledValidationFeatures_)
```

Границы Ctags · строки 186483–186488

```
186486 Записывает в pEnabledValidationFeatures значение pEnabledValidationFeatures_
186487 Возвращает std::move( *this )
```

<a id="sym-1978618"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setEnabledValidationFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186492 · function

```
ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setEnabledValidationFeatures(ArrayProxyNoTemporaries<const ValidationFeatureEnableEXT> const & enabledValidationFeatures_)
```

AST · строки 186492–186497

```
186494 Записывает в enabledValidationFeatureCount значение static_cast<uint32_t>( enabledValidationFeatures_.size() )
186495 Записывает в pEnabledValidationFeatures значение enabledValidationFeatures_.data()
186496 Возвращает *this
```

<a id="sym-1978619"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setDisabledValidationFeatureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186500 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setDisabledValidationFeatureCount(uint32_t disabledValidationFeatureCount_)
```

Границы Ctags · строки 186500–186504

```
186502 Записывает в disabledValidationFeatureCount значение disabledValidationFeatureCount_
186503 Возвращает *this
```

<a id="sym-1978620"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setDisabledValidationFeatureCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186506 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT && VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setDisabledValidationFeatureCount(uint32_t disabledValidationFeatureCount_)
```

Границы Ctags · строки 186506–186510

```
186508 Записывает в disabledValidationFeatureCount значение disabledValidationFeatureCount_
186509 Возвращает std::move( *this )
```

<a id="sym-1978621"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPDisabledValidationFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186512 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPDisabledValidationFeatures(const ValidationFeatureDisableEXT * pDisabledValidationFeatures_)
```

Границы Ctags · строки 186512–186517

```
186515 Записывает в pDisabledValidationFeatures значение pDisabledValidationFeatures_
186516 Возвращает *this
```

<a id="sym-1978622"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPDisabledValidationFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186519 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFeaturesEXT && VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setPDisabledValidationFeatures(const ValidationFeatureDisableEXT * pDisabledValidationFeatures_)
```

Границы Ctags · строки 186519–186524

```
186522 Записывает в pDisabledValidationFeatures значение pDisabledValidationFeatures_
186523 Возвращает std::move( *this )
```

<a id="sym-1978623"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setDisabledValidationFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186528 · function

```
ValidationFeaturesEXT & VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::setDisabledValidationFeatures(ArrayProxyNoTemporaries<const ValidationFeatureDisableEXT> const & disabledValidationFeatures_)
```

AST · строки 186528–186533

```
186530 Записывает в disabledValidationFeatureCount значение static_cast<uint32_t>( disabledValidationFeatures_.size() )
186531 Записывает в pDisabledValidationFeatures значение disabledValidationFeatures_.data()
186532 Возвращает *this
```

<a id="sym-1978624"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186537 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT const&() const
```

Границы Ctags · строки 186537–186540

```
186539 Возвращает *reinterpret_cast<const VkValidationFeaturesEXT *>( this )
```

<a id="sym-1978625"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186542 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT&()
```

Границы Ctags · строки 186542–186545

```
186544 Возвращает *reinterpret_cast<VkValidationFeaturesEXT *>( this )
```

<a id="sym-1978626"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186547 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT const*() const
```

Границы Ctags · строки 186547–186550

```
186549 Возвращает reinterpret_cast<const VkValidationFeaturesEXT *>( this )
```

<a id="sym-1978627"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186552 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator VkValidationFeaturesEXT*()
```

Границы Ctags · строки 186552–186555

```
186554 Возвращает reinterpret_cast<VkValidationFeaturesEXT *>( this )
```

<a id="sym-1978628"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186564 · function

```
VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, enabledValidationFeatureCount, pEnabledValidationFeatures, disabledValidationFeatureCount, pDisabledValidationFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186564–186567

```
186566 Возвращает std::tie( sType, pNext, enabledValidationFeatureCount, pEnabledValidationFeatures, disabledValidationFeatureCount, pDisabledValidationFeatures )
```

<a id="sym-1978629"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186571 · prototype

```
auto VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator <=>(ValidationFeaturesEXT const &) const
```

Явное объявление · строки 186571–186571

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978630"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186573 · function

```
bool VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator ==(ValidationFeaturesEXT const & rhs) const
```

AST · строки 186573–186582

```
186575 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
186576   Возвращает this->reflect() == rhs.reflect()
186577   Ветка препроцессора — # else
186578     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( enabledValidationFeatureCount == rhs.enabledValidationFeatureCount ) && ( pEnabledValidationFeatures == rhs.pEnabledValidationFeatures ) && ( disabledValidationFeatureCount == rhs.disabledValidationFeatureCount ) && ( pDisabledValidationFeatures == rhs.pDisabledValidationFeatures )
```

<a id="sym-1978631"></a>

## VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186584 · function

```
bool VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT::operator !=(ValidationFeaturesEXT const & rhs) const
```

AST · строки 186584–186587

```
186586 Возвращает !operator==( rhs )
```

<a id="sym-1978632"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186622 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT(uint32_t disabledValidationCheckCount_={},const ValidationCheckEXT * pDisabledValidationChecks_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 186622–186629

```
186628 Пустое тело функции.
```

<a id="sym-1978633"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186631 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT(ValidationFlagsEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978634"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186633 · function

```
VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT(VkValidationFlagsEXT const & rhs)
```

AST · строки 186633–186633

```
186633 Инициализирует — : ValidationFlagsEXT( *reinterpret_cast<ValidationFlagsEXT const *>( &rhs ) )
186633 Пустое тело функции.
```

<a id="sym-1978635"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186636 · function

```
VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::ValidationFlagsEXT(ArrayProxyNoTemporaries<const ValidationCheckEXT> const & disabledValidationChecks_,const void * pNext_=nullptr)
```

AST · строки 186636–186641

```
186637 Инициализирует — : pNext( pNext_ ) , disabledValidationCheckCount( static_cast<uint32_t>( disabledValidationChecks_.size() ) ) , pDisabledValidationChecks( disabledValidationChecks_.data() )
186640 Пустое тело функции.
```

<a id="sym-1978636"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186644 · prototype

```
ValidationFlagsEXT & VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator =(ValidationFlagsEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978637"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186647 · function

```
ValidationFlagsEXT & VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator =(VkValidationFlagsEXT const & rhs)
```

Границы Ctags · строки 186647–186651

```
186649 Записывает в *this значение *reinterpret_cast<ValidationFlagsEXT const *>( &rhs )
186650 Возвращает *this
```

<a id="sym-1978638"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186654 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFlagsEXT & VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 186654–186658

```
186656 Записывает в pNext значение pNext_
186657 Возвращает *this
```

<a id="sym-1978639"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186660 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFlagsEXT && VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 186660–186664

```
186662 Записывает в pNext значение pNext_
186663 Возвращает std::move( *this )
```

<a id="sym-1978640"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setDisabledValidationCheckCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186666 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFlagsEXT & VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setDisabledValidationCheckCount(uint32_t disabledValidationCheckCount_)
```

Границы Ctags · строки 186666–186670

```
186668 Записывает в disabledValidationCheckCount значение disabledValidationCheckCount_
186669 Возвращает *this
```

<a id="sym-1978641"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setDisabledValidationCheckCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186672 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFlagsEXT && VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setDisabledValidationCheckCount(uint32_t disabledValidationCheckCount_)
```

Границы Ctags · строки 186672–186676

```
186674 Записывает в disabledValidationCheckCount значение disabledValidationCheckCount_
186675 Возвращает std::move( *this )
```

<a id="sym-1978642"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPDisabledValidationChecks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186678 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFlagsEXT & VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPDisabledValidationChecks(const ValidationCheckEXT * pDisabledValidationChecks_)
```

Границы Ctags · строки 186678–186682

```
186680 Записывает в pDisabledValidationChecks значение pDisabledValidationChecks_
186681 Возвращает *this
```

<a id="sym-1978643"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPDisabledValidationChecks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186684 · function

```
VULKAN_HPP_CONSTEXPR_14 ValidationFlagsEXT && VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setPDisabledValidationChecks(const ValidationCheckEXT * pDisabledValidationChecks_)
```

Границы Ctags · строки 186684–186688

```
186686 Записывает в pDisabledValidationChecks значение pDisabledValidationChecks_
186687 Возвращает std::move( *this )
```

<a id="sym-1978644"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setDisabledValidationChecks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186691 · function

```
ValidationFlagsEXT & VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::setDisabledValidationChecks(ArrayProxyNoTemporaries<const ValidationCheckEXT> const & disabledValidationChecks_)
```

Границы Ctags · строки 186691–186696

```
186693 Записывает в disabledValidationCheckCount значение static_cast<uint32_t>( disabledValidationChecks_.size() )
186694 Записывает в pDisabledValidationChecks значение disabledValidationChecks_.data()
186695 Возвращает *this
```

<a id="sym-1978645"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186700 · function

```
VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT const&() const
```

Границы Ctags · строки 186700–186703

```
186702 Возвращает *reinterpret_cast<const VkValidationFlagsEXT *>( this )
```

<a id="sym-1978646"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186705 · function

```
VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT&()
```

Границы Ctags · строки 186705–186708

```
186707 Возвращает *reinterpret_cast<VkValidationFlagsEXT *>( this )
```

<a id="sym-1978647"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186710 · function

```
VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT const*() const
```

Границы Ctags · строки 186710–186713

```
186712 Возвращает reinterpret_cast<const VkValidationFlagsEXT *>( this )
```

<a id="sym-1978648"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186715 · function

```
VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator VkValidationFlagsEXT*()
```

Границы Ctags · строки 186715–186718

```
186717 Возвращает reinterpret_cast<VkValidationFlagsEXT *>( this )
```

<a id="sym-1978649"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186721 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const ValidationCheckEXT * const &> VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, disabledValidationCheckCount, pDisabledValidationChecks . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186721–186724

```
186723 Возвращает std::tie( sType, pNext, disabledValidationCheckCount, pDisabledValidationChecks )
```

<a id="sym-1978650"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186728 · prototype

```
auto VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator <=>(ValidationFlagsEXT const &) const
```

Явное объявление · строки 186728–186728

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978651"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186730 · function

```
bool VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator ==(ValidationFlagsEXT const & rhs) const
```

AST · строки 186730–186738

```
186732 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
186733   Возвращает this->reflect() == rhs.reflect()
186734   Ветка препроцессора — # else
186735     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( disabledValidationCheckCount == rhs.disabledValidationCheckCount ) && ( pDisabledValidationChecks == rhs.pDisabledValidationChecks )
```

<a id="sym-1978652"></a>

## VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186740 · function

```
bool VULKAN_HPP_NAMESPACE::ValidationFlagsEXT::operator !=(ValidationFlagsEXT const & rhs) const
```

AST · строки 186740–186743

```
186742 Возвращает !operator==( rhs )
```

<a id="sym-1978653"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::VertexInputAttributeDescription2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186777 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::VertexInputAttributeDescription2EXT(uint32_t location_={},uint32_t binding_={},Format format_=Format::eUndefined,uint32_t offset_={},void * pNext_=nullptr)
```

Границы Ctags · строки 186777–186785

```
186784 Пустое тело функции.
```

<a id="sym-1978654"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::VertexInputAttributeDescription2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186787 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::VertexInputAttributeDescription2EXT(VertexInputAttributeDescription2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978655"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::VertexInputAttributeDescription2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186789 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::VertexInputAttributeDescription2EXT(VkVertexInputAttributeDescription2EXT const & rhs)
```

AST · строки 186789–186792

```
186790 Инициализирует — : VertexInputAttributeDescription2EXT( *reinterpret_cast<VertexInputAttributeDescription2EXT const *>( &rhs ) )
186791 Пустое тело функции.
```

<a id="sym-1978656"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186794 · prototype

```
VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator =(VertexInputAttributeDescription2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978657"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186797 · function

```
VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator =(VkVertexInputAttributeDescription2EXT const & rhs)
```

Границы Ctags · строки 186797–186801

```
186799 Записывает в *this значение *reinterpret_cast<VertexInputAttributeDescription2EXT const *>( &rhs )
186800 Возвращает *this
```

<a id="sym-1978658"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186804 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setPNext(void * pNext_)
```

Границы Ctags · строки 186804–186808

```
186806 Записывает в pNext значение pNext_
186807 Возвращает *this
```

<a id="sym-1978659"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186810 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setPNext(void * pNext_)
```

Границы Ctags · строки 186810–186814

```
186812 Записывает в pNext значение pNext_
186813 Возвращает std::move( *this )
```

<a id="sym-1978660"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setLocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186816 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setLocation(uint32_t location_)
```

Границы Ctags · строки 186816–186820

```
186818 Записывает в location значение location_
186819 Возвращает *this
```

<a id="sym-1978661"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setLocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186822 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setLocation(uint32_t location_)
```

Границы Ctags · строки 186822–186826

```
186824 Записывает в location значение location_
186825 Возвращает std::move( *this )
```

<a id="sym-1978662"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186828 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setBinding(uint32_t binding_)
```

Границы Ctags · строки 186828–186832

```
186830 Записывает в binding значение binding_
186831 Возвращает *this
```

<a id="sym-1978663"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186834 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setBinding(uint32_t binding_)
```

Границы Ctags · строки 186834–186838

```
186836 Записывает в binding значение binding_
186837 Возвращает std::move( *this )
```

<a id="sym-1978664"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186840 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setFormat(Format format_)
```

Границы Ctags · строки 186840–186844

```
186842 Записывает в format значение format_
186843 Возвращает *this
```

<a id="sym-1978665"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186846 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setFormat(Format format_)
```

Границы Ctags · строки 186846–186850

```
186848 Записывает в format значение format_
186849 Возвращает std::move( *this )
```

<a id="sym-1978666"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186852 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setOffset(uint32_t offset_)
```

Границы Ctags · строки 186852–186856

```
186854 Записывает в offset значение offset_
186855 Возвращает *this
```

<a id="sym-1978667"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186858 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::setOffset(uint32_t offset_)
```

Границы Ctags · строки 186858–186862

```
186860 Записывает в offset значение offset_
186861 Возвращает std::move( *this )
```

<a id="sym-1978668"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186865 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT const&() const
```

Границы Ctags · строки 186865–186868

```
186867 Возвращает *reinterpret_cast<const VkVertexInputAttributeDescription2EXT *>( this )
```

<a id="sym-1978669"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186870 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT&()
```

Границы Ctags · строки 186870–186873

```
186872 Возвращает *reinterpret_cast<VkVertexInputAttributeDescription2EXT *>( this )
```

<a id="sym-1978670"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186875 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT const*() const
```

Границы Ctags · строки 186875–186878

```
186877 Возвращает reinterpret_cast<const VkVertexInputAttributeDescription2EXT *>( this )
```

<a id="sym-1978671"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186880 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator VkVertexInputAttributeDescription2EXT*()
```

Границы Ctags · строки 186880–186883

```
186882 Возвращает reinterpret_cast<VkVertexInputAttributeDescription2EXT *>( this )
```

<a id="sym-1978672"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186886 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,uint32_t const &,Format const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, location, binding, format, offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186886–186889

```
186888 Возвращает std::tie( sType, pNext, location, binding, format, offset )
```

<a id="sym-1978673"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186893 · prototype

```
auto VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator <=>(VertexInputAttributeDescription2EXT const &) const
```

Явное объявление · строки 186893–186893

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978674"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186895 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator ==(VertexInputAttributeDescription2EXT const & rhs) const
```

AST · строки 186895–186903

```
186897 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
186898   Возвращает this->reflect() == rhs.reflect()
186899   Ветка препроцессора — # else
186900     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( location == rhs.location ) && ( binding == rhs.binding ) && ( format == rhs.format ) && ( offset == rhs.offset )
```

<a id="sym-1978675"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186905 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT::operator !=(VertexInputAttributeDescription2EXT const & rhs) const
```

AST · строки 186905–186908

```
186907 Возвращает !operator==( rhs )
```

<a id="sym-1978676"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::VertexInputBindingDescription2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186944 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::VertexInputBindingDescription2EXT(uint32_t binding_={},uint32_t stride_={},VertexInputRate inputRate_=VertexInputRate::eVertex,uint32_t divisor_={},void * pNext_=nullptr)
```

Границы Ctags · строки 186944–186955

```
186954 Пустое тело функции.
```

<a id="sym-1978677"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::VertexInputBindingDescription2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186957 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::VertexInputBindingDescription2EXT(VertexInputBindingDescription2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978678"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::VertexInputBindingDescription2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186959 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::VertexInputBindingDescription2EXT(VkVertexInputBindingDescription2EXT const & rhs)
```

AST · строки 186959–186962

```
186960 Инициализирует — : VertexInputBindingDescription2EXT( *reinterpret_cast<VertexInputBindingDescription2EXT const *>( &rhs ) )
186961 Пустое тело функции.
```

<a id="sym-1978679"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186964 · prototype

```
VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator =(VertexInputBindingDescription2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978680"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186967 · function

```
VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator =(VkVertexInputBindingDescription2EXT const & rhs)
```

Границы Ctags · строки 186967–186971

```
186969 Записывает в *this значение *reinterpret_cast<VertexInputBindingDescription2EXT const *>( &rhs )
186970 Возвращает *this
```

<a id="sym-1978681"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186974 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setPNext(void * pNext_)
```

Границы Ctags · строки 186974–186978

```
186976 Записывает в pNext значение pNext_
186977 Возвращает *this
```

<a id="sym-1978682"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186980 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setPNext(void * pNext_)
```

Границы Ctags · строки 186980–186984

```
186982 Записывает в pNext значение pNext_
186983 Возвращает std::move( *this )
```

<a id="sym-1978683"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186986 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setBinding(uint32_t binding_)
```

Границы Ctags · строки 186986–186990

```
186988 Записывает в binding значение binding_
186989 Возвращает *this
```

<a id="sym-1978684"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186992 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setBinding(uint32_t binding_)
```

Границы Ctags · строки 186992–186996

```
186994 Записывает в binding значение binding_
186995 Возвращает std::move( *this )
```

<a id="sym-1978685"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 186998 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setStride(uint32_t stride_)
```

Границы Ctags · строки 186998–187002

```
187000 Записывает в stride значение stride_
187001 Возвращает *this
```

<a id="sym-1978686"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187004 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setStride(uint32_t stride_)
```

Границы Ctags · строки 187004–187008

```
187006 Записывает в stride значение stride_
187007 Возвращает std::move( *this )
```

<a id="sym-1978687"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setInputRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187010 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setInputRate(VertexInputRate inputRate_)
```

Границы Ctags · строки 187010–187014

```
187012 Записывает в inputRate значение inputRate_
187013 Возвращает *this
```

<a id="sym-1978688"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setInputRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187016 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setInputRate(VertexInputRate inputRate_)
```

Границы Ctags · строки 187016–187020

```
187018 Записывает в inputRate значение inputRate_
187019 Возвращает std::move( *this )
```

<a id="sym-1978689"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187022 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setDivisor(uint32_t divisor_)
```

Границы Ctags · строки 187022–187026

```
187024 Записывает в divisor значение divisor_
187025 Возвращает *this
```

<a id="sym-1978690"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187028 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription2EXT && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::setDivisor(uint32_t divisor_)
```

Границы Ctags · строки 187028–187032

```
187030 Записывает в divisor значение divisor_
187031 Возвращает std::move( *this )
```

<a id="sym-1978691"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187035 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT const&() const
```

Границы Ctags · строки 187035–187038

```
187037 Возвращает *reinterpret_cast<const VkVertexInputBindingDescription2EXT *>( this )
```

<a id="sym-1978692"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187040 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT&()
```

Границы Ctags · строки 187040–187043

```
187042 Возвращает *reinterpret_cast<VkVertexInputBindingDescription2EXT *>( this )
```

<a id="sym-1978693"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187045 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT const*() const
```

Границы Ctags · строки 187045–187048

```
187047 Возвращает reinterpret_cast<const VkVertexInputBindingDescription2EXT *>( this )
```

<a id="sym-1978694"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187050 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator VkVertexInputBindingDescription2EXT*()
```

Границы Ctags · строки 187050–187053

```
187052 Возвращает reinterpret_cast<VkVertexInputBindingDescription2EXT *>( this )
```

<a id="sym-1978695"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187057 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,uint32_t const &,VertexInputRate const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, binding, stride, inputRate, divisor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187057–187060

```
187059 Возвращает std::tie( sType, pNext, binding, stride, inputRate, divisor )
```

<a id="sym-1978696"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187064 · prototype

```
auto VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator <=>(VertexInputBindingDescription2EXT const &) const
```

Явное объявление · строки 187064–187064

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978697"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187066 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator ==(VertexInputBindingDescription2EXT const & rhs) const
```

AST · строки 187066–187074

```
187068 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
187069   Возвращает this->reflect() == rhs.reflect()
187070   Ветка препроцессора — # else
187071     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( binding == rhs.binding ) && ( stride == rhs.stride ) && ( inputRate == rhs.inputRate ) && ( divisor == rhs.divisor )
```

<a id="sym-1978698"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187076 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT::operator !=(VertexInputBindingDescription2EXT const & rhs) const
```

AST · строки 187076–187079

```
187078 Возвращает !operator==( rhs )
```

<a id="sym-1978699"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::ViSurfaceCreateInfoNN

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187115 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::ViSurfaceCreateInfoNN(ViSurfaceCreateFlagsNN flags_={},void * window_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 187115–187120

```
187119 Пустое тело функции.
```

<a id="sym-1978700"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::ViSurfaceCreateInfoNN

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187122 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::ViSurfaceCreateInfoNN(ViSurfaceCreateInfoNN const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978701"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::ViSurfaceCreateInfoNN

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187124 · function

```
VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::ViSurfaceCreateInfoNN(VkViSurfaceCreateInfoNN const & rhs)
```

AST · строки 187124–187127

```
187125 Инициализирует — : ViSurfaceCreateInfoNN( *reinterpret_cast<ViSurfaceCreateInfoNN const *>( &rhs ) )
187126 Пустое тело функции.
```

<a id="sym-1978702"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187129 · prototype

```
ViSurfaceCreateInfoNN & VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator =(ViSurfaceCreateInfoNN const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978703"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187132 · function

```
ViSurfaceCreateInfoNN & VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator =(VkViSurfaceCreateInfoNN const & rhs)
```

Границы Ctags · строки 187132–187136

```
187134 Записывает в *this значение *reinterpret_cast<ViSurfaceCreateInfoNN const *>( &rhs )
187135 Возвращает *this
```

<a id="sym-1978704"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187139 · function

```
VULKAN_HPP_CONSTEXPR_14 ViSurfaceCreateInfoNN & VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setPNext(const void * pNext_)
```

Границы Ctags · строки 187139–187143

```
187141 Записывает в pNext значение pNext_
187142 Возвращает *this
```

<a id="sym-1978705"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187145 · function

```
VULKAN_HPP_CONSTEXPR_14 ViSurfaceCreateInfoNN && VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setPNext(const void * pNext_)
```

Границы Ctags · строки 187145–187149

```
187147 Записывает в pNext значение pNext_
187148 Возвращает std::move( *this )
```

<a id="sym-1978706"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187151 · function

```
VULKAN_HPP_CONSTEXPR_14 ViSurfaceCreateInfoNN & VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setFlags(ViSurfaceCreateFlagsNN flags_)
```

Границы Ctags · строки 187151–187155

```
187153 Записывает в flags значение flags_
187154 Возвращает *this
```

<a id="sym-1978707"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187157 · function

```
VULKAN_HPP_CONSTEXPR_14 ViSurfaceCreateInfoNN && VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setFlags(ViSurfaceCreateFlagsNN flags_)
```

Границы Ctags · строки 187157–187161

```
187159 Записывает в flags значение flags_
187160 Возвращает std::move( *this )
```

<a id="sym-1978708"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187163 · function

```
VULKAN_HPP_CONSTEXPR_14 ViSurfaceCreateInfoNN & VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setWindow(void * window_)
```

Границы Ctags · строки 187163–187167

```
187165 Записывает в window значение window_
187166 Возвращает *this
```

<a id="sym-1978709"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187169 · function

```
VULKAN_HPP_CONSTEXPR_14 ViSurfaceCreateInfoNN && VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::setWindow(void * window_)
```

Границы Ctags · строки 187169–187173

```
187171 Записывает в window значение window_
187172 Возвращает std::move( *this )
```

<a id="sym-1978710"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187176 · function

```
VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN const&() const
```

Границы Ctags · строки 187176–187179

```
187178 Возвращает *reinterpret_cast<const VkViSurfaceCreateInfoNN *>( this )
```

<a id="sym-1978711"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187181 · function

```
VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN&()
```

Границы Ctags · строки 187181–187184

```
187183 Возвращает *reinterpret_cast<VkViSurfaceCreateInfoNN *>( this )
```

<a id="sym-1978712"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187186 · function

```
VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN const*() const
```

Границы Ctags · строки 187186–187189

```
187188 Возвращает reinterpret_cast<const VkViSurfaceCreateInfoNN *>( this )
```

<a id="sym-1978713"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187191 · function

```
VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator VkViSurfaceCreateInfoNN*()
```

Границы Ctags · строки 187191–187194

```
187193 Возвращает reinterpret_cast<VkViSurfaceCreateInfoNN *>( this )
```

<a id="sym-1978714"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187197 · function

```
std::tuple<StructureType const &,const void * const &,ViSurfaceCreateFlagsNN const &,void * const &> VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, window . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187197–187200

```
187199 Возвращает std::tie( sType, pNext, flags, window )
```

<a id="sym-1978715"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187204 · prototype

```
auto VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator <=>(ViSurfaceCreateInfoNN const &) const
```

Явное объявление · строки 187204–187204

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978716"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187206 · function

```
bool VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator ==(ViSurfaceCreateInfoNN const & rhs) const
```

AST · строки 187206–187213

```
187208 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
187209   Возвращает this->reflect() == rhs.reflect()
187210   Ветка препроцессора — # else
187211     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( window == rhs.window )
```

<a id="sym-1978717"></a>

## VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187215 · function

```
bool VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN::operator !=(ViSurfaceCreateInfoNN const & rhs) const
```

AST · строки 187215–187218

```
187217 Возвращает !operator==( rhs )
```

<a id="sym-1978718"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::VideoPictureResourceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187252 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::VideoPictureResourceInfoKHR(Offset2D codedOffset_={},Extent2D codedExtent_={},uint32_t baseArrayLayer_={},ImageView imageViewBinding_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 187252–187263

```
187262 Пустое тело функции.
```

<a id="sym-1978719"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::VideoPictureResourceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187265 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::VideoPictureResourceInfoKHR(VideoPictureResourceInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978720"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::VideoPictureResourceInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187267 · function

```
VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::VideoPictureResourceInfoKHR(VkVideoPictureResourceInfoKHR const & rhs)
```

AST · строки 187267–187270

```
187268 Инициализирует — : VideoPictureResourceInfoKHR( *reinterpret_cast<VideoPictureResourceInfoKHR const *>( &rhs ) )
187269 Пустое тело функции.
```

<a id="sym-1978721"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187272 · prototype

```
VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator =(VideoPictureResourceInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978722"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187275 · function

```
VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator =(VkVideoPictureResourceInfoKHR const & rhs)
```

Границы Ctags · строки 187275–187279

```
187277 Записывает в *this значение *reinterpret_cast<VideoPictureResourceInfoKHR const *>( &rhs )
187278 Возвращает *this
```

<a id="sym-1978723"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187282 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187282–187286

```
187284 Записывает в pNext значение pNext_
187285 Возвращает *this
```

<a id="sym-1978724"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187288 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR && VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187288–187292

```
187290 Записывает в pNext значение pNext_
187291 Возвращает std::move( *this )
```

<a id="sym-1978725"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187294 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedOffset(Offset2D const & codedOffset_)
```

Границы Ctags · строки 187294–187298

```
187296 Записывает в codedOffset значение codedOffset_
187297 Возвращает *this
```

<a id="sym-1978726"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187300 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR && VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedOffset(Offset2D const & codedOffset_)
```

Границы Ctags · строки 187300–187304

```
187302 Записывает в codedOffset значение codedOffset_
187303 Возвращает std::move( *this )
```

<a id="sym-1978727"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187306 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedExtent(Extent2D const & codedExtent_)
```

Границы Ctags · строки 187306–187310

```
187308 Записывает в codedExtent значение codedExtent_
187309 Возвращает *this
```

<a id="sym-1978728"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187312 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR && VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setCodedExtent(Extent2D const & codedExtent_)
```

Границы Ctags · строки 187312–187316

```
187314 Записывает в codedExtent значение codedExtent_
187315 Возвращает std::move( *this )
```

<a id="sym-1978729"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187318 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 187318–187322

```
187320 Записывает в baseArrayLayer значение baseArrayLayer_
187321 Возвращает *this
```

<a id="sym-1978730"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187324 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR && VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 187324–187328

```
187326 Записывает в baseArrayLayer значение baseArrayLayer_
187327 Возвращает std::move( *this )
```

<a id="sym-1978731"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setImageViewBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187330 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR & VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setImageViewBinding(ImageView imageViewBinding_)
```

Границы Ctags · строки 187330–187334

```
187332 Записывает в imageViewBinding значение imageViewBinding_
187333 Возвращает *this
```

<a id="sym-1978732"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setImageViewBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187336 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoPictureResourceInfoKHR && VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::setImageViewBinding(ImageView imageViewBinding_)
```

Границы Ctags · строки 187336–187340

```
187338 Записывает в imageViewBinding значение imageViewBinding_
187339 Возвращает std::move( *this )
```

<a id="sym-1978733"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187343 · function

```
VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR const&() const
```

Границы Ctags · строки 187343–187346

```
187345 Возвращает *reinterpret_cast<const VkVideoPictureResourceInfoKHR *>( this )
```

<a id="sym-1978734"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187348 · function

```
VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR&()
```

Границы Ctags · строки 187348–187351

```
187350 Возвращает *reinterpret_cast<VkVideoPictureResourceInfoKHR *>( this )
```

<a id="sym-1978735"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187353 · function

```
VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR const*() const
```

Границы Ctags · строки 187353–187356

```
187355 Возвращает reinterpret_cast<const VkVideoPictureResourceInfoKHR *>( this )
```

<a id="sym-1978736"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187358 · function

```
VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator VkVideoPictureResourceInfoKHR*()
```

Границы Ctags · строки 187358–187361

```
187360 Возвращает reinterpret_cast<VkVideoPictureResourceInfoKHR *>( this )
```

<a id="sym-1978737"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187365 · function

```
std::tuple<StructureType const &,const void * const &,Offset2D const &,Extent2D const &,uint32_t const &,ImageView const &> VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, codedOffset, codedExtent, baseArrayLayer, imageViewBinding . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187365–187368

```
187367 Возвращает std::tie( sType, pNext, codedOffset, codedExtent, baseArrayLayer, imageViewBinding )
```

<a id="sym-1978738"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187372 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator <=>(VideoPictureResourceInfoKHR const &) const
```

Явное объявление · строки 187372–187372

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978739"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187374 · function

```
bool VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator ==(VideoPictureResourceInfoKHR const & rhs) const
```

AST · строки 187374–187382

```
187376 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
187377   Возвращает this->reflect() == rhs.reflect()
187378   Ветка препроцессора — # else
187379     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( codedOffset == rhs.codedOffset ) && ( codedExtent == rhs.codedExtent ) && ( baseArrayLayer == rhs.baseArrayLayer ) && ( imageViewBinding == rhs.imageViewBinding )
```

<a id="sym-1978740"></a>

## VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187384 · function

```
bool VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR::operator !=(VideoPictureResourceInfoKHR const & rhs) const
```

AST · строки 187384–187387

```
187386 Возвращает !operator==( rhs )
```

<a id="sym-1978741"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::VideoReferenceSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187422 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::VideoReferenceSlotInfoKHR(int32_t slotIndex_={},const VideoPictureResourceInfoKHR * pPictureResource_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 187422–187429

```
187428 Пустое тело функции.
```

<a id="sym-1978742"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::VideoReferenceSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187431 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::VideoReferenceSlotInfoKHR(VideoReferenceSlotInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978743"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::VideoReferenceSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187433 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::VideoReferenceSlotInfoKHR(VkVideoReferenceSlotInfoKHR const & rhs)
```

AST · строки 187433–187436

```
187434 Инициализирует — : VideoReferenceSlotInfoKHR( *reinterpret_cast<VideoReferenceSlotInfoKHR const *>( &rhs ) )
187435 Пустое тело функции.
```

<a id="sym-1978744"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187438 · prototype

```
VideoReferenceSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator =(VideoReferenceSlotInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978745"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187441 · function

```
VideoReferenceSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator =(VkVideoReferenceSlotInfoKHR const & rhs)
```

Границы Ctags · строки 187441–187445

```
187443 Записывает в *this значение *reinterpret_cast<VideoReferenceSlotInfoKHR const *>( &rhs )
187444 Возвращает *this
```

<a id="sym-1978746"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187448 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187448–187452

```
187450 Записывает в pNext значение pNext_
187451 Возвращает *this
```

<a id="sym-1978747"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187454 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187454–187458

```
187456 Записывает в pNext значение pNext_
187457 Возвращает std::move( *this )
```

<a id="sym-1978748"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setSlotIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187460 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setSlotIndex(int32_t slotIndex_)
```

Границы Ctags · строки 187460–187464

```
187462 Записывает в slotIndex значение slotIndex_
187463 Возвращает *this
```

<a id="sym-1978749"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setSlotIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187466 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setSlotIndex(int32_t slotIndex_)
```

Границы Ctags · строки 187466–187470

```
187468 Записывает в slotIndex значение slotIndex_
187469 Возвращает std::move( *this )
```

<a id="sym-1978750"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPPictureResource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187472 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPPictureResource(const VideoPictureResourceInfoKHR * pPictureResource_)
```

Границы Ctags · строки 187472–187476

```
187474 Записывает в pPictureResource значение pPictureResource_
187475 Возвращает *this
```

<a id="sym-1978751"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPPictureResource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187478 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoReferenceSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::setPPictureResource(const VideoPictureResourceInfoKHR * pPictureResource_)
```

Границы Ctags · строки 187478–187482

```
187480 Записывает в pPictureResource значение pPictureResource_
187481 Возвращает std::move( *this )
```

<a id="sym-1978752"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187485 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR const&() const
```

Границы Ctags · строки 187485–187488

```
187487 Возвращает *reinterpret_cast<const VkVideoReferenceSlotInfoKHR *>( this )
```

<a id="sym-1978753"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187490 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR&()
```

Границы Ctags · строки 187490–187493

```
187492 Возвращает *reinterpret_cast<VkVideoReferenceSlotInfoKHR *>( this )
```

<a id="sym-1978754"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187495 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR const*() const
```

Границы Ctags · строки 187495–187498

```
187497 Возвращает reinterpret_cast<const VkVideoReferenceSlotInfoKHR *>( this )
```

<a id="sym-1978755"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187500 · function

```
VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator VkVideoReferenceSlotInfoKHR*()
```

Границы Ctags · строки 187500–187503

```
187502 Возвращает reinterpret_cast<VkVideoReferenceSlotInfoKHR *>( this )
```

<a id="sym-1978756"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187506 · function

```
std::tuple<StructureType const &,const void * const &,int32_t const &,const VideoPictureResourceInfoKHR * const &> VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, slotIndex, pPictureResource . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187506–187509

```
187508 Возвращает std::tie( sType, pNext, slotIndex, pPictureResource )
```

<a id="sym-1978757"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187513 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator <=>(VideoReferenceSlotInfoKHR const &) const
```

Явное объявление · строки 187513–187513

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978758"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187515 · function

```
bool VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator ==(VideoReferenceSlotInfoKHR const & rhs) const
```

AST · строки 187515–187522

```
187517 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
187518   Возвращает this->reflect() == rhs.reflect()
187519   Ветка препроцессора — # else
187520     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( slotIndex == rhs.slotIndex ) && ( pPictureResource == rhs.pPictureResource )
```

<a id="sym-1978759"></a>

## VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187524 · function

```
bool VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR::operator !=(VideoReferenceSlotInfoKHR const & rhs) const
```

AST · строки 187524–187527

```
187526 Возвращает !operator==( rhs )
```

<a id="sym-1978760"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187560 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR(VideoBeginCodingFlagsKHR flags_={},VideoSessionKHR videoSession_={},VideoSessionParametersKHR videoSessionParameters_={},uint32_t referenceSlotCount_={},const VideoReferenceSlotInfoKHR * pReferenceSlots_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 187560–187573

```
187572 Пустое тело функции.
```

<a id="sym-1978761"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187575 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR(VideoBeginCodingInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978762"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187577 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR(VkVideoBeginCodingInfoKHR const & rhs)
```

AST · строки 187577–187580

```
187578 Инициализирует — : VideoBeginCodingInfoKHR( *reinterpret_cast<VideoBeginCodingInfoKHR const *>( &rhs ) )
187579 Пустое тело функции.
```

<a id="sym-1978763"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187583 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::VideoBeginCodingInfoKHR(VideoBeginCodingFlagsKHR flags_,VideoSessionKHR videoSession_,VideoSessionParametersKHR videoSessionParameters_,ArrayProxyNoTemporaries<const VideoReferenceSlotInfoKHR> const & referenceSlots_,const void * pNext_=nullptr)
```

AST · строки 187583–187595

```
187588 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , videoSession( videoSession_ ) , videoSessionParameters( videoSessionParameters_ ) , referenceSlotCount( static_cast<uint32_t>( referenceSlots_.size() ) ) , pReferenceSlots( referenceSlots_.data() )
187594 Пустое тело функции.
```

<a id="sym-1978764"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187598 · prototype

```
VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator =(VideoBeginCodingInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978765"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187601 · function

```
VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator =(VkVideoBeginCodingInfoKHR const & rhs)
```

Границы Ctags · строки 187601–187605

```
187603 Записывает в *this значение *reinterpret_cast<VideoBeginCodingInfoKHR const *>( &rhs )
187604 Возвращает *this
```

<a id="sym-1978766"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187608 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187608–187612

```
187610 Записывает в pNext значение pNext_
187611 Возвращает *this
```

<a id="sym-1978767"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187614 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187614–187618

```
187616 Записывает в pNext значение pNext_
187617 Возвращает std::move( *this )
```

<a id="sym-1978768"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187620 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setFlags(VideoBeginCodingFlagsKHR flags_)
```

Границы Ctags · строки 187620–187624

```
187622 Записывает в flags значение flags_
187623 Возвращает *this
```

<a id="sym-1978769"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187626 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setFlags(VideoBeginCodingFlagsKHR flags_)
```

Границы Ctags · строки 187626–187630

```
187628 Записывает в flags значение flags_
187629 Возвращает std::move( *this )
```

<a id="sym-1978770"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187632 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSession(VideoSessionKHR videoSession_)
```

Границы Ctags · строки 187632–187636

```
187634 Записывает в videoSession значение videoSession_
187635 Возвращает *this
```

<a id="sym-1978771"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187638 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSession(VideoSessionKHR videoSession_)
```

Границы Ctags · строки 187638–187642

```
187640 Записывает в videoSession значение videoSession_
187641 Возвращает std::move( *this )
```

<a id="sym-1978772"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSessionParameters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187644 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSessionParameters(VideoSessionParametersKHR videoSessionParameters_)
```

Границы Ctags · строки 187644–187648

```
187646 Записывает в videoSessionParameters значение videoSessionParameters_
187647 Возвращает *this
```

<a id="sym-1978773"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSessionParameters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187650 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setVideoSessionParameters(VideoSessionParametersKHR videoSessionParameters_)
```

Границы Ctags · строки 187650–187654

```
187652 Записывает в videoSessionParameters значение videoSessionParameters_
187653 Возвращает std::move( *this )
```

<a id="sym-1978774"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setReferenceSlotCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187656 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setReferenceSlotCount(uint32_t referenceSlotCount_)
```

Границы Ctags · строки 187656–187660

```
187658 Записывает в referenceSlotCount значение referenceSlotCount_
187659 Возвращает *this
```

<a id="sym-1978775"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setReferenceSlotCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187662 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setReferenceSlotCount(uint32_t referenceSlotCount_)
```

Границы Ctags · строки 187662–187666

```
187664 Записывает в referenceSlotCount значение referenceSlotCount_
187665 Возвращает std::move( *this )
```

<a id="sym-1978776"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPReferenceSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187668 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPReferenceSlots(const VideoReferenceSlotInfoKHR * pReferenceSlots_)
```

Границы Ctags · строки 187668–187672

```
187670 Записывает в pReferenceSlots значение pReferenceSlots_
187671 Возвращает *this
```

<a id="sym-1978777"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPReferenceSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187674 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoBeginCodingInfoKHR && VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setPReferenceSlots(const VideoReferenceSlotInfoKHR * pReferenceSlots_)
```

Границы Ctags · строки 187674–187678

```
187676 Записывает в pReferenceSlots значение pReferenceSlots_
187677 Возвращает std::move( *this )
```

<a id="sym-1978778"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setReferenceSlots

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187681 · function

```
VideoBeginCodingInfoKHR & VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::setReferenceSlots(ArrayProxyNoTemporaries<const VideoReferenceSlotInfoKHR> const & referenceSlots_)
```

Границы Ctags · строки 187681–187686

```
187683 Записывает в referenceSlotCount значение static_cast<uint32_t>( referenceSlots_.size() )
187684 Записывает в pReferenceSlots значение referenceSlots_.data()
187685 Возвращает *this
```

<a id="sym-1978779"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187690 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR const&() const
```

Границы Ctags · строки 187690–187693

```
187692 Возвращает *reinterpret_cast<const VkVideoBeginCodingInfoKHR *>( this )
```

<a id="sym-1978780"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187695 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR&()
```

Границы Ctags · строки 187695–187698

```
187697 Возвращает *reinterpret_cast<VkVideoBeginCodingInfoKHR *>( this )
```

<a id="sym-1978781"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187700 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR const*() const
```

Границы Ctags · строки 187700–187703

```
187702 Возвращает reinterpret_cast<const VkVideoBeginCodingInfoKHR *>( this )
```

<a id="sym-1978782"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187705 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator VkVideoBeginCodingInfoKHR*()
```

Границы Ctags · строки 187705–187708

```
187707 Возвращает reinterpret_cast<VkVideoBeginCodingInfoKHR *>( this )
```

<a id="sym-1978783"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187718 · function

```
VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, videoSession, videoSessionParameters, referenceSlotCount, pReferenceSlots . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187718–187721

```
187720 Возвращает std::tie( sType, pNext, flags, videoSession, videoSessionParameters, referenceSlotCount, pReferenceSlots )
```

<a id="sym-1978784"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187725 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator <=>(VideoBeginCodingInfoKHR const &) const
```

Явное объявление · строки 187725–187725

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978785"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187727 · function

```
bool VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator ==(VideoBeginCodingInfoKHR const & rhs) const
```

AST · строки 187727–187736

```
187729 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
187730   Возвращает this->reflect() == rhs.reflect()
187731   Ветка препроцессора — # else
187732     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( videoSession == rhs.videoSession ) && ( videoSessionParameters == rhs.videoSessionParameters ) && ( referenceSlotCount == rhs.referenceSlotCount ) && ( pReferenceSlots == rhs.pReferenceSlots )
```

<a id="sym-1978786"></a>

## VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187738 · function

```
bool VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR::operator !=(VideoBeginCodingInfoKHR const & rhs) const
```

AST · строки 187738–187741

```
187740 Возвращает !operator==( rhs )
```

<a id="sym-1978787"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::VideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187777 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::VideoCapabilitiesKHR(VideoCapabilityFlagsKHR flags_={},DeviceSize minBitstreamBufferOffsetAlignment_={},DeviceSize minBitstreamBufferSizeAlignment_={},Extent2D pictureAccessGranularity_={},Extent2D minCodedExtent_={},Extent2D maxCodedExtent_={},uint32_t maxDpbSlots_={},uint32_t maxActiveReferencePictures_={},ExtensionProperties stdHeaderVersion_={},void * pNext_=nullptr)
```

Границы Ctags · строки 187777–187798

```
187797 Пустое тело функции.
```

<a id="sym-1978788"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::VideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187800 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::VideoCapabilitiesKHR(VideoCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978789"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::VideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187802 · function

```
VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::VideoCapabilitiesKHR(VkVideoCapabilitiesKHR const & rhs)
```

AST · строки 187802–187805

```
187803 Инициализирует — : VideoCapabilitiesKHR( *reinterpret_cast<VideoCapabilitiesKHR const *>( &rhs ) )
187804 Пустое тело функции.
```

<a id="sym-1978790"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187807 · prototype

```
VideoCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator =(VideoCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978791"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187810 · function

```
VideoCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator =(VkVideoCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 187810–187814

```
187812 Записывает в *this значение *reinterpret_cast<VideoCapabilitiesKHR const *>( &rhs )
187813 Возвращает *this
```

<a id="sym-1978792"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187816 · function

```
VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR const&() const
```

Границы Ctags · строки 187816–187819

```
187818 Возвращает *reinterpret_cast<const VkVideoCapabilitiesKHR *>( this )
```

<a id="sym-1978793"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187821 · function

```
VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR&()
```

Границы Ctags · строки 187821–187824

```
187823 Возвращает *reinterpret_cast<VkVideoCapabilitiesKHR *>( this )
```

<a id="sym-1978794"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187826 · function

```
VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR const*() const
```

Границы Ctags · строки 187826–187829

```
187828 Возвращает reinterpret_cast<const VkVideoCapabilitiesKHR *>( this )
```

<a id="sym-1978795"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187831 · function

```
VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator VkVideoCapabilitiesKHR*()
```

Границы Ctags · строки 187831–187834

```
187833 Возвращает reinterpret_cast<VkVideoCapabilitiesKHR *>( this )
```

<a id="sym-1978796"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187848 · function

```
VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, minBitstreamBufferOffsetAlignment, minBitstreamBufferSizeAlignment, pictureAccessGranularity, minCodedExtent, maxCodedExtent, maxDpbSlots, maxActiveReferencePictures, stdHeaderVersion . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187848–187861

```
187850 Возвращает std::tie( sType, pNext, flags, minBitstreamBufferOffsetAlignment, minBitstreamBufferSizeAlignment, pictureAccessGranularity, minCodedExtent, maxCodedExtent, maxDpbSlots, maxActiveReferencePictures, stdHeaderVersion )
```

<a id="sym-1978797"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187865 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator <=>(VideoCapabilitiesKHR const &) const
```

Явное объявление · строки 187865–187865

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978798"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187867 · function

```
bool VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator ==(VideoCapabilitiesKHR const & rhs) const
```

AST · строки 187867–187878

```
187869 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
187870   Возвращает this->reflect() == rhs.reflect()
187871   Ветка препроцессора — # else
187872     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( minBitstreamBufferOffsetAlignment == rhs.minBitstreamBufferOffsetAlignment ) && ( minBitstreamBufferSizeAlignment == rhs.minBitstreamBufferSizeAlignment ) && ( pictureAccessGranularity == rhs.pictureAccessGranularity ) && ( minCodedExtent == rhs.minCodedExtent ) && ( maxCodedExtent == rhs.maxCodedExtent ) && ( maxDpbSlots == rhs.maxDpbSlots ) && ( maxActiveReferencePictures == rhs.maxActiveReferencePictures ) && ( stdHeaderVersion == rhs.stdHeaderVersion )
```

<a id="sym-1978799"></a>

## VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187880 · function

```
bool VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR::operator !=(VideoCapabilitiesKHR const & rhs) const
```

AST · строки 187880–187883

```
187882 Возвращает !operator==( rhs )
```

<a id="sym-1978800"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::VideoCodingControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187923 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::VideoCodingControlInfoKHR(VideoCodingControlFlagsKHR flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 187923–187927

```
187926 Пустое тело функции.
```

<a id="sym-1978801"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::VideoCodingControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187929 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::VideoCodingControlInfoKHR(VideoCodingControlInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978802"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::VideoCodingControlInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187931 · function

```
VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::VideoCodingControlInfoKHR(VkVideoCodingControlInfoKHR const & rhs)
```

AST · строки 187931–187934

```
187932 Инициализирует — : VideoCodingControlInfoKHR( *reinterpret_cast<VideoCodingControlInfoKHR const *>( &rhs ) )
187933 Пустое тело функции.
```

<a id="sym-1978803"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187936 · prototype

```
VideoCodingControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator =(VideoCodingControlInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978804"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187939 · function

```
VideoCodingControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator =(VkVideoCodingControlInfoKHR const & rhs)
```

Границы Ctags · строки 187939–187943

```
187941 Записывает в *this значение *reinterpret_cast<VideoCodingControlInfoKHR const *>( &rhs )
187942 Возвращает *this
```

<a id="sym-1978805"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187946 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoCodingControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187946–187950

```
187948 Записывает в pNext значение pNext_
187949 Возвращает *this
```

<a id="sym-1978806"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187952 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoCodingControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 187952–187956

```
187954 Записывает в pNext значение pNext_
187955 Возвращает std::move( *this )
```

<a id="sym-1978807"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187958 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoCodingControlInfoKHR & VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setFlags(VideoCodingControlFlagsKHR flags_)
```

Границы Ctags · строки 187958–187962

```
187960 Записывает в flags значение flags_
187961 Возвращает *this
```

<a id="sym-1978808"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187964 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoCodingControlInfoKHR && VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::setFlags(VideoCodingControlFlagsKHR flags_)
```

Границы Ctags · строки 187964–187968

```
187966 Записывает в flags значение flags_
187967 Возвращает std::move( *this )
```

<a id="sym-1978809"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187971 · function

```
VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR const&() const
```

Границы Ctags · строки 187971–187974

```
187973 Возвращает *reinterpret_cast<const VkVideoCodingControlInfoKHR *>( this )
```

<a id="sym-1978810"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187976 · function

```
VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR&()
```

Границы Ctags · строки 187976–187979

```
187978 Возвращает *reinterpret_cast<VkVideoCodingControlInfoKHR *>( this )
```

<a id="sym-1978811"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187981 · function

```
VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR const*() const
```

Границы Ctags · строки 187981–187984

```
187983 Возвращает reinterpret_cast<const VkVideoCodingControlInfoKHR *>( this )
```

<a id="sym-1978812"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187986 · function

```
VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator VkVideoCodingControlInfoKHR*()
```

Границы Ctags · строки 187986–187989

```
187988 Возвращает reinterpret_cast<VkVideoCodingControlInfoKHR *>( this )
```

<a id="sym-1978813"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187992 · function

```
std::tuple<StructureType const &,const void * const &,VideoCodingControlFlagsKHR const &> VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187992–187995

```
187994 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1978814"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 187999 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator <=>(VideoCodingControlInfoKHR const &) const
```

Явное объявление · строки 187999–187999

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978815"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188001 · function

```
bool VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator ==(VideoCodingControlInfoKHR const & rhs) const
```

AST · строки 188001–188008

```
188003 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
188004   Возвращает this->reflect() == rhs.reflect()
188005   Ветка препроцессора — # else
188006     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1978816"></a>

## VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188010 · function

```
bool VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR::operator !=(VideoCodingControlInfoKHR const & rhs) const
```

AST · строки 188010–188013

```
188012 Возвращает !operator==( rhs )
```

<a id="sym-1978817"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::VideoDecodeAV1CapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188046 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::VideoDecodeAV1CapabilitiesKHR(StdVideoAV1Level maxLevel_={},void * pNext_=nullptr)
```

Границы Ctags · строки 188046–188050

```
188049 Пустое тело функции.
```

<a id="sym-1978818"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::VideoDecodeAV1CapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188052 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::VideoDecodeAV1CapabilitiesKHR(VideoDecodeAV1CapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978819"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::VideoDecodeAV1CapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188054 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::VideoDecodeAV1CapabilitiesKHR(VkVideoDecodeAV1CapabilitiesKHR const & rhs)
```

AST · строки 188054–188057

```
188055 Инициализирует — : VideoDecodeAV1CapabilitiesKHR( *reinterpret_cast<VideoDecodeAV1CapabilitiesKHR const *>( &rhs ) )
188056 Пустое тело функции.
```

<a id="sym-1978820"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188059 · prototype

```
VideoDecodeAV1CapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator =(VideoDecodeAV1CapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978821"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188062 · function

```
VideoDecodeAV1CapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator =(VkVideoDecodeAV1CapabilitiesKHR const & rhs)
```

Границы Ctags · строки 188062–188066

```
188064 Записывает в *this значение *reinterpret_cast<VideoDecodeAV1CapabilitiesKHR const *>( &rhs )
188065 Возвращает *this
```

<a id="sym-1978822"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188068 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR const&() const
```

Границы Ctags · строки 188068–188071

```
188070 Возвращает *reinterpret_cast<const VkVideoDecodeAV1CapabilitiesKHR *>( this )
```

<a id="sym-1978823"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188073 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR&()
```

Границы Ctags · строки 188073–188076

```
188075 Возвращает *reinterpret_cast<VkVideoDecodeAV1CapabilitiesKHR *>( this )
```

<a id="sym-1978824"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188078 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR const*() const
```

Границы Ctags · строки 188078–188081

```
188080 Возвращает reinterpret_cast<const VkVideoDecodeAV1CapabilitiesKHR *>( this )
```

<a id="sym-1978825"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188083 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator VkVideoDecodeAV1CapabilitiesKHR*()
```

Границы Ctags · строки 188083–188086

```
188085 Возвращает reinterpret_cast<VkVideoDecodeAV1CapabilitiesKHR *>( this )
```

<a id="sym-1978826"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188089 · function

```
std::tuple<StructureType const &,void * const &,StdVideoAV1Level const &> VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxLevel . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188089–188092

```
188091 Возвращает std::tie( sType, pNext, maxLevel )
```

<a id="sym-1978827"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188096 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator <=>(VideoDecodeAV1CapabilitiesKHR const & rhs) const
```

AST · строки 188096–188106

```
188098 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
188099   Возвращает cmp
188100 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
188101   Возвращает cmp
188102 Если ( auto cmp = memcmp( &maxLevel, &rhs.maxLevel, sizeof( StdVideoAV1Level ) ); cmp != 0 )
188103   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
188105 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1978828"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188109 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator ==(VideoDecodeAV1CapabilitiesKHR const & rhs) const
```

AST · строки 188109–188112

```
188111 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memcmp( &maxLevel, &rhs.maxLevel, sizeof( StdVideoAV1Level ) ) == 0 )
```

<a id="sym-1978829"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188114 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR::operator !=(VideoDecodeAV1CapabilitiesKHR const & rhs) const
```

AST · строки 188114–188117

```
188116 Возвращает !operator==( rhs )
```

<a id="sym-1978830"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::VideoDecodeAV1DpbSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188148 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::VideoDecodeAV1DpbSlotInfoKHR(const StdVideoDecodeAV1ReferenceInfo * pStdReferenceInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 188148–188153

```
188152 Пустое тело функции.
```

<a id="sym-1978831"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::VideoDecodeAV1DpbSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188155 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::VideoDecodeAV1DpbSlotInfoKHR(VideoDecodeAV1DpbSlotInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978832"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::VideoDecodeAV1DpbSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188157 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::VideoDecodeAV1DpbSlotInfoKHR(VkVideoDecodeAV1DpbSlotInfoKHR const & rhs)
```

AST · строки 188157–188160

```
188158 Инициализирует — : VideoDecodeAV1DpbSlotInfoKHR( *reinterpret_cast<VideoDecodeAV1DpbSlotInfoKHR const *>( &rhs ) )
188159 Пустое тело функции.
```

<a id="sym-1978833"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188162 · prototype

```
VideoDecodeAV1DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator =(VideoDecodeAV1DpbSlotInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978834"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188165 · function

```
VideoDecodeAV1DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator =(VkVideoDecodeAV1DpbSlotInfoKHR const & rhs)
```

Границы Ctags · строки 188165–188169

```
188167 Записывает в *this значение *reinterpret_cast<VideoDecodeAV1DpbSlotInfoKHR const *>( &rhs )
188168 Возвращает *this
```

<a id="sym-1978835"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188172 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188172–188176

```
188174 Записывает в pNext значение pNext_
188175 Возвращает *this
```

<a id="sym-1978836"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188178 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1DpbSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188178–188182

```
188180 Записывает в pNext значение pNext_
188181 Возвращает std::move( *this )
```

<a id="sym-1978837"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPStdReferenceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188184 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPStdReferenceInfo(const StdVideoDecodeAV1ReferenceInfo * pStdReferenceInfo_)
```

Границы Ctags · строки 188184–188189

```
188187 Записывает в pStdReferenceInfo значение pStdReferenceInfo_
188188 Возвращает *this
```

<a id="sym-1978838"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPStdReferenceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188191 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1DpbSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::setPStdReferenceInfo(const StdVideoDecodeAV1ReferenceInfo * pStdReferenceInfo_)
```

Границы Ctags · строки 188191–188196

```
188194 Записывает в pStdReferenceInfo значение pStdReferenceInfo_
188195 Возвращает std::move( *this )
```

<a id="sym-1978839"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188199 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR const&() const
```

Границы Ctags · строки 188199–188202

```
188201 Возвращает *reinterpret_cast<const VkVideoDecodeAV1DpbSlotInfoKHR *>( this )
```

<a id="sym-1978840"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188204 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR&()
```

Границы Ctags · строки 188204–188207

```
188206 Возвращает *reinterpret_cast<VkVideoDecodeAV1DpbSlotInfoKHR *>( this )
```

<a id="sym-1978841"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188209 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR const*() const
```

Границы Ctags · строки 188209–188212

```
188211 Возвращает reinterpret_cast<const VkVideoDecodeAV1DpbSlotInfoKHR *>( this )
```

<a id="sym-1978842"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188214 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator VkVideoDecodeAV1DpbSlotInfoKHR*()
```

Границы Ctags · строки 188214–188217

```
188216 Возвращает reinterpret_cast<VkVideoDecodeAV1DpbSlotInfoKHR *>( this )
```

<a id="sym-1978843"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188220 · function

```
std::tuple<StructureType const &,const void * const &,const StdVideoDecodeAV1ReferenceInfo * const &> VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pStdReferenceInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188220–188223

```
188222 Возвращает std::tie( sType, pNext, pStdReferenceInfo )
```

<a id="sym-1978844"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188227 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator <=>(VideoDecodeAV1DpbSlotInfoKHR const &) const
```

Явное объявление · строки 188227–188227

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978845"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188229 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator ==(VideoDecodeAV1DpbSlotInfoKHR const & rhs) const
```

AST · строки 188229–188236

```
188231 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
188232   Возвращает this->reflect() == rhs.reflect()
188233   Ветка препроцессора — # else
188234     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pStdReferenceInfo == rhs.pStdReferenceInfo )
```

<a id="sym-1978846"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188238 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR::operator !=(VideoDecodeAV1DpbSlotInfoKHR const & rhs) const
```

AST · строки 188238–188241

```
188240 Возвращает !operator==( rhs )
```

<a id="sym-1978847"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::VideoDecodeAV1InlineSessionParametersInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188274 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::VideoDecodeAV1InlineSessionParametersInfoKHR(const StdVideoAV1SequenceHeader * pStdSequenceHeader_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 188274–188279

```
188278 Пустое тело функции.
```

<a id="sym-1978848"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::VideoDecodeAV1InlineSessionParametersInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188281 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::VideoDecodeAV1InlineSessionParametersInfoKHR(VideoDecodeAV1InlineSessionParametersInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978849"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::VideoDecodeAV1InlineSessionParametersInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188283 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::VideoDecodeAV1InlineSessionParametersInfoKHR(VkVideoDecodeAV1InlineSessionParametersInfoKHR const & rhs)
```

AST · строки 188283–188286

```
188284 Инициализирует — : VideoDecodeAV1InlineSessionParametersInfoKHR( *reinterpret_cast<VideoDecodeAV1InlineSessionParametersInfoKHR const *>( &rhs ) )
188285 Пустое тело функции.
```

<a id="sym-1978850"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188288 · prototype

```
VideoDecodeAV1InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator =(VideoDecodeAV1InlineSessionParametersInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978851"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188291 · function

```
VideoDecodeAV1InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator =(VkVideoDecodeAV1InlineSessionParametersInfoKHR const & rhs)
```

Границы Ctags · строки 188291–188295

```
188293 Записывает в *this значение *reinterpret_cast<VideoDecodeAV1InlineSessionParametersInfoKHR const *>( &rhs )
188294 Возвращает *this
```

<a id="sym-1978852"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188298 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188298–188302

```
188300 Записывает в pNext значение pNext_
188301 Возвращает *this
```

<a id="sym-1978853"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188304 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1InlineSessionParametersInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188304–188308

```
188306 Записывает в pNext значение pNext_
188307 Возвращает std::move( *this )
```

<a id="sym-1978854"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPStdSequenceHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188310 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPStdSequenceHeader(const StdVideoAV1SequenceHeader * pStdSequenceHeader_)
```

Границы Ctags · строки 188310–188315

```
188313 Записывает в pStdSequenceHeader значение pStdSequenceHeader_
188314 Возвращает *this
```

<a id="sym-1978855"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPStdSequenceHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188317 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1InlineSessionParametersInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::setPStdSequenceHeader(const StdVideoAV1SequenceHeader * pStdSequenceHeader_)
```

Границы Ctags · строки 188317–188322

```
188320 Записывает в pStdSequenceHeader значение pStdSequenceHeader_
188321 Возвращает std::move( *this )
```

<a id="sym-1978856"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188325 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR const&() const
```

Границы Ctags · строки 188325–188328

```
188327 Возвращает *reinterpret_cast<const VkVideoDecodeAV1InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978857"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188330 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR&()
```

Границы Ctags · строки 188330–188333

```
188332 Возвращает *reinterpret_cast<VkVideoDecodeAV1InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978858"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188335 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR const*() const
```

Границы Ctags · строки 188335–188338

```
188337 Возвращает reinterpret_cast<const VkVideoDecodeAV1InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978859"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188340 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator VkVideoDecodeAV1InlineSessionParametersInfoKHR*()
```

Границы Ctags · строки 188340–188343

```
188342 Возвращает reinterpret_cast<VkVideoDecodeAV1InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978860"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188346 · function

```
std::tuple<StructureType const &,const void * const &,const StdVideoAV1SequenceHeader * const &> VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pStdSequenceHeader . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188346–188349

```
188348 Возвращает std::tie( sType, pNext, pStdSequenceHeader )
```

<a id="sym-1978861"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188353 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator <=>(VideoDecodeAV1InlineSessionParametersInfoKHR const &) const
```

Явное объявление · строки 188353–188353

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978862"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188355 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator ==(VideoDecodeAV1InlineSessionParametersInfoKHR const & rhs) const
```

AST · строки 188355–188362

```
188357 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
188358   Возвращает this->reflect() == rhs.reflect()
188359   Ветка препроцессора — # else
188360     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pStdSequenceHeader == rhs.pStdSequenceHeader )
```

<a id="sym-1978863"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188364 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR::operator !=(VideoDecodeAV1InlineSessionParametersInfoKHR const & rhs) const
```

AST · строки 188364–188367

```
188366 Возвращает !operator==( rhs )
```

<a id="sym-1978864"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188399 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR(const StdVideoDecodeAV1PictureInfo * pStdPictureInfo_={},std::array<int32_t,VK_MAX_VIDEO_AV1_REFERENCES_PER_FRAME_KHR> const & referenceNameSlotIndices_={},uint32_t frameHeaderOffset_={},uint32_t tileCount_={},const uint32_t * pTileOffsets_={},const uint32_t * pTileSizes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 188399–188414

```
188413 Пустое тело функции.
```

<a id="sym-1978865"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188416 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR(VideoDecodeAV1PictureInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978866"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188418 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR(VkVideoDecodeAV1PictureInfoKHR const & rhs)
```

AST · строки 188418–188421

```
188419 Инициализирует — : VideoDecodeAV1PictureInfoKHR( *reinterpret_cast<VideoDecodeAV1PictureInfoKHR const *>( &rhs ) )
188420 Пустое тело функции.
```

<a id="sym-1978867"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188424 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR(const StdVideoDecodeAV1PictureInfo * pStdPictureInfo_,std::array<int32_t,VK_MAX_VIDEO_AV1_REFERENCES_PER_FRAME_KHR> const & referenceNameSlotIndices_,uint32_t frameHeaderOffset_,ArrayProxyNoTemporaries<const uint32_t> const & tileOffsets_,ArrayProxyNoTemporaries<const uint32_t> const & tileSizes_={},const void * pNext_=nullptr)
```

AST · строки 188424–188447

```
188430 Инициализирует — : pNext( pNext_ ) , pStdPictureInfo( pStdPictureInfo_ ) , referenceNameSlotIndices( referenceNameSlotIndices_ ) , frameHeaderOffset( frameHeaderOffset_ ) , tileCount( static_cast<uint32_t>( tileOffsets_.size() ) ) , pTileOffsets( tileOffsets_.data() ) , pTileSizes( tileSizes_.data() )
188438 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
188439   Вызывает VULKAN_HPP_ASSERT( tileOffsets_.size() == tileSizes_.size() )
188440   Ветка препроцессора — # else
188441     Если ( tileOffsets_.size() != tileSizes_.size() )
188443       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::VideoDecodeAV1PictureInfoKHR::VideoDecodeAV1PictureInfoKHR: tileOffsets_.size() != tileSizes_.size()" );
```

<a id="sym-1978868"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188450 · prototype

```
VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator =(VideoDecodeAV1PictureInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978869"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188453 · function

```
VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator =(VkVideoDecodeAV1PictureInfoKHR const & rhs)
```

Границы Ctags · строки 188453–188457

```
188455 Записывает в *this значение *reinterpret_cast<VideoDecodeAV1PictureInfoKHR const *>( &rhs )
188456 Возвращает *this
```

<a id="sym-1978870"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188460 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188460–188464

```
188462 Записывает в pNext значение pNext_
188463 Возвращает *this
```

<a id="sym-1978871"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188466 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188466–188470

```
188468 Записывает в pNext значение pNext_
188469 Возвращает std::move( *this )
```

<a id="sym-1978872"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPStdPictureInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188472 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPStdPictureInfo(const StdVideoDecodeAV1PictureInfo * pStdPictureInfo_)
```

Границы Ctags · строки 188472–188476

```
188474 Записывает в pStdPictureInfo значение pStdPictureInfo_
188475 Возвращает *this
```

<a id="sym-1978873"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPStdPictureInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188478 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPStdPictureInfo(const StdVideoDecodeAV1PictureInfo * pStdPictureInfo_)
```

Границы Ctags · строки 188478–188482

```
188480 Записывает в pStdPictureInfo значение pStdPictureInfo_
188481 Возвращает std::move( *this )
```

<a id="sym-1978874"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setReferenceNameSlotIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188485 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setReferenceNameSlotIndices(std::array<int32_t,VK_MAX_VIDEO_AV1_REFERENCES_PER_FRAME_KHR> referenceNameSlotIndices_)
```

AST · строки 188485–188490

```
188488 Записывает в referenceNameSlotIndices значение referenceNameSlotIndices_
188489 Возвращает *this
```

<a id="sym-1978875"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setReferenceNameSlotIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188493 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setReferenceNameSlotIndices(std::array<int32_t,VK_MAX_VIDEO_AV1_REFERENCES_PER_FRAME_KHR> referenceNameSlotIndices_)
```

AST · строки 188493–188498

```
188496 Записывает в referenceNameSlotIndices значение referenceNameSlotIndices_
188497 Возвращает std::move( *this )
```

<a id="sym-1978876"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setFrameHeaderOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188500 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setFrameHeaderOffset(uint32_t frameHeaderOffset_)
```

Границы Ctags · строки 188500–188504

```
188502 Записывает в frameHeaderOffset значение frameHeaderOffset_
188503 Возвращает *this
```

<a id="sym-1978877"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setFrameHeaderOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188506 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setFrameHeaderOffset(uint32_t frameHeaderOffset_)
```

Границы Ctags · строки 188506–188510

```
188508 Записывает в frameHeaderOffset значение frameHeaderOffset_
188509 Возвращает std::move( *this )
```

<a id="sym-1978878"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188512 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileCount(uint32_t tileCount_)
```

Границы Ctags · строки 188512–188516

```
188514 Записывает в tileCount значение tileCount_
188515 Возвращает *this
```

<a id="sym-1978879"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188518 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileCount(uint32_t tileCount_)
```

Границы Ctags · строки 188518–188522

```
188520 Записывает в tileCount значение tileCount_
188521 Возвращает std::move( *this )
```

<a id="sym-1978880"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188524 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileOffsets(const uint32_t * pTileOffsets_)
```

Границы Ctags · строки 188524–188528

```
188526 Записывает в pTileOffsets значение pTileOffsets_
188527 Возвращает *this
```

<a id="sym-1978881"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188530 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileOffsets(const uint32_t * pTileOffsets_)
```

Границы Ctags · строки 188530–188534

```
188532 Записывает в pTileOffsets значение pTileOffsets_
188533 Возвращает std::move( *this )
```

<a id="sym-1978882"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188537 · function

```
VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileOffsets(ArrayProxyNoTemporaries<const uint32_t> const & tileOffsets_)
```

Границы Ctags · строки 188537–188542

```
188539 Записывает в tileCount значение static_cast<uint32_t>( tileOffsets_.size() )
188540 Записывает в pTileOffsets значение tileOffsets_.data()
188541 Возвращает *this
```

<a id="sym-1978883"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileSizes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188545 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileSizes(const uint32_t * pTileSizes_)
```

Границы Ctags · строки 188545–188549

```
188547 Записывает в pTileSizes значение pTileSizes_
188548 Возвращает *this
```

<a id="sym-1978884"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileSizes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188551 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setPTileSizes(const uint32_t * pTileSizes_)
```

Границы Ctags · строки 188551–188555

```
188553 Записывает в pTileSizes значение pTileSizes_
188554 Возвращает std::move( *this )
```

<a id="sym-1978885"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileSizes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188558 · function

```
VideoDecodeAV1PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::setTileSizes(ArrayProxyNoTemporaries<const uint32_t> const & tileSizes_)
```

Границы Ctags · строки 188558–188563

```
188560 Записывает в tileCount значение static_cast<uint32_t>( tileSizes_.size() )
188561 Записывает в pTileSizes значение tileSizes_.data()
188562 Возвращает *this
```

<a id="sym-1978886"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188567 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR const&() const
```

Границы Ctags · строки 188567–188570

```
188569 Возвращает *reinterpret_cast<const VkVideoDecodeAV1PictureInfoKHR *>( this )
```

<a id="sym-1978887"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188572 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR&()
```

Границы Ctags · строки 188572–188575

```
188574 Возвращает *reinterpret_cast<VkVideoDecodeAV1PictureInfoKHR *>( this )
```

<a id="sym-1978888"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188577 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR const*() const
```

Границы Ctags · строки 188577–188580

```
188579 Возвращает reinterpret_cast<const VkVideoDecodeAV1PictureInfoKHR *>( this )
```

<a id="sym-1978889"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188582 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator VkVideoDecodeAV1PictureInfoKHR*()
```

Границы Ctags · строки 188582–188585

```
188584 Возвращает reinterpret_cast<VkVideoDecodeAV1PictureInfoKHR *>( this )
```

<a id="sym-1978890"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188596 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pStdPictureInfo, referenceNameSlotIndices, frameHeaderOffset, tileCount, pTileOffsets, pTileSizes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188596–188599

```
188598 Возвращает std::tie( sType, pNext, pStdPictureInfo, referenceNameSlotIndices, frameHeaderOffset, tileCount, pTileOffsets, pTileSizes )
```

<a id="sym-1978891"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188603 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator <=>(VideoDecodeAV1PictureInfoKHR const &) const
```

Явное объявление · строки 188603–188603

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978892"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188605 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator ==(VideoDecodeAV1PictureInfoKHR const & rhs) const
```

AST · строки 188605–188614

```
188607 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
188608   Возвращает this->reflect() == rhs.reflect()
188609   Ветка препроцессора — # else
188610     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pStdPictureInfo == rhs.pStdPictureInfo ) && ( referenceNameSlotIndices == rhs.referenceNameSlotIndices ) && ( frameHeaderOffset == rhs.frameHeaderOffset ) && ( tileCount == rhs.tileCount ) && ( pTileOffsets == rhs.pTileOffsets ) && ( pTileSizes == rhs.pTileSizes )
```

<a id="sym-1978893"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188616 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR::operator !=(VideoDecodeAV1PictureInfoKHR const & rhs) const
```

AST · строки 188616–188619

```
188618 Возвращает !operator==( rhs )
```

<a id="sym-1978894"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::VideoDecodeAV1ProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188657 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::VideoDecodeAV1ProfileInfoKHR(StdVideoAV1Profile stdProfile_={},Bool32 filmGrainSupport_={},const void * pNext_=nullptr)
```

AST · строки 188657–188662

```
188658 Инициализирует — : pNext{ pNext_ } , stdProfile{ stdProfile_ } , filmGrainSupport{ filmGrainSupport_ }
188661 Пустое тело функции.
```

<a id="sym-1978895"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::VideoDecodeAV1ProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188664 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::VideoDecodeAV1ProfileInfoKHR(VideoDecodeAV1ProfileInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978896"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::VideoDecodeAV1ProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188666 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::VideoDecodeAV1ProfileInfoKHR(VkVideoDecodeAV1ProfileInfoKHR const & rhs)
```

AST · строки 188666–188669

```
188667 Инициализирует — : VideoDecodeAV1ProfileInfoKHR( *reinterpret_cast<VideoDecodeAV1ProfileInfoKHR const *>( &rhs ) )
188668 Пустое тело функции.
```

<a id="sym-1978897"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188671 · prototype

```
VideoDecodeAV1ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator =(VideoDecodeAV1ProfileInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978898"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188674 · function

```
VideoDecodeAV1ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator =(VkVideoDecodeAV1ProfileInfoKHR const & rhs)
```

Границы Ctags · строки 188674–188678

```
188676 Записывает в *this значение *reinterpret_cast<VideoDecodeAV1ProfileInfoKHR const *>( &rhs )
188677 Возвращает *this
```

<a id="sym-1978899"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188681 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188681–188685

```
188683 Записывает в pNext значение pNext_
188684 Возвращает *this
```

<a id="sym-1978900"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188687 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1ProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188687–188691

```
188689 Записывает в pNext значение pNext_
188690 Возвращает std::move( *this )
```

<a id="sym-1978901"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setStdProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188693 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setStdProfile(StdVideoAV1Profile stdProfile_)
```

Границы Ctags · строки 188693–188697

```
188695 Записывает в stdProfile значение stdProfile_
188696 Возвращает *this
```

<a id="sym-1978902"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setStdProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188699 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1ProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setStdProfile(StdVideoAV1Profile stdProfile_)
```

Границы Ctags · строки 188699–188703

```
188701 Записывает в stdProfile значение stdProfile_
188702 Возвращает std::move( *this )
```

<a id="sym-1978903"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setFilmGrainSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188705 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1ProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setFilmGrainSupport(Bool32 filmGrainSupport_)
```

Границы Ctags · строки 188705–188709

```
188707 Записывает в filmGrainSupport значение filmGrainSupport_
188708 Возвращает *this
```

<a id="sym-1978904"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setFilmGrainSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188711 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1ProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::setFilmGrainSupport(Bool32 filmGrainSupport_)
```

Границы Ctags · строки 188711–188715

```
188713 Записывает в filmGrainSupport значение filmGrainSupport_
188714 Возвращает std::move( *this )
```

<a id="sym-1978905"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188718 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR const&() const
```

Границы Ctags · строки 188718–188721

```
188720 Возвращает *reinterpret_cast<const VkVideoDecodeAV1ProfileInfoKHR *>( this )
```

<a id="sym-1978906"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188723 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR&()
```

Границы Ctags · строки 188723–188726

```
188725 Возвращает *reinterpret_cast<VkVideoDecodeAV1ProfileInfoKHR *>( this )
```

<a id="sym-1978907"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188728 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR const*() const
```

Границы Ctags · строки 188728–188731

```
188730 Возвращает reinterpret_cast<const VkVideoDecodeAV1ProfileInfoKHR *>( this )
```

<a id="sym-1978908"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188733 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator VkVideoDecodeAV1ProfileInfoKHR*()
```

Границы Ctags · строки 188733–188736

```
188735 Возвращает reinterpret_cast<VkVideoDecodeAV1ProfileInfoKHR *>( this )
```

<a id="sym-1978909"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188739 · function

```
std::tuple<StructureType const &,const void * const &,StdVideoAV1Profile const &,Bool32 const &> VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stdProfile, filmGrainSupport . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188739–188742

```
188741 Возвращает std::tie( sType, pNext, stdProfile, filmGrainSupport )
```

<a id="sym-1978910"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188746 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator <=>(VideoDecodeAV1ProfileInfoKHR const & rhs) const
```

AST · строки 188746–188758

```
188748 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
188749   Возвращает cmp
188750 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
188751   Возвращает cmp
188752 Если ( auto cmp = memcmp( &stdProfile, &rhs.stdProfile, sizeof( StdVideoAV1Profile ) ); cmp != 0 )
188753   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
188754 Если ( auto cmp = filmGrainSupport <=> rhs.filmGrainSupport; cmp != 0 )
188755   Возвращает cmp
188757 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1978911"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188761 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator ==(VideoDecodeAV1ProfileInfoKHR const & rhs) const
```

AST · строки 188761–188765

```
188763 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memcmp( &stdProfile, &rhs.stdProfile, sizeof( StdVideoAV1Profile ) ) == 0 ) && ( filmGrainSupport == rhs.filmGrainSupport )
```

<a id="sym-1978912"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188767 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR::operator !=(VideoDecodeAV1ProfileInfoKHR const & rhs) const
```

AST · строки 188767–188770

```
188769 Возвращает !operator==( rhs )
```

<a id="sym-1978913"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::VideoDecodeAV1SessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188803 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::VideoDecodeAV1SessionParametersCreateInfoKHR(const StdVideoAV1SequenceHeader * pStdSequenceHeader_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 188803–188808

```
188807 Пустое тело функции.
```

<a id="sym-1978914"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::VideoDecodeAV1SessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188810 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::VideoDecodeAV1SessionParametersCreateInfoKHR(VideoDecodeAV1SessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978915"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::VideoDecodeAV1SessionParametersCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188812 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::VideoDecodeAV1SessionParametersCreateInfoKHR(VkVideoDecodeAV1SessionParametersCreateInfoKHR const & rhs)
```

AST · строки 188812–188815

```
188813 Инициализирует — : VideoDecodeAV1SessionParametersCreateInfoKHR( *reinterpret_cast<VideoDecodeAV1SessionParametersCreateInfoKHR const *>( &rhs ) )
188814 Пустое тело функции.
```

<a id="sym-1978916"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188817 · prototype

```
VideoDecodeAV1SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator =(VideoDecodeAV1SessionParametersCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978917"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188820 · function

```
VideoDecodeAV1SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator =(VkVideoDecodeAV1SessionParametersCreateInfoKHR const & rhs)
```

Границы Ctags · строки 188820–188824

```
188822 Записывает в *this значение *reinterpret_cast<VideoDecodeAV1SessionParametersCreateInfoKHR const *>( &rhs )
188823 Возвращает *this
```

<a id="sym-1978918"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188827 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188827–188831

```
188829 Записывает в pNext значение pNext_
188830 Возвращает *this
```

<a id="sym-1978919"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188833 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 188833–188837

```
188835 Записывает в pNext значение pNext_
188836 Возвращает std::move( *this )
```

<a id="sym-1978920"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPStdSequenceHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188839 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1SessionParametersCreateInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPStdSequenceHeader(const StdVideoAV1SequenceHeader * pStdSequenceHeader_)
```

Границы Ctags · строки 188839–188844

```
188842 Записывает в pStdSequenceHeader значение pStdSequenceHeader_
188843 Возвращает *this
```

<a id="sym-1978921"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPStdSequenceHeader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188846 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeAV1SessionParametersCreateInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::setPStdSequenceHeader(const StdVideoAV1SequenceHeader * pStdSequenceHeader_)
```

Границы Ctags · строки 188846–188851

```
188849 Записывает в pStdSequenceHeader значение pStdSequenceHeader_
188850 Возвращает std::move( *this )
```

<a id="sym-1978922"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188854 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR const&() const
```

Границы Ctags · строки 188854–188857

```
188856 Возвращает *reinterpret_cast<const VkVideoDecodeAV1SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1978923"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188859 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR&()
```

Границы Ctags · строки 188859–188862

```
188861 Возвращает *reinterpret_cast<VkVideoDecodeAV1SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1978924"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188864 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR const*() const
```

Границы Ctags · строки 188864–188867

```
188866 Возвращает reinterpret_cast<const VkVideoDecodeAV1SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1978925"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188869 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator VkVideoDecodeAV1SessionParametersCreateInfoKHR*()
```

Границы Ctags · строки 188869–188872

```
188871 Возвращает reinterpret_cast<VkVideoDecodeAV1SessionParametersCreateInfoKHR *>( this )
```

<a id="sym-1978926"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188875 · function

```
std::tuple<StructureType const &,const void * const &,const StdVideoAV1SequenceHeader * const &> VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pStdSequenceHeader . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188875–188878

```
188877 Возвращает std::tie( sType, pNext, pStdSequenceHeader )
```

<a id="sym-1978927"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188882 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator <=>(VideoDecodeAV1SessionParametersCreateInfoKHR const &) const
```

Явное объявление · строки 188882–188882

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978928"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188884 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator ==(VideoDecodeAV1SessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 188884–188891

```
188886 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
188887   Возвращает this->reflect() == rhs.reflect()
188888   Ветка препроцессора — # else
188889     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pStdSequenceHeader == rhs.pStdSequenceHeader )
```

<a id="sym-1978929"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188893 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR::operator !=(VideoDecodeAV1SessionParametersCreateInfoKHR const & rhs) const
```

AST · строки 188893–188896

```
188895 Возвращает !operator==( rhs )
```

<a id="sym-1978930"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::VideoDecodeCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188928 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::VideoDecodeCapabilitiesKHR(VideoDecodeCapabilityFlagsKHR flags_={},void * pNext_=nullptr)
```

Границы Ctags · строки 188928–188932

```
188931 Пустое тело функции.
```

<a id="sym-1978931"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::VideoDecodeCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188934 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::VideoDecodeCapabilitiesKHR(VideoDecodeCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978932"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::VideoDecodeCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188936 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::VideoDecodeCapabilitiesKHR(VkVideoDecodeCapabilitiesKHR const & rhs)
```

AST · строки 188936–188939

```
188937 Инициализирует — : VideoDecodeCapabilitiesKHR( *reinterpret_cast<VideoDecodeCapabilitiesKHR const *>( &rhs ) )
188938 Пустое тело функции.
```

<a id="sym-1978933"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188941 · prototype

```
VideoDecodeCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator =(VideoDecodeCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978934"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188944 · function

```
VideoDecodeCapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator =(VkVideoDecodeCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 188944–188948

```
188946 Записывает в *this значение *reinterpret_cast<VideoDecodeCapabilitiesKHR const *>( &rhs )
188947 Возвращает *this
```

<a id="sym-1978935"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188950 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR const&() const
```

Границы Ctags · строки 188950–188953

```
188952 Возвращает *reinterpret_cast<const VkVideoDecodeCapabilitiesKHR *>( this )
```

<a id="sym-1978936"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188955 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR&()
```

Границы Ctags · строки 188955–188958

```
188957 Возвращает *reinterpret_cast<VkVideoDecodeCapabilitiesKHR *>( this )
```

<a id="sym-1978937"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188960 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR const*() const
```

Границы Ctags · строки 188960–188963

```
188962 Возвращает reinterpret_cast<const VkVideoDecodeCapabilitiesKHR *>( this )
```

<a id="sym-1978938"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188965 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator VkVideoDecodeCapabilitiesKHR*()
```

Границы Ctags · строки 188965–188968

```
188967 Возвращает reinterpret_cast<VkVideoDecodeCapabilitiesKHR *>( this )
```

<a id="sym-1978939"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188971 · function

```
std::tuple<StructureType const &,void * const &,VideoDecodeCapabilityFlagsKHR const &> VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188971–188974

```
188973 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1978940"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188978 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator <=>(VideoDecodeCapabilitiesKHR const &) const
```

Явное объявление · строки 188978–188978

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978941"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188980 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator ==(VideoDecodeCapabilitiesKHR const & rhs) const
```

AST · строки 188980–188987

```
188982 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
188983   Возвращает this->reflect() == rhs.reflect()
188984   Ветка препроцессора — # else
188985     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1978942"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 188989 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR::operator !=(VideoDecodeCapabilitiesKHR const & rhs) const
```

AST · строки 188989–188992

```
188991 Возвращает !operator==( rhs )
```

<a id="sym-1978943"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::VideoDecodeH264CapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189025 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::VideoDecodeH264CapabilitiesKHR(StdVideoH264LevelIdc maxLevelIdc_={},Offset2D fieldOffsetGranularity_={},void * pNext_=nullptr)
```

Границы Ctags · строки 189025–189032

```
189031 Пустое тело функции.
```

<a id="sym-1978944"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::VideoDecodeH264CapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189034 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::VideoDecodeH264CapabilitiesKHR(VideoDecodeH264CapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978945"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::VideoDecodeH264CapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189036 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::VideoDecodeH264CapabilitiesKHR(VkVideoDecodeH264CapabilitiesKHR const & rhs)
```

AST · строки 189036–189039

```
189037 Инициализирует — : VideoDecodeH264CapabilitiesKHR( *reinterpret_cast<VideoDecodeH264CapabilitiesKHR const *>( &rhs ) )
189038 Пустое тело функции.
```

<a id="sym-1978946"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189041 · prototype

```
VideoDecodeH264CapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator =(VideoDecodeH264CapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978947"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189044 · function

```
VideoDecodeH264CapabilitiesKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator =(VkVideoDecodeH264CapabilitiesKHR const & rhs)
```

Границы Ctags · строки 189044–189048

```
189046 Записывает в *this значение *reinterpret_cast<VideoDecodeH264CapabilitiesKHR const *>( &rhs )
189047 Возвращает *this
```

<a id="sym-1978948"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189050 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR const&() const
```

Границы Ctags · строки 189050–189053

```
189052 Возвращает *reinterpret_cast<const VkVideoDecodeH264CapabilitiesKHR *>( this )
```

<a id="sym-1978949"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189055 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR&()
```

Границы Ctags · строки 189055–189058

```
189057 Возвращает *reinterpret_cast<VkVideoDecodeH264CapabilitiesKHR *>( this )
```

<a id="sym-1978950"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189060 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR const*() const
```

Границы Ctags · строки 189060–189063

```
189062 Возвращает reinterpret_cast<const VkVideoDecodeH264CapabilitiesKHR *>( this )
```

<a id="sym-1978951"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189065 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator VkVideoDecodeH264CapabilitiesKHR*()
```

Границы Ctags · строки 189065–189068

```
189067 Возвращает reinterpret_cast<VkVideoDecodeH264CapabilitiesKHR *>( this )
```

<a id="sym-1978952"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189071 · function

```
std::tuple<StructureType const &,void * const &,StdVideoH264LevelIdc const &,Offset2D const &> VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxLevelIdc, fieldOffsetGranularity . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189071–189074

```
189073 Возвращает std::tie( sType, pNext, maxLevelIdc, fieldOffsetGranularity )
```

<a id="sym-1978953"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189078 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator <=>(VideoDecodeH264CapabilitiesKHR const & rhs) const
```

AST · строки 189078–189090

```
189080 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
189081   Возвращает cmp
189082 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
189083   Возвращает cmp
189084 Если ( auto cmp = memcmp( &maxLevelIdc, &rhs.maxLevelIdc, sizeof( StdVideoH264LevelIdc ) ); cmp != 0 )
189085   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
189086 Если ( auto cmp = fieldOffsetGranularity <=> rhs.fieldOffsetGranularity; cmp != 0 )
189087   Возвращает cmp
189089 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1978954"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189093 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator ==(VideoDecodeH264CapabilitiesKHR const & rhs) const
```

AST · строки 189093–189097

```
189095 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memcmp( &maxLevelIdc, &rhs.maxLevelIdc, sizeof( StdVideoH264LevelIdc ) ) == 0 ) && ( fieldOffsetGranularity == rhs.fieldOffsetGranularity )
```

<a id="sym-1978955"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189099 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR::operator !=(VideoDecodeH264CapabilitiesKHR const & rhs) const
```

AST · строки 189099–189102

```
189101 Возвращает !operator==( rhs )
```

<a id="sym-1978956"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::VideoDecodeH264DpbSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189135 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::VideoDecodeH264DpbSlotInfoKHR(const StdVideoDecodeH264ReferenceInfo * pStdReferenceInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 189135–189140

```
189139 Пустое тело функции.
```

<a id="sym-1978957"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::VideoDecodeH264DpbSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189142 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::VideoDecodeH264DpbSlotInfoKHR(VideoDecodeH264DpbSlotInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978958"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::VideoDecodeH264DpbSlotInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189144 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::VideoDecodeH264DpbSlotInfoKHR(VkVideoDecodeH264DpbSlotInfoKHR const & rhs)
```

AST · строки 189144–189147

```
189145 Инициализирует — : VideoDecodeH264DpbSlotInfoKHR( *reinterpret_cast<VideoDecodeH264DpbSlotInfoKHR const *>( &rhs ) )
189146 Пустое тело функции.
```

<a id="sym-1978959"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189149 · prototype

```
VideoDecodeH264DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator =(VideoDecodeH264DpbSlotInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978960"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189152 · function

```
VideoDecodeH264DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator =(VkVideoDecodeH264DpbSlotInfoKHR const & rhs)
```

Границы Ctags · строки 189152–189156

```
189154 Записывает в *this значение *reinterpret_cast<VideoDecodeH264DpbSlotInfoKHR const *>( &rhs )
189155 Возвращает *this
```

<a id="sym-1978961"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189159 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 189159–189163

```
189161 Записывает в pNext значение pNext_
189162 Возвращает *this
```

<a id="sym-1978962"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189165 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264DpbSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 189165–189169

```
189167 Записывает в pNext значение pNext_
189168 Возвращает std::move( *this )
```

<a id="sym-1978963"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPStdReferenceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189171 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264DpbSlotInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPStdReferenceInfo(const StdVideoDecodeH264ReferenceInfo * pStdReferenceInfo_)
```

Границы Ctags · строки 189171–189176

```
189174 Записывает в pStdReferenceInfo значение pStdReferenceInfo_
189175 Возвращает *this
```

<a id="sym-1978964"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPStdReferenceInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189178 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264DpbSlotInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::setPStdReferenceInfo(const StdVideoDecodeH264ReferenceInfo * pStdReferenceInfo_)
```

Границы Ctags · строки 189178–189183

```
189181 Записывает в pStdReferenceInfo значение pStdReferenceInfo_
189182 Возвращает std::move( *this )
```

<a id="sym-1978965"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189186 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR const&() const
```

Границы Ctags · строки 189186–189189

```
189188 Возвращает *reinterpret_cast<const VkVideoDecodeH264DpbSlotInfoKHR *>( this )
```

<a id="sym-1978966"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189191 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR&()
```

Границы Ctags · строки 189191–189194

```
189193 Возвращает *reinterpret_cast<VkVideoDecodeH264DpbSlotInfoKHR *>( this )
```

<a id="sym-1978967"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189196 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR const*() const
```

Границы Ctags · строки 189196–189199

```
189198 Возвращает reinterpret_cast<const VkVideoDecodeH264DpbSlotInfoKHR *>( this )
```

<a id="sym-1978968"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189201 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator VkVideoDecodeH264DpbSlotInfoKHR*()
```

Границы Ctags · строки 189201–189204

```
189203 Возвращает reinterpret_cast<VkVideoDecodeH264DpbSlotInfoKHR *>( this )
```

<a id="sym-1978969"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189207 · function

```
std::tuple<StructureType const &,const void * const &,const StdVideoDecodeH264ReferenceInfo * const &> VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pStdReferenceInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189207–189210

```
189209 Возвращает std::tie( sType, pNext, pStdReferenceInfo )
```

<a id="sym-1978970"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189214 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator <=>(VideoDecodeH264DpbSlotInfoKHR const &) const
```

Явное объявление · строки 189214–189214

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978971"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189216 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator ==(VideoDecodeH264DpbSlotInfoKHR const & rhs) const
```

AST · строки 189216–189223

```
189218 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
189219   Возвращает this->reflect() == rhs.reflect()
189220   Ветка препроцессора — # else
189221     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pStdReferenceInfo == rhs.pStdReferenceInfo )
```

<a id="sym-1978972"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189225 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR::operator !=(VideoDecodeH264DpbSlotInfoKHR const & rhs) const
```

AST · строки 189225–189228

```
189227 Возвращает !operator==( rhs )
```

<a id="sym-1978973"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::VideoDecodeH264InlineSessionParametersInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189261 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::VideoDecodeH264InlineSessionParametersInfoKHR(const StdVideoH264SequenceParameterSet * pStdSPS_={},const StdVideoH264PictureParameterSet * pStdPPS_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 189261–189268

```
189267 Пустое тело функции.
```

<a id="sym-1978974"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::VideoDecodeH264InlineSessionParametersInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189271 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::VideoDecodeH264InlineSessionParametersInfoKHR(VideoDecodeH264InlineSessionParametersInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978975"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::VideoDecodeH264InlineSessionParametersInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189273 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::VideoDecodeH264InlineSessionParametersInfoKHR(VkVideoDecodeH264InlineSessionParametersInfoKHR const & rhs)
```

AST · строки 189273–189276

```
189274 Инициализирует — : VideoDecodeH264InlineSessionParametersInfoKHR( *reinterpret_cast<VideoDecodeH264InlineSessionParametersInfoKHR const *>( &rhs ) )
189275 Пустое тело функции.
```

<a id="sym-1978976"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189278 · prototype

```
VideoDecodeH264InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator =(VideoDecodeH264InlineSessionParametersInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978977"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189281 · function

```
VideoDecodeH264InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator =(VkVideoDecodeH264InlineSessionParametersInfoKHR const & rhs)
```

Границы Ctags · строки 189281–189285

```
189283 Записывает в *this значение *reinterpret_cast<VideoDecodeH264InlineSessionParametersInfoKHR const *>( &rhs )
189284 Возвращает *this
```

<a id="sym-1978978"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189288 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 189288–189292

```
189290 Записывает в pNext значение pNext_
189291 Возвращает *this
```

<a id="sym-1978979"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189294 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264InlineSessionParametersInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 189294–189298

```
189296 Записывает в pNext значение pNext_
189297 Возвращает std::move( *this )
```

<a id="sym-1978980"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdSPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189300 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdSPS(const StdVideoH264SequenceParameterSet * pStdSPS_)
```

Границы Ctags · строки 189300–189305

```
189303 Записывает в pStdSPS значение pStdSPS_
189304 Возвращает *this
```

<a id="sym-1978981"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdSPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189307 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264InlineSessionParametersInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdSPS(const StdVideoH264SequenceParameterSet * pStdSPS_)
```

Границы Ctags · строки 189307–189312

```
189310 Записывает в pStdSPS значение pStdSPS_
189311 Возвращает std::move( *this )
```

<a id="sym-1978982"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdPPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189314 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264InlineSessionParametersInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdPPS(const StdVideoH264PictureParameterSet * pStdPPS_)
```

Границы Ctags · строки 189314–189318

```
189316 Записывает в pStdPPS значение pStdPPS_
189317 Возвращает *this
```

<a id="sym-1978983"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdPPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189320 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264InlineSessionParametersInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::setPStdPPS(const StdVideoH264PictureParameterSet * pStdPPS_)
```

Границы Ctags · строки 189320–189325

```
189323 Записывает в pStdPPS значение pStdPPS_
189324 Возвращает std::move( *this )
```

<a id="sym-1978984"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189328 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR const&() const
```

Границы Ctags · строки 189328–189331

```
189330 Возвращает *reinterpret_cast<const VkVideoDecodeH264InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978985"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189333 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR&()
```

Границы Ctags · строки 189333–189336

```
189335 Возвращает *reinterpret_cast<VkVideoDecodeH264InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978986"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189338 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR const*() const
```

Границы Ctags · строки 189338–189341

```
189340 Возвращает reinterpret_cast<const VkVideoDecodeH264InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978987"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189343 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator VkVideoDecodeH264InlineSessionParametersInfoKHR*()
```

Границы Ctags · строки 189343–189346

```
189345 Возвращает reinterpret_cast<VkVideoDecodeH264InlineSessionParametersInfoKHR *>( this )
```

<a id="sym-1978988"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189350 · function

```
std::tuple<StructureType const &,const void * const &,const StdVideoH264SequenceParameterSet * const &,const StdVideoH264PictureParameterSet * const &> VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pStdSPS, pStdPPS . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189350–189353

```
189352 Возвращает std::tie( sType, pNext, pStdSPS, pStdPPS )
```

<a id="sym-1978989"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189357 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator <=>(VideoDecodeH264InlineSessionParametersInfoKHR const &) const
```

Явное объявление · строки 189357–189357

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1978990"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189359 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator ==(VideoDecodeH264InlineSessionParametersInfoKHR const & rhs) const
```

AST · строки 189359–189366

```
189361 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
189362   Возвращает this->reflect() == rhs.reflect()
189363   Ветка препроцессора — # else
189364     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pStdSPS == rhs.pStdSPS ) && ( pStdPPS == rhs.pStdPPS )
```

<a id="sym-1978991"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189368 · function

```
bool VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR::operator !=(VideoDecodeH264InlineSessionParametersInfoKHR const & rhs) const
```

AST · строки 189368–189371

```
189370 Возвращает !operator==( rhs )
```

<a id="sym-1978992"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189405 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR(const StdVideoDecodeH264PictureInfo * pStdPictureInfo_={},uint32_t sliceCount_={},const uint32_t * pSliceOffsets_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 189405–189414

```
189413 Пустое тело функции.
```

<a id="sym-1978993"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189416 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR(VideoDecodeH264PictureInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978994"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189418 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR(VkVideoDecodeH264PictureInfoKHR const & rhs)
```

AST · строки 189418–189421

```
189419 Инициализирует — : VideoDecodeH264PictureInfoKHR( *reinterpret_cast<VideoDecodeH264PictureInfoKHR const *>( &rhs ) )
189420 Пустое тело функции.
```

<a id="sym-1978995"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189424 · function

```
VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::VideoDecodeH264PictureInfoKHR(const StdVideoDecodeH264PictureInfo * pStdPictureInfo_,ArrayProxyNoTemporaries<const uint32_t> const & sliceOffsets_,const void * pNext_=nullptr)
```

AST · строки 189424–189429

```
189427 Инициализирует — : pNext( pNext_ ), pStdPictureInfo( pStdPictureInfo_ ), sliceCount( static_cast<uint32_t>( sliceOffsets_.size() ) ), pSliceOffsets( sliceOffsets_.data() )
189428 Пустое тело функции.
```

<a id="sym-1978996"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189432 · prototype

```
VideoDecodeH264PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::operator =(VideoDecodeH264PictureInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1978997"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189435 · function

```
VideoDecodeH264PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::operator =(VkVideoDecodeH264PictureInfoKHR const & rhs)
```

Границы Ctags · строки 189435–189439

```
189437 Записывает в *this значение *reinterpret_cast<VideoDecodeH264PictureInfoKHR const *>( &rhs )
189438 Возвращает *this
```

<a id="sym-1978998"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189442 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 189442–189446

```
189444 Записывает в pNext значение pNext_
189445 Возвращает *this
```

<a id="sym-1978999"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189448 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264PictureInfoKHR && VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 189448–189452

```
189450 Записывает в pNext значение pNext_
189451 Возвращает std::move( *this )
```

<a id="sym-1979000"></a>

## VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::setPStdPictureInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 189454 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoDecodeH264PictureInfoKHR & VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR::setPStdPictureInfo(const StdVideoDecodeH264PictureInfo * pStdPictureInfo_)
```

Границы Ctags · строки 189454–189458

```
189456 Записывает в pStdPictureInfo значение pStdPictureInfo_
189457 Возвращает *this
```

